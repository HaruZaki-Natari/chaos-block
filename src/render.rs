//! Procedural pixel-art rendering: layered characters, tiles, vehicles and effects.
use crate::data::*;
use crate::game::*;
use crate::model::Look;
use crate::world::*;
use macroquad::prelude::*;

pub fn hex(c: u32) -> Color { Color::from_rgba((c >> 16) as u8, (c >> 8) as u8, c as u8, 255) }
pub fn shade(c: Color, f: f32) -> Color { Color::new((c.r * f).min(1.0), (c.g * f).min(1.0), (c.b * f).min(1.0), c.a) }

/// World-to-screen transform.
#[derive(Clone, Copy)]
pub struct View { pub cam: Vec2, pub zoom: f32 }

impl View {
    pub fn pt(&self, p: Vec2) -> Vec2 { (p - self.cam) * self.zoom + vec2(screen_width(), screen_height()) / 2.0 }
    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, c: Color) {
        let p = self.pt(vec2(x, y));
        draw_rectangle(p.x.floor(), p.y.floor(), (w * self.zoom).ceil(), (h * self.zoom).ceil(), c);
    }
    pub fn circle(&self, p: Vec2, r: f32, c: Color) { let p = self.pt(p); draw_circle(p.x, p.y, r * self.zoom, c); }
    pub fn line(&self, a: Vec2, b: Vec2, t: f32, c: Color) { let (a, b) = (self.pt(a), self.pt(b)); draw_line(a.x, a.y, b.x, b.y, t * self.zoom, c); }
}

pub struct Pose { pub facing: f32, pub walk: f32, pub swing: f32, pub weapon: usize, pub crouch: bool, pub flash: bool, pub time: f32, pub pack: f32, pub dirt: f32, pub reload: bool }

impl Default for Pose {
    fn default() -> Self { Pose { facing: 1.57, walk: 0.0, swing: 0.0, weapon: 0, crouch: false, flash: false, time: 0.0, pack: 0.0, dirt: 0.0, reload: false } }
}

