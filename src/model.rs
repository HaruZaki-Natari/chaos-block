//! Character look, stats, inventory and the persistent player profile.
use crate::data::*;

#[derive(Clone, PartialEq, Debug)]
pub struct Look { pub opt: [u8; 17], pub col: [u8; 17] }

impl Default for Look {
    fn default() -> Self {
        let mut l = Look { opt: [0; 17], col: [0; 17] };
        l.opt[S_BUILD] = 1;
        l.col[S_SKIN] = 1;
        l.col[S_HAIR] = 2;
        l.col[S_TOP] = 13;
        l.col[S_PANTS] = 8;
        l.col[S_SHOES] = 1;
        l.col[S_HAT] = 8;
        l.col[S_ARMOR] = 1;
        l
    }
}

impl Look {
    pub fn random(mut rnd: impl FnMut(usize) -> usize) -> Look {
        let mut l = Look::default();
        for i in 0..SLOTS.len() {
            let n = SLOTS[i].2.len();
            // Accessory slots stay empty most of the time.
            let accessory = matches!(i, S_HAT | S_EYES | S_MASK | S_ARMOR | S_MARKS | S_GLOVES | S_JEWEL | S_KNEES);
            l.opt[i] = if accessory && rnd(4) != 0 { 0 } else { rnd(n) as u8 };
            l.col[i] = rnd(SWATCHES.len()) as u8;
        }
        l.col[S_SKIN] = rnd(SKINS.len()) as u8;
        l.opt[S_PACK] = 1;
        l
    }
    /// How this outfit changes NPC reactions: (charisma, stealth).
    pub fn impact(&self) -> (i32, i32) {
        let (mut cha, mut ste) = (0, 0);
        match self.opt[S_MASK] { 0 => {} 1 => ste += 1, 2 => { ste += 2; cha -= 1 } _ => { ste += 1; cha -= 3 } }
        if self.opt[S_TOP] == 4 { cha += 2 }
        if self.opt[S_TOP] == 2 { ste += 1 }
        if self.opt[S_ARMOR] == 2 { cha -= 2; ste -= 2 }
        if self.opt[S_JEWEL] != 0 { cha += 1 }
        if self.opt[S_MARKS] != 0 { cha -= 1 }
        if self.col[S_TOP] == 1 && self.col[S_PANTS] == 1 { ste += 2 }
        (cha, ste)
    }
}

pub const STAT_NAMES: [&str; 9] = ["Strength", "Agility", "Endurance", "Intelligence", "Charisma", "Luck", "Combat", "Stealth", "Driving"];
pub const STR: usize = 0;
pub const AGI: usize = 1;
pub const END: usize = 2;
pub const INT: usize = 3;
pub const CHA: usize = 4;
pub const LCK: usize = 5;
pub const CMB: usize = 6;
pub const STL: usize = 7;
pub const DRV: usize = 8;

pub const PERKS: [(&str, &str); 8] = [
    ("Iron Skin", "Take 15% less damage"), ("Heavy Hitter", "+20% melee damage"), ("Deadeye", "Tighter gun spread"),
    ("Pack Mule", "+20 carry weight"), ("Silver Tongue", "Better shop prices"), ("Scavenger", "Double trash loot"),
    ("Road King", "Vehicles take less damage"), ("Second Wind", "Faster stamina recovery"),
];

/// Stats have no cap: each level simply costs more experience than the last.
pub fn xp_for(level: u32) -> f32 { 8.0 * (level as f32).powf(1.35) }

#[derive(Clone, Debug, PartialEq)]
pub struct Stats { pub level: [u32; 9], pub xp: [f32; 9] }

impl Default for Stats {
    fn default() -> Self { Stats { level: [1; 9], xp: [0.0; 9] } }
}

impl Stats {
    /// Adds experience and returns how many levels were gained.
    pub fn train(&mut self, s: usize, amount: f32) -> u32 {
        self.xp[s] += amount;
        let mut gained = 0;
        while self.xp[s] >= xp_for(self.level[s]) {
            self.xp[s] -= xp_for(self.level[s]);
            self.level[s] = self.level[s].saturating_add(1);
            gained += 1;
        }
        gained
    }
    /// Bonus with diminishing returns, unbounded.
    pub fn bonus(&self, s: usize) -> f32 { ((self.level[s] - 1) as f32).sqrt() }
}

