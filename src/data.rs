//! Static game database: weapons, items, recipes, shops and cosmetics.

#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Rarity { Junk, Common, Uncommon, Rare, Epic, Legendary }

impl Rarity {
    pub fn name(self) -> &'static str {
        ["Junk", "Common", "Uncommon", "Rare", "Epic", "Legendary"][self as usize]
    }
    pub fn color(self) -> u32 {
        [0x9a9a9a, 0xe8e8e8, 0x6ddc6d, 0x55a8ff, 0xc27bff, 0xffb02e][self as usize]
    }
    /// Loot drop weight.
    pub fn weight(self) -> f32 {
        [30.0, 40.0, 18.0, 8.0, 3.0, 1.0][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Class { Melee, Gun, Thrown, Launcher, Flame }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Effect { None, Stun, Fire, Explode, Smoke, Flash, Emp, Remote }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source { Street, Trash, Hardware, Sports, Store, Gunshop, BlackMarket, Police, Gang, Military, Craft }

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Source::Street => "Found on streets and in wreckage",
            Source::Trash => "Trash bins and dumpsters",
            Source::Hardware => "Hardware store",
            Source::Sports => "Sports shop",
            Source::Store => "Corner store",
            Source::Gunshop => "Back-alley gun shop",
            Source::BlackMarket => "Black market",
            Source::Police => "Police drops",
            Source::Gang => "Gang drops",
            Source::Military => "Air drops, armored vans, military",
            Source::Craft => "Crafting",
        }
    }
}

pub struct Weapon {
    pub name: &'static str,
    pub rarity: Rarity,
    pub class: Class,
    pub effect: Effect,
    pub damage: f32,
    pub range: f32,
    pub cooldown: f32,
    pub mag: u16,
    pub pellets: u8,
    pub spread: f32,
    pub weight: f32,
    pub source: Source,
}

macro_rules! w {
    ($n:expr,$r:ident,$c:ident,$e:ident,$d:expr,$rg:expr,$cd:expr,$m:expr,$p:expr,$s:expr,$wt:expr,$src:ident) => {
        Weapon { name: $n, rarity: Rarity::$r, class: Class::$c, effect: Effect::$e, damage: $d as f32, range: $rg as f32,
                 cooldown: $cd, mag: $m, pellets: $p, spread: $s, weight: $wt, source: Source::$src }
    };
}

