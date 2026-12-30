use super::EngineSimulation;
use serde::{Deserialize, Serialize};

const MENU_TIMER_CLIENTS: usize = 15;
const ARENA_TIMER_CLIENTS: usize = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum ActorTimer {
    Actions(u8),
    Movement(u8),
    Weapon(u8),
}

impl ActorTimer {
    pub fn player_id(self) -> u8 {
        match self {
            Self::Actions(id) | Self::Movement(id) | Self::Weapon(id) => id,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct TimerOrder {
    registrations: usize,
    pub before_level: Vec<ActorTimer>,
}

impl TimerOrder {
    pub fn register_player(&mut self, id: u8) {
        self.remove_player(id);
        for timer in [
            ActorTimer::Actions(id),
            ActorTimer::Movement(id),
            ActorTimer::Weapon(id),
        ] {
            if self.registrations + ARENA_TIMER_CLIENTS >= MENU_TIMER_CLIENTS {
                self.before_level.push(timer);
            }
            self.registrations += 1;
        }
    }

    pub fn remove_player(&mut self, id: u8) {
        self.before_level.retain(|timer| timer.player_id() != id);
    }

    pub fn replace_weapon(&mut self, id: u8) {
        let weapon = ActorTimer::Weapon(id);
        self.before_level.retain(|&timer| timer != weapon);
        self.before_level.push(weapon);
    }
}

impl EngineSimulation {
    pub(crate) fn register_animation_timer(&mut self) {
        self.timers.registrations += 1;
    }
}
