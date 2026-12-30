use super::{EngineSimulation, MAX_ACTORS};
use crate::Player;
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
    pub fn for_player(id: u8) -> [Self; 3] {
        [Self::Actions(id), Self::Movement(id), Self::Weapon(id)]
    }

    pub fn player_id(self) -> u8 {
        match self {
            Self::Actions(id) | Self::Movement(id) | Self::Weapon(id) => id,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct TimerOrder {
    registrations: usize,
    player_order: Vec<u8>,
    pub before_level: Vec<ActorTimer>,
}

impl TimerOrder {
    pub fn active(&self) -> bool {
        !self.player_order.is_empty()
    }

    pub fn actor_ids(&self, players: &[Player]) -> impl Iterator<Item = u8> + use<> {
        let mut ids = [None; MAX_ACTORS];
        let unregistered = players
            .iter()
            .map(|p| p.id)
            .filter(|id| !self.player_order.contains(id))
            .take(players.len().saturating_sub(self.player_order.len()));
        for (slot, id) in ids
            .iter_mut()
            .zip(self.player_order.iter().copied().chain(unregistered))
        {
            *slot = Some(id);
        }
        ids.into_iter().flatten()
    }

    pub fn valid_for(&self, players: &[Player]) -> bool {
        let owns = |id| players.iter().any(|p| p.id == id);
        self.player_order.len() <= players.len()
            && self
                .player_order
                .iter()
                .enumerate()
                .all(|(i, &id)| owns(id) && !self.player_order[..i].contains(&id))
            && self.before_level.iter().enumerate().all(|(i, timer)| {
                owns(timer.player_id()) && !self.before_level[..i].contains(timer)
            })
    }

    pub fn register_player(&mut self, id: u8) {
        self.remove_player(id);
        self.player_order.push(id);
        for timer in ActorTimer::for_player(id) {
            if self.registrations >= MENU_TIMER_CLIENTS - ARENA_TIMER_CLIENTS {
                self.before_level.push(timer);
            }
            self.registrations = self.registrations.saturating_add(1);
        }
    }

    pub fn remove_player(&mut self, id: u8) {
        self.player_order.retain(|&actor| actor != id);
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
        self.timers.registrations = self.timers.registrations.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatch_keeps_its_order_when_actors_leave_and_rejoin() {
        let mut game = EngineSimulation::new();
        game.add_player(0, 0, 100, 100);
        game.add_player(125, 3, 250, 150);
        game.insert_players();
        game.add_player(32, 0, 300, 180);
        let pending = game.timers.actor_ids(&game.state.players);
        game.remove_player(125);
        game.add_player(125, 3, 400, 180);
        assert!(pending.eq([0, 125, 32]));
        assert!(game.timers.actor_ids(&game.state.players).eq([0, 32, 125]));
        assert!(game.timers.valid_for(&game.state.players));
    }

    #[test]
    fn snapshots_reject_duplicate_and_unowned_timers() {
        let mut game = EngineSimulation::new();
        game.add_player(0, 1, 200, 200);
        game.add_player(1, 2, 400, 200);
        game.insert_players();
        game.timers.replace_weapon(1);
        assert!(game.validate().is_ok());
        game.timers.player_order[0] = 1;
        assert!(game.validate().is_err());
        game.timers.player_order[0] = 0;
        game.timers.before_level.push(ActorTimer::Weapon(1));
        assert!(game.validate().is_err());
        game.timers.before_level.pop();
        game.timers.before_level.push(ActorTimer::Actions(32));
        assert!(game.validate().is_err());
    }
}
