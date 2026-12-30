use crate::gfx::{Rect, Texture};
use anyhow::Result;

const SIDE: usize = 128;
const COLUMNS: usize = 4;
const ROWS: usize = 3;

#[derive(Clone, Copy)]
pub(super) enum Brush {
    Haze,
    Glint,
    Ring,
    Shard,
    Plume,
    Fold,
    Billow,
    Dust,
    Feather,
    Chip,
    Cinder,
    Edge,
}

impl Brush {
    pub fn rect(self) -> Rect {
        let index = self as usize;
        Rect::new(
            (index % COLUMNS * SIDE) as f32,
            (index / COLUMNS * SIDE) as f32,
            SIDE as f32,
            SIDE as f32,
        )
    }

    pub fn smoke(index: usize) -> Self {
        [Self::Plume, Self::Fold, Self::Billow, Self::Dust][index % 4]
    }
}

fn clamp(x: f32) -> f32 {
    x.clamp(0., 1.)
}

fn smooth(t: f32) -> f32 {
    let v = clamp(t);
    v * v * (3. - 2. * v)
}

fn puff(mut x: f32, mut y: f32, phase: f32) -> (f32, f32) {
    let rim = clamp((1. - x * x - y * y) * 5.);
    if rim == 0. {
        return (0., 0.);
    }
    let mut frequency = 5.;
    let mut detail = 0.;
    let mut strength = 0.079;
    for _ in 0..4 {
        let w = (y * frequency + phase * 0.79).sin();
        let v = (x * frequency - phase).cos();
        x += strength * w;
        y += strength * v;
        detail += strength * (w + v);
        strength *= 0.52;
        frequency *= 2.15;
    }
    let mut density = 0.0_f32;
    let mut highlight = 0.0_f32;
    for lobe in 0..=11 {
        let (u, v) = (phase + lobe as f32 * 2.4).sin_cos();
        let offset = if lobe < 8 { 0.48 } else { 0.19 };
        let size = 0.40 + 0.071 * (lobe as f32 * 2.8 + phase).sin();
        let dx = (x - offset * u) / size;
        let dy = (y - offset * v) / size;
        let radial = clamp(1. - dx * dx - dy * dy);
        density += radial;
        highlight = highlight.max(radial.sqrt() * (0.66 - 0.27 * dx - 0.58 * dy));
    }
    let shade = 0.56 + 0.51 * highlight - 0.16 * y + detail * 0.43;
    (shade, rim * smooth(density * 1.14))
}

fn sample(kind: Brush, x: f32, y: f32) -> (f32, f32) {
    let r = (x * x + y * y).sqrt();
    let falloff = clamp(1. - r);
    match kind {
        Brush::Haze => (1., falloff * falloff),
        Brush::Glint => {
            let beam = clamp(1. - (x * y * 48.).abs());
            (1., beam.powi(3) * falloff + falloff.powi(7))
        }
        Brush::Ring => (1., smooth(1. - (r - 0.9).abs() * 14.)),
        Brush::Shard => {
            let diamond = x.abs() * 2.2 + y.abs();
            (1., smooth((1. - diamond) * 12.))
        }
        Brush::Plume | Brush::Fold | Brush::Billow | Brush::Dust => {
            puff(x, y, kind as u8 as f32 * 1.71)
        }
        Brush::Feather => {
            let skew = x - y * 0.54 + 0.21 * (1. - y * y);
            let spine = skew.abs();
            let barb = (y * 30. + 10. * spine).sin();
            let width = clamp(1. - (y + 0.13).powi(2) * 1.62) * 0.34;
            let body = smooth((width - spine - barb * 0.037) * 26.);
            let quill = smooth((0.05 - spine) * 40.);
            let shade = 0.87 + barb * 0.11 + quill * 0.2 - skew * 0.28;
            (shade, body.max(quill) * smooth(falloff * 15.))
        }
        Brush::Chip => (1., smooth((1. - r) * 8.)),
        Brush::Cinder => {
            let angle = y.atan2(x);
            let ridge = 0.63 + 0.1 * (angle * 9.).sin() + 0.07 * (angle * 15.).cos();
            (1., smooth((ridge - r) * 5.))
        }
        Brush::Edge => (1., smooth((r - 0.42) * 1.23)),
    }
}

pub(super) fn brushes() -> Result<Texture> {
    use Brush::*;
    let kinds = [
        Haze, Glint, Ring, Shard, Plume, Fold, Billow, Dust, Feather, Chip, Cinder, Edge,
    ];
    let width = SIDE * COLUMNS;
    let height = SIDE * ROWS;
    let mut pixels = Vec::with_capacity(width * height * 4);
    let uv = |n: usize| ((n % SIDE) as f32 + 0.5) * 2. / SIDE as f32 - 1.;
    for y in 0..height {
        for x in 0..width {
            let kind = kinds[y / SIDE * COLUMNS + x / SIDE];
            let (light, alpha) = sample(kind, uv(x), uv(y));
            let ink = (clamp(light) * 255.) as u8;
            pixels.extend_from_slice(&[ink, ink, ink, (clamp(alpha) * 255.) as u8]);
        }
    }
    Texture::from_rgba(width as u32, height as u32, pixels)
}
