//! The simulation: actors, combat, vehicles, law enforcement and interactions.
use crate::audio::Sfx;
use crate::data::*;
use crate::events::Events;
use crate::model::*;
use crate::tutorial;
use crate::world::*;
use macroquad::math::{vec2, Vec2};
#[cfg(not(test))]
use macroquad::window::{screen_height, screen_width};

pub const MAX_ACTORS: usize = 48;
pub const MAX_PARTICLES: usize = 400;
pub const MAX_FIRES: usize = 40;
pub const MAX_BULLETS: usize = 120;
pub const PLAYER: u32 = 0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Player, Civilian, RedFang, BlueTide, Police, Swat, Guard, Rioter, Maniac, Hunter }

impl Kind {
    pub fn lawful(self) -> bool { matches!(self, Kind::Police | Kind::Swat) }
}

pub struct Actor {
    pub id: u32,
    pub kind: Kind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub facing: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub look: Look,
    pub weapon: usize,
    pub cooldown: f32,
    pub swing: f32,
    pub flash: f32,
    pub stun: f32,
    pub down: f32,
    pub walk: f32,
    pub think: f32,
    pub goal: Vec2,
    pub target: Option<u32>,
    pub fleeing: bool,
    pub event: bool,
    pub job_target: bool,
    /// Counts down while bending over to pick something up.
    pub use_t: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CarKind { Sedan, Sports, Truck, Taxi, Cruiser, Van, Bike }

impl CarKind {
    pub fn name(self) -> &'static str { ["Sedan", "Sports Car", "Truck", "Taxi", "Police Cruiser", "Armored Van", "Motorbike"][self as usize] }
    /// (top speed, acceleration, grip, hp, length, width)
    pub fn spec(self) -> (f32, f32, f32, f32, f32, f32) {
        match self {
            CarKind::Sedan => (330.0, 220.0, 6.0, 200.0, 46.0, 24.0),
            CarKind::Sports => (480.0, 330.0, 4.5, 160.0, 46.0, 23.0),
            CarKind::Truck => (260.0, 150.0, 7.0, 380.0, 62.0, 28.0),
            CarKind::Taxi => (340.0, 230.0, 6.0, 210.0, 46.0, 24.0),
            CarKind::Cruiser => (420.0, 290.0, 6.0, 260.0, 48.0, 25.0),
            CarKind::Van => (240.0, 140.0, 8.0, 600.0, 60.0, 30.0),
            CarKind::Bike => (440.0, 340.0, 8.0, 80.0, 30.0, 11.0),
        }
    }
    pub fn color(self) -> u32 { [0x4a78b8, 0xd8433c, 0x8a8f70, 0xe8c030, 0x1f2a44, 0x50555c, 0x2aa59a][self as usize] }
}

pub struct Car {
    pub kind: CarKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub heading: f32,
    pub hp: f32,
    pub occupied: bool,
    pub tuned: bool,
    pub event: bool,
    pub flash: f32,
}

impl Car {
    pub fn new(kind: CarKind, pos: Vec2, heading: f32) -> Car {
        Car { kind, pos, vel: Vec2::ZERO, heading, hp: kind.spec().3, occupied: false, tuned: false, event: false, flash: 0.0 }
    }
}

pub struct Bullet { pub pos: Vec2, pub vel: Vec2, pub life: f32, pub damage: f32, pub owner: u32, pub weapon: usize }
pub struct Bomb { pub pos: Vec2, pub vel: Vec2, pub timer: f32, pub weapon: usize, pub owner: u32 }
pub struct Particle { pub pos: Vec2, pub vel: Vec2, pub life: f32, pub size: f32, pub color: u32 }
pub struct Fire { pub pos: Vec2, pub life: f32 }
pub struct Cloud { pub pos: Vec2, pub life: f32 }

#[derive(Clone, Debug)]
pub enum Loot { Weapon(usize), Item(Item, u16), Cash(u32) }
pub struct Drop { pub pos: Vec2, pub loot: Loot, pub life: f32 }

/// Contextual action, listed in priority order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Context { Car(usize), Pickup(usize), Search(usize), Use(usize), Rob(usize), Shop(usize), Talk(u32) }

#[derive(Clone, Debug, PartialEq)]
pub enum JobKind { Fight(u32), Deliver(Vec2), Smash(u32) }
#[derive(Clone, Debug)]
pub struct Job { pub kind: JobKind, pub reward: u32 }

#[derive(Default)]
pub struct Controls {
    pub movement: Vec2,
    /// Aim direction while the right stick is held past the dead zone.
    pub aim: Option<Vec2>,
    /// Set on the frame the right stick is released past the dead zone.
    pub fire: Option<Vec2>,
    pub melee: bool,
    pub throw: bool,
    pub reload: bool,
    pub swap: bool,
    pub dodge: bool,
    pub sneak: bool,
    pub action: bool,
    pub vehicle: bool,
    pub heal: bool,
    pub gas: bool,
    pub brake: bool,
    pub drift: bool,
    pub repair: bool,
}

pub struct Game {
    pub world: World,
    pub profile: Profile,
    pub rng: Rng,
    pub actors: Vec<Actor>,
    pub cars: Vec<Car>,
    pub bullets: Vec<Bullet>,
    pub bombs: Vec<Bomb>,
    pub particles: Vec<Particle>,
    pub fires: Vec<Fire>,
    pub clouds: Vec<Cloud>,
    pub drops: Vec<Drop>,
    pub events: Events,
    pub driving: Option<usize>,
    pub shake: f32,
    pub hitstop: f32,
    pub time: f32,
    pub rain: f32,
    pub sneaking: bool,
    pub stamina: f32,
    pub dodge: f32,
    pub combo: u32,
    pub combo_timer: f32,
    pub reload: f32,
    pub dirt: f32,
    pub job: Option<Job>,
    pub messages: Vec<(String, f32)>,
    pub sounds: Vec<Sfx>,
    pub dead: f32,
    next_id: u32,
    spawn_timer: f32,
    crime_timer: f32,
    pub flash: f32,
    step_fx: f32,
    vault_cd: f32,
    pub fps: f32,
    pub show_fps: bool,
    pub quality: f32,
}

pub const ACHIEVEMENTS: [&str; 6] = ["First Blood", "Grand Theft Pixel", "Demolition Crew", "Most Wanted", "Working Stiff", "Gym Rat"];

fn angle_vec(a: f32) -> Vec2 { vec2(a.cos(), a.sin()) }

/// Magazine capacity including an extended-mag mod.
fn mag_cap(s: &Slot) -> u16 {
    let base = WEAPONS[s.weapon].mag;
    base + if s.mods & 2 != 0 { base / 2 } else { 0 }
}

/// Distance past the camera edge where law spawns should appear.
fn view_radius() -> f32 {
    // Headless tests have no window; macroquad panics without one.
    #[cfg(test)]
    {
        return 560.0;
    }
    #[cfg(not(test))]
    {
        let (sw, sh) = (screen_width(), screen_height());
        let zoom = (sw.min(sh) / 420.0).max(0.6);
        return (sw * sw + sh * sh).sqrt() * 0.5 / zoom + 60.0;
    }
}

impl Game {
    pub fn new(mut profile: Profile, seed: u64) -> Game {
        let world = World::generate(2024);
        let pos = if profile.pos == (0.0, 0.0) || world.blocked(profile.pos.0, profile.pos.1, 8.0) { world.spawn } else { profile.pos };
        profile.pos = pos;
        if profile.hp <= 0.0 { profile.hp = profile.max_hp(); }
        let mut g = Game {
            world, rng: Rng(seed | 1), actors: Vec::with_capacity(64), cars: Vec::with_capacity(48), bullets: Vec::with_capacity(MAX_BULLETS), bombs: Vec::with_capacity(24),
            particles: Vec::with_capacity(MAX_PARTICLES), fires: Vec::with_capacity(MAX_FIRES), clouds: Vec::with_capacity(8), drops: Vec::with_capacity(64), events: Events::new(),
            driving: None, shake: 0.0, hitstop: 0.0, time: 0.0, rain: 0.0, sneaking: false, stamina: 100.0, dodge: 0.0,
            combo: 0, combo_timer: 0.0, reload: 0.0, dirt: 0.0, job: None, messages: Vec::new(), sounds: Vec::new(),
            dead: 0.0, next_id: 1, spawn_timer: 0.0, crime_timer: 0.0, profile,
            flash: 0.0, step_fx: 0.0, vault_cd: 0.0, fps: 0.0, show_fps: false, quality: 1.0,
        };
        let p = vec2(pos.0, pos.1);
        let hp = g.profile.hp;
        g.actors.push(Game::make_actor(PLAYER, Kind::Player, p, g.profile.look.clone(), 0, g.profile.max_hp()));
        g.actors[0].hp = hp;
        g.park_cars();
        for _ in 0..22 { g.spawn_ambient(120.0, 700.0); }
        g.say("Left stick: move. Right stick: drag to aim, release to attack.");
        g
    }

