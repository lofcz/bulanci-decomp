use super::attenuation;
use crate::arena::RetailAssets;

#[derive(Clone, Copy)]
pub(super) struct Pcm<'a> {
    pub samples: &'a [u8],
    pub rate: u32,
    pub channels: u16,
}

fn word(bytes: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(off..off + 2)?.try_into().ok()?,
    ))
}
fn int(bytes: &[u8], off: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(off..off + 4)?.try_into().ok()?) as usize)
}

impl<'a> Pcm<'a> {
    pub fn new(samples: &'a [u8], channels: u16, bits: u16, rate: u32) -> Option<Self> {
        if !matches!(channels, 1 | 2)
            || bits != 16
            || !(8000..=192000).contains(&rate)
            || samples.is_empty()
            || samples.len() % (2 * channels as usize) != 0
        {
            return None;
        }
        Some(Self {
            samples,
            channels,
            rate,
        })
    }

    pub fn wav(bytes: &'a [u8]) -> Option<Self> {
        if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
            return None;
        }
        let mut rest = bytes.get(12..)?;
        let mut format = None;
        while rest.len() >= 8 {
            let len = int(rest, 4)?;
            let chunk = rest.get(8..8usize.checked_add(len)?)?;
            match &rest[..4] {
                b"fmt " if word(chunk, 0)? == 1 => {
                    format = Some((word(chunk, 2)?, word(chunk, 14)?, int(chunk, 4)? as u32))
                }
                b"data" => {
                    let (channels, bits, rate) = format?;
                    return Self::new(chunk, channels, bits, rate);
                }
                _ => {}
            }
            rest = rest.get(8 + len + (len & 1)..)?;
        }
        None
    }

    pub fn bank(assets: &'a RetailAssets, id: u32, index: usize) -> Option<Self> {
        let directory = assets.resource(id)?;
        let source = assets.resource(int(directory, 0)? as u32)?;
        Self::sample(directory, source, index)
    }

    fn sample(table: &[u8], source: &'a [u8], index: usize) -> Option<Self> {
        let count = int(table, 8)?;
        if index >= count || count > table.len().saturating_sub(12) / 4 {
            return None;
        }
        let rate = int(source, 8)? as u32;
        let scaled = |size: usize| usize::try_from(size as u64 * rate as u64 / 22050).ok();
        let mut start = scaled(int(table, 4)?)?;
        for i in 0..index {
            start = start.checked_add(scaled(int(table, 12 + i * 4)?)?)?;
        }
        let end = start.checked_add(scaled(int(table, 12 + index * 4)?)?)?;
        let data = source.get(12..)?.get(..int(source, 0)?)?.get(start..end)?;
        Self::new(data, word(source, 4)?, word(source, 6)?, rate)
    }

    pub fn duration_ms(self) -> u64 {
        self.samples.len() as u64 * 1000 / (2 * self.channels as u64 * self.rate as u64)
    }

    pub fn stereo(self, pan: i32) -> Vec<f32> {
        let left = attenuation(-pan.max(0)) / 32768.0;
        let right = attenuation(pan.min(0)) / 32768.0;
        let mut output = Vec::with_capacity(self.samples.len() / self.channels as usize);
        for frame in self.samples.chunks_exact(2 * self.channels as usize) {
            let l = i16::from_le_bytes([frame[0], frame[1]]) as f32;
            let r = if self.channels == 1 {
                l
            } else {
                i16::from_le_bytes([frame[2], frame[3]]) as f32
            };
            output.extend([left * l, right * r]);
        }
        output
    }
}

