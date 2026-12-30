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

/// A character of the map editor (`"npc"`), as far as the original engine's
/// opponents (`InsertOpponent`) and vampires (`InsertVampires`) can play it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Character {
    /// `"zombik"` is the zombie preset: the vampires of "Exitus".
    #[serde(default, rename = "vzhled")]
    pub look: Option<String>,
    #[serde(default, rename = "barva")]
    pub color: Option<[i32; 3]>,
    /// Multiple of the player's pace.
    #[serde(default = "pace", rename = "rychlost")]
    pub pace: f64,
    #[serde(default, rename = "zbran")]
    pub weapon: Option<String>,
    /// How many at the start of the match.
    #[serde(default = "one", rename = "pocet")]
    pub count: i32,
    /// Uses the teleports of the map.
    #[serde(default = "entry", rename = "teleporty")]
    pub teleports: bool,
}

fn pace() -> f64 {
    0.6
}

fn one() -> i32 {
    1
}

impl Character {
    fn is_zombie(&self) -> bool {
        self.look.as_deref() == Some("zombik")
    }

    /// The nearest of the eight colours of the original (client
    /// `player_color`), or -1 for a random one.
    fn color_index(&self) -> i32 {
        const COLORS: [u32; 8] = [
            0x088d00, 0xcf5757, 0x9c7157, 0xd73308, 0xb3a900, 0xbb64bb, 0x7b7bc0, 0x5f5f5f,
        ];
        let Some([r, g, b]) = self.color else {
            return -1;
        };
        let distance = |rgb: u32| {
            let [_, cr, cg, cb] = rgb.to_be_bytes();
            (r - cr as i32).pow(2) + (g - cg as i32).pow(2) + (b - cb as i32).pow(2)
        };
        (0..8).min_by_key(|&i| distance(COLORS[i])).unwrap() as i32
    }

    /// Index into `Weapon::ALL`, or -1 for a random one.
    fn weapon_index(&self) -> i32 {
        match self.weapon.as_deref() {
            Some("revolver") => 0,
            Some("brokovnice") => 1,
            Some("kulomet") => 4,
            Some("raketomet") => 5,
            _ => -1,
        }
    }
}

#[derive(Deserialize)]
struct CharacterFields {
    #[serde(default)]
    npc: Vec<serde_json::Value>,
}

/// The characters of a map; malformed ones are skipped.
pub fn characters(json: &str) -> Vec<Character> {
    let Ok(fields) = serde_json::from_str::<CharacterFields>(json) else {
        return Vec::new();
    };
    fields
        .npc
        .into_iter()
        .filter_map(|value| serde_json::from_value::<Character>(value).ok())
        .filter(|c| c.pace.is_finite() && c.count > 0)
        .take(64)
        .collect()
}

/// The engine has four opponent slots (`InsertOpponent`).
const OPPONENT_SLOTS: i32 = 4;

/// Luau inserting the characters after the players, like "Exitus" inserts its
/// vampires: the zombie preset inserts the vampires once, any other character
/// becomes `count` opponents with its colour, weapon and pace (40–200 % of the
/// player), each with one hit, while opponent slots last.
fn character_calls(characters: &[Character]) -> Vec<String> {
    let mut calls = Vec::new();
    let mut vampires = false;
    let mut opponents = 0;
    for c in characters {
        if c.is_zombie() {
            if !vampires {
                vampires = true;
                calls.push("engine.insert_vampires()".to_owned());
            }
            continue;
        }
        let speed = (c.pace * 100.0).round().clamp(40.0, 200.0) as i32;
        for _ in 0..c.count.min(OPPONENT_SLOTS - opponents) {
            opponents += 1;
            calls.push(format!(
                "engine.insert_opponent({}, 1, {speed}, {})",
                c.color_index(),
                c.weapon_index()
            ));
        }
    }
    calls
}

/// First trace-area id of the editor's teleports, far above the ids of any
/// level script (the retail levels number their areas from 0).
pub const FIRST_PORTAL_ZONE: i32 = 0x4F58_0000;
/// Landing spot inside a destination teleport, from its top left corner, as in
/// the stock level "V zajetí 8-bitu" (`LANDING_INSET`).
pub const LANDING_INSET: i32 = 10;