    fn make_actor(id: u32, kind: Kind, pos: Vec2, look: Look, weapon: usize, hp: f32) -> Actor {
        Actor { id, kind, pos, vel: Vec2::ZERO, facing: 1.57, hp, max_hp: hp, look, weapon, cooldown: 0.0, swing: 0.0, use_t: 0.0, flash: 0.0,
            stun: 0.0, down: 0.0, walk: 0.0, think: 0.0, goal: pos, target: None, fleeing: false, event: false, job_target: false }
    }

    /// Spawns an NPC unless the active actor budget is full.
    pub fn spawn(&mut self, kind: Kind, pos: Vec2) -> Option<u32> {
        if self.actors.len() >= MAX_ACTORS || self.world.blocked(pos.x, pos.y, 9.0) { return None; }
        let rng = &mut self.rng;
        let mut look = Look::random(|n| rng.below(n));
        let (hp, weapon) = match kind {
            Kind::RedFang => { look.col[S_TOP] = 3; look.opt[S_MASK] = 2; look.col[S_MASK] = 3;
                (70.0, weapon_id(["Fists", "Steel Pipe", "Pocket Knife", "9mm Pistol"][self.rng.below(4)])) }
            Kind::BlueTide => { look.col[S_TOP] = 7; look.opt[S_HAT] = 2; look.col[S_HAT] = 7;
                (70.0, weapon_id(["Fists", "Wooden Bat", "Machete", "9mm Pistol"][self.rng.below(4)])) }
            Kind::Police => { look.col[S_TOP] = 8; look.col[S_PANTS] = 8; look.opt[S_TOP] = 4; look.opt[S_HAT] = 4; look.col[S_HAT] = 8;
                (90.0, weapon_id(if self.rng.below(3) == 0 { "Stun Baton" } else { "9mm Pistol" })) }
            Kind::Swat => { look.opt[S_ARMOR] = 2; look.col[S_ARMOR] = 1; look.opt[S_HAT] = 5; (160.0, weapon_id("SMG")) }
            Kind::Guard => { look.opt[S_ARMOR] = 1; look.opt[S_HAT] = 1; (110.0, weapon_id("Pump Shotgun")) }
            Kind::Rioter => { look.opt[S_MASK] = 2; (50.0, weapon_id(["Glass Bottle", "Molotov", "Crowbar"][self.rng.below(3)])) }
            Kind::Maniac => { look.opt[S_MASK] = 5; look.opt[S_BUILD] = 2; (260.0, weapon_id(["Road Sign", "Steel Cutter"][self.rng.below(2)])) }
            Kind::Hunter => { look.col[S_TOP] = 1; look.opt[S_EYES] = 1; look.opt[S_TOP] = 3; (130.0, weapon_id("Silenced Pistol")) }
            _ => (40.0, 0),
        };
        let id = self.next_id;
        self.next_id += 1;
        self.actors.push(Game::make_actor(id, kind, pos, look, weapon, hp));
        Some(id)
    }

    pub fn player(&self) -> &Actor { &self.actors[0] }
    pub fn ppos(&self) -> Vec2 { self.actors[0].pos }
    pub fn stars(&self) -> u32 { ((self.profile.heat / 100.0).ceil() as u32).min(5) }
    pub fn night(&self) -> bool { self.profile.clock < 6.0 || self.profile.clock >= 19.0 }

    pub fn say(&mut self, m: impl Into<String>) {
        self.messages.push((m.into(), 4.5));
        if self.messages.len() > 3 { self.messages.remove(0); }
    }

    pub fn train(&mut self, stat: usize, amount: f32) {
        let before = self.profile.level();
        if self.profile.stats.train(stat, amount) > 0 {
            self.say(format!("{} increased to {}", STAT_NAMES[stat], self.profile.stats.level[stat]));
            self.sounds.push(Sfx::Level);
        }
        if self.profile.level() > before {
            self.profile.skill_points += 1;
            self.say("Level up! Pick a perk in the pause menu.");
        }
    }

    pub fn achieve(&mut self, i: usize) {
        if self.profile.achievements & (1 << i) == 0 {
            self.profile.achievements |= 1 << i;
            self.say(format!("Achievement: {}", ACHIEVEMENTS[i]));
        }
    }

    /// Records a crime. Witnesses (police nearby or civilians) raise the heat.
    pub fn crime(&mut self, at: Vec2, amount: f32) {
        let stealth = 1.0 + 0.2 * self.profile.stats.bonus(STL) + 0.1 * self.profile.look.impact().1.max(0) as f32;
        let range = if self.sneaking { 130.0 } else { 300.0 } / stealth.sqrt();
        let seen = self.actors.iter().skip(1).any(|a| a.down <= 0.0 && matches!(a.kind, Kind::Police | Kind::Civilian | Kind::Swat | Kind::Guard)
            && a.pos.distance(at) < range && self.world.sees((a.pos.x, a.pos.y), (at.x, at.y)));
        if seen {
            self.profile.heat = (self.profile.heat + amount / stealth.sqrt()).min(500.0);
            self.crime_timer = 0.0;
            if self.stars() >= 4 { self.achieve(3); }
        }
    }

    pub fn burst(&mut self, pos: Vec2, color: u32, n: usize, speed: f32) {
        let cap = ((MAX_PARTICLES as f32 * (0.55 + 0.45 * self.quality)) as usize).max(64);
        for _ in 0..n {
            if self.particles.len() >= cap { self.particles.swap_remove(0); }
            let v = angle_vec(self.rng.range(0.0, 6.28)) * self.rng.range(speed * 0.3, speed);
            self.particles.push(Particle { pos, vel: v, life: self.rng.range(0.25, 0.7), size: self.rng.range(2.0, 5.0), color });
        }
    }

    pub fn ignite(&mut self, pos: Vec2, life: f32) {
        if self.fires.len() < MAX_FIRES && self.world.at(pos.x, pos.y) != Tile::Water { self.fires.push(Fire { pos, life }); }
    }

    pub fn hurt_tile(&mut self, at: Vec2, dmg: f32, by_player: bool) {
        if let Some(t) = self.world.damage(at.x, at.y, dmg) {
            let color = match t { Tile::Window => 0xbfe8ff, Tile::Tree => 0x3f7a35, Tile::Door | Tile::Fence => 0x8a5a32, _ => 0xa89c90 };
            self.burst(at, color, 14, 160.0);
            self.sounds.push(Sfx::Break);
            self.shake = self.shake.max(4.0);
            if t == Tile::Wall || t == Tile::Window { if self.rng.below(3) == 0 { self.drops.push(Drop { pos: at, loot: Loot::Item(Item::Scrap, 1), life: 60.0 }); } }
            if by_player { self.achieve_demolition(); self.crime(at, 8.0); }
        }
    }

    fn achieve_demolition(&mut self) { self.achieve(2); }

    pub fn hurt_prop(&mut self, i: usize, dmg: f32, by_player: bool) {
        let p = &mut self.world.props[i];
        if p.hp <= 0.0 { return; }
        p.hp -= dmg;
        p.flash = 0.1;
        if p.hp > 0.0 { return; }
        let (kind, at) = (p.kind, vec2(p.x, p.y));
        self.burst(at, 0x9a7a55, 12, 150.0);
        self.sounds.push(Sfx::Break);
        match kind {
            PropKind::Barrel | PropKind::GasTank => self.explode(at, 90.0, 110.0, if by_player { PLAYER } else { u32::MAX }),
            PropKind::Safe => self.drops.push(Drop { pos: at, loot: Loot::Cash(150 + self.rng.below(250) as u32), life: 60.0 }),
            PropKind::Vending => for _ in 0..3 {
                let off = vec2(self.rng.range(-20.0, 20.0), self.rng.range(-20.0, 20.0));
                self.drops.push(Drop { pos: at + off, loot: Loot::Item(Item::EnergyDrink, 1), life: 60.0 });
            },
            PropKind::Crate | PropKind::Dumpster => { let loot = self.roll_loot(Source::Trash); self.drops.push(Drop { pos: at, loot, life: 60.0 }); }
            _ => {}
        }
        if by_player { self.crime(at, 6.0); }
        // Crates count toward a smash job even when fire or NPCs break them.
        if kind == PropKind::Crate && (by_player || at.distance(self.ppos()) < 800.0) {
            if let Some(Job { kind: JobKind::Smash(n), .. }) = &mut self.job { *n = n.saturating_sub(1); }
        }
    }

    pub fn roll_loot(&mut self, source: Source) -> Loot {
        let luck = self.profile.stats.bonus(LCK);
        if self.rng.f() < 0.12 + 0.02 * luck {
            let pool: Vec<usize> = (1..WEAPONS.len()).filter(|i| WEAPONS[*i].source == source || (source == Source::Trash && WEAPONS[*i].rarity == Rarity::Junk)).collect();
            if !pool.is_empty() {
                let total: f32 = pool.iter().map(|i| WEAPONS[*i].rarity.weight()).sum();
                let mut roll = self.rng.f() * total;
                for i in &pool { roll -= WEAPONS[*i].rarity.weight(); if roll <= 0.0 { return Loot::Weapon(*i); } }
                return Loot::Weapon(pool[0]);
            }
        }
        match self.rng.below(11) {
            0 => Loot::Item(Item::Scrap, 2), 1 => Loot::Item(Item::Cloth, 2), 2 => Loot::Item(Item::Nails, 3),
            3 => Loot::Item(Item::Bottle, 1), 4 => Loot::Item(Item::Fuel, 1), 5 => Loot::Item(Item::Painkillers, 1),
            6 => Loot::Item(Item::Burger, 1), 7 => Loot::Item(Item::Ammo, 1), 8 => Loot::Cash(5 + self.rng.below(30) as u32),
            9 => Loot::Item(Item::Scope, 1), _ => Loot::Item(Item::ExtMag, 1),
        }
    }

