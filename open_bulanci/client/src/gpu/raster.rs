use super::{bind, image_descriptor, Renderer, HEIGHT, WIDTH};
use wgpu as gpu;

pub(super) struct Targets {
    pub canvas: gpu::Texture,
    pub view: gpu::TextureView,
    pub background: gpu::Texture,
    pub binding: gpu::BindGroup,
}

impl Targets {
    pub(super) fn new(
        device: &gpu::Device,
        pipeline: &gpu::RenderPipeline,
        [width, height]: [u32; 2],
    ) -> Self {
        let mut desc = image_descriptor(width, height, "Game canvas");
        desc.usage |= gpu::TextureUsages::RENDER_ATTACHMENT
            | gpu::TextureUsages::COPY_SRC
            | gpu::TextureUsages::COPY_DST;
        let canvas = device.create_texture(&desc);
        let view = canvas.create_view(&Default::default());
        let mut buffer = image_descriptor(width, height, "Sprite background");
        buffer.usage |= gpu::TextureUsages::COPY_DST;
        let background = device.create_texture(&buffer);
        let binding = bind(
            device,
            pipeline,
            &background.create_view(&Default::default()),
            1,
        );
        Self {
            canvas,
            view,
            background,
            binding,
        }
    }
}

fn extent(window: Option<[u32; 2]>, scale: Option<f32>, limit: u32) -> [u32; 2] {
    const BASE: u32 = WIDTH / 4;
    let units = if let Some(scale) = scale {
        (BASE as f32 * scale.clamp(1., 3.)).round() as u32
    } else if let Some([w, h]) = window {
        let maximum = if cfg!(any(target_arch = "wasm32", target_os = "android")) {
            BASE * 3 / 2
        } else {
            BASE * 2
        };
        (w / 4).min(h / 3).clamp(BASE, maximum)
    } else {
        BASE
    };
    let units = units.min(limit / 4).max(BASE);
    [units * 4, units * 3]
}

pub(crate) fn region([x, y, w, h]: [u32; 4], [width, height]: [u32; 2]) -> [u32; 4] {
    let left = x * width / WIDTH;
    let top = y * height / HEIGHT;
    let right = ((x + w) * width).div_ceil(WIDTH);
    let bottom = ((y + h) * height).div_ceil(HEIGHT);
    [left, top, right - left, bottom - top]
}

impl Renderer {
    pub fn set_arena_scale(&mut self, scale: Option<f32>) {
        self.arena_scale = scale;
    }

