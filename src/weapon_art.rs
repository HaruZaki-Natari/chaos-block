//! Hands, weapons and their attack animations, one motion per weapon family.
use crate::data::*;
use crate::model::Look;
use crate::render::{hex, Pose};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Family { Fists, Swing, Heavy, Stab, Pistol, Long, Launcher, Throw, Flame }

pub fn family(w: &Weapon) -> Family {
    match w.class {
        Class::Gun if ["Pistol", "Revolver", "Eagle", "Nail Gun"].iter().any(|k| w.name.contains(k)) && !w.name.contains("Machine") => Family::Pistol,
        Class::Gun => Family::Long,
        Class::Launcher if w.name.contains("Flare") => Family::Pistol,
        Class::Launcher => Family::Launcher,
        Class::Thrown => Family::Throw,
        Class::Flame => Family::Flame,
        Class::Melee if w.name.contains("Fists") || w.name.contains("Knuckles") => Family::Fists,
        Class::Melee if ["Knife", "Dagger", "Cleaver", "Baton", "Cutter"].iter().any(|k| w.name.contains(k)) && !w.name.contains("Stun") => Family::Stab,
        Class::Melee if w.weight >= 4.0 => Family::Heavy,
        Class::Melee => Family::Swing,
    }
}

/// How long the attack animation of a weapon lasts, in seconds.
pub fn duration(w: &Weapon) -> f32 { w.cooldown.min(0.3).max(0.01) }

/// 0 at the start of an attack, 1 when it is over.
pub fn progress(pose: &Pose) -> f32 { (1.0 - pose.swing / duration(&WEAPONS[pose.weapon])).clamp(0.0, 1.0) }

const OUTLINE: u32 = 0x15121a;

struct Tool { hand: Vec2, dir: Vec2, u: f32 }

impl Tool {
    /// A straight part from `a` to `b` art pixels along the weapon, shifted `off` to the side.
    fn part(&self, a: f32, b: f32, off: f32, thick: f32, color: u32) {
        let side = vec2(-self.dir.y, self.dir.x) * off * self.u;
        let (p, q) = (self.hand + self.dir * a * self.u + side, self.hand + self.dir * b * self.u + side);
        let lip = self.dir * 0.8 * self.u;
        draw_line(p.x - lip.x, p.y - lip.y, q.x + lip.x, q.y + lip.y, (thick + 1.6) * self.u, hex(OUTLINE));
        draw_line(p.x, p.y, q.x, q.y, thick * self.u, hex(color));
    }
}

