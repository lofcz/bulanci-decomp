use super::Pcm;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, AudioScheduledSourceNode,
    Event, GainNode, Window,
};

const GESTURES: [&str; 3] = ["pointerdown", "touchend", "keydown"];

struct Track {
    generation: u64,
    source: Option<AudioBufferSourceNode>,
    pcm_start: Option<(f64, u32)>,
}

pub(super) struct Voice {
    source: AudioBufferSourceNode,
    ended: Rc<Cell<bool>>,
    _on_end: Closure<dyn Fn()>,
}

impl Voice {
    pub fn finished(&self) -> bool {
        self.ended.get()
    }
}

impl Drop for Voice {
    fn drop(&mut self) {
        AudioScheduledSourceNode::set_onended(&self.source, None);
        if !self.finished() {
            let _ = AudioScheduledSourceNode::stop(&self.source);
        }
    }
}

pub(super) struct Output {
    context: AudioContext,
    music: GainNode,
    effects: GainNode,
    preview: RefCell<Option<AudioBufferSourceNode>>,
    active: Rc<Cell<bool>>,
    window: Window,
    wake: Closure<dyn Fn(Event)>,
    track: Rc<RefCell<Track>>,
}

fn play(
    context: &AudioContext,
    buffer: &AudioBuffer,
    gain: &GainNode,
    repeat: bool,
    when: f64,
) -> Result<AudioBufferSourceNode, JsValue> {
    let source = context.create_buffer_source()?;
    source.set_buffer(Some(buffer));
    source.set_loop(repeat);
    source.connect_with_audio_node(gain)?;
    source.start_with_when(when)?;
    Ok(source)
}

impl Output {
    pub fn new() -> Option<Self> {
        let window = web_sys::window()?;
        let context = AudioContext::new().ok()?;
        let music = context.create_gain().ok()?;
        let effects = context.create_gain().ok()?;
        music.connect_with_audio_node(&context.destination()).ok()?;
        effects
            .connect_with_audio_node(&context.destination())
            .ok()?;
        let active = Rc::new(Cell::new(true));
        let wake = {
            let active = active.clone();
            let context = context.clone();
            Closure::wrap(Box::new(move |_: Event| {
                if active.get() && context.state() == AudioContextState::Suspended {
                    let _ = context.resume();
                }
            }) as Box<dyn Fn(Event)>)
        };
        let output = Self {
            context,
            music,
            effects,
            preview: RefCell::default(),
            active,
            window,
            wake,
            track: Rc::new(RefCell::new(Track {
                generation: 0,
                source: None,
                pcm_start: None,
            })),
        };
        for event in GESTURES {
            output
                .window
                .add_event_listener_with_callback(event, output.wake.as_ref().unchecked_ref())
                .ok()?;
        }
        Some(output)
    }

    pub fn auxiliary(&self) -> Option<Self> {
        Self::new()
    }

    pub fn set_volumes(&self, music: f32, effects: f32) {
        self.music.gain().set_value(music);
        self.effects.gain().set_value(effects);
    }

    pub fn set_focused(&self, focused: bool) {
        if self.active.replace(focused) != focused {
            let _ = if focused {
                self.context.resume()
            } else {
                self.context.suspend()
            };
        }
    }

    pub fn pcm_position(&self) -> Option<u64> {
        let (start, rate) = self.track.borrow().pcm_start?;
        Some(((self.context.current_time() - start) * f64::from(rate)) as u64)
    }

    pub fn stop_music(&self) {
        let mut track = self.track.borrow_mut();
        track.pcm_start = None;
        track.generation = track.generation.wrapping_add(1);
        if let Some(source) = track.source.take() {
            let _ = AudioScheduledSourceNode::stop(&source);
        }
    }

    pub fn play_music(&self, bytes: &[u8]) {
        self.stop_music();
        let data = js_sys::Uint8Array::from(bytes);
        let Ok(promise) = self.context.decode_audio_data(&data.buffer()) else {
            return;
        };
        let generation = self.track.borrow().generation;
        let pending = Rc::downgrade(&self.track);
        let context = self.context.clone();
        let gain = self.music.clone();
        spawn_local(async move {
            let Ok(value) = JsFuture::from(promise).await else {
                return;
            };
            let Ok(buffer) = value.dyn_into::<AudioBuffer>() else {
                return;
            };
            let Some(track) = pending.upgrade() else {
                return;
            };
            let mut track = track.borrow_mut();
            if track.generation == generation {
                track.source = play(&context, &buffer, &gain, true, 0.0).ok();
            }
        });
    }

    fn pcm(&self, pcm: Pcm<'_>, pan: i32) -> Result<AudioBuffer, JsValue> {
        let buffer = self
            .context
            .create_buffer(2, pcm.frames() as u32, pcm.rate as f32)?;
        let mut plane = Vec::with_capacity(pcm.frames());
        for channel in 0..2 {
            plane.clear();
            plane.extend(pcm.channel(channel, pan));
            buffer.copy_to_channel(&plane, channel as i32)?;
        }
        Ok(buffer)
    }
    pub fn play_sfx(&self, pcm: Pcm<'_>, pan: i32) {
        if let Ok(buffer) = self.pcm(pcm, pan) {
            let _ = play(&self.context, &buffer, &self.effects, false, 0.0);
        }
    }
    pub fn play_voice(&self, pcm: Pcm<'_>, pan: i32) -> Option<Voice> {
        let buffer = self.pcm(pcm, pan).ok()?;
        let source = play(&self.context, &buffer, &self.effects, false, 0.0).ok()?;
        let ended = Rc::new(Cell::new(false));
        let signal = ended.clone();
        let on_end = Closure::wrap(Box::new(move || signal.set(true)) as Box<dyn Fn()>);
        AudioScheduledSourceNode::set_onended(&source, Some(on_end.as_ref().unchecked_ref()));
        Some(Voice {
            source,
            ended,
            _on_end: on_end,
        })
    }
    pub fn stop_preview(&self) {
        if let Some(source) = self.preview.take() {
            let _ = AudioScheduledSourceNode::stop(&source);
        }
    }
    pub fn start_preview(&self, pcm: Pcm<'_>, repeat: bool) {
        if let Ok(buffer) = self.pcm(pcm, 0) {
            self.preview
                .replace(play(&self.context, &buffer, &self.effects, repeat, 0.0).ok());
        }
    }
    pub fn play_pcm_track(&self, pcm: Pcm<'_>, delay_ms: u64) {
        self.stop_music();
        if let Ok(buffer) = self.pcm(pcm, 0) {
            let start = self.context.current_time() + delay_ms as f64 / 1000.0;
            if let Ok(source) = play(&self.context, &buffer, &self.music, false, start) {
                let mut track = self.track.borrow_mut();
                track.source = Some(source);
                track.pcm_start = Some((start, pcm.rate));
            }
        }
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        for event in GESTURES {
            let _ = self
                .window
                .remove_event_listener_with_callback(event, self.wake.as_ref().unchecked_ref());
        }
        self.stop_music();
        self.stop_preview();
        let _ = self.context.close();
    }
}
