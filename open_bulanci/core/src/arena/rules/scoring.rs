use super::*;
use std::cmp::Reverse;

#[cfg(test)]
mod tests;

const ASSIST_THRESHOLD: u32 = 40;
const ASSIST_POINTS: i32 = 1;
const KILL_POINTS: i32 = 2;
const CAPTURE_POINTS: i32 = 5;
const PLANT_POINTS: i32 = 2;
const CONTESTED_DEFUSE: i32 = 3;
const SAFE_DEFUSE: i32 = 1;
const DETONATION_POINTS: i32 = 1;

#[derive(Clone, Debug)]
struct Harm {
    attacker: u8,
    damage: u32,
}

#[derive(Clone, Debug, Default)]
struct Round {
    incoming: Vec<Harm>,
    kills: u16,
    damage: u32,
    captures: u16,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Scoring {
    players: Vec<Round>,
    planter: Option<u8>,
    defuser: Option<u8>,
}

impl Scoring {
    pub fn reset(&mut self, frame: &mut Frame) {
        self.planter = None;
        self.defuser = None;
        self.players.clear();
        for actor in &mut frame.players {
            actor.round_mvp = false;
        }
    }

    pub fn tally(&mut self, frame: &mut Frame) {
        self.players
            .resize_with(frame.players.len(), Round::default);
        for index in 0..frame.events.len() {
            match frame.events[index] {
                Event::Hit {
                    player,
                    victim,
                    damage,
                } => {
                    self.hit(frame, player, victim, u32::from(damage));
                }
                Event::Kill { killer, victim, .. } => self.kill(frame, killer, victim),
                Event::Objective(ObjectiveEvent::Captured { player }) => {
                    frame.players[player as usize].score += CAPTURE_POINTS;
                    self.players[player as usize].captures += 1;
                }
                Event::Objective(ObjectiveEvent::Planted { player, .. }) => {
                    self.planter = Some(player);
                    frame.players[player as usize].score += PLANT_POINTS;
                }
                Event::Objective(ObjectiveEvent::Defused { player }) => {
                    self.defuser = Some(player);
                    let attackers = frame.objectives.bomb.attackers;
                    let contested = frame
                        .players
                        .iter()
                        .any(|p| p.team == attackers && p.alive());
                    frame.players[player as usize].score += if contested {
                        CONTESTED_DEFUSE
                    } else {
                        SAFE_DEFUSE
                    };
                }
                Event::Objective(ObjectiveEvent::Detonated { .. }) => {
                    let attackers = frame.objectives.bomb.attackers;
                    for actor in &mut frame.players {
                        if actor.team == attackers
                            && (actor.alive() || self.planter == Some(actor.id))
                        {
                            actor.score += DETONATION_POINTS;
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn hit(&mut self, frame: &Frame, attacker: u8, victim: u8, damage: u32) {
        let (Some(shooter), Some(target)) = (frame.player(attacker), frame.player(victim)) else {
            return;
        };
        if shooter.allied(target) || damage == 0 {
            return;
        }
        self.players[attacker as usize].damage += damage;
        let incoming = &mut self.players[victim as usize].incoming;
        if let Some(record) = incoming.iter_mut().find(|r| r.attacker == attacker) {
            record.damage += damage;
        } else {
            incoming.push(Harm { attacker, damage });
        }
    }

    fn settle(&mut self, players: &mut [Actor], victim: usize, killer: Option<u8>) {
        let team = killer
            .and_then(|id| players.get(id as usize))
            .filter(|p| p.team != SOLO && p.team != players[victim].team)
            .map(|p| p.team);
        let mut most = ASSIST_THRESHOLD;
        let mut assister = None;
        for harm in self.players[victim].incoming.drain(..) {
            let actor = &mut players[harm.attacker as usize];
            actor.damage = actor.damage.saturating_add(harm.damage);
            if Some(actor.team) == team
                && Some(actor.id) != killer
                && actor.connected
                && !actor.kicked
                && harm.damage > most
            {
                most = harm.damage;
                assister = Some(actor.id);
            }
        }
        if let Some(id) = assister {
            let actor = &mut players[id as usize];
            actor.assists = actor.assists.saturating_add(1);
            actor.score += ASSIST_POINTS;
        }
    }

    fn kill(&mut self, frame: &mut Frame, killer: u8, victim: u8) {
        let Some(dead) = frame.players.get_mut(victim as usize) else {
            return;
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
        self.settle(&mut frame.players, victim as usize, Some(killer));
        let Some(scorer) = frame.players.get_mut(killer as usize) else {
            return;
        };
        if killer == victim || (team != SOLO && scorer.team == team) {
            scorer.score -= 1;
            return;
        }
        scorer.kills = scorer.kills.saturating_add(1);
        scorer.score += if frame.mode.team_play() {
            KILL_POINTS
        } else {
            1
        };
        self.players[killer as usize].kills += 1;
        if frame.mode == Mode::Tdm {
            let score = &mut frame.scores[scorer.team as usize];
            *score = score.saturating_add(1);
        }
    }

    pub fn finish(&mut self, frame: &mut Frame) {
        for victim in 0..self.players.len() {
            self.settle(&mut frame.players, victim, None);
        }
        let Some(winner) = frame.objectives.winner else {
            return;
        };
        let decisive = match frame.objectives.reason {
            Some(EndReason::Forfeit) => return,
            Some(EndReason::Defused) => self.defuser,
            Some(EndReason::Detonated) => self.planter,
            _ => None,
        };
        let best = frame
            .players
            .iter_mut()
            .filter(|actor| {
                let stats = &self.players[actor.id as usize];
                let won = if frame.mode.team_play() {
                    actor.team == winner
                } else {
                    actor.id == winner
                };
                actor.connected
                    && !actor.kicked
                    && won
                    && (Some(actor.id) == decisive
                        || stats.captures > 0
                        || stats.kills > 0
                        || stats.damage > 0)
            })
            .max_by_key(|actor| {
                let stats = &self.players[actor.id as usize];
                (
                    Some(actor.id) == decisive,
                    stats.captures,
                    stats.kills,
                    stats.damage,
                    Reverse(actor.id),
                )
            });
        if let Some(actor) = best {
            actor.mvps = actor.mvps.saturating_add(1);
            actor.round_mvp = true;
        }
    }
}
