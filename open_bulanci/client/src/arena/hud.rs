use super::RetailAssets;
use crate::font::{utf32_to_cp1250, BitmapFont, BitmapFontProvider};
use crate::gfx::{Canvas, Color, Rect, Texture, HEIGHT};
use bulanci_core::{Player, RoundMode, Weapon, WorldState};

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

fn score(canvas: &mut Canvas, assets: &RetailAssets, value: i32, x: i32, y: i32) {
    let Some(strip) = assets.texture(DIGITS, 0) else {
        return;
    };
    let Some(frame) = assets.texture(DIGIT_FRAME, 0) else {
        return;
    };
    let w = frame.width() as i32;
    let h = frame.height() as i32;
    let mut left = x;
    for divisor in [100, 10, 1] {
        let digit = value.unsigned_abs() / divisor % 10;
        let src = Rect::new(0., (digit as i32 * h) as f32, w as f32, h as f32);
        section(canvas, &strip, src, left, y);
        if value < 0 {
            canvas.draw_rectangle(left, y, w, h, Color::new(255, 0, 0, 175));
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

fn label(
    canvas: &mut Canvas,
    font: &BitmapFont,
    atlas: &Texture,
    text: &str,
    area: Rect,
    color: Color,
) {
    let width = (font.measure(text, 1) as i32 - 1).max(0);
    let mut x = area.x as i32 + (area.width as i32 - width) / 2;
    let top = area.y as i32 + (area.height as i32 - font.line_height as i32) / 2;
    let right = (area.x + area.width) as i32;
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
}

fn timer(
    canvas: &mut Canvas,
    assets: &RetailAssets,
    fonts: &BitmapFontProvider,
    world: &WorldState,
    y: i32,
) {
    let Some(atlas) = assets.timer_font.get_or_init(|| {
        let sprite = assets.sprite(BUTTON_FONT)?;
        let rgba = sprite.frames[0]
            .pixels
            .iter()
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
    let draw = |d: &mut Canvas, text: &str, top: i32, height: i32| {
        label(
            d,
            font,
            atlas,
            text,
            Rect::new(358., top as f32, 86., height as f32),
            Color::new(255, 255, 255, LABEL_OPACITY),
        );
    };
    if world.round.rules.mode == RoundMode::TimeLimit {
        draw(
            canvas,
            &world.round.remaining_seconds.to_string(),
            y + 45,
            50,
        );
        return;
    }
    let players = world.players.iter().filter(|p| !p.is_bot());
    if !players.clone().any(|p| match world.round.rules.mode {
        RoundMode::ScoreLimit => p.kills > 0,
        RoundMode::DeathLimit => p.deaths > 0,
        RoundMode::TimeLimit => false,
    }) {
        return;
    }
    if let Some(leader) = players.max_by_key(|p| (p.score, p.id)) {
        draw(canvas, &leader.name, y + 54, 16);
        draw(canvas, &leader.score.to_string(), y + 70, 16);
    }
}

pub(super) fn draw(
    canvas: &mut Canvas,
    assets: &RetailAssets,
    fonts: &BitmapFontProvider,
    world: &WorldState,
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
            &player.name,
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
        let right = x + portrait.width() as i32 + 3;
        let bottom = top + portrait.height() as i32;
        ammo(canvas, assets, player, x, bottom + 3);
        if let Some(weapon) = assets.texture(weapon_icons(player.weapon).0, 0) {
            blit(canvas, &weapon, right, bottom - weapon.height() as i32);
        }
        score(canvas, assets, player.score, right, top);
    }
    timer(canvas, assets, fonts, world, y);
}
