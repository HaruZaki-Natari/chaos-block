//! Dynamic random events with actor / fire / particle budget checks.
use crate::audio::Sfx;
use crate::data::*;
use crate::game::*;
use crate::world::{district_at, District, PropKind};
#[cfg(test)]
use crate::world::Rng;
use macroquad::math::{vec2, Vec2};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EventKind { TurfWar, ArmoredVan, Riot, Maniac, StreetRace, FoodTruck, AirDrop, Fire, Hunters, Party }

impl EventKind {
    pub const ALL: [EventKind; 10] = [EventKind::TurfWar, EventKind::ArmoredVan, EventKind::Riot, EventKind::Maniac, EventKind::StreetRace,
        EventKind::FoodTruck, EventKind::AirDrop, EventKind::Fire, EventKind::Hunters, EventKind::Party];
    pub fn banner(self) -> &'static str {
        ["TURF WAR NEARBY", "ARMORED VAN STRANDED", "RIOT BREAKING OUT", "ARMED MANIAC ON THE LOOSE", "ILLEGAL STREET RACE",
         "FOOD TRUCK SPILL", "MYSTERY AIR DROP", "BUILDING ON FIRE", "BOUNTY HUNTERS INCOMING", "UNDERGROUND PARTY"][self as usize]
    }
    /// NPCs the event needs, and whether it counts as a heavy event.
    pub fn cost(self) -> (usize, bool) {
        match self { EventKind::TurfWar => (10, true), EventKind::ArmoredVan => (4, false), EventKind::Riot => (10, true), EventKind::Maniac => (1, false),
            EventKind::StreetRace => (3, false), EventKind::FoodTruck => (5, false), EventKind::AirDrop => (6, true), EventKind::Fire => (0, true),
            EventKind::Hunters => (4, false), EventKind::Party => (8, false) }
    }
}

pub struct Active {
    pub kind: EventKind,
    pub pos: Vec2,
    pub left: f32,
    pub checkpoint: u8,
    joined: bool,
}

pub struct Events { pub active: Vec<Active>, pub timer: f32 }

/// True when spawning `kind` keeps the scene within its performance budget.
pub fn allowed(kind: EventKind, actors: usize, particles: usize, fires: usize, heavy_running: bool) -> bool {
    let (need, heavy) = kind.cost();
    actors + need <= MAX_ACTORS - 4 && particles < MAX_PARTICLES * 3 / 4 && !(heavy && heavy_running)
        && !(kind == EventKind::Fire && fires > MAX_FIRES / 2)
}

impl Events {
    pub fn new() -> Events { Events { active: Vec::new(), timer: 35.0 } }

    #[cfg(test)]
    pub fn force_next(&mut self, _r: &mut Rng) { self.timer = 0.0; }

    fn pick(g: &mut Game) -> EventKind {
        let d = district_at(g.ppos().x, g.ppos().y);
        let mut pool = Vec::new();
        for k in EventKind::ALL {
            let n = match k {
                EventKind::StreetRace | EventKind::Party => if g.night() { 3 } else { 0 },
                EventKind::Hunters => if g.stars() >= 3 || g.profile.rep[2] < -30 { 4 } else { 0 },
                EventKind::TurfWar => if matches!(d, District::Slums | District::Industrial | District::Docks) { 4 } else { 2 },
                EventKind::Fire => if matches!(d, District::Downtown | District::Industrial) { 3 } else { 1 },
                _ => 2,
            };
            for _ in 0..n { pool.push(k); }
        }
        pool[g.rng.below(pool.len())]
    }

