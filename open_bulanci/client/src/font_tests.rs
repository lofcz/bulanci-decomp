use super::*;

const SMALL_JSON: &str = include_str!("../../assets/fonts/bitmap/font_small.json");
const MEDIUM_JSON: &str = include_str!("../../assets/fonts/bitmap/font_medium.json");
const LARGE_JSON: &str = include_str!("../../assets/fonts/bitmap/font_large.json");
const SMALL_PNG: &[u8] = include_bytes!("../../assets/fonts/bitmap/font_small.png");
const MEDIUM_PNG: &[u8] = include_bytes!("../../assets/fonts/bitmap/font_medium.png");
const LARGE_PNG: &[u8] = include_bytes!("../../assets/fonts/bitmap/font_large.png");

#[test]
fn parses_medium_font_metrics_matches_unpacker_output() {
    let (default_w, line_h, glyphs) = parse_metrics(MEDIUM_JSON).unwrap();
    assert_eq!(default_w, 15);
    assert_eq!(line_h, 13);

    let a = &glyphs[b'A' as usize];
    assert_eq!(a.offset_x, 153);
    assert_eq!(a.width, 6);
    assert_eq!(a.offset_y, 3);
    assert_eq!(a.height, 11);
}

#[test]
fn parses_small_and_large_font_dimensions() {
    let (_, line_h_small, _) = parse_metrics(SMALL_JSON).unwrap();
    let (_, line_h_large, _) = parse_metrics(LARGE_JSON).unwrap();
    assert_eq!(line_h_small, 11);
    assert_eq!(line_h_large, 16);
}

#[test]
fn estimated_baseline_matches_cap_height_band() {
    let (_, _, glyphs) = parse_metrics(MEDIUM_JSON).unwrap();
    assert_eq!(estimate_baseline(&glyphs), 11.0);
}

#[test]
fn cp1250_ascii_is_identity() {
    for c in 0u32..=0x7F {
        assert_eq!(utf32_to_cp1250(c), c as u8, "mismatch at {c:#x}");
    }
}

#[test]
fn cp1250_czech_diacritics_round_trip() {
    let cases = [
        ('á', 0xE1u8),
        ('č', 0xE8),
        ('ď', 0xEF),
        ('é', 0xE9),
        ('ě', 0xEC),
        ('í', 0xED),
        ('ň', 0xF2),
        ('ó', 0xF3),
        ('ř', 0xF8),
        ('š', 0x9A),
        ('ť', 0x9D),
        ('ú', 0xFA),
        ('ů', 0xF9),
        ('ý', 0xFD),
        ('ž', 0x9E),
        ('Á', 0xC1),
        ('Č', 0xC8),
        ('Ě', 0xCC),
        ('Š', 0x8A),
        ('Ž', 0x8E),
    ];
    for (ch, expected) in cases {
        assert_eq!(
            utf32_to_cp1250(ch as u32),
            expected,
            "wrong CP-1250 byte for {ch:?}"
        );
    }
}

#[test]
fn cp1250_unmappable_falls_back_to_question_mark() {
    assert_eq!(utf32_to_cp1250('あ' as u32), b'?');
    assert_eq!(utf32_to_cp1250(0x1F600), b'?');
}

#[test]
fn pen_advances_match_glyphs_spaces_and_character_gaps() {
    for (png, metrics, space) in [
        (SMALL_PNG, SMALL_JSON, 2),
        (MEDIUM_PNG, MEDIUM_JSON, 3),
        (LARGE_PNG, LARGE_JSON, 4),
    ] {
        let font = load_bitmap_font_from_bytes(png, metrics.as_bytes()).unwrap();
        assert_eq!(font.measure("", 1), 0.);
        assert_eq!(font.measure(" ", 0), space as f32);
        assert_eq!(font.advances()[b' ' as usize], space);
    }
    let font = load_bitmap_font_from_bytes(MEDIUM_PNG, MEDIUM_JSON.as_bytes()).unwrap();
    assert_eq!(font.measure("AB", 0), 11.);
    assert_eq!(font.measure("A B", 1), 17.);
    assert_eq!(font.measure("řč", 2), 13.);
}