pub(super) fn music(bytes: &[u8]) -> Option<&[u8]> {
    bytes.get(16..)?.get(..int(bytes, 0)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bank_offsets_and_lengths_scale_at_the_source_rate() {
        let table: Vec<u8> = [777u32, 2, 2, 4, 6]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        let mut source: Vec<u8> = [24u32, 1 + (16 << 16), 44100]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        source.extend(0..24);
        assert_eq!(
            Pcm::sample(&table, &source, 0).unwrap().samples,
            &source[16..24]
        );
        assert_eq!(
            Pcm::sample(&table, &source, 1).unwrap().samples,
            &source[24..]
        );
        assert!(Pcm::sample(&table, &source, 2).is_none());
        assert!(Pcm::sample(&table, &source[..35], 1).is_none());
    }

    #[test]
    fn movie_pcm_preserves_both_stereo_channels_and_the_sample_clock() {
        let frames: Vec<_> = [0, 64, 0, 192]
            .into_iter()
            .cycle()
            .take(44100 * 4)
            .collect();
        let clip = Pcm::new(&frames, 2, 16, 44100).unwrap();
        assert_eq!(clip.duration_ms(), 1000);
        assert_eq!(clip.stereo(0)[..4], [0.5, -0.5, 0.5, -0.5]);
        assert!(Pcm::new(&frames[1..], 2, 16, 44100).is_none());
        assert!(Pcm::new(&frames, 0, 16, 44100).is_none());
        assert!(Pcm::new(&frames, 1, 16, 0).is_none());
    }

    #[test]
    fn directsound_pan_attenuates_the_far_channel_only() {
        let pcm = Pcm::new(&[0, 64, 0, 192], 1, 16, 22050).unwrap();
        assert_eq!(pcm.stereo(0), [0.5, 0.5, -0.5, -0.5]);
        let left = pcm.stereo(-1500);
        let right = pcm.stereo(1500);
        assert_eq!(left[0], 0.5);
        assert_eq!(right[1], 0.5);
        assert!((left[1] - 0.088_913_97).abs() < 0.000_001);
        assert_eq!(right[0], left[1]);
        assert_eq!(right[2], -right[0]);
    }

    #[test]
    fn menu_wav_reader_handles_every_sample_without_a_device() {
        for bytes in [
            include_bytes!("../../../assets/audio/sfx_hover.wav").as_slice(),
            include_bytes!("../../../assets/audio/sfx_radio_click.wav"),
            include_bytes!("../../../assets/audio/sfx_history.wav"),
            include_bytes!("../../../assets/audio/sfx_quit.wav"),
            include_bytes!("../../../assets/audio/sfx_force_exit.wav"),
            include_bytes!("../../../assets/audio/sfx_alt_exit.wav"),
            include_bytes!("../../../assets/audio/sfx_start.wav"),
        ] {
            let pcm = Pcm::wav(bytes).unwrap();
            assert_eq!((pcm.rate, pcm.channels), (48000, 1));
            assert_eq!(pcm.duration_ms(), pcm.samples.len() as u64 / 96);
            assert!(Pcm::wav(&bytes[..bytes.len() - 1]).is_none());
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires the supplied executable in orig"]
    fn supplied_banks_cover_every_index_and_level_music_decodes() {
        use rodio::{Decoder, Source};
        let retail = RetailAssets::load(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig/bulanci.exe"),
        )
        .unwrap();
        for (i, count) in [5, 5, 3, 8, 41].into_iter().enumerate() {
            let id = 0x10000 + i as u32;
            let table = retail.resource(id).unwrap();
            let source = retail.resource(int(table, 0).unwrap() as u32).unwrap();
            let mut used = 0;
            for index in 0..count {
                let clip = Pcm::bank(&retail, id, index).unwrap();
                assert_eq!((clip.channels, clip.rate), (1, 22050));
                assert!(clip.duration_ms() > 0);
                used += clip.samples.len();
            }
            assert!(Pcm::bank(&retail, id, count).is_none());
            assert_eq!(used, source.len() - 12);
        }
        for id in 65861..=65869 {
            let raw = retail.resource(id).unwrap();
            let compressed = music(raw).unwrap();
            assert_eq!(compressed.len() + 16, raw.len());
            let mut decoder = Decoder::new(std::io::Cursor::new(compressed.to_vec())).unwrap();
            assert_eq!((decoder.channels(), decoder.sample_rate()), (2, 44100));
            assert!(decoder.next().is_some());
        }
    }
}
