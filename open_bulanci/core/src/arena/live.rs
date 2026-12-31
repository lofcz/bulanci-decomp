use super::bots::{Program, Squad};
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
        Self::with_bots(settings, record, Program::load()?)
    }

    pub fn with_bots(settings: Settings, record: bool, policy: Program) -> Result<Self> {
        Self::start(settings, record, policy, None)
    }

    pub fn playtest(settings: Settings, test: super::content::Playtest) -> Result<Self> {
        Self::start(settings, false, Program::load()?, Some(test))
    }

    fn start(
        settings: Settings,
        record: bool,
        policy: Program,
        test: Option<super::content::Playtest>,
    ) -> Result<Self> {
        Ok(Self {
            arena: Arena::create(settings, test)?,
            commands: vec![Command::default(); settings.seats as usize],
            bots: Squad::new(policy, settings.bot_skill),
            changes: Vec::new(),
            recorder: record.then(|| Recorder::new(settings)),
        })
    }

    pub fn frame(&self) -> &Frame {
        &self.arena.frame
    }

    pub fn configure_bot(&mut self, id: u8, character: &str, skill: u16) -> Result<()> {
        self.bots.configure(&self.arena.frame, id, character, skill)
    }

    pub fn assign(&mut self, pilot: Pilot) -> Result<()> {
        self.arena.assign(&pilot)?;
        self.bots.reset(pilot.id);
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
        self.bots
            .try_command(&self.arena.frame, &mut self.commands)
            .map_err(|error| anyhow::anyhow!("bot script failed: {error}"))?;
        self.arena.step(&self.commands);
        if let Some(recorder) = &mut self.recorder {
            recorder.append(&self.arena.frame, &self.changes, &self.commands)?;
        }
        self.changes.clear();
        self.commands.fill(Command::default());
        Ok(&self.arena.frame)
    }

    pub fn recording(&self) -> bool {
        self.recorder.is_some()
    }

    pub fn finish(&mut self) -> Result<Option<Tape>> {
        self.recorder.take().map(Recorder::finish).transpose()
    }
}
