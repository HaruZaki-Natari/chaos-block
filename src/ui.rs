//! Touch input, HUD, menus and the character creator.
use crate::audio::Sfx;
use crate::data::*;
use crate::game::*;
use crate::model::*;
use crate::render::*;
use crate::world::*;
use macroquad::prelude::*;
use std::collections::HashMap;

/// One finger (or the mouse on desktop).
#[derive(Clone, Copy)]
pub struct Pointer { pub id: u64, pub pos: Vec2, pub start: Vec2, pub pressed: bool, pub released: bool }

#[derive(Default)]
pub struct Input { pub pointers: Vec<Pointer>, starts: HashMap<u64, Vec2> }

impl Input {
    pub fn update(&mut self) {
        self.pointers.clear();
        let mut raw: Vec<(u64, Vec2, bool)> = touches().iter().map(|t| (t.id, t.position, matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled))).collect();
        if raw.is_empty() {
            let m: Vec2 = mouse_position().into();
            if is_mouse_button_down(MouseButton::Left) || is_mouse_button_released(MouseButton::Left) || is_mouse_button_pressed(MouseButton::Left) {
                raw.push((u64::MAX, m, is_mouse_button_released(MouseButton::Left)));
            }
        }
        for (id, pos, released) in &raw {
            let pressed = !self.starts.contains_key(id);
            let start = *self.starts.entry(*id).or_insert(*pos);
            self.pointers.push(Pointer { id: *id, pos: *pos, start, pressed, released: *released });
        }
        self.starts.retain(|id, _| raw.iter().any(|(i, _, rel)| i == id && !rel));
    }
    pub fn tapped(&self, r: Rect) -> bool { self.pointers.iter().any(|p| p.pressed && r.contains(p.pos)) }
    pub fn held(&self, r: Rect) -> bool { self.pointers.iter().any(|p| !p.released && r.contains(p.pos)) }
}

/// UI scale: the layout is authored for a 720 px short edge and clamped to fit narrow screens.
pub fn scale() -> f32 { (screen_width().min(screen_height()) / 720.0).max(0.4) }

pub fn panel(r: Rect, active: bool) {
    let s = scale();
    draw_rectangle(r.x, r.y, r.w, r.h, if active { Color::from_rgba(52, 100, 132, 245) } else { Color::from_rgba(28, 48, 70, 230) });
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0 * s, hex(if active { 0x9fe0ff } else { 0x6f97b5 }));
    for (x, y) in [(r.x, r.y), (r.right() - 8.0 * s, r.y), (r.x, r.bottom() - 8.0 * s), (r.right() - 8.0 * s, r.bottom() - 8.0 * s)] {
        draw_rectangle(x, y, 8.0 * s, 8.0 * s, hex(0xc8a860));
    }
}

/// Draws text shrunk to fit inside `r`.
pub fn text_in(r: Rect, t: &str, size: f32, color: Color) {
    let mut fs = (size * scale()).max(9.0);
    let m = measure_text(t, None, fs as u16, 1.0);
    if m.width > r.w * 0.94 { fs *= r.w * 0.94 / m.width; }
    label(vec2(r.x + r.w / 2.0, r.y + r.h / 2.0 + fs * 0.3), t, fs, color);
}

pub fn button(input: &Input, sounds: &mut Vec<Sfx>, r: Rect, t: &str, active: bool) -> bool {
    panel(r, active || input.held(r));
    text_in(r, t, 32.0, hex(0xe8f4ff));
    let hit = input.tapped(r);
    if hit { sounds.push(Sfx::Click); }
    hit
}

pub fn blueprint() {
    clear_background(hex(0x17273a));
    let step = 40.0 * scale();
    let mut x = 0.0;
    while x < screen_width() { draw_line(x, 0.0, x, screen_height(), 1.0, hex(0x223a52)); x += step; }
    let mut y = 0.0;
    while y < screen_height() { draw_line(0.0, y, screen_width(), y, 1.0, hex(0x223a52)); y += step; }
}

macro_rules! png { ($p:literal) => {{
    let b = crate::tex_bytes::take(concat!("ui/", $p, ".png"));
    let t = Texture2D::from_file_with_format(&b, None);
    t.set_filter(FilterMode::Nearest); t }}; }

