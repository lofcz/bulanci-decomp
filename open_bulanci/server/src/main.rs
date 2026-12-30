mod arena;

use bulanci_core::levels::LevelSource;
use bulanci_core::lockstep::MatchConfig;
use bulanci_core::transport::{invalid, BROKER_PORT, DEFAULT_PORT};
use bulanci_core::{RoundMode, WeaponMode};
use bulanci_server::{Broker, GameHost, Recordings, WebSocketGateway, DEFAULT_HOSTED_ROOMS};
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::thread;
use std::time::Duration;

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    if std::env::args().skip(1).any(|arg| arg == "--arena") {
        if std::env::args().any(|arg| matches!(arg.as_str(), "-h" | "--help")) {
            println!("{}", arena::HELP);
            return Ok(());
        }
        return arena::run(args);
    }
    let mut broker = false;
    let mut relay_only = false;
    let mut arena_pack = None;
    let mut hosted_rooms = None;
    let mut bind: Option<SocketAddr> = None;
    let mut ws: Option<SocketAddr> = None;
    let mut enable_ws = true;
    let mut players = 2;
    let mut record_dir = None;
    let mut name = "Bulánci".to_string();
    let mut map_key = None;
    let mut level = None;
    let mut mode = None;
    let mut weapons = None;
    let mut countdown = true;
    let mut input_delay = None;
    let mut seed = 1;
    let mut limit = None;
    let mut registration: Option<SocketAddr> = None;
    let mut room = String::new();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| invalid(format!("missing argument to {arg}")))
        };
        match arg.as_str() {
            "--broker" => broker = true,
            "--relay-only" => relay_only = true,
            "--hosted-rooms" | "--hosted-limit" => {
                hosted_rooms = Some(value()?.parse().map_err(invalid)?)
            }
            "--bind" => bind = Some(value()?.parse().map_err(invalid)?),
            "--pack" => {
                if arena_pack.replace(value()?).is_some() {
                    return Err(invalid("choose one pack"));
                }
            }
            "--ws" => ws = Some(value()?.parse().map_err(invalid)?),
            "--no-ws" => enable_ws = false,
            "--name" => name = value()?,
            "--record-dir" => record_dir = Some(value()?),
            "--players" => players = value()?.parse().map_err(invalid)?,
            "--map" => map_key = Some(value()?.parse().map_err(invalid)?),
            "--level" => level = Some(value()?),
            "--mode" => {
                mode = Some(match value()?.as_str() {
                    "score" => RoundMode::ScoreLimit,
                    "time" => RoundMode::TimeLimit,
                    "deaths" => RoundMode::DeathLimit,
                    _ => return Err(invalid("expected score, time or deaths")),
                })
            }
            "--weapons" => {
                weapons = Some(match value()?.as_str() {
                    "basic" => WeaponMode::BasicWeapons,
                    "all" => WeaponMode::AllWeapons,
                    _ => return Err(invalid("expected basic or all")),
                })
            }
            "--no-countdown" => countdown = false,
            "--input-delay" => input_delay = Some(value()?.parse().map_err(invalid)?),
            "--seed" => seed = value()?.parse().map_err(invalid)?,
            "--limit" => limit = Some(value()?.parse().map_err(invalid)?),
            "--rendezvous" => registration = Some(value()?.parse().map_err(invalid)?),
            "--room" => room = value()?,
            "--help" | "-h" => {
                println!("bulanci_server [--bind IP:PORT] [--ws IP:PORT | --no-ws] [--record-dir DIR]
  Dedicated match  [--name NAME] [--players 2..4] [--map KEY | --level FILE.eap]
                   [--seed N] [--mode score|time|deaths] [--limit N]
                   [--weapons basic|all] [--no-countdown] [--input-delay TICKS]
                   [--rendezvous IP:PORT --room CODE]
  Rendezvous       --broker [--relay-only] [--hosted-rooms 0..16] [--pack FILE.pack]
                   --hosted-limit is an alias for --hosted-rooms
                   Up to {DEFAULT_HOSTED_ROOMS} managed matches across classic and arena rooms by default
  Defaults         UDP {DEFAULT_PORT} for matches, UDP {BROKER_PORT} for rendezvous, TCP on UDP port + 1 for WebSockets");
                println!("{}", arena::HELP);
                return Ok(());
            }
            _ => return Err(invalid(format!("unknown option {arg}"))),
        }
    }
    let port = if broker { BROKER_PORT } else { DEFAULT_PORT };
    let addr = bind.unwrap_or_else(|| (Ipv4Addr::UNSPECIFIED, port).into());
    if ws.is_some() && !enable_ws {
        return Err(invalid("choose --ws or --no-ws"));
    }
    if registration.is_some() == room.is_empty() {
        return Err(invalid("specify --rendezvous and --room together"));
    }
    if (relay_only || hosted_rooms.is_some()) && !broker {
        return Err(invalid("--relay-only and --hosted-rooms require --broker"));
    }
    if let Some(path) = arena_pack {
        if !broker {
            return Err(invalid("--pack requires --arena or --broker"));
        }
        bulanci_core::arena::content::mount(std::path::Path::new(&path)).map_err(invalid)?;
    }
    let (listen, mut poll): (SocketAddr, Box<dyn FnMut() -> io::Result<()>>) = if broker {
        let mut service = Broker::bind(addr)?;
        service.set_relay_only(relay_only);
        if let Some(directory) = record_dir {
            service.record_hosted_matches(Recordings::open(directory)?);
        }
        if let Some(limit) = hosted_rooms {
            service.set_hosted_limit(limit)?;
        }
        (service.local_addr()?, Box::new(move || service.poll()))
    } else {
        if map_key.is_some() && level.is_some() {
            return Err(invalid("choose --map or --level"));
        }
        let source = level
            .map(|file| LevelSource::from_eap(&std::fs::read(file)?).map_err(invalid))
            .transpose()?;
        let mut config = match &source {
            Some(source) => MatchConfig::for_source(source),
            None => MatchConfig::for_map(map_key.unwrap_or(65855)),
        }
        .map_err(invalid)?;
        config.capacity = players;
        config.seed = seed;
        config.countdown = countdown;
        config.input_delay = input_delay.unwrap_or(config.input_delay);
        config.rules.mode = mode.unwrap_or(config.rules.mode);
        config.rules.weapon_mode = weapons.unwrap_or(config.rules.weapon_mode);
        if let Some(value) = limit {
            config.rules.limit = value;
        }
        let mut game = GameHost::with_source(addr, &name, config, source)?;
        if let Some(directory) = record_dir {
            Recordings::open(directory)?.attach(&mut game);
        }
        if let Some(broker) = registration {
            game.register(broker, &room)?;
        }
        (game.local_addr()?, Box::new(move || game.poll()))
    };
    println!(
        "{} listening on UDP {listen}",
        if broker { "Broker" } else { "Game server" }
    );
    let mut gateway = if enable_ws {
        let ws_addr = match ws {
            Some(addr) => addr,
            None => SocketAddr::new(
                listen.ip(),
                listen
                    .port()
                    .checked_add(1)
                    .ok_or_else(|| invalid("choose an explicit WebSocket port"))?,
            ),
        };
        let gateway = WebSocketGateway::bind(ws_addr, listen)?;
        println!(
            "WebSocket gateway listening on TCP {}",
            gateway.local_addr()?
        );
        Some(gateway)
    } else {
        None
    };
    loop {
        if let Some(ws) = &mut gateway {
            ws.poll()?;
        }
        poll()?;
        thread::sleep(Duration::from_millis(1));
    }
}
