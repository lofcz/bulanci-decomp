use std::collections::HashMap;

use crate::gfx::{Canvas, Color, Rect};

use bulanci_core::scene::{AtlasInfo, DrawItem, HostServices, NodeKind, SceneManager, TextAnchor};

use crate::app::ClientApp;
use crate::atlas::Atlas;

pub const MENU_SCENE_NAME: &str = "main_menu";
pub const SCENE_MENU_PATH: &str = "scenes/main_menu";
pub const WIDGETS_LIB_PATH: &str = "lib/widgets.luau";
pub const FX_LIB_PATH: &str = "lib/fx.luau";
pub const CURSOR_LIB_PATH: &str = "lib/cursor.luau";
pub const POEM_LIB_PATH: &str = "lib/poem.luau";
pub const SG1_LIB_PATH: &str = "lib/startgame1.luau";

pub const SCENE_LIBS: &[(&str, &str)] = &[
    ("widgets", WIDGETS_LIB_PATH),
    ("fx", FX_LIB_PATH),
    ("cursor", CURSOR_LIB_PATH),
    ("poem", POEM_LIB_PATH),
    ("startgame1", SG1_LIB_PATH),
];

pub const HOT_RELOAD_PATHS: &[&str] = &[
    SCENE_MENU_PATH,
    WIDGETS_LIB_PATH,
    FX_LIB_PATH,
    CURSOR_LIB_PATH,
    POEM_LIB_PATH,
    SG1_LIB_PATH,
];

pub fn load_scene(app: &ClientApp, name: &str) -> Option<SceneManager> {
    let read = |p: &str| app.assets.vfs().read(p);
    SceneManager::load(name, &read, SCENE_LIBS, build_services(app))
}

pub fn load_menu(app: &ClientApp) -> Option<SceneManager> {
    load_scene(app, MENU_SCENE_NAME)
}

pub(crate) fn load_lobby_menu(app: &ClientApp, players: usize) -> Option<SceneManager> {
    let mut services = build_services(app);
    services.local_players = Some(players);
    let read = |p: &str| app.assets.vfs().read(p);
    SceneManager::load(MENU_SCENE_NAME, &read, SCENE_LIBS, services)
}

pub(crate) fn build_services(app: &ClientApp) -> HostServices {
    let small = app.fonts.small.advances();
    let medium = app.fonts.medium.advances();
    let large = app.fonts.large.advances();
    let measure = move |text: &str, size: f32, spacing: i32| -> f32 {
        let fs = size.round().max(1.0) as u16;
        let adv = match fs {
            0..=12 => &small,
            13..=15 => &medium,
            _ => &large,
        };
        let mut x = 0i32;
        for ch in text.chars() {
            let b = crate::font::utf32_to_cp1250(ch as u32);
            x += adv[b as usize] + spacing;
        }
        x.max(0) as f32
    };

    let assets = app.assets.clone();
    let read_text = move |path: &str| -> Option<String> {
        assets.vfs().read_to_string(path).and_then(|r| r.ok())
    };

    let small_m = (
        app.fonts.small.line_height as f32,
        app.fonts.small.baseline as f32,
    );
    let medium_m = (
        app.fonts.medium.line_height as f32,
        app.fonts.medium.baseline as f32,
    );
    let large_m = (
        app.fonts.large.line_height as f32,
        app.fonts.large.baseline as f32,
    );
    let font_metrics = move |size: f32| -> (f32, f32) {
        let fs = size.round().max(1.0) as u16;
        match fs {
            0..=12 => small_m,
            13..=15 => medium_m,
            _ => large_m,
        }
    };

    let mut sizes: HashMap<u64, (f32, f32)> = HashMap::new();
    for (k, tex) in app.textures.iter() {
        sizes.insert(*k, (tex.width() as f32, tex.height() as f32));
    }
    let image_size = move |handle: u64| -> Option<(f32, f32)> { sizes.get(&handle).copied() };

    use crate::generated::assets::menu::{cursor as cur_h, widgets::menu_button as btn_h};
    let mut atlases: HashMap<u64, AtlasInfo> = HashMap::new();
    let cursor_handles = [
        cur_h::CURSOR_IDLE_A.raw(),
        cur_h::CURSOR_IDLE_B.raw(),
        cur_h::CURSOR_IDLE_C.raw(),
    ];
    for (i, &h) in cursor_handles.iter().enumerate() {
        if let Some(a) = app.cursor_atlas.atlases().get(i) {
            atlases.insert(h, atlas_to_info(a));
        }
    }
    atlases.insert(
        btn_h::MENU_BUTTON_OFF.raw(),
        atlas_to_info(&app.menu_btn_off),
    );
    atlases.insert(btn_h::MENU_BUTTON_ON.raw(), atlas_to_info(&app.menu_btn_on));
    let atlas_info = move |handle: u64| -> Option<AtlasInfo> { atlases.get(&handle).cloned() };

    let cursor = app.cursor.clone();
    HostServices {
        local_players: None,
        lobby: app.menus.settings.lobby,
        random: cursor.random.clone(),
        cursor_dot: Some(std::rc::Rc::new(move |now, mouse| cursor.dot(now, mouse))),
        measure: Some(std::rc::Rc::new(measure)),
        read_text: Some(std::rc::Rc::new(read_text)),
        font_metrics: Some(std::rc::Rc::new(font_metrics)),
        image_size: Some(std::rc::Rc::new(image_size)),
        atlas_info: Some(std::rc::Rc::new(atlas_info)),
    }
}

