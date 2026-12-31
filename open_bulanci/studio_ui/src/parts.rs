use crate::{body, color, heavy, icon, quiet, size, space, strong};
use egui::{
    text::{LayoutJob, TextFormat, TextWrapping},
    *,
};
use std::sync::Arc;

pub(crate) fn line(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(text.to_owned(), TextFormat::simple(font, color));
    job.wrap = TextWrapping::truncate_at_width(width.max(1.));
    ui.painter().layout_job(job)
}

fn squeezed(ui: &Ui, text: &str, font: &FontId, width: f32) -> String {
    let wide = |text: &str| {
        let line = ui
            .painter()
            .layout_no_wrap(text.into(), font.clone(), color::TEXT);
        line.size().x
    };
    let whole = wide(text);
    let letters: Vec<char> = text.chars().collect();
    if whole <= width {
        return text.into();
    }
    let mut kept = (letters.len() as f32 * width / whole) as usize;
    loop {
        let (head, tail) = (kept / 2, kept - kept / 2);
        let start: String = letters[..head].iter().collect();
        let end: String = letters[letters.len() - tail..].iter().collect();
        let short = format!("{}\u{2026}{}", start.trim_end(), end.trim_start());
        if kept <= 2 || wide(&short) <= width {
            return short;
        }
        kept -= 1;
    }
}

fn put(ui: &Ui, at: Pos2, text: &str, font: FontId, color: Color32, width: f32) -> f32 {
    let galley = line(ui, text, font, color, width);
    let end = at.x + galley.size().x;
    let top = at.y - galley.size().y * 0.5;
    ui.painter().galley(pos2(at.x, top.round()), galley, color);
    end
}

fn sign(ui: &Ui, center: Pos2, icon: &str, size: f32, color: Color32) {
    ui.painter().text(
        center,
        Align2::CENTER_CENTER,
        icon,
        FontId::proportional(size),
        color,
    );
}

pub fn tip(response: Response, name: &str, key: &str, help: &str) -> Response {
    if name.is_empty() && help.is_empty() {
        return response;
    }
    response.on_hover_ui(|ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(name).family(strong()));
            keys(ui, key);
        });
        if !help.is_empty() {
            ui.label(quiet(help));
        }
    })
}

pub fn keys(ui: &mut Ui, key: &str) {
    if key.is_empty() {
        return;
    }
    Frame::NONE
        .fill(color::INPUT)
        .stroke(Stroke::new(1., color::LINE))
        .corner_radius(3)
        .inner_margin(Margin::symmetric(5, 0))
        .show(ui, |ui| ui.label(quiet(key)));
}

pub fn tool(ui: &mut Ui, icon: &str, on: bool, name: &str, key: &str, help: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(space::HEAD), Sense::click());
    let able = ui.is_enabled();
    let back = match () {
        () if on => color::CHOSEN,
        () if response.is_pointer_button_down_on() => color::RAISED,
        () if response.hovered() => color::HOVER,
        () => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(rect, space::ROUND, back);
    let ink = match () {
        () if !able => color::FAINT,
        () if on => color::ACCENT,
        () => color::TEXT,
    };
    sign(ui, rect.center(), icon, size::ICON + 1., ink);
    ring(ui, rect, &response);
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, able, on, name));
    tip(response, name, key, help)
}

fn ring(ui: &Ui, rect: Rect, response: &Response) {
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            space::ROUND,
            Stroke::new(1., color::ACCENT),
            StrokeKind::Inside,
        );
    }
}

fn written(icon: &str, name: &str) -> String {
    if icon.is_empty() {
        name.to_owned()
    } else {
        format!("{icon}  {name}")
    }
}

pub fn primary(ui: &mut Ui, icon: &str, name: &str) -> Response {
    let text = RichText::new(written(icon, name))
        .family(strong())
        .color(color::ON_ACCENT);
    let button = Button::new(text).min_size(vec2(0., space::ROW));
    ui.add(button.fill(color::ACCENT).stroke(Stroke::NONE))
}

