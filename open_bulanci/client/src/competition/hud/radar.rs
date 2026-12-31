mod symbols;
mod terrain;
#[cfg(test)]
mod tests;

use super::widgets::*;
use super::Camera;
use crate::gfx::{Color, Rect, Texture};
use bulanci_core::arena::{
    combat,
    map::{Map, Ramp},
    Actor, Frame, Mode, Point,
};
use terrain::{Atlas, SCALE};

const WIDTH: i32 = 136;
const HEIGHT: i32 = 112;

#[derive(Default)]
pub(crate) struct Radar {
    charts: std::cell::OnceCell<Vec<std::cell::OnceCell<Atlas>>>,
}

struct Plot {
    origin: [f32; 2],
    scale: f32,
    bounds: [i32; 4],
}

impl Plot {
    fn new(map: &Map, x: i32, y: i32, factor: i32) -> Self {
        let w = WIDTH * factor;
        let h = HEIGHT * factor;
        let scale = (w as f32 / map.width as f32).min(h as f32 / map.height as f32);
        Self {
            scale,
            bounds: [x, y, w, h],
            origin: [
                x as f32 + (w as f32 - map.width as f32 * scale) * 0.5,
                y as f32 + (h as f32 - map.height as f32 * scale) * 0.5,
            ],
        }
    }

    fn pos(&self, point: Point) -> [i32; 2] {
        let [x, y] = self.origin;
        [
            (x + point.x as f32 * self.scale).round() as i32,
            (y + point.y as f32 * self.scale).round() as i32,
        ]
    }

    fn point(&self, map: &Map, x: i32, y: i32, z: i32) -> Option<Point> {
        let px = ((x as f32 - self.origin[0]) / self.scale).round() as i32;
        let py = ((y as f32 - self.origin[1]) / self.scale).round() as i32;
        ((0..map.width).contains(&px) && (0..map.height).contains(&py))
            .then_some(Point::new(px, py, z))
    }

    fn zone(&self, d: &mut Deck, center: Point, radius: i32, next: bool) {
        let [cx, cy] = self.pos(center);
        let radius = radius as f32 * self.scale;
        if radius < 1. {
            return;
        }
        let color = if next { WHITE } else { GOLD };
        let [left, top, w, h] = self.bounds;
        let count = (radius * 1.3).clamp(32., 192.) as usize;
        let mut prev = [cx as f32 + radius, cy as f32];
        for i in 1..=count {
            let (s, c) = (std::f32::consts::TAU * i as f32 / count as f32).sin_cos();
            let x = cx as f32 + c * radius;
            let y = cy as f32 + s * radius;
            let inside = |x: f32, y: f32| {
                (left as f32..(left + w) as f32).contains(&x)
                    && (top as f32..(top + h) as f32).contains(&y)
            };
            if (!next || i % 2 == 0) && inside(x, y) && inside(prev[0], prev[1]) {
                d.canvas.line(
                    prev[0],
                    prev[1],
                    x - prev[0],
                    y - prev[1],
                    if w == WIDTH { 1.2 } else { 2. },
                    color,
                );
            }
            prev = [x, y];
        }
    }
}

pub(crate) struct Chart<'a> {
    frame: &'a Frame,
    atlas: &'a Atlas,
    level: Option<usize>,
    player: Option<(&'a Actor, Camera)>,
    plot: Plot,
}

impl Radar {
    fn atlas(&self, map: &Map) -> &Atlas {
        self.charts
            .get_or_init(|| (0..=u8::MAX).map(|_| std::cell::OnceCell::new()).collect())
            [map.id as usize]
            .get_or_init(|| Atlas::new(map))
    }

    pub fn chart(&self, map: &Map) -> &Texture {
        self.atlas(map).texture(map, None, true)
    }

    pub fn level(&self, map: &Map, p: Point) -> usize {
        self.atlas(map).level(p)
    }

    pub fn levels(&self, map: &Map) -> &[i32] {
        &self.atlas(map).heights
    }

    pub fn tactical<'a>(&'a self, f: &'a Frame, level: Option<usize>) -> Chart<'a> {
        let map = f.map();
        let atlas = self.atlas(map);
        Chart {
            frame: f,
            atlas,
            level: level.filter(|i| *i < atlas.heights.len()),
            player: None,
            plot: Plot::new(map, 24, 72, SCALE),
        }
    }

