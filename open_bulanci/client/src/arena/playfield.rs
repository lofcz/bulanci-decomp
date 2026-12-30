use super::{hud, RetailAssets};
use crate::font::BitmapFontProvider;
use crate::gfx::{Canvas, Color, Rect, Texture};
use bulanci_core::engine::{ARENA_HEIGHT, ARENA_WIDTH, PLAYER_HEIGHT, PLAYER_WIDTH};
use bulanci_core::levels::LevelState;
use bulanci_core::{Player, Position, WorldState, LEFT, RIGHT, UP};

const PREFACE_OFF: u32 = 0x10022;
const PREFACE_READY: u32 = 0x10023;
const PREFACE_START: u32 = 0x10024;
const PORTAL: u32 = 0x10130;
const MINE: u32 = 0x100b1;
const LEVEL_RESOURCE: u32 = 100000;

fn owner<'a>(
    assets: &'a RetailAssets,
    pack: Option<&'a RetailAssets>,
    id: u32,
) -> &'a RetailAssets {
    if id >= LEVEL_RESOURCE {
        pack.unwrap_or(assets)
    } else {
        assets
    }
}

pub fn draw_loading(
    canvas: &mut Canvas,
    assets: &RetailAssets,
    pack: Option<&RetailAssets>,
    preface: u32,
    lights: u8,
) {
    if let Some(texture) = owner(assets, pack, preface).texture(preface, 0) {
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
}

impl Playfield<'_> {
    fn strip(
        &mut self,
        texture: &Texture,
        pos: Position,
        rows: std::ops::Range<i32>,
        layer: u8,
        depth: i32,
        opacity: u8,
    ) {
        let x = pos.x;
        let y = pos.y;
        let left = x.max(0);
        let top = y.saturating_add(rows.start).max(0);
        let right = x.saturating_add(texture.width() as i32).min(ARENA_WIDTH);
        let bottom = y.saturating_add(rows.end).min(ARENA_HEIGHT);
        if left >= right || top >= bottom || opacity == 0 {
            return;
        }
        let width = (right - left) as f32;
        let height = (bottom - top) as f32;
        self.pieces.push(Piece {
            layer,
            depth,
            depth_order: 0,
            texture: texture.clone(),
            opacity,
            source: Rect::new((left - x) as f32, (top - y) as f32, width, height),
            destination: Rect::new(left as f32, top as f32, width, height),
        });
    }

    fn image(&mut self, texture: &Texture, pos: Position, depth: i32) {
        self.strip(texture, pos, 0..texture.height() as i32, 1, depth, 255);
    }

    fn actors(&mut self, world: &WorldState, locals: &[u8]) {
        for player in &world.players {
            let first = self.pieces.len();
            self.player(player, locals);
            for part in &mut self.pieces[first..] {
                part.depth_order = player.depth_order;
            }
        }
        for mine in &world.mines {
            let first = self.pieces.len();
            self.object(MINE, mine.frame as usize, mine.pos, -14);
            if let Some(part) = self.pieces.get_mut(first) {
                part.depth_order = mine.depth_order;
            }
        }
    }

    fn object(&mut self, id: u32, frame: usize, pos: Position, offset: i32) {
        if let Some(texture) = self.assets.texture(id, frame) {
            let depth = pos
                .y
                .saturating_add(texture.height() as i32)
                .saturating_add(offset);
            self.image(&texture, pos, depth);
        }
    }

    fn player(&mut self, player: &Player, locals: &[u8]) {
        if !player.is_alive || (player.invisible && !locals.contains(&player.id)) {
            return;
        }
        let opacity = if player.invisible {
            48
        } else {
            (u16::from(player.opacity.min(100)) * 255 / 100) as u8
        };
        let Some(body) = self.assets.tinted(
            player.body_track(),
            player.walk_frame as usize,
            player.color,
        ) else {
            return;
        };
        let depth = player.hitbox().y2;
        let weapon_id = player.weapon.track(player.facing_dir);
        let Some(weapon) = self.assets.texture(weapon_id, player.weapon_frame as usize) else {
            return;
        };
        let height = weapon.height() as i32;
        let split = match player.facing_dir {
            LEFT => height / 2 - 7,
            RIGHT => height / 2 + 5,
            UP => height,
            _ => 0,
        }
        .clamp(0, height);
        let origin = player.weapon_origin();
        self.strip(&weapon, origin, 0..split, 1, depth, opacity);
        self.strip(
            &body,
            player.body_origin(),
            0..body.height() as i32,
            1,
            depth,
            opacity,
        );
        self.strip(&weapon, origin, split..height, 1, depth, opacity);
    }

    fn paint(mut self, canvas: &mut Canvas) {
        self.pieces
            .sort_by_key(|part| (part.layer, part.depth, part.depth_order));
        for part in self.pieces {
            canvas.sprite(
                &part.texture,
                Some(part.source),
                part.destination,
                Color::new(255, 255, 255, part.opacity),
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
    let mut scene = Playfield {
        assets,
        pieces: Vec::with_capacity(level.views.len() + 32),
    };
    for view in level.views.iter().filter(|v| v.is_visible()) {
        let Some(id) = view.resource() else { continue };
        let pack = owner(assets, level_pack, id);
        if let Some(texture) = pack.variant(id, view.frame, None, view.mask) {
            let depth = if view.layer == 1 { view.depth() } else { 0 };
            scene.strip(
                &texture,
                Position::new(view.x, view.y),
                0..texture.height() as i32,
                view.layer,
                depth,
                view.opacity,
            );
        }
    }
    let animated =
        |id, time| assets.frame_at(id, u64::from(elapsed_ms).saturating_sub(time) as u32);
    for pickup in &world.pickups {
        let id = pickup.weapon.pickup_track();
        scene.object(id, animated(id, pickup.spawned_ms), pickup.pos, 0);
    }
    for bonus in &world.bonuses {
        let id = bonus.kind.track();
        scene.object(id, animated(id, bonus.spawned_ms), bonus.pos, 0);
    }
    scene.actors(world, locals);
    for death in &world.deaths {
        if let Some(texture) = assets.tinted(death.track, death.frame as usize, death.color) {
            let depth = world
                .players
                .iter()
                .find(|actor| actor.id == death.player_id)
                .map(|actor| actor.hitbox().y2)
                .unwrap_or(death.pos.y + texture.height() as i32);
            scene.image(&texture, death.pos, depth);
        }
    }
    for shot in world.bullets.iter().filter(|b| b.is_active) {
        if let Some(sprite) = shot.sprite {
            let pack = owner(assets, level_pack, sprite.resource);
            if let Some(texture) = pack.texture(sprite.resource, 0) {
                scene.image(&texture, shot.pos, shot.pos.y + sprite.height + 15);
            }
        } else {
            scene.object(shot.kind.track(shot.facing_dir), 0, shot.pos, 15);
        }
    }
    for blast in &world.explosions {
        scene.object(blast.track, blast.frame as usize, blast.pos, 0);
    }
    for teleport in &world.teleports {
        if let Some(texture) = assets.texture(PORTAL, teleport.frame as usize) {
            let dx = (texture.width() as i32 - PLAYER_WIDTH) / 2;
            let dy = (texture.height() as i32 - PLAYER_HEIGHT) / 2;
            for corner in [teleport.source, teleport.destination] {
                let origin = corner.offset(-dx, -dy);
                scene.image(&texture, origin, origin.y + texture.height() as i32 - 11);
            }
        }
    }
    scene.paint(canvas);
    hud::draw(canvas, assets, fonts, world, elapsed_ms, hud);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bulanci_core::engine::EngineSimulation;

    #[test]
    fn mine_and_weapon_keep_their_relative_order_at_equal_depth() -> anyhow::Result<()> {
        let assets = super::super::tests::supplied_game()?;
        let mut simulation = EngineSimulation::new();
        simulation.add_player(0, 0, 100, 100);
        let actor = simulation.player_mut(0).unwrap();
        actor.facing_dir = bulanci_core::DOWN;
        let weapon = assets
            .texture(actor.weapon.track(actor.facing_dir), 0)
            .unwrap();
        let mine = assets.texture(MINE, 0).unwrap();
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
            let mut field = Playfield {
                assets: &assets,
                pieces: Vec::new(),
            };
            field.actors(&simulation.state, &[0]);
            let mut canvas = Canvas::new();
            field.paint(&mut canvas);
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
