use super::document::{insert, Id, Kind};
use super::interactions::vampire_atlas;
use super::navigation::at;
use super::tools::Tool;
use super::view::{Bounds, Vec3};
use super::{world, Editor, Tab};
use anyhow::{ensure, Context, Result};
use bulanci_core::arena::{
    combat::HEIGHT,
    destruction,
    interactions::{Reaction, State, Watch},
    Point, HZ,
};
use serde_json::json;

#[derive(Default)]
pub(super) struct Controls {
    pub key: usize,
    pub pause: usize,
    pub opponent: usize,
    pub surface: Option<usize>,
    pub preview: bool,
    pub damage: u16,
}

pub(super) fn hint(kind: Kind) -> &'static str {
    match kind {
        Kind::Zone => "Drag a named area   ·   Set height in Inspect",
        Kind::Portal => "Drag from one landing to another to link portals",
        Kind::Pipe => "Drag between two pipe mouths to redirect shots",
        Kind::Flow => "Drag downstream to create a current",
        Kind::Actor => "Drag the actor's movement path   ·   Click to keep still",
        Kind::Mine => "Place a floor mine   ·   Drag for a spaced row",
        Kind::Vampire => "Place a roaming vampire spawn on a free floor",
        Kind::Sentry => "Select a breakable body and drag along its firing lane",
        Kind::Drop | Kind::Flag | Kind::Site => "Move the selected marker to a free floor",
        _ => "Place a marker on the nearest free floor",
    }
}

fn pos(p: Point) -> [i32; 3] {
    [p.x, p.y, p.z]
}

pub(super) fn cardinal(p: Point, q: Point) -> [i32; 3] {
    let v = q - p;
    if v.y.abs() > v.x.abs() {
        [0, v.y.signum(), 0]
    } else if v.x < 0 {
        [-1, 0, 0]
    } else {
        [1, 0, 0]
    }
}

impl Editor {
    pub(super) fn logic_tool(&mut self, kind: Kind) -> Result<()> {
        self.stamp = None;
        self.scroll = 0;
        if kind == Kind::Actor {
            self.tab = Tab::Assets;
            self.browse_images = true;
            self.tool = Tool::Select;
            self.announce("Choose an image and click Animate", false);
            return Ok(());
        }
        if kind.fixed() && !self.doc.active().is_some_and(|id| id.0 == kind) {
            self.filter = Some(kind);
            self.tab = Tab::Scene;
            self.tool = Tool::Select;
            self.announce("Choose a slot, then click Move pin", false);
            return Ok(());
        }
        self.choose_tool(Tool::Logic(kind));
        Ok(())
    }

    pub(super) fn mine_row(&self, p: Point, q: Point) -> Vec<Point> {
        let map = &self.doc.full;
        let spacing = self
            .view
            .grid
            .max(2 * bulanci_core::arena::combat::MINE_PROXIMITY);
        let width = (q.x - p.x).abs().max((q.y - p.y).abs());
        let segments = (width / spacing).min(8191);
        let interpolate = |a: i32, b: i32, i: i32| {
            a + ((b - a) as f32 * i as f32 / segments.max(1) as f32).round() as i32
        };
        (0..=segments)
            .filter_map(|i| {
                let mut spot = Point::new(
                    interpolate(p.x, q.x, i),
                    interpolate(p.y, q.y, i),
                    interpolate(p.z, q.z, i),
                );
                spot.z = map.support(spot);
                map.fits(spot).then_some(spot)
            })
            .collect()
    }

