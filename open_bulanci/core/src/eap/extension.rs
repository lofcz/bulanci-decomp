//! Extended Bulánci: the map editor's extension of the `.eap` format.
//!
//! The browser map editor of OpenBulánci stores what the level bytecode cannot
//! express in two extra resources, which the retail game skips:
//!
//! * class 9001: `"OBX1"`, a little-endian `u32` length and UTF-8 JSON, with the
//!   world size and spawn points of a large map (`"svet"`), placed characters
//!   (`"npc"`), teleports (`"teleporty"`, see [`script`]) and animated
//!   decorations (`"animace"`);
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

/// An extension resource with this JSON (without its class header).
pub fn encode(json: &str) -> Vec<u8> {
    let mut data = MAGIC.to_vec();
    data.extend((json.len() as u32).to_le_bytes());
    data.extend(json.as_bytes());
    data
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

/// A teleport from the map editor (`"teleporty"`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Portal {
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// `false`: only a destination, stepping on it sends nobody anywhere.
    #[serde(default = "entry", rename = "vstup")]
    pub entry: bool,
    #[serde(default, rename = "cil")]
    pub target: Option<Target>,
}

fn entry() -> bool {
    true
}

/// Where a teleport sends a Bulánek.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "druh")]
pub enum Target {
    /// A place, given as the point under the feet.
    #[serde(rename = "misto")]
    Place { x: i32, y: i32 },
    /// Another teleport.
    #[serde(rename = "teleport")]
    Portal { id: i32 },
    /// Any other teleport, at random.
    #[serde(rename = "nahodny")]
    Random,
    /// One of the listed teleports, at random.
    #[serde(rename = "jeden")]
    OneOf {
        #[serde(deserialize_with = "one_or_many")]
        id: Vec<i32>,
    },
}

fn one_or_many<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<i32>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Ids {
        One(i32),
        Many(Vec<i32>),
    }
    Ok(match Ids::deserialize(d)? {
        Ids::One(id) => vec![id],
        Ids::Many(ids) => ids,
    })
}

#[derive(Deserialize)]
struct PortalFields {
    #[serde(default, rename = "teleporty")]
    portals: Vec<serde_json::Value>,
}

/// The teleports of a map; malformed ones are skipped, as in the browser version.
pub fn portals(json: &str) -> Vec<Portal> {
    let Ok(fields) = serde_json::from_str::<PortalFields>(json) else {
        return Vec::new();
    };
    fields
        .portals
        .into_iter()
        .filter_map(|value| serde_json::from_value::<Portal>(value).ok())
        .filter(|p| p.w > 0 && p.h > 0 && p.x.abs() <= 16384 && p.y.abs() <= 16384)
        .filter(|p| p.w <= 16384 && p.h <= 16384)
        .take(1024)
        .collect()
}

/// First trace-area id of the editor's teleports, far above the ids of any
/// level script (the retail levels number their areas from 0).
pub const FIRST_PORTAL_ZONE: i32 = 0x4F58_0000;
/// Landing spot inside a destination teleport, from its top left corner, as in
/// the stock level "V zajetí 8-bitu" (`LANDING_INSET`).
pub const LANDING_INSET: i32 = 10;