/// Draws one character. `o` is the feet position and `u` the size of one art pixel.
pub fn character(look: &Look, pose: &Pose, o: Vec2, u: f32) {
    let col = |s: usize| hex(SWATCHES[look.col[s] as usize]);
    let skin = hex(SKINS[look.col[S_SKIN] as usize]);
    let dark = hex(0x15121a);
    let broad = look.opt[S_BUILD] as f32 - 1.0;
    let (fx, fy) = (pose.facing.cos(), pose.facing.sin());
    let back = fy < -0.6;
    let side: f32 = if fx.abs() > fy.abs() { fx.signum() } else { 0.0 };
    let step = if pose.walk > 0.0 { pose.walk.sin() } else { 0.0 };
    let bob = if pose.walk > 0.0 { (pose.walk * 2.0).sin().abs() } else { (pose.time * 2.5).sin() * 0.3 };
    let crouch = if pose.crouch { 2.0 } else { 0.0 };
    draw_ellipse(o.x, o.y, 6.0 * u, 2.5 * u, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));

    // Parts are gathered first so a single outline pass can surround every layer.
    let mut parts: Vec<(f32, f32, f32, f32, Color)> = Vec::with_capacity(48);
    let mut add = |x: f32, y: f32, w: f32, h: f32, c: Color| parts.push((x, y - bob * 0.5, w, h, c));
    let tw = 8.0 + broad * 2.0;
    let torso_y = -12.0 + crouch;
    let head_y = -20.0 + crouch;

    if look.opt[S_ARMOR] == 3 { add(-tw / 2.0 - 1.0, torso_y, tw + 2.0, 10.0, col(S_ARMOR)); }
    if pose.pack > 0.05 && look.opt[S_PACK] == 0 && !back { let s = 2.0 + pose.pack.min(1.0) * 3.0; add(-tw / 2.0 - s + 1.0, torso_y + 1.0, s, 7.0, hex(0x7a5a32)); add(tw / 2.0 - 1.0, torso_y + 1.0, s, 7.0, hex(0x7a5a32)); }

    // Legs and shoes.
    let shorts = look.opt[S_PANTS] == 3;
    let pants = col(S_PANTS);
    for (k, lx) in [(-1.0f32, -3.5f32), (1.0, 0.5)] {
        let lift = (step * k).max(0.0) * 2.0;
        add(lx, -5.0 - lift + crouch * 0.5, 3.0, 4.0 - crouch * 0.5, if shorts { skin } else { pants });
        if shorts { add(lx, -5.0 - lift, 3.0, 2.0, pants); }
        if look.opt[S_PANTS] == 1 { add(lx + if k < 0.0 { 0.0 } else { 2.0 }, -4.0 - lift, 1.0, 1.5, shade(pants, 0.7)); }
        if look.opt[S_KNEES] == 1 { add(lx, -3.5 - lift, 3.0, 1.5, hex(0x333338)); }
        let boot = [1.5, 2.5, 3.0][look.opt[S_SHOES] as usize];
        add(lx - 0.5, -lift - boot + 0.5, 4.0, boot, col(S_SHOES));
    }

    // Torso.
    let top = col(S_TOP);
    let kind = look.opt[S_TOP];
    add(-tw / 2.0, torso_y, tw, 8.0 - crouch * 0.5, top);
    add(-tw / 2.0, torso_y, tw, 1.0, shade(top, 1.35));
    // Rim light on the top edge for readability against dark ground.
    if !pose.flash { add(-tw / 2.0, torso_y, tw, 0.8, shade(top, 1.55)); }
    match kind {
        1 => { add(-tw / 2.0, torso_y, 1.5, 3.0, skin); add(tw / 2.0 - 1.5, torso_y, 1.5, 3.0, skin); }
        2 => { add(-2.5, torso_y, 5.0, 1.5, shade(top, 0.7)); add(-2.5, torso_y + 5.0, 5.0, 2.0, shade(top, 0.8)); }
        3 if !back => { add(-1.0, torso_y, 2.0, 8.0, hex(0xd8d8d8)); add(-2.0, torso_y, 1.0, 5.0, shade(top, 0.6)); add(1.0, torso_y, 1.0, 5.0, shade(top, 0.6)); }
        4 if !back => { add(-0.5, torso_y, 1.0, 7.0, hex(0x30303a)); add(-2.0, torso_y, 4.0, 1.0, hex(0xf4f4f4)); }
        _ => {}
    }
    match look.opt[S_ARMOR] {
        1 => { let c = col(S_ARMOR); add(-tw / 2.0 + 0.5, torso_y + 1.0, tw - 1.0, 5.5, c); add(-2.5, torso_y + 3.0, 2.0, 2.0, shade(c, 1.4)); add(0.5, torso_y + 3.0, 2.0, 2.0, shade(c, 1.4)); }
        2 => { let c = col(S_ARMOR); add(-tw / 2.0 - 1.0, torso_y, tw + 2.0, 7.0, c); add(-tw / 2.0 - 1.5, torso_y, 3.0, 3.0, shade(c, 1.3)); add(tw / 2.0 - 1.5, torso_y, 3.0, 3.0, shade(c, 1.3)); }
        _ => {}
    }
    add(-tw / 2.0, torso_y + 7.0 - crouch * 0.5, tw, 1.0, hex(0x2a2420));
    if back && look.opt[S_ARMOR] == 3 { add(-tw / 2.0 - 1.0, torso_y, tw + 2.0, 10.0, col(S_ARMOR)); }
    if back && pose.pack > 0.05 && look.opt[S_PACK] == 0 { let s = 4.0 + pose.pack.min(1.0) * 4.0; add(-s / 2.0, torso_y + 0.5, s, s, hex(0x7a5a32)); }

    // Head.
    add(-5.0, head_y, 10.0, 8.5, skin);
    let hc = col(S_HAIR);
    match look.opt[S_HAIR] {
        0 => { add(-5.5, head_y - 1.5, 11.0, 3.5, hc); add(-5.5, head_y, 2.0, 4.0, hc); }
        1 => add(-4.5, head_y - 0.5, 9.0, 2.0, shade(hc, 0.8)),
        2 => { add(-5.5, head_y - 1.5, 11.0, 3.5, hc); add(-6.0, head_y + 1.0, 2.0, 9.0, hc); add(4.0, head_y + 1.0, 2.0, 9.0, hc); }
        3 => { add(-6.0, head_y - 2.0, 12.0, 4.0, hc); add(-6.0, head_y, 2.5, 7.0, hc); add(3.5, head_y, 2.5, 7.0, hc); add(-3.0, head_y - 3.0, 3.0, 2.0, hc); add(1.0, head_y - 3.0, 3.0, 2.0, hc); }
        4 => { add(-6.0, head_y - 3.0, 12.0, 5.0, hc); add(-6.5, head_y + 1.0, 2.5, 10.0, hc); add(4.0, head_y + 1.0, 2.5, 10.0, hc); }
        5 => { add(-5.5, head_y - 1.0, 11.0, 3.0, hc); for i in 0..4 { add(-7.0, head_y + i as f32 * 2.5, 2.0, 2.0, hc); add(5.0, head_y + i as f32 * 2.5, 2.0, 2.0, hc); } }
        _ => add(-2.0, head_y + 0.5, 3.0, 1.0, shade(skin, 1.2)),
    }
    if back {
        if !matches!(look.opt[S_HAIR], 1 | 6) { add(-5.0, head_y, 10.0, 7.0, hc); }
    } else {
        let e = side * 1.5;
        let ey = head_y + 3.5;
        add(-3.0 + e, ey, 1.5, 2.0, dark);
        add(1.5 + e, ey, 1.5, 2.0, dark);
        match look.opt[S_FACE] {
            1 => { add(-3.5 + e, ey - 1.0, 2.5, 0.8, dark); add(1.0 + e, ey - 1.0, 2.5, 0.8, dark); }
            2 => add(0.0 + e, ey + 3.0, 2.5, 0.8, dark),
            3 => { add(1.0 + e, ey - 0.5, 2.5, 3.0, hex(0x7a3a70)); add(-2.0, head_y + 1.0, 1.0, 3.0, hex(0xb02828)); }
            _ => add(-1.0 + e, ey + 3.0, 2.0, 0.7, shade(skin, 0.6)),
        }
        match look.opt[S_BEARD] {
            1 => add(-3.0 + e, head_y + 7.0, 6.0, 1.5, shade(skin, 0.7)),
            2 => add(-1.5 + e, head_y + 7.0, 3.0, 2.5, col(S_BEARD)),
            3 => add(-4.0 + e, head_y + 6.0, 8.0, 3.5, col(S_BEARD)),
            _ => {}
        }
        match look.opt[S_MARKS] {
            1 => add(2.5 + e, head_y + 2.0, 0.8, 5.0, hex(0xa05050)),
            2 => add(-4.0 + e, head_y + 6.0, 2.0, 2.0, hex(0x2f5a6a)),
            3 => add(-2.0, torso_y - 0.5, 2.0, 1.5, hex(0x2f5a6a)),
            _ => {}
        }
        let m = col(S_MASK);
        match look.opt[S_MASK] {
            1 => add(-3.0 + e, head_y + 5.5, 6.0, 3.0, hex(0xbfe0ee)),
            2 => { add(-4.5 + e, head_y + 5.5, 9.0, 3.0, m); add(-2.0 + e, head_y + 8.5, 4.0, 1.5, m); }
            3 => { add(-4.0 + e, head_y + 3.0, 8.0, 5.5, hex(0x404448)); add(-3.0 + e, head_y + 3.5, 2.0, 2.0, hex(0x9fe0c0)); add(1.0 + e, head_y + 3.5, 2.0, 2.0, hex(0x9fe0c0)); add(-1.5 + e, head_y + 7.0, 3.0, 3.0, hex(0x25282c)); }
            4 => { add(-4.0 + e, head_y + 2.0, 8.0, 7.0, hex(0xece6d8)); add(-2.5 + e, head_y + 4.0, 1.5, 1.5, dark); add(1.0 + e, head_y + 4.0, 1.5, 1.5, dark); add(-0.5 + e, head_y + 2.0, 1.0, 1.5, hex(0xb83232)); }
            5 => { add(-4.0 + e, head_y + 2.0, 8.0, 7.0, hex(0xf8f8f8)); add(-2.5 + e, head_y + 3.5, 1.5, 2.0, hex(0x3c8fc0)); add(1.0 + e, head_y + 3.5, 1.5, 2.0, hex(0x3c8fc0)); add(-1.0 + e, head_y + 5.5, 2.0, 1.5, hex(0xd83232)); add(-2.5 + e, head_y + 7.5, 5.0, 1.0, hex(0xd83232)); }
            _ => {}
        }
        match look.opt[S_EYES] {
            1 => { add(-4.0 + e, ey - 0.3, 3.5, 2.3, hex(0x101018)); add(0.5 + e, ey - 0.3, 3.5, 2.3, hex(0x101018)); add(-0.5 + e, ey, 1.0, 0.8, hex(0x101018)); }
            2 => for x in [-3.8, 0.8] { add(x + e, ey - 0.6, 3.0, 0.6, hex(0xc8ccd8)); add(x + e, ey + 2.0, 3.0, 0.6, hex(0xc8ccd8)); },
            _ => {}
        }
    }
    let hat = col(S_HAT);
    match look.opt[S_HAT] {
        1 => { add(-5.5, head_y - 2.0, 11.0, 3.5, hat); if !back { add(-4.0 + side * 3.0, head_y + 1.0, 8.0, 1.2, shade(hat, 0.7)); } }
        2 => { add(-5.5, head_y - 2.5, 11.0, 4.0, hat); add(-5.5, head_y + 1.0, 11.0, 1.5, shade(hat, 1.3)); }
        3 => { add(-6.0, head_y - 2.5, 12.0, 6.0, hat); add(-5.0, head_y - 2.0, 3.0, 1.0, shade(hat, 1.6)); if !back { add(-4.0 + side * 1.5, head_y + 2.5, 8.0, 3.5, hex(0x6fc0e8)); } }
        4 => { add(-5.5, head_y - 2.0, 11.0, 3.0, hat); add(-6.0, head_y + 0.5, 12.0, 1.2, dark); add(-1.0, head_y - 1.0, 2.0, 1.5, hex(0xf0c840)); }
        5 => { add(-6.0, head_y - 2.0, 12.0, 4.5, hex(0x55663a)); add(-6.5, head_y + 2.0, 13.0, 1.0, hex(0x3c4a28)); }
        6 | 7 => { add(-5.0, head_y - 2.5, 10.0, 1.2, dark); let s = if look.opt[S_HAT] == 6 { 3.5 } else { 2.5 }; add(-6.0 - s / 2.0 + 1.0, head_y + 2.0, s, s + 1.0, hat); add(5.0 - 1.0 + (2.0 - s / 2.0), head_y + 2.0, s, s + 1.0, hat); }
        _ => {}
    }

    for &(x, y, w, h, _) in &parts { draw_rectangle(o.x + (x - 0.8) * u, o.y + (y - 0.8) * u, (w + 1.6) * u, (h + 1.6) * u, dark); }
    for &(x, y, w, h, c) in &parts {
        draw_rectangle(o.x + x * u, o.y + y * u, w * u, h * u, if pose.flash { WHITE } else { c });
    }

    // Arms aim independently of the body; melee swings wind up, strike and recover.
    let w = &WEAPONS[pose.weapon];
    let shoulder = o + vec2(0.0, torso_y + 2.5 - bob * 0.5) * u;
    let swing = if pose.swing > 0.0 && w.class == Class::Melee { let t = 1.0 - (pose.swing / 0.3).min(1.0); if t < 0.25 { -1.6 * t * 4.0 } else { -1.6 + 2.8 * ((t - 0.25) / 0.45).min(1.0) } } else { 0.0 };
    let recoil = if pose.swing > 0.0 && w.class != Class::Melee { (pose.swing / 0.3).min(1.0) * 2.0 } else { 0.0 };
    let armed = pose.weapon != 0 || pose.swing > 0.0;
    for k in [-1.0f32, 1.0] {
        let from = shoulder + vec2(k * (tw / 2.0 + 0.5), 0.0) * u;
        let main = k > 0.0;
        let angle = if armed && (main || w.class != Class::Melee) { pose.facing + swing - if pose.reload && main { 0.55 } else { 0.0 } } else { 1.57 - k * 0.15 + step * k * 0.5 };
        let len = if main { 6.0 - recoil } else { 5.0 };
        let dir = vec2(angle.cos(), angle.sin());
        let hand = from + dir * len * u;
        let sleeve = if kind == 1 { skin } else { top };
        draw_line(from.x, from.y, hand.x, hand.y, 4.2 * u, dark);
        draw_line(from.x, from.y, hand.x, hand.y, 2.6 * u, if pose.flash { WHITE } else { sleeve });
        if look.opt[S_MARKS] == 4 && kind <= 1 { let m = from.lerp(hand, 0.6); draw_rectangle(m.x - u, m.y - u, 2.0 * u, 2.0 * u, hex(0x2f5a6a)); }
        let glove = match look.opt[S_GLOVES] { 1 => hex(0x3a2a20), 2 => hex(0xe8e0d0), 3 => hex(0x9aa4b0), _ => skin };
        draw_rectangle(hand.x - 1.5 * u, hand.y - 1.5 * u, 3.0 * u, 3.0 * u, glove);
        if look.opt[S_JEWEL] != 0 && main == (look.opt[S_JEWEL] != 1) { let m = from.lerp(hand, 0.8); draw_rectangle(m.x - u, m.y - u, 2.0 * u, 2.0 * u, hex(0xf0c840)); }
        if main && pose.weapon != 0 { held(pose.weapon, hand, dir, u); }
    }
    // Grime and blood accumulate on the body.
    let spots = (pose.dirt * 8.0) as usize;
    for i in 0..spots {
        let (x, y) = (((i * 37) % 9) as f32 - 4.0, ((i * 53) % 17) as f32 - 16.0);
        draw_rectangle(o.x + x * u, o.y + y * u, 1.5 * u, 1.5 * u, if i % 2 == 0 { hex(0x8a1c20) } else { hex(0x4a3a28) });
    }
}

