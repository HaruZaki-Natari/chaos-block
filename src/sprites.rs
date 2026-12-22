//! v0.3 sprite layer — ตัวละคร/รถ/ต้นไม้/พรอป จาก reference sheets (ดู tools/make_*.py)
//!
//! ทุกอย่างวาดในพิกัดจอ (screen space) — ฝั่ง render.rs จะแปลง world→จอมาให้ก่อน
//! texture โหลดแบบ sync (include_bytes + from_file_with_format) — ไม่ต้องพึ่ง assets dir
//!
//! ทิศ (snap 8 ทิศจาก facing): ใช้4 ชุดจริง N/S/E/SE + mirror (E↔W, SE↔SW, NE/NW→N)
use crate::data::*;
use crate::game::CarKind;
use crate::model::Look;
use crate::prop_sprite_data::*;
use crate::render::Pose;
use crate::sprite_data::*;
use macroquad::prelude::*;

thread_local! {
    static CHAR_TEX: Texture2D = {
        let t = Texture2D::from_file_with_format(include_bytes!("../assets/characters.png"), None);
        t.set_filter(FilterMode::Nearest);   // v0.4: pixel-art ต้องคม ห้าม bilinear
        t
    };
    static PROPS_TEX: Texture2D = {
        let t = Texture2D::from_file_with_format(include_bytes!("../assets/props.png"), None);
        t.set_filter(FilterMode::Nearest);
        t
    };
    static TILES_TEX: Texture2D = {
        let t = Texture2D::from_file_with_format(include_bytes!("../assets/tiles.png"), None);
        t.set_filter(FilterMode::Nearest);
        t
    };
}

/// วาดไทล์จาก assets/tiles.png (ดู tools/make_tiles.py) — `p` = จอซ้ายบน, `zoom` = หน่วยจอ/หน่วยโลก
pub fn tile(idx: usize, p: Vec2, zoom: f32) {
    let (sx, sy) = crate::tiles_data::tile_cell(idx);
    let src = Rect::new(sx as f32, sy as f32, 32.0, 32.0);
    let d = (32.0 * zoom).ceil() + 1.0; // +1px ทับ seam
    TILES_TEX.with(|t| {
        draw_texture_ex(
            *t,
            p.x.floor(),
            p.y.floor(),
            WHITE,
            DrawTextureParams {
                source: Some(src),
                dest_size: Some(vec2(d, d)),
                ..Default::default()
            },
        );
    });
}

/// สไปรต์ผู้ชาย/ผู้หญิง เลือกจากสไตล์ผม (Braids=5, Wolf Cut=3 โดยไม่มีเครา)
/// — ไม่แตะ save format (Look.opt ชุดเดิม)
pub fn is_female(look: &Look) -> bool {
    matches!(look.opt[S_HAIR], 5) || (look.opt[S_HAIR] == 3 && look.opt[S_BEARD] == 0)
}

/// สเกล canvas→โลก: ตัวสไปรต์สูง ~48px ในเฟรม 64px ให้ได้ ~30u เท่าตัว procedural เดิม
const CHAR_SCALE: f32 = 0.62;

fn snap_dir(facing: f32) -> (usize, bool) {
    // facing: y-down radians, 0=east, π/2=south → dir8 0=E1=SE 2=S 3=SW 4=W 5=NW 6=N 7=NE
    let d = (facing / std::f32::consts::FRAC_PI_4).round() as i32;
    match d.rem_euclid(8) {
        0 => (F_WALK_E, false),
        1 => (F_WALK_SE, false),
        2 => (F_WALK_S, false),
        3 => (F_WALK_SE, true),
        4 => (F_WALK_E, true),
        _ => (F_WALK_N, false),
    }
}

/// วาดลำตัว/หัว/ขา (ไม่มีอาวุธ — อาวุธยังคงวาดโดย render::held ตามเดิม)
/// `o` = จุดเท้า, `u` = ขนาด1หน่วยโลกต่อพิกเซล UI
pub fn body(look: &Look, pose: &Pose, o: Vec2, u: f32) {
    let gender = is_female(look) as usize;
    let variant = (look.col[S_TOP] as usize).min(CHAR_VARIANTS - 1);
    let (row, flip_dir) = snap_dir(pose.facing);

    // เลือกแอนิเมชัน: ปล่อยหมัด (ไม่มีปืน) → PUNCH ชุดใหม่ (ไม่ใช้ ATK ของไม้เบสบอล)
    //             หิ้วของ (pack>50%) → carry | เดิน → walk 4 เฟรมตาม phase | ยืน → idle
    let unarmed_swing = pose.swing > 0.0 && pose.weapon == 0;
    let carrying = pose.pack > 0.5;
    let punch_base = match row {
        F_WALK_N => F_PUNCH_N,
        F_WALK_S => F_PUNCH_S,
        F_WALK_E => F_PUNCH_E,
        _ => F_PUNCH_SE,
    };
    let frame = if unarmed_swing {
        // swing .3→0 (windup) ถึง 0→3 (impact→recover) — 4 เฟรมต่อทิศ
        let t = (1.0 - (pose.swing / 0.3).min(1.0)).clamp(0.0, 0.99);
        punch_base + ((t * 4.0) as usize).min(3)
    } else if carrying {
        F_PICK + 3
    } else if pose.walk > 0.0 {
        row + ((pose.walk / std::f32::consts::FRAC_PI_2) as usize).rem_euclid(4)
    } else {
        row
    };
    let flip = if carrying { pose.facing.cos() < -0.3 } else { flip_dir };

    // เด้งหายใจตอนยืน + โน้มตอนวิ่งเล็กน้อย
    let bob = if pose.walk > 0.0 {
        (pose.walk * 2.0).sin().abs() * 0.6
    } else {
        (pose.time * 2.5).sin() * 0.5
    };
    let crouch_s = if pose.crouch { 0.85 } else { 1.0 };
    let cw = CHAR_FW as f32 * u * CHAR_SCALE;
    let ch = CHAR_FH as f32 * u * CHAR_SCALE;
    let (cx, cy) = char_cell(gender, variant, frame);
    let tint = if pose.flash { Color::new(1.0, 0.45, 0.45, 1.0) } else { WHITE };
    CHAR_TEX.with(|t| {
        draw_texture_ex(
            t,
            o.x - cw / 2.0,
            o.y - ch * crouch_s - bob * u,
            tint,
            DrawTextureParams {
                source: Some(Rect::new(cx as f32, cy as f32, CHAR_FW as f32, CHAR_FH as f32)),
                dest_size: Some(vec2(cw, ch * crouch_s)),
                flip_x: flip,
                ..Default::default()
            },
        );
    });
}