fn weapon_shape(w: &Weapon, t: &Tool) {
    let n = w.name;
    if n.contains("Bat") {
        t.part(-2.0, 5.0, 0.0, 1.8, 0x7a5230);
        t.part(5.0, 16.0, 0.0, 3.2, 0xc89458);
        if n.contains("Nail") { for k in [9.0, 12.0, 15.0] { t.part(k, k + 0.8, 2.4, 1.2, 0xd8dde4); t.part(k, k + 0.8, -2.4, 1.2, 0xd8dde4); } }
    } else if n.contains("Sledge") {
        t.part(-3.0, 15.0, 0.0, 1.8, 0x8a5a32);
        for o in [-2.6, 0.0, 2.6] { t.part(13.0, 19.0, o, 2.8, 0x6a7078); }
    } else if n.contains("Axe") {
        t.part(-3.0, 16.0, 0.0, 1.8, 0x8a5a32);
        let head = if n.contains("Fire") { 0xd83232 } else { 0x9aa4b0 };
        t.part(11.0, 16.0, 2.4, 3.0, head);
        t.part(10.0, 17.0, 4.6, 1.6, 0xe0e6ee);
        if n.contains("Twin") { t.part(11.0, 16.0, -2.4, 3.0, head); t.part(10.0, 17.0, -4.6, 1.6, 0xe0e6ee); }
    } else if n.contains("Katana") || n.contains("Sword") || n.contains("Machete") {
        let len = if n.contains("Machete") { 14.0 } else { 19.0 };
        t.part(-3.0, 2.0, 0.0, 1.8, 0x3a2a20);
        for o in [-2.0, 2.0] { t.part(2.0, 3.0, o, 1.4, 0xd9bd3c); }
        t.part(3.0, len, 0.0, if n.contains("Katana") { 1.6 } else { 2.6 }, 0xdfe6ee);
    } else if n.contains("Knife") || n.contains("Dagger") || n.contains("Cleaver") {
        t.part(-2.0, 2.0, 0.0, 1.8, 0x3a2a20);
        t.part(2.0, if n.contains("Pocket") { 6.0 } else { 9.0 }, 0.0, if n.contains("Cleaver") { 4.0 } else { 1.8 }, 0xdfe6ee);
    } else if n.contains("Broom") {
        t.part(-5.0, 15.0, 0.0, 1.4, 0xb0844a);
        for o in [-2.4, 0.0, 2.4] { t.part(15.0, 20.0, o, 2.4, 0xd8bd5c); }
    } else if n.contains("Sign") {
        t.part(-4.0, 16.0, 0.0, 1.6, 0x8a929c);
        for o in [-3.0, 0.0, 3.0] { t.part(14.0, 21.0, o, 3.2, 0xd83232); }
        t.part(16.5, 18.0, 0.0, 6.0, 0xf2f2f2);
    } else if n.contains("Chair") {
        t.part(0.0, 11.0, -3.0, 1.8, 0x8a929c);
        t.part(0.0, 11.0, 3.0, 1.8, 0x8a929c);
        t.part(7.0, 14.0, 0.0, 6.0, 0x8a5a32);
    } else if n.contains("Cone") {
        for (k, th) in [(0.0, 8.0), (3.0, 6.0), (6.0, 4.0), (9.0, 2.4)] { t.part(k, k + 3.0, 0.0, th, if k == 3.0 { 0xf2f2f2 } else { 0xe8842c }); }
    } else if n.contains("Extinguisher") {
        t.part(1.0, 11.0, 0.0, 5.0, 0xd83232);
        t.part(11.0, 13.0, 0.0, 2.0, 0x22242a);
    } else if n.contains("Wrench") {
        t.part(-3.0, 12.0, 0.0, 2.4, 0x8a929c);
        for o in [-2.2, 2.2] { t.part(12.0, 16.0, o, 1.8, 0xaeb6c0); }
    } else if n.contains("Crowbar") {
        t.part(-3.0, 15.0, 0.0, 1.8, 0x3a4a6a);
        t.part(13.0, 15.0, 2.0, 1.8, 0x3a4a6a);
    } else if n.contains("Baton") {
        t.part(-2.0, 3.0, 0.0, 2.2, 0x22242a);
        t.part(3.0, 14.0, 0.0, 2.0, 0x3a4050);
        t.part(12.0, 14.0, 0.0, 2.6, 0x6fd8ff);
    } else {
        t.part(-2.0, 13.0, 0.0, 2.4, 0x8a929c);
    }
}

fn gun_shape(w: &Weapon, f: Family, t: &Tool) {
    let n = w.name;
    match f {
        Family::Pistol => {
            let body = if n.contains("Eagle") { 0xc8a84a } else if n.contains("Nail") { 0xe8842c } else { 0x3a3e48 };
            let len = if n.contains("Silenced") { 11.0 } else if n.contains("Eagle") { 9.0 } else { 7.0 };
            t.part(0.0, 1.5, 1.8, 2.2, 0x22242a);
            t.part(-1.0, len, 0.0, 2.6, body);
        }
        Family::Launcher => {
            t.part(-7.0, 15.0, 0.0, 4.6, 0x4f6a3a);
            t.part(13.0, 17.0, 0.0, 6.0, if n.contains("RPG") { 0x8a3a2a } else { 0x22242a });
            t.part(0.0, 2.0, 3.0, 2.0, 0x22242a);
        }
        Family::Flame => {
            t.part(-3.0, 9.0, 0.0, 3.2, 0xb8503a);
            t.part(9.0, 13.0, 0.0, 1.6, 0x8a929c);
        }
        _ => {
            let len = if n.contains("Sniper") { 21.0 } else if n.contains("SMG") || n.contains("Machine Pistol") { 11.0 } else { 16.0 };
            let wood = n.contains("Barrel") || n.contains("Pump");
            t.part(-6.0, -1.0, 0.6, 3.0, if wood { 0x8a5a32 } else { 0x22242a });
            t.part(-1.0, len * 0.6, 0.0, 3.2, if n.contains("Machine") { 0x4a5a3a } else { 0x3a3e48 });
            t.part(len * 0.6, len, -0.4, 1.6, 0x565c68);
            t.part(3.0, 4.5, 3.0, 2.0, 0x22242a);
            if wood { t.part(len * 0.45, len * 0.7, 0.8, 2.0, 0xa06a38); }
            if n.contains("Sniper") { t.part(1.0, 8.0, -3.0, 2.0, 0x22242a); }
        }
    }
}

fn arm(from: Vec2, hand: Vec2, u: f32, sleeve: Color, skin: Color) {
    let elbow = from.lerp(hand, 0.55);
    draw_line(from.x, from.y, hand.x, hand.y, 4.4 * u, hex(OUTLINE));
    draw_line(from.x, from.y, elbow.x, elbow.y, 2.8 * u, sleeve);
    draw_line(elbow.x, elbow.y, hand.x, hand.y, 2.6 * u, skin);
}

