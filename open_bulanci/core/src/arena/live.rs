use super::bots::Squad;
use super::tape::{Recorder, Tape};
use super::{Arena, Command, Frame, Pilot, Settings};
use anyhow::{ensure, Result};

pub struct Match {
    arena: Arena,
    commands: Vec<Command>,
    bots: Squad,
    changes: Vec<Pilot>,
    recorder: Option<Recorder>,
}

impl Match {
    pub fn new(settings: Settings, record: bool) -> Result<Self> {
        Ok(Self {
            arena: Arena::new(settings)?,
            commands: vec![Command::default(); settings.seats as usize],
            bots: Squad::default(),
            changes: Vec::new(),
            recorder: record.then(|| Recorder::new(settings)),
        })
    }

    pub fn frame(&self) -> &Frame {
        &self.arena.frame
    }

    pub fn assign(&mut self, pilot: Pilot) -> Result<()> {
        self.arena.assign(&pilot)?;
        self.commands[usize::from(pilot.id)] = Command::default();
        self.changes.retain(|p| p.id != pilot.id);
        self.changes.push(pilot);
        Ok(())
    }

    pub fn set(&mut self, id: u8, command: Command) -> Result<()> {
        ensure!(
            command.valid()
                && self
                    .frame()
                    .player(id)
                    .is_some_and(|p| !p.bot && p.connected),
            "invalid player command"
        );
        self.commands[usize::from(id)] = command;
        Ok(())
    }

    pub fn step(&mut self) -> Result<&Frame> {
        self.bots.command(&self.arena.frame, &mut self.commands);
        self.arena.step(&self.commands);
        if let Some(recorder) = &mut self.recorder {
            recorder.append(&self.arena.frame, &self.changes, &self.commands)?;
        }
        self.changes.clear();
        self.commands.fill(Command::default());
        Ok(&self.arena.frame)
    }

    pub fn finish(&mut self) -> Result<Option<Tape>> {
        self.recorder.take().map(Recorder::finish).transpose()
    }
}
