use super::{
    output::Voice,
    samples::{music, Pcm},
    AudioManager,
};
use crate::arena::RetailAssets;
use bulanci_core::{
    levels::{LevelEffect, LevelState, ViewKind},
    BonusKind, GameEvent, Player, Weapon, WorldState,
};
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

const DEFAULT_BANK: u32 = 0x10004;
const EFFECTS_BANK: u32 = 0x10003;
const PAUSE_MUSIC: u32 = 0x1014b;
const BLAST: u8 = 0x80;

#[derive(Clone, Copy)]
#[repr(usize)]
enum Sample {
    ShotgunFire = 13,
    ShotgunPickup = 15,
    Reload = 16,
    StartStop = 17,
    Countdown = 18,
    PistolEmpty = 19,
    PistolFire = 21,
    ShotgunDeath = 22,
    Death = 23,
    Score = 29,
    VolumePreview = 30,
    TimeBonus = 31,
    Invisibility = 32,
    UnlimitedAmmo = 33,
    OpponentBonus = 34,
    Invulnerability = 35,
    Teleport = 36,
}

#[derive(Clone, Copy)]
#[repr(usize)]
enum Effect {
    MinePickup = 0,
    Explosion = 1,
    MachineGunPickup = 2,
    MachineGunFire = 3,
    MachineGunEnd = 4,
    RocketPickup = 5,
    RocketFire = 7,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cue {
    Music(u32),
    Pause,
    Resume,
    Sample { bank: u32, index: usize, pan: i32 },
}

pub(super) fn volume_preview(assets: &RetailAssets) -> Option<Pcm<'_>> {
    Pcm::bank(assets, DEFAULT_BANK, Sample::VolumePreview as usize)
}

fn sample(index: Sample, pan: i32) -> Cue {
    Cue::Sample {
        bank: DEFAULT_BANK,
        index: index as usize,
        pan,
    }
}

fn effect(index: Effect, pan: i32) -> Cue {
    Cue::Sample {
        bank: EFFECTS_BANK,
        index: index as usize,
        pan,
    }
}

fn pan(center: i32) -> i32 {
    center.clamp(0, 800) * 3000 / 800 - 1500
}

fn actor(world: &WorldState, id: u8) -> Option<&Player> {
    world.players.iter().find(|p| p.id == id)
}

fn actor_pan(world: &WorldState, id: u8) -> i32 {
    actor(world, id).map_or(0, |p| pan(p.bounds().center().x))
}

fn slot_pan(world: &WorldState, level: &LevelState, slot: u8) -> i32 {
    let Some(view) = level.view_at_slot(slot) else {
        return actor_pan(world, slot);
    };
    if view.kind == ViewKind::Obstacle {
        view.world_collision()
            .map_or(0, |bounds| pan(bounds.center().x))
    } else {
        pan(view.x.saturating_add(view.width / 2))
    }
}

fn quip_base(player: &Player) -> usize {
    if player.is_vampire() {
        38
    } else {
        1 + player.quip_index() as usize * 3
    }
}

#[derive(Clone, Copy)]
enum Reply {
    Victim { victim: u8, attacker: u8 },
    Attacker(u8),
}

#[derive(Default, PartialEq, Eq)]
enum ArenaPhase {
    #[default]
    Playing,
    Closing,
    Closed,
}

#[derive(Default)]
pub struct MatchAudio {
    tick: Option<u64>,
    level: u32,
    track: u32,
    paused: bool,
    phase: ArenaPhase,
    countdown: Option<u8>,
    pending: Vec<(Voice, Reply)>,
    speaking: BTreeMap<u8, Voice>,
}

impl MatchAudio {
    fn close(&mut self) -> bool {
        if self.phase == ArenaPhase::Closed {
            return false;
        }
        self.phase = ArenaPhase::Closed;
        self.track = 0;
        self.pending.clear();
        self.speaking.clear();
        true
    }

    pub(crate) fn finish_playback(&mut self, audio: &AudioManager) {
        if self.close() {
            audio.stop_music();
        }
    }

    pub(crate) fn show_score(&mut self, audio: &AudioManager, assets: &RetailAssets) {
        if self.close() {
            audio.stop_music();
            if let Some(pcm) = Pcm::bank(assets, DEFAULT_BANK, Sample::Score as usize) {
                audio.output.play_pcm_track(pcm, 0);
            }
        }
    }

