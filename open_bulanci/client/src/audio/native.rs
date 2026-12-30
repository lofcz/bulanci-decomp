use super::Pcm;
use rodio::{buffer::SamplesBuffer, Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::cell::{Cell, RefCell};
use std::io::Cursor;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

fn music_source(bytes: &[u8]) -> Option<impl Source<Item = i16> + Send + 'static> {
    Decoder::new_looped(Cursor::new(bytes.to_vec())).ok()
}

struct PcmCursor {
    position: Arc<AtomicUsize>,
    frames: u64,
}

impl PcmCursor {
    fn track(buffer: SamplesBuffer<f32>) -> (Self, impl Source<Item = f32> + Send) {
        let channels = usize::from(buffer.channels());
        let samples = buffer.size_hint().0;
        let position = Arc::new(AtomicUsize::new(0));
        let cursor = Self {
            frames: (samples / channels) as u64,
            position: position.clone(),
        };
        let source = buffer.periodic_access(Duration::from_millis(1), move |remaining| {
            let played = samples - remaining.size_hint().0;
            position.store(played / channels, Ordering::Relaxed);
        });
        (cursor, source)
    }

    fn position(&self, sink: &Sink) -> u64 {
        if sink.empty() {
            self.frames
        } else {
            self.position.load(Ordering::Relaxed) as u64
        }
    }
}

pub(super) struct Voice(pub(super) Arc<Sink>);

impl Voice {
    pub fn finished(&self) -> bool {
        self.0.empty()
    }
}

impl Drop for Voice {
    fn drop(&mut self) {
        self.0.stop();
    }
}

#[derive(Clone)]
enum Device {
    Stream(OutputStreamHandle),
    #[cfg(test)]
    Idle,
}

