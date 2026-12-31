use anyhow::Result;
use blake2::{Blake2s256, Digest};
use bulanci_core::engine::TICK_RATE;
use bulanci_core::levels::STOCK_LEVELS;
use bulanci_core::lockstep::{
    Authority, Command, InputFrame, MatchConfig, Phase, RosterEntry, SIMULATION_ID,
};
use bulanci_core::replay::Replay;
use bulanci_core::{FrameInputs, RoundMode, RoundRules};

fn record_match(map_key: u32) -> Result<Replay> {
    const ROUND_SECONDS: u32 = 10;
    const PAUSE_TICKS: u64 = TICK_RATE / 2;
    let config = MatchConfig {
        networked: true,
        seed: 7240,
        rules: RoundRules {
            mode: RoundMode::TimeLimit,
            limit: ROUND_SECONDS,
            ..Default::default()
        },
        ..MatchConfig::for_map(map_key)?
    };
    let players = vec![
        RosterEntry {
            id: 0,
            name: "Modrý".into(),
            team: 1,
        },
        RosterEntry {
            id: 1,
            name: "Žlutý".into(),
            team: 2,
        },
    ];
    let simulation = config.simulation()?;
    let mut host = Authority::new(config, simulation, players)?;
    let mut recording = Replay::new(host.snapshot());
    host.schedule(1, Command::Start)?;
    for tick in 1..=u64::from(ROUND_SECONDS) * TICK_RATE + PAUSE_TICKS {
        if tick == TICK_RATE {
            host.schedule(tick, Command::Pause(true))?;
        } else if tick == TICK_RATE + PAUSE_TICKS {
            host.schedule(tick, Command::Pause(false))?;
        }
        for player in 0..2 {
            let direction = (tick / (TICK_RATE / 2) + u64::from(player) * 2) % 4;
            assert!(host.submit(InputFrame {
                tick,
                player,
                inputs: FrameInputs {
                    left: direction == 0,
                    up: direction == 1,
                    right: direction == 2,
                    down: direction == 3,
                    shoot: tick % TICK_RATE < TICK_RATE / 4,
                    next_weapon: tick == 2 * TICK_RATE,
                },
            })?);
        }
        recording.record(host.advance()?)?;
    }
    assert_eq!(host.phase(), Phase::Ended);
    let replay = Replay::decode(&recording.encode()?)?;
    assert_eq!(replay.verify()?, host.snapshot());
    if let Some(dir) = std::env::var_os("BULANCI_CROSSPLAY_REPLAYS") {
        let dir = std::path::PathBuf::from(dir);
        std::fs::create_dir_all(&dir)?;
        let hash: String = host.hash().iter().map(|b| format!("{b:02x}")).collect();
        replay.save(dir.join(format!("{map_key}-{hash}.obr")))?;
    }
    Ok(replay)
}

fn record_arena(digest: &mut Blake2s256, name: &str) -> Result<()> {
    use bulanci_core::arena::{self, tape, Match, Mode, Pilot, Settings, Weapon, HZ};
    let buys = name == "economy";
    let mut settings = Settings::new(if buys {
        Mode::Competitive
    } else {
        name.parse()?
    });
    settings.economy = buys;
    settings.seed = 7240;
    if settings.mode == Mode::Competitive {
        settings.map = arena::map_id("castle")?;
    }
    let mut game = Match::new(settings, true)?;
    let warmup = if buys {
        arena::rules::economy::BUY_TICKS
    } else {
        0
    };
    for tick in 0..warmup + 10 * HZ {
        if tick == 0 || tick == 7 * HZ {
            game.assign(Pilot::human(0, "Medvěd"))?;
        } else if tick == 6 * HZ {
            game.assign(Pilot::bot(0))?;
        }
        let player = &game.frame().players[0];
        let live = tick.saturating_sub(warmup);
        let signal = settings.mode.team_play() && tick == warmup + 5 * HZ;
        if !player.bot {
            let (x, y) = [(1, 0), (0, 1), (-1, 0), (0, -1)][(tick / HZ % 4) as usize];
            let (mx, my) = if matches!(settings.mode, Mode::Tdm | Mode::Ctf) {
                let turn = (tick % HZ) as i16 - HZ as i16 / 2;
                arena::Command::direction(x * HZ as i16 - y * turn, y * HZ as i16 + x * turn)
            } else {
                (x as i8, y as i8)
            };
            game.set(
                0,
                arena::Command {
                    mx,
                    my,
                    aim: game.frame().map().sites[0],
                    walk: live / HZ == 5,
                    jump: tick == warmup + 4 * HZ,
                    buy: (buys && tick == HZ).then_some(Weapon::Smoke),
                    radio: signal.then_some(arena::Radio::Mark),
                    radio_at: signal.then_some(player.pos),
                    fire: tick % HZ < HZ / 2,
                    dash: tick % (HZ * 3) == 1,
                    interact: live > HZ * 8,
                    weapon: (tick >= warmup && tick % HZ == 0)
                        .then(|| Weapon::ALL[(live / HZ) as usize]),
                    rewind: (tick % 4) as u8,
                    ..Default::default()
                },
            )?;
        }
        digest.update(tape::digest(game.step()?));
    }
    let recording = game.finish()?.unwrap().encode()?;
    let replay = tape::Tape::decode(&recording)?;
    assert_eq!(&replay.verify()?, game.frame());
    if let Some(dir) = std::env::var_os("BULANCI_CROSSPLAY_REPLAYS") {
        let hash: String = tape::digest(game.frame())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        std::fs::write(
            std::path::Path::new(&dir).join(format!("{name}-{hash}.obr")),
            recording,
        )?;
    }
    Ok(())
}

#[test]
fn network_matches_replay_across_platforms() -> Result<()> {
    let mut digest = Blake2s256::new();
    for map_key in STOCK_LEVELS {
        let replay = record_match(map_key)?;
        digest.update(postcard::to_allocvec(&replay)?);
    }
    digest.update(bulanci_core::arena::simulation_id());
    digest.update(bulanci_core::arena::wire_id());
    for mode in ["tdm", "ctf", "competitive", "lives", "royale", "economy"] {
        record_arena(&mut digest, mode)?;
    }
    if let Some(path) = std::env::var_os("BULANCI_CROSSPLAY_TRACE") {
        let simulation: String = SIMULATION_ID.iter().map(|b| format!("{b:02x}")).collect();
        std::fs::write(path, format!("{simulation}:{:x}\n", digest.finalize()))?;
    }
    Ok(())
}
