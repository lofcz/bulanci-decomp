use anyhow::Result;
use bulanci_core::engine::{EngineSimulation, ROUND_END_SOUND_MS};
use bulanci_core::levels::{LevelRuntime, LevelState};
use bulanci_core::WorldState;
use std::time::Duration;

pub(crate) struct Ending {
    pub simulation: EngineSimulation,
    pub level: LevelState,
    runtime: LevelRuntime,
    remaining: Duration,
    pending: Duration,
}

impl Drop for Ending {
    fn drop(&mut self) {
        if let Err(error) = self.runtime.shutdown(&mut self.level, &mut self.simulation) {
            eprintln!("Level shutdown failed: {error:#}");
        }
    }
}

impl Ending {
    pub fn new(simulation: &EngineSimulation, level: &LevelState) -> Result<Self> {
        Self::with_duration(simulation, level, ROUND_END_SOUND_MS)
    }

    pub fn with_duration(
        simulation: &EngineSimulation,
        level: &LevelState,
        delay_ms: u64,
    ) -> Result<Self> {
        Ok(Self {
            simulation: simulation.closing_animation(),
            level: level.clone(),
            runtime: LevelRuntime::restore(level)?,
            remaining: Duration::from_millis(delay_ms),
            pending: Duration::ZERO,
        })
    }

    pub fn next_step(&self) -> Duration {
        Duration::from_millis(u64::from(self.simulation.next_tick_ms()))
            .saturating_sub(self.pending)
    }

    pub fn advance(
        &mut self,
        delta: Duration,
        mut on_tick: impl FnMut(&WorldState, &LevelState),
    ) -> Result<bool> {
        if self.remaining.is_zero() {
            return Ok(false);
        }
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
                .step(&mut self.level, &mut self.simulation, &[], frame)?;
            on_tick(&self.simulation.state, &self.level);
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
        let mut ending = Ending::new(&simulation, &level)?;
        assert!(!ending.advance(Duration::from_millis(50), |_, _| {})?);
        assert!(ending
            .simulation
            .state
            .teleports
            .iter()
            .any(|t| t.player_id == 125));
        assert_eq!(ending.simulation.state.bonuses.len(), 1);
        assert!(ending.simulation.state.round.finished);
        assert!(!ending.advance(Duration::from_millis(670), |_, _| {})?);
        assert!(ending.advance(Duration::from_millis(1), |_, _| {})?);
        let mut delayed = Ending::new(&simulation, &level)?;
        let mut frames = Vec::new();
        assert!(delayed.advance(Duration::from_secs(2), |world, level| {
            frames.push((world.tick, level.now_ms));
        })?);
        assert_eq!(frames.len(), 43);
        assert_eq!(frames.last(), Some(&(43, 716)));
        assert!(!delayed.advance(Duration::from_secs(1), |_, _| unreachable!())?);
        assert_eq!(delayed.simulation, ending.simulation);
        assert_eq!(simulation, recording);
        Ok(())
    }
}
