use super::{history::Item, Input, Menus, Page};
use crate::arena::{decode_jpeg, RetailAssets};
use crate::gfx::Texture;
use anyhow::{ensure, Context, Result};
use bulanci_core::eap::Reader;
use std::ops::Range;

const DSM_CLASS: u32 = 76;
const AUDIO_POLL_MS: u64 = 80;

pub struct MovieAudio {
    pub samples: Vec<u8>,
    pub channels: u16,
    pub rate: u32,
}

pub enum MovieEvent {
    Play(MovieAudio),
    Stop,
}

pub(super) struct MovieView {
    pub x: i32,
    pub y: i32,
    pub fallback: u32,
    pub poster: u32,
    pub movie: u32,
}

impl MovieView {
    fn poster(&self, assets: &RetailAssets) -> Option<Texture> {
        if assets.class(self.movie) == Some(DSM_CLASS) {
            assets.texture(self.poster, 0)
        } else {
            None
        }
    }

    fn playable_image(&self, assets: &RetailAssets, active: Option<&Playback>) -> Option<Texture> {
        active
            .filter(|player| player.id == self.movie)
            .map(|player| player.image.clone())
            .or_else(|| self.poster(assets))
    }

    pub fn image(&self, assets: &RetailAssets, active: Option<&Playback>) -> Option<Texture> {
        self.playable_image(assets, active)
            .or_else(|| assets.texture(self.fallback, 0))
    }

    fn hit(&self, assets: &RetailAssets, active: Option<&Playback>, cursor: (i32, i32)) -> bool {
        self.playable_image(assets, active).is_some_and(|texture| {
            (self.x..self.x + texture.width() as i32).contains(&cursor.0)
                && (self.y..self.y + texture.height() as i32).contains(&cursor.1)
        })
    }
}

pub(super) struct Playback {
    id: u32,
    start: u64,
    last_audio_poll: u64,
    bytes_per_second: u64,
    sample_stride: u64,
    audio_len: u64,
    frames: Vec<Range<usize>>,
    index: usize,
    image: Texture,
}

impl Playback {
    fn start(id: u32, bytes: &[u8], start: u64) -> Result<(Self, MovieAudio)> {
        let mut reader = Reader(bytes);
        ensure!(reader.dword()? as usize == bytes.len(), "invalid DSM size");
        let width = reader.dword()?;
        let height = reader.dword()?;
        let _pixel_format = reader.dword()?;
        let _duration_ms = reader.dword()?;
        let frame_count = reader.dword()? as usize;
        let audio_len = reader.dword()? as usize;
        let channels = reader.word()?;
        let bits = reader.word()?;
        let rate = reader.dword()?;
        ensure!(
            matches!(channels, 1 | 2) && bits == 16 && rate > 0,
            "unsupported DSM audio format"
        );
        let stride = usize::from(channels) * 2;
        ensure!(
            audio_len > 0 && audio_len <= reader.0.len() && audio_len % stride == 0,
            "invalid DSM audio length"
        );
        ensure!(
            frame_count > 0 && frame_count <= (reader.0.len() - audio_len) / 8,
            "invalid DSM frame count"
        );
        let mut frames = Vec::with_capacity(frame_count);
        let mut samples = Vec::with_capacity(audio_len);
        for _ in 0..frame_count {
            let size = reader.dword()? as usize;
            let offset = bytes.len() - reader.0.len();
            let jpeg = reader.take(size)?;
            ensure!(jpeg.starts_with(&[0xff, 0xd8]), "invalid DSM frame");
            frames.push(offset..offset + size);
            let size = reader.dword()? as usize;
            ensure!(
                size <= audio_len - samples.len(),
                "oversized DSM audio packet"
            );
            samples.extend_from_slice(reader.take(size)?);
        }
        ensure!(
            reader.0.is_empty() && samples.len() == audio_len,
            "incomplete DSM stream"
        );
        let image = decode_jpeg(&bytes[frames[0].clone()])?;
        ensure!(
            image.width() == width && image.height() == height,
            "invalid DSM frame size"
        );
        let playback = Self {
            id,
            start,
            last_audio_poll: start / AUDIO_POLL_MS,
            bytes_per_second: u64::from(rate) * stride as u64,
            sample_stride: stride as u64,
            audio_len: audio_len as u64,
            frames,
            index: 0,
            image,
        };
        Ok((
            playback,
            MovieAudio {
                samples,
                channels,
                rate,
            },
        ))
    }

    fn poll(&mut self, assets: &RetailAssets, now: u64, cursor: Option<u64>) -> Result<bool> {
        let poll = now / AUDIO_POLL_MS;
        if poll == self.last_audio_poll {
            return Ok(true);
        }
        self.last_audio_poll = poll;
        self.advance(assets, now, cursor)
    }

    fn advance(&mut self, assets: &RetailAssets, now: u64, cursor: Option<u64>) -> Result<bool> {
        let position = if let Some(sample) = cursor {
            let bytes = sample.saturating_mul(self.sample_stride);
            if bytes >= self.audio_len {
                return Ok(false);
            }
            bytes
        } else {
            let elapsed = now.saturating_sub(self.start);
            if elapsed > self.audio_len * 1000 / self.bytes_per_second {
                return Ok(false);
            }
            elapsed * self.bytes_per_second / 1000
        };
        let index = (position * self.frames.len() as u64 / self.audio_len) as usize;
        let index = index.min(self.frames.len() - 1);
        if index != self.index {
            let packet = assets
                .resource(self.id)
                .and_then(|bytes| bytes.get(self.frames[index].clone()))
                .context("missing DSM frame")?;
            let image = decode_jpeg(packet)?;
            ensure!(
                image.width() == self.image.width() && image.height() == self.image.height(),
                "DSM dimensions changed"
            );
            self.image = image;
            self.index = index;
        }
        Ok(true)
    }
}

