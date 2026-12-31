use super::*;
use bulanci_core::arena::interactions::{cues, Cues};

pub(in super::super) enum Sound {
    Bank,
    Hit,
    Broken,
    Shot,
    Marker(Option<usize>),
    Seek,
}

fn sample(rows: &mut Vec<Row>, bank: u32, label: &'static str, sound: Sound, id: Option<u16>) {
    let name = id.map_or_else(
        || "Off".to_owned(),
        |id| {
            cues::samples(bank)
                .find(|&(key, _)| key == id)
                .map_or_else(|| format!("#{id}"), |(_, label)| label.to_owned())
        },
    );
    rows.push(row(label, name, Control::Sound(sound)));
}

impl Editor {
    fn sounds(&self, id: Id) -> Option<&Cues> {
        let map = &self.doc.full.interactions;
        match id.0 {
            Kind::Pipe => map.pipes[id.1].cues.as_ref(),
            Kind::Actor => map.animations[id.1].cues.as_ref(),
            _ => None,
        }
    }

    pub(super) fn sound_rows(&self, rows: &mut Vec<Row>, id: Id) {
        let current = self.sounds(id);
        if current.is_none() && cues::banks().next().is_none() {
            return;
        }
        rows.push(Row::title("Sound effects"));
        let name = current.map_or_else(
            || "Off".to_owned(),
            |c| {
                cues::banks()
                    .find(|&(key, _)| key == c.bank)
                    .map_or_else(|| format!("#{}", c.bank), |(_, label)| label.to_owned())
            },
        );
        rows.push(row("Bank", name, Control::Sound(Sound::Bank)));
        let Some(c) = current else {
            return;
        };
        let path = format!("{}/{}/cues/centered", id.0.path(), id.1);
        rows.push(Row::toggle("Centered", c.centered, Field::Toggle(path)));
        if id.0 == Kind::Pipe {
            sample(rows, c.bank, "Intake", Sound::Hit, c.hit);
            sample(rows, c.bank, "Outlet FX", Sound::Shot, c.shot);
            return;
        }
        let clip = &self.doc.full.interactions.animations[id.1];
        if clip.part.is_some() {
            sample(rows, c.bank, "On hit", Sound::Hit, c.hit);
            sample(rows, c.bank, "Break FX", Sound::Broken, c.broken);
        }
        if clip.trigger.is_some() {
            sample(rows, c.bank, "On shot", Sound::Shot, c.shot);
        }
        let at = (self.logic.key % clip.frames.len()) as u16;
        if !c.markers.is_empty() {
            rows.push(row(
                "Seek cue",
                format!("{} marked", c.markers.len()),
                Control::Sound(Sound::Seek),
            ));
        }
        let mut found = false;
        for (i, &[frame, s]) in c.markers.iter().enumerate() {
            if frame == at {
                sample(rows, c.bank, "On frame", Sound::Marker(Some(i)), Some(s));
                found = true;
            }
        }
        if !found {
            sample(rows, c.bank, "On frame", Sound::Marker(None), None);
        }
    }
    pub(super) fn change_sound(&mut self, id: Id, field: Sound, by: i32) -> Result<()> {
        let current = self.sounds(id);
        let mut sounds = current.cloned().unwrap_or_default();
        let key = self.logic.key as u16;
        let next = |value: &Option<u16>| {
            let options = std::iter::once(None)
                .chain(cues::samples(sounds.bank).map(|(i, _)| Some(i)))
                .collect::<Vec<_>>();
            step(&options, value, by)
        };
        match field {
            Sound::Bank => {
                let choices = std::iter::once(None)
                    .chain(cues::banks().map(|(i, _)| Some(i)))
                    .collect::<Vec<_>>();
                sounds = Cues {
                    bank: step(&choices, &current.map(|c| c.bank), by)?.unwrap_or_default(),
                    ..Cues::default()
                };
            }
            Sound::Hit => sounds.hit = next(&sounds.hit)?,
            Sound::Shot => sounds.shot = next(&sounds.shot)?,
            Sound::Broken => sounds.broken = next(&sounds.broken)?,
            Sound::Marker(slot) => {
                let old = slot.map(|i| sounds.markers[i][1]);
                match (slot, next(&old)?) {
                    (Some(i), Some(s)) => sounds.markers[i][1] = s,
                    (None, Some(s)) => {
                        ensure!(sounds.markers.len() < 64, "Remove a marker first");
                        sounds.markers.push([key, s]);
                        sounds.markers.sort_by_key(|m| m[0]);
                    }
                    (Some(i), None) => {
                        sounds.markers.remove(i);
                    }
                    _ => anyhow::bail!("No samples in this bank"),
                }
            }
            Sound::Seek => {
                let mut keys = sounds.markers.iter().map(|m| m[0]).collect::<Vec<_>>();
                keys.sort_unstable();
                keys.dedup();
                let next = if by > 0 {
                    keys.partition_point(|&i| i <= key)
                } else {
                    keys.partition_point(|&i| i < key) + keys.len() - 1
                };
                self.logic.key = usize::from(keys[next % keys.len()]);
                self.seek_actor(id.1);
                return Ok(());
            }
        }
        self.doc.edit("Sound effects", |src, _| {
            id.0.items(src)?[id.1]["cues"] =
                serde_json::to_value((sounds.bank != 0).then_some(sounds))?;
            Ok(())
        })?;
        Ok(())
    }
}
