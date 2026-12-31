use super::*;
use bulanci_core::arena::interactions::Animation;

impl Editor {
    pub(super) fn group_rows(&self, rows: &mut Vec<Row>, id: Id) {
        let clip = &self.doc.full.interactions.animations[id.1];
        if clip.on_break
            || clip.trigger.is_some()
            || !clip.pauses_ms.is_empty()
            || clip.frames.len() < 2
        {
            return;
        }
        let groups = &clip.variants;
        let key = self.logic.key % clip.frames.len();
        rows.push(Row::title("Idle variants"));
        if !groups.is_empty() {
            let at = groups.partition_point(|&v| usize::from(v) <= key);
            rows.push(row(
                "Variant",
                format!("{at} / {}", groups.len()),
                Control::Variant,
            ));
            rows.push(button("Order", "Sequential", Press::Ordered));
            rows.push(button("Shuffle", "Next loop", Press::NextLoop));
        }
        let split = key > 0 && groups.contains(&(key as u16));
        rows.push(button(
            "Group",
            if split { "Join previous" } else { "Split here" },
            Press::Group,
        ));
    }

    pub(super) fn select_variant(&mut self, id: Id, by: i32) -> Result<()> {
        let clip = &self.doc.full.interactions.animations[id.1];
        let key = self.logic.key % clip.frames.len();
        let groups = &clip.variants;
        let i = groups
            .partition_point(|&v| usize::from(v) <= key)
            .saturating_sub(1);
        self.logic.key = usize::from(step(groups, &groups[i], by)?);
        self.seek_actor(id.1);
        Ok(())
    }

    pub(super) fn change_groups(&mut self, id: Id, action: Press) -> Result<()> {
        let clip = &self.doc.full.interactions.animations[id.1];
        let mut groups = clip.variants.clone();
        let key = (self.logic.key % clip.frames.len()) as u16;
        match action {
            Press::NextLoop => {
                let ms = u64::from(clip.duration());
                let hz = u64::from(bulanci_core::arena::HZ);
                let loop_id = self.timeline as u64 * 1000 / hz / ms;
                self.timeline = ((loop_id + 1) * ms * hz).div_ceil(1000) as f64;
                self.logic.preview = true;
                self.running = false;
                self.sync_actor();
                return Ok(());
            }
            Press::Ordered => groups.clear(),
            Press::Group => {
                ensure!(key > 0, "Select a later frame to split the sequence");
                if groups.is_empty() {
                    groups.push(0);
                }
                match groups.binary_search(&key) {
                    Ok(i) => {
                        groups.remove(i);
                        if groups.len() == 1 {
                            groups.clear();
                        }
                    }
                    Err(i) => {
                        ensure!(
                            groups.len() < Animation::MAX_VARIANTS,
                            "Join two variants first"
                        );
                        groups.insert(i, key);
                    }
                }
            }
            _ => anyhow::bail!("Select a group action"),
        }
        self.doc.edit("Idle variants", |src, _| {
            id.0.items(src)?[id.1]["variants"] = json!(groups);
            Ok(())
        })?;
        self.seek_actor(id.1);
        Ok(())
    }

    pub(super) fn splice_frame(&mut self, id: Id, insert: bool) -> Result<()> {
        let map = &self.doc.full;
        let clip = &map.interactions.animations[id.1];
        let count = clip.frames.len();
        let at = self.logic.key % count;
        let pose = at < clip.stages.len();
        ensure!(
            insert || pose || count > clip.stages.len() + 1,
            "Keep one frame for the animation"
        );
        let span = clip.frames[at].end_ms - at.checked_sub(1).map_or(0, |i| clip.frames[i].end_ms);
        let mut stages = clip.stages.clone();
        if pose {
            if insert {
                let prev = stages[at];
                let owner = usize::from(clip.part.context("Bind a breakable first")?);
                let end = stages
                    .get(at + 1)
                    .copied()
                    .unwrap_or_else(|| map.parts[owner].hit_points(map));
                ensure!(end - prev > 1, "Leave room between damage thresholds first");
                stages.insert(at + 1, prev + (end - prev) / 2);
            } else {
                stages.remove(at);
                if let Some(first) = stages.first_mut() {
                    *first = 0;
                }
            }
        }
        let selected = if insert { at + 1 } else { at.min(count - 2) };
        self.doc
            .edit(if insert { "Add frame" } else { "Cut frame" }, |src, _| {
                let actor = &mut id.0.items(src)?[id.1];
                let frames = actor["frames"].as_array_mut().context("Missing frames")?;
                if insert {
                    frames.insert(at + 1, frames[at].clone());
                } else {
                    frames.remove(at);
                }
                for frame in &mut frames[at + usize::from(insert)..] {
                    let time = if frame.is_array() {
                        &mut frame[0]
                    } else {
                        &mut frame["end_ms"]
                    };
                    let old = index(time).context("Missing frame time")?;
                    *time = json!(if insert {
                        old + span as usize
                    } else {
                        old - span as usize
                    });
                }
                let n = frames.len();
                let shift = |idx: &mut Value| {
                    if let Some(i) = index(idx).filter(|&i| i > at) {
                        *idx = json!(if insert { i + 1 } else { i - 1 });
                    }
                };
                if let Some(groups) = actor.get_mut("variants").and_then(Value::as_array_mut) {
                    for start in groups.iter_mut() {
                        shift(start);
                    }
                    groups.retain(|v| index(v).is_some_and(|i| i < n));
                    groups.dedup();
                    if groups.len() < 2 {
                        groups.clear();
                    }
                }
                if let Some(markers) = actor
                    .pointer_mut("/cues/markers")
                    .and_then(Value::as_array_mut)
                {
                    markers.retain_mut(|m| {
                        if !insert && index(&m[0]) == Some(at) {
                            return false;
                        }
                        shift(&mut m[0]);
                        true
                    });
                }
                if actor["stages"].is_array() {
                    actor["stages"] = json!(stages);
                }
                Ok(())
            })?;
        self.logic.key = selected;
        if !self.doc.sliced {
            self.seek_actor(id.1);
        }
        Ok(())
    }
}
