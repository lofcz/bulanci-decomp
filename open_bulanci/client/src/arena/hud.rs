use super::RetailAssets;
use crate::font::{utf32_to_cp1250, BitmapFont, BitmapFontProvider};
use crate::gfx::{Canvas, Color, Rect, Texture, HEIGHT};
use bulanci_core::engine::{EngineSimulation, TICK_RATE};
use bulanci_core::lockstep::{Phase, Predictor, Snapshot};
use bulanci_core::replay::Replay;
use bulanci_core::{Player, RoundMode, Weapon, WorldState};
use std::cell::Cell;

const PANEL: u32 = 0x10075;
const PORTRAIT_FRAME: u32 = 0x10080;
const PORTRAIT: u32 = 0x1001d;
const ELIMINATED: u32 = 0x10016;
const SPELLS: u32 = 0x1004e;
const DIGITS: u32 = 0x10076;
const DIGIT_FRAME: u32 = 0x10021;
const AMMO_PANEL: u32 = 0x100a6;
const DETONATOR: u32 = 0x100a5;
const RELOAD_BAR: u32 = 0x1007c;
const BUTTON_FONT: u32 = 0x100ae;
const LABEL_OPACITY: u8 = 0x90;
const PANEL_LEFT: [i32; 4] = [12, 149, 556, 693];

#[derive(Default)]
pub struct Hud {
    scores: [ScoreTrack; PANEL_LEFT.len()],
    countdown: Vec<(u32, u32)>,
    score_offset_ms: u32,
    digit_heights: Option<(u32, u32)>,
}

#[derive(Default)]
struct ScoreTrack {
    changes: Vec<(u32, i32)>,
    predicted: Vec<(u32, i32)>,
    projecting: bool,
    rendered: Cell<Option<(usize, Counter)>>,
}

impl Hud {
    pub(crate) fn load_counter(&mut self, assets: &RetailAssets) {
        self.digit_heights = assets
            .sprite(DIGIT_FRAME)
            .zip(assets.sprite(DIGITS))
            .filter(|(frame, strip)| frame.height > 0 && frame.height * 10 <= strip.height)
            .map(|(frame, strip)| (frame.height as u32, strip.height as u32));
    }

    fn sync_counter_clock(&mut self, sim: &EngineSimulation, tick: u64) {
        let elapsed = tick.saturating_mul(1000) / TICK_RATE;
        self.score_offset_ms = elapsed.saturating_sub(sim.elapsed_ms()) as u32;
    }

    pub(crate) fn record_tick(&mut self, sim: &EngineSimulation, tick: u64) {
        self.sync_counter_clock(sim, tick);
        self.record_scores(&sim.state, sim.elapsed_ms() as u32);
    }

    pub(crate) fn score_timer_pending(&self, sim: &EngineSimulation) -> bool {
        let Some((height, strip)) = self.digit_heights else {
            return false;
        };
        let now = self.score_time(sim.elapsed_ms() as u32);
        sim.state.players.iter().any(|player| {
            self.scores
                .get(player.id as usize)
                .is_some_and(|track| track.sample(player.score, now, height, strip).scrolling)
        })
    }

    fn score_time(&self, now: u32) -> u32 {
        now.saturating_add(self.score_offset_ms)
    }

    pub(crate) fn record_scores(&mut self, world: &WorldState, now: u32) {
        let second = now / 1000;
        if world.round.rules.training && self.countdown.last().is_none_or(|&(at, _)| at < second) {
            self.countdown.push((second, world.round.remaining_seconds));
        }
        let now = self.score_time(now);
        for player in world.players.iter().filter(|player| !player.is_bot()) {
            let Some(track) = self.scores.get_mut(player.id as usize) else {
                continue;
            };
            if track
                .changes
                .last()
                .is_none_or(|&(time, value)| now >= time && value != player.score)
            {
                track.changes.push((now, player.score));
            }
        }
    }

    pub(crate) fn timer_seconds(&self, world: &WorldState, now: u32) -> u32 {
        let second = now / 1000;
        let end = self.countdown.partition_point(|&(at, _)| at <= second);
        match self.countdown[..end].last() {
            Some(&(at, value)) if at == second || world.round.finished => value,
            _ => world.round.remaining_seconds,
        }
    }

    pub(crate) fn record_network_scores(&mut self, peer: &Predictor) {
        let confirmed = peer.confirmed_snapshot();
        if confirmed.phase != Phase::Lobby {
            self.record_tick(&confirmed.simulation, confirmed.tick);
        }
        self.sync_counter_clock(peer.simulation(), peer.tick());
        for track in &mut self.scores {
            track.projecting = peer.tick() > confirmed.tick;
            track.predicted.clear();
        }
        for sample in peer.predicted_scores() {
            let now = self.score_time(sample.elapsed_ms);
            for (track, value) in self.scores.iter_mut().zip(sample.values) {
                let Some(value) = value else { continue };
                let previous = track.predicted.last().or_else(|| track.changes.last());
                if previous.is_none_or(|&(_, old)| old != value) {
                    track.predicted.push((now, value));
                }
            }
        }
    }

    pub(crate) fn recover_scores(&mut self, initial: Snapshot, peer: &Predictor) {
        if self.replay_scores(initial, peer).is_err() {
            let sim = &peer.confirmed_snapshot().simulation;
            for player in &sim.state.players {
                if let Some(track) = self.scores.get_mut(player.id as usize) {
                    if track
                        .changes
                        .last()
                        .is_some_and(|&(_, old)| old != player.score)
                    {
                        *track = ScoreTrack::default();
                    }
                }
            }
        }
    }

    fn replay_scores(&mut self, initial: Snapshot, peer: &Predictor) -> anyhow::Result<()> {
        let mut tail = Replay::new(initial);
        tail.record_confirmed(peer)?;
        let mut player = tail.into_player()?;
        while player.advance()? {
            let snapshot = player.snapshot();
            if snapshot.phase != Phase::Lobby {
                self.record_tick(&snapshot.simulation, snapshot.tick);
            }
        }
        Ok(())
    }

