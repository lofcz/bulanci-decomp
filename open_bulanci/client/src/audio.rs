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
use std::cell::{Cell, RefCell};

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

pub struct AudioManager {
    pause: RefCell<Option<Output>>,
    output: Output,
    music: Cell<u8>,
    effects: Cell<u8>,
    fade: Cell<Option<AudioFade>>,
    volume: Cell<i32>,
    focused: Cell<bool>,
}

impl AudioManager {
    pub fn new() -> Option<Self> {
        Some(Self {
            pause: RefCell::new(None),
            output: Output::new()?,
            music: Cell::new(50),
            effects: Cell::new(50),
            fade: Cell::new(None),
            volume: Cell::new(100),
            focused: Cell::new(true),
        })
    }

    pub fn update(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.output.update();
            if let Some(output) = self.pause.borrow().as_ref() {
                output.update();
            }
        }
    }

    pub fn set_focused(&self, focused: bool) {
        if self.focused.replace(focused) != focused {
            self.pause
                .borrow()
                .as_ref()
                .unwrap_or(&self.output)
                .set_focused(focused);
        }
    }

    pub fn set_volumes(&self, music: u8, effects: u8) {
        self.music.set(music.min(100));
        self.effects.set(effects.min(100));
        self.apply_volumes();
    }

    fn apply_volumes(&self) {
        let music = channel_gain(self.music.get(), self.effects.get(), self.volume.get());
        let effects = channel_gain(self.effects.get(), self.music.get(), 100);
        self.output.set_volumes(music, effects);
        if let Some(output) = self.pause.borrow().as_ref() {
            output.set_volumes(music, effects);
        }
    }

    fn pause_match(&self, track: Option<&[u8]>) {
        if self.pause.borrow().is_some() {
            return;
        }
        let Some(output) = self.output.auxiliary() else {
            return;
        };
        self.output.set_focused(false);
        output.set_focused(self.focused.get());
        self.pause.replace(Some(output));
        self.apply_volumes();
        if let (Some(bytes), Some(pause)) = (track, self.pause.borrow().as_ref()) {
            pause.play_music(bytes);
        }
    }

    fn resume_match(&self) {
        if self.pause.take().is_some() {
            self.output.set_focused(self.focused.get());
        }
    }

    pub fn play_bg_music_at_percent(&self, bytes: &[u8], percent: i32) {
        self.fade.set(None);
        self.set_bg_volume_percent(percent);
        self.output.play_music(bytes);
    }

    pub fn stop_music(&self) {
        self.fade.set(None);
        self.output.stop_music();
        self.resume_match();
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

    fn play_sample(&self, sample: Pcm<'_>, pan: i32) {
        if self.focused.get() && self.effects.get() > 0 {
            self.pause
                .borrow()
                .as_ref()
                .unwrap_or(&self.output)
                .play_sfx(sample, pan);
        }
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
