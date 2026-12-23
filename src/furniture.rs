//! Pixel furniture for the roofless interiors.
use crate::render::{hex, View};
use crate::world::{Prop, PropKind};
use macroquad::prelude::*;

/// Draws `p` if it is furniture and returns true.
pub fn draw(v: &View, p: &Prop) -> bool {
    use PropKind::*;
    let (x, y) = (p.x, p.y);
    let lit = |c: u32| if p.flash > 0.0 { WHITE } else { hex(c) };
    let boxed = |dx: f32, dy: f32, w: f32, h: f32, c: u32| {
        v.rect(x + dx - 1.0, y + dy - 1.0, w + 2.0, h + 2.0, hex(0x15121a));
        v.rect(x + dx, y + dy, w, h, lit(c));
    };
    let shadow = |w: f32, h: f32| v.rect(x - w / 2.0 + 3.0, y - h / 2.0 + 4.0, w, h, Color::new(0.0, 0.0, 0.0, 0.25));
    match p.kind {
        Bed => {
            shadow(30.0, 46.0);
            boxed(-15.0, -23.0, 30.0, 46.0, 0x8a5a32);
            boxed(-13.0, -19.0, 26.0, 40.0, 0xece6da);
            boxed(-9.0, -17.0, 18.0, 9.0, 0xffffff);
            boxed(-13.0, -3.0, 26.0, 24.0, 0x3f6f9a);
            v.rect(x - 13.0, y - 3.0, 26.0, 4.0, lit(0x6fa0c8));
        }
        Sofa => {
            shadow(52.0, 24.0);
            boxed(-26.0, -13.0, 52.0, 25.0, 0x9a3c30);
            boxed(-20.0, -4.0, 19.0, 13.0, 0xc4564a);
            boxed(1.0, -4.0, 19.0, 13.0, 0xc4564a);
            v.rect(x - 24.0, y - 11.0, 48.0, 5.0, lit(0xb44a3e));
        }
        Fridge => {
            shadow(22.0, 32.0);
            boxed(-11.0, -20.0, 22.0, 34.0, 0xd8dee6);
            v.rect(x - 11.0, y - 7.0, 22.0, 2.0, lit(0x6a7078));
            v.rect(x + 5.0, y - 16.0, 2.0, 7.0, lit(0x6a7078));
            v.rect(x + 5.0, y - 2.0, 2.0, 10.0, lit(0x6a7078));
        }
        Stove => {
            shadow(28.0, 24.0);
            boxed(-14.0, -13.0, 28.0, 26.0, 0xb8bec8);
            for (dx, dy) in [(-7.0, -7.0), (7.0, -7.0), (-7.0, 1.0), (7.0, 1.0)] { v.circle(vec2(x + dx, y + dy), 3.5, lit(0x2a2c32)); }
            v.rect(x - 10.0, y + 7.0, 20.0, 3.0, lit(0x3a3e48));
        }
        Counter => {
            shadow(32.0, 22.0);
            boxed(-16.0, -11.0, 32.0, 22.0, 0x8a5a32);
            v.rect(x - 16.0, y - 11.0, 32.0, 9.0, lit(0xc89a68));
            v.rect(x - 1.0, y, 2.0, 11.0, lit(0x5a3a20));
        }
        Toilet => {
            shadow(16.0, 22.0);
            boxed(-9.0, -13.0, 18.0, 8.0, 0xf2f4f6);
            v.circle(vec2(x, y + 3.0), 9.0, hex(0x15121a));
            v.circle(vec2(x, y + 3.0), 8.0, lit(0xf2f4f6));
            v.circle(vec2(x, y + 3.0), 4.5, lit(0x8fd0e8));
        }
        Bathtub => {
            shadow(28.0, 50.0);
            boxed(-14.0, -26.0, 28.0, 52.0, 0xf2f4f6);
            boxed(-10.0, -20.0, 20.0, 40.0, 0x9ad4ea);
            v.circle(vec2(x, y - 23.0), 2.5, lit(0x8a929c));
        }
        Tv => {
            shadow(34.0, 14.0);
            boxed(-17.0, 2.0, 34.0, 10.0, 0x6a4428);
            boxed(-15.0, -17.0, 30.0, 18.0, 0x22242a);
            v.rect(x - 12.0, y - 14.0, 24.0, 12.0, lit(0x3a6a9a));
            v.rect(x - 10.0, y - 12.0, 7.0, 3.0, lit(0x9ad4ea));
        }
        Plant => {
            boxed(-6.0, 3.0, 12.0, 10.0, 0xb86a42);
            for (dx, dy, r) in [(-6.0, -2.0, 6.0), (6.0, -3.0, 6.0), (0.0, -9.0, 7.0)] {
                v.circle(vec2(x + dx, y + dy), r + 1.0, hex(0x15121a));
                v.circle(vec2(x + dx, y + dy), r, lit(0x3f8a3c));
                v.circle(vec2(x + dx - 2.0, y + dy - 2.0), r * 0.4, lit(0x72b858));
            }
        }
        Shelf => {
            shadow(30.0, 24.0);
            boxed(-15.0, -18.0, 30.0, 32.0, 0x6a7078);
            for row in 0..3 {
                let sy = y - 15.0 + row as f32 * 10.0;
                for k in 0..6 {
                    let c = [0xc83c30, 0x3c8fc0, 0x5a8f3c, 0xd9bd3c, 0xe88a3c][(k + row * 2) % 5];
                    v.rect(x - 13.0 + k as f32 * 4.4, sy, 3.4, 7.0, lit(c));
                }
                v.rect(x - 15.0, sy + 7.0, 30.0, 2.0, lit(0xaeb6c0));
            }
        }
        _ => return false,
    }
    true
}