fn fist(at: Vec2, u: f32, color: Color) {
    draw_circle(at.x, at.y, 2.6 * u, hex(OUTLINE));
    draw_circle(at.x, at.y, 1.8 * u, color);
}

fn arc(center: Vec2, radius: f32, a0: f32, a1: f32, u: f32) {
    let steps = 10;
    for i in 0..steps {
        let (k0, k1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
        let p = center + Vec2::from_angle(a0 + (a1 - a0) * k0) * radius;
        let q = center + Vec2::from_angle(a0 + (a1 - a0) * k1) * radius;
        draw_line(p.x, p.y, q.x, q.y, (0.6 + 3.4 * k1) * u, Color::new(0.95, 0.97, 1.0, 0.15 + 0.6 * k1));
    }
}

fn muzzle(at: Vec2, dir: Vec2, u: f32) {
    let side = vec2(-dir.y, dir.x);
    draw_triangle(at + side * 3.0 * u, at - side * 3.0 * u, at + dir * 9.0 * u, hex(0xffb030));
    draw_circle(at.x, at.y, 2.4 * u, hex(0xfff6c0));
}

/// Draws the arms and weapon over (or, facing away, under) the body. `o` is the feet.
pub fn draw(look: &Look, pose: &Pose, o: Vec2, u: f32) {
    let w = &WEAPONS[pose.weapon];
    let f = family(w);
    let attacking = pose.swing > 0.0;
    if f == Family::Fists && !attacking { return; }
    let t = if attacking { progress(pose) } else { 0.0 };
    let skin = hex(SKINS[look.col[S_SKIN] as usize]);
    let sleeve = if pose.flash { WHITE } else { hex(SWATCHES[look.col[S_TOP] as usize]) };
    let aim = Vec2::from_angle(pose.facing);
    let mirror = if aim.x < -0.05 { -1.0 } else { 1.0 };
    let chest = o + vec2(0.0, -15.0) * u;
    let right = chest + vec2(7.0 * mirror, 0.0) * u;
    let left = chest - vec2(7.0 * mirror, 0.0) * u;

    match f {
        Family::Fists => {
            // alternate hands on consecutive punches
            let lead = if (pose.time * 1.7) as i32 % 2 == 0 { right } else { left };
            let reach = if t < 0.2 { -3.0 } else if t < 0.55 { 15.0 } else { 15.0 - (t - 0.55) * 24.0 };
            let hand = lead + aim * reach * u;
            arm(lead, hand, u, sleeve, skin);
            fist(hand, u, if w.name.contains("Knuckles") { hex(0xc8d0da) } else { skin });
            if (0.25..0.55).contains(&t) {
                let hit = hand + aim * 4.0 * u;
                for k in [-0.9f32, 0.0, 0.9] { let d = Vec2::from_angle(pose.facing + k) * 4.0 * u; draw_line(hit.x + d.x * 0.5, hit.y + d.y * 0.5, hit.x + d.x, hit.y + d.y, 1.2 * u, WHITE); }
            }
        }
        Family::Swing | Family::Heavy => {
            let (back, through) = if f == Family::Heavy { (2.7, 1.3) } else { (2.0, 1.4) };
            let start = pose.facing - back * mirror;
            let angle = if !attacking { if mirror > 0.0 { 0.9 } else { std::f32::consts::PI - 0.9 } }
                else if t < 0.3 { start }
                else { let k = ((t - 0.3) / 0.4).min(1.0); start + (back + through) * mirror * (k * k * (3.0 - 2.0 * k)) };
            let grip = right + Vec2::from_angle(angle) * 5.0 * u;
            if attacking && t > 0.32 && t < 0.85 { arc(right, 20.0 * u, start + (angle - start) * 0.25, angle, u); }
            arm(right, grip, u, sleeve, skin);
            weapon_shape(w, &Tool { hand: grip, dir: Vec2::from_angle(angle), u });
            fist(grip, u, skin);
            if f == Family::Heavy && t > 0.65 {
                let hit = o + aim * 18.0 * u;
                for k in 0..5 { let d = Vec2::from_angle(k as f32 * 1.26) * (3.0 + (t - 0.65) * 20.0) * u; draw_circle(hit.x + d.x, hit.y + d.y * 0.5, 1.6 * u, Color::new(0.75, 0.7, 0.6, 1.0 - t)); }
            }
        }
        Family::Stab => {
            let thrust = if !attacking { 4.0 } else if t < 0.25 { 1.0 } else { 4.0 + ((t - 0.25) / 0.75 * std::f32::consts::PI).sin() * 11.0 };
            let hand = right + aim * thrust * u;
            arm(right, hand, u, sleeve, skin);
            weapon_shape(w, &Tool { hand, dir: aim, u });
            fist(hand, u, skin);
            if w.name.contains("Twin") {
                let other = left + aim * (if attacking { 15.0 - thrust } else { 4.0 }) * u;
                arm(left, other, u, sleeve, skin);
                weapon_shape(w, &Tool { hand: other, dir: aim, u });
                fist(other, u, skin);
            }
        }
        Family::Pistol | Family::Long | Family::Launcher | Family::Flame => {
            let kick = if attacking { (1.0 - t) * if f == Family::Pistol { 2.5 } else { 3.5 } } else { 0.0 };
            let tilt = if pose.reload { 0.8 * mirror } else if attacking && f == Family::Pistol { -(1.0 - t) * 0.35 * mirror } else { 0.0 };
            let dir = Vec2::from_angle(pose.facing + tilt);
            let hand = right + dir * (7.0 - kick) * u;
            if f != Family::Pistol || w.name.contains("Dual") {
                let fore = if w.name.contains("Dual") { left + dir * (7.0 - kick) * u } else { hand + dir * 8.0 * u };
                arm(left, fore, u, sleeve, skin);
                if w.name.contains("Dual") { gun_shape(w, f, &Tool { hand: fore, dir, u }); }
                fist(fore, u, skin);
            }
            arm(right, hand, u, sleeve, skin);
            gun_shape(w, f, &Tool { hand, dir, u });
            fist(hand, u, skin);
            let tip = match f { Family::Pistol => 10.0, Family::Long => 19.0, Family::Launcher => 20.0, _ => 15.0 };
            if attacking && f == Family::Flame {
                for k in 0..6 { let a = pose.facing + ((pose.time * 37.0 + k as f32).sin()) * 0.3; let p = hand + Vec2::from_angle(a) * (tip + k as f32 * 4.0) * u; draw_circle(p.x, p.y, (1.5 + k as f32 * 0.6) * u, hex(if k < 3 { 0xfff070 } else { 0xff7018 })); }
            } else if attacking && t < 0.4 {
                muzzle(hand + dir * tip * u, dir, u);
            }
        }
        Family::Throw => {
            let angle = if !attacking { if mirror > 0.0 { 1.0 } else { std::f32::consts::PI - 1.0 } }
                else { pose.facing - mirror * (2.4 - 2.8 * (t * t * (3.0 - 2.0 * t))) };
            let hand = right + Vec2::from_angle(angle) * 9.0 * u;
            arm(right, hand, u, sleeve, skin);
            if !attacking || t < 0.55 {
                let color = match w.effect { Effect::Fire => 0xff9030, Effect::Explode => 0x4f6a3a, Effect::Flash => 0xd8dde4, Effect::Emp => 0x6fd8ff, Effect::Remote => 0xd83232, Effect::Smoke => 0x8a929c, _ => 0x8a7a6a };
                let tool = Tool { hand, dir: Vec2::from_angle(angle), u };
                tool.part(0.0, 3.0, 0.0, 4.0, color);
                if w.name.contains("Molotov") || w.name.contains("Bottle") { tool.part(3.0, 6.0, 0.0, 1.6, 0x6fae6a); }
            }
            fist(hand, u, skin);
        }
    }
}

/// ท่า melee ที่ใช้เฟรมเต็มตัวจากแผ่นอนิเมชัน (ชก/เหวี่ยง/ฟัน) — ห้ามวาดแขน procedural ทับ (v0.6)
pub fn full_body_swing(pose: &Pose) -> bool {
    pose.swing > 0.0
        && matches!(
            family(&WEAPONS[pose.weapon]),
            Family::Fists | Family::Swing | Family::Heavy | Family::Stab
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_weapon_has_the_right_motion() {
        let of = |n: &str| family(WEAPONS.iter().find(|w| w.name == n).unwrap());
        assert_eq!(of("Fists"), Family::Fists);
        assert_eq!(of("Wooden Bat"), Family::Swing);
        assert_eq!(of("Sledgehammer"), Family::Heavy);
        assert_eq!(of("Kitchen Knife"), Family::Stab);
        assert_eq!(of("Revolver"), Family::Pistol);
        assert_eq!(of("Folding Machine Pistol"), Family::Long);
        assert_eq!(of("RPG Launcher"), Family::Launcher);
        assert_eq!(of("Molotov"), Family::Throw);
    }
}
