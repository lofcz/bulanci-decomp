use super::document::{shift, Id, Kind};
use super::view::{dist, Pixel, Vec3};
use super::Editor;
use anyhow::{Context, Result};
use bulanci_core::arena::Point;

#[derive(Clone, Copy, Debug)]
pub(super) struct Handle {
    id: Id,
    key: usize,
    corner: Option<(usize, &'static str)>,
    pub point: Point,
}

impl Editor {
    pub(super) fn handle_at(&self, cursor: Pixel) -> Option<Handle> {
        let id = self.doc.active()?;
        if self.doc.selected.len() > 1 || !self.view.logic {
            return None;
        }
        let layout = &self.doc.full.interactions;
        let mut nearest = None;
        let mut radius = 8.;
        let mut offer = |key, point, corner| {
            let d = dist(self.view.camera.project(point), cursor);
            if d < radius || d == radius && key == self.logic.key {
                nearest = Some(Handle {
                    id,
                    key,
                    point,
                    corner,
                });
                radius = d;
            }
        };
        match id.0 {
            Kind::Flow => {
                for (i, &p) in layout.currents[id.1].path.iter().enumerate() {
                    offer(i, p, None)
                }
            }
            Kind::Sentry => {
                for (i, lane) in layout.sentries[id.1].lanes.iter().enumerate() {
                    offer(i, lane.muzzle, None)
                }
                for (i, zone) in layout.sentries[id.1].exclusions.iter().enumerate() {
                    offer(self.logic.key, zone.min, Some((i, "min")));
                    offer(self.logic.key, zone.max, Some((i, "max")));
                }
            }
            Kind::Pipe => offer(0, layout.pipes[id.1].exit, None),
            Kind::Actor if !self.running && !self.doc.sliced => {
                let clip = &layout.animations[id.1];
                for (i, frame) in clip.frames.iter().enumerate() {
                    if frame.offset != Point::default() || self.logic.preview {
                        offer(i, clip.anchor + frame.offset, None);
                    }
                }
            }
            _ => {}
        }
        nearest
    }

    pub(super) fn grab_handle(&mut self, handle: Handle) {
        self.logic.key = handle.key;
        if handle.id.0 == Kind::Actor {
            self.seek_actor(handle.id.1);
        }
    }

    pub(super) fn move_handle(&mut self, handle: Handle, delta: Vec3) -> Result<()> {
        if delta == [0.; 3] {
            return Ok(());
        }
        let Handle { id, key, .. } = handle;
        self.doc.edit("Move control point", |level, _| {
            let item = &mut id.0.items(level)?[id.1];
            let point = match id.0 {
                Kind::Flow => &mut item["path"][key],
                Kind::Sentry => match handle.corner {
                    Some((index, name)) => &mut item["exclusions"][index][name],
                    None => &mut item["lanes"][key]["muzzle"],
                },
                Kind::Pipe => &mut item["exit"],
                Kind::Actor => {
                    let frame = &mut item["frames"][key];
                    if frame.is_array() {
                        &mut frame[3]
                    } else {
                        &mut frame["offset"]
                    }
                }
                _ => anyhow::bail!("Select a control point"),
            };
            let _ = point.as_array().context("Missing control point")?;
            shift(point, delta, false);
            Ok(())
        })
    }
}