pub const WEAPONS: &[Weapon] = &[
    w!("Fists", Common, Melee, None, 9, 34, 0.32, 0, 1, 0.0, 0.0, Street),
    w!("Brass Knuckles", Uncommon, Melee, None, 15, 34, 0.30, 0, 1, 0.0, 0.5, BlackMarket),
    w!("Spiked Knuckles", Rare, Melee, None, 21, 34, 0.32, 0, 1, 0.0, 0.7, Gang),
    w!("Wooden Bat", Common, Melee, None, 20, 52, 0.55, 0, 1, 0.0, 2.0, Sports),
    w!("Nail Bat", Uncommon, Melee, None, 29, 52, 0.58, 0, 1, 0.0, 2.3, Craft),
    w!("Cricket Bat", Common, Melee, None, 19, 50, 0.55, 0, 1, 0.0, 2.0, Sports),
    w!("Steel Pipe", Junk, Melee, None, 18, 48, 0.55, 0, 1, 0.0, 3.0, Trash),
    w!("Giant Wrench", Common, Melee, None, 25, 46, 0.70, 0, 1, 0.0, 4.0, Hardware),
    w!("Crowbar", Common, Melee, None, 22, 48, 0.58, 0, 1, 0.0, 3.0, Hardware),
    w!("Sledgehammer", Uncommon, Melee, None, 48, 56, 1.10, 0, 1, 0.0, 8.0, Hardware),
    w!("Pocket Knife", Common, Melee, None, 16, 32, 0.28, 0, 1, 0.0, 0.3, Trash),
    w!("Kitchen Knife", Common, Melee, None, 19, 34, 0.32, 0, 1, 0.0, 0.4, Store),
    w!("Machete", Uncommon, Melee, None, 30, 48, 0.50, 0, 1, 0.0, 1.5, BlackMarket),
    w!("Sapata Cleaver", Uncommon, Melee, None, 27, 38, 0.45, 0, 1, 0.0, 1.2, Store),
    w!("Katana", Epic, Melee, None, 52, 62, 0.45, 0, 1, 0.0, 2.0, BlackMarket),
    w!("Longsword", Rare, Melee, None, 44, 64, 0.65, 0, 1, 0.0, 4.0, BlackMarket),
    w!("Twin Daggers", Rare, Melee, None, 24, 36, 0.18, 0, 1, 0.0, 1.0, Gang),
    w!("Stun Baton", Rare, Melee, Stun, 18, 46, 0.55, 0, 1, 0.0, 1.5, Police),
    w!("Fire Axe", Uncommon, Melee, None, 42, 54, 0.90, 0, 1, 0.0, 5.0, Street),
    w!("Wood Axe", Common, Melee, None, 34, 50, 0.80, 0, 1, 0.0, 4.0, Hardware),
    w!("Twin Axe", Epic, Melee, None, 62, 58, 0.95, 0, 1, 0.0, 9.0, Craft),
    w!("Broom", Junk, Melee, None, 10, 58, 0.45, 0, 1, 0.0, 1.0, Street),
    w!("Folding Chair", Junk, Melee, None, 22, 44, 0.70, 0, 1, 0.0, 4.0, Street),
    w!("Road Sign", Junk, Melee, None, 30, 66, 0.90, 0, 1, 0.0, 6.0, Street),
    w!("Traffic Cone", Junk, Melee, None, 8, 42, 0.40, 0, 1, 0.0, 1.0, Street),
    w!("Extinguisher", Junk, Melee, Smoke, 24, 40, 0.80, 0, 1, 0.0, 6.0, Street),
    w!("9mm Pistol", Common, Gun, None, 22, 360, 0.32, 15, 1, 0.05, 1.2, Police),
    w!("Revolver", Uncommon, Gun, None, 40, 380, 0.60, 6, 1, 0.03, 1.5, Gunshop),
    w!("Silenced Pistol", Rare, Gun, None, 26, 340, 0.34, 12, 1, 0.04, 1.3, Gunshop),
    w!("Dual Pistols", Rare, Gun, None, 21, 340, 0.16, 30, 1, 0.12, 2.4, BlackMarket),
    w!("Desert Eagle", Epic, Gun, None, 62, 420, 0.55, 7, 1, 0.04, 2.0, Gang),
    w!("Double Barrel", Uncommon, Gun, None, 15, 220, 0.45, 2, 8, 0.30, 4.0, Gunshop),
    w!("Pump Shotgun", Rare, Gun, None, 16, 260, 0.85, 6, 7, 0.22, 4.5, Gunshop),
    w!("Auto Shotgun", Epic, Gun, None, 14, 250, 0.32, 10, 7, 0.26, 5.0, Military),
    w!("SMG", Rare, Gun, None, 15, 320, 0.09, 30, 1, 0.14, 3.0, Military),
    w!("Folding Machine Pistol", Rare, Gun, None, 12, 280, 0.07, 25, 1, 0.20, 2.2, Gang),
    w!("Assault Rifle", Epic, Gun, None, 27, 480, 0.12, 30, 1, 0.07, 4.5, Military),
    w!("Carbine", Epic, Gun, None, 32, 500, 0.18, 24, 1, 0.04, 4.0, Military),
    w!("Light Machine Gun", Legendary, Gun, None, 26, 460, 0.08, 100, 1, 0.12, 10.0, Military),
    w!("Sniper Rifle", Legendary, Gun, None, 130, 800, 1.30, 5, 1, 0.005, 6.0, Military),
    w!("Flare Gun", Rare, Launcher, Fire, 18, 340, 1.00, 1, 1, 0.02, 1.0, Gunshop),
    w!("Rock", Junk, Thrown, None, 14, 220, 0.50, 0, 1, 0.0, 0.5, Trash),
    w!("Glass Bottle", Junk, Thrown, None, 16, 220, 0.50, 0, 1, 0.0, 0.5, Trash),
    w!("Spray and Lighter", Common, Flame, Fire, 5, 90, 0.07, 60, 1, 0.35, 0.8, Store),
    w!("Molotov", Uncommon, Thrown, Fire, 24, 240, 0.80, 0, 1, 0.0, 0.8, Craft),
    w!("Frag Grenade", Rare, Thrown, Explode, 90, 260, 0.90, 0, 1, 0.0, 0.6, BlackMarket),
    w!("Flashbang", Uncommon, Thrown, Flash, 2, 260, 0.90, 0, 1, 0.0, 0.5, Police),
    w!("Smoke Grenade", Uncommon, Thrown, Smoke, 0, 260, 0.90, 0, 1, 0.0, 0.5, Police),
    w!("EMP Grenade", Epic, Thrown, Emp, 5, 260, 0.90, 0, 1, 0.0, 0.6, BlackMarket),
    w!("Remote C4", Epic, Thrown, Remote, 160, 130, 0.60, 0, 1, 0.0, 1.0, BlackMarket),
    w!("Flamethrower", Epic, Flame, Fire, 8, 160, 0.05, 150, 1, 0.28, 11.0, Craft),
    w!("Steel Cutter", Rare, Melee, None, 14, 42, 0.10, 0, 1, 0.0, 7.0, Hardware),
    w!("Nail Gun", Uncommon, Gun, None, 13, 200, 0.14, 40, 1, 0.10, 3.0, Hardware),
    w!("RPG Launcher", Legendary, Launcher, Explode, 160, 560, 1.60, 1, 1, 0.01, 12.0, Military),
    w!("Hand Cannon", Legendary, Launcher, Explode, 100, 420, 1.10, 3, 1, 0.04, 9.0, Military),
    w!("Junk Cannon", Legendary, Launcher, Explode, 70, 380, 0.60, 12, 1, 0.10, 10.0, Craft),
];