pub(super) struct Output {
    track: RefCell<Option<Sink>>,
    cursor: RefCell<Option<PcmCursor>>,
    preview: RefCell<Option<Sink>>,
    sounds: RefCell<Vec<Arc<Sink>>>,
    music: Cell<f32>,
    effects: Cell<f32>,
    focused: Cell<bool>,
    device: Device,
    _stream: Option<OutputStream>,
}
impl Output {
    pub fn new() -> Option<Self> {
        let (_stream, handle) = OutputStream::try_default().ok()?;
        Some(Self::with_stream(Device::Stream(handle), Some(_stream)))
    }
    #[cfg(test)]
    pub(super) fn idle() -> Self {
        Self::with_stream(Device::Idle, None)
    }
    fn with_stream(device: Device, _stream: Option<OutputStream>) -> Self {
        Self {
            track: RefCell::default(),
            cursor: RefCell::default(),
            preview: RefCell::default(),
            sounds: RefCell::default(),
            music: Cell::new(1.0),
            effects: Cell::new(1.0),
            focused: Cell::new(true),
            device,
            _stream,
        }
    }
    pub fn auxiliary(&self) -> Option<Self> {
        Some(Self::with_stream(self.device.clone(), None))
    }
    pub fn set_volumes(&self, music: f32, effects: f32) {
        if self.music.replace(music) != music {
            if let Some(track) = self.track.borrow().as_ref() {
                track.set_volume(music);
            }
        }
        if self.effects.replace(effects) == effects {
            return;
        }
        for sink in self
            .sounds
            .borrow()
            .iter()
            .map(Arc::as_ref)
            .chain(self.preview.borrow().iter())
        {
            sink.set_volume(effects);
        }
    }
    pub fn set_focused(&self, focused: bool) {
        if self.focused.replace(focused) == focused {
            return;
        }
        for sink in self
            .track
            .borrow()
            .iter()
            .chain(self.preview.borrow().iter())
            .chain(self.sounds.borrow().iter().map(Arc::as_ref))
        {
            if focused {
                sink.play()
            } else {
                sink.pause()
            }
        }
    }
    pub fn pcm_position(&self) -> Option<u64> {
        let cursor = self.cursor.borrow();
        let track = self.track.borrow();
        Some(cursor.as_ref()?.position(track.as_ref()?))
    }
    pub fn stop_music(&self) {
        self.cursor.take();
        if let Some(sink) = self.track.take() {
            sink.stop();
        }
    }
    pub fn play_music(&self, bytes: &[u8]) {
        self.stop_music();
        let Some(decoder) = music_source(bytes) else {
            return;
        };
        let Some(sink) = self.sink(self.music.get()) else {
            return;
        };
        sink.append(decoder);
        self.track.replace(Some(sink));
    }
    fn sink(&self, volume: f32) -> Option<Sink> {
        let sink = match &self.device {
            Device::Stream(handle) => Sink::try_new(handle).ok()?,
            #[cfg(test)]
            Device::Idle => Sink::new_idle().0,
        };
        sink.set_volume(volume);
        if !self.focused.get() {
            sink.pause();
        }
        Some(sink)
    }
    fn start_effect(&self, pcm: Pcm<'_>, pan: i32) -> Option<Arc<Sink>> {
        let sink = Arc::new(self.sink(self.effects.get())?);
        sink.append(SamplesBuffer::new(2, pcm.rate, pcm.stereo(pan)));
        self.sounds.borrow_mut().push(sink.clone());
        Some(sink)
    }
    pub fn play_sfx(&self, pcm: Pcm<'_>, pan: i32) {
        let _ = self.start_effect(pcm, pan);
    }
    pub fn play_voice(&self, pcm: Pcm<'_>, pan: i32) -> Option<Voice> {
        self.start_effect(pcm, pan).map(Voice)
    }
    pub fn stop_preview(&self) {
        if let Some(sink) = self.preview.take() {
            sink.stop();
        }
    }
    pub fn start_preview(&self, pcm: Pcm<'_>, repeat: bool) {
        let Some(sink) = self.sink(self.effects.get()) else {
            return;
        };
        let clip = SamplesBuffer::new(2, pcm.rate, pcm.stereo(0));
        if repeat {
            sink.append(clip.repeat_infinite());
        } else {
            sink.append(clip);
        }
        self.preview.replace(Some(sink));
    }
    pub fn play_pcm_track(&self, pcm: Pcm<'_>, delay_ms: u64) {
        self.stop_music();
        let Some(sink) = self.sink(self.music.get()) else {
            return;
        };
        let (cursor, source) = PcmCursor::track(SamplesBuffer::new(2, pcm.rate, pcm.stereo(0)));
        sink.append(source.delay(Duration::from_millis(delay_ms)));
        self.cursor.replace(Some(cursor));
        self.track.replace(Some(sink));
    }
    pub fn update(&self) {
        self.sounds.borrow_mut().retain(|sink| !sink.empty());
    }
}

#[cfg(test)]
#[test]
fn muting_does_not_queue_new_effects_or_change_the_menu_clock() {
    let audio = super::AudioManager::with_output(Output::idle());
    let bytes = include_bytes!("../../../assets/audio/sfx_hover.wav");
    let clip = Pcm::wav(bytes).unwrap();
    let active = audio.play_voice(clip, 0).unwrap();
    for (master, effects) in [(0, 50), (100, 0)] {
        audio.master.set(master);
        audio.set_volumes(100 - effects, effects);
        assert_eq!(active.0.volume(), 0.0);
        assert!(audio.play_voice(clip, 0).is_none());
        assert_eq!(
            audio.play_sfx_with_duration(bytes),
            Some(clip.duration_ms())
        );
        assert_eq!(audio.output.sounds.borrow().len(), 1);
    }
    audio.set_volumes(50, 50);
    assert_eq!(active.0.volume(), 1.0);
    assert!(!active.0.is_paused());
}

