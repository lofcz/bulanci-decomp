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

#[test]
fn network_matches_replay_across_platforms() -> Result<()> {
    let mut digest = Blake2s256::new();
    for map_key in STOCK_LEVELS {
        let replay = record_match(map_key)?;
        digest.update(postcard::to_allocvec(&replay)?);
    }
    if let Some(path) = std::env::var_os("BULANCI_CROSSPLAY_TRACE") {
        let simulation: String = SIMULATION_ID.iter().map(|b| format!("{b:02x}")).collect();
        std::fs::write(path, format!("{simulation}:{:x}\n", digest.finalize()))?;
    }
    Ok(())
}