impl Menus {
    pub(crate) fn movie_playing(&self) -> bool {
        self.movie.is_some()
    }

    pub(crate) fn stop_history_movie(&mut self) -> Option<MovieEvent> {
        self.movie.take().map(|_| MovieEvent::Stop)
    }

    pub fn update_movie(
        &mut self,
        input: &Input,
        assets: Option<&RetailAssets>,
        now: u64,
        audio_cursor: Option<u64>,
    ) -> Option<MovieEvent> {
        let page = self
            .history
            .get(self.settings.history_page)
            .filter(|_| self.page() == Some(Page::History));
        let Some((items, assets)) = page.zip(assets) else {
            return self.movie.take().map(|_| MovieEvent::Stop);
        };
        if let Some((x, y)) = input.either_button_press() {
            let cursor = (x.floor() as i32, y.floor() as i32);
            for item in items {
                let Item::Movie(view) = item else { continue };
                if !view.hit(assets, self.movie.as_ref(), cursor) {
                    continue;
                }
                if self
                    .movie
                    .as_ref()
                    .is_some_and(|player| player.id == view.movie)
                {
                    self.movie = None;
                    return Some(MovieEvent::Stop);
                }
                match Playback::start(view.movie, assets.resource(view.movie)?, now) {
                    Ok((player, track)) => {
                        self.movie = Some(player);
                        return Some(MovieEvent::Play(track));
                    }
                    Err(error) => {
                        eprintln!("Cannot play movie {}: {error:#}", view.movie);
                        return self.movie.take().map(|_| MovieEvent::Stop);
                    }
                }
            }
        }
        let player = self.movie.as_mut()?;
        if items
            .iter()
            .any(|item| matches!(item, Item::Movie(view) if view.movie == player.id))
        {
            match player.poll(assets, now, audio_cursor) {
                Ok(true) => return None,
                Ok(false) => {}
                Err(error) => eprintln!("Cannot advance movie {}: {error:#}", player.id),
            }
        }
        self.movie = None;
        Some(MovieEvent::Stop)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
#[ignore = "requires the supplied game resources"]
fn history_movies_follow_the_sound_cursor_through_the_last_frame() -> Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../orig");
    let assets = RetailAssets::load(&root)?;
    let mut count = 0;
    let pages = super::history::load().expect("History pages");
    for item in pages.into_iter().flatten() {
        let Item::Movie(mut view) = item else {
            continue;
        };
        count += 1;
        let poster = view.poster(&assets).context("missing DSM poster")?;
        let edge = (view.x, view.y + poster.height() as i32);
        assert!(!view.hit(&assets, None, edge));
        let data = assets.resource(view.movie).context("missing DSM source")?;
        let (mut player, audio) = Playback::start(view.movie, data, 0)?;
        assert_eq!(
            view.hit(&assets, Some(&player), edge),
            player.image.height() > poster.height()
        );
        let rate = u64::from(audio.rate);
        let samples = audio.samples.len() as u64 / (u64::from(audio.channels) * 2);
        for index in 0..player.frames.len() {
            let first = (index as u64 * samples).div_ceil(player.frames.len() as u64);
            assert!(player.advance(&assets, 0, Some(first))?);
            assert_eq!(player.index, index);
        }
        let end = samples * 1000 / rate;
        assert!(player.advance(&assets, end, None)?);
        assert_eq!(player.index, player.frames.len() - 1);
        assert!(!player.advance(&assets, end + 1, None)?);
        let byte_count = audio.samples.len() as u64;
        let byte_rate = rate * u64::from(audio.channels) * 2;
        for index in 0..player.frames.len() {
            let first_byte = (index as u64 * byte_count).div_ceil(player.frames.len() as u64);
            let first_ms = (first_byte * 1000).div_ceil(byte_rate);
            assert!(player.advance(&assets, first_ms, None)?);
            assert_eq!(player.index, index, "movie {} at {first_ms}ms", view.movie);
        }
        let (mut delayed, _) = Playback::start(view.movie, data, 37)?;
        assert!(delayed.poll(&assets, 160, None)?);
        let held = delayed.index;
        assert!(delayed.poll(&assets, 239, None)?);
        assert_eq!(delayed.index, held);
        assert!(delayed.poll(&assets, 240, None)?);
        assert!(delayed.index > held);
        let (mut synced, _) = Playback::start(view.movie, data, 0)?;
        assert!(synced.poll(&assets, end, Some(0))?);
        assert_eq!(synced.index, 0);
        assert!(synced.poll(&assets, end + AUDIO_POLL_MS, Some(samples - 1))?);
        assert_eq!(synced.index, synced.frames.len() - 1);
        assert!(!synced.poll(&assets, end + AUDIO_POLL_MS * 2, Some(samples))?);
        assert!(Playback::start(view.movie, &data[..data.len() - 1], 0).is_err());
        view.movie = u32::MAX;
        assert!(view.image(&assets, None).is_some());
        assert!(!view.hit(&assets, None, (view.x, view.y)));
    }
    assert_eq!(count, 4);
    Ok(())
}