    pub fn collect(&mut self, loot: &Loot) -> bool {
        match loot {
            Loot::Cash(c) => { self.profile.cash = self.profile.cash.saturating_add(*c); self.say(format!("+${c}")); }
            Loot::Item(Item::Ammo, n) => { self.profile.ammo += 30 * *n as u32; self.say("+ Ammo"); }
            Loot::Item(i, n) => {
                let (_, name, wt, _) = ITEMS[*i as usize];
                if self.profile.weight() + wt * *n as f32 > self.profile.capacity() { self.say("Inventory too heavy"); return false; }
                self.profile.items[*i as usize] = self.profile.items[*i as usize].saturating_add(*n);
                self.say(format!("+{n} {name}"));
            }
            Loot::Weapon(w) => {
                if !self.profile.give_weapon(*w) { self.say("Inventory too heavy"); return false; }
                self.say(format!("+ {} ({})", WEAPONS[*w].name, WEAPONS[*w].rarity.name()));
            }
        }
        self.sounds.push(Sfx::Pickup);
        true
    }

    pub fn damage_actor(&mut self, idx: usize, dmg: f32, push: Vec2, owner: u32) {
        let mut dmg = dmg;
        if idx == 0 {
            if self.dodge > 0.0 || self.driving.is_some() || self.dead > 0.0 { return; }
            if self.profile.has_perk(0) { dmg *= 0.85; }
            let armor = [1.0, 0.75, 0.55, 1.0][self.profile.look.opt[S_ARMOR] as usize];
            dmg *= armor;
            self.shake = self.shake.max(6.0);
            self.dirt = (self.dirt + 0.1).min(1.0);
            self.train(END, dmg * 0.25);
        }
        let a = &mut self.actors[idx];
        if a.hp <= 0.0 { return; }
        a.hp -= dmg;
        a.flash = 0.12;
        a.stun = a.stun.max(0.12);
        a.vel += push;
        if push.length() > 260.0 && idx != 0 { a.down = 1.2; }
        let (pos, kind, dead, jobt) = (a.pos, a.kind, a.hp <= 0.0, a.job_target);
        if owner != idx as u32 && owner != u32::MAX && a.kind != Kind::Player {
            if a.kind == Kind::Civilian { a.fleeing = true; a.think = 4.0; }
            a.target = Some(owner);
        }
        self.burst(pos, 0xc0282a, 6, 110.0);
        self.sounds.push(Sfx::Hit);
        if owner == PLAYER && idx != 0 {
            self.hitstop = self.hitstop.max(0.045);
            self.shake = self.shake.max(3.5);
            self.crime(pos, if kind.lawful() { 60.0 } else if kind == Kind::Civilian { 35.0 } else { 6.0 });
        }
        if dead && idx != 0 {
            self.burst(pos, 0x8a1c20, 18, 170.0);
            if owner == PLAYER {
                self.achieve(0);
                self.train(CMB, 6.0);
                match kind {
                    Kind::RedFang => { self.profile.rep[0] -= 4; self.profile.rep[1] += 2; }
                    Kind::BlueTide => { self.profile.rep[1] -= 4; self.profile.rep[0] += 2; }
                    Kind::Civilian => self.profile.rep[2] -= 5,
                    Kind::Maniac | Kind::Rioter => self.profile.rep[2] += 4,
                    _ => {}
                }
            }
            // A job target counts no matter who lands the killing blow.
            if jobt { if let Some(Job { kind: JobKind::Fight(n), .. }) = &mut self.job { *n = n.saturating_sub(1); } }
            let w = self.actors[idx].weapon;
            if w != 0 && self.rng.below(3) == 0 { self.drops.push(Drop { pos, loot: Loot::Weapon(w), life: 45.0 }); }
            if kind == Kind::Maniac { self.drops.push(Drop { pos, loot: Loot::Weapon(weapon_id("Katana")), life: 60.0 }); }
            let cash = 3 + self.rng.below(25) as u32;
            self.drops.push(Drop { pos: pos + vec2(8.0, 4.0), loot: Loot::Cash(cash), life: 30.0 });
        }
    }

    pub fn explode(&mut self, at: Vec2, dmg: f32, radius: f32, owner: u32) {
        self.sounds.push(Sfx::Boom);
        self.shake = self.shake.max(14.0);
        self.burst(at, 0xffa030, 30, 320.0);
        self.burst(at, 0x555555, 20, 180.0);
        for i in 0..self.actors.len() {
            let d = self.actors[i].pos.distance(at);
            if d < radius {
                let push = (self.actors[i].pos - at).normalize_or_zero() * 420.0 * (1.0 - d / radius);
                self.damage_actor(i, dmg * (1.0 - d / radius * 0.6), push, owner);
            }
        }
        let r = (radius / TILE) as i32 + 1;
        for j in -r..=r {
            for i in -r..=r {
                let p = at + vec2(i as f32, j as f32) * TILE;
                if p.distance(at) < radius { self.hurt_tile(p, dmg * 1.8, owner == PLAYER); }
            }
        }
        for i in 0..self.world.props.len() {
            let p = &self.world.props[i];
            if p.hp > 0.0 && vec2(p.x, p.y).distance(at) < radius { self.hurt_prop(i, dmg, owner == PLAYER); }
        }
        for c in &mut self.cars { if c.pos.distance(at) < radius + 20.0 { c.hp -= dmg * 1.5; c.vel += (c.pos - at).normalize_or_zero() * 200.0; c.flash = 0.1; } }
    }

    /// Performs an attack from actor `idx` with weapon `wid` in direction `dir`.
    pub fn attack(&mut self, idx: usize, wid: usize, dir: Vec2) {
        let w = &WEAPONS[wid];
        let (pos, id) = (self.actors[idx].pos, self.actors[idx].id);
        let player = idx == 0;
        let mods = if player { self.profile.weapons.get(self.profile.equipped).map_or(0, |s| s.mods) } else { 0 };
        let a = &mut self.actors[idx];
        a.facing = dir.y.atan2(dir.x);
        a.cooldown = w.cooldown * if player { 1.0 } else { 1.8 };
        a.swing = w.cooldown.min(0.3);
        let spread = w.spread * if player && self.profile.has_perk(2) { 0.5 } else { 1.0 } * if mods & 1 != 0 { 0.75 } else { 1.0 };
        let base = dir.y.atan2(dir.x);
        match w.class {
            Class::Melee => {
                let mut dmg = w.damage;
                if player {
                    dmg *= 1.0 + 0.12 * self.profile.stats.bonus(STR) + 0.08 * self.profile.stats.bonus(CMB);
                    if self.profile.has_perk(1) { dmg *= 1.2; }
                    if self.combo == 3 { dmg *= 1.6; }
                    if self.rng.f() < 0.06 + 0.02 * self.profile.stats.bonus(LCK) { dmg *= 2.0; self.say("Critical hit!"); }
                } else { dmg *= 0.55; }
                let reach = w.range;
                let hit: Vec<usize> = (0..self.actors.len()).filter(|&i| {
                    let t = &self.actors[i];
                    i != idx && t.hp > 0.0 && t.pos.distance(pos) < reach + 8.0 && (t.pos - pos).normalize_or_zero().dot(dir) > 0.35
                }).collect();
                let landed = !hit.is_empty();
                for i in hit {
                    let kb = if player && self.combo == 3 { 320.0 } else { 90.0 + w.weight * 20.0 };
                    self.damage_actor(i, dmg, dir * kb, id);
                    if w.effect == Effect::Stun { self.actors[i].stun = 1.4; }
                }
                if player && landed {
                    self.combo = if self.combo >= 3 { 1 } else { self.combo + 1 };
                    self.combo_timer = 1.2;
                    self.train(STR, 1.0);
                }
                for k in [0.5, 1.0] { self.hurt_tile(pos + dir * reach * k, dmg * 0.8, player); }
                for i in 0..self.world.props.len() {
                    let p = &self.world.props[i];
                    if p.hp > 0.0 && vec2(p.x, p.y).distance(pos + dir * reach * 0.7) < 22.0 { self.hurt_prop(i, dmg, player); }
                }
                for c in &mut self.cars { if c.pos.distance(pos + dir * reach) < 28.0 { c.hp -= dmg * 0.6; c.flash = 0.1; } }
                // Door kick: a committed swing blows a door open instantly.
                let dp = pos + dir * reach * 0.6;
                if self.world.at(dp.x, dp.y) == Tile::Door { self.hurt_tile(dp, 999.0, player); self.shake = self.shake.max(5.0); }
                if w.effect == Effect::Smoke && self.clouds.len() < 8 { self.clouds.push(Cloud { pos: pos + dir * 40.0, life: 1.5 }); }
            }
            Class::Gun | Class::Launcher => {
                for _ in 0..w.pellets {
                    if self.bullets.len() >= MAX_BULLETS { break; }
                    let ang = base + self.rng.range(-spread, spread);
                    let speed = if w.class == Class::Launcher { 420.0 } else { 900.0 };
                    let dmg = if player { w.damage * (1.0 + 0.05 * self.profile.stats.bonus(CMB)) } else { w.damage * 0.4 };
                    self.bullets.push(Bullet { pos: pos + dir * 14.0, vel: angle_vec(ang) * speed, life: w.range / speed, damage: dmg, owner: id, weapon: wid });
                }
                self.sounds.push(Sfx::Shot);
                self.burst(pos + dir * 16.0, 0xffe070, 4, 80.0);
                self.actors[idx].vel -= dir * 40.0;
                if self.particles.len() < MAX_PARTICLES {
                    let side = Vec2::from_angle(base + 1.5708);
                    self.particles.push(Particle { pos: pos + dir * 10.0 + side * 5.0, vel: side * self.rng.range(50.0, 110.0), life: 0.5, size: 1.5, color: 0xd8c850 });
                }
                if player {
                    self.shake = self.shake.max(2.0 + w.damage * 0.03);
                    if wid != weapon_id("Silenced Pistol") { self.crime(pos, 3.0); }
                    // Gunfire near a live event drags the law into the fight.
                    if self.rng.below(5) == 0 {
                        let ev = self.events.active.iter().map(|e| e.pos).find(|p| p.distance(pos) < 500.0);
                        if let Some(ev) = ev {
                            let criminal = self.actors.iter().skip(1).find(|a| a.event && a.pos.distance(ev) < 420.0
                                && !matches!(a.kind, Kind::Civilian | Kind::Police | Kind::Swat)).map(|a| a.id);
                            if let Some(cid) = criminal {
                                let sp = ev + angle_vec(self.rng.range(0.0, 6.28)) * self.rng.range(70.0, 150.0);
                                if let Some(nid) = self.spawn(Kind::Police, sp) {
                                    if let Some(a) = self.actors.iter_mut().find(|a| a.id == nid) { a.target = Some(cid); a.think = 6.0; }
                                    self.sounds.push(Sfx::Siren);
                                }
                            }
                        }
                    }
                }
            }
            Class::Thrown => {
                let speed = w.range / 0.6;
                self.bombs.push(Bomb { pos: pos + dir * 12.0, vel: dir * speed, timer: if w.effect == Effect::Remote { f32::MAX } else { 0.7 }, weapon: wid, owner: id });
            }
            Class::Flame => {
                for _ in 0..2 {
                    let ang = base + self.rng.range(-spread, spread);
                    if self.bullets.len() < MAX_BULLETS {
                        self.bullets.push(Bullet { pos: pos + dir * 12.0, vel: angle_vec(ang) * 260.0, life: w.range / 260.0, damage: w.damage, owner: id, weapon: wid });
                    }
                }
            }
        }
    }