    pub(crate) fn rewind_scores(&mut self) {
        for track in &mut self.scores {
            track.rendered.set(None);
        }
    }
}

impl ScoreTrack {
    fn sample(&self, value: i32, now: u32, height: u32, strip: u32) -> Counter {
        let (seen, mut counter) = self.rendered.get().unwrap_or_else(|| {
            let (time, initial) = self.changes.first().copied().unwrap_or((now, value));
            (0, Counter::new(initial, time, height))
        });
        let end = seen + self.changes[seen..].partition_point(|&(time, _)| time <= now);
        for &(time, target) in &self.changes[seen..end] {
            counter.update(target, time, height, strip);
        }
        let confirmed = counter;
        for &(time, target) in &self.predicted {
            if time > now {
                break;
            }
            counter.update(target, time, height, strip);
        }
        counter.update(value, now, height, strip);
        self.rendered.set(Some((
            end,
            if self.projecting { confirmed } else { counter },
        )));
        counter
    }
}

#[derive(Clone, Copy)]
struct Counter {
    value: i32,
    offsets: [u32; 3],
    increasing: bool,
    negative: bool,
    scrolling: bool,
    last_step: u32,
}

impl Counter {
    const INTERVAL_MS: u32 = 100;

    fn positions(value: i32, height: u32) -> [u32; 3] {
        [100, 10, 1].map(|place| value.unsigned_abs() / place % 10 * height)
    }

    fn new(value: i32, now: u32, height: u32) -> Self {
        Self {
            value,
            offsets: Self::positions(value, height),
            increasing: true,
            negative: value < 0,
            scrolling: false,
            last_step: now,
        }
    }

    fn update(&mut self, value: i32, now: u32, height: u32, strip: u32) {
        if now < self.last_step {
            *self = Self::new(value, now, height);
            return;
        }
        let steps = (now - self.last_step) / Self::INTERVAL_MS;
        let target = Self::positions(self.value, height);
        if steps > 0 && self.scrolling {
            self.scrolling = false;
            for (offset, end) in self.offsets.iter_mut().zip(target) {
                let distance = if self.increasing {
                    (end + strip - *offset) % strip
                } else {
                    (*offset + strip - end) % strip
                };
                let delta = steps.min(distance);
                self.scrolling |= distance >= steps;
                *offset = (*offset
                    + if self.increasing {
                        delta
                    } else {
                        strip - delta
                    })
                    % strip;
            }
            self.last_step += steps * Self::INTERVAL_MS;
            self.negative = self.value < 0;
        }
        if self.value != value {
            if self.offsets == Self::positions(value, height) {
                self.negative = value < 0;
            } else if !self.scrolling {
                self.scrolling = true;
                self.last_step = now;
            }
            self.increasing = value.unsigned_abs() > self.value.unsigned_abs();
            self.value = value;
        }
    }
}

pub(super) fn blit(canvas: &mut Canvas, texture: &Texture, x: i32, y: i32) {
    let dst = Rect::new(
        x as f32,
        y as f32,
        texture.width() as f32,
        texture.height() as f32,
    );
    canvas.sprite(texture, None, dst, Color::WHITE);
}

fn section(canvas: &mut Canvas, texture: &Texture, src: Rect, x: i32, y: i32) {
    let dst = Rect::new(x as f32, y as f32, src.width, src.height);
    canvas.sprite(texture, Some(src), dst, Color::WHITE);
}

fn icon(canvas: &mut Canvas, assets: &RetailAssets, id: u32, x: i32, y: i32) {
    if let Some(texture) = assets.texture(id, 0) {
        blit(canvas, &texture, x, y);
    }
}

fn weapon_icons(weapon: Weapon) -> (u32, u32) {
    match weapon {
        Weapon::Pistol => (0x100ac, 0x1006c),
        Weapon::Shotgun => (0x100a9, 0x100a0),
        Weapon::Mine => (0x100aa, 0x100a3),
        Weapon::Detonator => (0x100ab, DETONATOR),
        Weapon::MachineGun => (0x100a8, 0x100a2),
        Weapon::RocketLauncher => (0x100a7, 0x100a1),
    }
}

fn ammo(canvas: &mut Canvas, assets: &RetailAssets, player: &Player, x: i32, y: i32) {
    let Some(panel) = assets.texture(AMMO_PANEL, 0) else {
        return;
    };
    blit(canvas, &panel, x, y);
    let capacity = i32::from(player.weapon.capacity());
    let amount = i32::from(player.ammo[player.weapon as usize]);
    if player.weapon == Weapon::Pistol && amount == 0 {
        if let Some(bar) = assets.texture(RELOAD_BAR, 0) {
            let width = bar.width() * u32::from(player.reload_progress.min(15)) / 15;
            let source = Rect::new(0., 0., width as f32, bar.height() as f32);
            section(canvas, &bar, source, x + 1, y + 1);
        }
    } else if player.weapon == Weapon::Detonator {
        icon(canvas, assets, DETONATOR, x, y);
    } else if let Some(round) = assets.texture(weapon_icons(player.weapon).1, 0) {
        let w = round.width() as i32;
        let gap = (panel.width() as i32 - w * capacity) as f32 / capacity as f32;
        let start = x + (gap * 0.5 + 0.5) as i32;
        for i in 0..amount {
            let left = start + (i as f32 * gap + 0.5) as i32 + i * w;
            blit(canvas, &round, left, y + 2);
        }
    }
}

