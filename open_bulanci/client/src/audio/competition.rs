mod landmarks;
mod response;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod material_tests;

use super::{
    output::Voice,
    scene::{Effect, MenuCue, Sample, DEFAULT_BANK, EFFECTS_BANK},
    AudioManager, Pcm,
};
use crate::arena::RetailAssets;
use bulanci_core::arena::{
    combat::{aim_at, HEIGHT},
    map::Material,
    net::{Sound, SoundKind, SNAPSHOT_INTERVAL},
    rules::{ObjectiveEvent, BOMB_TIMER, RADIO_LIFETIME},
    steps::{Step, Surface},
    Event, Frame, Mode, Phase, Point, Radio, Weapon, HZ,
};
use std::f32::consts::FRAC_PI_4;

const MAX_VOICES: usize = 24;
const MAX_COPIES: usize = 4;
const MAX_STARTS: usize = 8;
const FULL_PAN: i32 = 1500;
const EAR_HEIGHT: Point = Point::new(0, 0, HEIGHT / 2);
const CLOSE_RANGE: i32 = 384;
const BEEP_RANGE: i32 = 896;

#[derive(Default)]
pub(super) struct ArenaAudio {
    last: Option<(u64, Mode, u8, u32)>,
    track: Option<u32>,
    voices: Vec<(Voice, Cue)>,
    pending: Vec<Cue>,
    scratch: Vec<u8>,
}

impl AudioManager {
    pub(crate) fn stop_arena(&self) {
        let mut audio = self.competition.borrow_mut();
        if audio.track.take().is_some() {
            self.output.stop_music();
        }
        audio.last = None;
        audio.voices.clear();
        audio.pending.clear();
        audio.scratch.clear();
    }

