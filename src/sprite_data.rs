// AUTO-GENERATED โดย tools/make_characters.py — ห้ามแก้มือ.
// Atlas: assets/characters.png (2184x1792), frame 56x64,
// 28 rows (= 2 เพศ x 14 สีเสื้อ/ SWATCHES), 23 frames/row.
// order: 0-3 walk N | 4-7 walk S | 8-11 walk E | 12-15 walk SE | 16-18 attack | 19-22 pick

pub const CHAR_FW: u16 = 56;
pub const CHAR_FH: u16 = 64;
pub const CHAR_ATLAS_W: u16 = 2184;
pub const CHAR_ATLAS_H: u16 = 1792;
pub const CHAR_VARIANTS: usize = 14;
pub const CHAR_ROW_LEN: usize = 39;

pub const F_WALK_N: usize = 0;
pub const F_WALK_S: usize = 4;
pub const F_WALK_E: usize = 8;
pub const F_WALK_SE: usize = 12;
pub const F_ATK: usize = 16;
pub const F_PICK: usize = 19;
pub const F_PUNCH_N: usize = 23;
pub const F_PUNCH_S: usize = 27;
pub const F_PUNCH_E: usize = 31;
pub const F_PUNCH_SE: usize = 35;

/// พิกเซลบน atlas ของ (gender0=M,1=F) + variant สีเสื้อ + ลำดับเฟรมในแถว
pub fn char_cell(gender: usize, variant: usize, frame: usize) -> (u16, u16) {
    let row = (gender.min(1) * CHAR_VARIANTS + variant.min(CHAR_VARIANTS - 1)) as u16;
    ((frame.min(CHAR_ROW_LEN - 1) as u16) * CHAR_FW, row * CHAR_FH)
}