pub struct Icons {
    base: Texture2D, knob: Texture2D, melee: Texture2D, reload: Texture2D, throw: Texture2D, dodge: Texture2D, swap: Texture2D, sneak: Texture2D,
    interact: Texture2D, vehicle: Texture2D, pickup: Texture2D, craft: Texture2D, gas: Texture2D, brake: Texture2D, drift: Texture2D,
    exit: Texture2D, repair: Texture2D, slot: Texture2D, heal: Texture2D, pause: Texture2D,
}

impl Icons {
    pub fn load() -> Icons {
        Icons {
            base: png!("joysticks/stick_base"), knob: png!("joysticks/stick_knob"), melee: png!("combat/melee"), reload: png!("combat/reload"),
            throw: png!("combat/throw"), dodge: png!("combat/dodge"), swap: png!("combat/swap"), sneak: png!("combat/sneak"),
            interact: png!("world/interact"), vehicle: png!("world/vehicle"), pickup: png!("world/pickup"), craft: png!("world/craft"),
            gas: png!("vehicle/gas"), brake: png!("vehicle/brake"), drift: png!("vehicle/drift"), exit: png!("vehicle/exit"),
            repair: png!("vehicle/repair"), slot: png!("slots/slot"), heal: png!("slots/heal"), pause: png!("slots/pause"),
        }
    }
}

fn icon(t: &Texture2D, r: Rect, pressed: bool) {
    draw_texture_ex(t, r.x, r.y, if pressed { hex(0xfff0a0) } else { WHITE }, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), ..Default::default() });
}

#[derive(Default)]
pub struct Sticks { left: Option<u64>, right: Option<u64>, left_at: Vec2, right_at: Vec2, pub sneak: bool }

pub enum HudResult { None, Pause, Map }

fn square(c: Vec2, d: f32) -> Rect { Rect::new(c.x - d / 2.0, c.y - d / 2.0, d, d) }

