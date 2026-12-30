use super::map::Map;
use super::{Actor, Command, Event, Frame, Mode, Phase, Point, Weapon, HZ, SOLO};
use serde::{Deserialize, Serialize};

mod bomb;
pub mod economy;
mod flags;
mod radio;
mod royale;
mod spawn;
mod vote;

pub use bomb::{Bomb, BOMB_TIMER, DEFUSE_TICKS, KIT_TICKS, PLANT_TICKS, SITE_RADIUS};
pub use flags::Flag;
pub(crate) use radio::valid_radio;
pub use radio::{Callout, Radio, RADIO_LIFETIME};
pub use royale::{Supply, Zone};
pub use vote::{Cooldown, Vote, VoteCommand};

const RESPAWN_DELAY: u32 = 3 * HZ;
const FLAG_REINFORCEMENTS: u32 = 6 * HZ;
const TEAM_TIME_LIMIT: u32 = 600 * HZ;
const FREEZE_TIME: u32 = 3 * HZ;
const ROUND_TIME: u32 = 115 * HZ;
const ROUND_BREAK: u32 = 3 * HZ;
const TOUCH_RADIUS: i32 = 30;
const TOUCH_HEIGHT: i32 = 20;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Objectives {
    pub flags: [Flag; 2],
    pub bomb: Bomb,
    pub zone: Zone,
    pub supplies: Vec<Supply>,
    pub vote: Option<Vote>,
    pub next_map: Option<u8>,
    pub winner: Option<u8>,
    pub reason: Option<EndReason>,
    pub vote_locks: Vec<Cooldown>,
    pub radio: Vec<Callout>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EndReason {
    Eliminated,
    Time,
    Captures,
    Kills,
    Detonated,
    Defused,
    Forfeit,
    Draw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectiveEvent {
    VoteStarted {
        caller: u8,
        issue: VoteCommand,
    },
    VotePassed(VoteCommand),
    VoteFailed(VoteCommand),
    FlagTaken {
        player: u8,
    },
    FlagDropped {
        player: u8,
    },
    FlagReturned {
        team: u8,
    },
    Captured {
        player: u8,
    },
    BombTaken {
        player: u8,
    },
    BombDropped {
        player: u8,
    },
    Planted {
        player: u8,
        site: u8,
    },
    Defused {
        player: u8,
    },
    Detonated {
        site: u8,
    },
    ZoneClosed {
        stage: u8,
    },
    SupplyTaken {
        player: u8,
        weapon: Weapon,
    },
    RoundStarted {
        round: u16,
    },
    RoundEnded {
        winner: Option<u8>,
        reason: EndReason,
    },
}

#[derive(Clone, Debug, Default)]
pub struct Rules {
    accounts: economy::Ledger,
    radio_held: u128,
}

pub const fn default_limit(mode: Mode) -> u16 {
    match mode {
        Mode::BattleRoyale => 600,
        Mode::Competitive => 16,
        Mode::Ctf => 3,
        Mode::Tdm => 50,
        Mode::Lives => 3,
    }
}

fn distance(a: Point, b: Point) -> i64 {
    let dx = i64::from(a.x) - i64::from(b.x);
    let dy = i64::from(a.y) - i64::from(b.y);
    dx * dx + dy * dy
}

fn near(map: &Map, a: Point, b: Point, radius: i32) -> bool {
    a.z.abs_diff(b.z) <= TOUCH_HEIGHT as u32
        && distance(a, b) <= i64::from(radius).pow(2)
        && map.clear(
            Point::new(a.x, a.y, a.z + TOUCH_HEIGHT),
            Point::new(b.x, b.y, b.z + TOUCH_HEIGHT),
        )
}

fn emit(frame: &mut Frame, event: ObjectiveEvent) {
    frame.events.push(Event::Objective(event));
}

#[cfg(test)]
mod tests;

impl Rules {
    pub fn init(&mut self, frame: &mut Frame) {
        frame.objectives = Objectives::default();
        frame.round = 1;
        frame.scores = [0; 2];
        if frame.limit == 0 {
            frame.limit = default_limit(frame.mode);
        }
        for player in &mut frame.players {
            player.cash = 0;
            player.kills = 0;
            player.deaths = 0;
            player.score = 0;
            player.lives = if frame.mode == Mode::Lives {
                frame.limit
            } else {
                1
            };
            player.team = if frame.mode.team_play() {
                player.id % 2
            } else {
                SOLO
            };
        }
        match frame.mode {
            Mode::Ctf => frame.objectives.flags = frame.map().flags.map(Flag::at),
            Mode::BattleRoyale => royale::prepare(frame),
            _ => {}
        }
        begin_round(frame, &mut self.accounts);
    }

    pub fn before(&mut self, frame: &mut Frame, commands: &[Command]) {
        match frame.phase {
            Phase::Finished => return,
            Phase::RoundOver if frame.tick >= frame.phase_end => {
                if let Some(id) = frame.objectives.next_map {
                    frame.map = id;
                    self.init(frame);
                } else {
                    frame.round += 1;
                    begin_round(frame, &mut self.accounts);
                }
            }
            Phase::Warmup if frame.tick >= frame.phase_end => {
                frame.phase = Phase::Live;
                frame.phase_end = frame.tick + ROUND_TIME;
                emit(frame, ObjectiveEvent::RoundStarted { round: frame.round });
            }
            _ => {}
        }
        vote::tick(frame, commands);
        radio::tick(frame, commands, &mut self.radio_held);
        if economy::enabled(frame) {
            self.accounts.shop(frame, commands);
        }
        if frame.phase == Phase::Live {
            match frame.mode {
                Mode::Competitive => bomb::use_action(frame, commands),
                Mode::Tdm | Mode::Ctf | Mode::Lives => spawn::respawns(frame),
                Mode::BattleRoyale => {}
            }
        }
    }

    pub fn after(&mut self, frame: &mut Frame) {
        if frame.phase != Phase::Live {
            return;
        }
        match frame.mode {
            Mode::BattleRoyale => royale::tick(frame),
            Mode::Competitive => bomb::resolve(frame),
            Mode::Ctf => flags::tick(frame),
            Mode::Tdm | Mode::Lives => {}
        }
        score_kills(frame);
        if economy::enabled(frame) {
            self.accounts.settle(frame);
        }
        match frame.mode {
            Mode::Competitive => {}
            Mode::Ctf | Mode::Tdm => score_limit(frame),
            Mode::Lives | Mode::BattleRoyale => last_survivor(frame),
        }
    }
}

fn begin_round(frame: &mut Frame, accounts: &mut economy::Ledger) {
    frame.objectives.radio.clear();
    frame.ordnance.clear();
    frame.smokes.clear();
    frame.broken_lights = 0;
    frame.objectives.winner = None;
    frame.objectives.reason = None;
    if frame.mode == Mode::Competitive {
        let attackers = u8::from(frame.round >= frame.limit && frame.limit > 1);
        let freeze = if economy::enabled(frame) {
            if frame.round == 1 || attackers != frame.objectives.bomb.attackers {
                accounts.new_half(frame);
            }
            economy::BUY_TICKS
        } else {
            FREEZE_TIME
        };
        frame.objectives.bomb = Bomb {
            attackers,
            ..Bomb::default()
        };
        frame.phase = Phase::Warmup;
        frame.phase_end = frame.tick + freeze;
    } else {
        frame.phase = Phase::Live;
        frame.phase_end = match frame.mode {
            Mode::BattleRoyale => frame.objectives.zone.deadline,
            Mode::Ctf | Mode::Tdm => frame.tick + TEAM_TIME_LIMIT,
            _ => 0,
        };
    }
    spawn::start(frame);
    if frame.mode == Mode::Competitive {
        bomb::assign(frame);
    }
}

fn score_kills(frame: &mut Frame) {
    for event in &frame.events {
        let Event::Kill { killer, victim, .. } = *event else {
            continue;
        };
        let Some(dead) = frame.players.get_mut(victim as usize) else {
            continue;
        };
        dead.deaths = dead.deaths.saturating_add(1);
        let team = dead.team;
        if frame.mode == Mode::Lives {
            dead.lives = dead.lives.saturating_sub(1);
        }
        if matches!(frame.mode, Mode::Ctf | Mode::Tdm)
            || (frame.mode == Mode::Lives && dead.lives > 0)
        {
            let ready = frame.tick + RESPAWN_DELAY;
            dead.respawn_at = if frame.mode == Mode::Ctf {
                ready + frame.phase_end.saturating_sub(ready) % FLAG_REINFORCEMENTS
            } else {
                ready
            };
        } else {
            dead.lives = 0;
        }
        let Some(scorer) = frame.players.get_mut(killer as usize) else {
            continue;
        };
        if killer == victim || (team != SOLO && scorer.team == team) {
            scorer.score -= 1;
        } else {
            scorer.kills = scorer.kills.saturating_add(1);
            scorer.score += 1;
            if frame.mode == Mode::Tdm {
                let score = &mut frame.scores[scorer.team as usize];
                *score = score.saturating_add(1);
            }
        }
    }
}

fn last_survivor(frame: &mut Frame) {
    let mut remaining = frame
        .players
        .iter()
        .filter(|p| p.alive() || (p.connected && !p.kicked && p.lives > 0 && p.respawn_at > 0));
    let winner = remaining.next().map(|p| p.id);
    if remaining.next().is_none() {
        finish(frame, winner, EndReason::Eliminated, false);
    }
}

fn score_limit(frame: &mut Frame) {
    let mut connected = [false; 2];
    for p in frame.players.iter().filter(|p| p.connected && !p.kicked) {
        connected[p.team as usize] = true;
    }
    let [red, blue] = frame.scores;
    if connected != [true, true] {
        let winner = connected
            .iter()
            .position(|&occupied| occupied)
            .map(|i| i as u8);
        finish(frame, winner, EndReason::Forfeit, false);
    } else if red.max(blue) >= frame.limit || frame.tick >= frame.phase_end {
        let reason = if red.max(blue) < frame.limit {
            EndReason::Time
        } else if frame.mode == Mode::Ctf {
            EndReason::Captures
        } else {
            EndReason::Kills
        };
        let winner = (red != blue).then_some(u8::from(blue > red));
        finish(frame, winner, reason, false);
    }
}

fn finish(frame: &mut Frame, winner: Option<u8>, reason: EndReason, more_rounds: bool) {
    frame.objectives.radio.clear();
    let reason = if winner.is_none() {
        EndReason::Draw
    } else {
        reason
    };
    frame.objectives.winner = winner;
    frame.objectives.reason = Some(reason);
    emit(frame, ObjectiveEvent::RoundEnded { winner, reason });
    if more_rounds {
        frame.phase = Phase::RoundOver;
        frame.phase_end = frame.tick + ROUND_BREAK;
    } else {
        frame.phase = Phase::Finished;
        frame.phase_end = frame.tick;
        frame.objectives.vote = None;
    }
}

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        const PCG_MULTIPLIER: u64 = 6364136223846793005;
        const PCG_INCREMENT: u64 = 1442695040888963407;
        self.0 = self
            .0
            .wrapping_mul(PCG_MULTIPLIER)
            .wrapping_add(PCG_INCREMENT);
        (((self.0 >> 32) * n as u64) >> 32) as usize
    }
}
