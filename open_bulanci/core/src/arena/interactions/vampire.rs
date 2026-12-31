pub const WIDTH: u32 = 160;
pub const HEIGHT: u32 = 224;
pub const FOOT: u32 = 174;
pub const WALK: u32 = 8;
pub const BURST: u32 = 9;
pub const FALL: u32 = 31;
pub const STRIDE: u32 = WALK + BURST + FALL;
pub const COLUMNS: u32 = 16;
pub const SIZE: [u32; 2] = [COLUMNS * WIDTH, (4 * STRIDE).div_ceil(COLUMNS) * HEIGHT];

pub fn tile(direction: u8, frame: u32) -> [u32; 2] {
    let index = u32::from(direction) * STRIDE + frame;
    [index % COLUMNS * WIDTH, index / COLUMNS * HEIGHT]
}
