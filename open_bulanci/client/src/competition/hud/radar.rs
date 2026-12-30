use super::widgets::*;
use super::Camera;
use crate::gfx::{Color, Rect, Texture};
use bulanci_core::arena::{
    combat,
    map::{Map, Ramp},
    Actor, Frame, Mode, Point,
};

const WIDTH: i32 = 136;
const HEIGHT: i32 = 112;
const X: i32 = 18;
const Y: i32 = 18;

#[derive(Default)]
pub(super) struct Radar {
    chart: Option<(u8, Texture)>,
}

struct Plot {
    origin: [f32; 2],
    scale: f32,
}

impl Plot {
    fn new(map: &Map) -> Self {
        let scale = (WIDTH as f32 / map.width as f32).min(HEIGHT as f32 / map.height as f32);
        Self {
            scale,
            origin: [
                (WIDTH as f32 - map.width as f32 * scale) * 0.5,
                (HEIGHT as f32 - map.height as f32 * scale) * 0.5,
            ],
        }
    }

    fn pos(&self, point: Point) -> [i32; 2] {
        let [x, y] = self.origin;
        [
            X + (x + point.x as f32 * self.scale).round() as i32,
            Y + (y + point.y as f32 * self.scale).round() as i32,
        ]
    }

    fn zone(&self, d: &mut Deck, center: Point, radius: i32, next: bool) {
        let [cx, cy] = self.pos(center);
        let radius = radius as f32 * self.scale;
        if radius < 1. {
            return;
        }
        let color = if next { WHITE } else { GOLD };
        let count = (radius * 5.) as usize;
        for i in 0..count {
            if next && i % 10 >= 5 {
                continue;
            }
            let (s, c) = (std::f32::consts::TAU * i as f32 / count as f32).sin_cos();
            let x = cx + (c * radius).round() as i32;
            let y = cy + (s * radius).round() as i32;
            if (X..X + WIDTH).contains(&x) && (Y..Y + HEIGHT).contains(&y) {
                d.fill(x, y, 1, 1, color);
            }
        }
    }

    fn chart(&self, map: &Map) -> Texture {
        let mut pixels = vec![0; (WIDTH * HEIGHT * 4) as usize];
        let mut paint = |a: Point, b: Point, tone: [u8; 4]| {
            let [x1, y1] = self.pos(a);
            let [x2, y2] = self.pos(b);
            for y in (y1 - Y).max(0)..(y2.max(y1 + 1) - Y).min(HEIGHT) {
                for x in (x1 - X).max(0)..(x2.max(x1 + 1) - X).min(WIDTH) {
                    let k = ((y * WIDTH + x) * 4) as usize;
                    pixels[k..k + 4].copy_from_slice(&tone);
                }
            }
        };
        paint(
            Point::default(),
            Point::new(map.width, map.height, 0),
            [38, 52, 63, 255],
        );
        for solid in &map.solids {
            let tone = if solid.ramp != Ramp::Flat {
                [147, 144, 122, 255]
            } else if solid.min.z > 0 {
                [91, 107, 117, 255]
            } else {
                [76, 92, 102, 255]
            };
            paint(solid.min, solid.max, tone);
        }
        Texture::from_rgba(WIDTH as u32, HEIGHT as u32, pixels).expect("fixed radar dimensions")
    }
}

impl Radar {
    pub fn prepare(&mut self, map: &Map) {
        if self.chart.as_ref().is_none_or(|(id, _)| *id != map.id) {
            self.chart = Some((map.id, Plot::new(map).chart(map)));
        }
    }

    pub fn draw(&self, d: &mut Deck, f: &Frame, local: &Actor, camera: Camera) {
        let map = f.map();
        let plot = Plot::new(map);
        d.panel(12, 12, 148, 146, INK);
        if let Some((id, texture)) = &self.chart {
            if *id == f.map {
                d.canvas.sprite(
                    texture,
                    None,
                    Rect::new(X as f32, Y as f32, WIDTH as f32, HEIGHT as f32),
                    Color::WHITE,
                );
            }
        }
        d.center(86, 144, &d.fit(map.name, 132), WHITE);
        if f.mode == Mode::BattleRoyale {
            let zone = &f.objectives.zone;
            plot.zone(d, zone.center, zone.radius, false);
            plot.zone(d, zone.next_center, zone.next_radius, true);
        }
        if f.mode == Mode::Competitive {
            for (p, name) in map.sites.iter().zip(["A", "B"]) {
                let [x, y] = plot.pos(*p);
                d.center(x, y, name, GOLD);
            }
            let bomb = &f.objectives.bomb;
            if bomb.planted() || (bomb.carrier.is_none() && bomb.pos != Point::default()) {
                let [x, y] = plot.pos(bomb.pos);
                d.fill(x - 2, y - 2, 5, 5, GOLD);
            }
        }
        if f.mode == Mode::Ctf {
            for (i, p) in f.objectives.flags.iter().enumerate() {
                let [x, y] = plot.pos(p.pos);
                d.fill(x, y - 9, 1, 10, WHITE);
                d.fill(x, y - 9, 7, 5, team(i as u8));
            }
        }

        for p in &f.players {
            if p.id == local.id || !p.visible || !p.alive() {
                continue;
            }
            if !local.allied(p) {
                let [x, y] = camera.project(combat::aim_at(p));
                if !local.alive()
                    || local.flash_until > f.tick
                    || !(0.0..800.).contains(&x)
                    || !(0.0..600.).contains(&y)
                    || !combat::visible(f, combat::aim_at(local), combat::aim_at(p))
                {
                    continue;
                }
            }
            let [x, y] = plot.pos(p.pos);
            d.canvas.draw_circle(x, y, 2.4, team(p.team));
        }
        let [x, y] = plot.pos(local.pos);
        d.canvas.draw_circle(x, y, 5., INK);
        d.canvas.draw_circle(x, y, 3.8, WHITE);
        if local.alive() {
            let aim = local.aim - local.pos;
            let (dx, dy) = (aim.x as f32, aim.y as f32);
            let scale = 10. / dx.hypot(dy).max(1.);
            d.canvas
                .line(x as f32, y as f32, dx * scale, dy * scale, 2., WHITE);
        }
    }
}