    /// Player attack using the equipped weapon, handling ammunition.
    pub fn player_attack(&mut self, dir: Vec2) {
        if self.actors[0].cooldown > 0.0 || self.reload > 0.0 { return; }
        let e = self.profile.equipped;
        let slot = self.profile.weapons[e].clone();
        let w = &WEAPONS[slot.weapon];
        match w.class {
            Class::Gun | Class::Launcher | Class::Flame => {
                if slot.mag == 0 { self.start_reload(); return; }
                self.profile.weapons[e].mag -= 1;
                self.attack(0, slot.weapon, dir);
            }
            Class::Thrown => {
                self.attack(0, slot.weapon, dir);
                if w.effect == Effect::Remote && slot.count == 0 { return; }
                self.profile.weapons[e].count = slot.count.saturating_sub(1);
                if self.profile.weapons[e].count == 0 { self.profile.weapons.remove(e); self.profile.equipped = 0; }
            }
            Class::Melee => self.attack(0, slot.weapon, dir),
        }
    }

    pub fn start_reload(&mut self) {
        let s = &self.profile.weapons[self.profile.equipped];
        let w = &WEAPONS[s.weapon];
        if w.mag > 0 && s.mag < mag_cap(s) && self.reload <= 0.0 {
            if self.profile.ammo == 0 { self.say("Out of ammo"); } else {
                self.reload = 1.1;
                tutorial::hint(self, tutorial::RELOAD, "HINT: Reload draws from your shared ammo pool.");
            }
        }
    }

    pub fn use_item(&mut self, i: Item) {
        let n = i as usize;
        if self.profile.items[n] == 0 { return; }
        let max = self.profile.max_hp();
        let heal = |g: &mut Game, v: f32| g.actors[0].hp = (g.actors[0].hp + v).min(max);
        match i {
            Item::Medkit => heal(self, 60.0),
            Item::Painkillers => heal(self, 25.0),
            Item::Burger => { heal(self, 15.0); self.train(END, 4.0); }
            Item::Protein => { self.train(STR, 14.0); self.stamina = 100.0; }
            Item::EnergyDrink => { self.stamina = 100.0; self.train(AGI, 4.0); }
            Item::Book => self.train(INT, 20.0),
            Item::Scope | Item::ExtMag => {
                let e = self.profile.equipped;
                let cls = WEAPONS[self.profile.weapons[e].weapon].class;
                if cls != Class::Gun && cls != Class::Launcher { self.say("Equip a firearm first"); return; }
                let bit = if i == Item::Scope { 1u8 } else { 2u8 };
                if self.profile.weapons[e].mods & bit != 0 { self.say("Already installed"); return; }
                self.profile.weapons[e].mods |= bit;
                if bit == 2 { let cap = mag_cap(&self.profile.weapons[e]); self.profile.weapons[e].mag = cap; }
                self.profile.items[n] -= 1;
                self.say(format!("Installed {}", ITEMS[n].1));
                return;
            }
            _ => return,
        }
        self.profile.items[n] -= 1;
        self.say(format!("Used {}", ITEMS[n].1));
    }

    pub fn can_craft(&self, r: &Recipe) -> bool {
        self.profile.stats.level[INT] >= r.intelligence && r.needs.iter().all(|(i, n)| self.profile.items[*i as usize] >= *n)
            && r.base.map_or(true, |b| self.profile.weapons.iter().any(|s| s.weapon == weapon_id(b)))
    }

    pub fn craft(&mut self, r: &Recipe) {
        if !self.can_craft(r) { self.say("Missing materials or Intelligence"); return; }
        if !self.profile.give_weapon(weapon_id(r.out)) { self.say("Inventory too heavy"); return; }
        for (i, n) in r.needs { self.profile.items[*i as usize] -= n; }
        if let Some(b) = r.base {
            if let Some(k) = self.profile.weapons.iter().position(|s| s.weapon == weapon_id(b)) { self.profile.weapons.remove(k); }
        }
        self.profile.equipped = 0;
        self.train(INT, 6.0);
        self.say(format!("Crafted {}", r.out));
    }

    pub fn price(&self, base: u32) -> u32 {
        let mut off = 0.04 * self.profile.stats.bonus(CHA) + 0.02 * self.profile.look.impact().0 as f32;
        if self.profile.has_perk(4) { off += 0.15; }
        (base as f32 * (1.0 - off.clamp(-0.3, 0.5))).max(1.0) as u32
    }

    pub fn context(&self) -> Option<Context> {
        if self.driving.is_some() || self.dead > 0.0 { return None; }
        let p = self.ppos();
        if let Some(i) = self.cars.iter().position(|c| c.hp > 0.0 && c.pos.distance(p) < 46.0) { return Some(Context::Car(i)); }
        if let Some(i) = self.drops.iter().position(|d| d.pos.distance(p) < 30.0 && matches!(d.loot, Loot::Weapon(_))) { return Some(Context::Pickup(i)); }
        let near = |k: &dyn Fn(PropKind) -> bool| self.world.props.iter().position(|pr| pr.hp > 0.0 && k(pr.kind) && vec2(pr.x, pr.y).distance(p) < 36.0);
        use PropKind::*;
        if let Some(i) = near(&|k| k.pickup().is_some()) { return Some(Context::Pickup(usize::MAX - i)); }
        if let Some(i) = near(&|k| matches!(k, Trash | Dumpster)) { return Some(Context::Search(i)); }
        if let Some(i) = near(&|k| matches!(k, PunchBag | Treadmill | Weights | Bookshelf | Workbench | Vending)) { return Some(Context::Use(i)); }
        if let Some(i) = near(&|k| matches!(k, Safe | Register)) { return Some(Context::Rob(i)); }
        if let Some(i) = self.world.stores.iter().position(|s| vec2(s.x, s.y).distance(p) < 52.0) { return Some(Context::Shop(i)); }
        self.actors.iter().skip(1).find(|a| a.kind == Kind::Civilian && !a.fleeing && a.pos.distance(p) < 40.0).map(|a| Context::Talk(a.id))
    }