fn atlas_to_info(a: &Atlas) -> AtlasInfo {
    let (ox, oy) = a
        .frames
        .first()
        .map(|f| (f.origin.0 as f32, f.origin.1 as f32))
        .unwrap_or((0.0, 0.0));
    let motion = a
        .frames
        .iter()
        .map(|f| {
            let (dx, dy) = crate::cursor_atlas::frame_motion(f);
            (dx as f32, dy as f32)
        })
        .collect();
    AtlasInfo {
        frame_count: a.frame_count() as u32,
        origin_x: ox,
        origin_y: oy,
        motion,
    }
}

fn rgba(c: u32) -> Color {
    Color::new(
        ((c >> 24) & 0xFF) as u8,
        ((c >> 16) & 0xFF) as u8,
        ((c >> 8) & 0xFF) as u8,
        (c & 0xFF) as u8,
    )
}

fn atlas_for(app: &ClientApp, handle: u64) -> Option<&Atlas> {
    use crate::generated::assets::menu::{cursor as cur_h, widgets::menu_button as btn_h};
    if handle == btn_h::MENU_BUTTON_OFF.raw() {
        return Some(&app.menu_btn_off);
    }
    if handle == btn_h::MENU_BUTTON_ON.raw() {
        return Some(&app.menu_btn_on);
    }
    let tracks = app.cursor_atlas.atlases();
    if handle == cur_h::CURSOR_IDLE_A.raw() {
        return tracks.first();
    }
    if handle == cur_h::CURSOR_IDLE_B.raw() {
        return tracks.get(1);
    }
    if handle == cur_h::CURSOR_IDLE_C.raw() {
        return tracks.get(2);
    }
    None
}

pub fn draw_items(app: &ClientApp, items: &[DrawItem], d: &mut Canvas) {
    for item in items {
        let w = item.world;
        let tint = rgba(item.tint);
        match &item.kind {
            NodeKind::Quad {
                w: qw,
                h: qh,
                color,
            } => {
                let mut col = rgba(*color);
                if item.tint != 0xFFFF_FFFF {
                    col.a = ((col.a as u32 * tint.a as u32) / 255) as u8;
                }
                d.draw_rectangle(
                    w.x as i32,
                    w.y as i32,
                    (qw * w.sx).round() as i32,
                    (qh * w.sy).round() as i32,
                    col,
                );
            }
            NodeKind::Circle { radius, color } => {
                let mut col = rgba(*color);
                if item.tint != 0xFFFF_FFFF {
                    col.a = ((col.a as u32 * tint.a as u32) / 255) as u8;
                }
                d.draw_circle(w.x as i32, w.y as i32, radius * w.sx, col);
            }
            NodeKind::Line {
                dx,
                dy,
                thickness,
                color,
            } => {
                let mut col = rgba(*color);
                if item.tint != 0xFFFF_FFFF {
                    col.a = ((col.a as u32 * tint.a as u32) / 255) as u8;
                }
                d.line(w.x, w.y, dx * w.sx, dy * w.sy, *thickness, col);
            }
            NodeKind::Text {
                text,
                size,
                spacing,
                anchor,
            } => {
                let fs = size.round().max(1.0) as u16;
                match anchor {
                    TextAnchor::Baseline => {
                        app.fonts.draw_text(d, text, w.x, w.y, fs, tint, *spacing)
                    }
                    TextAnchor::Top => app
                        .fonts
                        .pick(fs)
                        .draw_cell_top(d, text, w.x, w.y, tint, *spacing),
                    TextAnchor::Poem => crate::menus::draw_poem_line(
                        d,
                        app.fonts.pick(fs),
                        text,
                        w.x,
                        w.y,
                        tint,
                        *spacing,
                    ),
                }
            }
            NodeKind::Sprite { handle, frame } => {
                if *handle == crate::generated::assets::menu::backgrounds::BG_HERO.raw()
                    && app.night != Some(true)
                {
                    continue;
                }
                if let Some(atlas) = atlas_for(app, *handle) {
                    let n = atlas.frame_count();
                    if n > 0 {
                        let fi = (*frame as usize).min(n - 1);
                        let r = atlas.frames[fi].rect;
                        let (fw, fh) = (r.w as f32, r.h as f32);
                        d.sprite(
                            atlas.texture(),
                            Some(Rect::new(r.x as f32, r.y as f32, fw, fh)),
                            Rect::new(w.x, w.y, fw * w.sx, fh * w.sy),
                            tint,
                        );
                    }
                } else if let Some(tex) = app.textures.get(handle) {
                    let (tw, th) = (tex.width() as f32, tex.height() as f32);
                    d.sprite(tex, None, Rect::new(w.x, w.y, tw * w.sx, th * w.sy), tint);
                } else {
                    d.draw_rectangle_lines(
                        w.x as i32,
                        w.y as i32,
                        32,
                        32,
                        Color::new(180, 150, 220, 160),
                    );
                }
            }
            NodeKind::Group | NodeKind::InputRegion { .. } => {}
        }
    }
}