pub fn button(ui: &mut Ui, icon: &str, name: &str) -> Response {
    ui.add(Button::new(written(icon, name)).min_size(vec2(0., space::ROW)))
}

pub fn lamp(ui: &mut Ui, text: &str, ink: Color32) -> Response {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = space::TINY;
        let (rect, _) = ui.allocate_exact_size(vec2(10., space::LINE), Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, ink);
        ui.label(RichText::new(text).size(size::SMALL).color(ink))
    })
    .inner
}

pub fn part(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(space::SMALL + 1., space::HEAD), Sense::hover());
    ui.painter().vline(
        rect.center().x,
        rect.y_range().shrink(6.),
        Stroke::new(1., color::LINE),
    );
}

pub fn chip(ui: &mut Ui, text: &str, ink: Color32) -> Response {
    let most = ui.max_rect().width() - 14.;
    let words = line(ui, text, FontId::proportional(size::SMALL), ink, most);
    let least = if ui.layout().is_horizontal() {
        ui.spacing().interact_size.y
    } else {
        0.
    };
    let size = vec2(words.size().x + 14., words.size().y.max(least));
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, 8, ink.gamma_multiply(0.14));
    let cut = words.elided;
    ui.painter()
        .galley(rect.center() - words.size() / 2., words, ink);
    if cut {
        response.on_hover_text(text)
    } else {
        response
    }
}

pub fn chip_button(ui: &mut Ui, text: &str, ink: Color32) -> Response {
    let response = chip(ui, text, ink).interact(Sense::click());
    ring(ui, response.rect, &response);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn drag_ends_typing(ctx: &Context) {
    let from = |input: &InputState| {
        let pointer = &input.pointer;
        let drags = pointer.is_decidedly_dragging();
        pointer.press_origin().filter(|_| drags)
    };
    let (Some(from), Some(typed)) = (ctx.input(from), ctx.memory(Memory::focused)) else {
        return;
    };
    let own = ctx.read_response(typed);
    if own.is_none_or(|field| !field.rect.contains(from)) {
        ctx.memory_mut(|memory| memory.surrender_focus(typed));
    }
}

pub fn search(ui: &mut Ui, typed: &mut String, hint: &str) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), space::ROW), Sense::hover());
    ui.painter().rect_filled(rect, space::ROUND, color::INPUT);
    let sign_at = pos2(rect.left() + 13., rect.center().y);
    sign(ui, sign_at, icon::SEARCH, size::BODY, color::MUTED);
    let inner = Rect::from_min_max(
        rect.min + vec2(24., 0.),
        rect.max - vec2(if typed.is_empty() { 4. } else { 24. }, 0.),
    );
    let edit = TextEdit::singleline(typed)
        .frame(Frame::NONE)
        .hint_text(RichText::new(hint).color(color::FAINT))
        .margin(Margin::ZERO)
        .vertical_align(Align::Center)
        .min_size(inner.size())
        .desired_width(inner.width());
    let mut response = ui.put(inner, edit);
    ring(ui, rect, &response);
    if (response.has_focus() || response.lost_focus())
        && !typed.is_empty()
        && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
    {
        typed.clear();
        response.mark_changed();
        response.request_focus();
    }
    if !typed.is_empty() {
        let at =
            Rect::from_center_size(pos2(rect.right() - 12., rect.center().y), Vec2::splat(18.));
        let clear = ui.interact(at, response.id.with("clear"), Sense::click());
        let ink = if clear.hovered() {
            color::TEXT
        } else {
            color::MUTED
        };
        sign(ui, at.center(), icon::CLOSE, 12., ink);
        if clear.clicked() {
            typed.clear();
            response.mark_changed();
            response.request_focus();
        }
    }
    response
}

