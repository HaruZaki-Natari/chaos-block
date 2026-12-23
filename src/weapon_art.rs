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

fn muzzle(at: Vec2, dir: Vec2, u: f32) {
    let side = vec2(-dir.y, dir.x);
    draw_triangle(at + side * 3.0 * u, at - side * 3.0 * u, at + dir * 9.0 * u, hex(0xffb030));
    draw_circle(at.x, at.y, 2.4 * u, hex(0xfff6c0));
}

/// แสงปากลำกล้องตอนยิงปืน — ตำแหน่งมือประมาณจากเท้า+ทิศ ตรงกับเฟรมถือปืน generate
pub fn gun_flash(o: Vec2, u: f32, facing: f32) {
    let aim = Vec2::from_angle(facing);
    let hand = o + aim * (9.0 * crate::sprites::CHAR_SCALE * u)
        + vec2(0.0, -37.0 * crate::sprites::CHAR_SCALE * u);
    muzzle(hand + aim * 8.0 * u, aim, u);
}

/// ปืนทุกชนิด (ใช้คู่กับท่าเล็งในเฟรมถือ — เล็งตามทิศตัวละครแบบ Roblox)
pub fn is_gun(pose: &Pose) -> bool {
    matches!(
        family(&WEAPONS[pose.weapon]),
        Family::Pistol | Family::Long | Family::Launcher | Family::Flame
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
