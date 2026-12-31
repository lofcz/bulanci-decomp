pub mod color;
pub mod gesture;
pub mod icon;
pub mod parts;

use egui::{
    CornerRadius, FontData, FontDefinitions, FontFamily, FontId, FontTweak, RichText, Stroke,
    TextStyle, Theme, Vec2, epaint::text::VariationCoords, vec2,
};
use std::sync::Arc;

pub mod space {
    pub const TINY: f32 = 4.;
    pub const SMALL: f32 = 8.;
    pub const MEDIUM: f32 = 16.;
    pub const LARGE: f32 = 24.;

    pub const LINE: f32 = 22.;
    pub const ROW: f32 = 24.;
    pub const HEAD: f32 = 28.;
    pub const BAR: f32 = 36.;
    pub const INDENT: f32 = 14.;
    pub const ROUND: u8 = 4;
}

pub mod size {
    pub const SMALL: f32 = 11.5;
    pub const BODY: f32 = 13.;
    pub const TITLE: f32 = 17.;
    pub const ICON: f32 = 15.;
}

const STRONG: &str = "strong";

pub fn strong() -> FontFamily {
    FontFamily::Name(STRONG.into())
}
pub fn body() -> FontId {
    FontId::proportional(size::BODY)
}
pub fn heavy(size: f32) -> FontId {
    FontId::new(size, strong())
}
pub fn quiet(text: impl Into<String>) -> RichText {
    RichText::new(text).size(size::SMALL).color(color::MUTED)
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    style(ctx);
}

pub const MONO: &[u8] = include_bytes!("../fonts/UbuntuSansMono.ttf");

pub fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let cut = |bytes: &'static [u8], weight: f32| {
        Arc::new(FontData::from_static(bytes).tweak(FontTweak {
            coords: VariationCoords::new([(b"wght", weight)]),
            ..Default::default()
        }))
    };
    let sans = include_bytes!("../fonts/UbuntuSans.ttf");
    fonts.font_data.insert("sans".into(), cut(sans, 420.));
    fonts.font_data.insert(STRONG.into(), cut(sans, 650.));
    fonts.font_data.insert("mono".into(), cut(MONO, 420.));
    fonts.font_data.insert(
        "icons".into(),
        Arc::new(egui_phosphor::Variant::Regular.font_data()),
    );
    let mut rest = fonts.families[&FontFamily::Proportional].clone();
    rest.push("Hack".into());
    for (family, first) in [
        (FontFamily::Proportional, "sans"),
        (FontFamily::Monospace, "mono"),
        (strong(), STRONG),
    ] {
        let mut names = vec![first.to_owned(), "icons".into()];
        names.extend(rest.iter().cloned());
        fonts.families.insert(family, names);
    }
    fonts
}

pub fn style(ctx: &egui::Context) {
    use color::*;
    ctx.set_theme(Theme::Dark);
    let round = CornerRadius::same(space::ROUND);
    ctx.style_mut_of(Theme::Dark, |style| {
        let v = &mut style.visuals;
        v.panel_fill = PANEL;
        v.window_fill = PANEL;
        v.window_stroke = Stroke::new(1., LINE);
        v.window_corner_radius = CornerRadius::same(6);
        v.menu_corner_radius = CornerRadius::same(6);
        v.extreme_bg_color = INPUT;
        v.code_bg_color = INPUT;
        v.faint_bg_color = STRIPE;
        v.selection.bg_fill = CHOSEN;
        v.selection.stroke = Stroke::new(1., ACCENT);
        v.hyperlink_color = ACCENT;
        v.error_fg_color = ERROR;
        v.warn_fg_color = WARNING;
        v.weak_text_color = Some(MUTED);
        v.indent_has_left_vline = false;
        v.handle_shape = egui::style::HandleShape::Rect { aspect_ratio: 0.5 };
        let w = &mut v.widgets;
        for (widget, back, front, line) in [
            (&mut w.noninteractive, PANEL, TEXT, LINE),
            (&mut w.inactive, RAISED, TEXT, RAISED),
            (&mut w.hovered, HOVER, TEXT, HOVER),
            (&mut w.active, CHOSEN, TEXT, ACCENT),
            (&mut w.open, HOVER, TEXT, HOVER),
        ] {
            widget.bg_fill = back;
            widget.weak_bg_fill = back;
            widget.fg_stroke = Stroke::new(1., front);
            widget.bg_stroke = Stroke::new(1., line);
            widget.corner_radius = round;
            widget.expansion = 0.;
        }
        let s = &mut style.spacing;
        s.item_spacing = Vec2::splat(space::TINY);
        s.button_padding = vec2(space::SMALL, 3.);
        s.interact_size = Vec2::splat(space::ROW);
        s.indent = space::INDENT;
        s.icon_width = 15.;
        s.icon_width_inner = 9.;
        s.icon_spacing = space::TINY + 2.;
        s.combo_height = 320.;
        s.scroll = egui::style::ScrollStyle::solid();
        s.scroll.bar_width = 8.;
        s.scroll.floating_allocated_width = 0.;
        s.window_margin = egui::Margin::same(12);
        s.menu_margin = egui::Margin::same(6);
        s.tooltip_width = 320.;
        style.animation_time = 0.08;
        style.interaction.tooltip_delay = 0.35;
        style.interaction.selectable_labels = false;
        style.text_styles = [
            (TextStyle::Small, FontId::proportional(size::SMALL)),
            (TextStyle::Body, body()),
            (TextStyle::Button, body()),
            (TextStyle::Monospace, FontId::monospace(size::BODY - 0.5)),
            (TextStyle::Heading, heavy(size::TITLE)),
        ]
        .into();
    });
}
