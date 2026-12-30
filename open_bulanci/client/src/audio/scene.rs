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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum MenuCue {
    RadioPress = 14,
    IconClick = 20,
    Play = 28,
    VolumePreview = 30,
}

impl MenuCue {
    pub(crate) fn duration_ms(self, assets: &RetailAssets) -> Option<u64> {
        self.clip(assets).map(Pcm::duration_ms)
    }

    pub(super) fn clip(self, assets: &RetailAssets) -> Option<Pcm<'_>> {
        Pcm::bank(assets, DEFAULT_BANK, self as usize)
    }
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

fn firing_cue(world: &WorldState, event: GameEvent) -> Option<(u8, Cue)> {
    match event {
        GameEvent::Empty { player } => Some((
            player,
            sample(Sample::PistolEmpty, actor_pan(world, player)),
        )),
        GameEvent::Fired { player, weapon } => {
            let sound = match weapon {
                Weapon::Pistol => Sample::PistolFire,
                Weapon::Shotgun => Sample::ShotgunFire,
                _ => return None,
            };
            Some((player, sample(sound, actor_pan(world, player))))
        }
        GameEvent::WeaponMarker {
            player,
            weapon,
            marker,
        } => {
            let sound = match weapon {
                Weapon::MachineGun if marker < 3 => Effect::MachineGunFire,
                Weapon::MachineGun => Effect::MachineGunEnd,
                Weapon::RocketLauncher if marker == 0 => Effect::RocketFire,
                _ => return None,
            };
            Some((player, effect(sound, actor_pan(world, player))))
        }
        _ => None,
    }
}

