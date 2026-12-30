use super::movie::MovieView;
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
