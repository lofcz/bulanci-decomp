use super::document::{index, list, shift, Id, Kind};
use super::view::Vec3;
use anyhow::{Context, Result};
use serde_json::{json, Value};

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
            for (i, p) in portals.iter_mut().enumerate() {
                if list(p, "/exits").is_empty() {
                    p["exits"] = json!([if i == 0 { 1 } else { 0 }]);
                }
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
        }
        Kind::Flow => {
            for p in item["path"].as_array_mut().context("Missing stream")? {
                move_point(p);
            }
        }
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
            let Some(lanes) = sentry["lanes"].as_array_mut() else {
                continue;
            };
            for lane in lanes {
                shift(&mut lane["muzzle"], delta, false);
                for field in ["min", "max"] {
                    shift(&mut lane[field], delta, false);
                    for i in 0..3 {
                        let n = lane[field][i].as_i64().unwrap_or_default();
                        lane[field][i] = json!(n.clamp(0, limit[i]));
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