    pub(super) fn place_logic(&mut self, kind: Kind, point: Vec3, b: Bounds) -> Result<()> {
        if kind.marker() {
            return self.doc.set_pin(kind, point);
        }
        let map = &self.doc.map;
        let end = self.placement(self.cursor, false);
        let (p, q) = (at(point), at(end));
        let source = &self.doc.source;
        let value = match kind {
            Kind::Mine => {
                let points = self.mine_row(p, q);
                ensure!(!points.is_empty(), "Place mines on a free floor");
                return self.doc.edit("Plant mines", |src, sel| {
                    sel.clear();
                    for mine in points {
                        sel.push(insert(src, kind, json!(pos(mine)))?)
                    }
                    Ok(())
                });
            }
            Kind::Vampire => {
                let atlas = self
                    .images
                    .iter()
                    .copied()
                    .find(|p| vampire_atlas(p))
                    .context("Pack needs a compatible vampire sheet")?;
                let landing = self.doc.landing(point, None, true)?;
                return self.doc.edit("Vampire spawn", |src, sel| {
                    let nest = &mut src["interactions"]["vampires"];
                    if nest.is_null() {
                        *nest = json!({"texture":atlas,"spawns":[],"speed":96,"limit":1});
                    }
                    *sel = vec![insert(src, kind, json!(pos(landing)))?];
                    Ok(())
                });
            }
            Kind::Zone => {
                let name = format!("Area {}", kind.list(source).len() + 1);
                json!({"name":name,"min":pos(at(b.lo)),"max":pos(at(b.hi))})
            }
            Kind::Flow => {
                ensure!(p != q, "Drag between two stream points");
                json!({"path":[pos(p),pos(q)],"radius":32})
            }
            Kind::Portal | Kind::Pipe => {
                let (p, q) = if kind == Kind::Portal {
                    (
                        self.doc.landing(point, None, false)?,
                        self.doc.landing(end, None, false)?,
                    )
                } else {
                    (p, q)
                };
                ensure!(
                    (p.x - q.x).abs().max((p.y - q.y).abs()) >= 64,
                    "Drag farther apart to form a pair"
                );
                let mouth = |p: Point, q: Point, index: usize| {
                    let [x, y, z] = pos(p);
                    if kind == Kind::Portal {
                        return json!({"min":[(x-28).max(0),(y-28).max(0),z],"max":[(x+28).min(map.width),(y+28).min(map.height),z+12],"landing":pos(p),"exits":[index]});
                    }
                    let facing = cardinal(p, q);
                    let [dx, dy, _] = facing;
                    let (u, v) = if dx == 0 { (32, 5) } else { (5, 32) };
                    json!({"min":[(x-u).max(0),(y-v).max(0),z],"max":[(x+u).min(map.width),(y+v).min(map.height),z+HEIGHT+8],"exit":[x+dx*16,y+dy*16,z+HEIGHT/2],"facing":facing,"outlet":index,"delay":HZ})
                };
                let base = kind.list(source).len();
                let a = mouth(p, q, base + 1);
                let b = mouth(q, p, base);
                return self.doc.edit("Link pair", |src, sel| {
                    let first = insert(src, kind, a)?;
                    insert(src, kind, b)?;
                    *sel = vec![first];
                    Ok(())
                });
            }
            Kind::Sentry => {
                ensure!(p != q, "Drag down a firing lane");
                let facing = cardinal(p, q);
                let [dx, dy, _] = facing;
                let [x, y, z] = pos(p);
                let (u, v) = if dx == 0 { (40, 0) } else { (0, 40) };
                let lane = json!({
                  "min":[(x.min(q.x)-u).max(0),(y.min(q.y)-v).max(0),z],
                  "max":[(x.max(q.x)+u).min(map.width),(y.max(q.y)+v).min(map.height),z+HEIGHT],
                  "muzzle":[x+dx*16,y+dy*16,z+HEIGHT/2],"facing":facing
                });
                let selected = self.doc.active();
                return self.doc.edit("Guard lane",|src,sel|{
                    let existing=match selected {
                        Some(Id(Kind::Sentry,i))=>Some(i),
                        Some(Id(Kind::Part,i))=>kind.list(src).iter().position(|v|v["body"]==i),
                        _=>None,
                    };
                    let id=if let Some(index)=existing {
                        kind.items(src)?[index]["lanes"].as_array_mut().context("Missing lanes")?.push(lane);
                        Id(kind,index)
                    }else{
                        let body=if let Some(Id(Kind::Part,i))=selected {i} else {
                            let body=json!({"min":[x-14,y-14,z],"max":[x+14,y+14,z+HEIGHT],"tag":"sentry","material":src["ground"],"health":100});
                            insert(src,Kind::Part,body)?.1
                        };
                        insert(src,kind,json!({"body":body,"weapon":"Pistol","interval":HZ*3,"windup":HZ/3,"duration":HZ,"lanes":[lane]}))?
                    };
                    *sel=vec![id];
                    Ok(())
                });
            }
            Kind::Actor => {
                let stamp = self.stamp.context("Choose an image and click Animate")?;
                let [w, h] = stamp.size.map(|v| v.round() as i32);
                let [left, top] = stamp.origin;
                let mut frames = Vec::new();
                if p == q {
                    frames.push(json!([1000, left, top, [0, 0, 0]]));
                } else {
                    let delta = pos(q - p);
                    for i in 0..HZ * 2 {
                        let t = HZ.abs_diff(i.abs_diff(HZ)) as f32 / HZ as f32;
                        let offset = delta.map(|distance| (t * distance as f32).round() as i32);
                        frames.push(json!([(i + 1) * 1000 / HZ, left, top, offset]));
                    }
                }
                json!({"texture":stamp.atlas,"width":w,"height":h,"anchor":pos(p),"scale":1000,"frames":frames})
            }
            _ => anyhow::bail!("Choose an interaction"),
        };
        self.doc.put(kind, value, false)
    }

    pub(super) fn preview_scene(&self) -> world::Scene {
        let map = &self.doc.map;
        let camera = self.view.camera;
        let tick = self.timeline.floor() as u32;
        let revision = self.doc.revision;
        if !self.logic.preview || self.doc.sliced {
            return world::Scene::preview_at(camera, map.clone(), revision, tick);
        }
        let (state, damage) = self.preview_inputs(tick);
        world::Scene::preview_state(camera, map.clone(), revision, tick, &state, &damage)
    }

