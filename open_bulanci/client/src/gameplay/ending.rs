use anyhow::Result;
use bulanci_core::engine::EngineSimulation;
use bulanci_core::levels::{LevelRuntime, LevelState};
use bulanci_core::FrameInputs;
use std::time::Duration;

pub(crate) struct Ending {
    pub simulation: EngineSimulation,
    pub level: LevelState,
    runtime: LevelRuntime,
    held: [Option<FrameInputs>; 4],
    remaining: Duration,
    pending: Duration,
}

impl Ending {
    pub fn new(simulation: &EngineSimulation, level: &LevelState, delay_ms: u64) -> Result<Self> {
        let held = std::array::from_fn(|i| simulation.player(i as u8).map(|p| p.previous_input));
        Ok(Self {
            simulation: simulation.closing_animation(),
            level: level.clone(),
            runtime: LevelRuntime::restore(level)?,
            held,
            remaining: Duration::from_millis(delay_ms),
            pending: Duration::ZERO,
        })
    }

    pub fn advance(&mut self, delta: Duration) -> Result<bool> {
        self.pending += delta.min(self.remaining);
        self.remaining = self.remaining.saturating_sub(delta);
        loop {
            let frame = self.simulation.next_tick_ms();
            let step = Duration::from_millis(u64::from(frame));
            if self.pending < step {
                break;
            }
            self.pending -= step;
            self.runtime
                .step(&mut self.level, &mut self.simulation, &self.held, frame)?;
        }
        Ok(self.remaining.is_zero())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bulanci_core::RoundRules;
    #[test]
    fn closing_frames_leave_the_recording_unchanged() -> Result<()> {
        let mut simulation = EngineSimulation::new();
        simulation.add_player(0, 0, 124, 235);
        simulation.start_round(RoundRules::training(), 7240);
        let (_, level) = LevelRuntime::load(65856, 7240, &mut simulation)?;
        simulation.player_mut(125).unwrap().bot.teleport_ms = 25;
        simulation.state.round.next_bonus_ms = 25;
        simulation.end_round();
        let recording = simulation.clone();
        let mut ending = Ending::new(&simulation, &level, 100)?;
        assert!(!ending.advance(Duration::from_millis(50))?);
        assert!(ending
            .simulation
            .state
            .teleports
            .iter()
            .any(|t| t.player_id == 125));
        assert_eq!(ending.simulation.state.bonuses.len(), 1);
        assert!(ending.simulation.state.round.finished);
        assert!(ending.advance(Duration::from_millis(50))?);
        let mut delayed = Ending::new(&simulation, &level, 100)?;
        assert!(delayed.advance(Duration::from_millis(600))?);
        assert_eq!(delayed.simulation, ending.simulation);
        assert_eq!(simulation, recording);
        Ok(())
    }
}
