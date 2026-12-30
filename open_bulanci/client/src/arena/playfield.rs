use super::camera::{self, View};
use super::{hud, ImageKey, RetailAssets, SpriteOptions};
use crate::font::BitmapFontProvider;
use crate::gfx::{Canvas, Color, Rect, Texture};
use bulanci_core::engine::{ARENA_HEIGHT, ARENA_WIDTH, PLAYER_HEIGHT, PLAYER_WIDTH};
use bulanci_core::levels::{LevelState, LevelView, ViewKind};
use bulanci_core::lockstep::MAX_PLAYERS;
use bulanci_core::{
    layer, Mine, Player, Position, SceneOrder, WorldState, LEFT, NO_OWNER, RIGHT, UP,
};
use std::collections::BTreeMap;

const PREFACE_OFF: u32 = 0x10022;
const PREFACE_READY: u32 = 0x10023;
const PREFACE_START: u32 = 0x10024;
const PORTAL: u32 = 0x10130;
pub(crate) type PlayerFrames = [Option<PlayerFrame>; MAX_PLAYERS as usize];
const NO_FRAMES: PlayerFrames = [None; MAX_PLAYERS as usize];

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) struct PlayerFrame {
    pub position: Position,
    depth: i32,
    depth_order: i64,
    facing: u8,
    body_track: u32,
    body_origin: Position,
    walk_frame: u8,
    weapon_track: u32,
    weapon_origin: Position,
    weapon_frame: u8,
}

impl PlayerFrame {
    pub fn capture(player: &Player) -> Self {
        Self {
            position: player.pos,
            depth: player.hitbox().y2,
            depth_order: player.depth_order,
            facing: player.facing_dir,
            body_track: player.body_track(),
            body_origin: player.body_origin(),
            walk_frame: player.walk_frame,
            weapon_track: player.weapon.track(player.facing_dir),
            weapon_origin: player.weapon_origin(),
            weapon_frame: player.weapon_frame,
        }
    }

    pub fn shifted(mut self, delta: Position) -> Self {
        self.position = self.position.offset(delta.x, delta.y);
        self.depth = self.depth.saturating_add(delta.y);
        self.body_origin = self.body_origin.offset(delta.x, delta.y);
        self.weapon_origin = self.weapon_origin.offset(delta.x, delta.y);
        self
    }
}

fn shifted_frames(world: &WorldState, offsets: &[Position; MAX_PLAYERS as usize]) -> PlayerFrames {
    let mut frames = NO_FRAMES;
    for player in &world.players {
        let slot = player.id as usize;
        if let Some(&offset) = offsets.get(slot) {
            frames[slot] = Some(PlayerFrame::capture(player).shifted(offset));
        }
    }
    frames
}

pub fn draw_loading(
    canvas: &mut Canvas,
    assets: &RetailAssets,
    pack: Option<&RetailAssets>,
    preface: u32,
    lights: u8,
) {
    if let Some(texture) = assets.level_owner(pack, preface).texture(preface, 0) {
        hud::blit(canvas, &texture, 0, 0);
    }
    for i in 0..4 {
        let id = if i >= lights {
            PREFACE_OFF
        } else if i == 3 {
            PREFACE_START
        } else {
            PREFACE_READY
        };
        if let Some(texture) = assets.texture(id, 0) {
            hud::blit(canvas, &texture, 517 + i32::from(i) * 70, 537);
        }
    }
}

pub(crate) struct Loading {
    pending: Vec<ImageKey>,
    total: usize,
}

impl Loading {
    pub fn new(assets: &RetailAssets, pack: Option<&RetailAssets>, level: &LevelState) -> Self {
        let mut pending = Vec::new();
        let mut queued = std::collections::BTreeSet::new();
        for view in level.views.iter().rev() {
            if !view.inserted || !view.visible || !in_playfield(view, (ARENA_WIDTH, ARENA_HEIGHT)) {
                continue;
            }
            let Some(id) = view.resource() else { continue };
            let owner = assets.level_owner(pack, id);
            if owner
                .sprites
                .get(&id)
                .is_some_and(|sprite| sprite.get().is_none())
                && queued.insert(id)
            {
                pending.push(ImageKey {
                    id,
                    frame: view.frame,
                    options: view_options(view),
                });
            }
        }
        Self {
            total: pending.len(),
            pending,
        }
    }

    pub fn advance(&mut self, assets: &RetailAssets, pack: Option<&RetailAssets>) {
        const PRELOAD_BUDGET: std::time::Duration =
            std::time::Duration::from_millis(bulanci_core::lockstep::TICK_MS / 4);
        if self.pending.is_empty() {
            return;
        }
        let start = web_time::Instant::now();
        while let Some(frame) = self.pending.pop() {
            assets.variant(pack, frame.id, frame.frame, frame.options);
            if start.elapsed() >= PRELOAD_BUDGET {
                break;
            }
        }
    }

    pub fn progress(&self) -> Option<(usize, usize)> {
        (!self.pending.is_empty()).then_some((self.total - self.pending.len(), self.total))
    }
}

fn in_playfield(view: &LevelView, world: (i32, i32)) -> bool {
    view.opacity != Some(0)
        && view.x < world.0
        && view.y < world.1
        && view.x.saturating_add(view.width) > 0
        && view.y.saturating_add(view.height) > 0
}

fn view_options(view: &LevelView) -> SpriteOptions {
    SpriteOptions {
        mask: view.mask,
        opacity: view.opacity.into(),
        ..Default::default()
    }
}

struct Piece {
    layer: u8,
    depth: i32,
    depth_order: i64,
    texture: Texture,
    source: Rect,
    destination: Rect,
    opacity: u8,
}

struct Playfield<'a> {
    assets: &'a RetailAssets,
    pieces: Vec<Piece>,
    /// Extended Bulánci: size of the world, 800 × 515 unless the level sets a larger one.
    world: (i32, i32),
}

