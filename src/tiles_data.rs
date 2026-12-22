// AUTO-GENERATED โดย tools/make_tiles.py — ห้ามแก้มือ.
// Atlas: assets/tiles.png (256x160), เซลล์ 32x32, 37 ใบ

pub const TILE_ATLAS_W: u16 = 256;
pub const TILE_ATLAS_H: u16 = 160;
pub const TILE_CELL: u16 = 32;
pub const TILE_COUNT: usize = 37;

pub const T_GRASS: usize = 0;
pub const T_GRASS2: usize = 1;
pub const T_ROAD: usize = 2;
pub const T_SIDEWALK: usize = 3;
pub const T_CONCRETE: usize = 4;
pub const T_SAND: usize = 5;
pub const T_FLOOR_WOOD: usize = 6;
pub const T_FLOOR_TILE: usize = 7;
pub const T_FENCE: usize = 8;
pub const T_RUBBLE: usize = 9;
/// ผนัง/หน้าต่าง/ประตู เริ่มที่ index นี้ (เขต d: wall = +d*3, window = +d*3+1, door = +d*3+2)
pub const T_WALL0: usize = 10;

pub fn tile_cell(i: usize) -> (u16, u16) {
    let i = i.min(TILE_COUNT - 1);
    (((i % 8) as u16) * TILE_CELL, ((i / 8) as u16) * TILE_CELL)
}