    pub(crate) fn update_closing(
        &mut self,
        audio: &AudioManager,
        assets: &RetailAssets,
        pack: Option<&RetailAssets>,
        world: &WorldState,
        level: &LevelState,
    ) {
        self.update(audio, assets, pack, world, Some(level), None);
    }

    pub fn update(
        &mut self,
        audio: &AudioManager,
        assets: &RetailAssets,
        pack: Option<&RetailAssets>,
        world: &WorldState,
        level: Option<&LevelState>,
        countdown: Option<u8>,
    ) {
        let play_voice = |index, pan| {
            let pcm = Pcm::bank(assets, DEFAULT_BANK, index)?;
            audio.play_voice(pcm, pan)
        };
        for cue in self.schedule(world, level, countdown, play_voice) {
            match cue {
                Cue::Pause => audio.pause_match(assets.resource(PAUSE_MUSIC).and_then(music)),
                Cue::Resume => audio.resume_match(),
                Cue::Music(id) => {
                    if let Some(bytes) = assets.level_owner(pack, id).resource(id).and_then(music) {
                        audio.play_bg_music_at_percent(bytes, 100);
                    } else {
                        audio.stop_music();
                    }
                }
                Cue::Sample { bank, index, pan } => {
                    let owner = assets.level_owner(pack, bank);
                    if let Some(pcm) = Pcm::bank(owner, bank, index) {
                        audio.play_sample(pcm, pan);
                    }
                }
            }
        }
    }