fn held(weapon: usize, hand: Vec2, dir: Vec2, u: f32) {
    let w = &WEAPONS[weapon];
    let (len, thick, color) = match w.class {
        Class::Gun => (4.0 + (w.range / 90.0), 2.4, 0x3a3e48),
        Class::Launcher => (11.0, 4.0, 0x4f6a3a),
        Class::Flame => (8.0, 3.0, 0xb8503a),
        Class::Thrown => (2.5, 3.0, 0x6fae6a),
        Class::Melee => (w.range / 6.0, if w.weight > 4.0 { 3.0 } else { 1.8 }, if w.name.contains("Bat") || w.name.contains("Broom") { 0xb0844a } else { 0xc8d0da }),
    };
    let end = hand + dir * len * u;
    draw_line(hand.x, hand.y, end.x, end.y, (thick + 1.4) * u, hex(0x15121a));
    draw_line(hand.x, hand.y, end.x, end.y, thick * u, hex(color));
    if w.name.contains("Axe") || w.name.contains("Sledge") || w.name.contains("Sign") || w.name.contains("Chair") {
        draw_rectangle(end.x - 3.0 * u, end.y - 3.0 * u, 6.0 * u, 6.0 * u, hex(if w.name.contains("Sign") { 0xd83232 } else { 0x8a929c }));
    }
}

