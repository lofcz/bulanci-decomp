#![cfg(not(target_arch = "wasm32"))]

mod support;

use anyhow::Result;
use bulanci_client::arena::{self, Hud};
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{LevelIntro, LevelRole, LevelRuntime, LevelSource};
use bulanci_core::{FrameInputs, RoundRules};
use flate2::Crc;
use support::Reference;

const SEED: u32 = 7240;
const POLL_MS: u32 = 20;

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Idle,
    Left,
    Right,
    Up,
    Down,
    Fire,
    Switch,
}

impl Action {
    fn input(self) -> FrameInputs {
        FrameInputs {
            left: self == Self::Left,
            right: self == Self::Right,
            up: self == Self::Up,
            down: self == Self::Down,
            shoot: self == Self::Fire,
            next_weapon: self == Self::Switch,
        }
    }
}

fn training_input(poll: u32) -> FrameInputs {
    use Action::*;
    const KEYS: [Action; 15] = [
        Up, Up, Left, Fire, Up, Fire, Right, Fire, Down, Fire, Left, Fire, Fire, Fire, Up,
    ];
    if poll % 31 >= 15 {
        return FrameInputs::default();
    }
    KEYS[(poll / 31) as usize % KEYS.len()].input()
}

fn duel_inputs(mut poll: u32, actions: &[(u32, Action, Action)]) -> [Option<FrameInputs>; 2] {
    for &(ticks, first, second) in actions {
        if poll < ticks {
            return [Some(first.input()), Some(second.input())];
        }
        poll -= ticks;
    }
    [Some(FrameInputs::default()); 2]
}

fn compare_training(map: u32, intro_ms: u32, frames: &[(u32, u32)]) -> Result<()> {
    compare_recording(map, SEED, POLL_MS, intro_ms, frames)
}

fn compare_recording(
    map: u32,
    seed: u32,
    interval_ms: u32,
    intro_ms: u32,
    frames: &[(u32, u32)],
) -> Result<()> {
    compare_round(map, seed, interval_ms, intro_ms, frames, None)
}