pub struct Line<'a> {
    pub icon: &'a str,
    pub ink: Color32,
    pub name: &'a str,
    pub note: &'a str,
    pub depth: usize,
    pub open: Option<bool>,
    pub chosen: bool,
    pub changed: bool,
    pub off: bool,
}
impl Default for Line<'_> {
    fn default() -> Self {
        Self {
            icon: "",
            ink: color::MUTED,
            name: "",
            note: "",
            depth: 0,
            open: None,
            chosen: false,
            changed: false,
            off: false,
        }
    }
}
pub struct Clicked {
    pub response: Response,
    pub turned: bool,
}

impl Line<'_> {
    pub fn show(self, ui: &mut Ui) -> Clicked {
        let (rect, response) = ui.allocate_exact_size(
            vec2(ui.available_width(), space::LINE),
            Sense::click_and_drag(),
        );
        let mut turned = false;
        if !ui.is_rect_visible(rect) {
            return Clicked { response, turned };
        }
        let back = match () {
            () if self.chosen => color::CHOSEN,
            () if response.hovered() => color::HOVER,
            () => Color32::TRANSPARENT,
        };
        ui.painter().rect_filled(rect, space::ROUND, back);
        ring(ui, rect, &response);
        if self.changed {
            mark(ui, rect);
        }
        let middle = rect.center().y;
        let mut x = rect.left() + space::TINY + self.depth as f32 * space::INDENT;
        let caret = Rect::from_center_size(pos2(x + 7., middle), vec2(16., space::LINE));
        if let Some(open) = self.open {
            let hit = ui.interact(caret, response.id.with("caret"), Sense::click());
            let ink = if hit.hovered() {
                color::TEXT
            } else {
                color::MUTED
            };
            let caret_icon = if open { icon::OPENED } else { icon::FOLDED };
            sign(ui, caret.center(), caret_icon, 10., ink);
            turned = hit.clicked();
        }
        x += 16.;
        if !self.icon.is_empty() {
            let ink = if self.off { color::FAINT } else { self.ink };
            sign(ui, pos2(x + 8., middle), self.icon, size::ICON, ink);
            x += 20.;
        }
        let mut end = rect.right() - space::SMALL;
        if !self.note.is_empty() {
            let font = FontId::proportional(size::SMALL);
            let note = line(ui, self.note, font, color::MUTED, rect.width() * 0.4);
            end -= note.size().x;
            let at = pos2(end, (middle - note.size().y * 0.5).round());
            ui.painter().galley(at, note, color::MUTED);
            end -= space::SMALL;
        }
        let font = if self.changed {
            heavy(size::BODY)
        } else {
            body()
        };
        let ink = if self.off { color::FAINT } else { color::TEXT };
        put(ui, pos2(x, middle), self.name, font, ink, end - x);
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::SelectableLabel, true, self.chosen, self.name)
        });
        Clicked { response, turned }
    }
}

fn mark(ui: &Ui, rect: Rect) {
    let bar = Rect::from_min_size(rect.min + vec2(0., 3.), vec2(2., rect.height() - 6.));
    ui.painter().rect_filled(bar, 1, color::CHANGED);
}

pub fn section(ui: &mut Ui, id: impl AsIdSalt, icon: &str, name: &str, changed: usize) -> bool {
    let id = ui.id().with(("section", id));
    let mut open = ui.data_mut(|d| *d.get_persisted_mut_or(id, true));
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), space::HEAD), Sense::click());
    if response.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_persisted(id, open));
    }
    let back = if response.hovered() {
        color::HOVER
    } else {
        color::RAISED
    };
    ui.painter().rect_filled(rect, space::ROUND, back);
    ring(ui, rect, &response);
    let middle = rect.center().y;
    let caret = if open { icon::OPENED } else { icon::FOLDED };
    sign(
        ui,
        pos2(rect.left() + 12., middle),
        caret,
        10.,
        color::MUTED,
    );
    let mut x = rect.left() + 22.;
    if !icon.is_empty() {
        sign(ui, pos2(x + 8., middle), icon, size::ICON, color::MUTED);
        x += 22.;
    }
    let mut end = rect.right() - space::SMALL;
    if changed > 0 {
        let text = format!("{changed} changed");
        let note = line(
            ui,
            &text,
            FontId::proportional(size::SMALL),
            color::CHANGED,
            100.,
        );
        end -= note.size().x;
        let at = pos2(end, (middle - note.size().y * 0.5).round());
        ui.painter().galley(at, note, color::CHANGED);
        end -= space::SMALL;
    }
    put(
        ui,
        pos2(x, middle),
        name,
        heavy(size::BODY),
        color::TEXT,
        end - x,
    );
    response.widget_info(|| WidgetInfo::selected(WidgetType::CollapsingHeader, true, open, name));
    open
}

