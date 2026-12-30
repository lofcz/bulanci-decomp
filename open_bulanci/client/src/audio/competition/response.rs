use super::{Cue, Pcm};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Response {
    delay: u16,
    scatter: [u16; 2],
    pitch: u16,
}

impl Default for Response {
    fn default() -> Self {
        Self {
            delay: 0,
            scatter: [0; 2],
            pitch: 100,
        }
    }
}

impl Cue {
    pub(super) fn texture(mut self, secondary: Cue, gain: f32, delay: u16, pitch: u16) -> Self {
        self.texture = Some((secondary.clip, gain));
        self.response.delay = delay;
        self.response.pitch = pitch;
        self
    }

    pub(super) fn scatter(mut self, first: u16, second: u16) -> Self {
        self.response.scatter = [first, second];
        self
    }
}

#[derive(Clone, Copy)]
struct Tap {
    start: usize,
    end: usize,
    speed: f32,
    gain: f32,
}

pub(super) struct Layer<'a> {
    clip: Pcm<'a>,
    taps: [Tap; 3],
    count: usize,
}

impl Response {
    pub(super) fn mix(self, texture: (Pcm<'_>, f32), output_rate: u32) -> Layer<'_> {
        let (clip, gain) = texture;
        let tap = |delay: u16, pitch: u16, relative: f32| {
            let start = (u32::from(delay) * output_rate / 1000) as usize;
            let speed = clip.rate as f32 * f32::from(pitch) / (output_rate as f32 * 100.);
            let end = start + (clip.frames() as f32 / speed).ceil() as usize;
            Tap {
                start,
                end,
                speed,
                gain: gain * relative,
            }
        };
        let [first, second] = self.scatter;
        let pitch = self.pitch;
        let taps = [
            tap(self.delay, pitch, 1.),
            tap(first, pitch + 23, 0.54),
            tap(second, pitch - 13, 0.31),
        ];
        Layer {
            clip,
            taps,
            count: if second == 0 { 1 } else { 3 },
        }
    }
}

pub(super) fn at(clip: Pcm<'_>, index: usize) -> f32 {
    let channels = usize::from(clip.channels);
    let offset = index * channels * 2;
    let Some(frame) = clip.samples.get(offset..offset + channels * 2) else {
        return 0.;
    };
    let left = f32::from(i16::from_le_bytes([frame[0], frame[1]]));
    if channels == 2 {
        let right = f32::from(i16::from_le_bytes([frame[2], frame[3]]));
        (left + right) * 0.5
    } else {
        left
    }
}

impl Layer<'_> {
    pub(super) fn len(&self) -> usize {
        self.taps[..self.count]
            .iter()
            .map(|tap| tap.end)
            .max()
            .unwrap_or_default()
    }

    pub(super) fn sample(&self, index: usize) -> f32 {
        let mut value = 0.;
        for tap in &self.taps[..self.count] {
            if index < tap.start || index >= tap.end {
                continue;
            }
            let cursor = (index - tap.start) as f32 * tap.speed;
            let source = cursor as usize;
            let start = at(self.clip, source);
            let next = at(self.clip, source + 1);
            value += (start + (next - start) * cursor.fract()) * tap.gain;
        }
        value
    }
}
