//! Extended Bulánci: the map editor's extension of the `.eap` format.
//!
//! The browser map editor of OpenBulánci stores what the level bytecode cannot
//! express in two extra resources, which the retail game skips:
//!
//! * class 9001: `"OBX1"`, a little-endian `u32` length and UTF-8 JSON, with the
//!   world size and spawn points of a large map (`"svet"`), placed characters
//!   (`"npc"`), teleports (`"teleporty"`) and animated decorations (`"animace"`);
//! * class 9002 ([`super::image::LARGE_JPEG`]): the full background of a map larger
//!   than the screen. The ordinary 800 × 515 background holds a reduced preview
//!   of the whole world for the retail game.
//!
//! The length is stored because the editor's container reader used to return
//! the rest of the file with the last resource.

use serde::Deserialize;

/// Resource class of the extension JSON.
pub const EXTENSION_CLASS: u32 = 9001;
const MAGIC: &[u8; 4] = b"OBX1";
/// The largest world side, as for any image of the game.
const MAX_SIDE: i32 = 8192;

/// The JSON text of an extension resource (without its class header).
pub fn decode(data: &[u8]) -> Option<String> {
    let header = data.get(..8)?;
    if &header[..4] != MAGIC {
        return None;
    }
    let length = u32::from_le_bytes(header[4..8].try_into().ok()?) as usize;
    let json = data.get(8..8usize.checked_add(length)?)?;
    let text = std::str::from_utf8(json).ok()?;
    serde_json::from_str::<serde_json::Value>(text)
        .ok()?
        .is_object()
        .then(|| text.to_owned())
}

/// Size and spawn points of a large map.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct World {
    pub w: i32,
    pub h: i32,
    #[serde(default, rename = "spawny")]
    pub spawns: Vec<[i32; 2]>,
}

#[derive(Deserialize)]
struct Fields {
    #[serde(default, rename = "svet")]
    world: Option<World>,
}

/// The world of a large map, if the extension describes a valid one.
pub fn world(json: &str) -> Option<World> {
    let world = serde_json::from_str::<Fields>(json).ok()?.world?;
    ((1..=MAX_SIDE).contains(&world.w) && (1..=MAX_SIDE).contains(&world.h)).then_some(world)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resource(json: &str) -> Vec<u8> {
        let mut data = MAGIC.to_vec();
        data.extend((json.len() as u32).to_le_bytes());
        data.extend(json.as_bytes());
        data.extend(b"trailing bytes of the file");
        data
    }

    #[test]
    fn reads_the_world_of_a_large_map() {
        let json = decode(&resource(
            r#"{"verze":1,"svet":{"w":2400,"h":1545,"spawny":[[100,200],[300,400]]}}"#,
        ))
        .unwrap();
        assert_eq!(
            world(&json),
            Some(World {
                w: 2400,
                h: 1545,
                spawns: vec![[100, 200], [300, 400]],
            })
        );
    }

    #[test]
    fn ignores_other_data() {
        assert_eq!(decode(b"OBX2\x02\0\0\0{}"), None);
        assert_eq!(decode(&resource("[1, 2]")), None);
        assert_eq!(decode(b"OBX1\xff\0\0\0{}"), None, "length beyond the resource");
        let json = decode(&resource(r#"{"npc":[]}"#)).unwrap();
        assert_eq!(world(&json), None);
        let json = decode(&resource(r#"{"svet":{"w":0,"h":10}}"#)).unwrap();
        assert_eq!(world(&json), None);
    }
}