/// Luau appended to the translated level script, so the characters and
/// teleports of the map editor work. The teleports work through the level's own trace areas and `teleport_player_to`,
/// exactly like the portals of "V zajetí 8-bitu": a Bulánek is sent when his
/// whole body is in the square (also invisible), lands 10 px from the top left
/// corner of the destination, and only if it is free; the destinations are
/// tried in random order. With two destinations the order is drawn as in the
/// stock level (`rand(0, 10) >= 5` swaps them).
pub fn script(json: &str) -> Option<String> {
    use std::fmt::Write;
    let portals = portals(json);
    let characters = characters(json);
    let calls = character_calls(&characters);
    let teleporting = portals.iter().any(|p| p.entry && p.target.is_some());
    if !teleporting && calls.is_empty() {
        return None;
    }
    let mut out = String::from(
        "\n-- Extended Bulánci: characters and teleports from the map editor\ndo\n    local portals = {\n",
    );
    for p in portals.iter().filter(|_| teleporting) {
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
    // Opponents and vampires step on the squares only when a character of the
    // map is meant to use them (the stock portals leave them out).
    let flags = 2
        + 4
        + if characters.iter().any(|c| c.teleports) {
            8
        } else {
            0
        };
    let inserts: String = calls
        .iter()
        .map(|call| format!("        {call}\n"))
        .collect();
    let _ = write!(
        out,
        r#"    }}
    local FIRST_ZONE, LANDING_INSET, ZONE_FLAGS = {FIRST_PORTAL_ZONE}, {LANDING_INSET}, {flags}
    local REQUIRE_FREE_EXIT = 0
    local initialize, enterZone = Initialize, EnterZone

    function Initialize(...)
        local result = initialize(...)
{inserts}        if engine.is_server() ~= 0 then
            for index, zone in ipairs(portals) do
                if #zone.exits > 0 then
                    engine.define_trace_area(FIRST_ZONE + index - 1, zone.left, zone.top,
                        zone.right, zone.bottom, ZONE_FLAGS)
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
        assert_eq!(super::script(r#"{"teleporty":[],"npc":[]}"#), None);
    }

    #[test]
    fn characters_become_opponents_and_vampires() {
        let json = r#"{"npc":[
            {"id":1,"jmeno":"Pepa","barva":[214,130,70],"rychlost":0.6,"zbran":"raketomet","pocet":3},
            {"id":2,"vzhled":"zombik","pocet":1},
            {"id":3,"vzhled":"zombik"},
            {"id":4,"barva":[10,140,0],"zbran":"kulomet","rychlost":3,"pocet":2,"teleporty":false},
            {"id":5,"pocet":0},
            {"id":6,"rychlost":"fast"}
        ]}"#;
        let characters = characters(json);
        assert_eq!(characters.len(), 4);
        assert_eq!(
            characters[0].color_index(),
            1,
            "orange is nearest to 0xcf5757"
        );
        assert_eq!(characters[3].color_index(), 0);
        assert_eq!(
            character_calls(&characters),
            [
                "engine.insert_opponent(1, 1, 60, 5)",
                "engine.insert_opponent(1, 1, 60, 5)",
                "engine.insert_opponent(1, 1, 60, 5)",
                "engine.insert_vampires()",
                "engine.insert_opponent(0, 1, 200, 4)",
            ],
            "four opponent slots, one set of vampires"
        );
        let script = script(json).unwrap();
        assert!(script.contains("ZONE_FLAGS = 1331167232, 10, 14"));
    }

    #[test]
    fn ignores_other_data() {
        assert_eq!(decode(b"OBX2\x02\0\0\0{}"), None);
        assert_eq!(decode(&resource("[1, 2]")), None);
        assert_eq!(
            decode(b"OBX1\xff\0\0\0{}"),
            None,
            "length beyond the resource"
        );
        let json = decode(&resource(r#"{"npc":[]}"#)).unwrap();
        assert_eq!(world(&json), None);
        let json = decode(&resource(r#"{"svet":{"w":0,"h":10}}"#)).unwrap();
        assert_eq!(world(&json), None);
    }
}
