use super::super::{map::MAP_COUNT, MAX_PLAYERS};
use super::*;

const DURATION: u32 = 15 * HZ;
const PER_CALLER_DELAY: u32 = 120 * HZ;
const RETRY_DELAY: u32 = 300 * HZ;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoteCommand {
    #[default]
    None,
    Map(u8),
    Kick(u8),
    Yes,
    No,
}

impl VoteCommand {
    pub fn valid(self) -> bool {
        match self {
            Self::Map(id) => id < MAP_COUNT,
            Self::Kick(id) => (id as usize) < MAX_PLAYERS,
            _ => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cooldown {
    Player { id: u8, until: u32 },
    Issue { issue: VoteCommand, until: u32 },
}

impl Cooldown {
    fn expires_at(self) -> u32 {
        match self {
            Self::Player { until, .. } | Self::Issue { until, .. } => until,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vote {
    pub issue: VoteCommand,
    pub caller: u8,
    pub expires_at: u32,
    pub required: u8,
    count: u8,
    electorate: u128,
    approvals: u128,
    rejections: u128,
}

fn bit(id: u8) -> u128 {
    1u128.checked_shl(u32::from(id)).unwrap_or(0)
}

fn eligible(p: &Actor) -> bool {
    p.connected && !p.kicked && !p.bot
}

impl Vote {
    pub fn yes(&self) -> u8 {
        self.approvals.count_ones() as u8
    }

    pub fn no(&self) -> u8 {
        self.rejections.count_ones() as u8
    }

    pub fn eligible(&self, id: u8) -> bool {
        self.electorate & bit(id) != 0
    }

    pub fn voted(&self, id: u8) -> bool {
        self.eligible(id) && (self.approvals | self.rejections) & bit(id) != 0
    }

    pub fn count(&self) -> u8 {
        self.count
    }

    fn reachable(&self) -> bool {
        let available = self.approvals | (self.electorate & !self.rejections);
        available.count_ones() >= u32::from(self.required)
    }

    pub fn proposal(frame: &Frame, caller: u8, issue: VoteCommand) -> Option<Self> {
        let player = frame.player(caller)?;
        if !eligible(player)
            || !issue.valid()
            || frame.phase != Phase::Live
            || frame.objectives.vote.is_some()
            || frame.objectives.vote_locks.iter().any(|lock| {
                lock.expires_at() > frame.tick
                    && match *lock {
                        Cooldown::Player { id, .. } => id == caller,
                        Cooldown::Issue { issue: blocked, .. } => issue == blocked,
                    }
            })
        {
            return None;
        }
        let target = match issue {
            VoteCommand::Map(id) if id != frame.map => None,
            VoteCommand::Kick(id) if id != caller => {
                let subject = frame.player(id)?;
                if !eligible(subject) || player.team != subject.team {
                    return None;
                }
                Some(id)
            }
            _ => return None,
        };
        let electorate = frame
            .players
            .iter()
            .filter(|p| eligible(p) && (target.is_none() || p.team == player.team))
            .fold(0, |mask, p| mask | bit(p.id));
        let count = electorate.count_ones() as u8;
        let majority = count / 2 + 1;
        let required = if frame.mode == Mode::Competitive {
            if target.is_some() {
                majority.max(count - 1)
            } else {
                count
            }
        } else {
            majority
        };
        if target.is_some() && required >= count {
            return None;
        }
        Some(Self {
            issue,
            caller,
            expires_at: frame.tick + DURATION,
            required,
            count,
            electorate,
            approvals: bit(caller),
            rejections: target.map_or(0, bit),
        })
    }

    fn cast(&mut self, id: u8, vote: VoteCommand) {
        if self.eligible(id) && !self.voted(id) {
            match vote {
                VoteCommand::Yes => self.approvals |= bit(id),
                VoteCommand::No => self.rejections |= bit(id),
                _ => {}
            }
        }
    }
}

impl Objectives {
    pub(crate) fn handoff(&mut self, slot: u8) {
        self.radio.retain(|call| call.player != slot);
        self.vote_locks.retain(|lock| match *lock {
            Cooldown::Player { id, .. } => id != slot,
            Cooldown::Issue { issue, .. } => issue != VoteCommand::Kick(slot),
        });
        if let Some(vote) = &mut self.vote {
            vote.electorate &= !bit(slot);
        }
    }
}

pub(super) fn tick(frame: &mut Frame, commands: &[Command]) {
    frame
        .objectives
        .vote_locks
        .retain(|lock| lock.expires_at() > frame.tick);
    let vote = if let Some(mut vote) = frame.objectives.vote.take() {
        if matches!(vote.issue, VoteCommand::Kick(id) if !vote.eligible(id)) {
            emit(frame, ObjectiveEvent::VoteFailed(vote.issue));
            return;
        }
        if frame.tick < vote.expires_at {
            for (p, cmd) in frame.players.iter().zip(commands) {
                if eligible(p) {
                    vote.cast(p.id, cmd.vote);
                }
            }
        }
        vote
    } else {
        let Some(vote) = frame
            .players
            .iter()
            .zip(commands)
            .filter(|(_, cmd)| matches!(cmd.vote, VoteCommand::Map(_) | VoteCommand::Kick(_)))
            .find_map(|(p, cmd)| Vote::proposal(frame, p.id, cmd.vote))
        else {
            return;
        };
        frame.objectives.vote_locks.push(Cooldown::Player {
            id: vote.caller,
            until: frame.tick + PER_CALLER_DELAY,
        });
        emit(
            frame,
            ObjectiveEvent::VoteStarted {
                caller: vote.caller,
                issue: vote.issue,
            },
        );
        vote
    };
    let passed = vote.yes() >= vote.required;
    if !passed && frame.tick < vote.expires_at && vote.reachable() {
        frame.objectives.vote = Some(vote);
    } else if passed {
        emit(frame, ObjectiveEvent::VotePassed(vote.issue));
        match vote.issue {
            VoteCommand::Kick(id) => {
                let p = &mut frame.players[id as usize];
                p.kicked = true;
                p.connected = false;
                p.hp = 0;
                p.respawn_at = 0;
            }
            VoteCommand::Map(id) => {
                frame.objectives.next_map = Some(id);
                frame.phase = Phase::RoundOver;
                frame.phase_end = frame.tick + ROUND_BREAK;
            }
            _ => {}
        }
    } else {
        frame.objectives.vote_locks.push(Cooldown::Issue {
            issue: vote.issue,
            until: frame.tick + RETRY_DELAY,
        });
        emit(frame, ObjectiveEvent::VoteFailed(vote.issue));
    }
}