#[derive(Default)]
pub struct Field<'a> {
    pub name: &'a str,
    pub help: &'a str,
    pub changed: bool,
    pub was: &'a str,
}
pub struct Edited<R> {
    pub inner: R,
    pub name: Response,
    pub back: bool,
}
const ARROW: f32 = 20.;

impl Field<'_> {
    pub fn show<R>(self, ui: &mut Ui, value: impl FnOnce(&mut Ui) -> R) -> Edited<R> {
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), space::ROW), Sense::hover());
        let split = rect.left() + (rect.width() * 0.4).clamp(84., 200.);
        let middle = rect.center().y;
        if self.changed {
            mark(ui, rect);
        }
        let font = if self.changed {
            heavy(size::BODY)
        } else {
            body()
        };
        let ink = if self.changed {
            color::TEXT
        } else {
            color::MUTED
        };
        let start = pos2(rect.left() + space::SMALL, middle);
        let width = split - start.x - space::TINY;
        let shown = squeezed(ui, self.name, &font, width);
        put(ui, start, &shown, font, ink, width);
        let left = Rect::from_min_max(rect.min, pos2(split, rect.max.y));
        let name = ui.interact(
            left,
            ui.id().with(("field", self.name)),
            Sense::click_and_drag(),
        );
        let name = tip(name, self.name, "", self.help);
        let place = Rect::from_min_max(
            pos2(split, rect.top()),
            pos2(rect.right() - ARROW, rect.bottom()),
        );
        let inner = {
            let layout = Layout::left_to_right(Align::Center);
            let mut child = ui.new_child(
                UiBuilder::new()
                    .id_salt(self.name)
                    .max_rect(place)
                    .layout(layout),
            );
            value(&mut child)
        };
        let mut back = false;
        if self.changed {
            let at = pos2(rect.right() - ARROW * 0.5 + 1., middle);
            let spot = Rect::from_center_size(at, Vec2::splat(18.));
            let arrow = ui.interact(spot, ui.id().with(("back", self.name)), Sense::click());
            let ink = if arrow.hovered() {
                color::TEXT
            } else {
                color::CHANGED
            };
            sign(ui, at, icon::REVERT, size::BODY, ink);
            back = arrow.clicked();
            let was = if self.was.is_empty() {
                String::new()
            } else {
                format!("The original has {}.", self.was)
            };
            tip(arrow, "Back to the original", "", &was);
        }
        Edited { inner, name, back }
    }
}