    fn schedule(
        &mut self,
        world: &WorldState,
        level: Option<&LevelState>,
        countdown: Option<u8>,
        mut play_voice: impl FnMut(usize, i32) -> Option<Voice>,
    ) -> Vec<Cue> {
        let mut cues = Vec::new();
        if self.level != world.level_id
            || (self.phase == ArenaPhase::Closed && !world.round.finished)
        {
            *self = Self {
                level: world.level_id,
                ..Default::default()
            };
        }
        if self.phase == ArenaPhase::Closed {
            return cues;
        }
        let paused = world.round.paused && !world.round.finished;
        if self.paused != paused {
            self.paused = paused;
            cues.push(if paused { Cue::Pause } else { Cue::Resume });
        }
        if paused {
            return cues;
        }
        if self.countdown != countdown {
            self.countdown = countdown;
            match countdown {
                Some(1..=3) => cues.push(sample(Sample::Countdown, 0)),
                Some(4) => cues.push(sample(Sample::StartStop, 0)),
                _ => {}
            }
        }
        if countdown.is_some() {
            return cues;
        }
        let track = level.map_or(0, |l| l.music);
        if self.track != track {
            self.track = track;
            cues.push(Cue::Music(track));
        }
        if world.round.finished && self.phase == ArenaPhase::Playing {
            self.phase = ArenaPhase::Closing;
            cues.push(sample(Sample::StartStop, 0));
        }
        self.advance_voices(world, &mut play_voice);
        if self.tick.is_some_and(|last| last >= world.tick) {
            return cues;
        }
        self.tick = Some(world.tick);
        let at = |id| actor_pan(world, id);
        for &event in &world.events {
            match event {
                GameEvent::Fired { player, weapon } => match weapon {
                    Weapon::Pistol => cues.push(sample(Sample::PistolFire, at(player))),
                    Weapon::Shotgun => cues.push(sample(Sample::ShotgunFire, at(player))),
                    _ => {}
                },
                GameEvent::WeaponMarker {
                    player,
                    weapon,
                    marker,
                } => match weapon {
                    Weapon::MachineGun => cues.push(effect(
                        if marker < 3 {
                            Effect::MachineGunFire
                        } else {
                            Effect::MachineGunEnd
                        },
                        at(player),
                    )),
                    Weapon::RocketLauncher if marker == 0 => {
                        cues.push(effect(Effect::RocketFire, at(player)))
                    }
                    _ => {}
                },
                GameEvent::Pickup { player, weapon } => match weapon {
                    Weapon::Shotgun => cues.push(sample(Sample::ShotgunPickup, at(player))),
                    Weapon::Mine => cues.push(effect(Effect::MinePickup, at(player))),
                    Weapon::MachineGun => cues.push(effect(Effect::MachineGunPickup, at(player))),
                    Weapon::RocketLauncher => cues.push(effect(Effect::RocketPickup, at(player))),
                    _ => {}
                },
                GameEvent::BonusPickup { player, kind } => {
                    let index = match (player, kind) {
                        (0, BonusKind::Time) => Sample::TimeBonus,
                        (0, BonusKind::Invisibility) => Sample::Invisibility,
                        (0, BonusKind::UnlimitedAmmo) => Sample::UnlimitedAmmo,
                        (0, BonusKind::Invulnerability) => Sample::Invulnerability,
                        _ => Sample::OpponentBonus,
                    };
                    cues.push(sample(index, at(player)));
                }
                GameEvent::Empty { player } => cues.push(sample(Sample::PistolEmpty, at(player))),
                GameEvent::Reloaded { player } => cues.push(sample(Sample::Reload, at(player))),
                GameEvent::Teleport { player } => cues.push(sample(Sample::Teleport, at(player))),
                GameEvent::Death {
                    victim,
                    attacker,
                    flags,
                    weapon,
                } => {
                    self.speaking.remove(&victim);
                    if flags & BLAST != 0 {
                        self.attacker_quip(world, attacker, &mut play_voice);
                    } else {
                        let index = if weapon == Some(Weapon::Shotgun) {
                            Sample::ShotgunDeath
                        } else {
                            Sample::Death
                        };
                        if let Some(voice) = play_voice(index as usize, at(victim)) {
                            self.pending
                                .push((voice, Reply::Victim { victim, attacker }));
                        }
                    }
                }
                GameEvent::Respawn { player } => {
                    if let Some(p) = actor(world, player) {
                        cues.push(Cue::Sample {
                            bank: DEFAULT_BANK,
                            index: quip_base(p),
                            pan: at(player),
                        });
                    }
                }
                GameEvent::Explosion { pos } => {
                    cues.push(effect(Effect::Explosion, pan(pos.x.saturating_add(50))))
                }
                GameEvent::Countdown { seconds: 1..=5 } => cues.push(sample(Sample::Countdown, 0)),
                _ => {}
            }
        }
        if let Some(level) = level {
            for event in &level.effects {
                match *event {
                    LevelEffect::Sound { index, slot } if index >= 0 => {
                        let bank = if level.sound_bank == 0 {
                            DEFAULT_BANK
                        } else {
                            level.sound_bank
                        };
                        cues.push(Cue::Sample {
                            bank,
                            index: index as usize,
                            pan: slot_pan(world, level, slot),
                        });
                    }
                    LevelEffect::Shot { flags, slot, .. } => {
                        let sound = match flags & 0xf0 {
                            0x10 => Sample::PistolFire,
                            0x20 => Sample::ShotgunFire,
                            0x40 => Sample::PistolEmpty,
                            _ => continue,
                        };
                        cues.push(sample(sound, slot_pan(world, level, slot)));
                    }
                    _ => {}
                }
            }
        }
        cues
    }

    fn advance_voices(
        &mut self,
        world: &WorldState,
        play: &mut impl FnMut(usize, i32) -> Option<Voice>,
    ) {
        self.speaking.retain(|_, voice| !voice.finished());
        if self.pending.is_empty() {
            return;
        }
        let mut replies = Vec::new();
        self.pending.retain(|(voice, reply)| {
            if voice.finished() {
                replies.push(*reply);
                false
            } else {
                true
            }
        });
        for reply in replies {
            match reply {
                Reply::Victim { victim, attacker } => {
                    if let Some(p) = actor(world, victim) {
                        if let Some(voice) = play(quip_base(p) + 2, actor_pan(world, victim)) {
                            self.pending.push((voice, Reply::Attacker(attacker)));
                        }
                    }
                }
                Reply::Attacker(id) => self.attacker_quip(world, id, play),
            }
        }
    }

    fn attacker_quip(
        &mut self,
        world: &WorldState,
        id: u8,
        play: &mut impl FnMut(usize, i32) -> Option<Voice>,
    ) {
        let Some(p) = actor(world, id).filter(|p| p.is_alive) else {
            return;
        };
        if self.speaking.contains_key(&id) {
            return;
        }
        if let Some(voice) = play(quip_base(p) + 1, actor_pan(world, id)) {
            self.speaking.insert(id, voice);
        }
    }
}