fn hash(x: i32, y: i32) -> u32 { (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) }

fn tile(v: &View, g: &Game, tx: i32, ty: i32) {
    let t = g.world.get(tx, ty);
    let (x, y) = (tx as f32 * TILE, ty as f32 * TILE);
    let h = hash(tx, ty) >> 7;
    let speck = |c: Color, f: f32| for k in 0..3 { let s = h >> (k * 5); v.rect(x + (s % 28) as f32, y + ((s >> 3) % 28) as f32, 2.0, 2.0, shade(c, f)); };
    let base = |c: u32| { let c = shade(hex(c), 0.96 + (h % 8) as f32 * 0.01); v.rect(x, y, TILE, TILE, c); c };
    match t {
        Tile::Grass => { let c = base(0x5a9a46); speck(c, 1.25); }
        Tile::Road => {
            let c = base(0x3c404a); speck(c, 1.15);
            let (lx, ly) = (tx.rem_euclid(50), ty.rem_euclid(50));
            if (lx == 1 || lx == 25) && ty % 2 == 0 && !(ly < 4 || (24..28).contains(&ly)) { v.rect(x + 30.0, y + 4.0, 4.0, 20.0, hex(0xe8c850)); }
            if (ly == 1 || ly == 25) && tx % 2 == 0 && !(lx < 4 || (24..28).contains(&lx)) { v.rect(x + 4.0, y + 30.0, 20.0, 4.0, hex(0xe8c850)); }
        }
        Tile::Sidewalk => { base(0xa8a49a); v.rect(x, y, TILE, 1.0, hex(0x88847c)); v.rect(x, y, 1.0, TILE, hex(0x88847c)); }
        Tile::Concrete => { let c = base(0x8a8a88); speck(c, 0.85); }
        Tile::Sand => { let c = base(0xb89a6a); speck(c, 0.8); }
        Tile::Floor => { base(0xa87c52); for k in 0..4 { v.rect(x, y + k as f32 * 8.0, TILE, 1.0, hex(0x865e3c)); } }
        Tile::Water => { base(0x2f6fb0); let o = ((g.time * 1.5 + (h % 7) as f32).sin() * 4.0) + 8.0; v.rect(x + o, y + 8.0, 10.0, 2.0, hex(0x6fb0e0)); }
        Tile::Wall | Tile::Window | Tile::Door => {
            let wall = hex(district_at(x, y).wall_color());
            v.rect(x, y, TILE, TILE, shade(wall, 0.55));
            v.rect(x, y, TILE, 20.0, wall);
            v.rect(x, y, TILE, 3.0, shade(wall, 1.3));
            if t == Tile::Window {
                v.rect(x + 5.0, y + 5.0, 22.0, 20.0, hex(0x2a2e3a));
                v.rect(x + 7.0, y + 7.0, 18.0, 16.0, if g.night() { hex(0xf8d870) } else { hex(0x8fd0f0) });
                v.rect(x + 15.0, y + 7.0, 2.0, 16.0, hex(0x2a2e3a));
            } else if t == Tile::Door {
                v.rect(x + 4.0, y + 3.0, 24.0, 29.0, hex(0x6a4428));
                v.rect(x + 22.0, y + 18.0, 3.0, 3.0, hex(0xf0c840));
            } else {
                for k in 0..3 { v.rect(x + ((k * 11 + (ty & 1) * 5) % 30) as f32, y + 5.0 + k as f32 * 6.0, 1.0, 6.0, shade(wall, 0.75)); }
            }
            let max = t.max_hp();
            if g.world.hp[ty as usize * W + tx as usize] < max * 0.6 { v.line(vec2(x + 6.0, y + 4.0), vec2(x + 18.0, y + 18.0), 1.5, BLACK); v.line(vec2(x + 18.0, y + 18.0), vec2(x + 12.0, y + 30.0), 1.5, BLACK); }
        }
        Tile::Fence => { base(0x8a8a88); v.rect(x, y + 12.0, TILE, 3.0, hex(0x50545c)); for k in 0..4 { v.rect(x + 3.0 + k as f32 * 8.0, y + 6.0, 3.0, 20.0, hex(0x70767e)); } }
        Tile::Rubble => { let c = base(0x6a625a); speck(c, 1.5); v.rect(x + (h % 20) as f32, y + ((h >> 4) % 20) as f32, 9.0, 6.0, hex(0x8a8078)); v.rect(x + ((h >> 8) % 24) as f32, y + ((h >> 2) % 24) as f32, 6.0, 5.0, hex(0x48423c)); }
        Tile::Tree => { base(0x5a9a46); v.circle(vec2(x + 18.0, y + 22.0), 13.0, Color::new(0.0, 0.0, 0.0, 0.3)); v.rect(x + 13.0, y + 16.0, 6.0, 12.0, hex(0x6a4428)); v.circle(vec2(x + 16.0, y + 12.0), 15.0, hex(0x1f4a28)); v.circle(vec2(x + 16.0, y + 11.0), 13.0, hex(0x3f7a35)); v.circle(vec2(x + 12.0, y + 7.0), 5.0, hex(0x62a048)); }
    }
}