fn score(
    canvas: &mut Canvas,
    assets: &RetailAssets,
    hud: &Hud,
    player: &Player,
    now: u32,
    x: i32,
    y: i32,
) {
    let Some(strip) = assets.texture(DIGITS, 0) else {
        return;
    };
    let Some(frame) = assets.texture(DIGIT_FRAME, 0) else {
        return;
    };
    if frame.height() * 10 > strip.height() {
        return;
    }
    let counter = hud.scores[player.id as usize].sample(
        player.score,
        hud.score_time(now),
        frame.height(),
        strip.height(),
    );
    let w = frame.width() as i32;
    let h = frame.height();
    let mut left = x;
    for offset in counter.offsets {
        let rows = h.min(strip.height() - offset);
        let src = Rect::new(0., offset as f32, w as f32, rows as f32);
        section(canvas, &strip, src, left, y);
        if rows < h {
            let src = Rect::new(0., 0., w as f32, (h - rows) as f32);
            section(canvas, &strip, src, left, y + rows as i32);
        }
        if counter.negative {
            canvas.fill_channels(
                Rect::new(left as f32, y as f32, w as f32, h as f32),
                [255, 0, 0],
                [175, 0, 0],
            );
        }
        blit(canvas, &frame, left, y);
        left += w + 2;
    }
}

fn spells(canvas: &mut Canvas, assets: &RetailAssets, player: &Player, x: i32, y: i32) {
    let Some(strip) = assets.texture(SPELLS, 0) else {
        return;
    };
    let icons = [
        (player.invisible, 25, 11),
        (player.invulnerable, 0, 11),
        (player.unlimited_ammo, 13, 10),
    ];
    for (enabled, left, width) in icons {
        if enabled {
            let src = Rect::new(left as f32, 0., width as f32, 14.);
            section(canvas, &strip, src, x + left, y);
        }
    }
}

fn label<const N: usize>(
    canvas: &mut Canvas,
    font: &BitmapFont,
    atlas: &Texture,
    lines: [&str; N],
    area: Rect,
    color: Color,
) {
    let widths = lines.map(|text| (font.measure(text, 1) as i32 - 1).max(0));
    let widest = widths.into_iter().max().unwrap_or_default();
    let start = area.x as i32 + (area.width as i32 - widest) / 2;
    let mut top = area.y as i32 + (area.height as i32 - font.line_height as i32 * N as i32) / 2;
    let right = (area.x + area.width) as i32;
    for (text, width) in lines.into_iter().zip(widths) {
        let mut x = start + (widest - width) / 2;
        for ch in text.chars() {
            let glyph = font.glyphs[utf32_to_cp1250(ch as u32) as usize];
            if glyph.width == 0 {
                x += font.default_width as i32 / 4 + 1;
                continue;
            }
            let left = x.max(area.x as i32);
            let width = right.min(x + glyph.width as i32) - left;
            if width > 0 && glyph.height > glyph.offset_y {
                let y = glyph.offset_y as f32;
                let h = (glyph.height - glyph.offset_y) as f32;
                let source = Rect::new(
                    (glyph.offset_x as i32 + left - x) as f32,
                    y,
                    width as f32,
                    h,
                );
                let dest = Rect::new(left as f32, top as f32 + y, width as f32, h);
                canvas.sprite(atlas, Some(source), dest, color);
            }
            x += glyph.width as i32 + 1;
        }
        top += font.line_height as i32;
    }
}

fn timer(
    canvas: &mut Canvas,
    assets: &RetailAssets,
    fonts: &BitmapFontProvider,
    world: &WorldState,
    seconds: u32,
    y: i32,
) {
    let Some(atlas) = assets.timer_font.get_or_init(|| {
        let sprite = assets.sprite(BUTTON_FONT)?;
        let rgba = sprite
            .indices(0)?
            .flat_map(|index| match index {
                1 => [0, 0, 0, 255],
                2 => [96, 96, 96, 255],
                3 => [144, 144, 144, 255],
                _ => [0, 0, 0, 0],
            })
            .collect();
        Texture::from_rgba(sprite.width as u32, sprite.height as u32, rgba).ok()
    }) else {
        return;
    };
    let font = fonts.pick(16);
    let area = Rect::new(358., (y + 45) as f32, 86., 50.);
    let color = Color::new(255, 255, 255, LABEL_OPACITY);
    if world.round.rules.mode == RoundMode::TimeLimit {
        label(canvas, font, atlas, [&seconds.to_string()], area, color);
        return;
    }
    if !world.players.iter().any(|p| match world.round.rules.mode {
        RoundMode::ScoreLimit => !p.is_bot() && p.kills > 0,
        RoundMode::DeathLimit => p.deaths > 0,
        RoundMode::TimeLimit => false,
    }) {
        return;
    }
    let players = world.players.iter().filter(|p| !p.is_bot());
    if let Some(leader) = players.max_by_key(|p| (p.score, p.id)) {
        label(
            canvas,
            font,
            atlas,
            [
                &format!(" {} ", leader.name),
                &format!(" {} ", leader.score),
            ],
            area,
            color,
        );
    }
}