pub fn number(value: f64) -> String {
    let text = format!("{value:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

pub fn numbers<const N: usize>(ui: &mut Ui, values: [(&str, &mut f32); N], step: f32) -> bool {
    let gap = space::TINY;
    let width = ((ui.available_width() - gap * (N as f32 - 1.)) / N as f32).floor();
    let mut changed = false;
    ui.spacing_mut().item_spacing.x = gap;
    for (letter, value) in values {
        let (rect, _) = ui.allocate_exact_size(vec2(width, space::ROW - 2.), Sense::hover());
        ui.painter().rect_filled(rect, space::ROUND, color::INPUT);
        let mut inner = rect;
        if !letter.is_empty() {
            let ink = match letter {
                "X" => color::X,
                "Y" => color::Y,
                _ => color::MUTED,
            };
            let at = pos2(rect.left() + 9., rect.center().y);
            let font = heavy(size::SMALL);
            ui.painter()
                .text(at, Align2::CENTER_CENTER, letter, font, ink);
            inner.min.x += 14.;
        }
        ui.scope(|ui| {
            let w = &mut ui.visuals_mut().widgets;
            w.inactive.weak_bg_fill = Color32::TRANSPARENT;
            w.inactive.bg_stroke = Stroke::NONE;
            let drag = DragValue::new(value).speed(step).max_decimals(3);
            let drag = drag.custom_formatter(|v, _| number(v));
            changed |= ui.put(inner, drag).changed();
        });
    }
    changed
}

pub fn choice<T: PartialEq + Copy>(
    ui: &mut Ui,
    id: impl AsIdSalt,
    value: &mut T,
    all: &[(T, &str)],
) -> bool {
    let was = *value;
    let shown = all.iter().find(|(v, _)| *v == was).map_or("", |v| v.1);
    ui.scope(|ui| {
        ui.visuals_mut().widgets.inactive.weak_bg_fill = color::INPUT;
        ComboBox::from_id_salt(id)
            .width(ui.available_width())
            .icon(|ui, rect, _, _| {
                sign(ui, rect.center(), icon::OPENED, 10., color::MUTED);
            })
            .truncate()
            .selected_text(shown)
            .show_ui(ui, |ui| {
                for (v, name) in all {
                    ui.selectable_value(value, *v, *name);
                }
            });
    });
    *value != was
}

pub fn switch(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(30., 16.), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let back = if *on {
        color::ACCENT.gamma_multiply(0.55)
    } else {
        color::INPUT
    };
    let line = if response.hovered() {
        color::MUTED
    } else {
        color::LINE
    };
    ui.painter()
        .rect(rect, 8, back, Stroke::new(1., line), StrokeKind::Inside);
    let x = egui::lerp(rect.left() + 8.0..=rect.right() - 8., t);
    let ink = if *on { color::TEXT } else { color::MUTED };
    ui.painter()
        .circle_filled(pos2(x, rect.center().y), 5., ink);
    ring(ui, rect, &response);
    let able = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, able, *on, ""));
    response
}

pub struct Tile<'a> {
    pub kind: icon::Kind,
    pub name: &'a str,
    pub picture: Option<(TextureId, Vec2)>,
    pub chosen: bool,
    pub changed: bool,
}
impl Tile<'_> {
    pub fn show(self, ui: &mut Ui, width: f32) -> Response {
        self.show_with(ui, width, |_, _| false)
    }
    pub fn show_with(
        self,
        ui: &mut Ui,
        width: f32,
        own: impl FnOnce(&Ui, Rect) -> bool,
    ) -> Response {
        let (rect, response) =
            ui.allocate_exact_size(vec2(width, width + space::LINE), Sense::click_and_drag());
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let (back, edge) = match () {
            () if self.chosen => (color::CHOSEN, color::ACCENT),
            () if response.hovered() => (color::HOVER, color::HOVER),
            () => (color::INPUT, color::INPUT),
        };
        let stroke = Stroke::new(1., edge);
        ui.painter()
            .rect(rect, space::ROUND, back, stroke, StrokeKind::Inside);
        let place = Rect::from_min_size(rect.min, Vec2::splat(width)).shrink(space::SMALL);
        if own(ui, place) {
            let corner = place.left_top() + Vec2::splat(4.);
            sign(ui, corner, self.kind.icon(), size::BODY, color::MUTED);
        } else if let Some((texture, size)) = self.picture {
            let scale = (place.width() / size.x)
                .min(place.height() / size.y)
                .min(2.);
            let at = Rect::from_center_size(place.center(), size * scale);
            let uv = Rect::from_min_max(Pos2::ZERO, pos2(1., 1.));
            ui.painter().image(texture, at, uv, Color32::WHITE);
            let corner = place.left_top() + Vec2::splat(4.);
            sign(ui, corner, self.kind.icon(), size::BODY, color::MUTED);
        } else {
            let large = width * 0.36;
            sign(ui, place.center(), self.kind.icon(), large, color::FAINT);
        }
        let font = if self.changed {
            heavy(size::BODY)
        } else {
            body()
        };
        let room = width - space::SMALL;
        let name = squeezed(ui, self.name, &font, room);
        let name = line(ui, &name, font, color::TEXT, room);
        let middle = rect.bottom() - space::LINE * 0.5 - 2.;
        let at = rect.center().x - name.size().x * 0.5;
        let at = pos2(at.round(), (middle - name.size().y * 0.5).round());
        ui.painter().galley(at, name, color::TEXT);
        if self.changed {
            mark(ui, rect);
        }
        ring(ui, rect, &response);
        let able = ui.is_enabled();
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::SelectableLabel, able, self.chosen, self.name)
        });
        tip(response, self.name, "", self.kind.name())
    }
}