fn prop(v: &View, p: &Prop) {
    use PropKind::*;
    let (x, y) = (p.x, p.y);
    let f = |c: u32| if p.flash > 0.0 { WHITE } else { hex(c) };
    let boxed = |w: f32, h: f32, c: u32| { v.rect(x - w / 2.0 - 1.5, y - h / 2.0 - 1.5, w + 3.0, h + 3.0, hex(0x15121a)); v.rect(x - w / 2.0, y - h / 2.0, w, h, f(c)); v.rect(x - w / 2.0, y - h / 2.0, w, 3.0, shade(f(c), 1.3)); };
    match p.kind {
        Trash => { boxed(14.0, 18.0, 0x7a8490); v.rect(x - 8.0, y - 11.0, 16.0, 4.0, f(0x9aa4b0)); }
        Dumpster => { boxed(28.0, 18.0, 0x2f7a50); v.rect(x - 14.0, y - 3.0, 28.0, 2.0, f(0x1f5a38)); }
        Barrel => { boxed(16.0, 20.0, 0xc83c30); v.rect(x - 8.0, y - 2.0, 16.0, 3.0, f(0xf0c840)); }
        GasTank => { v.circle(vec2(x, y), 11.0, hex(0x15121a)); v.circle(vec2(x, y), 9.5, f(0xe8e8e0)); v.rect(x - 3.0, y - 13.0, 6.0, 5.0, f(0xc83c30)); }
        Crate => { boxed(20.0, 20.0, 0xb0844a); v.line(vec2(x - 9.0, y - 9.0), vec2(x + 9.0, y + 9.0), 2.0, f(0x6a4a28)); }
        Chair => { boxed(12.0, 12.0, 0x8a5a32); v.rect(x - 6.0, y - 12.0, 12.0, 5.0, f(0x6a4428)); }
        Table => { boxed(24.0, 16.0, 0xc09060); v.rect(x - 3.0, y - 3.0, 6.0, 6.0, f(0xf0f0f0)); }
        Sign => { v.rect(x - 1.5, y - 4.0, 3.0, 16.0, f(0x888888)); v.circle(vec2(x, y - 8.0), 9.0, f(0xd83232)); v.rect(x - 6.0, y - 10.0, 12.0, 4.0, f(0xffffff)); }
        Cone => { boxed(12.0, 4.0, 0xe8842c); v.rect(x - 3.0, y - 12.0, 6.0, 11.0, f(0xe8842c)); v.rect(x - 4.0, y - 7.0, 8.0, 3.0, f(0xffffff)); }
        Extinguisher => { boxed(8.0, 16.0, 0xd83232); v.rect(x - 2.0, y - 12.0, 7.0, 3.0, f(0x333333)); }
        Broom => { v.line(vec2(x - 8.0, y + 8.0), vec2(x + 6.0, y - 10.0), 3.0, f(0xb0844a)); v.rect(x - 13.0, y + 5.0, 10.0, 7.0, f(0xd8bd5c)); }
        Hydrant => { boxed(10.0, 14.0, 0xd8a020); v.rect(x - 8.0, y - 2.0, 16.0, 4.0, f(0xd8a020)); }
        Safe => { boxed(20.0, 22.0, 0x50586a); v.circle(vec2(x, y), 5.0, f(0xc8d0da)); }
        Register => { boxed(20.0, 14.0, 0x3a4a5a); v.rect(x - 6.0, y - 5.0, 12.0, 5.0, f(0x6fe090)); }
        PunchBag => { v.rect(x - 1.0, y - 24.0, 2.0, 10.0, f(0x333333)); boxed(14.0, 28.0, 0xa83838); }
        Treadmill => { boxed(18.0, 30.0, 0x50545c); v.rect(x - 7.0, y - 8.0, 14.0, 20.0, f(0x22242a)); }
        Weights => { v.rect(x - 14.0, y - 2.0, 28.0, 4.0, f(0xc8d0da)); for o in [-14.0, 10.0] { v.rect(x + o, y - 9.0, 5.0, 18.0, f(0x22242a)); } }
        Bookshelf => { boxed(28.0, 20.0, 0x6a4428); for k in 0..7 { v.rect(x - 12.0 + k as f32 * 3.5, y - 6.0, 3.0, 12.0, f([0xc83c30, 0x3c8fc0, 0x5a8f3c, 0xd9bd3c][k % 4])); } }
        Vending => { boxed(20.0, 30.0, 0x3c6fc0); v.rect(x - 7.0, y - 11.0, 14.0, 14.0, f(0xbfe8ff)); }
        Workbench => { boxed(30.0, 16.0, 0x8a6a4a); v.rect(x - 8.0, y - 6.0, 10.0, 3.0, f(0x9aa4b0)); }
    }
}