    pub(crate) fn arena_frame(
        &self,
        assets: &RetailAssets,
        frame: &Frame,
        extra: &[Sound],
        ear: Point,
        yaw: f32,
    ) {
        let mut audio = self.competition.borrow_mut();
        let previous = audio
            .last
            .replace((frame.seed, frame.mode, frame.map, frame.tick));
        let track = frame.map().interactions.music;
        if track != audio.track {
            audio.track = track;
            if let Some(bytes) = track.and_then(|id| super::samples::music(assets, id)) {
                self.play_bg_music_at_percent(bytes, 100);
            } else {
                self.output.stop_music();
            }
        }
        if !self.effects_active() || self.match_paused.get() {
            audio.voices.clear();
            return;
        }
        let last = match previous {
            Some((seed, mode, map, tick))
                if (seed, mode, map) == (frame.seed, frame.mode, frame.map)
                    && tick <= frame.tick =>
            {
                if tick == frame.tick {
                    return;
                }
                Some(tick)
            }
            _ => {
                audio.voices.clear();
                frame.tick.checked_sub(1)
            }
        };
        let listener = Listener { frame, ear, yaw };
        audio.voices.retain(|(voice, _)| !voice.finished());
        for &event in &frame.events {
            if let Some(cue) = listener
                .landmark_event(event)
                .filter(|cue| cue.clip.load(assets).is_some())
                .or_else(|| listener.event(event))
            {
                audio.queue(cue);
            }
        }
        let last_heard = if previous.is_none() {
            frame.tick.checked_sub(SNAPSHOT_INTERVAL)
        } else {
            last
        };
        listener.landmarks(&mut audio, last_heard);
        if let Some(cue) = listener.radio(last_heard) {
            audio.queue(cue);
        }
        for &sound in extra {
            if sound.tick <= frame.tick && last_heard.is_none_or(|tick| sound.tick > tick) {
                if let Some(cue) = listener.hidden(sound) {
                    audio.queue(cue);
                }
            }
        }
        if let Some(cue) = listener.clock(last) {
            audio.queue(cue);
        }
        audio.play(self, assets);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
impl AudioManager {
    pub(crate) fn idle_arena() -> Self {
        Self::with_output(super::Output::idle())
    }

    pub(crate) fn arena_mix(&self) -> (usize, Vec<u8>) {
        let audio = self.competition.borrow();
        (audio.voices.len(), audio.scratch.clone())
    }
}

impl ArenaAudio {
    fn queue(&mut self, cue: Cue) {
        if let Some(same) = self.pending.iter_mut().find(|other| {
            other.same_sound(cue) && other.pan.abs_diff(cue.pan) < (FULL_PAN / 3) as u32
        }) {
            if cue.priority() > same.priority() {
                *same = cue;
            }
        } else if self.pending.len() < MAX_STARTS {
            self.pending.push(cue);
        } else if let Some(quietest) = self.pending.iter_mut().min_by_key(|sound| sound.priority())
        {
            if cue.priority() > quietest.priority() {
                *quietest = cue;
            }
        }
    }

    fn play(&mut self, manager: &AudioManager, assets: &RetailAssets) {
        self.pending
            .sort_unstable_by_key(|cue| std::cmp::Reverse(cue.priority()));
        let overlap = self.voices.len() + self.pending.len();
        let headroom = (2. / overlap.max(2) as f32).sqrt();
        for cue in self.pending.drain(..) {
            let copies = self
                .voices
                .iter()
                .filter(|(_, other)| other.same_sound(cue))
                .count();
            if copies >= MAX_COPIES || self.voices.len() >= MAX_VOICES {
                let Some((index, (_, quietest))) = self
                    .voices
                    .iter()
                    .enumerate()
                    .filter(|(_, (_, other))| copies < MAX_COPIES || other.same_sound(cue))
                    .min_by_key(|(_, (_, other))| other.priority())
                else {
                    continue;
                };
                if quietest.priority() > cue.priority() {
                    continue;
                }
                self.voices.remove(index);
            }
            let Some(sample) = cue.clip.load(assets) else {
                continue;
            };
            let mut mixed = cue;
            mixed.gain *= headroom;
            let texture = cue
                .texture
                .and_then(|(clip, gain)| Some((clip.load(assets)?, gain)));
            let pcm = mixed.render(sample, texture, &mut self.scratch);
            if let Some(voice) = manager.play_voice(pcm, cue.pan) {
                self.voices.push((voice, cue));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Clip {
    bank: u32,
    index: usize,
}

impl Clip {
    fn load(self, assets: &RetailAssets) -> Option<Pcm<'_>> {
        Pcm::bank(assets, self.bank, self.index)
    }
}

fn sample(index: Sample) -> Cue {
    Cue::new(Clip {
        bank: DEFAULT_BANK,
        index: index as usize,
    })
}

fn effect(index: Effect) -> Cue {
    Cue::new(Clip {
        bank: EFFECTS_BANK,
        index: index as usize,
    })
}

#[derive(Clone, Copy)]
struct Cue {
    clip: Clip,
    texture: Option<(Clip, f32)>,
    response: response::Response,
    pitch: u32,
    max_ms: u32,
    gain: f32,
    pan: i32,
    muffled: bool,
    high_pass: bool,
    announcement: bool,
}

impl Cue {
    fn new(clip: Clip) -> Self {
        Self {
            clip,
            texture: None,
            response: response::Response::default(),
            pitch: 100,
            max_ms: 1600,
            gain: 0.6,
            pan: 0,
            muffled: false,
            high_pass: false,
            announcement: false,
        }
    }

    fn tune(mut self, pitch_percent: u32, max_ms: u32) -> Self {
        self.pitch = pitch_percent;
        self.max_ms = max_ms;
        self
    }

    fn bright(mut self) -> Self {
        self.high_pass = true;
        self
    }

    fn announce(mut self) -> Self {
        self.announcement = true;
        self
    }

    fn priority(self) -> u16 {
        (self.gain * 255.) as u16 + if self.announcement { 256 } else { 0 }
    }

    fn same_sound(self, other: Self) -> bool {
        self.clip == other.clip
            && self.texture == other.texture
            && self.pitch == other.pitch
            && self.response == other.response
            && self.high_pass == other.high_pass
    }

    fn pan(mut self, right: f32, volume: f32) -> Self {
        self.pan = (right.clamp(-1., 1.) * FULL_PAN as f32).round() as i32;
        self.gain *= volume;
        self
    }

    fn render<'a>(
        self,
        pcm: Pcm<'_>,
        texture: Option<(Pcm<'_>, f32)>,
        output: &'a mut Vec<u8>,
    ) -> Pcm<'a> {
        let rate = (pcm.rate * self.pitch / 100).clamp(8000, 192000);
        let layer = texture.map(|track| self.response.mix(track, rate));
        let duration = pcm
            .frames()
            .max(layer.as_ref().map_or(0, response::Layer::len));
        let frames = duration.min((rate * self.max_ms / 1000) as usize);
        let fade = (rate / 80) as usize;
        output.clear();
        output.reserve(frames * 2);
        let mut bass = 0.;
        let mut low = 0.;
        for i in 0..frames {
            let mut value = response::at(pcm, i);
            if let Some(track) = &layer {
                value += track.sample(i);
            }
            if self.high_pass {
                bass += (value - bass) * 0.38;
                value -= bass;
            }
            if self.muffled {
                low += (value - low) * 0.16;
                value = low;
            }
            let remaining = frames - i - 1;
            let ramp = remaining.min(fade) as f32 / fade as f32;
            let level = value * self.gain * ramp;
            let crest = level.abs() - 26_000.;
            let sample = if crest > 0. {
                level.signum() * (26_000. + 6_700. * crest / (6_700. + crest))
            } else {
                level
            } as i16;
            output.extend_from_slice(&sample.to_le_bytes());
        }
        Pcm {
            samples: output.as_slice(),
            rate,
            channels: 1,
        }
    }
}

fn footstep(step: Step) -> Cue {
    let (pitch, length, volume, texture) = match step.surface {
        Surface::Stone => (
            92,
            116,
            0.50,
            Some((sample(Sample::ShotgunPickup).clip, 0.42)),
        ),
        Surface::Wood => (
            80,
            146,
            0.45,
            Some((sample(Sample::ShotgunDeath).clip, 0.40)),
        ),
        Surface::Metal => (
            102,
            122,
            0.50,
            Some((sample(Sample::PistolEmpty).clip, 0.53)),
        ),
        Surface::Fabric => (71, 96, 0.32, None),
        Surface::Soil => (
            85,
            156,
            0.55,
            Some((
                Clip {
                    bank: DEFAULT_BANK,
                    index: MenuCue::RadioPress as usize,
                },
                1.6,
            )),
        ),
    };
    let mut cue = sample(Sample::Death).tune(pitch + u32::from(step.right) * 5, length);
    cue.gain *= if step.light { volume * 0.4 } else { volume };
    cue.texture = texture;
    cue
}

fn debris(material: Material) -> Cue {
    use Material::*;
    match material {
        Glass => sample(Sample::Reload)
            .tune(182, 365)
            .bright()
            .texture(sample(Sample::PistolEmpty), 0.62, 16, 167)
            .scatter(57, 134),
        Steel => sample(Sample::Reload)
            .tune(88, 440)
            .texture(effect(Effect::MachineGunEnd), 0.36, 4, 102)
            .scatter(26, 74),
        Tile => sample(Sample::ShotgunPickup)
            .tune(137, 280)
            .bright()
            .texture(sample(Sample::Reload), 0.47, 11, 144)
            .scatter(51, 101),
        Stone => {
            sample(Sample::Death)
                .tune(68, 238)
                .texture(effect(Effect::Explosion), 0.31, 2, 103)
        }
        Brick => effect(Effect::MachineGunEnd)
            .tune(81, 360)
            .texture(sample(Sample::ShotgunPickup), 0.52, 4, 83)
            .scatter(37, 103),
        Timber => sample(Sample::ShotgunPickup)
            .tune(72, 320)
            .texture(sample(Sample::ShotgunDeath), 0.43, 7, 96)
            .scatter(41, 118),
        Canvas => sample(Sample::ShotgunDeath).tune(139, 176).bright(),
        Carpet => sample(Sample::Death).tune(77, 185),
        Grass => sample(Sample::Teleport).tune(156, 162).bright(),
        Sand => effect(Effect::RocketFire).tune(108, 205).bright(),
    }
}

fn combat_cue(kind: SoundKind) -> Cue {
    use Weapon::*;
    match kind {
        SoundKind::Shot(Pistol) => {
            sample(Sample::PistolFire).texture(sample(Sample::PistolEmpty), 0.15, 68, 109)
        }
        SoundKind::Shot(Shotgun) => {
            sample(Sample::ShotgunFire).texture(sample(Sample::ShotgunPickup), 0.32, 164, 87)
        }
        SoundKind::Shot(MachineGun) => {
            effect(Effect::MachineGunFire).texture(sample(Sample::PistolEmpty), 0.14, 42, 137)
        }
        SoundKind::Shot(Rocket) => {
            effect(Effect::RocketFire).texture(sample(Sample::ShotgunFire), 0.27, 0, 68)
        }
        SoundKind::Shot(Mine) => effect(Effect::MinePickup),
        SoundKind::Shot(Detonator) => sample(Sample::PistolEmpty),
        SoundKind::Shot(Sniper) => sample(Sample::ShotgunFire).tune(72, 1400).texture(
            effect(Effect::Explosion),
            0.33,
            5,
            95,
        ),
        SoundKind::Shot(Flash) => effect(Effect::RocketPickup).tune(133, 129).bright(),
        SoundKind::Shot(Smoke) => effect(Effect::RocketPickup).tune(103, 172),
        SoundKind::Shot(Explosive) => effect(Effect::RocketPickup).tune(90, 187),
        SoundKind::Blast(Flash) => sample(Sample::PistolFire).tune(138, 150).bright(),
        SoundKind::Blast(Smoke) => effect(Effect::RocketFire).tune(83, 1500).bright(),
        SoundKind::Blast(Explosive) => effect(Effect::Explosion)
            .tune(87, 1300)
            .texture(sample(Sample::ShotgunDeath), 0.28, 24, 80)
            .scatter(109, 196),
        SoundKind::Blast(_) => effect(Effect::Explosion),
        SoundKind::Portal => sample(Sample::Teleport),
        SoundKind::Dash => {
            sample(Sample::Teleport)
                .tune(75, 165)
                .texture(sample(Sample::Death), 0.29, 5, 84)
        }
        SoundKind::Light => sample(Sample::Reload).tune(171, 230).bright(),
        SoundKind::Break(material) => debris(material),
        SoundKind::Step => footstep(Step {
            surface: Surface::Fabric,
            right: false,
            light: false,
        }),
    }
}

struct Listener<'a> {
    frame: &'a Frame,
    ear: Point,
    yaw: f32,
}

impl Listener<'_> {
    fn actor(&self, id: u8) -> Option<Point> {
        self.frame.player(id).filter(|p| p.visible).map(aim_at)
    }

    fn direction(&self, pos: Point, distance: f32) -> f32 {
        let delta = pos - self.ear;
        let (s, c) = self.yaw.sin_cos();
        (delta.x as f32 * c + delta.y as f32 * s) / distance.max(HEIGHT as f32)
    }

    fn spatial(&self, mut cue: Cue, pos: Point, range: i32) -> Option<Cue> {
        let path = self.frame.terrain().acoustics(self.ear, pos, range)?;
        let distance = path.distance as f32;
        let right = self.direction(pos, distance);
        let fraction = distance / path.range as f32;
        cue.muffled = path.muffled || fraction > 0.75;
        Some(cue.pan(
            right,
            (1. - fraction) * if path.muffled { 0.72 } else { 1. },
        ))
    }

    fn radio(&self, last: Option<u32>) -> Option<Cue> {
        let tick = self.frame.tick;
        let call = self
            .frame
            .objectives
            .radio
            .iter()
            .filter(|call| {
                let sent = call.expires.saturating_sub(RADIO_LIFETIME);
                sent <= tick && tick - sent < HZ / 2 && last.is_none_or(|t| sent > t)
            })
            .max_by_key(|call| (call.kind == Radio::Danger, call.expires))?;
        let click = Cue::new(Clip {
            bank: DEFAULT_BANK,
            index: MenuCue::RadioPress as usize,
        });
        let cue = match call.kind {
            Radio::Mark => click.tune(97, 122),
            Radio::Danger => {
                let mut alert = sample(Sample::Countdown).tune(127, 165);
                alert.texture = Some((click.clip, 0.6));
                alert
            }
        };
        let distance = self.ear.distance_squared(call.pos).isqrt() as f32;
        Some(
            cue.announce()
                .pan(0.65 * self.direction(call.pos, distance), 0.55),
        )
    }

    fn hidden(&self, sound: Sound) -> Option<Cue> {
        if sound.strength == 0 {
            return None;
        }
        let right = match sound.bearing {
            0..=7 => (f32::from(sound.bearing) * FRAC_PI_4 - self.yaw).cos(),
            Sound::CENTER => 0.,
            _ => return None,
        };
        let mut cue = combat_cue(sound.kind);
        cue.muffled = sound.strength < 64;
        Some(cue.pan(right, f32::from(sound.strength) / 255.))
    }

    fn event(&self, event: Event) -> Option<Cue> {
        let (kind, pos) = match event {
            Event::Shot { weapon, from, .. } => (SoundKind::Shot(weapon), from),
            Event::Blast { weapon, pos } => (SoundKind::Blast(weapon), pos),
            Event::Impact(hit) => {
                let kind = SoundKind::Break(hit.material);
                if hit.broken {
                    return self.spatial(combat_cue(kind), hit.pos, kind.range());
                }
                if hit.energy == 0 {
                    return None;
                }
                let mut cue = debris(hit.material);
                let energy = (f32::from(hit.energy) / 120.).min(1.).sqrt();
                cue.max_ms = (62. + 70. * energy) as u32;
                cue.pitch = cue.pitch * 117 / 100;
                cue.gain *= 0.21 + energy * 0.39;
                return self.spatial(cue, hit.pos + hit.normal, kind.range() / 2);
            }
            Event::Portal { pos } => (SoundKind::Portal, pos + EAR_HEIGHT),
            Event::Dash { player } => (SoundKind::Dash, self.actor(player)?),
            Event::Step { player, step } => {
                let actor = self.frame.player(player).filter(|p| p.visible)?;
                let mut cue = footstep(step);
                if actor.motion.landing(self.frame.tick) {
                    if cue.texture.is_none() {
                        cue = cue.texture(sample(Sample::ShotgunDeath), 0.28, 7, 82);
                    }
                    cue = cue
                        .tune(cue.pitch * 83 / 100, cue.max_ms + 90)
                        .scatter(32, 71);
                    cue.gain *= 1.32;
                }
                return self.spatial(cue, Step::origin(actor), step.range());
            }
            Event::Light { index } => (
                SoundKind::Light,
                self.frame.map().lights.get(usize::from(index))?.pos,
            ),
            Event::Hit { victim, .. } => {
                let actor = self.frame.player(victim)?;
                if !actor.alive() || !actor.visible {
                    return None;
                }
                return self.spatial(
                    sample(Sample::ShotgunDeath).tune(124, 80),
                    aim_at(actor),
                    CLOSE_RANGE,
                );
            }
            Event::Kill { victim, weapon, .. } => {
                let cue = if weapon == Weapon::Shotgun {
                    Sample::ShotgunDeath
                } else {
                    Sample::Death
                };
                return self.spatial(sample(cue), self.actor(victim)?, CLOSE_RANGE * 2);
            }
            Event::Objective(objective) => return self.objective(objective),
        };
        self.spatial(combat_cue(kind), pos, kind.range())
    }

    fn objective(&self, event: ObjectiveEvent) -> Option<Cue> {
        use ObjectiveEvent::*;
        let cue = match event {
            VoteStarted { .. } => sample(Sample::Countdown).tune(104, 120),
            VotePassed(_) => sample(Sample::Countdown).tune(137, 180),
            VoteFailed(_) => sample(Sample::Countdown).tune(75, 235),
            FlagTaken { .. } => sample(Sample::Reload),
            FlagDropped { .. } => effect(Effect::MachineGunEnd).tune(80, 320),
            FlagReturned { .. } => sample(Sample::Reload).tune(115, 565),
            Captured { .. } => sample(Sample::StartStop).tune(118, 700),
            BombTaken { player } => {
                return self.spatial(effect(Effect::MinePickup), self.actor(player)?, CLOSE_RANGE)
            }
            BombDropped { player } => {
                return self.spatial(
                    effect(Effect::RocketPickup),
                    self.actor(player)?,
                    CLOSE_RANGE,
                )
            }
            Planted { .. } => sample(Sample::Countdown).tune(72, 400),
            Defused { .. } => sample(Sample::Reload).tune(90, 700),
            Detonated { .. } => return None,
            ZoneClosed { .. } => sample(Sample::Countdown).tune(62, 420),
            SupplyTaken { player, weapon } => {
                let item = match weapon {
                    Weapon::Pistol => sample(Sample::Reload),
                    Weapon::Shotgun | Weapon::Sniper => sample(Sample::ShotgunPickup),
                    Weapon::MachineGun => effect(Effect::MachineGunPickup),
                    Weapon::Rocket | Weapon::Explosive => effect(Effect::RocketPickup),
                    _ => effect(Effect::MinePickup),
                };
                return self.spatial(item, self.actor(player)?, CLOSE_RANGE);
            }
            RoundStarted { .. } => sample(Sample::StartStop),
            RoundEnded { .. } => sample(Sample::StartStop).tune(84, 880),
        };
        Some(cue.announce())
    }

    fn clock(&self, last: Option<u32>) -> Option<Cue> {
        let frame = self.frame;
        if frame.phase == Phase::Warmup {
            let remaining = frame.phase_end.saturating_sub(frame.tick);
            let before = frame.phase_end.saturating_sub(last.unwrap_or(frame.tick));
            let crossed = before.div_ceil(HZ) > remaining.div_ceil(HZ);
            return (remaining > 0 && (crossed || last.is_none()))
                .then(|| sample(Sample::Countdown).announce());
        }
        let bomb = &frame.objectives.bomb;
        if frame.phase != Phase::Live {
            return None;
        }
        let pulse = bomb.last_pulse(frame.tick)?;
        if last.is_some_and(|tick| pulse <= tick) {
            return None;
        }
        let remaining = (bomb.explodes_at - pulse) as f32 / BOMB_TIMER as f32;
        let range = (BEEP_RANGE as f32 / (1. + 2. * remaining)) as i32;
        let beep = sample(Sample::Countdown).tune(146, 78);
        self.spatial(beep, bomb.pos + EAR_HEIGHT, range)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::super::Output;
    use super::*;
    use bulanci_core::arena::{Actor, MAX_PLAYERS};
    use std::f32::consts::{FRAC_PI_2, PI};

    fn packet(bearing: u8, strength: u8) -> Sound {
        Sound {
            tick: 1,
            kind: SoundKind::Shot(Weapon::Pistol),
            bearing,
            strength,
        }
    }

    fn stereo_energy(cue: Cue, pcm: Pcm<'_>) -> [f32; 2] {
        let mut bytes = vec![];
        let mixed = cue.render(pcm, None, &mut bytes);
        std::array::from_fn(|channel| mixed.channel(channel, cue.pan).map(|s| s * s).sum())
    }

    #[test]
    fn hidden_shots_follow_camera_and_preserve_range_bands_in_pcm() {
        let mut frame = Frame::default();
        frame.players.push(Actor::default());
        let mut listener = Listener {
            frame: &frame,
            ear: Point::default(),
            yaw: 0.,
        };
        assert!(listener.event(Event::Dash { player: 0 }).is_none());
        assert!(listener.hidden(packet(Sound::CENTER + 1, 255)).is_none());
        assert!(listener.hidden(packet(0, 0)).is_none());
        let bytes = [0xff, 0x7f, 0, 0x80].repeat(500);
        let source = Pcm::new(&bytes, 1, 16, 22050).unwrap();
        let pan = |ear: &Listener<'_>, bearing, strength| {
            stereo_energy(ear.hidden(packet(bearing, strength)).unwrap(), source)
        };
        let [left, right] = pan(&listener, 0, 255);
        assert!(right > left * 10.);
        let levels = [255, 191, 127, 63].map(|s| pan(&listener, 0, s)[1]);
        assert!(levels.windows(2).all(|pair| pair[0] > pair[1]));
        let [left, right] = pan(&listener, Sound::CENTER, 255);
        assert_eq!(left, right);
        listener.yaw = FRAC_PI_2;
        let [left, right] = pan(&listener, 0, 255);
        assert_eq!(left, right);
        let [left, right] = pan(&listener, 2, 255);
        assert!(right > left * 10.);
        listener.yaw = PI;
        let [left, right] = pan(&listener, Sound::CENTER, 255);
        assert_eq!(left, right);
        let [left, right] = pan(&listener, 0, 255);
        assert!(left > right * 10.);
    }

    #[test]
    fn a_hidden_shooter_on_another_floor_does_not_sound_due_east() {
        let mut frame = Frame {
            tick: HZ,
            phase: Phase::Live,
            ..Frame::default()
        };
        let start = frame.map().spawns[0][0];
        for id in 0..=1 {
            let mut player = Actor {
                id,
                team: id,
                connected: true,
                ..Actor::default()
            };
            player.spawn(start + Point::new(0, 0, i32::from(id) * 3 * HEIGHT), 0);
            frame.players.push(player);
        }
        frame.players[0].flash_until = frame.tick + HZ;
        let ear = aim_at(&frame.players[0]);
        let from = aim_at(&frame.players[1]);
        frame.events.push(Event::Shot {
            player: 1,
            weapon: Weapon::Sniper,
            from,
            to: ear,
        });
        let (screen, cues) = bulanci_core::arena::net::perspective(&frame, 0);
        assert!(screen.events.is_empty());
        assert!(!screen.players[1].visible);
        assert_eq!(cues.len(), 1);
        let listener = Listener {
            frame: &screen,
            ear,
            yaw: 0.,
        };
        let cue = listener.hidden(cues[0]).unwrap();
        let data = [0xff, 0x7f, 0, 0x80].repeat(500);
        let pcm = Pcm::new(&data, 1, 16, 22050).unwrap();
        let [left, right] = stereo_energy(cue, pcm);
        assert!(left > 0.);
        assert_eq!(left, right);
    }

    #[test]
    fn walls_reduce_range_and_damp_high_frequencies() {
        let frame = Frame::default();
        let map = frame.map();
        let (ear, pos) = map
            .solids
            .iter()
            .find_map(|wall| {
                let y = (wall.min.y + wall.max.y) / 2;
                let ear = Point::new(wall.min.x - HEIGHT, y, wall.min.z);
                let pos = Point::new(wall.max.x + HEIGHT, y, wall.min.z);
                (map.fits(ear)
                    && map.fits(pos)
                    && ear.distance_squared(pos) < 400 * 400
                    && !map.clear(ear + EAR_HEIGHT, pos + EAR_HEIGHT))
                .then_some((ear + EAR_HEIGHT, pos + EAR_HEIGHT))
            })
            .expect("arena has a thin partition");
        let listener = Listener {
            frame: &frame,
            ear,
            yaw: 0.,
        };
        let cue = combat_cue(SoundKind::Shot(Weapon::Pistol));
        let blocked = listener
            .spatial(cue, pos, SoundKind::Shot(Weapon::Pistol).range())
            .unwrap();
        assert!(blocked.muffled);
        let d = ear.distance_squared(pos).isqrt() as i32;
        assert!(listener.spatial(cue, pos, d + d / 2).is_none());
        let source = [0xff, 0x7f, 0, 0x80].repeat(500);
        let pcm = Pcm::new(&source, 1, 16, 22050).unwrap();
        let mut dry = blocked;
        dry.muffled = false;
        assert!(stereo_energy(blocked, pcm)[1] < stereo_energy(dry, pcm)[1] * 0.1);
        assert!(listener
            .spatial(cue, ear + Point::new(0, 0, CLOSE_RANGE), CLOSE_RANGE)
            .is_none());
    }

    #[test]
    fn countdown_survives_skipped_updates_and_stops_after_defuse() {
        let mut frame = Frame {
            phase_end: 3 * HZ,
            ..Frame::default()
        };
        let ear = frame.map().spawns[0][0] + EAR_HEIGHT;
        let beep = |frame: &Frame, tick| {
            Listener {
                frame,
                ear,
                yaw: 0.,
            }
            .clock(Some(tick))
        };
        frame.tick = HZ + 1;
        assert!(beep(&frame, HZ - 2).unwrap().announcement);
        assert!(beep(&frame, HZ).is_none());
        frame.phase = Phase::Live;
        frame.objectives.bomb.site = Some(0);
        frame.objectives.bomb.pos = ear - EAR_HEIGHT;
        frame.objectives.bomb.explodes_at = HZ + BOMB_TIMER;
        frame.tick = 2 * HZ + 1;
        assert!(!beep(&frame, 2 * HZ - 2).unwrap().announcement);
        frame.tick = 2 * HZ + HZ / 2;
        assert!(beep(&frame, frame.tick - 1).is_none());
        frame.tick = BOMB_TIMER - HZ;
        assert!(beep(&frame, frame.tick - HZ / 4).is_some());
        frame.objectives.bomb.site = None;
        assert!(beep(&frame, frame.tick - HZ / 4).is_none());
    }

    #[test]
    fn simultaneous_fire_keeps_nearby_shots_and_announcements_bounded() {
        let mut mixer = ArenaAudio::default();
        for n in 0..MAX_PLAYERS {
            let cue = combat_cue(SoundKind::Shot(Weapon::ALL[n % Weapon::ALL.len()]));
            mixer.queue(cue.pan((n as f32).sin(), 0.25));
        }
        let close = combat_cue(SoundKind::Shot(Weapon::Sniper));
        mixer.queue(close);
        mixer.queue(close);
        mixer.queue(sample(Sample::StartStop).announce());
        assert_eq!(mixer.pending.len(), MAX_STARTS);
        assert!(mixer.pending.iter().any(|cue| cue.announcement));
        assert_eq!(
            mixer
                .pending
                .iter()
                .filter(|cue| cue.priority() == close.priority())
                .count(),
            1
        );
    }

    #[test]
    #[ignore = "requires the supplied executable in orig"]
    fn original_effects_mix_to_distinct_audible_pcm_without_a_device() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
        let assets = RetailAssets::load(&path).unwrap();
        let mut waveforms = vec![];
        let verify = |kind| {
            let cue = combat_cue(kind);
            let source = cue.clip.load(&assets).unwrap();
            let mut bytes = vec![];
            let output = cue.render(source, None, &mut bytes);
            assert!(output.duration_ms() >= 60, "{kind:?} is too short");
            assert!(
                output.channel(0, 0).any(|s| s.abs() > 0.035),
                "{kind:?} is silent"
            );
            assert_eq!(output.channel(0, 0).last(), Some(0.));
            (output.rate, bytes)
        };
        for weapon in Weapon::ALL {
            let waveform = verify(SoundKind::Shot(weapon));
            if !matches!(weapon, Weapon::Smoke | Weapon::Flash) {
                waveforms.push(waveform);
            }
        }
        for kind in [
            SoundKind::Blast(Weapon::Flash),
            SoundKind::Blast(Weapon::Smoke),
            SoundKind::Blast(Weapon::Explosive),
            SoundKind::Blast(Weapon::Rocket),
            SoundKind::Light,
            SoundKind::Dash,
            SoundKind::Step,
        ] {
            waveforms.push(verify(kind));
        }
        for (index, waveform) in waveforms.iter().enumerate() {
            assert!(!waveforms[..index].contains(waveform));
        }
    }

    #[test]
    #[ignore = "requires the supplied executable in orig"]
    fn event_delivery_is_unique_across_pause_replay_and_snapshot_retries() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
        let assets = RetailAssets::load(&path).unwrap();
        let audio = AudioManager::with_output(Output::idle());
        let mut frame = Frame {
            tick: 1,
            phase: Phase::Live,
            ..Frame::default()
        };
        let ear = frame.map().spawns[0][0] + EAR_HEIGHT;
        let play = |frame: &Frame| {
            audio.arena_frame(&assets, frame, &[packet(0, 255)], ear, 0.);
            audio.competition.borrow().voices.len()
        };
        frame
            .events
            .push(Event::Objective(ObjectiveEvent::RoundStarted { round: 1 }));
        assert_eq!(play(&frame), 2);
        assert_eq!(play(&frame), 2);
        frame.tick += 1;
        frame.events.clear();
        assert_eq!(play(&frame), 2);
        frame.tick += 1;
        frame.events.push(Event::Blast {
            pos: ear,
            weapon: Weapon::Flash,
        });
        assert_eq!(play(&frame), 3);
        audio.set_focused(false);
        frame.tick += 1;
        assert_eq!(play(&frame), 0);
        audio.set_focused(true);
        assert_eq!(play(&frame), 0);
        audio.set_volumes(0, 0);
        frame.tick += 1;
        assert_eq!(play(&frame), 0);
        audio.set_volumes(0, 100);
        for _ in 0..MAX_VOICES + 5 {
            frame.tick += 1;
            assert!(play(&frame) <= MAX_VOICES);
        }
        assert_eq!(audio.competition.borrow().voices.len(), MAX_COPIES);
        frame.tick = 2;
        assert_eq!(play(&frame), 1);
        audio.stop_music();
        assert_eq!(audio.competition.borrow().voices.len(), 0);
        frame.events.clear();
        frame.tick = SNAPSHOT_INTERVAL;
        assert_eq!(play(&frame), 1);
        assert_eq!(play(&frame), 1);
        audio.stop_arena();
        frame.tick += 1;
        assert_eq!(play(&frame), 0);
    }

