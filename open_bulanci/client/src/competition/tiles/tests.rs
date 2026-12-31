use super::*;

fn image(side: u32) -> Texture {
    let mut pixels = vec![0; (side * side * 4 * 4) as usize];
    for (col, row, x, y, value) in [
        (0, 0, 0, 0, 12),
        (0, 0, 2, 1, 23),
        (0, 1, 11, 6, 51),
        (1, 1, side - 1, 8, 92),
    ] {
        let start = ((row * side + y) * side * 2 + col * side + x) as usize * 4;
        pixels[start..start + 4].copy_from_slice(&[value, 21, 33, 255]);
    }
    Texture::from_rgba(side * 2, side * 2, pixels).unwrap()
}

fn pixel(sheet: &Texture, x: u32, y: u32) -> &[u8] {
    let start = ((y * sheet.width() + x) * 4) as usize;
    &sheet.0.rgba[start..start + 4]
}

#[test]
fn moving_tiles_keeps_every_channel_and_pivot_including_mirrored_weapons() {
    let cell = 96;
    let color = image(cell);
    let grid = Grid::new(&color, cell);
    let atlas = grid.pack(color.clone()).unwrap();
    assert!(atlas.width() * atlas.height() < color.width() * color.height() / 3);
    assert_eq!(atlas.width() % ALIGN, 0);
    assert_eq!(atlas.height() % ALIGN, 0);
    assert!(grid.pack(image(cell / 2)).is_err());
    let screen = Rect::new(73., 224., -192., 48.);
    assert_eq!(grid.place(1, screen), None);
    for id in [0, 2, 3] {
        let tile = grid.tiles[id].unwrap();
        let original = tile.original;
        let (source, placed) = grid.place(id, screen).unwrap();
        let ink = bounds(&color, original).unwrap();
        let visible = bounds(&atlas, source).unwrap();
        assert_eq!(
            placement(placed, source, visible),
            placement(screen, original, ink)
        );
        for dy in 0..ink.height as u32 {
            for dx in 0..ink.width as u32 {
                assert_eq!(
                    pixel(&atlas, visible.x as u32 + dx, visible.y as u32 + dy),
                    pixel(&color, ink.x as u32 + dx, ink.y as u32 + dy)
                );
            }
        }
        let (icon, right) = grid.silhouette(id);
        assert_eq!(right, [3., 0., 12., 96.][id]);
        assert_eq!(trim(&atlas, source, 0), Some(icon));
        assert!(icon.x >= ALIGN as f32 && icon.y >= ALIGN as f32);
        assert!(icon.x + icon.width <= (atlas.width() - ALIGN) as f32);
        assert!(icon.y + icon.height <= (atlas.height() - ALIGN) as f32);
    }
}

#[test]
fn odd_cell_size_keeps_original_texels_and_positions() {
    let source = image(17);
    let grid = Grid::new(&source, 17);
    let screen = Rect::new(0.33, 1.04, -3.3, 1.7);
    assert_eq!(
        grid.place(3, screen),
        Some((Rect::new(17., 17., 17., 17.), screen))
    );
    assert_eq!(grid.pack(source.clone()).unwrap().rgba(), source.rgba());
}