#[test]
fn button_font_preserves_separate_ink_shades_and_color_key() {
    let font = load_bitmap_font_from_bytes(LARGE_PNG, LARGE_JSON.as_bytes()).unwrap();
    let mut shades = std::collections::BTreeSet::new();
    for pixel in font.atlas.0.rgba.chunks_exact(4) {
        assert_eq!(pixel[0], pixel[1]);
        assert_eq!(pixel[1], pixel[2]);
        assert_eq!(pixel[3], if pixel[0] == 0 { 0 } else { 255 });
        shades.insert(pixel[0] as u16 * 206 / 255);
    }
    assert_eq!(shades, [0, 148, 173, 206].into());
}

#[test]
fn repeated_labels_share_ink_textures_and_preserve_line_spacing() {
    let large = load_bitmap_font_from_bytes(LARGE_PNG, LARGE_JSON.as_bytes()).unwrap();
    let medium = load_bitmap_font_from_bytes(MEDIUM_PNG, MEDIUM_JSON.as_bytes()).unwrap();
    let mut canvas = Canvas::new();
    let palette = [0, 0xffffff, 0x112233, 0x445566];
    large.draw_label(&mut canvas, "H\nH", (3, 5), palette, 144, 2);
    large.draw_label(&mut canvas, "u", (23, 5), palette, 144, 2);
    assert_eq!(canvas.batches.len(), 1);
    assert_eq!(canvas.quads[0].origin, [3., 9.]);
    assert_eq!(canvas.quads[1].origin, [3., 25.]);
    let pixels = &canvas.batches[0].texture.0.rgba;
    let colors: std::collections::BTreeSet<_> = pixels.chunks_exact(4).collect();
    assert_eq!(colors.len(), 4);
    for ink in [[0; 4], [255; 4], [17, 34, 51, 255], [68, 85, 102, 255]] {
        assert!(colors.contains(ink.as_slice()));
    }
    medium.draw_label(&mut canvas, "A", (0, 0), palette, 144, 1);
    medium.draw_label(&mut canvas, "B", (8, 0), CONTROL_COLORS, 144, 1);
    assert_eq!(canvas.batches.len(), 2);
    assert_eq!(canvas.quads[3].tint, Color::new(255, 255, 255, 144));
    assert_eq!(canvas.quads[4].tint, Color::new(206, 206, 206, 144));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "requires a wgpu adapter"]
fn button_font_shades_match_menu_controls_at_each_opacity() -> anyhow::Result<()> {
    let mut renderer = futures_lite::future::block_on(crate::gpu::Renderer::new(None))?;
    let font = load_bitmap_font_from_bytes(LARGE_PNG, LARGE_JSON.as_bytes())?;
    let mut canvas = Canvas::new();
    canvas.draw_rectangle(0, 0, 32, 64, Color::new(24, 24, 24, 255));
    let styles = [
        (48, [58, 52, 47]),
        (133, [118, 101, 88]),
        (144, [126, 108, 94]),
        (255, [206, 173, 148]),
    ];
    for (line, (alpha, _)) in styles.iter().enumerate() {
        let tint = Color::new(206, 206, 206, *alpha);
        font.draw_cell_top(&mut canvas, "Hru", 0., (line * 16) as f32, tint, 2);
    }
    renderer.draw(&canvas)?;
    let pixels = renderer.capture()?;
    let rgb565 = |v: u8| [v & 248, v & 252, v & 248];
    for (line, (_, levels)) in styles.iter().enumerate() {
        let top = line as u32 * 16;
        for ((x, y), level) in [(0, 4), (7, 5), (11, 6)].into_iter().zip(levels) {
            let [r, g, b, _] = pixels[(x, top + y)].0;
            assert_eq!([r, g, b], [*level; 3]);
            assert_eq!([r & 248, g & 252, b & 248], rgb565(*level));
        }
        assert_eq!(pixels[(0, top)].0, [24, 24, 24, 255]);
    }
    Ok(())
}
