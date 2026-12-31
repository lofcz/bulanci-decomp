use super::format::Entries;
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

pub const VIEWS: usize = 8;
pub const MATERIAL_COLUMNS: usize = 5;
pub const MATERIAL_COUNT: usize = 20;
pub const MATERIAL_SIZE: usize = 256;

const DIRECTIONS: [&str; VIEWS] = [
    "east",
    "south_east",
    "south",
    "south_west",
    "west",
    "north_west",
    "north",
    "north_east",
];
const MOTIONS: [&str; 7] = ["idle", "walk_a", "walk_b", "dash", "rise", "tuck", "brace"];

pub type HandSockets = [[[f32; 2]; VIEWS]; MOTIONS.len()];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sheet {
    Actors,
    Jump,
    Gear,
    Weapons,
    Payload,
    Objectives,
}

impl Sheet {
    const ALL: [Self; 6] = [
        Self::Actors,
        Self::Jump,
        Self::Gear,
        Self::Weapons,
        Self::Payload,
        Self::Objectives,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Actors => "actors",
            Self::Jump => "jump",
            Self::Gear => "gear",
            Self::Weapons => "weapons",
            Self::Payload => "payload",
            Self::Objectives => "objectives",
        }
    }

    fn poses(self) -> &'static [&'static str] {
        match self {
            Self::Actors => &[
                "idle",
                "walk_a",
                "walk_b",
                "dash",
                "sniper",
                "explosive",
                "smoke",
                "flash",
            ],
            Self::Jump => &["rise", "tuck", "brace"],
            Self::Gear => &["sniper", "explosive", "smoke", "flash"],
            Self::Weapons => &[
                "pistol",
                "shotgun",
                "machine",
                "rocket",
                "mine",
                "detonator",
            ],
            Self::Payload => &["explosive", "smoke", "flash", "missile", "mine"],
            Self::Objectives => &[
                "flag",
                "flag_crest",
                "flag_trough",
                "supply",
                "dropped",
                "planted",
                "pedestal",
                "site",
                "planted_dim",
            ],
        }
    }
}

#[derive(Deserialize)]
struct Description {
    cell: u32,
    feet: [f32; 2],
    views: [String; VIEWS],
    #[serde(default = "motion_labels")]
    motions: [String; MOTIONS.len()],
    right_hand: HandSockets,
    left_hand: HandSockets,
    flag_socket: [f32; 2],
    #[serde(flatten)]
    fields: BTreeMap<String, serde_json::Value>,
}

fn motion_labels() -> [String; MOTIONS.len()] {
    MOTIONS.map(String::from)
}

pub struct Atlas {
    pub cell: u32,
    pub feet: [f32; 2],
    pub right_hand: HandSockets,
    pub left_hand: HandSockets,
    pub flag_socket: [f32; 2],
    columns: [u32; VIEWS],
    layouts: Vec<Layout>,
}

struct Layout {
    rows: u32,
    order: Vec<u32>,
}

fn indices(key: &str, names: &[String], required: &[&str]) -> Result<Vec<u32>> {
    let mut keys = BTreeSet::new();
    for name in names {
        ensure!(
            !name.trim().is_empty() && keys.insert(name),
            "invalid or duplicate {key} entry {name:?}"
        );
    }
    required
        .iter()
        .map(|name| {
            let index = names
                .iter()
                .position(|v| v == name)
                .with_context(|| format!("missing {key} entry {name}"))?;
            Ok(index as u32)
        })
        .collect()
}

fn dimensions(assets: &Entries, path: &str, expected: [u32; 2]) -> Result<()> {
    let data = assets
        .get(path)
        .with_context(|| format!("missing {path}"))?;
    let mut decoder = png::Decoder::new(data.as_ref());
    let info = decoder
        .read_header_info()
        .with_context(|| format!("invalid {path}"))?;
    let actual = [info.width, info.height];
    ensure!(
        actual == expected,
        "expected {expected:?} for {path}, got {actual:?}"
    );
    Ok(())
}

impl Atlas {
    pub fn size(&self, sheet: Sheet) -> [u32; 2] {
        [
            self.cell * VIEWS as u32,
            self.cell * self.layouts[sheet as usize].rows,
        ]
    }

    pub fn column(&self, heading: usize) -> u32 {
        self.columns[heading]
    }

    pub fn order(&self, sheet: Sheet) -> &[u32] {
        &self.layouts[sheet as usize].order
    }

    pub fn in_order(&self, sheet: Sheet) -> bool {
        let layout = &self.layouts[sheet as usize];
        self.columns.iter().copied().eq(0..VIEWS as u32)
            && layout.order.iter().copied().eq(0..layout.rows)
    }