    pub(super) fn fit_canvas(&mut self, world: bool) {
        let size = if world {
            let display = self
                .display
                .as_ref()
                .map(|d| [d.config.width, d.config.height]);
            extent(
                display,
                self.arena_scale,
                self.device.limits().max_texture_dimension_2d,
            )
        } else {
            [WIDTH, HEIGHT]
        };
        if size == [self.targets.canvas.width(), self.targets.canvas.height()] {
            return;
        }
        self.previous = None;
        self.targets = Targets::new(&self.device, &self.sprites, size);
        if let Some(display) = self.display.as_mut() {
            display.binding = bind(&self.device, &display.pipeline, &self.targets.view, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn auto_fits_the_window_and_preserves_a_four_by_three_field_of_view() {
        assert_eq!(extent(None, None, 4096), [800, 600]);
        assert_eq!(extent(Some([1200, 768]), None, 4096), [1024, 768]);
        assert_eq!(extent(Some([780, 400]), None, 4096), [800, 600]);
        assert_eq!(extent(Some([1920, 1080]), Some(1.0), 4096), [800, 600]);
        assert_eq!(extent(None, Some(3.), 2048), [2048, 1536]);
        assert_eq!(extent(None, Some(1.5), 4096), [1200, 900]);
    }

    #[test]
    fn partial_redraw_and_hud_blending_cover_every_touched_physical_texel() {
        for w in (800..=2400).step_by(4) {
            let size = [w, 3 * w / 4];
            for x in 0..800 {
                let [left, top, width, height] = region([x, 599, 1, 1], size);
                assert!(left * 800 <= w * x && (left + width) * 800 >= w * (x + 1));
                assert!(left + width <= w);
                assert_eq!(top + height, size[1]);
            }
        }
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter"]
    fn thin_glyphs_keep_their_weight_without_sampling_the_next_character() -> anyhow::Result<()> {
        use crate::competition::world::Scene;
        use crate::gfx::{Canvas, Color, Rect, Texture};
        use bulanci_core::arena::Frame;

        let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
        let mut canvas = Canvas::new();
        canvas.world = Some(Scene::new(Default::default(), &Frame::default()));
        canvas.draw_rectangle(480, 12, 150, 42, Color::new(0, 0, 0, 255));
        let sheet = Texture::from_rgba(
            3,
            5,
            [0, 255, 0, 255, 255, 0, 0, 255, 0, 255, 0, 255].repeat(5),
        )?;
        let stems = [(500, 255), (511, 255), (522, 128), (533, 255), (544, 255)];
        for (x, a) in stems {
            canvas.glyph(
                &sheet,
                Rect::new(1., 0., 1., 5.),
                Rect::new(x as f32, 30., 1., 5.),
                Color::new(255, 255, 255, a),
            );
        }
        for scale in [1., 1.005, 1.4, 1.5, 1.8, 2.] {
            renderer.set_arena_scale(Some(scale));
            renderer.draw(&canvas)?;
            let capture = renderer.capture()?;
            for (x, alpha) in stems {
                let left = scale * x as f32;
                let right = left + scale;
                for column in left as u32 - 1..=right.ceil() as u32 {
                    let [red, green, blue, a] = capture.get_pixel(column, (32. * scale) as u32).0;
                    let fraction =
                        (right.min((column + 1) as f32) - left.max(column as f32)).max(0.);
                    let expected = (fraction * f32::from(alpha)).round() as u8;
                    assert!(red.abs_diff(expected) <= 1, "scale {scale}, stem {x}, column {column} measured {red}, expected {expected}");
                    assert_eq!([green, blue, a], [0, 0, 255]);
                }
            }
        }
        Ok(())
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    #[ignore = "requires a wgpu adapter"]
    fn resizing_preserves_lighting_translucent_hud_and_classic_resolution() -> anyhow::Result<()> {
        use crate::competition::world::{Camera, Scene};
        use crate::gfx::{Canvas, Color};
        use bulanci_core::arena::{Frame, Point};

        let mut renderer = futures_lite::future::block_on(Renderer::new(None))?;
        let mut canvas = Canvas::new();
        let camera = Camera {
            center: [376., 188., 0.],
            pitch: std::f32::consts::FRAC_PI_2,
            ..Default::default()
        };
        let frame = Frame::default();
        let mut display = |scale, light: bool| -> anyhow::Result<image::RgbaImage> {
            renderer.set_arena_scale(Some(scale));
            canvas.clear();
            let mut scene = Scene::new(camera, &frame);
            if light {
                scene.light(Point::new(376, 188, 28), [255, 80, 40], 88., 2.5);
            }
            canvas.world = Some(scene);
            canvas.draw_rectangle(582, 457, 130, 22, Color::new(10, 40, 120, 255));
            canvas.draw_rectangle(619, 460, 69, 15, Color::new(244, 81, 18, 176));
            renderer.draw(&canvas)?;
            renderer.capture()
        };
        let base = display(1., false)?;
        let lit = display(1., true)?;
        let hud = base.get_pixel(655, 469);
        assert!(hud.0[0] > 120 && hud.0[2] > 33);
        for scale in [1.5, 2., 1.8] {
            let on = display(scale, true)?;
            let off = display(scale, false)?;
            let restored = display(scale, true)?;
            let at = |x: u32| (x as f32 * scale) as u32;
            assert_eq!(on.dimensions(), (at(WIDTH), at(HEIGHT)));
            assert_eq!(on.get_pixel(at(655), at(469)), hud);
            assert_eq!(on.as_raw(), restored.as_raw());
            let mut changed = 0;
            for x in at(366)..at(434) {
                for y in at(266)..at(334) {
                    if on.get_pixel(x, y).0[0] > off.get_pixel(x, y).0[0].saturating_add(5) {
                        changed += 1;
                    }
                }
            }
            assert!(
                changed > at(128),
                "{changed} illuminated samples at scale {scale}"
            );
        }
        assert_eq!(display(1., true)?.as_raw(), lit.as_raw());
        assert_eq!(display(1., false)?.as_raw(), base.as_raw());
        renderer.set_arena_scale(Some(2.));
        canvas.clear();
        canvas.draw_rectangle(77, 222, 4, 1, Color::WHITE);
        renderer.draw(&canvas)?;
        let classic = renderer.capture()?;
        assert_eq!(classic.dimensions(), (800, 600));
        assert_eq!(classic.get_pixel(77, 222).0, [255; 4]);
        Ok(())
    }
}
