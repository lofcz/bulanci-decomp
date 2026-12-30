use super::movie::MovieView;
use super::render::{Painter, STATIC_TEXT};
use super::Menus;
use crate::gfx::Color;
use mlua::{AnyUserData, Function, Lua, Result, UserData};
use std::cell::RefCell;
use std::rc::Rc;

const PAGE_X: i32 = 231;
const PAGE_Y: i32 = 36;

const PAGES: [&str; 3] = [
    include_str!("../../../assets/levels/res_0000065843_2050_HistoryScript.lua"),
    include_str!("../../../assets/levels/res_0000065844_2050_HistoryScript.lua"),
    include_str!("../../../assets/levels/res_0000065845_2050_HistoryScript.lua"),
];

pub(super) enum Item {
    Text {
        x: i32,
        y: i32,
        text: String,
        spacing: i32,
        font: u32,
        color: Option<u32>,
    },
    Movie(MovieView),
}

impl UserData for Item {}

pub(super) fn load() -> Result<Vec<Vec<Item>>> {
    let lua = Lua::new();
    let engine = lua.create_table()?;
    engine.set(
        "create_label",
        lua.create_function(
            |_, (x, y, text, spacing, font): (i32, i32, String, i32, u32)| {
                Ok(Item::Text {
                    x: PAGE_X + x,
                    y: PAGE_Y + y,
                    text,
                    spacing,
                    font,
                    color: None,
                })
            },
        )?,
    )?;
    engine.set(
        "set_text_colors",
        lua.create_function(|_, (item, count, colors): (AnyUserData, usize, Vec<u32>)| {
            if let Item::Text { color, .. } = &mut *item.borrow_mut::<Item>()? {
                *color = colors.iter().take(count).nth(1).copied();
            }
            Ok(item)
        })?,
    )?;
    engine.set(
        "create_movie_view",
        lua.create_function(
            |_, (x, y, fallback, poster, movie): (i32, i32, u32, u32, u32)| {
                Ok(Item::Movie(MovieView {
                    x: PAGE_X + x,
                    y: PAGE_Y + y,
                    fallback,
                    poster,
                    movie,
                }))
            },
        )?,
    )?;
    let children = Rc::new(RefCell::new(Vec::new()));
    let output = children.clone();
    engine.set(
        "add_child",
        lua.create_function(move |_, child: AnyUserData| {
            output.borrow_mut().push(child.take::<Item>()?);
            Ok(())
        })?,
    )?;
    lua.register_module("@engine", engine)?;
    let mut pages = Vec::new();
    for source in PAGES {
        lua.load(source).exec()?;
        lua.globals().get::<Function>("BuildPage")?.call::<()>(1)?;
        pages.push(children.take());
    }
    Ok(pages)
}

impl Menus {
    pub(super) fn paint_history(&self, p: &mut Painter) {
        let index = self.settings.history_page;
        for item in &self.history[index] {
            match item {
                Item::Text {
                    x,
                    y,
                    text,
                    spacing,
                    font,
                    color,
                } => {
                    let size = if *font == 0x100ae { 16 } else { 14 };
                    let face = p.fonts.pick(size);
                    let color = color.map_or(STATIC_TEXT, |value| {
                        let [_, r, g, b] = value.to_be_bytes();
                        Color::new(r, g, b, STATIC_TEXT.a)
                    });
                    for (line, text) in text.lines().enumerate() {
                        face.draw_cell_top(
                            p.canvas,
                            text,
                            *x as f32,
                            (y + line as i32 * face.line_height as i32) as f32,
                            color,
                            *spacing,
                        );
                    }
                }
                Item::Movie(view) => {
                    if let Some(texture) = p
                        .retail
                        .and_then(|assets| view.image(assets, self.movie.as_ref()))
                    {
                        p.image(&texture, view.x, view.y, 255);
                    }
                }
            }
        }
    }
}