    /// Runs the contextual action. Shop and Talk are handled by the UI.
    pub fn interact(&mut self, c: Context) {
        if matches!(c, Context::Pickup(_) | Context::Search(_) | Context::Rob(_)) { self.actors[0].use_t = 0.5; }
        match c {
            Context::Car(i) => self.enter(i),
            Context::Pickup(i) if i < self.drops.len() => {
                let loot = self.drops[i].loot.clone();
                if self.collect(&loot) { self.drops.remove(i); }
            }
            Context::Pickup(i) => {
                let i = usize::MAX - i;
                if let Some(name) = self.world.props[i].kind.pickup() {
                    if self.collect(&Loot::Weapon(weapon_id(name))) {
                        self.world.props[i].hp = 0.0;
                        self.profile.equipped = self.profile.weapons.iter().position(|s| s.weapon == weapon_id(name)).unwrap_or(0);
                    }
                }
            }
            Context::Search(i) => {
                if self.world.props[i].cooldown > 0.0 { self.say("Already searched"); return; }
                self.world.props[i].cooldown = 90.0;
                let rolls = if self.profile.has_perk(5) { 2 } else { 1 };
                for _ in 0..rolls { let l = self.roll_loot(Source::Trash); self.collect(&l); }
                self.train(LCK, 2.0);
            }
            Context::Use(i) => {
                let kind = self.world.props[i].kind;
                if kind == PropKind::Vending {
                    let cost = self.price(15);
                    if self.profile.cash >= cost { if self.collect(&Loot::Item(Item::EnergyDrink, 1)) { self.profile.cash -= cost; } } else { self.say("Not enough cash"); }
                    return;
                }
                if kind == PropKind::Workbench { self.say("Open Pause > Craft to build weapons"); return; }
                if self.stamina < 25.0 { self.say("Too tired"); return; }
                self.stamina -= 25.0;
                self.actors[0].swing = 0.3;
                self.world.props[i].flash = 0.2;
                self.profile.clock = (self.profile.clock + 0.3) % 24.0;
                match kind {
                    PropKind::PunchBag => { self.train(STR, 6.0); self.train(CMB, 4.0); }
                    PropKind::Treadmill => { self.train(AGI, 6.0); self.train(END, 5.0); }
                    PropKind::Weights => self.train(STR, 9.0),
                    _ => self.train(INT, 9.0),
                }
                self.achieve(5);
                self.sounds.push(Sfx::Hit);
            }
            Context::Rob(i) => {
                let p = &mut self.world.props[i];
                if p.cooldown > 0.0 { self.say("Nothing left to take"); return; }
                p.cooldown = 180.0;
                let at = vec2(p.x, p.y);
                let big = p.kind == PropKind::Safe;
                let cash = if big { 120 } else { 50 } + self.rng.below(if big { 280 } else { 120 }) as u32;
                self.collect(&Loot::Cash(cash));
                if big { let l = self.roll_loot(Source::Gunshop); self.collect(&l); self.collect(&Loot::Item(Item::Valuables, 1)); }
                self.train(STL, 8.0);
                self.profile.rep[2] -= 2;
                self.crime(at, 110.0);
            }
            Context::Shop(_) | Context::Talk(_) => {}
        }
    }

    pub fn enter(&mut self, i: usize) {
        if self.cars[i].occupied { self.say("Carjacked!"); let p = self.cars[i].pos + vec2(34.0, 0.0); self.spawn(Kind::Civilian, p);
            self.crime(p, 80.0); self.cars[i].occupied = false; }
        else if self.cars[i].kind == CarKind::Cruiser { self.crime(self.cars[i].pos, 90.0); }
        self.driving = Some(i);
        self.actors[0].swing = 0.35;
        self.burst(self.cars[i].pos, 0xcfc8b8, 5, 70.0);
        self.achieve(1);
        tutorial::hint(self, tutorial::VEHICLE, "HINT: Gas, brake, drift. Repair and tuning need Scrap.");
        self.say(format!("Driving: {}", self.cars[i].kind.name()));
    }

    pub fn exit_car(&mut self) {
        let Some(i) = self.driving else { return };
        let c = &self.cars[i];
        let side = angle_vec(c.heading + 1.5708) * 30.0;
        for off in [side, -side, angle_vec(c.heading) * 42.0, angle_vec(c.heading) * -42.0] {
            let p = c.pos + off;
            if !self.world.blocked(p.x, p.y, 9.0) { self.actors[0].pos = p; self.driving = None; return; }
        }
        self.say("Door is blocked");
    }

    fn park_cars(&mut self) {
        use CarKind::*;
        let s = self.world.spawn;
        self.cars.push(Car::new(Sedan, vec2(s.0 - 60.0, s.1 - 250.0), 1.5708));
        for _ in 0..34 {
            let cx = self.rng.below(3) * 50;
            let tx = cx as f32 + if self.rng.below(2) == 0 { 1.0 } else { 26.0 };
            let ty = self.rng.below(140) as f32 + 5.0;
            let kind = [Sedan, Sedan, Sports, Truck, Taxi, Bike, Cruiser][self.rng.below(7)];
            let mut c = Car::new(kind, vec2(tx * TILE, ty * TILE), 1.5708);
            c.occupied = self.rng.below(3) == 0;
            self.cars.push(c);
        }
    }

    pub fn random_point(&mut self, min: f32, max: f32) -> Option<Vec2> {
        let p = self.ppos();
        for _ in 0..30 {
            let q = p + angle_vec(self.rng.range(0.0, 6.28)) * self.rng.range(min, max);
            if !self.world.blocked(q.x, q.y, 10.0) { return Some(q); }
        }
        None
    }

    fn spawn_ambient(&mut self, min: f32, max: f32) {
        let Some(p) = self.random_point(min, max) else { return };
        let d = district_at(p.x, p.y);
        let roll = self.rng.below(100);
        let kind = match d {
            District::Slums => if roll < 30 { Kind::RedFang } else { Kind::Civilian },
            District::Industrial | District::Docks => if roll < 30 { Kind::BlueTide } else { Kind::Civilian },
            District::Military => if roll < 60 { Kind::Guard } else { Kind::Civilian },
            District::Downtown | District::Rich => if roll < 12 { Kind::Police } else { Kind::Civilian },
            _ => if roll < 5 { Kind::Police } else { Kind::Civilian },
        };
        self.spawn(kind, p);
    }

    fn hostile(&self, a: &Actor, t: &Actor) -> bool {
        use Kind::*;
        match (a.kind, t.kind) {
            (RedFang, BlueTide) | (BlueTide, RedFang) => true,
            (RedFang, Player) => self.profile.rep[0] < -6,
            (BlueTide, Player) => self.profile.rep[1] < -6,
            (Police | Swat, Player) => self.profile.heat > 0.0,
            (Police | Swat, Rioter | Maniac | RedFang | BlueTide) => t.target.is_some(),
            (Maniac, k) => k != Maniac,
            (Hunter, Player) => true,
            (Guard, Player) => district_at(t.pos.x, t.pos.y) == District::Military || self.profile.heat > 200.0 || a.event,
            _ => false,
        }
    }

    fn think(&mut self, i: usize) {
        let a = &self.actors[i];
        let sight = if a.kind == Kind::Maniac || a.kind == Kind::Hunter { 420.0 } else { 230.0 };
        // Sneaking and dark clothing shorten the distance at which the player is noticed.
        let hidden = if self.sneaking { 0.5 } else { 1.0 };
        let mut best: Option<(f32, u32)> = None;
        for t in &self.actors {
            if t.id == a.id || t.hp <= 0.0 { continue; }
            let d = a.pos.distance(t.pos);
            let limit = if t.id == PLAYER { sight * hidden } else { sight };
            let angry = a.target == Some(t.id) && a.kind != Kind::Civilian && d < 500.0;
            if (angry || (d < limit && self.hostile(a, t))) && best.map_or(true, |b| d < b.0) { best = Some((d, t.id)); }
        }
        let goal = a.pos + angle_vec(self.rng.range(0.0, 6.28)) * self.rng.range(40.0, 160.0);
        let a = &mut self.actors[i];
        if a.fleeing { a.fleeing = false; }
        a.target = best.map(|b| b.1);
        if a.target.is_none() { a.goal = goal; }
        a.think = 0.6 + (a.id % 7) as f32 * 0.1;
    }

    fn update_npc(&mut self, i: usize, dt: f32) {
        if self.actors[i].think <= 0.0 { self.think(i); }
        let a = &self.actors[i];
        if a.stun > 0.0 || a.down > 0.0 { return; }
        let ppos = self.ppos();
        let (mut dir, mut speed) = ((a.goal - a.pos), 45.0);
        let mut strike = None;
        if a.fleeing { dir = a.pos - ppos; speed = 140.0; }
        else if let Some(t) = a.target.and_then(|id| self.actors.iter().find(|t| t.id == id && t.hp > 0.0)) {
            let to = t.pos - a.pos;
            let w = &WEAPONS[a.weapon];
            let ranged = w.class != Class::Melee;
            let reach = if ranged { (w.range * 0.6).min(200.0) } else { w.range };
            dir = to;
            speed = 115.0;
            if to.length() < reach && self.world.sees((a.pos.x, a.pos.y), (t.pos.x, t.pos.y)) {
                speed = 0.0;
                if a.cooldown <= 0.0 { strike = Some(to.normalize_or_zero()); }
            }
        } else if dir.length() < 6.0 { speed = 0.0; }
        let weapon = a.weapon;
        let d = dir.normalize_or_zero();
        let a = &mut self.actors[i];
        if speed > 0.0 { a.facing = d.y.atan2(d.x); a.walk += dt * speed * 0.09; }
        a.vel += d * speed * dt * 10.0;
        if let Some(s) = strike { self.attack(i, weapon, s); }
    }