/// ท่านอนตาย — เฟรมหน้าหมุน 90° รอบจุดเท้า
pub fn down(look: &Look, o: Vec2, u: f32) {
    let gender = is_female(look) as usize;
    let variant = (look.col[S_TOP] as usize).min(CHAR_VARIANTS - 1);
    let (cx, cy) = char_cell(gender, variant, F_WALK_S);
    let cw = CHAR_FW as f32 * u * CHAR_SCALE;
    let ch = CHAR_FH as f32 * u * CHAR_SCALE;
    CHAR_TEX.with(|t| {
        draw_texture_ex(
            t,
            o.x - cw / 2.0,
            o.y - ch,
            Color::new(1.0, 1.0, 1.0, 0.92),
            DrawTextureParams {
                source: Some(Rect::new(cx as f32, cy as f32, CHAR_FW as f32, CHAR_FH as f32)),
                dest_size: Some(vec2(cw, ch)),
                rotation: std::f32::consts::FRAC_PI_2,
                pivot: Some(o),
                ..Default::default()
            },
        );
    });
}

fn prop_src(name: &str) -> Option<Rect> {
    prop_cell(name).map(|(x, y, w, h)| Rect::new(x as f32, y as f32, w as f32, h as f32))
}

/// รถจากแผ่น reference (หันหัวขึ้นบน = heading -π/2 base → หมุนด้วย heading+π/2)
/// คืน false ถ้าหา sprite ไม่เจอ (ฝั่ง render จะ fallback เป็นแบบ procedural เดิม)
pub fn draw_car(kind: CarKind, p: Vec2, heading: f32, len: f32, tint: Color) -> bool {
    let (name, half) = match kind {
        CarKind::Sedan => ("sedan_0_0", false),
        CarKind::Sports => ("sedan_sports", false),
        CarKind::Truck => ("pickup_0_5", false),
        CarKind::Taxi => ("sedan_taxi", false),
        CarKind::Cruiser => ("police_0_0", true), // คันบน = มุม top-down
        CarKind::Van => ("van_0_2", false),
        CarKind::Bike => ("moto_0_0", false),
    };
    let Some(mut src) = prop_src(name) else { return false };
    if half {
        src.h = (src.h * 0.5).floor();
    }
    // ความยาวจริงในโลก = len → scale จากความสูง source
    let scale = (len * 1.18) / src.h.max(1.0);
    let (dw, dh) = (src.w * scale, src.h * scale);
    PROPS_TEX.with(|t| {
        draw_texture_ex(
            t,
            p.x - dw / 2.0,
            p.y - dh / 2.0,
            tint,
            DrawTextureParams {
                source: Some(src),
                dest_size: Some(vec2(dw, dh)),
                rotation: heading + std::f32::consts::FRAC_PI_2,
                pivot: Some(p),
                ..Default::default()
            },
        );
    });
    true
}

const TREES: [&str; 5] = ["oak_0_0", "oak_0_1", "palm_0_0", "pine_0_0", "stree_0_0"];

/// ต้นไม้จากแผ่น reference — `seed` = hash ไทล์, `feet` = จอ, `zoom`
pub fn draw_tree(seed: u32, feet: Vec2, zoom: f32) -> bool {
    let name = TREES[(seed as usize) % TREES.len()];
    let Some(src) = prop_src(name) else { return false };
    let scale = (54.0 * zoom) / src.h.max(1.0);
    let (dw, dh) = (src.w * scale, src.h * scale);
    PROPS_TEX.with(|t| {
        draw_texture_ex(
            t,
            feet.x - dw / 2.0,
            feet.y - dh,
            WHITE,
            DrawTextureParams {
                source: Some(src),
                dest_size: Some(vec2(dw, dh)),
                ..Default::default()
            },
        );
    });
    true
}

/// พรอป (ถังขยะ/ถังดินสอ/ไฟดับเพลิง/กรวย) — `dest_h` ความสูงจอที่ต้องการ, คืน false ถ้าไม่มี
pub fn draw_prop(name: &str, center: Vec2, dest_h: f32, zoom: f32, tint: Color) -> bool {
    let Some(src) = prop_src(name) else { return false };
    let scale = (dest_h * zoom) / src.h.max(1.0);
    let (dw, dh) = (src.w * scale, src.h * scale);
    PROPS_TEX.with(|t| {
        draw_texture_ex(
            t,
            center.x - dw / 2.0,
            center.y - dh / 2.0,
            tint,
            DrawTextureParams {
                source: Some(src),
                dest_size: Some(vec2(dw, dh)),
                ..Default::default()
            },
        );
    });
    true
}
