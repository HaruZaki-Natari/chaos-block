//! v0.3 sprite layer — ตัวละคร/รถ/ต้นไม้/พรอป จาก reference sheets (ดู tools/make_*.py)
//!
//! ทุกอย่างวาดในพิกัดจอ (screen space) — ฝั่ง render.rs จะแปลง world→จอมาให้ก่อน
//! texture = bytes ที่ preload ตอน start (tex_bytes) → from_file_with_format — ไม่ฝังรูปใน binary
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
        let b = crate::tex_bytes::take("characters.png");
        let t = Texture2D::from_file_with_format(&b, None);
        t.set_filter(FilterMode::Nearest);   // v0.4: pixel-art ต้องคม ห้าม bilinear
        t
    };
    static PORTRAIT_TEX: Texture2D = {
        let b = crate::tex_bytes::take("portraits.png");
        let t = Texture2D::from_file_with_format(&b, None);
        t.set_filter(FilterMode::Nearest);
        t
    };
    static PROPS_TEX: Texture2D = {
        let b = crate::tex_bytes::take("props.png");
        let t = Texture2D::from_file_with_format(&b, None);
        t.set_filter(FilterMode::Nearest);
        t
    };
    static TILES_TEX: Texture2D = {
        let b = crate::tex_bytes::take("tiles.png");
        let t = Texture2D::from_file_with_format(&b, None);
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
            t,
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

/// Atlas pixel -> UI pixel. A standing character is 56 atlas px, about 40 units tall.
pub const CHAR_SCALE: f32 = 0.80;   // v0.6: ตัวใหญ่ขึ้น (~45u ≈ 1.4 ไทล์) ให้พอกับแมพตามรีเฟอเรนซ์

/// สเกล u ให้พอดีพื้นที่ w×h — หน้าเมนู/creator/talk (ตัวใหญ่สุดไม่โดนครอป)
/// `portrait` = ใช้ภาพ portrait (ด้านหน้า) แทนสไปรต์เต็มตัว
pub fn fit_u(w: f32, h: f32, portrait: bool) -> f32 {
    let (dh, dw) = if portrait {
        (41.0, 19.0)
    } else {
        (CHAR_BASE as f32 * CHAR_SCALE, 54.0 * CHAR_SCALE)
    };
    ((h - 4.0) / dh).min((w * 0.96) / dw).max(1.0)
}

fn snap_dir(facing: f32) -> (usize, bool) {
    // facing: y-down radians, 0 = east, PI/2 = south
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

fn frame_of(pose: &Pose) -> (usize, bool) {
    let (row, flip) = snap_dir(pose.facing);
    let left = pose.facing.cos() < -0.05;
    if pose.use_t > 0.0 {
        let t = (1.0 - pose.use_t / 0.5).clamp(0.0, 0.99);
        return (F_PICK + (t * 4.0) as usize, left);
    }
    // ทิศ 0..3 = N, S, E, SE สำหรับชุดเฟรม 4 ทิศ
    let di = match row {
        F_WALK_N => 0,
        F_WALK_S => 1,
        F_WALK_E => 2,
        _ => 3,
    };
    let fam = crate::weapon_art::family(&WEAPONS[pose.weapon]);
    // ชุดเดิน/ยืนถืออาวุธ — อาวุธฝังในมือตัวละครจริง (แบบ Roblox/Minecraft ไม่มีแขนลอย)
    let held: Option<(usize, [usize; 4])> = match fam {
        crate::weapon_art::Family::Swing | crate::weapon_art::Family::Heavy => Some((F_BAT_W, IDLE_BAT)),
        crate::weapon_art::Family::Stab => Some((F_BLADE_W, IDLE_BLADE)),
        crate::weapon_art::Family::Pistol
        | crate::weapon_art::Family::Long
        | crate::weapon_art::Family::Launcher
        | crate::weapon_art::Family::Flame => Some((F_GUN_W, IDLE_GUN)),
        _ => None,
    };
    if pose.swing > 0.0 {
        let t = crate::weapon_art::progress(pose).min(0.99);
        let p4 = |base: usize| base + ((t * 4.0) as usize).min(3);
        let dir4 = |n: usize, s: usize, e: usize, se: usize| match row {
            F_WALK_N => n,
            F_WALK_S => s,
            F_WALK_E => e,
            _ => se,
        };
        match fam {
            // ชก/ขว้างของ = เฟรมเต็มตัว 4 ทิศ (เรียงตาม snap — ไม่ต้องพลิก)
            crate::weapon_art::Family::Fists | crate::weapon_art::Family::Throw => {
                return (p4(dir4(F_PUNCH_N, F_PUNCH_S, F_PUNCH_E, F_PUNCH_SE)), flip);
            }
            crate::weapon_art::Family::Stab => {
                return (p4(dir4(F_BLADE_N, F_BLADE_S, F_BLADE_E, F_BLADE_SE)), flip);
            }
            // เหวี่ยงไม้ = 4 เฟรม (ภาพ generate) — ต้นฉบับหันตะวันออก → กลับด้านเมื่อหันซ้าย
            crate::weapon_art::Family::Swing | crate::weapon_art::Family::Heavy => {
                return (F_BAT + ((t * 4.0) as usize).min(3), left);
            }
            // ปืน = ท่าเล็งค้างในเฟรมถือ + แสงปากลำกล้องจากรันไทม์
            _ => {
                if let Some((base, idle)) = held {
                    return (base + di * 4 + idle[di], flip);
                }
            }
        }
    }
    if let Some((base, idle)) = held {
        let f = if pose.walk > 0.0 {
            base + di * 4 + ((pose.walk / std::f32::consts::FRAC_PI_2) as usize).rem_euclid(4)
        } else {
            base + di * 4 + idle[di]
        };
        return (f, flip);
    }
    if pose.walk > 0.0 {
        return (row + ((pose.walk / std::f32::consts::FRAC_PI_2) as usize).rem_euclid(4), flip);
    }
    // ยืนนิ่ง = เฟรมเท้าชิดของชุด (ไม่ค้างท่าก้าว) ทุกทิศ
    (row + IDLE_PLAIN[di], flip)
}

/// The character body. `o` is the feet position, `u` the UI pixels per unit.
pub fn body(look: &Look, pose: &Pose, o: Vec2, u: f32) {
    let gender = is_female(look) as usize;
    let variant = (look.col[S_TOP] as usize).min(CHAR_VARIANTS - 1);
    let tint = if pose.flash { Color::new(1.0, 0.45, 0.45, 1.0) } else { WHITE };
    let bob = if pose.walk > 0.0 { (pose.walk * 2.0).sin().abs() * 1.2 } else { (pose.time * 2.5).sin() * 0.4 };
    if pose.portrait {
        let h = 41.0 * u + bob * u * 0.5;
        let w = 41.0 * u * PORTRAIT_W as f32 / PORTRAIT_H as f32;
        PORTRAIT_TEX.with(|t| draw_texture_ex(t, o.x - w / 2.0, o.y - h, tint, DrawTextureParams {
            source: Some(Rect::new((variant as u16 * PORTRAIT_W) as f32, (gender as u16 * PORTRAIT_H) as f32, PORTRAIT_W as f32, PORTRAIT_H as f32)),
            dest_size: Some(vec2(w, h)),
            ..Default::default()
        }));
        return;
    }
    let (frame, flip) = frame_of(pose);
    let squash = if pose.crouch { 0.85 } else { 1.0 };
    let k = u * CHAR_SCALE;
    let (cw, ch) = (CHAR_FW as f32 * k, CHAR_FH as f32 * k * squash);
    let (cx, cy) = char_cell(gender, variant, frame);
    CHAR_TEX.with(|t| draw_texture_ex(t, o.x - cw / 2.0, o.y - CHAR_BASE as f32 * k * squash - bob * u, tint, DrawTextureParams {
        source: Some(Rect::new(cx as f32, cy as f32, CHAR_FW as f32, CHAR_FH as f32)),
        dest_size: Some(vec2(cw, ch)),
        flip_x: flip,
        ..Default::default()
    }));
}

/// Knocked down: the front frame lying on its side.
pub fn down(look: &Look, o: Vec2, u: f32) {
    let gender = is_female(look) as usize;
    let variant = (look.col[S_TOP] as usize).min(CHAR_VARIANTS - 1);
    let (cx, cy) = char_cell(gender, variant, F_WALK_S);
    let k = u * CHAR_SCALE;
    CHAR_TEX.with(|t| draw_texture_ex(t, o.x - CHAR_FW as f32 * k / 2.0, o.y - CHAR_BASE as f32 * k, Color::new(1.0, 1.0, 1.0, 0.92), DrawTextureParams {
        source: Some(Rect::new(cx as f32, cy as f32, CHAR_FW as f32, CHAR_FH as f32)),
        dest_size: Some(vec2(CHAR_FW as f32 * k, CHAR_FH as f32 * k)),
        rotation: std::f32::consts::FRAC_PI_2,
        pivot: Some(o),
        ..Default::default()
    }));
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
        CarKind::Cruiser => ("police_0_0", false),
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