    fn move_actor(&mut self, i: usize, dt: f32) {
        let a = &mut self.actors[i];
        let step = a.vel * dt;
        if !self.world.blocked(a.pos.x + step.x, a.pos.y, 8.0) { a.pos.x += step.x; } else { a.goal = a.pos; }
        if !self.world.blocked(a.pos.x, a.pos.y + step.y, 8.0) { a.pos.y += step.y; } else { a.goal = a.pos; }
        a.vel *= (1.0 - 10.0 * dt).max(0.0);
        a.cooldown -= dt; a.swing -= dt; a.use_t -= dt; a.flash -= dt; a.stun -= dt; a.down -= dt; a.think -= dt;
    }

    fn update_cars(&mut self, c: &Controls, dt: f32) {
        for i in 0..self.cars.len() {
            let driven = self.driving == Some(i);
            let skill = 1.0 + 0.04 * self.profile.stats.bonus(DRV);
            let car = &mut self.cars[i];
            let (top, acc, grip, _, len, _) = car.kind.spec();
            let tune = if car.tuned { 1.2 } else { 1.0 };
            let fwd = angle_vec(car.heading);
            let mut fspeed = car.vel.dot(fwd);
            let side = car.vel - fwd * fspeed;
            let mut g = grip;
            if driven {
                // The left stick steers towards the pushed direction; pedals control speed.
                if c.movement.length() > 0.25 {
                    let want = c.movement.y.atan2(c.movement.x);
                    let mut diff = (want - car.heading + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
                    if fspeed < -20.0 { diff = -diff; }
                    let turn = (if c.drift { 4.6 } else { 3.0 }) * (fspeed.abs() / 90.0).min(1.0) * skill;
                    car.heading += diff.clamp(-turn * dt, turn * dt);
                }
                if c.gas { fspeed += acc * tune * dt; }
                if c.brake { fspeed -= acc * 1.3 * dt; }
                if c.drift { g = 1.2; }
            }
            fspeed = (fspeed * (1.0 - 0.5 * dt)).clamp(-top * 0.35, top * tune);
            car.vel = angle_vec(car.heading) * fspeed + side * (1.0 - g * dt).max(0.0);
            car.flash -= dt;
            if car.hp <= 0.0 { car.vel *= 0.9; }
            let step = car.vel * dt;
            if step.length() < 0.01 { continue; }
            let next = car.pos + step;
            let nose = next + angle_vec(car.heading) * (len / 2.0) * fspeed.signum();
            let speed = car.vel.length();
            let kind_hp_scale = if driven && self.profile.has_perk(6) { 0.5 } else { 1.0 };
            if self.world.at(nose.x, nose.y).solid() {
                if speed > 90.0 {
                    self.cars[i].hp -= speed * 0.06 * kind_hp_scale;
                    self.hurt_tile(nose, speed * 0.55, driven);
                    if driven { self.shake = self.shake.max(speed * 0.02); }
                }
                if self.world.at(nose.x, nose.y).solid() { let car = &mut self.cars[i]; car.vel = -car.vel * 0.25; continue; }
                self.cars[i].vel *= 0.7;
            }
            self.cars[i].pos = next;
            if speed > 80.0 {
                for k in 0..self.actors.len() {
                    if (k == 0 && self.driving.is_some()) || self.actors[k].down > 0.0 { continue; }
                    if self.actors[k].pos.distance(nose) < 20.0 {
                        let push = self.cars[i].vel * 1.3;
                        self.damage_actor(k, speed * 0.16, push, if driven { PLAYER } else { u32::MAX });
                    }
                }
                for k in 0..self.world.props.len() {
                    let p = &self.world.props[k];
                    if p.hp > 0.0 && vec2(p.x, p.y).distance(nose) < 22.0 { self.hurt_prop(k, speed * 0.5, driven); self.cars[i].hp -= 3.0 * kind_hp_scale; }
                }
                for k in 0..self.cars.len() {
                    if k != i && self.cars[k].pos.distance(nose) < 28.0 {
                        let v = self.cars[i].vel;
                        self.cars[k].vel += v * 0.6;
                        self.cars[k].hp -= speed * 0.12;
                        self.cars[i].hp -= speed * 0.06 * kind_hp_scale;
                        self.cars[i].vel *= 0.4;
                    }
                }
                if driven { self.train(DRV, dt); }
            }
        }
        // Wrecked cars explode once.
        for i in 0..self.cars.len() {
            if self.cars[i].hp <= 0.0 && self.cars[i].hp > -9000.0 {
                let at = self.cars[i].pos;
                self.cars[i].hp = -10000.0;
                let van = self.cars[i].kind == CarKind::Van && self.cars[i].event;
                let was_driven = self.driving == Some(i);
                if was_driven { self.driving = None; self.actors[0].pos = at; self.actors[0].hp -= 30.0; }
                self.explode(at, 80.0, 95.0, u32::MAX);
                self.ignite(at, 8.0);
                self.drops.push(Drop { pos: at + vec2(20.0, 0.0), loot: Loot::Item(Item::Scrap, 4), life: 60.0 });
                if van {
                    let cash = 600 + self.rng.below(900) as u32;
                    self.drops.push(Drop { pos: at - vec2(20.0, 0.0), loot: Loot::Cash(cash), life: 90.0 });
                    self.say("The cash box split open!");
                }
            }
        }
        if let Some(i) = self.driving {
            self.actors[0].pos = self.cars[i].pos;
            if c.repair {
                let max = self.cars[i].kind.spec().3;
                if self.cars[i].hp < max && self.profile.items[Item::Scrap as usize] >= 2 {
                    self.profile.items[Item::Scrap as usize] -= 2;
                    self.cars[i].hp = (self.cars[i].hp + max * 0.35).min(max);
                    self.say("Vehicle repaired");
                } else if !self.cars[i].tuned && self.profile.items[Item::Scrap as usize] >= 8 {
                    self.profile.items[Item::Scrap as usize] -= 8;
                    self.cars[i].tuned = true;
                    self.say("Engine upgraded");
                } else { self.say("Repair needs 2 Scrap (upgrade needs 8)"); }
            }
        }
    }

    fn update_projectiles(&mut self, dt: f32) {
        let mut bullets = std::mem::take(&mut self.bullets);
        bullets.retain_mut(|b| {
            b.life -= dt;
            b.pos += b.vel * dt;
            let w = &WEAPONS[b.weapon];
            let by_player = b.owner == PLAYER;
            let mut hit = b.life <= 0.0;
            if let Some(k) = self.actors.iter().position(|a| a.id != b.owner && a.hp > 0.0 && a.pos.distance(b.pos) < 11.0) {
                self.damage_actor(k, b.damage, b.vel.normalize_or_zero() * 70.0, b.owner);
                hit = true;
            }
            let t = self.world.at(b.pos.x, b.pos.y);
            if t.solid() && t != Tile::Water { self.hurt_tile(b.pos, b.damage, by_player); hit = true; }
            if let Some(k) = self.world.props.iter().position(|p| p.hp > 0.0 && vec2(p.x, p.y).distance(b.pos) < 13.0) { self.hurt_prop(k, b.damage, by_player); hit = true; }
            for (n, c) in self.cars.iter_mut().enumerate() {
                if !(by_player && self.driving == Some(n)) && c.pos.distance(b.pos) < 18.0 { c.hp -= b.damage * 0.7; c.flash = 0.08; hit = true; }
            }
            if w.class == Class::Flame && self.particles.len() < MAX_PARTICLES {
                self.particles.push(Particle { pos: b.pos, vel: b.vel * 0.1, life: 0.2, size: 6.0, color: 0xff8020 });
            }
            if hit {
                match w.effect {
                    Effect::Explode => self.explode(b.pos, b.damage, 90.0, b.owner),
                    Effect::Fire => if w.class == Class::Launcher || self.rng.below(12) == 0 { self.ignite(b.pos - b.vel * dt, 5.0) },
                    _ => {}
                }
            }
            !hit
        });
        self.bullets = bullets;
        let mut bombs = std::mem::take(&mut self.bombs);
        bombs.retain_mut(|b| {
            b.timer -= dt;
            let step = b.vel * dt;
            if self.world.at(b.pos.x + step.x, b.pos.y + step.y).solid() { b.vel = -b.vel * 0.3; } else { b.pos += step; }
            b.vel *= (1.0 - 2.5 * dt).max(0.0);
            let w = &WEAPONS[b.weapon];
            let touched = w.effect != Effect::Remote && self.actors.iter().position(|a| a.id != b.owner && a.hp > 0.0 && a.pos.distance(b.pos) < 12.0).map(|k| {
                if w.effect == Effect::None { self.damage_actor(k, w.damage, b.vel.normalize_or_zero() * 90.0, b.owner); }
            }).is_some();
            if b.timer > 0.0 && !touched { return true; }
            match w.effect {
                Effect::Explode | Effect::Remote => self.explode(b.pos, w.damage, 100.0, b.owner),
                Effect::Fire => { for off in [(0.0, 0.0), (24.0, 0.0), (-24.0, 0.0), (0.0, 24.0), (0.0, -24.0)] { self.ignite(b.pos + vec2(off.0, off.1), 6.0); } self.sounds.push(Sfx::Break); }
                Effect::Smoke => { if self.clouds.len() < 8 { self.clouds.push(Cloud { pos: b.pos, life: 8.0 }); } }
                Effect::Flash | Effect::Emp => {
                    self.burst(b.pos, 0xffffff, 30, 260.0);
                    for a in self.actors.iter_mut().skip(1) { if a.pos.distance(b.pos) < 120.0 { a.stun = 3.0; a.target = None; } }
                    if w.effect == Effect::Emp { for c in &mut self.cars { if c.pos.distance(b.pos) < 140.0 { c.vel = Vec2::ZERO; } } }
                    let pd = self.actors[0].pos.distance(b.pos);
                    if pd < 220.0 {
                        let peak = if w.effect == Effect::Flash { 1.0 } else { 0.5 };
                        self.flash = self.flash.max(peak * (1.0 - pd / 260.0).max(0.25));
                    }
                }
                _ => self.burst(b.pos, 0x9ad0b0, 6, 90.0),
            }
            false
        });
        self.bombs = bombs;
    }

    /// Detonates every placed remote charge.
    pub fn detonate(&mut self) -> bool {
        let mut any = false;
        for b in &mut self.bombs { if WEAPONS[b.weapon].effect == Effect::Remote { b.timer = 0.0; any = true; } }
        any
    }

    fn update_law(&mut self, dt: f32) {
        self.crime_timer += dt;
        if self.crime_timer > 8.0 {
            let watched = self.actors.iter().any(|a| a.kind.lawful() && a.target == Some(PLAYER));
            if !watched { self.profile.heat = (self.profile.heat - 7.0 * dt).max(0.0); }
        }
        let want = self.stars() as usize * 2;
        let have = self.actors.iter().filter(|a| a.kind.lawful()).count();
        if have < want && self.rng.f() < dt * 0.6 {
            // Spawn outside the camera so nobody materialises on screen.
            let vis = view_radius();
            if let Some(p) = self.random_point(vis + 30.0, vis + 300.0) {
                let kind = if self.stars() >= 4 { Kind::Swat } else { Kind::Police };
                if let Some(id) = self.spawn(kind, p) {
                    if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) { a.target = Some(PLAYER); a.think = 3.0; }
                    self.sounds.push(Sfx::Siren);
                }
            }
        }
    }