    #[test]
    #[ignore = "requires the supplied executable in orig"]
    fn radio_is_once_only_team_audio_with_pan_independent_of_weapon_hearing_range() {
        use bulanci_core::arena::{net::perspective, Arena, Command, Settings};
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
        let assets = RetailAssets::load(&path).unwrap();
        let mut waves = Vec::new();
        for kind in [Radio::Mark, Radio::Danger] {
            let settings = Settings {
                map: 1,
                seats: 4,
                ..Settings::new(Mode::Tdm)
            };
            let mut game = Arena::new(settings).unwrap();
            let mut commands = vec![Command::default(); 4];
            commands[0].radio = Some(kind);
            commands[0].aim = aim_at(&game.frame.players[0]) + Point::new(30, 0, 0);
            game.step(&commands);
            let ear = game.frame.objectives.radio[0].pos + Point::new(3200, 0, 0);
            game.step(&[Command::default(); 4]);
            let (mut ally, _) = perspective(&game.frame, 2);
            let (enemy, _) = perspective(&game.frame, 1);
            let audio = AudioManager::idle_arena();
            audio.arena_frame(&assets, &enemy, &[], ear, 0.);
            assert_eq!(audio.arena_mix().0, 0);
            audio.stop_arena();
            audio.arena_frame(&assets, &ally, &[], ear, 0.);
            let (count, samples) = audio.arena_mix();
            assert_eq!(count, 1);
            assert!(samples.iter().any(|&b| b != 0));
            assert!(audio.competition.borrow().voices[0].1.pan < -FULL_PAN / 2);
            waves.push(samples);
            ally.tick += 1;
            audio.arena_frame(&assets, &ally, &[], ear, 0.);
            assert_eq!(audio.arena_mix().0, 1);
            audio.stop_arena();
            ally.tick += HZ;
            audio.arena_frame(&assets, &ally, &[], ear, 0.);
            assert_eq!(audio.arena_mix().0, 0);
        }
        assert_ne!(waves[0], waves[1]);
    }

