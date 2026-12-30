use super::*;

const RETURN_DELAY: u32 = 30 * HZ;
const CAPTURE_BONUS: i32 = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flag {
    pub pos: Point,
    pub carrier: Option<u8>,
    pub return_at: u32,
}

impl Flag {
    pub(super) fn at(pos: Point) -> Self {
        Self {
            pos,
            ..Self::default()
        }
    }

    pub fn home(&self) -> bool {
        self.carrier.is_none() && self.return_at == 0
    }
}

pub(super) fn tick(frame: &mut Frame) {
    for team in 0..2 {
        update(frame, team);
    }
    for team in 0..2 {
        let own = frame.objectives.flags[team];
        let enemy = frame.objectives.flags[1 - team];
        if let Some(player) = enemy.carrier {
            if own.home() && near(frame.map(), own.pos, enemy.pos, TOUCH_RADIUS) {
                frame.players[player as usize].score += CAPTURE_BONUS;
                frame.scores[team] = frame.scores[team].saturating_add(1);
                frame.objectives.flags[1 - team] = Flag::at(frame.map().flags[1 - team]);
                emit(frame, ObjectiveEvent::Captured { player });
            }
        }
    }
}

fn update(frame: &mut Frame, team: usize) {
    let map = frame.map();
    let mut flag = frame.objectives.flags[team];
    if let Some(player) = flag.carrier {
        let p = &frame.players[player as usize];
        flag.pos = p.pos;
        if p.alive() {
            frame.objectives.flags[team] = flag;
            return;
        }
        flag.pos.z = map.floor(flag.pos);
        flag.carrier = None;
        flag.return_at = frame.tick + RETURN_DELAY;
        emit(frame, ObjectiveEvent::FlagDropped { player });
    }
    if !flag.home()
        && (frame.tick >= flag.return_at
            || frame.players.iter().any(|p| {
                p.team as usize == team && p.alive() && near(map, p.pos, flag.pos, TOUCH_RADIUS)
            }))
    {
        flag = Flag::at(map.flags[team]);
        emit(frame, ObjectiveEvent::FlagReturned { team: team as u8 });
    }
    if let Some(p) = frame
        .players
        .iter()
        .filter(|p| {
            p.team as usize != team && p.alive() && near(map, p.pos, flag.pos, TOUCH_RADIUS)
        })
        .min_by_key(|p| p.pos.distance_squared(flag.pos))
    {
        flag.pos = p.pos;
        flag.carrier = Some(p.id);
        flag.return_at = 0;
        emit(frame, ObjectiveEvent::FlagTaken { player: p.id });
    }
    frame.objectives.flags[team] = flag;
}