    pub fn start(&mut self, g: &mut Game, kind: EventKind, at: Vec2) -> bool {
        let heavy = self.active.iter().any(|e| e.kind.cost().1);
        if !allowed(kind, g.actors.len(), g.particles.len(), g.fires.len(), heavy) || self.active.len() >= 2 { return false; }
        let crowd = |g: &mut Game, k: Kind, n: usize, spread: f32, hostile_to_player: bool| {
            for _ in 0..n {
                let p = at + vec2(g.rng.range(-spread, spread), g.rng.range(-spread, spread));
                if let Some(id) = g.spawn(k, p) {
                    if let Some(a) = g.actors.iter_mut().find(|a| a.id == id) { a.event = true; if hostile_to_player { a.target = Some(PLAYER); a.think = 5.0; } }
                }
            }
        };
        let car = |g: &mut Game, k: CarKind, p: Vec2| { let mut c = Car::new(k, p, 0.6); c.event = true; g.cars.push(c); };
        let mut seconds = 75.0;
        match kind {
            EventKind::TurfWar => { crowd(g, Kind::RedFang, 5, 90.0, false); crowd(g, Kind::BlueTide, 5, 90.0, false);
                car(g, CarKind::Sedan, at + vec2(60.0, 0.0)); g.ignite(at, 10.0); }
            EventKind::ArmoredVan => { car(g, CarKind::Van, at); crowd(g, Kind::Guard, 4, 70.0, false); seconds = 100.0; }
            EventKind::Riot => { crowd(g, Kind::Rioter, 7, 100.0, false); crowd(g, Kind::Police, 3, 160.0, false);
                for i in 0..3 { g.ignite(at + vec2(i as f32 * 40.0 - 40.0, 30.0), 12.0); } }
            EventKind::Maniac => crowd(g, Kind::Maniac, 1, 20.0, false),
            EventKind::StreetRace => { car(g, CarKind::Sports, at); crowd(g, Kind::Civilian, 3, 70.0, false); seconds = 90.0; }
            EventKind::FoodTruck => {
                car(g, CarKind::Truck, at);
                for _ in 0..10 {
                    let p = at + vec2(g.rng.range(-80.0, 80.0), g.rng.range(-80.0, 80.0));
                    let item = [Item::Burger, Item::Burger, Item::EnergyDrink, Item::Protein][g.rng.below(4)];
                    g.drops.push(Drop { pos: p, loot: Loot::Item(item, 1), life: 60.0 });
                }
                crowd(g, Kind::Civilian, 5, 110.0, false);
            }
            EventKind::AirDrop => {
                let pool: Vec<usize> = (0..WEAPONS.len()).filter(|i| WEAPONS[*i].rarity >= Rarity::Epic).collect::<Vec<_>>();
                let w = pool[g.rng.below(pool.len())];
                g.drops.push(Drop { pos: at, loot: Loot::Weapon(w), life: 90.0 });
                crowd(g, Kind::RedFang, 3, 140.0, false); crowd(g, Kind::Police, 3, 140.0, false);
            }
            EventKind::Fire => {
                for i in 0..10 { let p = at + vec2((i % 5) as f32 * 30.0 - 60.0, (i / 5) as f32 * 30.0); g.ignite(p, 14.0); }
                g.world.props.push(crate::world::Prop::new(PropKind::GasTank, at.x + 30.0, at.y));
            }
            EventKind::Hunters => { crowd(g, Kind::Hunter, 4, 90.0, true); seconds = 60.0; }
            EventKind::Party => {
                crowd(g, Kind::Civilian, 8, 80.0, false);
                g.drops.push(Drop { pos: at, loot: Loot::Item(Item::Valuables, 1), life: 70.0 });
                g.drops.push(Drop { pos: at + vec2(30.0, 0.0), loot: Loot::Item(Item::EnergyDrink, 2), life: 70.0 });
            }
        }
        g.say(kind.banner());
        g.sounds.push(Sfx::Siren);
        self.active.push(Active { kind, pos: at, left: seconds, checkpoint: 0, joined: false });
        true
    }

    pub fn update(&mut self, g: &mut Game, dt: f32) {
        self.timer -= dt;
        if self.timer <= 0.0 {
            let kind = Events::pick(g);
            let range = if kind == EventKind::Hunters { (320.0, 420.0) } else { (380.0, 700.0) };
            let started = g.random_point(range.0, range.1).map_or(false, |p| self.start(g, kind, p));
            self.timer = if started { g.rng.range(55.0, 100.0) } else { 10.0 };
        }
        let p = g.ppos();
        let mut finished = Vec::new();
        for (i, e) in self.active.iter_mut().enumerate() {
            e.left -= dt;
            if e.pos.distance(p) < 160.0 { e.joined = true; }
            // Street race: drive through three checkpoints.
            if e.kind == EventKind::StreetRace && g.driving.is_some() && e.pos.distance(p) < 60.0 {
                e.checkpoint += 1;
                if e.checkpoint >= 4 { finished.push((i, true)); continue; }
                if let Some(n) = g.random_point(450.0, 700.0) { e.pos = n; g.say(format!("Checkpoint {}/4", e.checkpoint)); }
            }
            if e.left <= 0.0 { finished.push((i, false)); }
        }
        for (i, won) in finished.into_iter().rev() {
            let e = self.active.remove(i);
            if won {
                g.profile.cash += 400;
                g.train(crate::model::DRV, 30.0);
                g.say("Race won! +$400");
            } else if e.joined && e.kind != EventKind::StreetRace {
                let reward = 40 + g.rng.below(80) as u32;
                g.profile.cash += reward;
                g.profile.rep[2] += 2;
                g.say(format!("Event over. Reward +${reward}"));
            }
            // Release survivors back to the ambient population so they can be recycled.
            if self.active.is_empty() { for a in &mut g.actors { if !a.job_target { a.event = false; } } }
            if g.driving.is_none() { g.cars.retain(|c| !(c.event && c.pos.distance(p) > 700.0)); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budget_blocks_stacked_heavy_events() {
        assert!(allowed(EventKind::TurfWar, 20, 0, 0, false));
        assert!(!allowed(EventKind::Riot, 20, 0, 0, true));
        assert!(!allowed(EventKind::TurfWar, MAX_ACTORS - 5, 0, 0, false));
        assert!(!allowed(EventKind::Fire, 1, 0, MAX_FIRES, false));
    }
}