    pub(super) fn sync_actor(&mut self) {
        let Some(Id(Kind::Actor, index)) = self.doc.active() else {
            return;
        };
        if !self.logic.preview || self.doc.sliced {
            return;
        }
        let tick = self.timeline as u32;
        let (state, damage) = self.preview_inputs(tick);
        let clip = &self.doc.full.interactions.animations[index];
        if let Some(frame) = clip.sample(tick, 0, &state, &damage) {
            self.logic.key = clip.frames.partition_point(|f| f.end_ms < frame.end_ms);
        }
    }

    pub(super) fn actor_tick(&self, index: usize, local_ms: u32) -> f64 {
        let clip = &self.doc.full.interactions.animations[index];
        let count = self.logic.pause % clip.pauses_ms.len().max(1);
        let sequence = clip
            .pauses_ms
            .iter()
            .take(count + 1)
            .map(|&ms| u64::from(ms))
            .sum::<u64>();
        let elapsed = sequence + count as u64 * u64::from(clip.duration()) + u64::from(local_ms);
        (elapsed * u64::from(HZ)).div_ceil(1000) as f64
    }

    pub(super) fn seek_actor(&mut self, index: usize) {
        let clip = &self.doc.full.interactions.animations[index];
        self.logic.key %= clip.frames.len();
        let start = |i: usize| i.checked_sub(1).map_or(0, |p| clip.frames[p].end_ms);
        let ms = start(self.logic.key).saturating_sub(start(clip.stages.len()));
        self.timeline = self.actor_tick(index, ms);
        self.running = false;
        self.logic.preview = true;
        self.logic.damage = clip.stages.get(self.logic.key).copied().unwrap_or(u16::MAX);
    }

    pub(super) fn preview_inputs(&self, tick: u32) -> (State, destruction::State) {
        let map = &self.doc.map;
        let mut state = State::default();
        let mut impacts = Vec::new();
        let mut watch = None;
        if self.tab == super::Tab::Probe {
            if let Some(shot) = &self.probe.shot {
                for impact in &shot.impacts {
                    if let Some(part) = impact.part {
                        impacts.push((part, impact.energy));
                        if impact.broken {
                            if let Some(clip) = map
                                .interactions
                                .animations
                                .iter()
                                .find(|a| a.part == Some(part) && a.on_break)
                            {
                                state.reactions.push(Reaction {
                                    part,
                                    trigger: clip.trigger,
                                    start: 0,
                                    detached: None,
                                });
                            }
                        }
                    }
                }
            }
        }
        match self.doc.active() {
            Some(Id(Kind::Vampire, i)) => {
                if let Some(&p) = map
                    .interactions
                    .vampires
                    .as_ref()
                    .and_then(|nest| nest.spawns.get(i))
                {
                    use bulanci_core::{
                        arena::interactions::patrol::Patrol, DOWN, LEFT, RIGHT, UP,
                    };
                    let heading = [RIGHT, DOWN, LEFT, UP][self.logic.key % 4];
                    state.patrols.push(Patrol::preview(p, heading));
                }
            }
            Some(Id(Kind::Sentry, i)) => {
                if let Some(s) = map.interactions.sentries.get(i) {
                    watch = Some([i as u16, (self.logic.key % s.lanes.len()) as u16]);
                }
            }
            Some(Id(Kind::Actor, i)) => {
                if let Some(a) = map.interactions.animations.get(i) {
                    watch = a.trigger;
                    if let Some(part) = a.part {
                        if a.on_break {
                            impacts.push((part, self.logic.damage));
                            state.reactions.push(Reaction {
                                part,
                                trigger: a.trigger,
                                start: 0,
                                detached: None,
                            });
                        }
                    }
                }
            }
            Some(Id(Kind::Part, i)) => {
                let breaking = self.logic.damage >= map.parts[i].hit_points(map);
                for &Id(kind, index) in &self.doc.selected {
                    if kind != Kind::Part || (i != index && !breaking) {
                        continue;
                    }
                    let part = index as u16;
                    let energy = if breaking {
                        u16::MAX
                    } else {
                        self.logic.damage
                    };
                    impacts.push((part, energy));
                    if let Some(a) = map
                        .interactions
                        .animations
                        .iter()
                        .find(|a| a.part == Some(part) && a.on_break)
                    {
                        state.reactions.push(Reaction {
                            part,
                            trigger: a.trigger,
                            start: 0,
                            detached: None,
                        });
                        if i == index {
                            watch = a.trigger;
                        }
                    }
                }
            }
            _ => {}
        }
        if let Some([index, lane]) = watch {
            if let Some(s) = map.interactions.sentries.get(usize::from(index)) {
                if let Some(shield) = s.shield {
                    impacts.push((shield, u16::MAX));
                }
                let age = tick % s.interval;
                if age < s.duration {
                    state.watches.push(Watch {
                        index,
                        lane,
                        start: tick - age,
                    });
                }
            }
        }
        let damage = destruction::State::preview_at(map, impacts, tick);
        state.preview_collapses(map, &damage);
        (state, damage)
    }
}