/// Draws the in-game HUD and translates touches into game controls.
pub fn hud(g: &mut Game, input: &Input, sticks: &mut Sticks, ic: &Icons, c: &mut Controls) -> HudResult {
    let s = scale();
    let (sw, sh) = (screen_width(), screen_height());
    let portrait = sh > sw;
    let mut result = HudResult::None;
    let mut used: Vec<u64> = Vec::new();

    // Status bars.
    let p = g.player();
    let bar = |y: f32, f: f32, color: u32, tag: &str| {
        draw_rectangle(20.0 * s, y, 230.0 * s, 24.0 * s, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_rectangle(23.0 * s, y + 3.0 * s, 224.0 * s * f.clamp(0.0, 1.0), 18.0 * s, hex(color));
        draw_text(tag, 28.0 * s, y + 18.0 * s, 22.0 * s, WHITE);
    };
    bar(18.0 * s, p.hp / p.max_hp, 0xd04848, &format!("HP {}", p.hp.max(0.0) as i32));
    bar(48.0 * s, g.stamina / 100.0, 0x3c9fd0, "STAMINA");
    for i in 0..5 { draw_poly(34.0 * s + i as f32 * 34.0 * s, 94.0 * s, 5, 14.0 * s, -18.0, if i < g.stars() { hex(0xf0c030) } else { Color::new(0.2, 0.2, 0.25, 0.8) }); }
    let d = district_at(g.ppos().x, g.ppos().y);
    let line = format!("${}  LV {}  {:02}:{:02}  {}", g.profile.cash, g.profile.level(), g.profile.clock as u32, (g.profile.clock.fract() * 60.0) as u32, d.name());
    draw_text(&line, 20.0 * s + 1.0, 133.0 * s + 1.0, 24.0 * s, BLACK);
    draw_text(&line, 20.0 * s, 133.0 * s, 24.0 * s, WHITE);
    // Tap the info line to toggle the FPS readout (shown under the minimap).
    if input.tapped(Rect::new(20.0 * s, 128.0 * s, 440.0 * s, 30.0 * s)) { g.show_fps = !g.show_fps; }
    if g.show_fps { draw_text(&format!("{:3} FPS", g.fps), sw - 104.0 * s, 200.0 * s, 24.0 * s, hex(0x9fc0d8)); }
    let mut y = 162.0 * s;
    if let Some(j) = &g.job {
        let t = match j.kind { JobKind::Fight(n) => format!("JOB: thugs left {n}"), JobKind::Deliver(to) => format!("JOB: deliver ({} m)", (g.ppos().distance(to) / 16.0) as u32), JobKind::Smash(n) => format!("JOB: crates left {n}") };
        draw_text(&t, 20.0 * s, y, 24.0 * s, hex(0x8ff0a0));
        y += 28.0 * s;
    }
    for e in &g.events.active { draw_text(&format!("{}  {}s", e.kind.banner(), e.left as u32), 20.0 * s, y, 24.0 * s, hex(0xffb050)); y += 28.0 * s; }

    // Minimap and pause.
    let md = 170.0 * s;
    let map = Rect::new(sw - md - 92.0 * s, 16.0 * s, md, md);
    minimap(g, map);
    let pr = Rect::new(sw - 76.0 * s, 16.0 * s, 60.0 * s, 60.0 * s);
    icon(&ic.pause, pr, input.held(pr));
    if input.tapped(pr) { result = HudResult::Pause; }
    if input.tapped(map) { result = HudResult::Map; }

    for (n, (m, _)) in g.messages.iter().enumerate() { label(vec2(sw / 2.0, if portrait { 300.0 * s } else { 215.0 * s } + n as f32 * 30.0 * s), m, 22.0 * s, hex(0xfff0c0)); }

    // Weapon slots and heal button.
    let slot = 78.0 * s;
    let slots_y = if portrait { sh - 450.0 * s } else { sh - slot - 14.0 * s };
    let count = g.profile.weapons.len();
    let first = g.profile.equipped / 5 * 5;
    let x0 = sw / 2.0 - slot * 3.0 - 8.0 * s;
    if g.driving.is_none() {
        for k in 0..5 {
            let i = first + k;
            let r = Rect::new(x0 + k as f32 * slot, slots_y, slot - 6.0 * s, slot - 6.0 * s);
            icon(&ic.slot, r, i == g.profile.equipped);
            if i < count {
                let sl = &g.profile.weapons[i];
                let w = &WEAPONS[sl.weapon];
                let short: String = w.name.split_whitespace().last().unwrap_or("").chars().take(9).collect();
                text_in(Rect::new(r.x, r.y + 14.0 * s, r.w, 30.0 * s), &short, 22.0, hex(w.rarity.color()));
                let n = match w.class { Class::Thrown => format!("x{}", sl.count), Class::Melee => String::new(), _ => format!("{}", sl.mag) };
                text_in(Rect::new(r.x, r.bottom() - 26.0 * s, r.w, 22.0 * s), &n, 22.0, WHITE);
                if input.tapped(r) { g.profile.equipped = i; g.reload = 0.0; }
            }
        }
        let cur = &g.profile.weapons[g.profile.equipped];
        let w = &WEAPONS[cur.weapon];
        let info = if g.reload > 0.0 { "RELOADING...".to_string() } else if w.mag > 0 { format!("{}  {}/{}", w.name, cur.mag, g.profile.ammo) } else { w.name.to_string() };
        label(vec2(sw / 2.0 - 40.0 * s, slots_y - 10.0 * s), &info, 24.0 * s, WHITE);
    }
    let heal = Rect::new(x0 + 5.0 * slot + 8.0 * s, slots_y, slot - 6.0 * s, slot - 6.0 * s);
    icon(&ic.heal, heal, input.held(heal));
    label(vec2(heal.x + heal.w - 14.0 * s, heal.bottom() - 6.0 * s), &format!("{}", g.profile.items[Item::Medkit as usize] + g.profile.items[Item::Painkillers as usize]), 22.0 * s, WHITE);
    c.heal = input.tapped(heal);

    let d = 92.0 * s;
    let left_home = vec2(150.0 * s, sh - 170.0 * s);
    let right_home = vec2(sw - 170.0 * s, sh - 180.0 * s);
    let mut btn = |t: &Texture2D, c: Vec2, d: f32, text: &str| -> (bool, bool) {
        let r = square(c, d);
        let held = input.held(r);
        icon(t, r, held);
        if !text.is_empty() { label(vec2(c.x, r.bottom() + 14.0 * s), text, 18.0 * s, WHITE); }
        for p in &input.pointers { if r.contains(p.start) { used.push(p.id); } }
        (input.tapped(r), held)
    };

    if g.driving.is_some() {
        c.gas = btn(&ic.gas, right_home + vec2(40.0 * s, -20.0 * s), 140.0 * s, "GAS").1;
        c.brake = btn(&ic.brake, right_home + vec2(-110.0 * s, 70.0 * s), d, "BRAKE").1;
        c.drift = btn(&ic.drift, right_home + vec2(-100.0 * s, -60.0 * s), d, "DRIFT").1;
        c.vehicle = btn(&ic.exit, right_home + vec2(40.0 * s, -170.0 * s), d, "EXIT").0;
        let car = &g.cars[g.driving.unwrap_or(0)];
        let max = car.kind.spec().3;
        if car.hp < max || !car.tuned { c.repair = btn(&ic.repair, right_home + vec2(-90.0 * s, -180.0 * s), 74.0 * s, "REPAIR").0; }
        label(vec2(sw / 2.0, slots_y - 10.0 * s), &format!("{}  HULL {}%  {} km/h", car.kind.name(), (car.hp / max * 100.0).max(0.0) as i32, (car.vel.length() * 0.3) as i32), 26.0 * s, WHITE);
    } else {
        c.melee = btn(&ic.melee, right_home + vec2(40.0 * s, -160.0 * s), d, "").0;
        c.reload = btn(&ic.reload, right_home + vec2(-90.0 * s, -135.0 * s), d * 0.85, "").0;
        c.throw = btn(&ic.throw, right_home + vec2(-155.0 * s, -30.0 * s), d * 0.85, "").0;
        c.dodge = btn(&ic.dodge, right_home + vec2(-145.0 * s, 90.0 * s), d, "").0;
        c.swap = btn(&ic.swap, right_home + vec2(120.0 * s, -115.0 * s), d * 0.7, "").0;
        if btn(&ic.sneak, left_home + vec2(10.0 * s, -165.0 * s), d * 0.8, if sticks.sneak { "SNEAKING" } else { "SNEAK" }).0 { sticks.sneak = !sticks.sneak; }
        // Context button: hidden until something is in range.
        if let Some(ctx) = g.context() {
            let (tex, text) = match ctx {
                Context::Car(i) => (&ic.vehicle, if g.cars[i].occupied { "CARJACK" } else { "ENTER" }),
                Context::Pickup(_) => (&ic.pickup, "PICK UP"),
                Context::Search(_) => (&ic.interact, "SEARCH"),
                Context::Use(i) => match g.world.props[i].kind { PropKind::Workbench => (&ic.craft, "CRAFT"), PropKind::Vending => (&ic.interact, "BUY"), PropKind::Bookshelf => (&ic.interact, "READ"), _ => (&ic.interact, "TRAIN") },
                Context::Rob(_) => (&ic.interact, "ROB"),
                Context::Shop(_) => (&ic.interact, "SHOP"),
                Context::Talk(_) => (&ic.interact, "TALK"),
            };
            c.action = btn(tex, left_home + vec2(175.0 * s, -55.0 * s), d, text).0;
        }
    }
    c.sneak = sticks.sneak;

    // Virtual sticks.
    let radius = 90.0 * s;
    for p in &input.pointers {
        if !p.pressed || used.contains(&p.id) || p.pos.y < sh * 0.3 || (p.pos.y > slots_y - 8.0 * s && p.pos.x > x0 && p.pos.x < heal.right()) { continue; }
        if p.pos.x < sw * 0.45 && sticks.left.is_none() { sticks.left = Some(p.id); sticks.left_at = p.pos; }
        else if g.driving.is_none() && p.pos.distance(right_home) < radius * 1.3 && sticks.right.is_none() { sticks.right = Some(p.id); sticks.right_at = right_home; }
    }
    let mut draw_stick = |owner: &mut Option<u64>, at: Vec2, home: Vec2, right: bool| {
        let found = input.pointers.iter().find(|p| Some(p.id) == *owner).copied();
        let center = if found.is_some() { at } else { home };
        let mut knob = center;
        if let Some(p) = found {
            let off = (p.pos - center).clamp_length_max(radius);
            knob = center + off;
            let v = off / radius;
            if right {
                // Releasing inside the dead zone cancels without spending ammunition.
                if v.length() > 0.3 { if p.released { c.fire = Some(v.normalize()); } else { c.aim = Some(v.normalize()); } }
            } else if v.length() > 0.15 { c.movement = v; }
            if p.released { *owner = None; }
        } else { *owner = None; }
        icon(&ic.base, square(center, radius * 2.0), false);
        icon(&ic.knob, square(knob, radius), found.is_some());
    };
    let (la, ra) = (sticks.left_at, sticks.right_at);
    draw_stick(&mut sticks.left, la, left_home, false);
    if g.driving.is_none() { draw_stick(&mut sticks.right, ra, right_home, true); } else { sticks.right = None; }

    // Keyboard controls for testing on a computer.
    let k = |a: KeyCode, b: KeyCode| (is_key_down(b) as i32 - is_key_down(a) as i32) as f32;
    let kv = vec2(k(KeyCode::A, KeyCode::D), k(KeyCode::W, KeyCode::S));
    if kv != Vec2::ZERO { c.movement = kv.normalize(); }
    c.action |= is_key_pressed(KeyCode::E);
    c.vehicle |= is_key_pressed(KeyCode::E);
    c.gas |= is_key_down(KeyCode::Up);
    c.brake |= is_key_down(KeyCode::Down);
    c.drift |= is_key_down(KeyCode::Space);

    if let Some(a) = c.aim { aim_preview(g, a); }
    result
}

fn aim_preview(g: &Game, dir: Vec2) {
    let v = view_for(g);
    let w = &WEAPONS[g.profile.weapons[g.profile.equipped].weapon];
    let from = g.ppos();
    let color = Color::new(1.0, 1.0, 1.0, 0.75);
    match w.class {
        Class::Melee => {
            let a = dir.y.atan2(dir.x);
            for i in 0..8 { let p = |k: i32| from + Vec2::from_angle(a - 1.2 + k as f32 * 0.3) * (w.range + 8.0); v.line(p(i), p(i + 1), 2.0, color); }
        }
        Class::Thrown => {
            let dist = w.range * 0.75;
            for i in 1..10 { v.circle(from + dir * dist * i as f32 / 10.0, 2.0, color); }
            v.circle(from + dir * dist, if w.effect == Effect::None { 8.0 } else { 30.0 }, Color::new(1.0, 0.5, 0.2, 0.3));
        }
        _ => {
            let mut d = 20.0;
            while d < w.range && !g.world.at(from.x + dir.x * d, from.y + dir.y * d).solid() { v.circle(from + dir * d, 1.8, color); d += 14.0; }
            let end = from + dir * d;
            v.line(end - vec2(7.0, 0.0), end + vec2(7.0, 0.0), 2.0, color);
            v.line(end - vec2(0.0, 7.0), end + vec2(0.0, 7.0), 2.0, color);
        }
    }
}

fn tile_color(t: Tile) -> u32 {
    match t { Tile::Water => 0x2f6fb0, Tile::Road => 0x3c404a, Tile::Wall | Tile::Window | Tile::Door => 0xd8c8a8, Tile::Tree => 0x2f6a30, Tile::Grass => 0x5a9a46, Tile::Sand => 0xb89a6a, _ => 0x8a8a88 }
}

fn marker(g: &Game, to: impl Fn(Vec2) -> Vec2, r: Rect) {
    let dot = |p: Vec2, color: u32, d: f32| { let q = to(p).clamp(vec2(r.x, r.y), vec2(r.right(), r.bottom())); draw_circle(q.x, q.y, d, BLACK); draw_circle(q.x, q.y, d * 0.7, hex(color)); };
    let s = scale();
    for st in &g.world.stores { dot(vec2(st.x, st.y), 0xfff080, 4.0 * s); }
    for e in &g.events.active { dot(e.pos, 0xff8020, 7.0 * s); }
    if let Some(Job { kind: JobKind::Deliver(p), .. }) = &g.job { dot(*p, 0x50ff70, 7.0 * s); }
    dot(g.ppos(), 0xffffff, 6.0 * s);
}

fn minimap(g: &Game, r: Rect) {
    let n = 34;
    let cell = r.w / n as f32;
    let (cx, cy) = ((g.ppos().x / TILE) as i32, (g.ppos().y / TILE) as i32);
    for j in 0..n { for i in 0..n {
        let t = g.world.get(cx + i - n / 2, cy + j - n / 2);
        draw_rectangle(r.x + i as f32 * cell, r.y + j as f32 * cell, cell + 1.0, cell + 1.0, hex(tile_color(t)));
    } }
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 4.0 * scale(), hex(0x9fc0d8));
    let center = vec2(r.x + r.w / 2.0, r.y + r.h / 2.0);
    marker(g, |p| center + (p - g.ppos()) / TILE * cell, r);
}