pub(super) fn draw(
    canvas: &mut Canvas,
    assets: &RetailAssets,
    fonts: &BitmapFontProvider,
    world: &WorldState,
    now: u32,
    hud: &Hud,
) {
    let Some(panel) = assets.texture(PANEL, 0) else {
        return;
    };
    let y = HEIGHT as i32 - panel.height() as i32;
    blit(canvas, &panel, 0, y);
    for player in world.players.iter().filter(|p| !p.is_bot()) {
        let Some(&left) = PANEL_LEFT.get(player.id as usize) else {
            continue;
        };
        let name = Rect::new((left + 4) as f32, (y + 9) as f32, 88., 13.);
        let font = fonts.pick(13);
        label(
            canvas,
            font,
            &font.atlas,
            [&player.name],
            name,
            Color::new(206, 206, 206, LABEL_OPACITY),
        );
        icon(canvas, assets, PORTRAIT_FRAME, left + 5, y + 40);
        let x = left + 6;
        let top = y + 41;
        let Some(portrait) = assets.tinted(PORTRAIT, 0, player.color) else {
            continue;
        };
        blit(canvas, &portrait, x, top);
        if world.round.rules.mode == RoundMode::DeathLimit
            && player.deaths >= world.round.rules.limit as i32
        {
            icon(canvas, assets, ELIMINATED, left + 35, y + 60);
        }
        spells(canvas, assets, player, x, top);
        if world.round.paused_slots & (1 << player.id) != 0 {
            let width = portrait.width() as i32;
            let height = portrait.height() as i32;
            canvas.draw_rectangle(x, top, width, height, Color::new(0, 0, 0, 159));
            label(
                canvas,
                font,
                &font.atlas,
                ["Pauza"],
                Rect::new(x as f32, top as f32, width as f32, height as f32),
                Color::new(238, 238, 238, 255),
            );
        }
        let right = x + portrait.width() as i32 + 3;
        let bottom = top + portrait.height() as i32;
        ammo(canvas, assets, player, x, bottom + 3);
        if let Some(weapon) = assets.texture(weapon_icons(player.weapon).0, 0) {
            blit(canvas, &weapon, right, bottom - weapon.height() as i32);
        }
        score(canvas, assets, hud, player, now, right, top);
    }
    timer(
        canvas,
        assets,
        fonts,
        world,
        hud.timer_seconds(world, now),
        y,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use bulanci_core::lockstep::{Authority, Command, InputFrame, MatchConfig, RosterEntry};
    use bulanci_core::{BonusKind, FrameInputs, RoundRules};

    fn hourglass_replay() -> anyhow::Result<Replay> {
        let config = MatchConfig {
            capacity: 1,
            rules: RoundRules::training(),
            ..Default::default()
        };
        let roster = vec![RosterEntry {
            id: 0,
            name: "Player 1".into(),
            team: 0,
        }];
        let sim = config.simulation()?;
        let mut host = Authority::new(config, sim, roster)?;
        host.schedule(1, Command::Start)?;
        host.advance()?;
        let mut start = host.snapshot();
        let pos = start.simulation.player(0).unwrap().pos;
        start.simulation.place_bonus(BonusKind::Time, pos);
        start.hash = start.state_hash()?;
        let mut host = Authority::from_snapshot(start.clone())?;
        let mut replay = Replay::new(start);
        for tick in 2..=TICK_RATE {
            host.submit(InputFrame {
                tick,
                player: 0,
                inputs: FrameInputs {
                    right: tick < 10,
                    ..Default::default()
                },
            })?;
            replay.record(host.advance()?)?;
        }
        Ok(replay)
    }

    #[test]
    fn hourglass_waits_for_the_next_countdown_and_rewinds_with_the_replay() -> anyhow::Result<()> {
        let mut replay = hourglass_replay()?.into_player()?;
        let mut hud = Hud::default();
        for (tick, remaining, label) in [
            (TICK_RATE - 1, 165, 150),
            (TICK_RATE, 164, 164),
            (10, 165, 150),
            (1, 150, 150),
            (TICK_RATE, 164, 164),
        ] {
            if tick < replay.snapshot().tick {
                hud.rewind_scores();
            }
            replay.seek_with(tick, |snapshot| {
                let sim = &snapshot.simulation;
                hud.record_scores(&sim.state, sim.elapsed_ms() as u32);
            })?;
            let sim = &replay.snapshot().simulation;
            assert_eq!(sim.state.round.remaining_seconds, remaining);
            assert_eq!(
                hud.timer_seconds(&sim.state, sim.elapsed_ms() as u32),
                label
            );
        }
        Ok(())
    }

    #[test]
    fn bot_hourglass_penalty_finishes_on_the_next_second_and_keeps_zero_during_closing() {
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 300, 150);
        sim.start_round(
            RoundRules {
                limit: 8,
                ..RoundRules::training()
            },
            123,
        );
        let mut hud = Hud::default();
        hud.record_scores(&sim.state, 0);
        sim.tick_with_elapsed(&[], 999);
        sim.give_bonus(125, BonusKind::Time);
        hud.record_scores(&sim.state, 999);
        assert_eq!(sim.state.round.remaining_seconds, 1);
        assert!(!sim.state.round.finished);
        assert_eq!(hud.timer_seconds(&sim.state, 999), 8);
        sim.tick_with_elapsed(&[], 1);
        hud.record_scores(&sim.state, 1000);
        assert!(sim.state.round.finished);
        assert_eq!(hud.timer_seconds(&sim.state, 1000), 0);
        let mut closing = sim.closing_animation();
        closing.give_bonus(125, BonusKind::Time);
        closing.tick_with_elapsed(&[], 721);
        assert_eq!(closing.state.round.remaining_seconds, 1);
        assert_eq!(hud.timer_seconds(&closing.state, 1721), 0);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires a wgpu adapter and the supplied game resources"]
    fn hourglass_digits_change_on_countdown_and_reappear_after_seeking() -> anyhow::Result<()> {
        use crate::asset::AssetServer;
        use crate::gpu::{ColorDepth, Renderer};
        use bulanci_core::assets::AssetFileSystem;
        use image::GenericImageView;
        use std::sync::Arc;

        let assets = super::super::tests::supplied_game()?;
        let files = AssetServer::new(Arc::new(AssetFileSystem::load()?));
        let fonts = BitmapFontProvider::from_handles(&files)?;
        let mut renderer =
            futures_lite::future::block_on(Renderer::with_color_depth(None, ColorDepth::Rgb565))?;
        let mut render = |hud: &Hud, sim: &EngineSimulation| -> anyhow::Result<_> {
            let mut canvas = Canvas::new();
            draw(
                &mut canvas,
                &assets,
                &fonts,
                &sim.state,
                sim.elapsed_ms() as u32,
                hud,
            );
            renderer.draw(&canvas)?;
            Ok(renderer.capture()?.view(358, 540, 86, 50).to_image())
        };
        let mut replay = hourglass_replay()?.into_player()?;
        let mut hud = Hud::default();
        let first = render(&hud, &replay.snapshot().simulation)?;
        for tick in [10, TICK_RATE, 10] {
            if tick < replay.snapshot().tick {
                hud.rewind_scores();
            }
            replay.seek_with(tick, |snapshot| {
                let sim = &snapshot.simulation;
                hud.record_scores(&sim.state, sim.elapsed_ms() as u32);
            })?;
            let sim = &replay.snapshot().simulation;
            let frame = render(&hud, sim)?;
            let raw = render(&Hud::default(), sim)?;
            assert_ne!(raw, first);
            assert_eq!(&frame, if tick == TICK_RATE { &raw } else { &first });
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires a wgpu adapter and the supplied game resources"]
    fn tied_leaders_center_their_score_inside_the_padded_name_block() -> anyhow::Result<()> {
        use crate::asset::AssetServer;
        use crate::gpu::{ColorDepth, Renderer};
        use bulanci_core::assets::AssetFileSystem;
        use std::sync::Arc;

        let assets = super::super::tests::supplied_game()?;
        let files = AssetServer::new(Arc::new(AssetFileSystem::load()?));
        let fonts = BitmapFontProvider::from_handles(&files)?;
        let mut world = WorldState::default();
        world.round.rules.limit = 2;
        for id in 0..2 {
            world.players.push(Player {
                id,
                name: "Player 1".into(),
                kills: 1,
                deaths: 1,
                score: 1,
                ..Default::default()
            });
        }
        let names = [("Bulík", 397), ("Player 1", 398), ("WWWWWWWWWWWW", 398)];
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(0, 0, 800, 600, Color::WHITE);
        for (row, mode) in [RoundMode::ScoreLimit, RoundMode::DeathLimit]
            .into_iter()
            .enumerate()
        {
            world.round.rules.mode = mode;
            for (i, (name, _)) in names.into_iter().enumerate() {
                world.players[1].name = name.into();
                timer(
                    &mut canvas,
                    &assets,
                    &fonts,
                    &world,
                    world.round.remaining_seconds,
                    ((row * 3 + i) * 100) as i32,
                );
            }
        }
        for (depth, paper, ink) in [
            (ColorDepth::TrueColor, [255; 3], [193; 3]),
            (ColorDepth::Rgb565, [248, 252, 248], [184, 192, 184]),
        ] {
            let mut renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
            renderer.draw(&canvas)?;
            let frame = renderer.capture()?;
            for row in 0..6 {
                let (name, x) = names[row % 3];
                let y = row as u32 * 100 + 75;
                assert_eq!(frame[(x - 1, y)].0[..3], paper, "{depth:?}, {name}");
                assert_eq!(frame[(x, y)].0[..3], ink, "{depth:?}, {name}");
                for line in y - 21..y - 5 {
                    for edge in [357, 444] {
                        assert_eq!(frame[(edge, line)].0[..3], paper);
                    }
                }
            }
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires a wgpu adapter and the supplied game resources"]
    fn vampire_death_reveals_the_human_leader_and_reload_survives_respawn() -> anyhow::Result<()> {
        use crate::asset::AssetServer;
        use crate::gpu::Renderer;
        use bulanci_core::assets::AssetFileSystem;
        use bulanci_core::RIGHT;
        use image::GenericImageView;
        use std::sync::Arc;

        let assets = super::super::tests::supplied_game()?;
        let files = AssetServer::new(Arc::new(AssetFileSystem::load()?));
        let fonts = BitmapFontProvider::from_handles(&files)?;
        let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
        let mut render = |sim: &EngineSimulation| -> anyhow::Result<_> {
            let mut canvas = Canvas::new();
            draw(
                &mut canvas,
                &assets,
                &fonts,
                &sim.state,
                sim.elapsed_ms() as u32,
                &Hud::default(),
            );
            renderer.draw(&canvas)?;
            let frame = renderer.capture()?;
            Ok((
                frame.view(358, 540, 86, 50).to_image(),
                frame.view(208, 552, 31, 24).to_image(),
                frame.view(155, 579, 84, 13).to_image(),
            ))
        };
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.add_player(1, 1, 500, 300);
        sim.player_mut(0).unwrap().name = "A".into();
        sim.player_mut(1).unwrap().name = "Bulík".into();
        sim.start_round(
            RoundRules {
                mode: RoundMode::DeathLimit,
                limit: 3,
                ..Default::default()
            },
            17,
        );
        let (blank, pistol, loaded) = render(&sim)?;
        let mut vampires = sim.clone();
        vampires.add_player(32, 2, 400, 200);
        assert_eq!(render(&vampires)?.0, blank);
        assert!(vampires.hit(32, 0, RIGHT));
        let leader = render(&vampires)?.0;
        assert_ne!(leader, blank);
        let mut duel = sim.clone();
        assert!(duel.hit(0, 1, RIGHT));
        assert_eq!(render(&duel)?.0, leader);

        sim.player_mut(1).unwrap().ammo[0] = 1;
        sim.fire_bullet(1);
        let empty = render(&sim)?.2;
        assert_ne!(empty, loaded);
        sim.give_weapon(1, Weapon::Shotgun);
        let (_, shotgun, shells) = render(&sim)?;
        assert_ne!(shotgun, pistol);
        assert_ne!(shells, empty);
        assert!(sim.hit(1, 0, RIGHT));
        let (other, weapon, strip) = render(&sim)?;
        assert_ne!(other, leader);
        assert_eq!(weapon, pistol);
        assert_eq!(strip, empty);
        let mut steps = Vec::new();
        for elapsed in [500, 2500, 500, 4000, 500] {
            sim.tick_with_elapsed(&[], elapsed);
            let (_, weapon, strip) = render(&sim)?;
            assert_eq!(weapon, pistol);
            steps.push(strip);
        }
        assert!(sim.player(1).unwrap().is_alive);
        assert_eq!(steps[4], loaded);
        let bar = &steps[3];
        assert_ne!(*bar, empty);
        for (frame, width) in steps.iter().zip([5, 32, 38]) {
            for (x, y, pixel) in frame.enumerate_pixels() {
                let expected = if x <= width { bar } else { &empty };
                assert_eq!(*pixel, expected[(x, y)], "reload width {width}, ({x}, {y})");
            }
        }
        Ok(())
    }

    fn score_duels(capacity: u8, mode: RoundMode) -> anyhow::Result<Authority> {
        let config = MatchConfig {
            capacity,
            rules: bulanci_core::RoundRules {
                mode,
                limit: 3,
                ..Default::default()
            },
            ..Default::default()
        };
        let roster = (0..capacity)
            .map(|id| RosterEntry {
                id,
                name: format!("Player {id}"),
                team: id,
            })
            .collect();
        let sim = config.simulation()?;
        let mut host = Authority::new(config, sim, roster)?;
        host.schedule(1, Command::Start)?;
        host.advance()?;
        let mut start = host.snapshot();
        for id in (1..capacity).step_by(2) {
            let x = start.simulation.player(id - 1).unwrap().pos.x;
            start.simulation.player_mut(id).unwrap().pos.x = x + 75;
        }
        start.hash = start.state_hash()?;
        Authority::from_snapshot(start)
    }

    fn shot(tick: u64) -> InputFrame {
        InputFrame {
            tick,
            player: 0,
            inputs: bulanci_core::FrameInputs {
                shoot: true,
                ..Default::default()
            },
        }
    }

    #[test]
    fn score_reels_advance_while_the_world_and_countdown_are_paused() -> anyhow::Result<()> {
        let mut host = score_duels(2, RoundMode::TimeLimit)?;
        let mut peer = Predictor::new(host.snapshot())?;
        let mut hud = Hud {
            digit_heights: Some((13, 130)),
            ..Default::default()
        };
        hud.record_network_scores(&peer);
        host.submit(shot(2))?;
        while host.world().deaths.is_empty() && host.tick() < TICK_RATE {
            peer.receive(host.advance()?)?;
            hud.record_network_scores(&peer);
        }
        let hit = host.tick();
        let frozen = host.simulation().elapsed_ms();
        let seconds = host.world().round.remaining_seconds;
        host.schedule(hit + 1, Command::PauseSlots(2))?;
        for step in 1..=14 {
            while host.tick() < hit + step * TICK_RATE / 10 {
                peer.receive(host.advance()?)?;
                hud.record_network_scores(&peer);
            }
            assert_eq!(peer.simulation().elapsed_ms(), frozen);
            assert_eq!(hud.timer_seconds(peer.world(), frozen as u32), seconds);
            assert_eq!(hud.score_timer_pending(peer.simulation()), step <= 13);
            for (slot, value) in [(0, 1), (1, -1)] {
                let now = hud.score_time(frozen as u32);
                let counter = hud.scores[slot].sample(value, now, 13, 130);
                assert_eq!(counter.offsets, [0, 0, step.min(13) as u32]);
                assert_eq!(counter.negative, slot == 1);
            }
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires a wgpu adapter and the supplied game resources"]
    fn paused_score_pixels_match_uninterrupted_reels_through_replay_seek() -> anyhow::Result<()> {
        use crate::asset::AssetServer;
        use crate::gpu::{ColorDepth, Renderer};
        use bulanci_core::assets::AssetFileSystem;
        use image::GenericImageView;
        use std::sync::Arc;

        let assets = super::super::tests::supplied_game()?;
        let files = AssetServer::new(Arc::new(AssetFileSystem::load()?));
        let fonts = BitmapFontProvider::from_handles(&files)?;
        let mut host = score_duels(2, RoundMode::TimeLimit)?;
        let mut replay = Replay::new(host.snapshot());
        host.submit(shot(2))?;
        while host.world().deaths.is_empty() && host.tick() < TICK_RATE {
            replay.record(host.advance()?)?;
        }
        let hit = host.tick();
        let frozen = host.simulation().elapsed_ms() as u32;
        host.schedule(hit + 1, Command::PauseSlots(2))?;
        while host.tick() < hit + TICK_RATE * 3 / 2 {
            replay.record(host.advance()?)?;
        }
        let first_tick = replay.initial.tick;
        let mut player = replay.into_player()?;
        for depth in [ColorDepth::Rgb565, ColorDepth::TrueColor] {
            let mut renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
            let mut render = |hud: &Hud, sim: &EngineSimulation, now| -> anyhow::Result<_> {
                let mut canvas = Canvas::new();
                draw(&mut canvas, &assets, &fonts, &sim.state, now, hud);
                renderer.draw(&canvas)?;
                let frame = renderer.capture()?;
                Ok([71, 208].map(|x| frame.view(x, 536, 31, 13).to_image()))
            };
            player.seek(first_tick)?;
            let mut paused = Hud::default();
            let mut running = Hud::default();
            let start = &player.snapshot().simulation;
            paused.record_tick(start, player.snapshot().tick);
            running.record_scores(&start.state, start.elapsed_ms() as u32);
            let first = render(&running, start, frozen)?;
            for step in [0, 1, 5, 12, 13, 2, 0, 14] {
                let tick = hit + step * TICK_RATE / 10;
                if tick < player.snapshot().tick {
                    paused.rewind_scores();
                    running.rewind_scores();
                }
                player.seek_with(tick, |s| paused.record_tick(&s.simulation, s.tick))?;
                let sim = &player.snapshot().simulation;
                assert_eq!(sim.elapsed_ms() as u32, frozen);
                running.record_scores(&sim.state, frozen);
                let actual = render(&paused, sim, frozen)?;
                let expected = render(&running, sim, frozen + step as u32 * 100)?;
                assert_eq!(actual, expected);
                assert_eq!(actual == first, step == 0);
            }
        }
        Ok(())
    }

    #[test]
    fn rejected_predicted_kill_restores_the_score_and_catchup_uses_the_host_hit_time(
    ) -> anyhow::Result<()> {
        let mut host = score_duels(2, RoundMode::TimeLimit)?;
        let mut peer = Predictor::new(host.snapshot())?;
        let mut hud = Hud::default();
        hud.record_network_scores(&peer);
        let sample = |hud: &Hud, peer: &Predictor| {
            let sim = peer.simulation();
            hud.scores[1].sample(
                sim.player(1).unwrap().score,
                sim.elapsed_ms() as u32,
                13,
                130,
            )
        };
        assert_eq!(sample(&hud, &peer).offsets, [0; 3]);
        peer.predict(shot(2))?;
        peer.advance_to(21)?;
        hud.record_network_scores(&peer);
        let predicted = sample(&hud, &peer);
        assert!(predicted.negative);
        assert!(predicted.scrolling);
        assert!(predicted.offsets[2] > 0);

        peer.receive(host.advance()?)?;
        assert!(peer.rollbacks() > 0);
        hud.record_network_scores(&peer);
        let restored = sample(&hud, &peer);
        assert_eq!(restored.offsets, [0; 3]);
        assert!(!restored.scrolling);
        assert!(!restored.negative);

        let initial = host.snapshot();
        let mut late = Predictor::new(initial.clone())?;
        let mut recovered = Hud::default();
        recovered.record_network_scores(&late);
        host.submit(shot(8))?;
        while host.tick() < 21 {
            peer.receive(host.advance()?)?;
            hud.record_network_scores(&peer);
        }
        let age = host.simulation().elapsed_ms() - host.world().deaths[0].started_ms;
        let confirmed = sample(&hud, &peer);
        assert_eq!(confirmed.offsets, [0, 0, (age / 100) as u32]);
        assert!(confirmed.negative);
        assert!(confirmed.offsets[2] < predicted.offsets[2]);
        assert!(peer.predicted_scores().next().is_none());
        late.sync(host.sync_snapshot_since(initial.tick))?;
        recovered.recover_scores(initial, &late);
        recovered.record_network_scores(&late);
        assert_eq!(sample(&recovered, &late).offsets, confirmed.offsets);
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires a wgpu adapter and the supplied game resources"]
    fn connected_score_pixels_revert_and_match_local_through_the_last_scroll_row(
    ) -> anyhow::Result<()> {
        use crate::gpu::Renderer;
        use image::GenericImageView;

        let assets = super::super::tests::supplied_game()?;
        let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
        let mut render =
            |hud: &Hud, sim: &bulanci_core::engine::EngineSimulation| -> anyhow::Result<_> {
                let mut canvas = Canvas::new();
                score(
                    &mut canvas,
                    &assets,
                    hud,
                    sim.player(1).unwrap(),
                    sim.elapsed_ms() as u32,
                    0,
                    0,
                );
                renderer.draw(&canvas)?;
                Ok(renderer.capture()?.view(0, 0, 31, 13).to_image())
            };
        let mut host = score_duels(2, RoundMode::TimeLimit)?;
        let mut peer = Predictor::new(host.snapshot())?;
        let mut hud = Hud::default();
        let mut local = Hud::default();
        local.record_scores(host.world(), host.simulation().elapsed_ms() as u32);
        hud.record_network_scores(&peer);
        let clean = render(&hud, peer.simulation())?;
        peer.predict(shot(2))?;
        peer.advance_to(21)?;
        hud.record_network_scores(&peer);
        assert_ne!(render(&hud, peer.simulation())?, clean);
        peer.receive(host.advance()?)?;
        hud.record_network_scores(&peer);
        assert_eq!(render(&hud, peer.simulation())?, clean);
        host.submit(shot(8))?;
        while host.tick() < 100 {
            peer.receive(host.advance()?)?;
            hud.record_network_scores(&peer);
            local.record_scores(host.world(), host.simulation().elapsed_ms() as u32);
            if matches!(host.tick(), 21 | 26 | 52 | 85 | 86 | 100) {
                let expected = render(&local, host.simulation())?;
                assert_ne!(expected, clean);
                assert_eq!(render(&hud, peer.simulation())?, expected);
            }
        }
        Ok(())
    }

    #[test]
    fn score_recovery_without_history_snaps_to_confirmed_digits() -> anyhow::Result<()> {
        let mut host = score_duels(2, RoundMode::TimeLimit)?;
        let initial = host.snapshot();
        let mut peer = Predictor::new(initial.clone())?;
        let mut hud = Hud::default();
        hud.record_network_scores(&peer);
        host.submit(shot(2))?;
        while host.tick() < 100 {
            host.advance()?;
        }
        peer.sync(host.snapshot())?;
        hud.recover_scores(initial, &peer);
        hud.record_network_scores(&peer);
        let now = peer.simulation().elapsed_ms() as u32;
        for id in 0..2 {
            let score = peer.simulation().player(id).unwrap().score;
            let digits = hud.scores[id as usize].sample(score, now, 13, 130);
            assert_eq!(digits.offsets, [0, 0, 13]);
            assert_eq!(digits.negative, id == 1);
            assert!(!digits.scrolling);
        }
        Ok(())
    }

    #[test]
    fn confirming_simultaneous_kills_keeps_all_four_score_displays_in_phase() -> anyhow::Result<()>
    {
        for (mode, scrolling) in [
            (RoundMode::TimeLimit, [true; 4]),
            (RoundMode::ScoreLimit, [true, false, true, false]),
            (RoundMode::DeathLimit, [false, true, false, true]),
        ] {
            let mut host = score_duels(4, mode)?;
            let mut peer = Predictor::new(host.snapshot())?;
            let mut hud = Hud::default();
            hud.record_network_scores(&peer);
            for player in [0, 2] {
                let fire = InputFrame { player, ..shot(2) };
                peer.predict(fire.clone())?;
                host.submit(fire)?;
            }
            peer.advance_to(21)?;
            hud.record_network_scores(&peer);
            let sample = |hud: &Hud, peer: &Predictor| {
                let sim = peer.simulation();
                [0, 1, 2, 3].map(|id| {
                    let value = sim.player(id).unwrap().score;
                    let digits =
                        hud.scores[id as usize].sample(value, sim.elapsed_ms() as u32, 13, 130);
                    (digits.offsets, digits.negative, digits.scrolling)
                })
            };
            let predicted = sample(&hud, &peer);
            assert_eq!(predicted.map(|(_, _, moving)| moving), scrolling);
            while host.tick() < peer.tick() {
                peer.receive(host.advance()?)?;
                hud.record_network_scores(&peer);
                assert_eq!(sample(&hud, &peer), predicted);
            }
            assert!(peer.predicted_scores().next().is_none());
            assert_eq!(peer.confirmed_hash(), host.hash());
        }
        Ok(())
    }

    #[test]
    fn score_scrolls_one_row_per_timer_and_wraps_the_strip() {
        let mut counter = Counter::new(9, 0, 13);
        counter.update(10, 125, 13, 130);
        counter.update(10, 224, 13, 130);
        assert_eq!(counter.offsets, [0, 0, 117]);
        counter.update(10, 225, 13, 130);
        assert_eq!(counter.offsets, [0, 1, 118]);
        counter.update(10, 1425, 13, 130);
        assert_eq!(counter.offsets, [0, 13, 0]);
        counter.update(9, 1600, 13, 130);
        counter.update(9, 1700, 13, 130);
        assert_eq!(counter.offsets, [0, 12, 129]);
        counter.update(9, 3000, 13, 130);
        assert_eq!(counter.offsets, [0, 0, 117]);
        assert!(!counter.scrolling);
    }

    #[test]
    fn replay_restores_the_original_scroll_phase_across_successive_scores() {
        let mut world = WorldState::default();
        world.players.push(Player::default());
        let mut hud = Hud::default();
        for (now, value) in [(0, 0), (500, -1), (685, -2)] {
            world.players[0].score = value;
            hud.record_scores(&world, now);
        }
        let sample = |hud: &Hud, now, value| hud.scores[0].sample(value, now, 13, 130);
        assert_eq!(sample(&hud, 4000, -2).offsets, [0, 0, 26]);
        hud.rewind_scores();
        let moving = sample(&hud, 750, -2);
        assert_eq!(moving.offsets, [0, 0, 2]);
        assert!(moving.negative);
        hud.rewind_scores();
        assert_eq!(sample(&hud, 600, -1).offsets, [0, 0, 1]);
        world.players[0].score = -1;
        hud.record_scores(&world, 600);
        assert_eq!(hud.scores[0].changes, [(0, 0), (500, -1), (685, -2)]);
        assert_eq!(sample(&hud, 750, -2).offsets, moving.offsets);
        hud.rewind_scores();
        let initial = sample(&hud, 0, 0);
        assert_eq!(initial.offsets, [0; 3]);
        assert!(!initial.negative);
    }

    #[test]
    fn a_sign_change_with_the_same_digits_does_not_need_a_timer_tick() {
        let mut counter = Counter::new(-1, 0, 13);
        counter.update(1, 20, 13, 130);
        assert!(!counter.negative);
        counter.update(-1001, 40, 13, 130);
        assert!(counter.negative);
        assert!(!counter.scrolling);
        assert_eq!(counter.offsets, [0, 0, 13]);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires a wgpu adapter and the supplied game resources"]
    fn negative_digits_tint_the_displayed_strip_before_the_glass_frame() -> anyhow::Result<()> {
        use crate::gpu::{ColorDepth, Renderer};

        let assets = super::super::tests::supplied_game()?;
        let digits = assets.texture(DIGITS, 0).unwrap();
        let glass = assets.texture(DIGIT_FRAME, 0).unwrap();
        let mut canvas = Canvas::new();
        for i in 0..10 {
            let player = Player {
                score: -10 - i,
                ..Default::default()
            };
            score(&mut canvas, &assets, &Hud::default(), &player, 0, i * 31, 0);
        }
        for (depth, channels) in [
            (ColorDepth::TrueColor, [255; 3]),
            (ColorDepth::Rgb565, [248, 252, 248]),
        ] {
            let mut renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
            renderer.draw(&canvas)?;
            let output = renderer.capture()?;
            for (index, glyph) in digits.0.rgba.chunks_exact(4).enumerate() {
                let digit = index / (9 * 13);
                let x = index % 9;
                let y = index / 9 % 13;
                let frame = &glass.0.rgba[(y * 9 + x) * 4..];
                let expected: [u8; 3] = std::array::from_fn(|i| {
                    let mut value = i32::from(glyph[i]) & channels[i];
                    if i == 0 {
                        value = (255 - (255 - value) * 80 / 255) & channels[i];
                    }
                    let delta = (i32::from(frame[i]) - value) * i32::from(frame[3]) / 255;
                    ((value + delta) & channels[i]) as u8
                });
                let pixel = output[((digit * 31 + 22 + x) as u32, y as u32)];
                assert_eq!(
                    pixel.0[..3],
                    expected,
                    "{depth:?}, digit {digit}, ({x}, {y})"
                );
            }
        }
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires a wgpu adapter and the supplied game resources"]
    fn stationary_score_changes_only_the_red_tint_when_the_sign_flips() -> anyhow::Result<()> {
        use crate::gpu::Renderer;
        use image::GenericImageView;

        let assets = super::super::tests::supplied_game()?;
        let hud = Hud::default();
        let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
        let mut render = |value, now| -> anyhow::Result<_> {
            let mut canvas = Canvas::new();
            let player = Player {
                score: value,
                ..Default::default()
            };
            score(&mut canvas, &assets, &hud, &player, now, 0, 0);
            renderer.draw(&canvas)?;
            Ok(renderer.capture()?.view(0, 0, 31, 13).to_image())
        };
        let positive = render(1, 0)?;
        let negative = render(-1, 20)?;
        assert_ne!(positive, negative);
        for (plain, tinted) in positive.pixels().zip(negative.pixels()) {
            assert!(plain[0] <= tinted[0]);
            assert_eq!(plain.0[1..], tinted.0[1..]);
        }
        assert_eq!(render(1001, 40)?, positive);
        Ok(())
    }

    #[test]
    fn score_change_keeps_active_timer_and_rewind_restores_current_value() {
        let mut counter = Counter::new(0, 0, 13);
        counter.update(-1, 10, 13, 130);
        assert!(!counter.negative);
        counter.update(-1, 110, 13, 130);
        assert!(counter.negative);
        counter.update(-2, 190, 13, 130);
        counter.update(-2, 210, 13, 130);
        assert_eq!(counter.offsets, [0, 0, 2]);
        counter.update(1008, 0, 13, 130);
        assert_eq!(counter.offsets, [0, 0, 104]);
        assert!(!counter.negative);
    }
}