pub fn weapon_id(name: &str) -> usize {
    WEAPONS.iter().position(|w| w.name == name).unwrap_or(0)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item { Scrap, Cloth, Nails, Bottle, Fuel, Medkit, Painkillers, Burger, Protein, EnergyDrink, Book, Valuables, Ammo, Scope, ExtMag }

pub const ITEMS: [(Item, &str, f32, u32); 15] = [
    (Item::Scrap, "Scrap Metal", 0.5, 4), (Item::Cloth, "Cloth", 0.1, 2), (Item::Nails, "Nails", 0.1, 3),
    (Item::Bottle, "Empty Bottle", 0.3, 1), (Item::Fuel, "Fuel", 1.0, 12), (Item::Medkit, "Medkit", 1.0, 60),
    (Item::Painkillers, "Painkillers", 0.1, 25), (Item::Burger, "Burger", 0.3, 10), (Item::Protein, "Protein Shake", 0.4, 30),
    (Item::EnergyDrink, "Energy Drink", 0.3, 15), (Item::Book, "Book", 0.6, 40), (Item::Valuables, "Valuables", 0.5, 90),
    (Item::Ammo, "Ammo Pack", 0.6, 35), (Item::Scope, "Weapon Scope", 0.2, 120), (Item::ExtMag, "Extended Mag", 0.2, 90),
];

pub struct Recipe { pub out: &'static str, pub intelligence: u32, pub needs: &'static [(Item, u16)], pub base: Option<&'static str> }

pub const RECIPES: &[Recipe] = &[
    Recipe { out: "Nail Bat", intelligence: 1, needs: &[(Item::Nails, 3)], base: Some("Wooden Bat") },
    Recipe { out: "Molotov", intelligence: 1, needs: &[(Item::Bottle, 1), (Item::Fuel, 1), (Item::Cloth, 1)], base: None },
    Recipe { out: "Twin Axe", intelligence: 4, needs: &[(Item::Scrap, 6), (Item::Cloth, 2)], base: Some("Fire Axe") },
    Recipe { out: "Nail Gun", intelligence: 4, needs: &[(Item::Scrap, 5), (Item::Nails, 6)], base: None },
    Recipe { out: "Flamethrower", intelligence: 7, needs: &[(Item::Scrap, 8), (Item::Fuel, 3)], base: None },
    Recipe { out: "Junk Cannon", intelligence: 10, needs: &[(Item::Scrap, 20), (Item::Fuel, 4), (Item::Nails, 10)], base: None },
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shop { Corner, Hardware, Sports, Gun, Black }

impl Shop {
    pub fn name(self) -> &'static str {
        ["Corner Store", "Hardware Store", "Sports Shop", "Gun Shop", "Black Market"][self as usize]
    }
    pub fn source(self) -> Source {
        [Source::Store, Source::Hardware, Source::Sports, Source::Gunshop, Source::BlackMarket][self as usize]
    }
    pub fn items(self) -> &'static [Item] {
        match self {
            Shop::Corner => &[Item::Burger, Item::EnergyDrink, Item::Painkillers, Item::Bottle, Item::Book],
            Shop::Hardware => &[Item::Nails, Item::Scrap, Item::Fuel, Item::Cloth],
            Shop::Sports => &[Item::Protein, Item::Medkit, Item::EnergyDrink],
            Shop::Gun | Shop::Black => &[Item::Ammo, Item::Medkit, Item::Scope, Item::ExtMag],
        }
    }
    pub fn legal(self) -> bool { !matches!(self, Shop::Black | Shop::Gun) }
}

pub fn rarity_price(r: Rarity) -> u32 { [10, 45, 130, 320, 800, 2000][r as usize] }

/// Cosmetic slots. Each slot is one visual layer on the character.
pub const SLOTS: [(&str, &str, &[&str]); 17] = [
    ("BODY", "Build", &["Slim", "Average", "Broad"]),
    ("BODY", "Skin", &["Tone"]),
    ("HAIR", "Hair", &["Short", "Skinhead", "Mullet", "Wolf Cut", "Rocker", "Braids", "Bald"]),
    ("FACE", "Expression", &["Normal", "Angry", "Smirk", "Hurt"]),
    ("FACE", "Beard", &["None", "Stubble", "Goatee", "Full Beard"]),
    ("FACE", "Marks", &["None", "Scar", "Face Tattoo", "Neck Tattoo", "Arm Tattoo"]),
    ("HEAD", "Hat", &["None", "Cap", "Beanie", "Moto Helmet", "Police Cap", "Army Helmet", "Ear Muffs", "Headphones"]),
    ("HEAD", "Eyes", &["None", "Sunglasses", "Glasses"]),
    ("HEAD", "Mask", &["None", "Medical Mask", "Bandana", "Gas Mask", "Hockey Mask", "Clown Mask"]),
    ("TORSO", "Top", &["T-Shirt", "Tank Top", "Hoodie", "Leather Jacket", "Dress Shirt"]),
    ("TORSO", "Armor", &["None", "Kevlar Vest", "SWAT Armor", "Cape"]),
    ("ARMS", "Gloves", &["None", "Leather Gloves", "Hand Wraps", "Steel Bracers"]),
    ("ARMS", "Jewelry", &["None", "Watch", "Bracelet", "Ring"]),
    ("LEGS", "Pants", &["Jeans", "Cargo", "Sweatpants", "Shorts"]),
    ("LEGS", "Knees", &["None", "Knee Pads"]),
    ("LEGS", "Shoes", &["Sneakers", "Boots", "Combat Boots"]),
    ("GEAR", "Backpack", &["Auto", "None"]),
];
pub const S_BUILD: usize = 0;
pub const S_SKIN: usize = 1;
pub const S_HAIR: usize = 2;
pub const S_FACE: usize = 3;
pub const S_BEARD: usize = 4;
pub const S_MARKS: usize = 5;
pub const S_HAT: usize = 6;
pub const S_EYES: usize = 7;
pub const S_MASK: usize = 8;
pub const S_TOP: usize = 9;
pub const S_ARMOR: usize = 10;
pub const S_GLOVES: usize = 11;
pub const S_JEWEL: usize = 12;
pub const S_PANTS: usize = 13;
pub const S_KNEES: usize = 14;
pub const S_SHOES: usize = 15;
pub const S_PACK: usize = 16;

pub const SWATCHES: [u32; 14] = [0xf2f2f2, 0x1c1c22, 0x6b4226, 0xb83232, 0xe8842c, 0xd9bd3c, 0x5a8f3c,
    0x3c8fc0, 0x2f4f7a, 0x6a3f8f, 0xc45a9e, 0xb07a55, 0xe3c29f, 0x6e6e74];
pub const SKINS: [u32; 6] = [0xf6d3b0, 0xe8b88a, 0xd09866, 0xb0744a, 0x8a5434, 0x5e3824];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recipes_and_names_are_valid() {
        for r in RECIPES {
            assert!(WEAPONS.iter().any(|w| w.name == r.out), "{}", r.out);
            if let Some(b) = r.base { assert!(WEAPONS.iter().any(|w| w.name == b), "{b}"); }
        }
        for (i, (item, ..)) in ITEMS.iter().enumerate() { assert_eq!(*item as usize, i); }
    }
}
