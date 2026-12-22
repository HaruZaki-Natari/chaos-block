//! One-time contextual hints shown during the first minutes of play.
//! Bits persist in the save (`Profile::tutorial`) so each hint appears only once.
use crate::game::Game;

pub const AIM: u32 = 1;
pub const FIRE: u32 = 2;
pub const INTERACT: u32 = 4;
pub const DODGE: u32 = 8;
pub const VEHICLE: u32 = 16;
pub const RELOAD: u32 = 32;
pub const JOB: u32 = 64;
pub const SHOP: u32 = 128;

/// Shows `msg` the first time `bit` is triggered; later calls are no-ops.
pub fn hint(g: &mut Game, bit: u32, msg: &str) {
    if g.profile.tutorial & bit == 0 {
        g.profile.tutorial |= bit;
        g.say(msg);
    }
}
