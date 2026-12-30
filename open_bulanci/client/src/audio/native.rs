use super::Pcm;
use rodio::{buffer::SamplesBuffer, Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::cell::{Cell, RefCell};
use std::io::Cursor;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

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

pub(super) struct Output {
    track: RefCell<Option<Sink>>,
    cursor: RefCell<Option<PcmCursor>>,
    preview: RefCell<Option<Sink>>,
    sounds: RefCell<Vec<Arc<Sink>>>,
    music: Cell<f32>,
    effects: Cell<f32>,
    focused: Cell<bool>,
    handle: OutputStreamHandle,
    _stream: Option<OutputStream>,
}
impl Output {
    pub fn new() -> Option<Self> {
        let (_stream, handle) = OutputStream::try_default().ok()?;
        Some(Self::with_stream(handle, Some(_stream)))
    }
    fn with_stream(handle: OutputStreamHandle, _stream: Option<OutputStream>) -> Self {
        Self {
            track: RefCell::default(),
            cursor: RefCell::default(),
            preview: RefCell::default(),
            sounds: RefCell::default(),
            music: Cell::new(1.0),
            effects: Cell::new(1.0),
            focused: Cell::new(true),
            handle,
            _stream,
        }
    }
    pub fn auxiliary(&self) -> Option<Self> {
        Some(Self::with_stream(self.handle.clone(), None))
    }
    pub fn set_volumes(&self, music: f32, effects: f32) {
        self.music.set(music);
        self.effects.set(effects);
        if let Some(track) = self.track.borrow().as_ref() {
            track.set_volume(music);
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
        self.focused.set(focused);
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
        let Ok(decoder) = Decoder::new(Cursor::new(bytes.to_vec())) else {
            return;
        };
        let Ok(sink) = Sink::try_new(&self.handle) else {
            return;
        };
        sink.set_volume(self.music.get());
        if !self.focused.get() {
            sink.pause();
        }
        sink.append(decoder.repeat_infinite());
        self.track.replace(Some(sink));
    }
    fn effect_sink(&self) -> Option<Sink> {
        let sink = Sink::try_new(&self.handle).ok()?;
        sink.set_volume(self.effects.get());
        if !self.focused.get() {
            sink.pause();
        }
        Some(sink)
    }
    fn start_effect(&self, pcm: Pcm<'_>, pan: i32) -> Option<Arc<Sink>> {
        let sink = Arc::new(self.effect_sink()?);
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
        let Some(sink) = self.effect_sink() else {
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
        let Ok(sink) = Sink::try_new(&self.handle) else {
            return;
        };
        sink.set_volume(self.music.get());
        if !self.focused.get() {
            sink.pause();
        }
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
