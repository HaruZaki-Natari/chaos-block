//! All sound effects and music are synthesised at start-up, so no audio files are needed.
//! v0.4: เสียงแวดล้อมตามเขตเมืองตอนเล่นเกม + ดนตรีเบา ๆ เฉพาะหน้าเมนู (ดัง → เบา)
use crate::world::District;
use macroquad::audio::{
    load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound,
};

#[derive(Clone, Copy)]
pub enum Sfx { Hit, Shot, Boom, Break, Pickup, Level, Click, Siren }

pub struct Audio {
    sfx: Vec<Sound>,
    music: Sound,
    ambients: Vec<Sound>,
    pub sound_on: bool,
    pub music_on: bool,
}

const RATE: u32 = 22050;

fn wav(samples: &[f32]) -> Vec<u8> {
    let data = samples.len() as u32 * 2;
    let mut v = Vec::with_capacity(44 + data as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    for x in [16u32] { v.extend_from_slice(&x.to_le_bytes()); }
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&RATE.to_le_bytes());
    v.extend_from_slice(&(RATE * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data.to_le_bytes());
    for s in samples { v.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes()); }
    v
}

fn synth(secs: f32, mut f: impl FnMut(f32, f32) -> f32) -> Vec<f32> {
    let n = (secs * RATE as f32) as usize;
    let mut seed = 0x1234_5678u32;
    (0..n).map(|i| {
        seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5;
        f(i as f32 / RATE as f32, (seed % 2000) as f32 / 1000.0 - 1.0)
    }).collect()
}

fn square(t: f32, hz: f32) -> f32 { if (t * hz).fract() < 0.5 { 1.0 } else { -1.0 } }

fn effect(s: Sfx) -> Vec<f32> {
    match s {
        Sfx::Hit => synth(0.12, |t, n| (n * 0.5 + square(t, 110.0 - t * 400.0) * 0.4) * (1.0 - t / 0.12) * 0.6),
        Sfx::Shot => synth(0.16, |t, n| n * (-t * 28.0).exp() * 0.7),
        Sfx::Boom => synth(0.6, |t, n| (n * 0.6 + square(t, 60.0 - t * 50.0) * 0.4) * (-t * 6.0).exp() * 0.9),
        Sfx::Break => synth(0.22, |t, n| n * (1.0 - t / 0.22) * square(t, 30.0).max(0.0) * 0.6),
        Sfx::Pickup => synth(0.14, |t, _| square(t, if t < 0.07 { 660.0 } else { 990.0 }) * 0.2),
        Sfx::Level => synth(0.45, |t, _| square(t, [523.0, 659.0, 784.0][((t / 0.15) as usize).min(2)]) * 0.22),
        Sfx::Click => synth(0.04, |t, _| square(t, 440.0) * 0.15),
        Sfx::Siren => synth(0.8, |t, _| square(t, if (t * 2.5).fract() < 0.5 { 620.0 } else { 470.0 }) * 0.12),
    }
}

/// A short looping chip tune: bass line plus arpeggio.
fn music() -> Vec<f32> {
    let bass = [55.0, 55.0, 65.4, 49.0f32];
    let arp = [220.0, 261.6, 329.6, 392.0f32];
    let beat = 0.25;
    synth(beat * 32.0, |t, n| {
        let step = (t / beat) as usize;
        let bar = step / 8 % 4;
        let env = 1.0 - (t / beat).fract();
        let b = square(t, bass[bar]) * 0.12;
        let a = square(t, arp[(step + bar) % 4] * if step % 8 > 3 { 2.0 } else { 1.0 }) * 0.05 * env;
        let hat = if step % 2 == 1 { n * 0.05 * env * env } else { 0.0 };
        b + a + hat
    })
}

/// เสียง環境ตามเขต — 0 ธรรมชาติ (Wilds/Park), 1 เมือง (ที่เหลือ), 2 อุตสาหกรรม (Industrial/Docks)
fn ambient(kind: usize) -> Vec<f32> {
    match kind {
        0 => synth(4.0, |t, n| {
            // ลมเบา + นกร้องเป็นช่วง
            let wind = n * 0.05 * (0.6 + 0.4 * (t * 0.7).sin());
            let chirp = [0.7, 1.6, 2.9].iter().fold(0.0, |acc, &b| {
                if t >= b && t < b + 0.18 {
                    let u = (t - b) / 0.18;
                    acc + ((t * (2400.0 + u * 900.0)).sin() * 0.10 * (1.0 - u))
                } else { acc }
            });
            wind + chirp
        }),
        1 => synth(4.0, |t, n| {
            // เสียงเมือง: มวลอากาศต่ำ + แตรเป็นช่วง
            let rumble = n * 0.045 * (0.7 + 0.3 * (t * 1.3).sin());
            let honk = if (t >= 1.2 && t < 1.45) || (t >= 3.1 && t < 3.3) {
                square(t, 300.0) * 0.05
            } else { 0.0 };
            rumble + honk
        }),
        _ => synth(4.0, |t, n| {
            // อุตสาหกรรม: หึ่งต่ำ + กระทุ้งโลหะ
            let hum = (t * 70.0).sin() * 0.05;
            let clank = [1.0, 2.6].iter().fold(0.0, |acc, &b| {
                if t >= b && t < b + 0.12 {
                    acc + n * 0.35 * (1.0 - (t - b) / 0.12)
                } else { acc }
            });
            hum + clank
        }),
    }
}

/// เขต → ชนิด ambient (ตรงกับ district_at ใน world.rs)
pub fn ambient_kind(d: District) -> usize {
    match d {
        District::Wilds | District::Park => 0,
        District::Industrial | District::Docks => 2,
        _ => 1,
    }
}

impl Audio {
    pub async fn new() -> Option<Audio> {
        let mut sfx = Vec::new();
        for s in [Sfx::Hit, Sfx::Shot, Sfx::Boom, Sfx::Break, Sfx::Pickup, Sfx::Level, Sfx::Click, Sfx::Siren] {
            sfx.push(load_sound_from_bytes(&wav(&effect(s))).await.ok()?);
        }
        let music = load_sound_from_bytes(&wav(&music())).await.ok()?;
        // v0.4: ไม่ autoplay — ดนตรีเปิดเฉพาะหน้าเมนูผ่าน music(); ambient 3 แบบเล่นตอนเข้าเขต
        let mut ambients = Vec::new();
        for k in 0..3 {
            ambients.push(load_sound_from_bytes(&wav(&ambient(k))).await.ok()?);
        }
        Some(Audio { sfx, music, ambients, sound_on: true, music_on: true })
    }
    pub fn play(&self, s: Sfx) {
        if self.sound_on { play_sound(&self.sfx[s as usize], PlaySoundParams { looped: false, volume: 0.5 }); }
    }
    /// ตั้งค่า flag (เมนูตั้งค่า)
    pub fn set_music(&mut self, on: bool) { self.music_on = on; }
    /// เปิด/ปิดดนตรี (เบ๊า 0.12 — เฉพาะนอกโลกเกม)
    pub fn music(&self, on: bool) {
        stop_sound(&self.music);
        if on && self.music_on {
            play_sound(&self.music, PlaySoundParams { looped: true, volume: 0.12 });
        }
    }
    /// ambient ตามเขต — `usize::MAX` = ปิดทั้งหมด (ตอนออกจากโลกเกม)
    pub fn ambient(&self, kind: usize) {
        for a in &self.ambients { stop_sound(a); }
        if kind < self.ambients.len() {
            play_sound(&self.ambients[kind], PlaySoundParams { looped: true, volume: 0.10 });
        }
    }
}