impl Playfield<'_> {
    fn strip(
        &mut self,
        texture: &Texture,
        pos: Position,
        rows: std::ops::Range<i32>,
        (layer, depth, depth_order): SceneOrder,
        opacity: u8,
    ) {
        let x = pos.x;
        let y = pos.y;
        let left = x.max(0);
        let top = y.saturating_add(rows.start).max(0);
        let right = x.saturating_add(texture.width() as i32).min(self.world.0);
        let bottom = y.saturating_add(rows.end).min(self.world.1);
        if left >= right || top >= bottom || opacity == 0 {
            return;
        }
        let width = (right - left) as f32;
        let height = (bottom - top) as f32;
        self.pieces.push(Piece {
            layer,
            depth,
            depth_order,
            texture: texture.clone(),
            opacity,
            source: Rect::new((left - x) as f32, (top - y) as f32, width, height),
            destination: Rect::new(left as f32, top as f32, width, height),
        });
    }

    fn image(&mut self, texture: &Texture, pos: Position, depth: i32, order: i64) {
        self.strip(
            texture,
            pos,
            0..texture.height() as i32,
            (layer::BY_DEPTH, depth, order),
            255,
        );
    }

    fn level_view(&mut self, level: Option<&RetailAssets>, view: &LevelView) {
        let Some(id) = view.resource() else { return };
        self.view_frame(level, view, id, view.frame);
    }

    fn view_frame(
        &mut self,
        level: Option<&RetailAssets>,
        view: &LevelView,
        id: u32,
        frame: usize,
    ) {
        if !in_playfield(view, self.world) {
            return;
        }
        let options = view_options(view);
        if let Some(texture) = self.assets.variant(level, id, frame, options) {
            self.strip(
                &texture,
                Position::new(view.x, view.y),
                0..texture.height() as i32,
                view.scene_order(),
                view.opacity.unwrap_or(u8::MAX),
            );
        }
    }

    fn actors(&mut self, world: &WorldState, locals: &[u8], frames: &PlayerFrames) {
        let visible_slots: &[u8] = if world.round.rules.training {
            &[0]
        } else {
            locals
        };
        for player in &world.players {
            let frame = frames.get(player.id as usize).copied().flatten();
            self.player(player, visible_slots, frame);
        }
    }

    fn object(&mut self, id: u32, frame: usize, pos: Position, offset: i32, order: i64) {
        if let Some(texture) = self.assets.texture(id, frame) {
            let depth = pos
                .y
                .saturating_add(texture.height() as i32)
                .saturating_add(offset);
            self.image(&texture, pos, depth, order);
        }
    }

    fn player(&mut self, player: &Player, locals: &[u8], frame: Option<PlayerFrame>) {
        if !player.is_alive || (player.invisible && !locals.contains(&player.id)) {
            return;
        }
        let opacity = if player.invisible {
            48
        } else {
            (u16::from(player.opacity.min(100)) * 255 / 100) as u8
        };
        if opacity == 0 {
            return;
        }
        let options = SpriteOptions {
            opacity: (opacity != u8::MAX).then_some(opacity).into(),
            ..Default::default()
        };
        let frame = frame.unwrap_or_else(|| PlayerFrame::capture(player));
        let Some(body) = self.assets.variant(
            None,
            frame.body_track,
            frame.walk_frame as usize,
            SpriteOptions {
                color: Some(player.color),
                ..options
            },
        ) else {
            return;
        };
        let order = (layer::BY_DEPTH, frame.depth, frame.depth_order);
        let Some(weapon) = self.assets.variant(
            None,
            frame.weapon_track,
            frame.weapon_frame as usize,
            options,
        ) else {
            return;
        };
        let height = weapon.height() as i32;
        let split = match frame.facing {
            LEFT => height / 2 - 7,
            RIGHT => height / 2 + 5,
            UP => height,
            _ => 0,
        }
        .clamp(0, height);
        self.strip(&weapon, frame.weapon_origin, 0..split, order, opacity);
        self.strip(
            &body,
            frame.body_origin,
            0..body.height() as i32,
            order,
            opacity,
        );
        self.strip(&weapon, frame.weapon_origin, split..height, order, opacity);
    }

    fn paint(self, canvas: &mut Canvas) {
        self.paint_views(canvas, &[View::FULL]);
    }

    /// Extended Bulánci: paints the scene through camera views of a larger world.
    fn paint_views(mut self, canvas: &mut Canvas, views: &[View]) {
        self.pieces
            .sort_by_key(|part| (part.layer, part.depth, part.depth_order));
        if views.len() == 1 && views[0].is_full_screen() {
            for part in &self.pieces {
                canvas.sprite(
                    &part.texture,
                    Some(part.source),
                    part.destination,
                    Color::new(255, 255, 255, part.opacity),
                );
            }
            return;
        }
        for view in views {
            let (sx, sy, sw, sh) = view.screen;
            let (ox, oy) = (view.origin.0 as f32, view.origin.1 as f32);
            let (left, top) = (ox, oy);
            let (right, bottom) = (ox + sw as f32, oy + sh as f32);
            for part in &self.pieces {
                let d = part.destination;
                let x1 = d.x.max(left);
                let y1 = d.y.max(top);
                let x2 = (d.x + d.width).min(right);
                let y2 = (d.y + d.height).min(bottom);
                if x1 >= x2 || y1 >= y2 {
                    continue;
                }
                let source = Rect::new(
                    part.source.x + (x1 - d.x),
                    part.source.y + (y1 - d.y),
                    x2 - x1,
                    y2 - y1,
                );
                let destination =
                    Rect::new(x1 - ox + sx as f32, y1 - oy + sy as f32, x2 - x1, y2 - y1);
                canvas.sprite(
                    &part.texture,
                    Some(source),
                    destination,
                    Color::new(255, 255, 255, part.opacity),
                );
            }
        }
        for line in camera::dividers(views) {
            canvas.draw_rectangle(
                line.x as i32,
                line.y as i32,
                line.width as i32,
                line.height as i32,
                Color::new(16, 16, 16, 255),
            );
        }
    }
}

pub fn draw(
    canvas: &mut Canvas,
    assets: &RetailAssets,
    level_pack: Option<&RetailAssets>,
    fonts: &BitmapFontProvider,
    world: &WorldState,
    level: &LevelState,
    elapsed_ms: u32,
    locals: &[u8],
    hud: &hud::Hud,
) {
    draw_with_frames(
        canvas, assets, level_pack, fonts, world, level, elapsed_ms, locals, hud, &NO_FRAMES,
    );
}

pub fn draw_with_offsets(
    canvas: &mut Canvas,
    assets: &RetailAssets,
    level_pack: Option<&RetailAssets>,
    fonts: &BitmapFontProvider,
    world: &WorldState,
    level: &LevelState,
    elapsed_ms: u32,
    locals: &[u8],
    hud: &hud::Hud,
    offsets: &[Position; MAX_PLAYERS as usize],
) {
    draw_with_frames(
        canvas,
        assets,
        level_pack,
        fonts,
        world,
        level,
        elapsed_ms,
        locals,
        hud,
        &shifted_frames(world, offsets),
    );
}

pub(crate) fn draw_with_frames(
    canvas: &mut Canvas,
    assets: &RetailAssets,
    level_pack: Option<&RetailAssets>,
    fonts: &BitmapFontProvider,
    world: &WorldState,
    level: &LevelState,
    elapsed_ms: u32,
    locals: &[u8],
    hud: &hud::Hud,
    frames: &PlayerFrames,
) {
    playfield(assets, level_pack, world, level, elapsed_ms, locals, frames).paint(canvas);
    hud::draw(canvas, assets, fonts, world, elapsed_ms, hud);
}

/// Extended Bulánci: like [`draw_with_frames`] for a world of `world_size`
/// shown through camera `views` (see [`camera`]).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_with_views(
    canvas: &mut Canvas,
    assets: &RetailAssets,
    level_pack: Option<&RetailAssets>,
    fonts: &BitmapFontProvider,
    world: &WorldState,
    level: &LevelState,
    elapsed_ms: u32,
    locals: &[u8],
    hud: &hud::Hud,
    frames: &PlayerFrames,
    world_size: (i32, i32),
    views: &[View],
) {
    playfield_in(world_size, assets, level_pack, world, level, elapsed_ms, locals, frames)
        .paint_views(canvas, views);
    hud::draw(canvas, assets, fonts, world, elapsed_ms, hud);
}

fn playfield<'a>(
    assets: &'a RetailAssets,
    level_pack: Option<&RetailAssets>,
    world: &WorldState,
    level: &LevelState,
    elapsed_ms: u32,
    locals: &[u8],
    frames: &PlayerFrames,
) -> Playfield<'a> {
    playfield_in(
        (ARENA_WIDTH, ARENA_HEIGHT),
        assets,
        level_pack,
        world,
        level,
        elapsed_ms,
        locals,
        frames,
    )
}

