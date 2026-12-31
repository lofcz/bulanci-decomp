use super::document::{index, list, shift, Id, Kind};
use super::view::Vec3;
use anyhow::{ensure, Context, Result};
use bulanci_core::arena::{
    content,
    interactions::{vampire, Animation},
    map::Map,
};
use serde_json::{json, Value};

fn dimensions(path: &str) -> Option<[u32; 2]> {
    let image = content::read(path)?;
    if !image.starts_with(b"\x89PNG\r\n\x1a\n") {
        return None;
    }
    Some([
        u32::from_be_bytes(image.get(16..20)?.try_into().ok()?),
        u32::from_be_bytes(image.get(20..24)?.try_into().ok()?),
    ])
}

pub(super) fn vampire_atlas(path: &str) -> bool {
    dimensions(path) == Some(vampire::SIZE)
}

pub(super) fn actor_atlas(clip: &Animation) -> impl Fn(&str) -> bool {
    let [right, bottom] = clip.frames.iter().fold([0, 0], |[x, y], cel| {
        [
            x.max(u32::from(cel.left) + u32::from(clip.width)),
            y.max(u32::from(cel.top) + u32::from(clip.height)),
        ]
    });
    move |path| {
        dimensions(path).is_some_and(|[w, h]| {
            u64::from(w) * u64::from(h) <= 16_777_216 && right <= w && bottom <= h
        })
    }
}

pub(super) fn validate(map: &Map) -> Result<()> {
    map.interactions.validate(map)?;
    if let Some(nest) = &map.interactions.vampires {
        ensure!(
            vampire_atlas(&nest.texture),
            "Invalid vampire sheet {}",
            nest.texture
        );
    }
    for clip in &map.interactions.animations {
        ensure!(
            actor_atlas(clip)(&clip.texture),
            "Actor frames must fit {}",
            clip.texture
        );
    }
    Ok(())
}

const SENTRIES: &str = "/interactions/sentries";
const CLIPS: &str = "/interactions/animations";

pub(super) fn remove(src: &mut Value, id: Id) -> Result<()> {
    let update = |v: &mut Value| {
        let Some(i) = index(v) else { return true };
        if i > id.1 {
            *v = json!(i - 1);
        }
        i != id.1
    };
    match id.0 {
        Kind::Vampire => {
            let count = Kind::Vampire.list(src).len();
            let nest = &mut src["interactions"]["vampires"];
            if count == 0 {
                *nest = Value::Null;
            } else if index(&nest["limit"]).is_some_and(|n| n > count) {
                nest["limit"] = json!(count);
            }
        }
        Kind::Portal => {
            let portals = Kind::Portal.items(src)?;
            for p in portals.iter_mut() {
                p["exits"]
                    .as_array_mut()
                    .context("Missing portal exits")?
                    .retain_mut(update);
            }
            if portals.len() == 1 {
                portals.clear();
            }
        }
        Kind::Pipe => {
            for (i, p) in Kind::Pipe.items(src)?.iter_mut().enumerate() {
                if !update(&mut p["outlet"]) {
                    p["outlet"] = json!(i);
                }
            }
        }
        Kind::Sentry => {
            if let Some(clips) = src.pointer_mut(CLIPS).and_then(Value::as_array_mut) {
                clips.retain_mut(|a| a["trigger"].is_null() || update(&mut a["trigger"][0]));
            }
        }
        _ => {}
    }
    Ok(())
}

pub(super) fn move_item(kind: Kind, item: &mut Value, delta: Vec3) -> Result<()> {
    let move_point = |point: &mut Value| shift(point, delta, false);
    match kind {
        Kind::Zone | Kind::Pipe | Kind::Portal => {
            move_point(&mut item["min"]);
            move_point(&mut item["max"]);
            if kind == Kind::Portal {
                move_point(&mut item["landing"]);
            }
            if kind == Kind::Pipe {
                move_point(&mut item["exit"]);
            }
        }
        Kind::Sentry => {
            for lane in item["lanes"]
                .as_array_mut()
                .context("Missing guard lanes")?
            {
                for key in ["min", "max", "muzzle"] {
                    move_point(&mut lane[key]);
                }
            }
            if let Some(zones) = item.get_mut("exclusions").and_then(Value::as_array_mut) {
                for zone in zones {
                    move_point(&mut zone["min"]);
                    move_point(&mut zone["max"]);
                }
            }
        }
        Kind::Flow => {
            for p in item["path"].as_array_mut().context("Missing stream")? {
                move_point(p);
            }
        }
        Kind::Vampire | Kind::Mine => move_point(item),
        Kind::Actor => move_point(&mut item["anchor"]),
        _ => {}
    }
    Ok(())
}