pub fn reference(ui: &mut Ui, kind: icon::Kind, name: Option<&str>) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), space::ROW - 2.), Sense::click());
    let line_ink = if response.hovered() {
        color::MUTED
    } else {
        color::INPUT
    };
    ui.painter().rect(
        rect,
        space::ROUND,
        color::INPUT,
        Stroke::new(1., line_ink),
        StrokeKind::Inside,
    );
    let middle = rect.center().y;
    sign(
        ui,
        pos2(rect.left() + 12., middle),
        kind.icon(),
        size::ICON,
        color::MUTED,
    );
    let empty = format!("No {}", kind.name().to_lowercase());
    let ink = if name.is_some() {
        color::TEXT
    } else {
        color::FAINT
    };
    let width = rect.width() - 40.;
    let start = pos2(rect.left() + 24., middle);
    put(ui, start, name.unwrap_or(&empty), body(), ink, width);
    sign(
        ui,
        pos2(rect.right() - 10., middle),
        icon::OPENED,
        10.,
        color::MUTED,
    );
    ring(ui, rect, &response);
    response
}

pub fn tab(
    ui: &mut Ui,
    kind: icon::Kind,
    name: &str,
    active: bool,
    unsaved: bool,
) -> (Response, bool) {
    let text = line(ui, name, body(), color::TEXT, 180.);
    let size = vec2(text.size().x + 60., space::HEAD);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let back = match () {
        () if active => color::PANEL,
        () if response.hovered() => color::HOVER,
        () => Color32::TRANSPARENT,
    };
    let round = CornerRadius {
        nw: space::ROUND,
        ne: space::ROUND,
        sw: 0,
        se: 0,
    };
    ui.painter().rect_filled(rect, round, back);
    if active {
        let top = Rect::from_min_size(rect.min, vec2(rect.width(), 2.));
        ui.painter().rect_filled(top, round, color::ACCENT);
    }
    let middle = rect.center().y;
    let ink = if active { color::TEXT } else { color::MUTED };
    sign(
        ui,
        pos2(rect.left() + 16., middle),
        kind.icon(),
        size::ICON,
        ink,
    );
    let at = pos2(rect.left() + 28., (middle - text.size().y * 0.5).round());
    ui.painter().galley_with_override_text_color(at, text, ink);
    let spot = Rect::from_center_size(pos2(rect.right() - 15., middle), Vec2::splat(18.));
    let cross = ui.interact(spot, response.id.with("close"), Sense::click());
    if cross.hovered() {
        ui.painter().rect_filled(spot, space::ROUND, color::RAISED);
    }
    if cross.hovered() || !unsaved && (active || response.hovered()) {
        sign(ui, spot.center(), icon::CLOSE, 11., ink);
    } else if unsaved {
        ui.painter()
            .circle_filled(spot.center(), 3.5, color::CHANGED);
    }
    let shut = cross.clicked() || response.middle_clicked();
    let hint = if unsaved { "Not saved yet" } else { "" };
    let response = tip(response, name, "", hint);
    (response, shut)
}