    pub(super) fn load(assets: &Entries) -> Result<Self> {
        let bytes = assets
            .get("studio/atlas.json")
            .context("missing studio/atlas.json")?;
        let source: Description =
            serde_json::from_slice(bytes).context("invalid studio/atlas.json")?;
        let cell = source.cell;
        ensure!(
            (1..=super::art::MAX_EDGE / VIEWS as u32).contains(&cell),
            "invalid sprite cell size"
        );
        let heads = indices("views", &source.views, &DIRECTIONS)?;
        let columns = std::array::from_fn(|i| heads[i]);
        let poses = indices("motions", &source.motions, &MOTIONS)?;
        let hand = |sockets: HandSockets| {
            std::array::from_fn(|pose| {
                columns.map(|view| sockets[poses[pose] as usize][view as usize])
            })
        };
        let valid = |p: &[f32; 2]| p.iter().all(|v| (0.0..=cell as f32).contains(v));
        ensure!(
            valid(&source.feet)
                && source.feet[0] * 2. == cell as f32
                && valid(&source.flag_socket)
                && source
                    .right_hand
                    .iter()
                    .chain(&source.left_hand)
                    .flatten()
                    .all(valid),
            "studio sockets must lie inside a cell with a centered pivot"
        );
        let mut layouts = Vec::new();
        for sheet in Sheet::ALL {
            let name = sheet.name();
            let labels: Vec<String> = serde_json::from_value(
                source
                    .fields
                    .get(name)
                    .with_context(|| format!("missing {name} row names"))?
                    .clone(),
            )?;
            ensure!(
                labels.len() <= (super::art::MAX_EDGE / cell) as usize,
                "too many {name} rows"
            );
            let order = indices(name, &labels, sheet.poses())?;
            let rows = labels.len() as u32;
            for suffix in ["", "_normals", "_depth", "_regions"] {
                let path = format!("studio/{name}{suffix}.png");
                if suffix != "_regions" || assets.contains_key(&path) {
                    dimensions(assets, &path, [VIEWS as u32 * cell, rows * cell])?;
                }
            }
            layouts.push(Layout { rows, order });
        }
        let material_size = [
            (MATERIAL_COLUMNS * MATERIAL_SIZE) as u32,
            (MATERIAL_COUNT / MATERIAL_COLUMNS * MATERIAL_SIZE) as u32,
        ];
        for path in ["studio/materials.png", "studio/materials_normals.png"] {
            dimensions(assets, path, material_size)?;
        }
        Ok(Self {
            cell,
            columns,
            layouts,
            feet: source.feet,
            flag_socket: source.flag_socket,
            right_hand: hand(source.right_hand),
            left_hand: hand(source.left_hand),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::content::active;
    use serde_json::{json, Value};

    #[test]
    fn named_frames_and_sockets_follow_the_layout_of_the_candidate_pack() -> Result<()> {
        let current = active();
        let mut files = current.assets.clone();
        let path = "studio/atlas.json";
        let mut source: Value = serde_json::from_slice(&files[path])?;
        source["motions"] = json!(MOTIONS);
        for key in ["actors", "jump", "objectives", "views", "motions"] {
            source[key].as_array_mut().unwrap().reverse();
        }
        files.insert(path.into(), serde_json::to_vec(&source)?.into());
        let next = Atlas::load(&files)?;
        assert_eq!(next.column(0), 7);
        assert_eq!(next.order(Sheet::Actors)[0], 7);
        assert_eq!(next.order(Sheet::Jump)[0], 2);
        assert_eq!(next.order(Sheet::Objectives)[5], 3);
        assert_eq!(next.right_hand[0][0], current.atlas.right_hand[6][7]);
        assert_eq!(next.left_hand[6][7], current.atlas.left_hand[0][0]);
        source["actors"][0] = json!("idle");
        files.insert(path.into(), serde_json::to_vec(&source)?.into());
        assert!(Atlas::load(&files).is_err());
        Ok(())
    }

    #[test]
    fn each_companion_sheet_and_socket_must_fit_the_declared_grid() -> Result<()> {
        let baseline = &active().assets;
        for path in [
            "studio/jump_normals.png",
            "studio/gear_depth.png",
            "studio/payload_regions.png",
            "studio/materials_normals.png",
            "studio/objectives.png",
        ] {
            let mut files = baseline.clone();
            files.insert(path.into(), files["studio/actors.png"].clone());
            let err = Atlas::load(&files).err().unwrap();
            assert!(err.to_string().contains(path), "{err:#}");
        }
        let mut files = baseline.clone();
        let path = "studio/atlas.json";
        let mut source: Value = serde_json::from_slice(&files[path])?;
        source["right_hand"][2][3][0] = json!(-10);
        files.insert(path.into(), serde_json::to_vec(&source)?.into());
        assert!(Atlas::load(&files).is_err());
        Ok(())
    }
}