    pub fn update(&mut self, c: &Controls, dt: f32) {
        self.time += dt;
        self.shake = (self.shake - 40.0 * dt).max(0.0);
        self.flash = (self.flash - dt * 2.5).max(0.0);
        self.fps = if self.fps <= 0.0 { 60.0 } else { self.fps * 0.95 + (1.0 / dt.max(1e-4)) * 0.05 };
        let qt = if self.fps < 50.0 { 0.55 } else if self.fps > 57.0 { 1.0 } else { self.quality };
        self.quality += (qt - self.quality) * (dt * 1.5).min(1.0);
        for m in &mut self.messages { m.1 -= dt; }
        self.messages.retain(|m| m.1 > 0.0);
        if self.hitstop > 0.0 { self.hitstop -= dt; return; }
        // One in-game hour lasts 40 real seconds.
        self.profile.clock = (self.profile.clock + dt / 40.0) % 24.0;
        let wet = ((self.time / 97.0).sin() + (self.time / 41.0).sin()) > 1.2;
        self.rain = (self.rain + if wet { dt * 0.3 } else { -dt * 0.3 }).clamp(0.0, 1.0);

        if self.dead > 0.0 {
            self.dead -= dt;
            if self.dead <= 0.0 { self.respawn(); }
        } else {
            self.update_player(c, dt);
        }
        for i in 1..self.actors.len() { self.update_npc(i, dt); }
        for i in 0..self.actors.len() { self.move_actor(i, dt); }
        self.update_cars(c, dt);
        self.update_projectiles(dt);

        for f in 0..self.fires.len() {
            self.fires[f].life -= dt;
            let at = self.fires[f].pos;
            if self.rng.f() < dt * 6.0 && self.particles.len() < MAX_PARTICLES {
                self.particles.push(Particle { pos: at, vel: vec2(self.rng.range(-10.0, 10.0), -30.0), life: 0.9, size: 5.0, color: 0x66605c });
            }
            if self.rng.f() < dt * 2.0 {
                for k in 0..self.actors.len() { if self.actors[k].pos.distance(at) < 18.0 { self.damage_actor(k, 8.0, Vec2::ZERO, u32::MAX); } }
                let off = vec2(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0)) * TILE;
                self.hurt_tile(at + off, 15.0, false);
                for k in 0..self.world.props.len() { let p = &self.world.props[k]; if p.hp > 0.0 && vec2(p.x, p.y).distance(at) < 30.0 { self.hurt_prop(k, 9.0, false); } }
                if self.rain < 0.3 && self.rng.below(14) == 0 { self.ignite(at + off, 5.0); }
            }
            self.fires[f].life -= self.rain * dt * 2.0;
        }
        self.fires.retain(|f| f.life > 0.0);
        for p in &mut self.particles { p.life -= dt; p.pos += p.vel * dt; p.vel *= (1.0 - 4.0 * dt).max(0.0); }
        self.particles.retain(|p| p.life > 0.0);
        for s in &mut self.clouds { s.life -= dt; }
        self.clouds.retain(|s| s.life > 0.0);

        let ppos = self.ppos();
        for p in &mut self.world.props { p.cooldown -= dt; p.flash -= dt; }
        for d in &mut self.drops { d.life -= dt; }
        // Cash and materials are picked up by walking over them; weapons need the button.
        if self.driving.is_none() && self.dead <= 0.0 {
            let mut i = 0;
            while i < self.drops.len() {
                if !matches!(self.drops[i].loot, Loot::Weapon(_)) && self.drops[i].pos.distance(ppos) < 18.0 {
                    let l = self.drops[i].loot.clone();
                    if self.collect(&l) { self.drops.remove(i); continue; }
                }
                i += 1;
            }
        }
        self.drops.retain(|d| d.life > 0.0);
        if self.drops.len() > 60 { self.drops.remove(0); }

        // Recycle far away NPCs and keep the streets populated.
        self.actors.retain(|a| a.kind == Kind::Player || (a.hp > 0.0 && (a.pos.distance(ppos) < 900.0 || a.event)));
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            self.spawn_timer = 0.8;
            let ambient = self.actors.iter().filter(|a| !a.event).count();
            let want = ((if self.night() { 20 } else { 28 }) as f32 * (0.6 + 0.4 * self.quality)) as usize;
            if ambient < want { self.spawn_ambient(420.0, 800.0); }
        }
        self.update_law(dt);
        self.update_job();
        let mut events = std::mem::replace(&mut self.events, Events::new());
        events.update(self, dt);
        self.events = events;

