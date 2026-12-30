use anyhow::Result;
use bulanci_client::arena::RetailAssets;
use bulanci_client::font::{load_bitmap_font_from_bytes, BitmapFontProvider};
use bulanci_client::gfx::Canvas;
use bulanci_client::gpu::{ColorDepth, Renderer};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Reference {
    pub root: PathBuf,
    pub assets: RetailAssets,
    pub fonts: BitmapFontProvider,
    pub gpu: Renderer,
    pub canvas: Canvas,
}

impl Reference {
    pub fn new() -> Result<Self> {
        let client = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = client.ancestors().nth(2).unwrap();
        let font = |name: &str| {
            let path = client
                .join("../assets/fonts/bitmap")
                .join(format!("font_{name}"));
            load_bitmap_font_from_bytes(
                &fs::read(path.with_extension("png"))?,
                &fs::read(path.with_extension("json"))?,
            )
        };
        Ok(Self {
            root: root.join("build"),
            assets: RetailAssets::load(root)?,
            fonts: BitmapFontProvider {
                small: font("small")?,
                medium: font("medium")?,
                large: font("large")?,
            },
            gpu: futures_lite::future::block_on(Renderer::with_color_depth(
                None,
                ColorDepth::Rgb565,
            ))?,
            canvas: Canvas::new(),
        })
    }
}