pub fn empty(ui: &mut Ui, icon: &str, title: &str, help: &str, action: &str) -> bool {
    alone(ui, icon, color::FAINT, title, help, |ui| {
        !action.is_empty() && button(ui, "", action).clicked()
    })
}

pub fn error(ui: &mut Ui, title: &str, why: &str, action: &str, detail: &str) -> bool {
    alone(ui, icon::ERROR, color::ERROR, title, why, |ui| {
        let again = !action.is_empty() && button(ui, "", action).clicked();
        if !detail.is_empty() {
            ui.add_space(space::SMALL);
            let id = ui.id().with(("details", title));
            let mut open = ui.data(|d| d.get_temp(id).unwrap_or(false));
            let word = if open { "Hide details" } else { "Details" };
            open ^= ui.link(quiet(word)).clicked();
            ui.data_mut(|d| d.insert_temp(id, open));
            if open {
                let text = RichText::new(detail).monospace().size(size::SMALL);
                ui.add(Label::new(text).selectable(true));
            }
        }
        again
    })
}

pub fn loading(ui: &mut Ui, title: &str, share: Option<f32>) {
    alone(ui, "", color::MUTED, title, "", |ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(180., 4.), Sense::hover());
        ui.painter().rect_filled(rect, 2, color::INPUT);
        let time = ui.input(|i| i.time) as f32;
        let (from, to) = match share {
            Some(share) => (0., share.clamp(0., 1.)),
            None => {
                ui.ctx().request_repaint();
                let t = (time * 0.8).fract() * 1.3 - 0.3;
                (t.max(0.), (t + 0.3).min(1.))
            }
        };
        let bar = Rect::from_x_y_ranges(
            lerp(rect.x_range(), from)..=lerp(rect.x_range(), to),
            rect.y_range(),
        );
        ui.painter().rect_filled(bar, 2, color::ACCENT);
    });
}

fn lerp(range: Rangef, t: f32) -> f32 {
    range.min + (range.max - range.min) * t
}