pub fn full_map(g: &Game, input: &Input, sounds: &mut Vec<Sfx>) -> bool {
    blueprint();
    let s = scale();
    let side = screen_width().min(screen_height() - 90.0 * s) - 20.0 * s;
    let r = Rect::new((screen_width() - side) / 2.0, 10.0 * s, side, side);
    let cell = side / (W as f32 / 2.0);
    for j in 0..H / 2 { for i in 0..W / 2 { draw_rectangle(r.x + i as f32 * cell, r.y + j as f32 * cell, cell + 1.0, cell + 1.0, hex(tile_color(g.world.get(i as i32 * 2, j as i32 * 2)))); } }
    for (i, d) in District::all().iter().enumerate() { label(vec2(r.x + side / 6.0 * (1 + i % 3 * 2) as f32, r.y + side / 6.0 * (1 + i / 3 * 2) as f32), d.name(), 22.0 * s, WHITE); }
    marker(g, |p| vec2(r.x, r.y) + p / (W as f32 * TILE) * side, r);
    button(input, sounds, Rect::new(screen_width() / 2.0 - 140.0 * s, screen_height() - 76.0 * s, 280.0 * s, 64.0 * s), "BACK", false)
}

pub struct Creator { pub tab: usize, pub slot: usize, pub facing: usize, pub damage: bool, pub dirt: bool, pub save_slot: usize }