    #[test]
    #[ignore = "requires the supplied executable in orig"]
    fn local_and_network_steps_mix_once_even_after_a_duplicate_snapshot() {
        use bulanci_core::arena::{
            net::{perspective, Client, Peer, Replicator},
            Arena, Command, Settings,
        };
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
        let assets = RetailAssets::load(&path).unwrap();
        let mut settings = Settings::new(Mode::Lives);
        settings.seats = 2;
        settings.map = 0;
        let mut game = Arena::new(settings).unwrap();
        game.frame.players[0].spawn(Point::new(80, 260, 0), 0);
        game.frame.players[1].spawn(Point::new(80, 330, 0), 0);
        let ear = aim_at(&game.frame.players[0]);
        for _ in 0..HZ {
            game.step(&[
                Command::default(),
                Command {
                    my: 1,
                    ..Default::default()
                },
            ]);
            if !game.frame.events.is_empty() {
                break;
            }
        }
        assert!(matches!(
            game.frame.events.as_slice(),
            [Event::Step { player: 1, .. }]
        ));
        let mut pcm = Vec::new();
        for hidden in [false, true] {
            if hidden {
                game.frame.players[0].flash_until = game.frame.tick + HZ;
            }
            let (local, sounds) = perspective(&game.frame, 0);
            assert_eq!(local.players[1].visible, !hidden);
            if hidden {
                assert!(local.events.is_empty());
                assert_eq!(sounds.len(), 1);
                assert_eq!(sounds[0].kind, SoundKind::Step);
            } else {
                assert_eq!(local.events, game.frame.events);
                assert!(sounds.is_empty());
            }
            let mut publisher = Replicator::default();
            publisher.begin_tick(&game.frame);
            let packets = publisher.try_packets(&mut Peer::new(Some(0))).unwrap();
            let mut client = Client::new(Some(0));
            for packet in &packets {
                client.receive(packet).unwrap();
            }
            let mix = |frame: &Frame, sound: &[Sound]| {
                let audio = AudioManager::idle_arena();
                audio.arena_frame(&assets, frame, sound, ear, FRAC_PI_2);
                let played = audio.arena_mix();
                assert_eq!(played.0, 1);
                assert!(played.1.iter().any(|&b| b != 0));
                assert!(audio.competition.borrow().voices[0].1.pan > FULL_PAN * 9 / 10);
                audio.arena_frame(&assets, frame, sound, ear, FRAC_PI_2);
                assert_eq!(audio.arena_mix(), played);
                played.1
            };
            let rendered = mix(&local, &sounds);
            assert_eq!(mix(client.latest().unwrap(), client.sounds()), rendered);
            for packet in &packets {
                assert!(!client.receive(packet).unwrap());
            }
            pcm.push(rendered);
        }
        assert_ne!(pcm[0], pcm[1]);
    }