fn play_cue(
    audio: &AudioManager,
    assets: &RetailAssets,
    pack: Option<&RetailAssets>,
    cue: Cue,
) -> Option<Voice> {
    match cue {
        Cue::Pause => audio.pause_match(music(assets, PAUSE_MUSIC)),
        Cue::Resume => audio.resume_match(),
        Cue::Music(id) => {
            if let Some(bytes) = music(assets.level_owner(pack, id), id) {
                audio.play_bg_music_at_percent(bytes, 100);
            } else {
                audio.output.stop_music();
            }
        }
        Cue::Sample { bank, index, pan } => {
            let owner = assets.level_owner(pack, bank);
            return audio.play_voice(Pcm::bank(owner, bank, index)?, pan);
        }
    }
    None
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

enum SlotSound {
    Effect,
    Shot,
}

fn slot_pan(world: &WorldState, level: &LevelState, slot: u8, sound: SlotSound) -> i32 {
    let Some(view) = level.view_at_slot(slot) else {
        return actor_pan(world, slot);
    };
    let center = if matches!(sound, SlotSound::Effect) && view.kind == ViewKind::Obstacle {
        view.collision
            .filter(|_| view.is_visible())
            .map_or(0, |bounds| view.x.saturating_add(bounds.center().x))
    } else {
        view.x.saturating_add(view.width / 2)
    };
    pan(center)
}

fn quip_base(player: &Player) -> usize {
    if player.is_vampire() {
        38
    } else {
        1 + player.quip_index() as usize * 3
    }
}

#[derive(Default)]
struct Speech {
    death: Option<Voice>,
    victim: Option<Voice>,
    attacker: Option<Voice>,
    pending_attacker: Option<u8>,
}

#[derive(Default, PartialEq, Eq)]
enum ArenaPhase {
    #[default]
    Playing,
    Closing,
    Closed,
}

struct FirePreview {
    tick: u64,
    event: GameEvent,
    voice: Option<Voice>,
}

#[derive(Default)]
pub struct MatchAudio {
    tick: Option<u64>,
    level: u32,
    track: u32,
    paused: bool,
    replay_paused: bool,
    phase: ArenaPhase,
    countdown: Option<u8>,
    effects: Vec<Voice>,
    previewed: Vec<FirePreview>,
    speech: BTreeMap<u8, Speech>,
}

impl MatchAudio {
    pub(crate) fn synchronize(&mut self, world: &WorldState) {
        self.effects.clear();
        if self.level != world.level_id
            || self.phase != ArenaPhase::Playing
            || world.round.finished
            || self.tick.is_some_and(|last| last > world.tick)
        {
            self.previewed.clear();
        } else if world.tick > 1 {
            self.confirm_previews(world);
        }
        self.speech.clear();
        self.level = world.level_id;
        if world.tick > 1 {
            self.tick = Some(world.tick);
        } else if self.tick.is_some_and(|last| last > world.tick) {
            self.tick = None;
        }
        if !world.round.finished && self.phase == ArenaPhase::Closing {
            self.phase = ArenaPhase::Playing;
        }
    }

    pub(crate) fn set_replay_transport(&mut self, audio: &AudioManager, paused: bool, seek: bool) {
        if seek {
            *self = Self::default();
            audio.reset_music(paused);
        } else {
            audio.set_replay_paused(paused);
        }
        self.replay_paused = paused;
    }

    fn close(&mut self) -> bool {
        if self.phase == ArenaPhase::Closed {
            return false;
        }
        self.phase = ArenaPhase::Closed;
        self.previewed.clear();
        self.track = 0;
        self.effects.clear();
        self.speech.clear();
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
        self.dispatch(world, level, countdown, |cue| {
            play_cue(audio, assets, pack, cue)
        });
    }

    pub(crate) fn predict_fire(
        &mut self,
        audio: &AudioManager,
        assets: &RetailAssets,
        pack: Option<&RetailAssets>,
        world: &WorldState,
        locals: &[u8],
    ) {
        self.preview_fire(world, locals, |cue| play_cue(audio, assets, pack, cue));
    }

    fn was_previewed(&self, tick: u64, event: GameEvent) -> bool {
        self.previewed
            .iter()
            .any(|preview| preview.tick == tick && preview.event == event)
    }

    fn confirm_previews(&mut self, world: &WorldState) {
        self.previewed.retain_mut(|preview| {
            if preview.tick == world.tick && world.events.contains(&preview.event) {
                self.effects.extend(preview.voice.take());
            }
            preview.tick > world.tick
        });
    }

    fn preview_fire(
        &mut self,
        world: &WorldState,
        locals: &[u8],
        mut emit: impl FnMut(Cue) -> Option<Voice>,
    ) {
        if self.phase != ArenaPhase::Playing
            || self.paused
            || self.tick.is_some_and(|last| last >= world.tick)
        {
            return;
        }
        for &event in &world.events {
            if let Some((player, cue)) = firing_cue(world, event) {
                if locals.contains(&player) && !self.was_previewed(world.tick, event) {
                    self.previewed.push(FirePreview {
                        tick: world.tick,
                        event,
                        voice: emit(cue),
                    });
                }
            }
        }
    }

    fn dispatch(
        &mut self,
        world: &WorldState,
        level: Option<&LevelState>,
        countdown: Option<u8>,
        mut emit: impl FnMut(Cue) -> Option<Voice>,
    ) {
        let cues = self.schedule(world, level, countdown, |index, pan| {
            emit(Cue::Sample {
                bank: DEFAULT_BANK,
                index,
                pan,
            })
        });
        for cue in cues {
            self.effects.extend(emit(cue));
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
                replay_paused: self.replay_paused,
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
        self.effects.retain(|voice| !voice.finished());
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
        if self.tick.is_some_and(|last| last > world.tick) {
            return cues;
        }
        if !self.replay_paused {
            self.advance_voices(world, &mut play_voice);
        }
        let repeated = self.tick.replace(world.tick) == Some(world.tick);
        if repeated || self.replay_paused {
            return cues;
        }
        let at = |id| actor_pan(world, id);
        for &event in &world.events {
            match event {
                GameEvent::Fired { .. }
                | GameEvent::Empty { .. }
                | GameEvent::WeaponMarker { .. } => {
                    if !self.was_previewed(world.tick, event) {
                        if let Some((_, cue)) = firing_cue(world, event) {
                            cues.push(cue);
                        }
                    }
                }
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
                GameEvent::Reloaded { player } => cues.push(sample(Sample::Reload, at(player))),
                GameEvent::Teleport { player } => cues.push(sample(Sample::Teleport, at(player))),
                GameEvent::Death {
                    victim,
                    attacker,
                    flags,
                    weapon,
                } => {
                    let speech = self.speech.entry(victim).or_default();
                    speech.attacker = None;
                    if flags & BLAST != 0 {
                        speech.pending_attacker = None;
                        self.attacker_quip(world, attacker, &mut play_voice);
                    } else {
                        let index = if weapon == Some(Weapon::Shotgun) {
                            Sample::ShotgunDeath
                        } else {
                            Sample::Death
                        };
                        speech.pending_attacker = Some(attacker);
                        self.effects.extend(speech.death.take());
                        speech.death = play_voice(index as usize, at(victim));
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
        self.confirm_previews(world);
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
                            pan: slot_pan(world, level, slot, SlotSound::Effect),
                        });
                    }
                    LevelEffect::Shot { flags, slot, .. } => {
                        let sound = match flags & 0xf0 {
                            0x10 => Sample::PistolFire,
                            0x20 => Sample::ShotgunFire,
                            0x40 => Sample::PistolEmpty,
                            _ => continue,
                        };
                        cues.push(sample(sound, slot_pan(world, level, slot, SlotSound::Shot)));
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
        let mut replies = Vec::new();
        self.speech.retain(|&id, speech| {
            let Some(player) = actor(world, id) else {
                return false;
            };
            if speech.attacker.as_ref().is_some_and(Voice::finished) {
                speech.attacker = None;
            }
            if speech.victim.as_ref().is_some_and(Voice::finished) {
                speech.victim = None;
                replies.extend(speech.pending_attacker.take());
            }
            if speech.death.as_ref().is_some_and(Voice::finished) {
                speech.death = None;
                self.effects.extend(speech.victim.take());
                speech.victim = play(quip_base(player) + 2, actor_pan(world, id));
            }
            speech.death.is_some() || speech.victim.is_some() || speech.attacker.is_some()
        });
        for id in replies {
            self.attacker_quip(world, id, play);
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
        let speech = self.speech.entry(id).or_default();
        if speech.attacker.is_none() {
            speech.attacker = play(quip_base(p) + 1, actor_pan(world, id));
        }
    }
}