fn car(v: &View, c: &Car, occupied_color: bool) {
    let (.., len, wid) = c.kind.spec();
    let rot = c.heading;
    let body = if c.hp <= 0.0 { hex(0x2a2624) } else if c.flash > 0.0 { WHITE } else { hex(c.kind.color()) };
    let part = |ox: f32, oy: f32, w: f32, h: f32, col: Color| {
        let p = v.pt(c.pos + Vec2::from_angle(rot).rotate(vec2(ox, oy)));
        draw_rectangle_ex(p.x, p.y, w * v.zoom, h * v.zoom, DrawRectangleParams { offset: vec2(0.5, 0.5), rotation: rot, color: col });
    };
    part(3.0, 4.0, len + 2.0, wid + 2.0, Color::new(0.0, 0.0, 0.0, 0.3));
    for (sx, sy) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] { part(sx * len * 0.3, sy * wid * 0.5, 10.0, 6.0, hex(0x141418)); }
    part(0.0, 0.0, len + 3.0, wid + 3.0, hex(0x15121a));
    part(0.0, 0.0, len, wid, body);
    if c.kind == CarKind::Bike { part(0.0, 0.0, 10.0, 8.0, hex(0x22242a)); return; }
    part(len * 0.14, 0.0, len * 0.18, wid - 6.0, hex(0x8fd0f0));
    part(-len * 0.28, 0.0, len * 0.12, wid - 7.0, hex(0x5a8ab0));
    part(-len * 0.08, 0.0, len * 0.26, wid - 5.0, shade(body, 1.2));
    part(len * 0.48, -wid * 0.3, 3.0, 5.0, hex(0xfff0a0));
    part(len * 0.48, wid * 0.3, 3.0, 5.0, hex(0xfff0a0));
    match c.kind {
        CarKind::Cruiser => { part(-4.0, -4.0, 5.0, 7.0, hex(0xe03030)); part(-4.0, 4.0, 5.0, 7.0, hex(0x3060e0)); }
        CarKind::Taxi => part(-4.0, 0.0, 6.0, 10.0, hex(0x202020)),
        CarKind::Van => part(-len * 0.2, 0.0, 12.0, 12.0, hex(0xd9bd3c)),
        CarKind::Truck => part(-len * 0.27, 0.0, len * 0.4, wid - 4.0, hex(0xb0a890)),
        _ => {}
    }
    if occupied_color && c.occupied { part(2.0, 0.0, 7.0, 7.0, hex(0xe8b88a)); }
    if c.hp > 0.0 && c.hp < c.kind.spec().3 * 0.4 { v.circle(c.pos + vec2((get_time() * 9.0).sin() as f32 * 4.0, -10.0), 7.0, Color::new(0.2, 0.2, 0.2, 0.7)); }
}