/// One weapon in the inventory. `mods`: bit 0 = scope, bit 1 = extended magazine.
#[derive(Clone, Debug, PartialEq)]
pub struct Slot { pub weapon: usize, pub mag: u16, pub count: u16, pub mods: u8 }

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub name: String,
    pub look: Look,
    pub stats: Stats,
    pub skill_points: u32,
    pub perks: u32,
    pub cash: u32,
    pub ammo: u32,
    pub items: [u16; 15],
    pub weapons: Vec<Slot>,
    pub equipped: usize,
    pub rep: [i32; 3], // Red Fangs, Blue Tide, Civilians
    pub hp: f32,
    pub heat: f32,
    pub pos: (f32, f32),
    pub clock: f32,
    pub achievements: u32,
    pub jobs_done: u32,
    pub tutorial: u32,
    pub visited: u32,
}

impl Default for Profile {
    fn default() -> Self {
        let mut items = [0u16; 15];
        items[Item::Medkit as usize] = 2;
        items[Item::Burger as usize] = 1;
        Profile {
            name: "PLAYER_01".into(), look: Look::default(), stats: Stats::default(), skill_points: 0, perks: 0,
            cash: 150, ammo: 60, items,
            weapons: vec![Slot { weapon: 0, mag: 0, count: 1, mods: 0 }, Slot { weapon: weapon_id("Wooden Bat"), mag: 0, count: 1, mods: 0 },
                          Slot { weapon: weapon_id("9mm Pistol"), mag: 15, count: 1, mods: 0 }],
            equipped: 0, rep: [0; 3], hp: 100.0, heat: 0.0, pos: (0.0, 0.0), clock: 9.0, achievements: 0, jobs_done: 0,
            tutorial: 0, visited: 0,
        }
    }
}

impl Profile {
    pub fn has_perk(&self, p: usize) -> bool { self.perks & (1 << p) != 0 }
    pub fn max_hp(&self) -> f32 { 100.0 + 12.0 * self.stats.bonus(END) }
    pub fn capacity(&self) -> f32 { 35.0 + 6.0 * self.stats.bonus(STR) + if self.has_perk(3) { 20.0 } else { 0.0 } }
    pub fn weight(&self) -> f32 {
        let w: f32 = self.weapons.iter().map(|s| WEAPONS[s.weapon].weight * s.count as f32).sum();
        w + ITEMS.iter().map(|(i, _, wt, _)| self.items[*i as usize] as f32 * wt).sum::<f32>()
    }
    pub fn level(&self) -> u32 { 1 + self.stats.level.iter().map(|l| l - 1).sum::<u32>() / 3 }
    /// Adds a weapon if it can be carried. Returns false when too heavy.
    pub fn give_weapon(&mut self, id: usize) -> bool {
        if self.weight() + WEAPONS[id].weight > self.capacity() { return false; }
        if let Some(s) = self.weapons.iter_mut().find(|s| s.weapon == id) {
            if WEAPONS[id].class == Class::Thrown { s.count = s.count.saturating_add(1); } else { self.ammo += WEAPONS[id].mag as u32; }
        } else {
            self.weapons.push(Slot { weapon: id, mag: WEAPONS[id].mag, count: 1, mods: 0 });
        }
        true
    }

    pub fn serialize(&self) -> String {
        let join = |v: &mut dyn Iterator<Item = String>| v.collect::<Vec<_>>().join(",");
        let mut s = String::from("chaos-block-save=2\n");
        let mut put = |k: &str, v: String| { s.push_str(k); s.push('='); s.push_str(&v); s.push('\n'); };
        put("name", self.name.clone());
        put("opt", join(&mut self.look.opt.iter().map(|x| x.to_string())));
        put("col", join(&mut self.look.col.iter().map(|x| x.to_string())));
        put("lvl", join(&mut self.stats.level.iter().map(|x| x.to_string())));
        put("xp", join(&mut self.stats.xp.iter().map(|x| x.to_string())));
        put("items", join(&mut self.items.iter().map(|x| x.to_string())));
        put("weapons", join(&mut self.weapons.iter().map(|w| format!("{}:{}:{}:{}", w.weapon, w.mag, w.count, w.mods))));
        put("rep", join(&mut self.rep.iter().map(|x| x.to_string())));
        put("num", format!("{},{},{},{},{},{},{},{},{},{},{},{}", self.skill_points, self.perks, self.cash, self.ammo,
            self.equipped, self.hp, self.heat, self.pos.0, self.pos.1, self.clock, self.achievements, self.jobs_done));
        put("tut", self.tutorial.to_string());
        put("vis", self.visited.to_string());
        s
    }