        // First visit to a district pays a small discovery bonus.
        let d = district_at(ppos.x, ppos.y);
        let bit = 1u32 << (d as u32);
        if self.profile.visited & bit == 0 {
            self.profile.visited |= bit;
            self.profile.cash += 25;
            self.say(format!("Discovered: {}", d.name()));
            self.sounds.push(Sfx::Level);
        }
        self.profile.pos = (self.actors[0].pos.x, self.actors[0].pos.y);
        self.profile.hp = self.actors[0].hp;
    }

    fn update_player(&mut self, c: &Controls, dt: f32) {
        let max = self.profile.max_hp();
        self.actors[0].max_hp = max;
        if self.actors[0].hp <= 0.0 {
            self.dead = 3.0;
            self.driving = None;
            self.say("You were knocked out");
            return;
        }
        self.sneaking = c.sneak;
        self.dodge -= dt;
        self.vault_cd -= dt;
        self.combo_timer -= dt;
        if self.combo_timer <= 0.0 { self.combo = 0; }
        self.dirt = (self.dirt - dt * (0.005 + self.rain * 0.08)).max(0.0);
        if self.reload > 0.0 {
            self.reload -= dt;
            if self.reload <= 0.0 {
                let s = &mut self.profile.weapons[self.profile.equipped];
                let need = (mag_cap(s).saturating_sub(s.mag) as u32).min(self.profile.ammo);
                s.mag += need as u16;
                self.profile.ammo -= need;
            }
        }
        let regen = if self.profile.has_perk(7) { 24.0 } else { 14.0 };
        self.stamina = (self.stamina + regen * dt).min(100.0);
        if c.heal {
            if self.profile.items[Item::Medkit as usize] > 0 { self.use_item(Item::Medkit); } else { self.use_item(Item::Painkillers); }
        }
        if let Some(i) = self.driving {
            if c.vehicle { self.cars[i].vel *= 0.3; self.exit_car(); }
            return;
        }
        if c.swap { self.profile.equipped = (self.profile.equipped + 1) % self.profile.weapons.len(); self.reload = 0.0; }
        if c.reload { self.start_reload(); }
        let m = c.movement.clamp_length_max(1.0);
        let load = if self.profile.weight() > self.profile.capacity() { 0.5 } else { 1.0 };
        let speed = (150.0 + 14.0 * self.profile.stats.bonus(AGI)).min(330.0) * load * if self.sneaking { 0.5 } else { 1.0 };
        // Hop over low fences instead of getting stuck against them.
        if m.length() > 0.1 && self.vault_cd <= 0.0 && self.actors[0].stun <= 0.0 {
            let p = self.ppos();
            let ahead = p + m * 30.0;
            if self.world.at(ahead.x, ahead.y) == Tile::Fence {
                let beyond = p + m * 64.0;
                if !self.world.blocked(beyond.x, beyond.y, 8.0) {
                    self.actors[0].pos = beyond;
                    self.actors[0].vel = Vec2::ZERO;
                    self.vault_cd = 0.6;
                    self.burst(beyond, 0xbfb8a8, 5, 60.0);
                }
            }
        }
        if m.length() > 0.1 && self.actors[0].stun <= 0.0 {
            let a = &mut self.actors[0];
            a.vel += m * speed * dt * 10.0;
            a.walk += dt * speed * 0.09 * m.length();
            if c.aim.is_none() && a.swing <= 0.0 { a.facing = m.y.atan2(m.x); }
            if self.sneaking { self.train(STL, dt * 0.3); } else { self.train(AGI, dt * 0.15); }
        }
        // Foot dust while running.
        self.step_fx -= dt;
        if self.step_fx <= 0.0 && m.length() > 0.1 && !self.sneaking && self.actors[0].vel.length() > 80.0 {
            self.step_fx = 0.15;
            if self.particles.len() < MAX_PARTICLES {
                let p = self.ppos();
                self.particles.push(Particle { pos: p + vec2(self.rng.range(-3.0, 3.0), 5.0), vel: vec2(0.0, -10.0), life: 0.3, size: 2.5, color: 0x9a9080 });
            }
        }
        if c.dodge && self.stamina >= 25.0 && self.dodge <= -0.2 {
            self.stamina -= 25.0;
            self.dodge = 0.3;
            let d = if m.length() > 0.1 { m.normalize() } else { angle_vec(self.actors[0].facing) };
            self.actors[0].vel = d * 520.0;
            let p = self.ppos();
            self.burst(p, 0xcfc8b8, 8, 70.0);
            tutorial::hint(self, tutorial::DODGE, "HINT: Dodge burns stamina but grants brief invincibility.");
        }
        if let Some(a) = c.aim { self.actors[0].facing = a.y.atan2(a.x); tutorial::hint(self, tutorial::AIM, "HINT: Hold the right stick to aim, release to attack."); }
        if let Some(d) = c.fire { if !(WEAPONS[self.profile.weapons[self.profile.equipped].weapon].effect == Effect::Remote && self.detonate()) { self.player_attack(d); } }
        if c.fire.is_some() { tutorial::hint(self, tutorial::FIRE, "HINT: Witnesses raise your Heat — lay low to cool off."); }
        if c.melee && self.actors[0].cooldown <= 0.0 {
            // The melee button uses a melee weapon if one is equipped, otherwise fists.
            let w = self.profile.weapons[self.profile.equipped].weapon;
            let w = if WEAPONS[w].class == Class::Melee { w } else { 0 };
            let d = self.aim_assist(60.0);
            self.attack(0, w, d);
        }
        if c.throw {
            if !self.detonate() {
                let k = self.profile.weapons.iter().position(|s| WEAPONS[s.weapon].class == Class::Thrown);
                match k {
                    Some(k) => {
                        let prev = self.profile.equipped;
                        let n = self.profile.weapons.len();
                        self.profile.equipped = k;
                        self.actors[0].cooldown = 0.0;
                        let d = self.aim_assist(260.0);
                        self.player_attack(d);
                        if self.profile.weapons.len() == n { self.profile.equipped = prev; }
                        else if prev < n && prev != k { self.profile.equipped = if prev > k { prev - 1 } else { prev }; }
                    }
                    None => self.say("Nothing to throw"),
                }
            }
        }
        if c.action {
            if let Some(ctx) = self.context() {
                tutorial::hint(self, tutorial::INTERACT, "HINT: The context button appears only near usable things.");
                self.interact(ctx);
            }
        }
    }

    fn aim_assist(&self, range: f32) -> Vec2 {
        let p = self.player();
        self.actors.iter().skip(1).filter(|a| a.kind != Kind::Civilian && a.pos.distance(p.pos) < range)
            .min_by(|a, b| a.pos.distance(p.pos).total_cmp(&b.pos.distance(p.pos)))
            .map_or(angle_vec(p.facing), |a| (a.pos - p.pos).normalize_or_zero())
    }

    fn respawn(&mut self) {
        let s = self.world.spawn;
        self.actors[0].pos = vec2(s.0, s.1);
        self.actors[0].hp = self.profile.max_hp();
        self.actors[0].vel = Vec2::ZERO;
        self.profile.heat = 0.0;
        self.profile.cash -= self.profile.cash / 5;
        self.fires.clear();
        self.actors.truncate(1);
        self.job = None;
        self.say("Patched up. The hospital took 20% of your cash. Any active job was dropped.");
    }

    pub fn start_job(&mut self) {
        if self.job.is_some() { self.say("Finish your current job first"); return; }
        let reward = 80 + self.rng.below(120) as u32;
        let kind = match self.rng.below(3) {
            0 => {
                for _ in 0..3 {
                    if let Some(p) = self.random_point(250.0, 450.0) {
                        if let Some(id) = self.spawn(Kind::RedFang, p) { if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) { a.job_target = true; a.event = true; } }
                    }
                }
                let n = self.actors.iter().filter(|a| a.job_target).count() as u32;
                if n == 0 { self.say("No job right now"); return; }
                self.say("Job: take out the marked thugs"); JobKind::Fight(n)
            }
            1 => match self.random_point(700.0, 1100.0) {
                Some(p) => { self.say("Job: deliver the package (follow the marker)"); JobKind::Deliver(p) }
                None => return,
            },
            _ => { self.say("Job: smash 3 crates (try the docks)"); JobKind::Smash(3) }
        };
        self.job = Some(Job { kind, reward });
        tutorial::hint(self, tutorial::JOB, "HINT: Finish jobs for cash, reputation and Charisma.");
    }

    fn update_job(&mut self) {
        let Some(j) = &self.job else { return };
        let done = match j.kind { JobKind::Fight(n) | JobKind::Smash(n) => n == 0, JobKind::Deliver(p) => self.ppos().distance(p) < 36.0 };
        if done {
            let r = j.reward;
            self.job = None;
            self.profile.cash += r;
            self.profile.jobs_done += 1;
            self.profile.rep[2] += 3;
            self.train(CHA, 10.0);
            self.say(format!("Job complete! +${r}"));
            self.achieve(4);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(g: &mut Game, c: &Controls, secs: f32) {
        for _ in 0..(secs * 60.0) as usize { g.update(c, 1.0 / 60.0); }
    }

    #[test]
    fn long_random_session_stays_within_budgets() {
        let mut g = Game::new(Profile::default(), 99);
        let mut r = Rng(5);
        for step in 0..600 {
            let dir = vec2(r.range(-1.0, 1.0), r.range(-1.0, 1.0)).normalize_or_zero();
            let c = Controls { movement: dir, fire: Some(dir), melee: r.below(3) == 0, throw: r.below(20) == 0, swap: r.below(10) == 0,
                action: r.below(4) == 0, dodge: r.below(9) == 0, gas: true, vehicle: r.below(20) == 0, heal: true, ..Default::default() };
            if step % 40 == 0 { g.profile.heat = r.range(0.0, 500.0); g.events.force_next(&mut r); }
            run(&mut g, &c, 0.5);
            assert!(g.actors.len() <= MAX_ACTORS && g.particles.len() <= MAX_PARTICLES && g.fires.len() <= MAX_FIRES);
            assert!(g.profile.equipped < g.profile.weapons.len());
        }
    }

    #[test]
    fn released_shot_uses_one_round() {
        let mut g = Game::new(Profile::default(), 1);
        g.profile.equipped = 2;
        let before = g.profile.weapons[2].mag;
        g.update(&Controls::default(), 1.0 / 60.0);
        assert_eq!(g.profile.weapons[2].mag, before);
        g.update(&Controls { fire: Some(vec2(1.0, 0.0)), ..Default::default() }, 1.0 / 60.0);
        assert_eq!(g.profile.weapons[2].mag, before - 1);
    }

    #[test]
    fn crafting_consumes_materials() {
        let mut g = Game::new(Profile::default(), 1);
        g.profile.items[Item::Nails as usize] = 3;
        g.craft(&RECIPES[0]);
        assert_eq!(g.profile.items[Item::Nails as usize], 0);
        assert!(g.profile.weapons.iter().any(|s| s.weapon == weapon_id("Nail Bat")));
    }
}