#[allow(clippy::too_many_arguments)]
fn playfield_in<'a>(
    world_size: (i32, i32),
    assets: &'a RetailAssets,
    level_pack: Option<&RetailAssets>,
    world: &WorldState,
    level: &LevelState,
    elapsed_ms: u32,
    locals: &[u8],
    frames: &PlayerFrames,
) -> Playfield<'a> {
    let mut scene = Playfield {
        assets,
        pieces: Vec::with_capacity(level.views.len() + 32),
        world: world_size,
    };
    let mut mine_views = BTreeMap::new();
    for view in level.views.iter().filter(|view| view.inserted) {
        if view.kind == ViewKind::Mine && view.width > 0 {
            mine_views.insert(view.depth_order, view);
        } else if view.visible {
            scene.level_view(level_pack, view);
        }
    }
    let now = u64::from(elapsed_ms);
    for pickup in &world.pickups {
        let id = pickup.weapon.pickup_track();
        scene.object(
            id,
            assets.frame_at(id, now.saturating_sub(pickup.spawned_ms) as u32),
            pickup.pos,
            0,
            pickup.depth_order,
        );
    }
    for bonus in &world.bonuses {
        scene.object(
            bonus.kind.track(),
            usize::from(bonus.frame(&world.round, now)),
            bonus.pos,
            0,
            bonus.depth_order,
        );
    }
    scene.actors(world, locals, frames);
    for mine in &world.mines {
        let frame = usize::from(mine.frame);
        if let Some(view) = mine_views
            .get(&mine.depth_order)
            .filter(|_| mine.owner_id == NO_OWNER)
        {
            if view.visible {
                scene.view_frame(level_pack, view, Mine::TRACK, frame);
            }
        } else {
            scene.object(
                Mine::TRACK,
                frame,
                mine.pos,
                Mine::DEPTH_OFFSET,
                mine.depth_order,
            );
        }
    }
    for death in &world.deaths {
        if let Some(texture) = assets.tinted(death.track, death.frame as usize, death.color) {
            let depth = world
                .players
                .iter()
                .find(|actor| actor.id == death.player_id)
                .map(|actor| actor.hitbox().y2)
                .unwrap_or(death.pos.y + texture.height() as i32);
            scene.image(&texture, death.pos, depth, death.depth_order);
        }
    }
    let arena = Position::default().rect(world_size.0, world_size.1);
    for shot in world.bullets.iter().filter(|b| b.is_active) {
        if let Some(sprite) = shot.sprite {
            let bounds = shot.bounds();
            if !bounds.overlaps(arena) {
                continue;
            }
            let pack = assets.level_owner(level_pack, sprite.resource);
            if let Some(texture) = pack.texture(sprite.resource, 0) {
                scene.image(
                    &texture,
                    shot.pos,
                    bounds.y2.saturating_add(shot.depth_offset()),
                    shot.depth_order,
                );
            }
        } else {
            scene.object(
                shot.kind.track(shot.facing_dir),
                0,
                shot.pos,
                shot.depth_offset(),
                shot.depth_order,
            );
        }
    }
    for blast in &world.explosions {
        scene.object(
            blast.track,
            blast.frame as usize,
            blast.pos,
            0,
            blast.depth_order,
        );
    }
    for teleport in &world.teleports {
        if let Some(texture) = assets.texture(PORTAL, teleport.frame as usize) {
            let dx = (texture.width() as i32 - PLAYER_WIDTH) / 2;
            let dy = (texture.height() as i32 - PLAYER_HEIGHT) / 2;
            let source = teleport.source.offset(-dx, -dy);
            let destination = teleport.destination.offset(-dx, -dy);
            for (origin, is_destination) in [(source, false), (destination, true)] {
                let (depth, order) =
                    teleport.draw_order(origin.y, texture.height() as i32, is_destination);
                scene.image(&texture, origin, depth, order);
            }
        }
    }
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use bulanci_core::eap::image::BITMAP;
    use bulanci_core::engine::EngineSimulation;
    use bulanci_core::levels::{LevelRuntime, FIRST_LEVEL_RESOURCE, STOCK_LEVELS};

    fn indexed_images(entries: &[(u32, u8, u8)]) -> anyhow::Result<RetailAssets> {
        bitmap_pack(entries.iter().map(|&(id, pixel, opacity)| {
            let mut bitmap = Vec::new();
            for value in [1u32, 1, 3, 1, u32::MAX] {
                bitmap.extend(value.to_le_bytes());
            }
            bitmap.push(opacity);
            bitmap.extend(2u32.to_le_bytes());
            bitmap.push(0);
            bitmap.extend(0u32.to_le_bytes());
            bitmap.extend(0x00ffffffu32.to_le_bytes());
            bitmap.push(pixel);
            (id, bitmap)
        }))
    }

    fn bitmap_pack(
        entries: impl ExactSizeIterator<Item = (u32, Vec<u8>)>,
    ) -> anyhow::Result<RetailAssets> {
        let mut table = (entries.len() as u64).to_le_bytes().to_vec();
        let mut data = Vec::new();
        for (id, bitmap) in entries {
            for field in [90, id, BITMAP] {
                table.extend(field.to_le_bytes());
            }
            table.extend((data.len() as u64).to_le_bytes());
            table.extend((bitmap.len() as u32).to_le_bytes());
            data.extend(BITMAP.to_le_bytes());
            data.extend(bitmap);
        }
        table.extend(data);
        RetailAssets::from_bytes(&crate::config_blob::compress(&table))
    }

    fn single_pixel_view() -> anyhow::Result<LevelView> {
        let (_, level) = LevelRuntime::load(STOCK_LEVELS[0], 17, &mut EngineSimulation::new())?;
        let mut view = level.views[0].clone();
        view.width = 1;
        view.height = 1;
        view.depth_offset = 0;
        view.track = 0;
        view.layer = 0;
        view.y = 0;
        view.opacity = None;
        view.mask = None;
        Ok(view)
    }

    fn fading_bgra_view() -> anyhow::Result<Canvas> {
        let mut bitmap = Vec::new();
        for value in [2u32, 1, 6, 8, u32::MAX] {
            bitmap.extend(value.to_le_bytes());
        }
        bitmap.extend([255, 0, 0, 0, 0, 0]);
        bitmap.extend(u32::MAX.to_le_bytes());
        bitmap.extend(0x00ffffffu32.to_le_bytes());
        let id = FIRST_LEVEL_RESOURCE;
        let assets = bitmap_pack(std::iter::once((id, bitmap)))?;
        let mut scene = Playfield {
            assets: &assets,
            pieces: Vec::new(),
            world: (ARENA_WIDTH, ARENA_HEIGHT),
        };
        let mut view = single_pixel_view()?;
        view.resources = vec![id];
        view.width = 2;
        for (x, alpha) in [None, Some(127), Some(255), Some(63)]
            .into_iter()
            .enumerate()
        {
            view.x = x as i32 * 2;
            view.opacity = alpha;
            scene.level_view(None, &view);
        }
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(0, 0, 8, 1, Color::BLACK);
        scene.paint(&mut canvas);
        Ok(canvas)
    }

    #[test]
    fn bgra_fades_test_the_full_color_key_and_reuse_blended_textures() -> anyhow::Result<()> {
        let canvas = fading_bgra_view()?;
        let layers = &canvas.batches[1..];
        assert_eq!(layers.len(), 4);
        assert_eq!(layers[0].texture.key(), layers[2].texture.key());
        assert_eq!(layers[1].texture.key(), layers[3].texture.key());
        assert_eq!(layers[0].texture.0.rgba, [255; 8]);
        assert_eq!(
            layers[1].texture.0.rgba,
            [255, 255, 255, 0, 255, 255, 255, 255]
        );
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn bgra_fades_preserve_the_background_at_keyed_pixels() -> anyhow::Result<()> {
        use crate::gpu::{ColorDepth, Renderer};
        let canvas = fading_bgra_view()?;
        for (depth, channels) in [
            (ColorDepth::TrueColor, [255; 3]),
            (ColorDepth::Rgb565, [248, 252, 248]),
        ] {
            let mut renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
            renderer.draw(&canvas)?;
            let output = renderer.capture()?;
            for (x, value) in [255u8, 255, 0, 127, 255, 255, 0, 63]
                .into_iter()
                .enumerate()
            {
                let expected = channels.map(|mask| value & mask);
                assert_eq!(
                    output[(x as u32, 0)].0[..3],
                    expected,
                    "{depth:?}, pixel {x}"
                );
            }
        }
        Ok(())
    }

    fn masked_views() -> anyhow::Result<Canvas> {
        const BASE: u32 = 0x10015;
        const LOCAL: u32 = FIRST_LEVEL_RESOURCE;
        let game = indexed_images(&[(BASE, 180, 190)])?;
        let first = indexed_images(&[(LOCAL, 203, 200)])?;
        let second = indexed_images(&[(LOCAL, 120, 255)])?;
        let mut view = single_pixel_view()?;
        let mut scene = Playfield {
            assets: &game,
            pieces: Vec::new(),
            world: (ARENA_WIDTH, ARENA_HEIGHT),
        };
        let cases = [
            (&first, BASE, None, None),
            (&first, BASE, None, Some(255)),
            (&first, BASE, Some(LOCAL), None),
            (&first, BASE, Some(LOCAL), Some(255)),
            (&first, BASE, Some(LOCAL), Some(128)),
            (&second, BASE, Some(LOCAL), None),
            (&first, LOCAL, Some(BASE), None),
            (&first, BASE, Some(LOCAL), Some(0)),
        ];
        for (x, (level, id, mask, opacity)) in cases.into_iter().enumerate() {
            view.x = x as i32;
            view.resources = vec![id];
            view.mask = mask;
            view.opacity = opacity;
            scene.level_view(Some(level), &view);
        }
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(0, 0, cases.len() as i32, 1, Color::WHITE);
        scene.paint(&mut canvas);
        Ok(canvas)
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter"]
    fn custom_shots_decode_only_on_entry_and_clip_at_all_four_corners() -> anyhow::Result<()> {
        let id = FIRST_LEVEL_RESOURCE;
        let mut bitmap = Vec::new();
        for field in [2u32, 2, 6, 8, u32::MAX] {
            bitmap.extend(field.to_le_bytes());
        }
        bitmap.extend([255, 0, 0, 0, 0, 0]);
        for color in [0xff0000u32, 0x00ff00, 0x0000ff, 0xffffff] {
            bitmap.extend(color.to_le_bytes());
        }
        let pack = bitmap_pack(std::iter::once((id, bitmap)))?;
        let game = indexed_images(&[(id, 1, 255)])?;
        let (_, mut level) = LevelRuntime::load(STOCK_LEVELS[0], 17, &mut EngineSimulation::new())?;
        level.views.clear();
        let sprite = Some(bulanci_core::ShotSprite {
            resource: id,
            width: 2,
            height: 2,
        });
        let mut sim = EngineSimulation::new();
        for (x, y) in [
            (-2, 0),
            (0, -2),
            (ARENA_WIDTH, 0),
            (0, ARENA_HEIGHT),
            (0, i32::MAX),
        ] {
            sim.spawn_shot_ex(x, y, RIGHT, NO_OWNER, 1, sprite);
        }
        let scene = playfield(&game, Some(&pack), &sim.state, &level, 0, &[], &NO_FRAMES);
        assert!(scene.pieces.is_empty());
        assert!(pack.sprites[&id].get().is_none());
        for x in [-1, ARENA_WIDTH - 1] {
            for y in [-1, ARENA_HEIGHT - 1] {
                sim.spawn_shot_ex(x, y, RIGHT, NO_OWNER, 1, sprite);
            }
        }
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(0, 0, 800, 600, Color::BLACK);
        playfield(&game, Some(&pack), &sim.state, &level, 0, &[], &NO_FRAMES).paint(&mut canvas);
        assert!(game.sprites[&id].get().is_none());
        let mut renderer = futures_lite::future::block_on(crate::gpu::Renderer::new(None))?;
        renderer.draw(&canvas)?;
        let frame = renderer.capture()?;
        assert_eq!(frame[(0, 0)].0, [255, 255, 255, 255]);
        assert_eq!(frame[(799, 0)].0, [0, 0, 255, 255]);
        assert_eq!(frame[(0, 514)].0, [0, 255, 0, 255]);
        assert_eq!(frame[(799, 514)].0, [255, 0, 0, 255]);
        assert_eq!(frame[(799, 515)].0, [0, 0, 0, 255]);
        Ok(())
    }

    #[test]
    fn offscreen_level_frames_do_not_decode_images_or_masks() -> anyhow::Result<()> {
        let mask = 0x10015;
        let image = FIRST_LEVEL_RESOURCE;
        let game = indexed_images(&[(mask, 180, 255)])?;
        let level = indexed_images(&[(image, 1, 255)])?;
        let mut scene = Playfield {
            assets: &game,
            pieces: Vec::new(),
            world: (ARENA_WIDTH, ARENA_HEIGHT),
        };
        let mut view = single_pixel_view()?;
        view.resources = vec![image];
        view.mask = Some(mask);
        for (frame, (x, y)) in [(-1, 0), (0, -1), (ARENA_WIDTH, 0), (0, ARENA_HEIGHT)]
            .into_iter()
            .enumerate()
        {
            view.frame = frame;
            view.x = x;
            view.y = y;
            scene.level_view(Some(&level), &view);
        }
        assert!(scene.pieces.is_empty());
        assert!(game.sprites[&mask].get().is_none());
        assert!(level.sprites[&image].get().is_none());
        view.frame = 0;
        view.x = ARENA_WIDTH - 1;
        view.y = ARENA_HEIGHT - 1;
        scene.level_view(Some(&level), &view);
        assert_eq!(scene.pieces.len(), 1);
        assert_eq!(scene.pieces[0].texture.0.rgba, [255, 255, 255, 180]);
        Ok(())
    }

    #[test]
    fn image_and_mask_use_their_own_archives_and_share_the_override_texture() -> anyhow::Result<()>
    {
        let canvas = masked_views()?;
        let layers: Vec<_> = canvas.batches[1..]
            .iter()
            .map(|batch| (batch.texture.0.rgba[3], batch.range.len()))
            .collect();
        assert_eq!(
            layers,
            [(190, 1), (255, 1), (138, 1), (203, 2), (55, 1), (125, 1)]
        );
        assert_eq!(canvas.quads[4].tint.a, 255);
        assert_eq!(canvas.quads[5].tint.a, 128);
        Ok(())
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires a wgpu adapter"]
    fn masked_level_pixels_apply_the_selected_opacity_once() -> anyhow::Result<()> {
        use crate::gpu::{ColorDepth, Renderer};
        for (depth, channels) in [
            (ColorDepth::TrueColor, [255; 3]),
            (ColorDepth::Rgb565, [248, 252, 248]),
        ] {
            let mut renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
            renderer.draw(&masked_views()?)?;
            let output = renderer.capture()?;
            let alphas = [190, 255, 138, 203, 76, 55, 125, 0];
            for (x, alpha) in alphas.into_iter().enumerate() {
                let expected = channels.map(|dst| ((dst - dst * alpha / 255) & dst) as u8);
                assert_eq!(
                    output.get_pixel(x as u32, 0).0[..3],
                    expected,
                    "{depth:?}, pixel {x}"
                );
            }
        }
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter"]
    fn overlapping_views_follow_layer_depth_and_insertion_order() -> anyhow::Result<()> {
        const BLACK: u32 = 0x10013;
        const WHITE: u32 = 0x10014;
        let assets = indexed_images(&[(BLACK, 0, 255), (WHITE, 1, 255)])?;
        let mut scene = Playfield {
            assets: &assets,
            pieces: Vec::new(),
            world: (ARENA_WIDTH, ARENA_HEIGHT),
        };
        let mut view = single_pixel_view()?;
        let cases = [
            ((0, 0, 2), (0, 0, 1), Color::BLACK),
            ((2, 0, 1), (2, 0, 2), Color::WHITE),
            ((1, 0, 2), (1, 0, 1), Color::BLACK),
            ((1, 0, -3), (1, 0, 1), Color::WHITE),
            ((1, 1, 1), (1, 0, 2), Color::BLACK),
            ((1, 1, 2), (2, 0, 1), Color::WHITE),
        ];
        for (x, (black, white, _)) in cases.into_iter().enumerate() {
            view.x = x as i32;
            for (resource, (layer, offset, order)) in [(BLACK, black), (WHITE, white)] {
                view.resources = vec![resource];
                view.layer = layer;
                view.depth_offset = offset;
                view.depth_order = order;
                scene.level_view(None, &view);
            }
        }
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(0, 0, cases.len() as i32, 1, Color::new(0, 255, 0, 255));
        scene.paint(&mut canvas);
        let mut renderer = futures_lite::future::block_on(crate::gpu::Renderer::new(None))?;
        renderer.draw(&canvas)?;
        let output = renderer.capture()?;
        for (x, (_, _, color)) in cases.into_iter().enumerate() {
            let expected = [color.r, color.g, color.b, color.a];
            assert_eq!(output[(x as u32, 0)].0, expected, "pixel {x}");
        }
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter"]
    fn horizontal_buckshot_stays_together_when_crossing_scenery() -> anyhow::Result<()> {
        use bulanci_core::{ShotSprite, NO_OWNER};

        const BLACK: u32 = 0x10013;
        const WHITE: u32 = 0x10014;
        let assets = indexed_images(&[(BLACK, 0, 255), (WHITE, 1, 255)])?;
        let (_, mut level) = LevelRuntime::load(STOCK_LEVELS[0], 17, &mut EngineSimulation::new())?;
        level.views.clear();
        let mut cover = single_pixel_view()?;
        cover.layer = 1;
        cover.inserted = true;
        cover.visible = true;
        cover.resources = vec![BLACK];
        cover.depth_order = 0;
        let mut sim = EngineSimulation::new();
        let cases = [
            (100, RIGHT, 165, [255; 4]),
            (200, LEFT, 167, [0, 0, 0, 255]),
            (300, RIGHT, 166, [0, 0, 0, 255]),
        ];
        let rows = [145, 147, 150, 152, 155];
        for (x, direction, depth, _) in cases {
            let origin = if direction == RIGHT { x - 40 } else { x + 40 };
            sim.spawn_shot_ex(
                origin,
                150,
                direction,
                NO_OWNER,
                2,
                Some(ShotSprite {
                    resource: WHITE,
                    width: 1,
                    height: 1,
                }),
            );
            for y in rows {
                cover.x = x;
                cover.y = y;
                cover.depth_offset = depth - y - cover.height;
                level.views.push(cover.clone());
            }
        }
        sim.tick_with_elapsed(&[], 50);
        assert_eq!(sim.state.bullets.len(), 15);
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(0, 0, 310, 160, Color::new(0, 255, 0, 255));
        playfield(&assets, None, &sim.state, &level, 50, &[], &NO_FRAMES).paint(&mut canvas);
        let mut renderer = futures_lite::future::block_on(crate::gpu::Renderer::new(None))?;
        renderer.draw(&canvas)?;
        let frame = renderer.capture()?;
        for (x, _, _, expected) in cases {
            for y in rows {
                assert_eq!(frame[(x as u32, y as u32)].0, expected, "pixel {x}, {y}");
            }
        }
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter"]
    fn crossing_shots_and_later_pickups_cover_equal_depth_objects() -> anyhow::Result<()> {
        use bulanci_core::{BonusKind, ShotSprite, Weapon, DOWN, NO_OWNER};

        const BLACK: u32 = 0x10013;
        const WHITE: u32 = 0x10014;
        let (_, mut level) = LevelRuntime::load(STOCK_LEVELS[0], 17, &mut EngineSimulation::new())?;
        level.views.clear();
        let mut sim = EngineSimulation::new();
        let pickup = Position::new(50, 20);
        let bonus = Position::new(200, 0);
        sim.explode(pickup.rect(101, 84), NO_OWNER);
        sim.explode(bonus.rect(101, 84), NO_OWNER);
        assert!(sim.place_pickup(Weapon::Shotgun, pickup));
        sim.set_seed(991);
        assert!(sim.spawn_pickup(Weapon::MachineGun));
        let moved = sim.state.pickups[1].pos;
        assert!(moved.y > 0);
        sim.place_bonus(BonusKind::Time, bonus);
        for (x, y, direction, resource) in [
            (120, 160, RIGHT, WHITE),
            (160, 120, DOWN, BLACK),
            (240, 160, RIGHT, WHITE),
            (280, 200, UP, BLACK),
        ] {
            sim.spawn_shot_ex(
                x,
                y,
                direction,
                NO_OWNER,
                1,
                Some(ShotSprite {
                    resource,
                    width: 1,
                    height: 1,
                }),
            );
        }
        sim.tick_with_elapsed(&[], 50);
        let assets = indexed_images(&[
            (BLACK, 0, 255),
            (WHITE, 1, 255),
            (sim.state.explosions[0].track, 0, 255),
            (Weapon::Shotgun.pickup_track(), 1, 255),
            (Weapon::MachineGun.pickup_track(), 1, 255),
            (BonusKind::Time.track(), 1, 255),
        ])?;
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(0, 0, 300, 240, Color::new(0, 255, 0, 255));
        let mut scene = playfield(&assets, None, &sim.state, &level, 50, &[], &NO_FRAMES);
        scene.image(&assets.texture(BLACK, 0).unwrap(), moved, moved.y + 1, 0);
        scene.paint(&mut canvas);
        let mut renderer = futures_lite::future::block_on(crate::gpu::Renderer::new(None))?;
        renderer.draw(&canvas)?;
        let frame = renderer.capture()?;
        assert_eq!(frame[(50, 20)].0, [255; 4]);
        assert_eq!(frame[(moved.x as u32, moved.y as u32)].0, [0, 0, 0, 255]);
        assert_eq!(frame[(200, 0)].0, [255; 4]);
        assert_eq!(frame[(160, 160)].0, [255; 4]);
        assert_eq!(frame[(280, 160)].0, [0, 0, 0, 255]);
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
    fn returning_bonuses_resume_their_visible_pixels_on_a_fresh_timer() -> anyhow::Result<()> {
        use bulanci_core::BonusKind::{Invisibility, Invulnerability};
        let assets = super::super::tests::supplied_game()?;
        let (_, mut level) = LevelRuntime::load(STOCK_LEVELS[0], 17, &mut EngineSimulation::new())?;
        level.views.clear();
        let mut sim = EngineSimulation::new();
        sim.add_player(0, 0, 100, 100);
        sim.place_bonus(Invisibility, Position::new(300, 200));
        assert!(sim.teleport(0, 300, 200, true));
        sim.tick_with_elapsed(&[], 400);
        assert!(sim.player(0).unwrap().invisible);
        sim.place_bonus(Invulnerability, Position::new(500, 100));
        sim.tick_with_elapsed(&[], 10_000);
        assert!(sim.state.bonuses.is_empty());
        sim.tick_with_elapsed(&[], 25_000);
        sim.place_bonus(Invisibility, Position::new(100, 50));
        sim.place_bonus(Invulnerability, Position::new(200, 50));
        let mut renderer = futures_lite::future::block_on(crate::gpu::Renderer::new(None))?;
        for (elapsed, cloak, shield) in [
            (0, [239; 3], [255, 219, 195]),
            (70, [239; 3], [255, 219, 195]),
            (1, [7, 115, 0], [199, 151, 131]),
        ] {
            sim.tick_with_elapsed(&[], elapsed);
            let mut canvas = Canvas::new();
            playfield(
                &assets,
                None,
                &sim.state,
                &level,
                sim.elapsed_ms() as u32,
                &[0],
                &NO_FRAMES,
            )
            .paint(&mut canvas);
            renderer.draw(&canvas)?;
            let frame = renderer.capture()?;
            assert_eq!(frame[(112, 55)].0[..3], cloak);
            assert_eq!(frame[(204, 66)].0[..3], shield);
        }
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
    fn a_larger_hit_animation_draws_with_its_own_mask_and_opacity() -> anyhow::Result<()> {
        use crate::gpu::{ColorDepth, Renderer};
        use bulanci_core::levels::{LevelRole, LevelSource};
        let assets = super::super::tests::supplied_game()?;
        let mut sim = EngineSimulation::new();
        let (runtime, mut level) = LevelRuntime::load_with_role(
            LevelSource::stock(STOCK_LEVELS[1])?,
            17,
            &mut sim,
            LevelRole::Client,
        )?;
        let mouse = level.views.iter_mut().find(|view| view.slot == 9).unwrap();
        let explosion = 0x100b2;
        mouse.resources[3] = explosion;
        mouse.mask = Some(65606);
        mouse.opacity = Some(0);
        runtime.receive(&mut level, &mut sim, &[2, 0])?;
        let mut scene = Playfield {
            assets: &assets,
            pieces: Vec::new(),
            world: (ARENA_WIDTH, ARENA_HEIGHT),
        };
        scene.level_view(None, level.view_at_slot(9).unwrap());
        assert!(scene.pieces.is_empty());
        runtime.receive(&mut level, &mut sim, &[0, 10])?;
        let hit = level.view_at_slot(9).unwrap();
        assert_eq!(hit.resource(), Some(explosion));
        scene.level_view(None, hit);
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(0, 0, 800, 515, Color::WHITE);
        scene.paint(&mut canvas);
        let blast = assets.texture(explosion, 0).unwrap();
        hud::blit(&mut canvas, &blast, 0, 0);
        for depth in [ColorDepth::TrueColor, ColorDepth::Rgb565] {
            let mut renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
            renderer.draw(&canvas)?;
            let frame = renderer.capture()?;
            let mut visible = false;
            for y in 0..blast.height() {
                for x in 0..blast.width() {
                    let expected = frame[(x, y)];
                    visible |= expected != frame[(799, 0)];
                    assert_eq!(frame[(hit.x as u32 + x, hit.y as u32 + y)], expected);
                }
            }
            assert!(visible);
        }
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
    fn teleport_destination_moves_into_equal_depth_scenery() -> anyhow::Result<()> {
        let assets = super::super::tests::supplied_game()?;
        let (_, mut level) = LevelRuntime::load(STOCK_LEVELS[0], 17, &mut EngineSimulation::new())?;
        level.views.clear();
        let mut simulation = EngineSimulation::new();
        let cases = [(0, 100, 160), (1, 300, 12), (2, 500, 4)];
        for (id, x, y) in cases {
            simulation.add_player(id, id, x, 100);
            assert!(simulation.teleport(id, x - 25, y, true));
        }
        let mut scene = playfield(
            &assets,
            None,
            &simulation.state,
            &level,
            0,
            &[0, 1, 2],
            &NO_FRAMES,
        );
        let cover = Texture::from_rgba(1, 1, vec![0, 0, 0, 255])?;
        for (_, x, y) in cases {
            scene.image(&cover, Position::new(x, 126), 132, 0);
            scene.image(&cover, Position::new(x, y + 32), y + 38, 0);
        }
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(0, 0, 800, 600, Color::WHITE);
        scene.paint(&mut canvas);
        let mut renderer = futures_lite::future::block_on(crate::gpu::Renderer::new(None))?;
        renderer.draw(&canvas)?;
        let frame = renderer.capture()?;
        let portal = [223, 223, 243, 255];
        for (_, x, _) in cases {
            assert_eq!(frame[(x as u32, 126)].0, portal);
        }
        assert_eq!(frame[(100, 192)].0, [0, 0, 0, 255]);
        assert_eq!(frame[(300, 44)].0, portal);
        assert_eq!(frame[(500, 36)].0, portal);
        Ok(())
    }

    #[test]
    fn offsets_follow_player_ids_and_leave_bots_at_their_simulated_depth() -> anyhow::Result<()> {
        let mut sim = EngineSimulation::new();
        sim.add_player(3, 0, 150, 155);
        sim.add_player(125, 0, 250, 255);
        let actor = sim.player(3).unwrap();
        let assets = indexed_images(&[
            (actor.body_track(), 1, 255),
            (actor.weapon.track(actor.facing_dir), 1, 255),
        ])?;
        let mut offsets = [Position::default(); MAX_PLAYERS as usize];
        offsets[1] = Position::new(0, -200);
        offsets[3] = Position::new(-15, 125);
        let mut field = Playfield {
            assets: &assets,
            pieces: Vec::new(),
            world: (ARENA_WIDTH, ARENA_HEIGHT),
        };
        field.actors(&sim.state, &[], &shifted_frames(&sim.state, &offsets));
        assert_eq!(field.pieces.len(), 4);
        let bot = sim.player(125).unwrap();
        for part in &field.pieces[..2] {
            assert_eq!(part.depth, actor.hitbox().y2 + 125);
            assert_eq!(part.depth_order, actor.depth_order);
        }
        for part in &field.pieces[2..] {
            assert_eq!(part.depth, bot.hitbox().y2);
            assert_eq!(part.depth_order, bot.depth_order);
        }
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
    fn interpolated_frames_match_occluded_and_clipped_player_positions() -> anyhow::Result<()> {
        use crate::asset::AssetServer;
        use crate::gpu::{ColorDepth, Renderer};
        use bulanci_core::assets::AssetFileSystem;
        use bulanci_core::Weapon;
        use std::sync::Arc;

        let assets = super::super::tests::supplied_game()?;
        let files = AssetServer::new(Arc::new(AssetFileSystem::load()?));
        let fonts = BitmapFontProvider::from_handles(&files)?;
        let (_, mut level) = LevelRuntime::load(STOCK_LEVELS[0], 17, &mut EngineSimulation::new())?;
        level.views.clear();
        let mut sim = EngineSimulation::new();
        sim.add_player(1, 0, 150, 135);
        sim.add_player(3, 3, 100, 100);
        sim.add_player(125, 5, 600, 150);
        sim.spawn_shot(420, 250, RIGHT, 3, 3);
        sim.explode(Position::new(520, 312).rect(101, 84), 3);
        let actor = sim.player_mut(3).unwrap();
        actor.walking = true;
        actor.walk_frame = 3;
        actor.weapon = Weapon::RocketLauncher;
        actor.weapon_frame = 2;
        for depth in [ColorDepth::Rgb565, ColorDepth::TrueColor] {
            let mut renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
            let mut render =
                |world: &WorldState, offsets: Option<&[Position; MAX_PLAYERS as usize]>| {
                    let mut canvas = Canvas::new();
                    canvas.draw_rectangle(0, 0, 800, 600, Color::WHITE);
                    let hud = hud::Hud::default();
                    if let Some(offsets) = offsets {
                        draw_with_offsets(
                            &mut canvas,
                            &assets,
                            None,
                            &fonts,
                            world,
                            &level,
                            0,
                            &[3],
                            &hud,
                            offsets,
                        );
                    } else {
                        draw(
                            &mut canvas,
                            &assets,
                            None,
                            &fonts,
                            world,
                            &level,
                            0,
                            &[3],
                            &hud,
                        );
                    }
                    renderer.draw(&canvas)?;
                    renderer.capture()
                };
            for (direction, invisible, opacity, x, y) in [
                (RIGHT, false, 100, 147, 139),
                (LEFT, true, 100, 147, 139),
                (LEFT, false, 50, 20, 10),
            ] {
                let actor = sim.player_mut(3).unwrap();
                actor.facing_dir = direction;
                actor.invisible = invisible;
                actor.opacity = opacity;
                let mut offsets = [Position::default(); MAX_PLAYERS as usize];
                offsets[3] = Position::new(x - actor.pos.x, y - actor.pos.y);
                let mut translated = sim.state.clone();
                let moved = translated.players.iter_mut().find(|p| p.id == 3).unwrap();
                moved.pos = Position::new(x, y);
                let expected = render(&translated, None)?;
                let actual = render(&sim.state, Some(&offsets))?;
                assert!(actual == expected, "{depth:?}, {direction}, {opacity}");
                assert!(actual != render(&sim.state, None)?);
            }
        }
        Ok(())
    }

    #[test]
    fn player_fade_and_invisibility_override_both_sprite_opacities() -> anyhow::Result<()> {
        let mut simulation = EngineSimulation::new();
        simulation.add_player(0, 0, 100, 100);
        let actor = simulation.player_mut(0).unwrap();
        actor.facing_dir = bulanci_core::DOWN;
        let assets = indexed_images(&[
            (actor.body_track(), 1, 70),
            (actor.weapon.track(actor.facing_dir), 1, 90),
        ])?;
        let parts = |player: &Player, locals: &[u8]| {
            let mut scene = Playfield {
                assets: &assets,
                pieces: Vec::new(),
                world: (ARENA_WIDTH, ARENA_HEIGHT),
            };
            scene.player(player, locals, None);
            scene
                .pieces
                .into_iter()
                .map(|part| (part.texture.0.rgba[3], part.opacity))
                .collect::<Vec<_>>()
        };
        assert_eq!(parts(actor, &[0]), [(70, 255), (90, 255)]);
        actor.opacity = 50;
        assert_eq!(parts(actor, &[0]), [(255, 127); 2]);
        actor.opacity = 0;
        assert!(parts(actor, &[0]).is_empty());
        actor.invisible = true;
        assert_eq!(parts(actor, &[0]), [(255, 48); 2]);
        assert!(parts(actor, &[]).is_empty());
        simulation.state.round.rules = bulanci_core::RoundRules::training();
        simulation.add_player(125, 1, 300, 100);
        let bot = simulation.player_mut(125).unwrap();
        bot.facing_dir = bulanci_core::DOWN;
        bot.invisible = true;
        for slots in [&[0][..], &[], &[0, 125]] {
            let mut field = Playfield {
                assets: &assets,
                pieces: Vec::new(),
                world: (ARENA_WIDTH, ARENA_HEIGHT),
            };
            field.actors(&simulation.state, slots, &NO_FRAMES);
            assert_eq!(field.pieces.len(), 2);
            for part in field.pieces {
                assert_eq!(part.depth_order, simulation.player(0).unwrap().depth_order);
                assert_eq!(part.opacity, 48);
            }
        }
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
    fn training_replays_keep_the_invisible_player_and_weapon_on_screen() -> anyhow::Result<()> {
        use crate::gpu::{ColorDepth, Renderer};
        use bulanci_core::{BonusKind, RoundRules, Weapon};
        let assets = super::super::tests::supplied_game()?;
        let mut simulation = EngineSimulation::new();
        simulation.state.round.rules = RoundRules::training();
        for (id, x) in [(0, 100), (125, 300)] {
            simulation.add_player(id, 0, x, 100);
            simulation.give_bonus(id, BonusKind::Invisibility);
            let actor = simulation.player_mut(id).unwrap();
            actor.weapon = Weapon::Shotgun;
            actor.walking = true;
            actor.walk_frame = 3;
            actor.weapon_frame = 1;
        }
        let render = |renderer: &mut Renderer, slots: &[u8]| -> anyhow::Result<_> {
            let mut field = Playfield {
                assets: &assets,
                pieces: Vec::new(),
                world: (ARENA_WIDTH, ARENA_HEIGHT),
            };
            field.actors(&simulation.state, slots, &NO_FRAMES);
            let mut canvas = Canvas::new();
            canvas.draw_rectangle(0, 0, 800, 600, Color::BLACK);
            field.paint(&mut canvas);
            renderer.draw(&canvas)?;
            renderer.capture()
        };
        for (depth, body, shotgun) in [
            (ColorDepth::TrueColor, [1, 26, 0], [29, 29, 29]),
            (ColorDepth::Rgb565, [0, 24, 0], [24, 28, 24]),
        ] {
            let mut renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
            let live = render(&mut renderer, &[0])?;
            let replay = render(&mut renderer, &[])?;
            assert!(replay == live, "{depth:?}");
            assert_eq!(replay[(86, 86)].0[..3], body);
            assert_eq!(replay[(130, 101)].0[..3], shotgun);
            assert_eq!(replay[(286, 86)].0[..3], [0; 3]);
            assert_eq!(replay[(330, 101)].0[..3], [0; 3]);
        }
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
    fn spotlight_blends_over_player_tints_cloaks_death_and_vampire_fade() -> anyhow::Result<()> {
        use crate::gpu::{ColorDepth, Renderer};
        const SPOTLIGHT: u32 = 65557;
        let assets = super::super::tests::supplied_game()?;
        let (_, mut level) = LevelRuntime::load(STOCK_LEVELS[0], 17, &mut EngineSimulation::new())?;
        level.views.retain(|v| v.resource() == Some(SPOTLIGHT));
        let raw = assets.resource(SPOTLIGHT).unwrap();
        let shade = &raw[raw.len() - (ARENA_WIDTH * ARENA_HEIGHT) as usize..];
        let mut sim = EngineSimulation::new();
        for (slot, color, x) in [
            (0, 3, 100),
            (1, 0, 300),
            (2, 6, 500),
            (3, 5, 600),
            (32, 0, 700),
        ] {
            sim.add_player(slot, color, x, 200);
            let actor = sim.player_mut(slot).unwrap();
            actor.walking = true;
            actor.walk_frame = 3;
        }
        sim.give_bonus(1, bulanci_core::BonusKind::Invisibility);
        sim.give_bonus(2, bulanci_core::BonusKind::Invisibility);
        assert!(sim.hit(3, 0, RIGHT));
        sim.player_mut(32).unwrap().opacity = 50;
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(0, 0, 800, 515, Color::new(175, 106, 65, 255));
        playfield(&assets, None, &sim.state, &level, 0, &[0, 1], &NO_FRAMES).paint(&mut canvas);
        for (depth, channels) in [
            (ColorDepth::TrueColor, [255; 3]),
            (ColorDepth::Rgb565, [248, 252, 248]),
        ] {
            let mut renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
            renderer.draw(&canvas)?;
            let frame = renderer.capture()?;
            let standing = |x: u32| [(x - 14, 186), (x - 13, 186), (x - 14, 185)];
            let falling = [(597, 182), (593, 179), (589, 182)];
            for (samples, tint, alpha) in [
                (standing(100), [215, 51, 8], 255),
                (standing(300), [8, 141, 0], 48),
                (standing(500), [123, 123, 192], 0),
                (falling, [187, 100, 187], 255),
                (standing(700), [95; 3], 127),
            ] {
                let highlight = tint.map(|c| c + (255 - c) * 6 / 15);
                let shadow = tint.map(|c| c - c * 4 / 24);
                for ((px, py), rgb) in samples.into_iter().zip([tint, highlight, shadow]) {
                    let darkness = i32::from(shade[(py * 800 + px) as usize]);
                    let expected: [u8; 3] = std::array::from_fn(|i| {
                        let background = [175, 106, 65][i] & channels[i];
                        let actor =
                            (background + (rgb[i] - background) * alpha / 255) & channels[i];
                        ((actor - actor * darkness / 255) & channels[i]) as u8
                    });
                    assert_eq!(frame[(px, py)].0[..3], expected, "{depth:?}, ({px}, {py})");
                }
            }
        }
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter and orig/bulanci.exe"]
    fn script_mines_follow_their_view_while_using_the_live_animation_frame() -> anyhow::Result<()> {
        use crate::gpu::{ColorDepth, Renderer};
        const MASK: u32 = 0x1001d;
        let assets = super::super::tests::supplied_game()?;
        let (_, mut level) = LevelRuntime::load(STOCK_LEVELS[0], 17, &mut EngineSimulation::new())?;
        let mut view = level.views[0].clone();
        level.views.clear();
        view.kind = ViewKind::Mine;
        view.inserted = true;
        view.resources.clear();
        view.width = 31;
        view.height = 18;
        let mut sim = EngineSimulation::new();
        let cover = Texture::from_rgba(31, 18, [0, 0, 255, 255].repeat(31 * 18))?;
        let rows = [(90, 0), (180, 15)];
        for (y, frame) in rows {
            for case in 0..7 {
                let x = 50 + 100 * case;
                sim.place_mine(x + 15, y + 20);
                let mine = sim.state.mines.last_mut().unwrap();
                mine.frame = frame;
                if case == 6 {
                    continue;
                }
                if frame == 15 {
                    mine.armed = true;
                    mine.pos.x -= 40;
                }
                view.x = x;
                view.y = y;
                view.depth_order = mine.depth_order;
                view.depth_offset = if case == 4 { 6 } else { Mine::DEPTH_OFFSET };
                view.layer = match case {
                    2 => layer::FOREGROUND,
                    3 => layer::BACKGROUND,
                    _ => layer::BY_DEPTH,
                };
                view.visible = case != 0;
                view.opacity = (case == 1).then_some(128);
                view.mask = (case == 5).then_some(MASK);
                level.views.push(view.clone());
            }
        }
        let mut scene = playfield(&assets, None, &sim.state, &level, 0, &[], &NO_FRAMES);
        for (y, _) in rows {
            for x in [250, 350, 450] {
                scene.image(&cover, Position::new(x, y), y + 10, 0);
            }
        }
        let mut canvas = Canvas::new();
        canvas.draw_rectangle(0, 0, 800, 515, Color::BLACK);
        scene.paint(&mut canvas);
        let mask = &assets.sprite(MASK).unwrap().frames[0].pixels;
        for (depth, channels) in [
            (ColorDepth::TrueColor, [255; 3]),
            (ColorDepth::Rgb565, [248, 252, 248]),
        ] {
            let mut renderer =
                futures_lite::future::block_on(Renderer::with_color_depth(None, depth))?;
            renderer.draw(&canvas)?;
            let output = renderer.capture()?;
            for (y, frame) in rows {
                let mine = assets.texture(Mine::TRACK, usize::from(frame)).unwrap();
                for (i, pixel) in mine.0.rgba.chunks_exact(4).enumerate() {
                    for case in 0..7 {
                        let alpha = match case {
                            0 | 3 => 0,
                            1 => pixel[3].saturating_sub(127),
                            5 if pixel[3] != 0 => mask[i],
                            _ => pixel[3],
                        };
                        let mut rgb = [0; 3];
                        if (2..=4).contains(&case) {
                            rgb[2] = channels[2];
                        }
                        for k in 0..3 {
                            let dst = i32::from(rgb[k]);
                            let delta = (i32::from(pixel[k]) - dst) * i32::from(alpha) / 255;
                            rgb[k] = (dst + delta) as u8 & channels[k];
                        }
                        let x = 50 + 100 * case + i as u32 % 31;
                        let y = y as u32 + i as u32 / 31;
                        assert_eq!(output[(x, y)].0[..3], rgb, "{depth:?} at {x},{y}");
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn mine_and_weapon_keep_their_relative_order_at_equal_depth() -> anyhow::Result<()> {
        let assets = super::super::tests::supplied_game()?;
        let (_, mut level) = LevelRuntime::load(STOCK_LEVELS[0], 17, &mut EngineSimulation::new())?;
        level.views.clear();
        let mut simulation = EngineSimulation::new();
        simulation.add_player(0, 0, 100, 100);
        let actor = simulation.player_mut(0).unwrap();
        actor.facing_dir = bulanci_core::DOWN;
        let weapon = assets
            .texture(actor.weapon.track(actor.facing_dir), 0)
            .unwrap();
        let mine = assets.texture(Mine::TRACK, 0).unwrap();
        let depth = actor.hitbox().y2;
        simulation.place_mine(103, depth + 16);
        let mine_order = simulation.state.mines[0].depth_order;
        let player_order = simulation.state.players[0].depth_order;
        for (dy, order, mine_on_top) in [
            (-1, player_order, false),
            (0, player_order, true),
            (1, player_order, true),
            (0, mine_order + 1, false),
            (0, -mine_order - 1, true),
        ] {
            simulation.state.players[0].depth_order = order;
            simulation.state.mines[0].pos.y = depth + 14 - mine.height() as i32 + dy;
            let mut canvas = Canvas::new();
            playfield(
                &assets,
                None,
                &simulation.state,
                &level,
                0,
                &[0],
                &NO_FRAMES,
            )
            .paint(&mut canvas);
            let order = |texture: &Texture| {
                canvas
                    .batches
                    .iter()
                    .position(|batch| batch.texture.key() == texture.key())
                    .unwrap()
            };
            assert_eq!(order(&mine) > order(&weapon), mine_on_top);
        }
        Ok(())
    }
}