pub fn view_for(g: &Game) -> View {
    let zoom = (screen_width().min(screen_height()) / 420.0).max(0.6);
    let mut cam = g.ppos();
    if g.shake > 0.0 { cam += vec2((g.time * 83.0).sin(), (g.time * 97.0).cos()) * g.shake * 0.5; }
    View { cam, zoom }
}

pub fn world(g: &Game, v: &View) {
    let half = vec2(screen_width(), screen_height()) / (2.0 * v.zoom) + vec2(TILE * 2.0, TILE * 2.0);
    let (a, b) = (v.cam - half, v.cam + half);
    let visible = |p: Vec2| p.x > a.x && p.x < b.x && p.y > a.y && p.y < b.y;
    clear_background(hex(0x2f6fb0));
    for ty in (a.y / TILE).floor() as i32..=(b.y / TILE).ceil() as i32 {
        for tx in (a.x / TILE).floor() as i32..=(b.x / TILE).ceil() as i32 { tile(v, g, tx, ty); }
    }
    for s in &g.world.stores {
        let p = vec2(s.x, s.y);
        if visible(p) { v.circle(p, 10.0, Color::new(1.0, 0.85, 0.3, 0.45)); label(v.pt(p - vec2(0.0, 24.0)), s.shop.name(), 8.0 * v.zoom, hex(0xfff0c0)); }
    }
    for p in &g.world.props { if p.hp > 0.0 && visible(vec2(p.x, p.y)) { prop(v, p); } }
    for d in &g.drops {
        if !visible(d.pos) { continue; }
        let bob = (g.time * 4.0 + d.pos.x).sin() * 2.0;
        let c = match &d.loot { Loot::Weapon(w) => WEAPONS[*w].rarity.color(), Loot::Cash(_) => 0x6ddc6d, Loot::Item(..) => 0xe0c090 };
        v.circle(d.pos, 8.0, Color::new(0.0, 0.0, 0.0, 0.3));
        v.rect(d.pos.x - 5.0, d.pos.y - 8.0 + bob, 10.0, 10.0, hex(0x15121a));
        v.rect(d.pos.x - 3.5, d.pos.y - 6.5 + bob, 7.0, 7.0, hex(c));
    }
    for (i, c) in g.cars.iter().enumerate() { if visible(c.pos) { car(v, c, g.driving != Some(i)); } }
    // Sort by height so nearer characters overlap farther ones.
    let mut order: Vec<usize> = (0..g.actors.len()).filter(|&i| visible(g.actors[i].pos) && !(i == 0 && (g.driving.is_some() || g.dead > 0.0))).collect();
    order.sort_by(|&i, &j| g.actors[i].pos.y.total_cmp(&g.actors[j].pos.y));
    for i in order {
        let act = &g.actors[i];
        let at = v.pt(act.pos + vec2(0.0, 8.0));
        if act.down > 0.0 { draw_ellipse(at.x, at.y, 12.0 * v.zoom, 6.0 * v.zoom, 0.0, hex(SWATCHES[act.look.col[S_TOP] as usize])); v.circle(act.pos + vec2(12.0, 6.0), 6.0, hex(SKINS[act.look.col[S_SKIN] as usize])); continue; }
        let player = i == 0;
        let pose = Pose {
            facing: act.facing, walk: if act.vel.length() > 12.0 { act.walk } else { 0.0 }, swing: act.swing,
            weapon: if player { g.profile.weapons[g.profile.equipped].weapon } else { act.weapon },
            crouch: player && g.sneaking, flash: act.flash > 0.0, time: g.time + act.id as f32,
            pack: if player { g.profile.weight() / g.profile.capacity() } else { 0.0 }, dirt: if player { g.dirt } else { 0.0 },
            reload: player && g.reload > 0.0,
        };
        let look = if player { &g.profile.look } else { &act.look };
        if player && g.dodge > 0.0 { v.circle(act.pos, 16.0, Color::new(1.0, 1.0, 1.0, 0.25)); }
        if player && g.combo >= 3 { v.circle(act.pos, 20.0, Color::new(1.0, 0.7, 0.2, 0.3)); }
        character(look, &pose, at, v.zoom * 1.15);
        if act.job_target { label(v.pt(act.pos - vec2(0.0, 28.0)), "!", 16.0 * v.zoom, hex(0xff5050)); }
        // Street-gang badges float over the player when a gang turns on them.
        if player && g.profile.rep[0] <= -8 { label(v.pt(act.pos - vec2(0.0, 48.0)), "!", 20.0 * v.zoom, hex(0xff6a5a)); }
        if player && g.profile.rep[1] <= -8 { label(v.pt(act.pos - vec2(0.0, 48.0)), "+", 20.0 * v.zoom, hex(0x6aa8ff)); }
        if !player && act.hp < act.max_hp { v.rect(act.pos.x - 12.0, act.pos.y - 24.0, 24.0, 3.0, BLACK); v.rect(act.pos.x - 12.0, act.pos.y - 24.0, 24.0 * (act.hp / act.max_hp).max(0.0), 3.0, hex(0xe04040)); }
    }
    for b in &g.bombs { v.circle(b.pos, 5.0, hex(0x15121a)); v.circle(b.pos, 3.5, if WEAPONS[b.weapon].effect == crate::data::Effect::Fire { hex(0xff9030) } else { hex(0x6fae6a) }); }
    for b in &g.bullets { if WEAPONS[b.weapon].class != Class::Flame { v.line(b.pos, b.pos - b.vel * 0.012, 2.5, hex(0xfff0a0)); } }
    for f in &g.fires {
        if !visible(f.pos) { continue; }
        let k = (g.time * 14.0 + f.pos.x).sin();
        v.circle(f.pos, 11.0 + k * 2.0, hex(0xd84018)); v.circle(f.pos + vec2(k * 2.0, -4.0), 7.0, hex(0xff9020)); v.circle(f.pos + vec2(-k, -6.0), 3.5, hex(0xfff070));
    }
    for p in &g.particles { let mut c = hex(p.color); c.a = (p.life * 3.0).min(1.0); v.rect(p.pos.x, p.pos.y, p.size, p.size, c); }
    for s in &g.clouds { v.circle(s.pos, 60.0, Color::new(0.8, 0.82, 0.85, (s.life / 3.0).min(0.7))); }
    for e in &g.events.active {
        if visible(e.pos) && matches!(e.kind, crate::events::EventKind::AirDrop) { for k in 0..6 { v.circle(e.pos + vec2((g.time * 2.0 + k as f32).sin() * 6.0, -(k as f32) * 14.0), 6.0 + k as f32, Color::new(1.0, 0.5, 0.1, 0.5 - k as f32 * 0.07)); } }
    }
    if let Some(Job { kind: JobKind::Deliver(p), .. }) = &g.job { v.circle(*p, 24.0, Color::new(0.3, 1.0, 0.4, 0.35)); }

    // Day/night tint and rain.
    let h = g.profile.clock;
    let dark = if !(5.0..20.0).contains(&h) { 0.45 } else if h < 7.0 { 0.45 * (7.0 - h) / 2.0 } else if h > 18.0 { 0.45 * (h - 18.0) / 2.0 } else { 0.0 };
    if dark > 0.0 { draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.03, 0.05, 0.2, dark)); }
    if g.rain > 0.05 {
        for i in 0..(g.rain * 90.0) as u32 {
            let x = (hash(i as i32, 3) % 2000) as f32 / 2000.0 * screen_width();
            let y = ((hash(i as i32, 9) % 1000) as f32 + g.time * 900.0) % (screen_height() + 40.0) - 20.0;
            draw_line(x, y, x - 4.0, y + 16.0, 1.5, Color::new(0.7, 0.8, 1.0, 0.45));
        }
    }
    // Screen flash (flashbang / EMP feedback).
    if g.flash > 0.01 {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(1.0, 1.0, 1.0, (g.flash * 0.85).min(0.92)));
    }
}

pub fn label(center: Vec2, text: &str, size: f32, color: Color) {
    let size = size.max(8.0) as u16;
    let m = measure_text(text, None, size, 1.0);
    draw_text(text, center.x - m.width / 2.0 + 1.0, center.y + 1.0, size as f32, BLACK);
    draw_text(text, center.x - m.width / 2.0, center.y, size as f32, color);
}
