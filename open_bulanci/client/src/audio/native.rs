use super::Pcm;
use rodio::{buffer::SamplesBuffer, Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::cell::{Cell, RefCell};
use std::io::Cursor;

pub(super) struct Output {
    track: RefCell<Option<Sink>>,
    preview: RefCell<Option<Sink>>,
    sounds: RefCell<Vec<Sink>>,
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
            .chain(self.sounds.borrow().iter())
        {
            if focused {
                sink.play()
            } else {
                sink.pause()
            }
        }
    }
    pub fn stop_music(&self) {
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
    pub fn play_sfx(&self, pcm: Pcm<'_>, pan: i32) {
        let Some(sink) = self.effect_sink() else {
            return;
        };
        sink.append(SamplesBuffer::new(2, pcm.rate, pcm.stereo(pan)));
        self.sounds.borrow_mut().push(sink);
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
        sink.append(
            SamplesBuffer::new(2, pcm.rate, pcm.stereo(0))
                .delay(std::time::Duration::from_millis(delay_ms)),
        );
        self.track.replace(Some(sink));
    }
    pub fn update(&self) {
        self.sounds.borrow_mut().retain(|sink| !sink.empty());
    }
}