    fn gameplay<'a>(&'a self, f: &'a Frame, local: &'a Actor, camera: Camera) -> Chart<'a> {
        let map = f.map();
        let atlas = self.atlas(map);
        let level = atlas.level(local.pos);
        Chart {
            frame: f,
            atlas,
            level: Some(level),
            player: Some((local, camera)),
            plot: Plot::new(map, 18, 18, 1),
        }
    }

    pub fn draw(&self, d: &mut Deck, f: &Frame, local: &Actor, camera: Camera) {
        let map = f.map();
        let chart = self.gameplay(f, local, camera);
        let level = chart.level.unwrap_or(0);
        d.panel(12, 12, 148, 146, INK);
        chart.draw(d, Some(local), true);
        let label = map.callout(local.pos).unwrap_or(&map.name);
        d.center(71, 144, &d.fit(label, 104), WHITE);
        d.fill(126, 135, 1, 18, LINE);
        d.center(141, 144, &format!("L{}", level + 1), AQUA);
    }
}

impl Chart<'_> {
    pub fn pick(&self, x: i32, y: i32) -> Option<u8> {
        let [left, top, w, h] = self.plot.bounds;
        if !(left..left + w).contains(&x) || !(top..top + h).contains(&y) {
            return None;
        }
        self.frame
            .players
            .iter()
            .filter(|p| self.contact(p) && self.on_level(p.pos))
            .filter_map(|p| {
                let [px, py] = self.plot.pos(p.pos);
                let dist = (px - x).pow(2) + (py - y).pow(2);
                (dist <= 14 * 14).then_some((dist, p.id))
            })
            .min()
            .map(|(_, id)| id)
    }

    pub fn point(&self, x: i32, y: i32) -> Option<Point> {
        let map = self.frame.map();
        let z = self.level.map_or_else(
            || self.atlas.heights.last().copied().unwrap_or(0),
            |i| self.atlas.heights[i],
        );
        let mut p = self.plot.point(map, x, y, z)?;
        p.z = map.floor(p);
        Some(p)
    }

    fn on_level(&self, pos: Point) -> bool {
        self.level
            .is_none_or(|level| level == self.atlas.level(pos))
    }

    fn contact(&self, p: &Actor) -> bool {
        if !p.visible || !p.alive() {
            return false;
        }
        let Some((local, camera)) = self.player else {
            return true;
        };
        if local.allied(p) {
            return true;
        }
        self.spotted(local, camera, combat::aim_at(p), true)
    }

    fn spotted(&self, local: &Actor, camera: Camera, to: Point, body: bool) -> bool {
        let from = combat::aim_at(local);
        if !local.alive()
            || local.flash_until > self.frame.tick
            || from.distance_squared(to) > i64::from(combat::view_range(local.weapon)).pow(2)
        {
            return false;
        }
        let point = if body {
            combat::body_target(self.frame, from, to)
        } else {
            combat::visible(self.frame, from, to).then_some(to)
        };
        point.is_some_and(|p| {
            let [x, y] = camera.project(p);
            (0.0..800.).contains(&x) && (0.0..600.).contains(&y)
        })
    }

    pub fn draw(&self, d: &mut Deck, focus: Option<&Actor>, sight: bool) {
        let map = self.frame.map();
        let [x, y, w, h] = self.plot.bounds;
        d.canvas.sprite(
            self.atlas.texture(map, self.level, self.player.is_some()),
            None,
            Rect::new(x as f32, y as f32, w as f32, h as f32),
            Color::WHITE,
        );
        if self.frame.mode == Mode::BattleRoyale {
            let zone = &self.frame.objectives.zone;
            self.plot.zone(d, zone.center, zone.radius, false);
            self.plot.zone(d, zone.next_center, zone.next_radius, true);
        }
        let focus = focus.filter(|a| a.visible && (self.player.is_some() || a.alive()));
        let contacts = || {
            self.frame
                .players
                .iter()
                .filter(|a| self.contact(a) && self.on_level(a.pos))
        };
        if sight {
            if self.player.is_none() {
                for actor in contacts().filter(|a| Some(a.id) != focus.map(|p| p.id)) {
                    self.sight(d, actor, false);
                }
            }
            if let Some(actor) = focus.filter(|a| self.on_level(a.pos)) {
                self.sight(d, actor, true);
            }
        }
        self.objectives(d);
        self.callouts(d);
        for actor in &self.frame.players {
            if Some(actor.id) != focus.map(|p| p.id)
                && self.contact(actor)
                && (self.player.is_some() || self.on_level(actor.pos))
            {
                self.actor(d, actor, false);
            }
        }
        if let Some(actor) = focus.filter(|a| self.on_level(a.pos)) {
            self.actor(d, actor, true);
        }
    }
}