impl Default for Creator {
    fn default() -> Self { Creator { tab: 0, slot: 0, facing: 0, damage: false, dirt: false, save_slot: 0 } }
}

pub enum CreatorResult { None, Back, Enter, Randomize, Save }

const TABS: [&str; 7] = ["BODY", "FACE", "HAIR", "HEAD", "TORSO", "ARMS", "LEGS"];

pub fn creator(st: &mut Creator, look: &mut Look, input: &Input, sounds: &mut Vec<Sfx>, time: f32) -> CreatorResult {
    blueprint();
    let s = scale();
    let (sw, sh) = (screen_width(), screen_height());
    let portrait = sh > sw;
    let pad = 12.0 * s;
    let preview = if portrait { Rect::new(pad, pad, sw - 2.0 * pad, sh * 0.32) } else { Rect::new(pad, pad, sw * 0.34, sh - 100.0 * s) };
    let edit = if portrait { Rect::new(pad, preview.bottom() + pad, sw - 2.0 * pad, sh - preview.bottom() - 190.0 * s) }
        else { Rect::new(preview.right() + pad, pad, sw - preview.right() - 2.0 * pad, sh - 100.0 * s) };
    panel(preview, false);
    // v0.6: ตัวใหญ่สุดในแผงทั้งหน้า portrait และตัวเต็ม — ไม่โดนแถบปุ่ม/หัวครอป
    let u = crate::sprites::fit_u(preview.w, preview.h * 0.76, st.facing == 0);
    let pose = Pose { facing: [1.57, 3.14, -1.57, 0.0][st.facing], time, dirt: if st.dirt { 1.0 } else { 0.0 }, pack: 0.3, portrait: st.facing == 0, flash: st.damage && (time * 3.0).fract() < 0.3, ..Default::default() };
    let mut shown = look.clone();
    if st.damage { shown.opt[S_FACE] = 3; }
    character(&shown, &pose, vec2(preview.x + preview.w / 2.0, preview.y + preview.h * 0.76), u);
    let bw = preview.w / 4.0;
    let by = preview.bottom() - 58.0 * s;
    if button(input, sounds, Rect::new(preview.x, by, bw, 52.0 * s), "< TURN", false) { st.facing = (st.facing + 1) % 4; }
    if button(input, sounds, Rect::new(preview.x + bw, by, bw, 52.0 * s), "TURN >", false) { st.facing = (st.facing + 3) % 4; }
    if button(input, sounds, Rect::new(preview.x + 2.0 * bw, by, bw, 52.0 * s), "DAMAGE", st.damage) { st.damage = !st.damage; }
    if button(input, sounds, Rect::new(preview.x + 3.0 * bw, by, bw, 52.0 * s), "DIRT", st.dirt) { st.dirt = !st.dirt; }

    let tw = edit.w / TABS.len() as f32;
    for (i, t) in TABS.iter().enumerate() {
        if button(input, sounds, Rect::new(edit.x + i as f32 * tw, edit.y, tw - 3.0 * s, 56.0 * s), t, st.tab == i) {
            st.tab = i;
            st.slot = SLOTS.iter().position(|x| x.0 == *t).unwrap_or(0);
        }
    }
    let mut y = edit.y + 66.0 * s;
    // The backpack slot lives on the TORSO tab.
    let slots: Vec<usize> = (0..SLOTS.len()).filter(|&i| SLOTS[i].0 == TABS[st.tab] || (st.tab == 4 && SLOTS[i].0 == "GEAR")).collect();
    let row = (58.0 * s).min((edit.bottom() - y - 190.0 * s) / slots.len().max(1) as f32);
    for i in slots {
        let n = SLOTS[i].2.len();
        if button(input, sounds, Rect::new(edit.x, y, edit.w * 0.34, row - 5.0 * s), SLOTS[i].1, st.slot == i) { st.slot = i; }
        let skin = i == S_SKIN;
        if button(input, sounds, Rect::new(edit.x + edit.w * 0.36, y, edit.w * 0.12, row - 5.0 * s), "<", false) {
            st.slot = i;
            if skin { look.col[i] = (look.col[i] + SKINS.len() as u8 - 1) % SKINS.len() as u8; } else { look.opt[i] = (look.opt[i] + n as u8 - 1) % n as u8; }
        }
        let name = if skin { format!("Tone {}", look.col[i] + 1) } else { SLOTS[i].2[look.opt[i] as usize].to_string() };
        text_in(Rect::new(edit.x + edit.w * 0.49, y, edit.w * 0.37, row - 5.0 * s), &name, 30.0, WHITE);
        if button(input, sounds, Rect::new(edit.x + edit.w * 0.88, y, edit.w * 0.12, row - 5.0 * s), ">", false) {
            st.slot = i;
            if skin { look.col[i] = (look.col[i] + 1) % SKINS.len() as u8; } else { look.opt[i] = (look.opt[i] + 1) % n as u8; }
        }
        y += row;
    }
    let palette: &[u32] = if st.slot == S_SKIN { &SKINS } else { &SWATCHES };
    let sz = (edit.w / 7.0).min(48.0 * s);
    let py = edit.bottom() - sz * 2.0 - 46.0 * s;
    for (i, c) in palette.iter().enumerate() {
        let r = Rect::new(edit.x + (i % 7) as f32 * sz, py + (i / 7) as f32 * sz, sz - 4.0 * s, sz - 4.0 * s);
        draw_rectangle(r.x, r.y, r.w, r.h, hex(*c));
        if look.col[st.slot] as usize == i { draw_rectangle_lines(r.x, r.y, r.w, r.h, 5.0 * s, hex(0x9fe0ff)); }
        if input.tapped(r) { look.col[st.slot] = i as u8; }
    }
    let (cha, ste) = look.impact();
    text_in(Rect::new(edit.x, edit.bottom() - 36.0 * s, edit.w, 34.0 * s), &format!("NPC REACTION:  Charisma {cha:+}   Stealth {ste:+}"), 28.0, hex(if cha >= 0 { 0x8ff0a0 } else { 0xff9090 }));

    let mut result = CreatorResult::None;
    let h = 66.0 * s;
    let (y1, w) = if portrait { (sh - 2.0 * h - 2.0 * pad, (sw - 3.0 * pad) / 2.0) } else { (sh - h - pad, (sw - 5.0 * pad) / 4.0) };
    let at = |i: usize| { let cols = if portrait { 2 } else { 4 }; Rect::new(pad + (i % cols) as f32 * (w + pad), y1 + (i / cols) as f32 * (h + pad), w, h) };
    if button(input, sounds, at(0), "BACK", false) { result = CreatorResult::Back; }
    if button(input, sounds, at(1), "RANDOMIZE", false) { result = CreatorResult::Randomize; }
    if button(input, sounds, at(2), &format!("SAVE SLOT {}", st.save_slot + 1), false) { result = CreatorResult::Save; }
    if button(input, sounds, at(3), "ENTER CITY >", true) { result = CreatorResult::Enter; }
    result
}