fn compare_round(
    map: u32,
    seed: u32,
    interval_ms: u32,
    intro_ms: u32,
    frames: &[(u32, u32)],
    duel: Option<&[(u32, Action, Action)]>,
) -> Result<()> {
    let mut capture = Reference::new()?;
    let mut sim = EngineSimulation::new();
    sim.add_player(0, 0, 124, 235);
    sim.player_mut(0).unwrap().name = "Bulík".to_owned();
    let locals: &[u8] = if duel.is_some() {
        sim.add_player(1, 2, 100, 100);
        sim.player_mut(1).unwrap().name = "Uzlík".to_owned();
        sim.start_round(RoundRules::default(), seed);
        &[0, 1]
    } else {
        sim.start_round(RoundRules::training(), seed);
        &[0]
    };
    let (mut runtime, mut level) = LevelRuntime::load_with_intro(
        LevelSource::stock(map)?,
        seed,
        &mut sim,
        LevelRole::Offline,
        LevelIntro {
            elapsed_ms: intro_ms,
            frame_interval_ms: Some(interval_ms),
            ..LevelIntro::default()
        },
    )?;
    sim.advance_level_intro(intro_ms);
    let hud = Hud::default();
    let mut rgb565 = Vec::with_capacity(800 * 600 * 2);
    let mut polls = 0;
    for &(target, expected) in frames {
        while polls < target {
            let inputs = match duel {
                Some(actions) => duel_inputs(polls, actions),
                None => [Some(training_input(polls)), None],
            };
            runtime.step(&mut level, &mut sim, &inputs[..locals.len()], interval_ms)?;
            polls += 1;
            capture.canvas.clear();
            arena::draw(
                &mut capture.canvas,
                &capture.assets,
                None,
                &capture.fonts,
                &sim.state,
                &level,
                level.now_ms as u32,
                locals,
                &hud,
            );
        }
        capture.gpu.draw(&capture.canvas)?;
        let image = capture.gpu.capture()?;
        if let Some(dir) = std::env::var_os("QA") {
            image.save(capture.root.join(dir).join(format!("{map}-{polls:04}.png")))?;
        }
        rgb565.clear();
        for pixel in image.pixels() {
            let [r, g, b, _] = pixel.0.map(u16::from);
            let color = ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3);
            rgb565.extend_from_slice(&color.to_le_bytes());
        }
        let mut crc = Crc::new();
        crc.update(&rgb565);
        assert_eq!(crc.sum(), expected, "map {map}, poll {polls}");
    }
    Ok(())
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn bedtime_story_local_duel_gunfire_and_mine_death_match_retail_180() -> Result<()> {
    use Action::*;
    compare_round(
        65856,
        7240,
        20,
        5020,
        &[
            (1, 0xbeeab2ed),
            (117, 0x44ceea4f),
            (262, 0x072dfef2),
            (494, 0xea5996ce),
            (581, 0x0b56fc28),
            (610, 0xaae007de),
            (784, 0x5b65def6),
            (931, 0xa3d6b4e6),
            (1209, 0xd02ad37f),
            (1244, 0x8026d7ad),
            (1316, 0xb872a37a),
            (1370, 0x28c72e35),
            (1514, 0x158eaba7),
            (1534, 0x10410b07),
            (1609, 0x65906668),
            (1615, 0x8324256f),
            (1617, 0xc1be5629),
            (1624, 0xebb3dd2c),
            (1641, 0x7cf18e5e),
            (1677, 0x57e3215f),
            (1730, 0x4a61bc90),
        ],
        Some(&[
            (15, Up, Right),
            (16, Idle, Idle),
            (15, Up, Fire),
            (16, Idle, Idle),
            (15, Left, Right),
            (16, Idle, Idle),
            (15, Fire, Up),
            (16, Idle, Idle),
            (15, Up, Fire),
            (16, Idle, Idle),
            (15, Fire, Left),
            (16, Idle, Idle),
            (15, Right, Down),
            (16, Idle, Idle),
            (15, Fire, Fire),
            (16, Idle, Idle),
            (14, Down, Up),
            (2, Idle, Idle),
            (24, Idle, Up),
            (195, Idle, Left),
            (9, Idle, Fire),
            (31, Idle, Right),
            (70, Idle, Down),
            (12, Idle, Right),
            (9, Idle, Fire),
            (40, Idle, Right),
            (57, Left, Right),
            (36, Left, Down),
            (23, Idle, Down),
            (2, Idle, Left),
            (9, Idle, Fire),
            (42, Idle, Idle),
            (4, Idle, Fire),
            (201, Idle, Idle),
            (45, Up, Idle),
            (104, Left, Idle),
            (60, Down, Idle),
            (9, Fire, Idle),
            (14, Right, Idle),
            (30, Fire, Idle),
            (54, Down, Idle),
            (4, Right, Idle),
            (16, Fire, Idle),
            (3, Idle, Idle),
            (38, Fire, Idle),
            (145, Idle, Idle),
            (32, Idle, Up),
            (46, Idle, Left),
            (9, Switch, Idle),
            (3, Idle, Idle),
            (11, Fire, Idle),
            (17, Idle, Idle),
            (4, Switch, Idle),
            (6, Idle, Idle),
            (22, Fire, Idle),
        ]),
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn dj_slaughter_local_duel_rocket_hit_and_mine_match_retail_180() -> Result<()> {
    use Action::*;
    compare_round(
        65855,
        6766,
        17,
        5032,
        &[
            (299, 0xdae13637),
            (323, 0x4633b977),
            (383, 0x64aae4fc),
            (408, 0xb59c7255),
            (421, 0x0cbae38c),
            (539, 0xe62a7358),
            (599, 0x6e89f158),
            (624, 0xbb129ce4),
            (635, 0x403e06e7),
            (743, 0xd69f0b9b),
            (755, 0x48923727),
            (875, 0x69a09e5d),
            (923, 0xc4000d4e),
        ],
        Some(&[
            (302, Idle, Idle),
            (44, Up, Up),
            (23, Left, Idle),
            (6, Fire, Idle),
            (179, Idle, Idle),
            (57, Down, Right),
            (9, Fire, Fire),
        ]),
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn eight_bit_local_duel_keeps_the_exit_pose_after_a_running_teleport() -> Result<()> {
    use Action::*;
    compare_round(
        65859,
        6592,
        16,
        5056,
        &[
            (191, 0x1438aa0b),
            (200, 0x55aaf3fd),
            (214, 0xfa46eaa7),
            (223, 0x9b9315fc),
            (227, 0x42f7ee28),
            (237, 0x25494563),
            (275, 0x19499ae7),
        ],
        Some(&[
            (17, Idle, Idle),
            (69, Idle, Left),
            (138, Idle, Up),
            (12, Idle, Idle),
            (35, Idle, Left),
            (3, Idle, Fire),
        ]),
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn eight_bit_local_duel_rocket_blast_at_the_guard_matches_retail_180() -> Result<()> {
    use Action::*;
    compare_round(
        65859,
        6592,
        16,
        5056,
        &[
            (728, 0x739acc01),
            (749, 0x501df8fd),
            (770, 0x538a6f7d),
            (785, 0x25baddd0),
            (792, 0xfe1270ea),
            (799, 0xf011d826),
            (812, 0xaab69da8),
            (980, 0xf6fae0e0),
        ],
        Some(&[
            (632, Idle, Idle),
            (69, Left, Idle),
            (47, Up, Idle),
            (14, Left, Idle),
            (9, Up, Idle),
            (8, Fire, Idle),
            (49, Idle, Idle),
            (8, Fire, Idle),
        ]),
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn dj_slaughter_training_matches_retail_180() -> Result<()> {
    compare_training(
        65855,
        9780,
        &[
            (1, 0x5c91477b),
            (47, 0xd3f965b4),
            (91, 0x01bcbcae),
            (137, 0xeac35d06),
            (182, 0x595da4a2),
            (226, 0x5c6c51c3),
            (272, 0x3b8334a5),
            (316, 0x61827643),
            (362, 0x287eed67),
            (407, 0xc763a257),
            (452, 0x9cca1bda),
            (497, 0xb7a79158),
            (541, 0x1f14cda1),
            (587, 0xf7bba1c3),
            (631, 0x085dffd3),
            (676, 0x9610fa9e),
            (721, 0xb5b0980a),
        ],
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn exitus_training_matches_retail_180() -> Result<()> {
    compare_training(
        65860,
        8000,
        &[
            (1, 0x650298f7),
            (47, 0x4fbf0bb1),
            (91, 0x2699db04),
            (136, 0xb850df70),
            (182, 0xd1805417),
            (227, 0x5f1f7a01),
            (271, 0x1265cef2),
            (316, 0xa584e376),
            (362, 0x06bfb933),
            (407, 0xa8bea148),
            (451, 0x205046fa),
            (496, 0x680aab05),
            (542, 0x1f4b0725),
            (589, 0x98dce870),
            (632, 0x5559a36b),
            (683, 0x8cc8c1f8),
            (722, 0x0018984b),
        ],
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn bedtime_story_training_matches_retail_180() -> Result<()> {
    compare_training(
        65856,
        5020,
        &[
            (1, 0x7e524b16),
            (47, 0x56311c8a),
            (92, 0xc019513d),
            (136, 0x9a2da59d),
            (181, 0x4cec4a24),
            (227, 0x4782ffcb),
            (273, 0x8acd76d7),
            (316, 0x2db481f7),
            (361, 0xc30dd9f7),
            (409, 0x9a715245),
            (453, 0x67e9856d),
            (500, 0xa0de731a),
            (542, 0xfe5f6fc9),
            (586, 0x7f084282),
            (631, 0x7a6a1750),
            (678, 0x86f5c1a6),
            (721, 0xb769037c),
        ],
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn steel_works_training_matches_retail_180() -> Result<()> {
    compare_training(
        65857,
        11300,
        &[
            (1, 0x72aacc63),
            (47, 0x5a52c98d),
            (94, 0x63c1918f),
            (137, 0x95200918),
            (182, 0x9b574499),
            (227, 0x4d40a41f),
            (271, 0xa7a843bc),
            (316, 0x1a0fef43),
            (364, 0x0e306b97),
            (408, 0xfb72565f),
            (453, 0xc57d470d),
            (497, 0x800a1bb5),
            (541, 0xa05c247c),
            (586, 0x7fa482a3),
            (635, 0x073cf150),
            (679, 0xae2bb46a),
            (722, 0x4092fe7f),
        ],
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn malaria_training_matches_retail_180() -> Result<()> {
    compare_training(
        65858,
        9580,
        &[
            (1, 0x94ac86a2),
            (47, 0x927c2738),
            (94, 0x97b4d12d),
            (136, 0x625b3392),
            (182, 0xb0128b21),
            (226, 0x5e4a1804),
            (272, 0x13341cd1),
            (316, 0x1abf8b58),
            (362, 0xd373d017),
            (408, 0x5547eed5),
            (453, 0x1807aa9a),
            (500, 0xdbcee9e3),
            (543, 0x371899de),
            (587, 0x31c39676),
            (632, 0x2c99f03a),
            (677, 0x157c55ac),
            (721, 0x16699836),
        ],
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn eight_bit_training_matches_retail_180() -> Result<()> {
    compare_training(
        65859,
        8480,
        &[
            (1, 0xeae28e62),
            (47, 0xf79b1208),
            (94, 0x095a20b6),
            (137, 0x72c7f444),
            (187, 0x82c59b3f),
            (227, 0xeeb3c4fa),
            (280, 0x13f774dd),
            (316, 0xcc33bdd4),
            (365, 0x292cba32),
            (410, 0x7dbcf026),
            (455, 0x19d926c8),
            (500, 0x6158aa4d),
            (543, 0xf7ddd28f),
            (589, 0xfabf225b),
            (631, 0x5c24e60c),
            (678, 0x97753e44),
            (721, 0x91a90ce8),
        ],
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn eight_bit_guard_and_bot_teleports_match_retail_180() -> Result<()> {
    compare_recording(
        65859,
        6592,
        16,
        5056,
        &[
            (1, 0x9c776d1d),
            (375, 0xe5594739),
            (427, 0xdcb46551),
            (531, 0xb2b30db8),
            (956, 0xba3ba25c),
        ],
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn eight_bit_weapon_drop_and_guard_timer_match_retail_180() -> Result<()> {
    compare_recording(
        65859,
        6766,
        17,
        5032,
        &[
            (1704, 0x89b64267),
            (1783, 0x40de641a),
            (1864, 0x32ddec7b),
            (1945, 0x389218f7),
            (2026, 0xbd1ac175),
        ],
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn eight_bit_player_death_and_next_teleport_match_retail_180() -> Result<()> {
    compare_training(
        65859,
        5020,
        &[
            (1054, 0xc84c2aeb),
            (1058, 0xed9c0a36),
            (1064, 0x37fe53f4),
            (1076, 0x4b5646f7),
            (1100, 0xbe3ffe94),
            (1154, 0x6dcad5c2),
            (1267, 0x65b5af77),
        ],
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn exitus_vampire_death_and_early_revival_match_retail_180() -> Result<()> {
    compare_recording(
        65860,
        6592,
        16,
        5056,
        &[
            (1628, 0x90927661),
            (1629, 0xee0647fa),
            (1633, 0xb50de81e),
            (1640, 0x5ee63cae),
            (1647, 0x6f92f134),
            (1652, 0xdf75fce5),
            (1660, 0x5a18379e),
            (1668, 0x24752eb0),
            (1721, 0xbc25a216),
            (1750, 0xef916a03),
            (1757, 0x65b56432),
            (1775, 0xdcbae2b5),
            (1810, 0xf461475e),
            (1898, 0x9e13022f),
        ],
    )
}

#[test]
#[ignore = "requires original game assets and an offscreen GPU"]
fn exitus_mine_under_respawn_matches_retail_180() -> Result<()> {
    compare_recording(
        65860,
        6766,
        17,
        5032,
        &[
            (2256, 0x413577cd),
            (2257, 0x279c6dae),
            (2261, 0x57746c48),
            (2264, 0x77b51cb9),
            (2267, 0xd9f5a47e),
            (2270, 0x6c07e427),
            (2278, 0x27acef88),
            (2286, 0xc3ac3929),
            (2298, 0xaebe698e),
            (2303, 0x75077ec2),
            (2341, 0x076f9031),
            (2387, 0xdbf683cf),
            (2391, 0xb94ab744),
            (2392, 0xd0cb7175),
            (2396, 0x49720b2f),
            (2415, 0x15c809ac),
        ],
    )
}