fn alone<R>(
    ui: &mut Ui,
    icon: &str,
    ink: Color32,
    title: &str,
    help: &str,
    more: impl FnOnce(&mut Ui) -> R,
) -> R {
    let height = ui.available_height();
    ui.vertical_centered(|ui| {
        ui.set_max_width(300_f32.min(ui.available_width() - space::MEDIUM));
        ui.add_space((height * 0.36 - 40.).max(space::LARGE));
        if !icon.is_empty() {
            ui.label(RichText::new(icon).size(30.).color(ink));
        }
        ui.label(RichText::new(title).family(strong()));
        if !help.is_empty() {
            ui.label(RichText::new(help).color(color::MUTED));
        }
        ui.add_space(space::SMALL);
        more(ui)
    })
    .inner
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Done,
    Note,
    Warning,
    Error,
}
pub fn message(ui: &mut Ui, tone: Tone, text: &str, action: &str) -> (bool, bool) {
    let (icon, ink) = match tone {
        Tone::Done => (icon::DONE, color::LIVE),
        Tone::Note => (icon::INFO, color::CHANGED),
        Tone::Warning => (icon::WARNING, color::WARNING),
        Tone::Error => (icon::ERROR, color::ERROR),
    };
    Frame::NONE
        .fill(color::RAISED)
        .stroke(Stroke::new(1., color::LINE))
        .corner_radius(6)
        .inner_margin(Margin::symmetric(10, 6))
        .shadow(Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: Color32::from_black_alpha(90),
        })
        .show(ui, |ui| {
            let row = vec2(ui.available_width(), space::ROW);
            let layout = Layout::left_to_right(Align::Center);
            ui.allocate_ui_with_layout(row, layout, |ui| {
                ui.spacing_mut().item_spacing.x = space::SMALL;
                ui.label(RichText::new(icon).size(size::ICON).color(ink));
                let end = line(ui, action, body(), ink, f32::INFINITY).size().x;
                let end = end + size::ICON + 4. * space::SMALL;
                let look = TextFormat::simple(body(), ui.visuals().text_color());
                let mut job = LayoutJob::single_section(text.to_owned(), look);
                job.wrap.max_width = (ui.available_width() - end).max(80.);
                job.wrap.max_rows = 4;
                let words = ui.painter().layout_job(job);
                let cut = words.elided;
                let words = ui.label(words);
                if cut {
                    words.on_hover_text(text);
                }
                let acted = !action.is_empty()
                    && ui
                        .link(RichText::new(action).color(color::ACCENT))
                        .clicked();
                let shut = ui
                    .add(Button::new(quiet(icon::CLOSE)).frame(false))
                    .clicked();
                (acted, shut)
            })
            .inner
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_frame(ctx: &Context, events: Vec<Event>, show_field: bool, text: &mut String) -> Rect {
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400., 300.))),
            events,
            ..Default::default()
        };
        raw.time = Some(ctx.input(|i| i.time) + 0.016);
        let mut rect = Rect::NOTHING;
        let mut out = ctx.run_ui(raw, |ui| {
            drag_ends_typing(ui.ctx());
            if show_field {
                rect = ui.add(TextEdit::singleline(text)).rect;
            }
        });
        out.textures_delta.clear();
        rect
    }

    #[test]
    fn drag_ends_typing_surrenders_outside_and_scrolled_out_focus() {
        let ctx = Context::default();
        let mut text = String::from("hello");
        let rect = run_frame(&ctx, vec![], true, &mut text);
        let inside = rect.center();
        let outside = pos2(rect.center().x, rect.bottom() + 80.);

        run_frame(
            &ctx,
            vec![
                Event::PointerMoved(inside),
                Event::PointerButton {
                    pos: inside,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
                Event::PointerButton {
                    pos: inside,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::NONE,
                },
            ],
            true,
            &mut text,
        );
        assert!(ctx.text_edit_focused());

        run_frame(
            &ctx,
            vec![
                Event::PointerMoved(inside),
                Event::PointerButton {
                    pos: inside,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            true,
            &mut text,
        );
        run_frame(
            &ctx,
            vec![Event::PointerMoved(inside + vec2(12., 0.))],
            true,
            &mut text,
        );
        assert!(
            ctx.text_edit_focused(),
            "drag inside TextEdit must keep focus"
        );
        run_frame(
            &ctx,
            vec![Event::PointerButton {
                pos: inside + vec2(12., 0.),
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            true,
            &mut text,
        );

        run_frame(
            &ctx,
            vec![
                Event::PointerMoved(outside),
                Event::PointerButton {
                    pos: outside,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            true,
            &mut text,
        );
        run_frame(
            &ctx,
            vec![Event::PointerMoved(outside + vec2(20., 0.))],
            true,
            &mut text,
        );
        assert!(
            !ctx.text_edit_focused(),
            "drag outside TextEdit must surrender focus"
        );
        run_frame(
            &ctx,
            vec![Event::PointerButton {
                pos: outside + vec2(20., 0.),
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            true,
            &mut text,
        );

        let ghost = Id::new("scrolled_out_field");
        ctx.memory_mut(|m| m.request_focus(ghost));
        assert_eq!(ctx.memory(Memory::focused), Some(ghost));
        run_frame(
            &ctx,
            vec![
                Event::PointerMoved(outside),
                Event::PointerButton {
                    pos: outside,
                    button: PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            false,
            &mut text,
        );
        run_frame(
            &ctx,
            vec![Event::PointerMoved(outside + vec2(20., 0.))],
            false,
            &mut text,
        );
        assert_eq!(
            ctx.memory(Memory::focused),
            None,
            "drag while focused widget has no response rect must surrender focus"
        );
    }
}