    #[test]
    #[ignore = "requires the supplied executable in orig"]
    fn material_side_and_pace_shape_the_rendered_footfall() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
        let assets = RetailAssets::load(&path).unwrap();
        let mut frame = Frame {
            tick: 1,
            phase: Phase::Live,
            ..Frame::default()
        };
        let mut player = Actor {
            connected: true,
            ..Actor::default()
        };
        player.spawn(Point::new(80, 260, 0), 0);
        let ear = aim_at(&player);
        frame.players.push(player);
        let mut heard = Vec::new();
        for surface in [
            Surface::Stone,
            Surface::Metal,
            Surface::Wood,
            Surface::Fabric,
            Surface::Soil,
        ] {
            let mut previous = 0;
            for (right, light) in [(false, false), (true, false), (true, true)] {
                let step = Step {
                    surface,
                    right,
                    light,
                };
                frame.events = vec![Event::Step { player: 0, step }];
                let audio = AudioManager::idle_arena();
                audio.arena_frame(&assets, &frame, &[], ear, 0.);
                let (n, bytes) = audio.arena_mix();
                assert_eq!(n, 1);
                let cue = audio.competition.borrow().voices[0].1;
                assert_eq!(cue.pan, 0);
                let energy = bytes
                    .chunks_exact(2)
                    .map(|p| i64::from(i16::from_le_bytes([p[0], p[1]])).pow(2))
                    .sum::<i64>();
                assert!(energy > 0);
                if light {
                    assert!(energy < previous / 2);
                }
                previous = energy;
                assert_eq!(bytes[bytes.len() - 2..], [0, 0]);
                let waveform = (cue.pitch, bytes);
                assert!(!heard.contains(&waveform));
                heard.push(waveform);
            }
        }
    }
}
