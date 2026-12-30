#![cfg(not(target_arch = "wasm32"))]

mod support;

use anyhow::Result;
use bulanci_client::arena::{self, Hud};
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{LevelIntro, LevelRole, LevelRuntime, LevelSource, LevelState};
use bulanci_core::{GameEvent, Position, RoundRules, Weapon, RIGHT};
use flate2::Crc;
use support::Reference;

const POLL_MS: u32 = 16;
const COVER_COLLIDER: u8 = 17;
const FALL_BLOCKER: u8 = 18;
const GUARD_TARGET: u8 = 19;
const GUARD_SHOOT_RIGHT: &[u8] = &[1, 4];
const BULLET: u8 = 1;
const RETAIL_180_AND_182: &[(&str, u32, &[u32])] = &[
    ("cover", 0xa35184f5, &[0, 144, 432, 496]),
    (
        "guard exposed",
        0xca2c5a08,
        &[720, 832, 880, 944, 992, 1056, 1104, 1136, 1168],
    ),
    (
        "guard falling",
        0x1d239573,
        &[
            1184, 1280, 1360, 1440, 1536, 1616, 1696, 1792, 1872, 1952, 1984, 2048, 2128, 2208,
            2304, 2384, 2464, 2544, 2640, 2720,
        ],
    ),
    (
        "score wheels",
        0x72052d37,
        &[
            2880, 2960, 2976, 2992, 3040, 3072, 3120, 3168, 3216, 3264, 3296,
        ],
    ),
    (
        "player death",
        0x8468fbb7,
        &[
            3376, 3472, 3552, 3568, 3632, 3664, 3728, 3776, 3808, 3872, 3888, 3968, 3984, 4064,
            4144, 4176, 4224, 4320, 4400, 4480, 4576, 4656, 4736, 4832, 4912,
        ],
    ),
    (
        "machine gun",
        0x5a7eece3,
        &[
            4992, 5072, 5088, 5136, 5168, 5216, 5248, 5344, 5360, 5424, 5504, 5584,
        ],
    ),
    (
        "respawn",
        0x150d4e81,
        &[
            5600, 5632, 5712, 5776, 5920, 5984, 6000, 6064, 6208, 6272, 6352, 6496, 6560, 6640,
            6768, 6848, 6912, 6992, 7056, 7136, 7200, 7344, 7408, 7488, 7632, 7696, 7776, 7904,
        ],
    ),
];

fn replay_inputs(
    offset_ms: u32,
    runtime: &mut LevelRuntime,
    level: &mut LevelState,
    sim: &mut EngineSimulation,
) -> Result<()> {
    match offset_ms {
        64 | 352 => {
            runtime.hit(level, sim, COVER_COLLIDER, 0, RIGHT)?;
        }
        704 => runtime.receive(level, sim, GUARD_SHOOT_RIGHT)?,
        1120 => {
            for _ in 0..7 {
                runtime.hit(level, sim, GUARD_TARGET, 0, RIGHT)?;
            }
            for _ in 0..2 {
                sim.spawn_shot(175, 95, RIGHT, 0, BULLET);
            }
        }
        2864 => {
            let victim = sim.player_mut(0).unwrap();
            let bounds = victim.bounds();
            victim.pos = victim.pos.offset(420 - bounds.x1, 255 - bounds.y1);
            assert!(sim.hit(0, 1, RIGHT));
        }
        _ => {}
    }
    Ok(())
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn eight_bit_guard_score_and_respawn_match_both_retail_versions() -> Result<()> {
    let mut capture = Reference::new()?;
    let output = std::env::var_os("QA").map(|dir| capture.root.join(dir));
    let mut sim = EngineSimulation::new();
    for (id, color, name) in [(0, 0, "Bulík"), (1, 3, "Peer")] {
        sim.add_player(id, color, 0, 0);
        sim.player_mut(id).unwrap().name = name.into();
    }
    let seed = 6592;
    sim.start_round(
        RoundRules {
            limit: 120,
            ..RoundRules::default()
        },
        seed,
    );
    let (mut runtime, mut level) = LevelRuntime::load_with_intro(
        LevelSource::stock(65859)?,
        seed,
        &mut sim,
        LevelRole::Host,
        LevelIntro {
            elapsed_ms: 7824,
            frame_interval_ms: Some(16),
            cursor_track_ended: true,
        },
    )?;
    let hud = Hud::default();
    let mut impacts = Vec::new();
    let mut respawns = Vec::new();
    let mut next_poll = 0;
    let mut rgb565 = Vec::new();
    for &(phase, expected_crc, offsets_ms) in RETAIL_180_AND_182 {
        let mut crc = Crc::new();
        for &offset in offsets_ms {
            while next_poll <= offset {
                runtime.step(&mut level, &mut sim, &[], POLL_MS)?;
                for event in &sim.state.events {
                    match *event {
                        GameEvent::Hit { victim, .. } => impacts.push((next_poll, victim)),
                        GameEvent::Respawn { player } => respawns.push((next_poll, player)),
                        _ => {}
                    }
                }
                replay_inputs(next_poll, &mut runtime, &mut level, &mut sim)?;
                capture.canvas.clear();
                arena::draw(
                    &mut capture.canvas,
                    &capture.assets,
                    None,
                    &capture.fonts,
                    &sim.state,
                    &level,
                    level.now_ms as u32,
                    &[0],
                    &hud,
                );
                next_poll += POLL_MS;
            }
            assert_eq!(next_poll - POLL_MS, offset);
            capture.gpu.draw(&capture.canvas)?;
            let image = capture.gpu.capture()?;
            if let Some(dir) = &output {
                image.save(dir.join(format!("guard-{offset:04}.png")))?;
            }
            rgb565.clear();
            for pixel in image.pixels() {
                let [r, g, b, _] = pixel.0.map(u16::from);
                let color = ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3);
                rgb565.extend_from_slice(&color.to_le_bytes());
            }
            crc.update(&rgb565);
        }
        assert_eq!(crc.sum(), expected_crc, "{phase}");
    }
    assert_eq!(impacts, [(1184, GUARD_TARGET), (1184, FALL_BLOCKER)]);
    assert_eq!(respawns, [(5600, 0)]);
    assert_eq!([0, 1].map(|id| sim.player(id).unwrap().score), [-1, 1]);
    let pickup = sim.state.pickups.first().unwrap();
    assert_eq!(pickup.weapon, Weapon::MachineGun);
    assert_eq!(pickup.pos, Position::new(564, 354));
    assert_eq!(pickup.spawned_ms, 4992 + u64::from(POLL_MS));
    Ok(())
}