#[cfg(test)]
#[test]
#[ignore = "requires the supplied executable in orig"]
fn packed_map_tracks_follow_the_active_map_and_stop_on_exit() -> anyhow::Result<()> {
    use bulanci_core::arena::{map::MAP_COUNT, Frame, Phase, Point};
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe");
    let assets = crate::arena::RetailAssets::load(&path)?;
    let audio = super::AudioManager::with_output(Output::idle());
    audio.master.set(0);
    audio.set_volumes(100, 0);
    let mut tracks = std::collections::BTreeSet::new();
    for map in (0..MAP_COUNT).chain([0]) {
        let frame = Frame {
            map,
            tick: 1,
            phase: Phase::Live,
            ..Frame::default()
        };
        audio.arena_frame(&assets, &frame, &[], Point::default(), 0.);
        let track = audio.output.track.borrow();
        if let Some(id) = frame.map().interactions.music {
            let sink = track.as_ref().expect("map track failed to decode");
            assert!(!sink.empty());
            assert_eq!(sink.volume(), 0.);
            tracks.insert(id);
        } else {
            assert!(track.is_none());
        }
    }
    assert_eq!(tracks.len(), 6);
    audio.stop_arena();
    assert!(audio.output.track.borrow().is_none());
    Ok(())
}

#[cfg(test)]
#[test]
fn match_pause_keeps_its_own_loop_and_focus_cannot_resume_the_arena() {
    let audio = super::AudioManager::with_output(Output::idle());
    let bytes = include_bytes!("../../../assets/audio/sfx_hover.wav");
    let clip = Pcm::wav(bytes).unwrap();
    audio.play_bg_music_at_percent(bytes, 100);
    let voice = audio.play_voice(clip, 0).unwrap();
    let paused = |output: &Output| output.track.borrow().as_ref().unwrap().is_paused();
    audio.pause_match(Some(bytes));
    assert!(paused(&audio.output));
    assert!(voice.0.is_paused());
    assert!(!paused(audio.pause.borrow().as_ref().unwrap()));
    audio.set_focused(false);
    assert!(paused(audio.pause.borrow().as_ref().unwrap()));
    audio.set_focused(true);
    assert!(!paused(audio.pause.borrow().as_ref().unwrap()));
    assert!(paused(&audio.output));
    assert!(voice.0.is_paused());
    audio.set_replay_paused(true);
    assert!(paused(audio.pause.borrow().as_ref().unwrap()));
    audio.resume_match();
    assert!(audio.pause.borrow().is_none());
    assert!(voice.0.is_paused());
    audio.set_replay_paused(false);
    assert!(!paused(&audio.output));
    assert!(!voice.0.is_paused());
}

