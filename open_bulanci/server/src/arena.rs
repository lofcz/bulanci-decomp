use bulanci_core::arena::{
    self, host::Host, net::SPECTATOR_DELAY, Mode, Phase, Settings, DEFAULT_PORT, HZ,
};
use bulanci_core::transport::{invalid, valid_room};
use bulanci_server::WebSocketGateway;
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const TAIL_TICKS: u32 = SPECTATOR_DELAY + HZ;
const POLL: Duration = Duration::from_millis(1);
pub const HELP: &str = "  Arena            --arena tdm|ctf|competitive|lives|royale
                   [--players N] [--map mill|grove|fair] [--wait N]
                   [--seed N] [--limit N] [--once] [--ticks N]
                   [--bind IP:PORT] [--ws IP:PORT | --no-ws] [--record-dir DIR]
                   [--rendezvous IP:PORT --room CODE]
                   Default UDP 34571, TCP 34572, vacant seats use bots";

struct Options {
    settings: Settings,
    bind: SocketAddr,
    ws: Option<SocketAddr>,
    wait: usize,
    once: bool,
    ticks: Option<u32>,
    archive: Option<PathBuf>,
    registration: Option<(SocketAddr, String)>,
}

impl Options {
    fn parse(mut args: impl Iterator<Item = String>) -> io::Result<Self> {
        let mut mode = Mode::default();
        let mut players = None;
        let mut map = None;
        let mut seed = 1;
        let mut limit = 0;
        let mut wait = 1;
        let mut once = false;
        let mut bind: SocketAddr = (Ipv4Addr::UNSPECIFIED, DEFAULT_PORT).into();
        let mut ws: Option<SocketAddr> = None;
        let mut no_ws = false;
        let mut ticks = None;
        let mut archive = None;
        let mut broker = None;
        let mut room = None;
        while let Some(arg) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| invalid(format!("missing argument to {arg}")))
            };
            match arg.as_str() {
                "--arena" => mode = value()?.parse().map_err(invalid)?,
                "--map" => map = Some(arena::map_id(&value()?).map_err(invalid)?),
                "--players" | "--total" => players = Some(value()?.parse().map_err(invalid)?),
                "--bind" => bind = value()?.parse().map_err(invalid)?,
                "--ws" => ws = Some(value()?.parse().map_err(invalid)?),
                "--no-ws" => no_ws = true,

                "--seed" => seed = value()?.parse().map_err(invalid)?,
                "--limit" => limit = value()?.parse().map_err(invalid)?,
                "--wait" => wait = value()?.parse().map_err(invalid)?,
                "--once" => once = true,
                "--ticks" => ticks = Some(value()?.parse().map_err(invalid)?),
                "--record-dir" => archive = Some(PathBuf::from(value()?)),
                "--rendezvous" => broker = Some(value()?.parse().map_err(invalid)?),
                "--room" => room = Some(value()?),
                _ => return Err(invalid(format!("unknown arena option {arg}"))),
            }
        }
        let settings = Settings {
            mode,
            map: map.unwrap_or_else(|| mode.default_map()),
            seats: players.unwrap_or_else(|| mode.seats()),
            seed,
            limit,
        };
        settings.validate().map_err(invalid)?;
        if wait > settings.seats as usize {
            return Err(invalid("waiting for more players than seats"));
        }
        if ticks == Some(0) {
            return Err(invalid("tick limit must be positive"));
        }
        if ws.is_some() && no_ws {
            return Err(invalid("choose --ws or --no-ws"));
        }
        let registration = match (broker, room) {
            (None, None) => None,
            (Some(broker), Some(room)) if valid_room(&room) => {
                if ws.is_some() {
                    return Err(invalid(
                        "browser clients enter a registered arena through the broker WebSocket",
                    ));
                }
                Some((broker, room))
            }
            _ => {
                return Err(invalid(
                    "provide --rendezvous and a valid --room code together",
                ))
            }
        };
        if !no_ws && ws.is_none() && registration.is_none() {
            ws = Some(
                (
                    bind.ip(),
                    if bind.port() == 0 {
                        0
                    } else {
                        bind.port()
                            .checked_add(1)
                            .ok_or_else(|| invalid("set --ws or --no-ws"))?
                    },
                )
                    .into(),
            );
        }
        if let Some(dir) = &archive {
            std::fs::create_dir_all(dir)?;
        }
        Ok(Self {
            settings,
            bind,
            ws,
            wait,
            once: once || ticks.is_some(),
            ticks,
            archive,
            registration,
        })
    }
}

fn save(host: &mut Host, options: &Options) -> io::Result<()> {
    if let Some(tape) = host.finish().map_err(invalid)? {
        let dir = options.archive.as_ref().unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(invalid)?
            .as_micros();
        let name = format!("arena-{now}-{}", std::process::id());
        let target = dir.join(format!("{name}.obr"));
        let partial = dir.join(format!("{name}.partial"));
        let bytes = tape.encode().map_err(invalid)?;
        std::fs::write(&partial, bytes)?;
        std::fs::rename(&partial, &target)?;
        println!("Saved {} ticks to {}", tape.ticks, target.display());
    }
    Ok(())
}

fn play(options: &Options) -> io::Result<()> {
    let settings = options.settings;
    let mut host =
        Host::bind(options.bind, settings, None, options.archive.is_some()).map_err(invalid)?;
    let address = host.local_addr()?;
    if let Some((broker, room)) = &options.registration {
        host.register(*broker, room).map_err(invalid)?;
        println!("Registering arena with {broker}");
    }
    let mut gateway = options
        .ws
        .map(|ws| WebSocketGateway::bind(ws, address))
        .transpose()?;
    println!(
        "{} on {} at {} with {} seats, waiting for {} players",
        settings.mode.name(),
        host.frame().map().name,
        address,
        settings.seats,
        options.wait
    );
    if let Some(web) = &gateway {
        println!("WebSocket {}", web.local_addr()?);
    }
    let mut origin = None;
    let mut ended = None;
    loop {
        if let Some(web) = &mut gateway {
            web.poll()?;
        }
        host.poll().map_err(invalid)?;
        if origin.is_none() && host.active() >= options.wait {
            origin = Some(Instant::now());
            println!(
                "Starting with {} players, {} bots and {} observers",
                host.active(),
                usize::from(settings.seats) - host.active(),
                host.observers()
            );
        }
        let Some(start) = origin else {
            std::thread::sleep(POLL);
            continue;
        };
        let deadline = start
            + Duration::from_nanos(
                (u64::from(host.frame().tick) + 1) * 1_000_000_000 / u64::from(HZ),
            );
        if let Some(delay) = deadline.checked_duration_since(Instant::now()) {
            std::thread::sleep(delay.min(POLL));
            continue;
        }
        let frame = host.step(Default::default()).map_err(invalid)?;
        let tick = frame.tick;
        if ended.is_none() && frame.phase == Phase::Finished {
            ended = Some(tick);
        }
        if options.ticks.is_some_and(|t| tick >= t)
            || ended.is_some_and(|t| tick >= t + TAIL_TICKS)
            || (options.wait > 0 && host.connections() == 0)
        {
            let (sent, dropped) = host.counts();
            println!(
                "Arena stopped after {tick} ticks, {sent} packets sent, {dropped} local send drops"
            );
            return save(&mut host, options);
        }
    }
}

pub fn run(args: impl Iterator<Item = String>) -> io::Result<()> {
    let mut options = Options::parse(args)?;
    loop {
        play(&options)?;
        if options.once {
            return Ok(());
        }
        options.settings.seed = options.settings.seed.wrapping_add(1);
    }
}