    pub fn parse(text: &str) -> Option<Profile> {
        let mut lines = text.lines();
        // Saves carry a version number; accept every version up to the current one.
        let ver: u32 = lines.next()?.strip_prefix("chaos-block-save=")?.parse().ok()?;
        if ver > 2 { return None; }
        let mut p = Profile::default();
        fn fill<T: std::str::FromStr + Copy>(dst: &mut [T], v: &str) {
            for (d, s) in dst.iter_mut().zip(v.split(',')) { if let Ok(x) = s.parse() { *d = x; } }
        }
        for line in lines {
            let (k, v) = line.split_once('=')?;
            match k {
                "name" => p.name = v.chars().take(16).collect(),
                "opt" => fill(&mut p.look.opt, v),
                "col" => fill(&mut p.look.col, v),
                "lvl" => fill(&mut p.stats.level, v),
                "xp" => fill(&mut p.stats.xp, v),
                "items" => fill(&mut p.items, v),
                "rep" => fill(&mut p.rep, v),
                "tut" => p.tutorial = v.parse().unwrap_or(0),
                "vis" => p.visited = v.parse().unwrap_or(0),
                "weapons" => {
                    p.weapons = v.split(',').filter_map(|w| {
                        let mut it = w.split(':');
                        let weapon: usize = it.next()?.parse().ok()?;
                        if weapon >= WEAPONS.len() { return None; }
                        let mag: u16 = it.next()?.parse().ok()?;
                        let count: u16 = it.next()?.parse().ok()?;
                        let mods: u8 = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
                        Some(Slot { weapon, mag, count, mods })
                    }).collect();
                }
                "num" => {
                    // Missing trailing fields keep their current values so future saves stay loadable.
                    let cur = [p.skill_points as f64, p.perks as f64, p.cash as f64, p.ammo as f64, p.equipped as f64,
                        p.hp as f64, p.heat as f64, p.pos.0 as f64, p.pos.1 as f64, p.clock as f64,
                        p.achievements as f64, p.jobs_done as f64];
                    let f: Vec<&str> = v.split(',').collect();
                    let get = |i: usize| f.get(i).and_then(|s| s.parse::<f64>().ok()).unwrap_or(cur[i]);
                    p.skill_points = get(0) as u32; p.perks = get(1) as u32; p.cash = get(2) as u32; p.ammo = get(3) as u32;
                    p.equipped = get(4) as usize; p.hp = get(5) as f32; p.heat = get(6) as f32; p.pos = (get(7) as f32, get(8) as f32);
                    p.clock = get(9) as f32; p.achievements = get(10) as u32; p.jobs_done = get(11) as u32;
                }
                _ => {}
            }
        }
        for i in 0..17 {
            p.look.opt[i] = p.look.opt[i].min(SLOTS[i].2.len() as u8 - 1);
            p.look.col[i] = p.look.col[i].min(if i == S_SKIN { 5 } else { 13 });
        }
        for l in &mut p.stats.level { *l = (*l).max(1); }
        if p.weapons.is_empty() { p.weapons.push(Slot { weapon: 0, mag: 0, count: 1, mods: 0 }); }
        p.equipped = p.equipped.min(p.weapons.len() - 1);
        Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn save_round_trip() {
        let mut p = Profile::default();
        p.stats.train(STR, 500.0);
        p.cash = 999;
        p.pos = (12.5, 40.0);
        assert_eq!(Profile::parse(&p.serialize()), Some(p));
    }
    #[test]
    fn bad_saves_are_rejected_or_clamped() {
        assert!(Profile::parse("nonsense").is_none());
        let p = Profile::parse("chaos-block-save=1\nopt=200,200\nweapons=9999:0:1").unwrap();
        assert_eq!(p.look.opt[0], 2);
        assert_eq!(p.weapons.len(), 1);
    }
    #[test]
    fn future_saves_and_partial_numbers_are_handled() {
        assert!(Profile::parse("chaos-block-save=99").is_none());
        let p = Profile::parse("chaos-block-save=2\nnum=5,6,7").unwrap();
        assert_eq!((p.skill_points, p.perks, p.cash), (5, 6, 7));
        assert_eq!(p.clock, 9.0);
    }
    #[test]
    fn stats_have_no_cap() {
        let mut s = Stats::default();
        s.train(STR, 1.0e6);
        assert!(s.level[STR] > 100);
    }
}