#[cfg(test)]
#[test]
fn replay_pause_dialog_plays_one_click_and_a_focus_aware_volume_preview() -> anyhow::Result<()> {
    use crate::{app::ClientApp, input::Input, menus::MenuAction, options::Options};

    let options =
        Options::reference(["--level", "1", "--players", "2", "--mute"].map(String::from))?;
    let mut client = ClientApp::isolated(&options)?;
    client.menus.settings.effects = 50;
    client.menus.settings.music = 50;
    client.audio = Some(super::AudioManager::with_output(Output::idle()));
    client.perform(MenuAction::Replay)?;
    let audio = client.audio.as_ref().unwrap();
    assert!(audio.dialog.get().is_none());
    let voice = audio
        .play_voice(Pcm::new(&[0, 0], 1, 16, 22050).unwrap(), 0)
        .unwrap();
    client.open_pause()?;
    assert!(voice.0.is_paused());
    let mut input = Input::default();
    input.mouse = (405., 319.);
    input.button(true);
    client.update(&input, Duration::from_millis(16))?;
    let dialog = client.audio.as_ref().unwrap().dialog.get().unwrap();
    assert_eq!(dialog.sounds.borrow().len(), 1);
    assert!(!dialog.sounds.borrow()[0].is_paused());
    input.reset();
    input.button(false);
    client.update(&input, Duration::from_millis(32))?;
    input.reset();
    input.mouse = (516., 278.);
    input.button(true);
    client.update(&input, Duration::from_millis(48))?;
    let audio = client.audio.as_ref().unwrap();
    let dialog = audio.dialog.get().unwrap();
    assert_eq!(dialog.sounds.borrow().len(), 1);
    let preview_paused = || dialog.preview.borrow().as_ref().unwrap().is_paused();
    assert!(!preview_paused());
    audio.set_focused(false);
    assert!(preview_paused());
    audio.set_focused(true);
    assert!(!preview_paused());
    assert!(voice.0.is_paused());
    audio.set_volumes(100, 0);
    assert_eq!(dialog.preview.borrow().as_ref().unwrap().volume(), 0.);
    audio.play_menu_cue(
        client.game.retail.as_ref().unwrap(),
        super::MenuCue::IconClick,
    );
    assert_eq!(dialog.sounds.borrow().len(), 1);
    input.reset();
    input.button(false);
    client.update(&input, Duration::from_millis(64))?;
    assert!(client
        .audio
        .as_ref()
        .unwrap()
        .dialog
        .get()
        .unwrap()
        .preview
        .borrow()
        .is_none());
    assert!(voice.0.is_paused());
    Ok(())
}

#[cfg(test)]
#[test]
fn movie_ducking_and_volume_changes_do_not_leak_into_the_next_track() {
    let audio = super::AudioManager::with_output(Output::idle());
    let bytes = include_bytes!("../../../assets/audio/sfx_hover.wav");
    let clip = Pcm::wav(bytes).unwrap();
    let volume = |output: &Output| output.track.borrow().as_ref().unwrap().volume();
    audio.play_bg_music_at_percent(bytes, 70);
    audio.play_movie(clip.samples, clip.rate, clip.channels);
    assert_eq!(volume(&audio.output), 0.0);
    assert_eq!(volume(audio.movie.borrow().as_ref().unwrap()), 1.0);
    audio.set_volumes(0, 100);
    assert_eq!(volume(audio.movie.borrow().as_ref().unwrap()), 0.0);
    audio.set_volumes(50, 50);
    audio.stop_movie();
    assert!(volume(&audio.output) > 0.0);
    audio.stop_music();
    assert!(audio.movie_position().is_none());
    audio.output.play_pcm_track(clip, 0);
    assert_eq!(volume(&audio.output), 1.0);
}

#[cfg(test)]
#[test]
fn looping_decoder_restarts_the_source_without_padding() {
    let bytes = include_bytes!("../../../assets/audio/sfx_hover.wav");
    let frames = Pcm::wav(bytes).unwrap().frames();
    let mut source = music_source(bytes).unwrap();
    let first: Vec<_> = source.by_ref().take(frames).collect();
    assert_eq!(first.len(), frames);
    assert!(first.iter().any(|sample| *sample != 0));
    assert!(source.take(frames).eq(first));
}

#[cfg(test)]
#[test]
fn pcm_cursor_tracks_consumption_across_pause_and_completion() {
    let (sink, mut queue) = Sink::new_idle();
    let buffer = SamplesBuffer::new(2, 22050, vec![0.0; 4410]);
    let (cursor, source) = PcmCursor::track(buffer);
    sink.append(source);
    assert_eq!(cursor.position(&sink), 0);
    queue.by_ref().take(1100).for_each(drop);
    let playing = cursor.position(&sink);
    assert!((500..=550).contains(&playing));
    sink.pause();
    queue.by_ref().take(1100).for_each(drop);
    let paused = cursor.position(&sink);
    queue.by_ref().take(1100).for_each(drop);
    assert_eq!(cursor.position(&sink), paused);
    sink.play();
    queue.by_ref().take(4410).for_each(drop);
    assert_eq!(cursor.position(&sink), 2205);
}
