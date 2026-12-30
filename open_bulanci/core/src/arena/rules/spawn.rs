use super::super::combat::{HEIGHT, RADIUS};
use super::*;

pub(super) fn start(frame: &mut Frame) {
    let map = &*frame.level();
    let economy = economy::enabled(frame);
    let mut drops = if frame.mode.team_play() {
        Vec::new()
    } else {
        map.drops.clone()
    };
    let mut rng = Random(frame.seed);
    for end in (1..drops.len()).rev() {
        drops.swap(end, rng.below(end + 1));
    }
    for p in &mut frame.players {
        p.respawn_at = 0;
        if !p.connected || p.kicked {
            p.hp = 0;
            continue;
        }
        let side = p.team ^ frame.objectives.bomb.attackers;
        let slot = usize::from(p.id);
        let pos = if p.team == SOLO {
            drops[slot]
        } else {
            map.spawns[side as usize]
                .get(slot / 2)
                .copied()
                .unwrap_or(map.drops[slot])
        };
        if economy {
            economy::spawn(p, pos, frame.tick);
        } else {
            p.spawn(pos, frame.tick);
        }
        if frame.mode == Mode::Competitive {
            p.lives = 1;
        }
        if side == 1 && p.team != SOLO {
            p.aim.x = p.pos.x - (p.aim.x - p.pos.x).abs();
        } else if p.team != SOLO {
            p.aim.x = p.pos.x + (p.aim.x - p.pos.x).abs();
        }
        if frame.mode == Mode::BattleRoyale {
            royale::equip(p);
        }
    }
}

pub(super) fn respawns(frame: &mut Frame) {
    let map = &*frame.level();
    for slot in 0..frame.players.len() {
        let p = &frame.players[slot];
        if p.respawn_at == 0 || p.respawn_at > frame.tick || !p.connected || p.kicked || p.alive() {
            continue;
        }
        let team = p.team;
        let pos = if team == SOLO {
            best_spawn(&frame.players, &map.drops, team)
        } else {
            best_spawn(&frame.players, &map.spawns[team as usize], team)
                .or_else(|| best_spawn(&frame.players, &map.drops, team))
        };
        if let Some(pos) = pos {
            frame.players[slot].spawn(pos, frame.tick);
        } else {
            frame.players[slot].respawn_at = frame.tick + HZ / 4;
        }
    }
}

fn best_spawn(players: &[Actor], candidates: &[Point], team: u8) -> Option<Point> {
    candidates
        .iter()
        .copied()
        .filter_map(|pos| {
            let mut nearest = i64::MAX;
            for player in players.iter().filter(|player| player.alive()) {
                let d = distance(pos, player.pos);
                if d < i64::from(2 * RADIUS).pow(2) && pos.z.abs_diff(player.pos.z) < HEIGHT as u32
                {
                    return None;
                }
                if team == SOLO || player.team != team {
                    nearest = nearest.min(d);
                }
            }
            Some((pos, nearest))
        })
        .max_by_key(|(_, nearest)| *nearest)
        .map(|(pos, _)| pos)
}
