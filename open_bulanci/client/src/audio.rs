mod competition;
mod samples;
mod scene;

#[cfg(not(target_arch = "wasm32"))]
#[path = "audio/native.rs"]
mod output;
#[cfg(target_arch = "wasm32")]
#[path = "audio/web.rs"]
mod output;

use output::Output;
use samples::Pcm;
pub use scene::MatchAudio;
pub(crate) use scene::{AudioFrame, MenuCue};
use std::cell::{Cell, OnceCell, RefCell};

#[cfg(target_arch = "wasm32")]
thread_local! {
    static MASTER_VOLUME: Cell<u8> = const { Cell::new(100) };
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn ob_set_master_volume(percent: u32) {
    MASTER_VOLUME.with(|volume| volume.set(percent.min(100) as u8));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AudioFade {
    target_percent: i32,
    step_percent: i32,
}

impl AudioFade {
    pub fn linear_percent(target_percent: i32, step_percent: i32) -> Self {
        Self {
            target_percent: target_percent.clamp(0, 100),
            step_percent: step_percent.saturating_abs().clamp(1, 100),
        }
    }
}

fn step_toward(current: i32, target: i32, step: i32) -> i32 {
    if current < target {
        (current + step).min(target)
    } else {
        (current - step).max(target)
    }
}

fn attenuation(db100: i32) -> f32 {
    if db100 <= -10000 {
        0.0
    } else {
        10.0_f32.powf(db100 as f32 / 2000.0)
    }
}

fn channel_gain(level: u8, other: u8, volume_percent: i32) -> f32 {
    if level == 0 {
        return 0.0;
    }
    let balance = (i32::from(level) - i32::from(other)).min(0) * 25;
    let master = f32::from(level + other).min(100.0) / 100.0;
    master * attenuation((10000 + balance) * volume_percent.clamp(0, 100) / 100 - 10000)
}

#[derive(Debug, PartialEq)]
struct Gains {
    music: f32,
    effects: f32,
    movie: f32,
}

fn gains(master: u8, music: u8, effects: u8, background: i32, movie: bool) -> Gains {
    let scale = f32::from(master) / 100.0;
    Gains {
        music: if movie && background <= 70 {
            0.0
        } else {
            scale * channel_gain(music, effects, background)
        },
        effects: scale * channel_gain(effects, music, 100),
        movie: scale * channel_gain(music, effects, 100),
    }
}

pub struct AudioManager {
    competition: RefCell<competition::ArenaAudio>,
    dialog: OnceCell<Output>,
    pause: RefCell<Option<Output>>,
    movie: RefCell<Option<Output>>,
    preview: Cell<Option<bool>>,
    output: Output,
    master: Cell<u8>,
    music: Cell<u8>,
    effects: Cell<u8>,
    fade: Cell<Option<AudioFade>>,
    volume: Cell<i32>,
    focused: Cell<bool>,
    match_paused: Cell<bool>,
    replay_paused: Cell<bool>,
}

impl AudioManager {
    pub fn new() -> Option<Self> {
        Some(Self::with_output(Output::new()?))
    }

    fn with_output(output: Output) -> Self {
        let manager = Self {
            competition: RefCell::default(),
            dialog: OnceCell::new(),
            pause: RefCell::new(None),
            movie: RefCell::new(None),
            preview: Cell::new(None),
            output,
            #[cfg(not(target_arch = "wasm32"))]
            master: Cell::new(100),
            #[cfg(target_arch = "wasm32")]
            master: Cell::new(MASTER_VOLUME.with(Cell::get)),
            music: Cell::new(50),
            effects: Cell::new(50),
            fade: Cell::new(None),
            volume: Cell::new(100),
            focused: Cell::new(true),
            match_paused: Cell::new(false),
            replay_paused: Cell::new(false),
        };
        manager.apply_volumes();
        manager
    }

    pub fn update(&self) {
        #[cfg(target_arch = "wasm32")]
        MASTER_VOLUME.with(|volume| {
            if self.master.replace(volume.get()) != volume.get() {
                self.apply_volumes();
            }
        });
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.output.update();
            if let Some(output) = self.dialog.get() {
                output.update();
            }
            if let Some(output) = self.pause.borrow().as_ref() {
                output.update();
            }
        }
    }

    pub fn set_focused(&self, focused: bool) {
        if self.focused.replace(focused) != focused {
            self.apply_focus();
            if let Some(output) = self.dialog.get() {
                output.set_focused(focused);
            }
            if let Some(output) = self.movie.borrow().as_ref() {
                output.set_focused(focused);
            }
        }
    }

    fn set_replay_paused(&self, paused: bool) {
        if self.replay_paused.replace(paused) != paused {
            self.apply_focus();
        }
    }

    fn active(&self) -> bool {
        self.focused.get() && !self.replay_paused.get()
    }

    fn apply_focus(&self) {
        self.output
            .set_focused(self.active() && !self.match_paused.get());
        if let Some(output) = self.pause.borrow().as_ref() {
            output.set_focused(self.active());
        }
    }

    pub fn set_volumes(&self, music: u8, effects: u8) {
        self.music.set(music.min(100));
        self.effects.set(effects.min(100));
        self.apply_volumes();
    }

    fn apply_volumes(&self) {
        let movie = self.movie.borrow();
        let volume = gains(
            self.master.get(),
            self.music.get(),
            self.effects.get(),
            self.volume.get(),
            movie.is_some(),
        );
        self.output.set_volumes(volume.music, volume.effects);
        if let Some(output) = self.dialog.get() {
            output.set_volumes(volume.music, volume.effects);
        }
        if let Some(output) = self.pause.borrow().as_ref() {
            output.set_volumes(volume.music, volume.effects);
        }
        if let Some(output) = movie.as_ref() {
            output.set_volumes(volume.movie, volume.effects);
        }
    }

    fn dialog_output(&self) -> Option<&Output> {
        if self.dialog.get().is_none() {
            let output = self.output.auxiliary()?;
            output.set_focused(self.focused.get());
            self.dialog.set(output).ok()?;
            self.apply_volumes();
        }
        self.dialog.get()
    }

    pub(crate) fn play_menu_cue(&self, assets: &crate::arena::RetailAssets, cue: MenuCue) {
        if !self.focused.get() || self.master.get() == 0 || self.effects.get() == 0 {
            return;
        }
        if let Some(clip) = cue.clip(assets) {
            if let Some(output) = self.dialog_output() {
                output.play_sfx(clip, 0);
            }
        }
    }

    pub fn set_volume_preview(
        &self,
        assets: Option<&crate::arena::RetailAssets>,
        repeat: Option<bool>,
    ) {
        if self.preview.replace(repeat) == repeat {
            return;
        }
        if let Some(output) = self.dialog.get() {
            output.stop_preview();
        }
        if let (Some(repeat), Some(assets)) = (repeat, assets) {
            if let (Some(clip), Some(output)) =
                (MenuCue::VolumePreview.clip(assets), self.dialog_output())
            {
                output.start_preview(clip, repeat);
            }
        }
    }

    pub fn play_movie(&self, samples: &[u8], rate: u32, channels: u16) {
        self.stop_movie();
        let Some(pcm) = Pcm::new(samples, channels, 16, rate) else {
            return;
        };
        let Some(output) = self.output.auxiliary() else {
            return;
        };
        output.set_focused(self.focused.get());
        self.movie.replace(Some(output));
        self.apply_volumes();
        if let Some(output) = self.movie.borrow().as_ref() {
            output.play_pcm_track(pcm, 0);
        }
    }

    pub(crate) fn movie_position(&self) -> Option<u64> {
        self.movie.borrow().as_ref()?.pcm_position()
    }

    pub fn stop_movie(&self) {
        if let Some(output) = self.movie.take() {
            output.stop_music();
            self.apply_volumes();
        }
    }

    fn pause_match(&self, track: Option<&[u8]>) {
        if self.match_paused.replace(true) {
            return;
        }
        self.pause.replace(self.output.auxiliary());
        self.apply_focus();
        self.apply_volumes();
        if let (Some(bytes), Some(pause)) = (track, self.pause.borrow().as_ref()) {
            pause.play_music(bytes);
        }
    }

    fn resume_match(&self) {
        if self.match_paused.replace(false) {
            self.pause.take();
            self.apply_focus();
        }
    }

    pub fn play_bg_music_at_percent(&self, bytes: &[u8], percent: i32) {
        self.fade.set(None);
        self.set_bg_volume_percent(percent);
        self.output.play_music(bytes);
    }

    pub fn stop_music(&self) {
        self.reset_music(false);
    }

    fn reset_music(&self, replay_paused: bool) {
        self.stop_arena();
        self.fade.set(None);
        self.set_volume_preview(None, None);
        self.stop_movie();
        self.output.stop_music();
        self.pause.take();
        self.match_paused.set(false);
        self.replay_paused.set(replay_paused);
        self.apply_focus();
        self.set_bg_volume_percent(100);
    }

    pub fn set_bg_volume_percent(&self, volume_percent: i32) {
        self.volume.set(volume_percent.clamp(0, 100));
        self.apply_volumes();
    }

    pub fn start_bg_fade(&self, fade: AudioFade) {
        self.fade.set(Some(fade));
    }

    pub fn step_bg_fade(&self) -> bool {
        let Some(fade) = self.fade.get() else {
            return false;
        };
        let next = step_toward(self.volume.get(), fade.target_percent, fade.step_percent);
        self.set_bg_volume_percent(next);
        if next == fade.target_percent {
            self.fade.set(None);
            false
        } else {
            true
        }
    }

    pub fn play_sfx(&self, bytes: &[u8]) {
        self.play_sfx_with_duration(bytes);
    }

    pub fn play_sfx_with_duration(&self, bytes: &[u8]) -> Option<u64> {
        if !self.focused.get() {
            return None;
        }
        let pcm = Pcm::wav(bytes)?;
        self.play_sample(pcm, 0);
        Some(pcm.duration_ms())
    }

    fn effects_active(&self) -> bool {
        self.active() && self.master.get() > 0 && self.effects.get() > 0
    }

    fn play_sample(&self, sample: Pcm<'_>, pan: i32) {
        if self.effects_active() {
            if let Some(output) = self.pause.borrow().as_ref() {
                output.play_sfx(sample, pan);
            } else if !self.match_paused.get() {
                self.output.play_sfx(sample, pan);
            }
        }
    }

    fn play_voice(&self, sample: Pcm<'_>, pan: i32) -> Option<output::Voice> {
        if !self.effects_active() {
            return None;
        }
        self.output.play_voice(sample, pan)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use rodio::{Decoder, Source};

    #[test]
    fn directsound_percent_mapping_matches_trace() {
        assert_eq!(channel_gain(50, 50, 100), 1.0);
        assert!((channel_gain(50, 50, 70) - 0.031_622_78).abs() < 0.000_001);
        assert!((channel_gain(50, 50, 90) - 0.316_227_76).abs() < 0.000_001);
        assert!((channel_gain(30, 70, 100) - 0.316_227_76).abs() < 0.000_001);
        assert_eq!(channel_gain(70, 30, 100), 1.0);
        assert_eq!(channel_gain(0, 50, 100), 0.0);
    }

    #[test]
    fn movie_uses_the_music_channel_without_the_menu_fade() {
        let fading = gains(50, 50, 50, 90, true);
        assert_eq!((fading.movie, fading.effects), (0.5, 0.5));
        assert!((fading.music - 0.158_113_88).abs() < 0.000_001);
        assert_eq!(gains(50, 50, 50, 70, true).music, 0.0);
        assert!(gains(50, 50, 50, 70, false).music > 0.0);
        assert_eq!(gains(100, 0, 100, 100, true).movie, 0.0);
        assert_eq!(gains(100, 100, 0, 100, true).movie, 1.0);
        assert_eq!(
            gains(0, 50, 50, 100, true),
            Gains {
                music: 0.0,
                movie: 0.0,
                effects: 0.0
            }
        );
    }

    #[test]
    fn step_toward_clamps_at_target() {
        assert_eq!(step_toward(70, 100, 1), 71);
        assert_eq!(step_toward(99, 100, 5), 100);
        assert_eq!(step_toward(100, 70, 5), 95);
        assert_eq!(step_toward(72, 70, 5), 70);
    }

    #[test]
    fn shipped_sfx_assets_are_pre_resampled_to_48k() {
        for (name, bytes) in [
            (
                "sfx_hover.wav",
                include_bytes!("../../assets/audio/sfx_hover.wav").as_ref(),
            ),
            (
                "sfx_radio_click.wav",
                include_bytes!("../../assets/audio/sfx_radio_click.wav").as_ref(),
            ),
            (
                "sfx_history.wav",
                include_bytes!("../../assets/audio/sfx_history.wav").as_ref(),
            ),
            (
                "sfx_quit.wav",
                include_bytes!("../../assets/audio/sfx_quit.wav").as_ref(),
            ),
            (
                "sfx_force_exit.wav",
                include_bytes!("../../assets/audio/sfx_force_exit.wav").as_ref(),
            ),
            (
                "sfx_alt_exit.wav",
                include_bytes!("../../assets/audio/sfx_alt_exit.wav").as_ref(),
            ),
            (
                "sfx_start.wav",
                include_bytes!("../../assets/audio/sfx_start.wav").as_ref(),
            ),
        ] {
            let cursor = std::io::Cursor::new(bytes);
            let dec = Decoder::new(cursor).expect("decoder");
            assert_eq!(
                dec.sample_rate(), 48000,
                "{} must be pre-resampled to 48 kHz (run open_bulanci/asset_pipeline/build_assets.py)", name,
            );
            assert_eq!(dec.channels(), 1, "{} must be mono", name);
        }
    }

    #[test]
    fn hover_pcm_dominant_frequency_matches_retail() {
        use rodio::source::UniformSourceIterator;
        let bytes = include_bytes!("../../assets/audio/sfx_hover.wav");
        let cursor = std::io::Cursor::new(bytes.as_ref());
        let decoder = Decoder::new(cursor).expect("decoder");
        let iter: UniformSourceIterator<_, f32> = UniformSourceIterator::new(decoder, 2, 48000);
        let stereo: Vec<f32> = iter.take(48000 * 2 / 100).collect();
        let left: Vec<f32> = stereo.iter().step_by(2).copied().collect();
        let crossings = left
            .windows(2)
            .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
            .count();
        let dominant_hz = crossings as f32 / 2.0 / (left.len() as f32 / 48000.0);
        assert!(
            dominant_hz < 3500.0,
            "early dominant freq {:.0} Hz is too high; retail centroid is ~2 kHz",
            dominant_hz,
        );
    }
}