pub(super) fn shift_part(level: &mut Value, part: usize, delta: Vec3) {
    if let Some(clips) = level.pointer_mut(CLIPS).and_then(Value::as_array_mut) {
        for clip in clips.iter_mut().filter(|v| index(&v["part"]) == Some(part)) {
            shift(&mut clip["anchor"], delta, false);
        }
    }
    let limit = [
        level["width"].as_i64().unwrap_or_default(),
        level["height"].as_i64().unwrap_or_default(),
        4096,
    ];
    if let Some(sentries) = level.pointer_mut(SENTRIES).and_then(Value::as_array_mut) {
        for sentry in sentries
            .iter_mut()
            .filter(|v| index(&v["body"]) == Some(part))
        {
            for name in ["lanes", "exclusions"] {
                let Some(zones) = sentry.get_mut(name).and_then(Value::as_array_mut) else {
                    continue;
                };
                for zone in zones {
                    if let Some(muzzle) = zone.get_mut("muzzle") {
                        shift(muzzle, delta, false);
                    }
                    for field in ["min", "max"] {
                        shift(&mut zone[field], delta, false);
                        for i in 0..3 {
                            let n = zone[field][i].as_i64().unwrap_or_default();
                            zone[field][i] = json!(n.clamp(0, limit[i]));
                        }
                    }
                }
            }
        }
    }
}

pub(super) fn duplicate_part(
    level: &mut Value,
    original: usize,
    new: usize,
    copy: impl Fn(usize) -> Option<usize>,
) {
    let mut triggers = vec![None; list(level, SENTRIES).len()];
    if let Some(sentries) = level.pointer_mut(SENTRIES).and_then(Value::as_array_mut) {
        for i in 0..sentries.len() {
            if index(&sentries[i]["body"]) != Some(original) {
                continue;
            }
            let mut clone = sentries[i].clone();
            clone["body"] = json!(new);
            if let Some(shield) = index(&clone["shield"]).and_then(&copy) {
                clone["shield"] = json!(shield);
            }
            triggers[i] = Some(sentries.len());
            sentries.push(clone);
        }
    }
    if let Some(clips) = level.pointer_mut(CLIPS).and_then(Value::as_array_mut) {
        for i in 0..clips.len() {
            if index(&clips[i]["part"]) != Some(original) {
                continue;
            }
            let mut clone = clips[i].clone();
            clone["part"] = json!(new);
            if let Some(trigger) = index(&clone["trigger"][0])
                .and_then(|i| triggers.get(i))
                .copied()
                .flatten()
            {
                clone["trigger"][0] = json!(trigger);
            }
            clips.push(clone);
        }
    }
}

pub(super) fn remap_parts(level: &mut Value, remap: impl Fn(&mut Value) -> bool) {
    let mut triggers = Vec::new();
    if let Some(sentries) = level.pointer_mut(SENTRIES).and_then(Value::as_array_mut) {
        let mut next = 0;
        sentries.retain_mut(|s| {
            if !remap(&mut s["body"]) {
                triggers.push(None);
                return false;
            }
            if let Some(shield) = s.get_mut("shield") {
                if !remap(shield) {
                    *shield = Value::Null;
                }
            }
            triggers.push(Some(next));
            next += 1;
            true
        });
    }
    if let Some(clips) = level.pointer_mut(CLIPS).and_then(Value::as_array_mut) {
        clips.retain_mut(|clip| {
            if let Some(part) = clip.get_mut("part") {
                if !remap(part) {
                    return false;
                }
            }
            if let Some(i) = index(&clip["trigger"][0]) {
                let Some(Some(id)) = triggers.get(i) else {
                    return false;
                };
                clip["trigger"][0] = json!(id);
            }
            true
        });
    }
}