/// Luau appended to the translated level script, so the teleports of the map
/// editor work through the level's own trace areas and `teleport_player_to`,
/// exactly like the portals of "V zajetí 8-bitu": a Bulánek is sent when his
/// whole body is in the square (also invisible), lands 10 px from the top left
/// corner of the destination, and only if it is free; the destinations are
/// tried in random order. With two destinations the order is drawn as in the
/// stock level (`rand(0, 10) >= 5` swaps them).
pub fn script(json: &str) -> Option<String> {
    use std::fmt::Write;
    let portals = portals(json);
    if !portals.iter().any(|p| p.entry && p.target.is_some()) {
        return None;
    }
    let mut out = String::from(
        "\n-- Extended Bulánci: teleports from the map editor\ndo\n    local portals = {\n",
    );
    for p in &portals {
        let place = |x: i32, y: i32| format!("{{place = {{{x}, {y}}}}}");
        let landings: Vec<String> = match &p.target {
            _ if !p.entry => Vec::new(),
            None => Vec::new(),
            Some(Target::Place { x, y }) => vec![place(*x, *y)],
            Some(target) => portals
                .iter()
                .enumerate()
                .filter(|(_, q)| q.id != p.id)
                .filter(|(_, q)| match target {
                    Target::Portal { id } => q.id == *id,
                    Target::OneOf { id } => id.contains(&q.id),
                    _ => true,
                })
                .map(|(i, _)| format!("{{portal = {}}}", i + 1))
                .collect(),
        };
        let _ = writeln!(
            out,
            "        {{left = {}, top = {}, right = {}, bottom = {}, exits = {{{}}}}},",
            p.x,
            p.y,
            p.x + p.w,
            p.y + p.h,
            landings.join(", ")
        );
    }
    let _ = write!(
        out,
        r#"    }}
    local FIRST_ZONE, LANDING_INSET = {FIRST_PORTAL_ZONE}, {LANDING_INSET}
    local INCLUDE_INVISIBLE, REQUIRE_CONTAINMENT = 2, 4
    local REQUIRE_FREE_EXIT = 0
    local initialize, enterZone = Initialize, EnterZone

    function Initialize(...)
        local result = initialize(...)
        if engine.is_server() ~= 0 then
            for index, zone in ipairs(portals) do
                if #zone.exits > 0 then
                    engine.define_trace_area(FIRST_ZONE + index - 1, zone.left, zone.top,
                        zone.right, zone.bottom, INCLUDE_INVISIBLE + REQUIRE_CONTAINMENT)
                end
            end
        end
        return result
    end

    local function land(actor, exit)
        local x, y
        if exit.portal then
            local portal = portals[exit.portal]
            x, y = portal.left + LANDING_INSET, portal.top + LANDING_INSET
        else
            -- a place is the point under the feet: the bottom middle of the body
            x = exit.place[1] - engine.get_tunable("player_w") // 2
            y = exit.place[2] - engine.get_tunable("player_h")
        end
        return engine.teleport_player_to(actor, x, y, REQUIRE_FREE_EXIT) == 1
    end

    function EnterZone(zoneId, actorSlot)
        local zone = portals[zoneId - FIRST_ZONE + 1]
        if zone == nil or #zone.exits == 0 then
            return enterZone(zoneId, actorSlot)
        end
        local order = table.clone(zone.exits)
        if #order == 2 then
            if engine.rand(0, 10) >= 5 then
                order[1], order[2] = order[2], order[1]
            end
        else
            for i = #order, 2, -1 do
                local j = engine.rand(1, i)
                order[i], order[j] = order[j], order[i]
            end
        end
        for _, exit in ipairs(order) do
            if land(actorSlot, exit) then
                break
            end
        end
        return 0
    end
end
"#
    );
    Some(out)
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
    fn reads_the_teleports_of_the_editor() {
        let json = r#"{"teleporty":[
            {"id":1,"x":30,"y":185,"w":75,"h":58,"vstup":true,"cil":{"druh":"nahodny"}},
            {"id":2,"x":442,"y":67,"w":73,"h":64,"cil":{"druh":"teleport","id":1}},
            {"id":3,"x":694,"y":377,"w":76,"h":63,"vstup":false},
            {"id":4,"x":0,"y":0,"w":10,"h":10,"cil":{"druh":"jeden","id":[1,3]}},
            {"id":5,"x":0,"y":0,"w":10,"h":10,"cil":{"druh":"misto","x":400,"y":300}},
            {"id":6,"x":0,"y":0,"w":0,"h":10},
            {"id":"bad"}
        ]}"#;
        let portals = portals(json);
        assert_eq!(portals.len(), 5);
        assert_eq!(portals[0].target, Some(Target::Random));
        assert_eq!(portals[1].target, Some(Target::Portal { id: 1 }));
        assert!(!portals[2].entry);
        assert_eq!(portals[3].target, Some(Target::OneOf { id: vec![1, 3] }));
        assert_eq!(portals[4].target, Some(Target::Place { x: 400, y: 300 }));
        let script = script(json).unwrap();
        assert!(script.contains("{left = 30, top = 185, right = 105, bottom = 243, exits = {{portal = 2}, {portal = 3}, {portal = 4}, {portal = 5}}},"));
        assert!(script.contains("exits = {{portal = 1}}},"));
        assert!(script.contains("{left = 694, top = 377, right = 770, bottom = 440, exits = {}},"));
        assert!(script.contains("exits = {{portal = 1}, {portal = 3}}},"));
        assert!(script.contains("exits = {{place = {400, 300}}}},"));
        assert_eq!(super::script(r#"{"teleporty":[]}"#), None);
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
