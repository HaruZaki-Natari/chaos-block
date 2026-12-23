//! City generation and the destructible tile grid.
use crate::data::Shop;

pub const TILE: f32 = 32.0;
pub const W: usize = 150;
pub const H: usize = 150;
const CELL: usize = 50;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile { Grass, Road, Sidewalk, Floor, TileFloor, Concrete, Sand, Water, Wall, Window, Door, Fence, Rubble, Tree }

impl Tile {
    pub fn solid(self) -> bool { matches!(self, Tile::Water | Tile::Wall | Tile::Window | Tile::Door | Tile::Fence | Tile::Tree) }
    pub fn max_hp(self) -> f32 {
        match self { Tile::Wall => 140.0, Tile::Window => 8.0, Tile::Door => 40.0, Tile::Fence => 35.0, Tile::Tree => 80.0, _ => 0.0 }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum District { Wilds, Park, Military, Rich, Downtown, Suburbs, Industrial, Slums, Docks }

impl District {
    pub fn name(self) -> &'static str {
        ["The Wilds", "Central Park", "Military Red Zone", "Luxury Heights", "Downtown", "Suburbs", "Industrial Wastes", "The Slums", "Shipping Docks"][self as usize]
    }
    pub fn wall_color(self) -> u32 {
        [0x7a5a3a, 0x8a7a5a, 0x5f6b4a, 0xe8d8b8, 0x6c87a8, 0xb86a52, 0x77706a, 0x8b6248, 0x4f7480][self as usize]
    }
    pub fn all() -> [District; 9] {
        use District::*;
        [Wilds, Park, Military, Rich, Downtown, Suburbs, Industrial, Slums, Docks]
    }
}

pub fn district_at(x: f32, y: f32) -> District {
    let cx = ((x / TILE) as usize / CELL).min(2);
    let cy = ((y / TILE) as usize / CELL).min(2);
    District::all()[cy * 3 + cx]
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PropKind {
    Trash, Dumpster, Barrel, GasTank, Crate, Chair, Table, Sign, Cone, Extinguisher, Broom, Hydrant,
    Safe, Register, PunchBag, Treadmill, Weights, Bookshelf, Vending, Workbench,
    Bed, Sofa, Fridge, Stove, Counter, Toilet, Bathtub, Tv, Plant, Shelf,
}

impl PropKind {
    pub fn hp(self) -> f32 {
        use PropKind::*;
        match self { Safe => 220.0, Dumpster | Vending => 120.0, Barrel | GasTank => 20.0, PunchBag | Treadmill | Weights | Workbench => 90.0, Register => 50.0, Bed | Sofa | Fridge | Stove | Counter | Toilet | Bathtub | Shelf => 70.0, _ => 25.0 }
    }
    /// Weapon obtained by picking this prop up.
    pub fn pickup(self) -> Option<&'static str> {
        use PropKind::*;
        match self { Chair => Some("Folding Chair"), Sign => Some("Road Sign"), Cone => Some("Traffic Cone"),
            Extinguisher => Some("Extinguisher"), Broom => Some("Broom"), _ => None }
    }
}

#[derive(Clone, Debug)]
pub struct Prop { pub kind: PropKind, pub x: f32, pub y: f32, pub hp: f32, pub cooldown: f32, pub flash: f32 }

impl Prop {
    pub fn new(kind: PropKind, x: f32, y: f32) -> Prop { Prop { kind, x, y, hp: kind.hp(), cooldown: 0.0, flash: 0.0 } }
}

#[derive(Clone, Debug)]
pub struct Store { pub shop: Shop, pub x: f32, pub y: f32 }

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0
    }
    pub fn below(&mut self, n: usize) -> usize { (self.next() % n.max(1) as u64) as usize }
    pub fn f(&mut self) -> f32 { (self.next() % 10_000) as f32 / 10_000.0 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}

pub struct World {
    pub tiles: Vec<Tile>,
    pub hp: Vec<f32>,
    pub props: Vec<Prop>,
    pub stores: Vec<Store>,
    pub spawn: (f32, f32),
}

impl World {
    pub fn get(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 { Tile::Water } else { self.tiles[y as usize * W + x as usize] }
    }
    pub fn at(&self, x: f32, y: f32) -> Tile { self.get((x / TILE).floor() as i32, (y / TILE).floor() as i32) }
    fn set(&mut self, x: usize, y: usize, t: Tile) {
        if x < W && y < H { self.tiles[y * W + x] = t; self.hp[y * W + x] = t.max_hp(); }
    }
    /// True if a circle of radius r overlaps a solid tile.
    pub fn blocked(&self, x: f32, y: f32, r: f32) -> bool {
        [(-r, -r), (r, -r), (-r, r), (r, r)].iter().any(|(dx, dy)| self.at(x + dx, y + dy).solid())
    }
    /// Damages a tile. Returns the tile that broke, if any. Water and ground never break.
    pub fn damage(&mut self, x: f32, y: f32, amount: f32) -> Option<Tile> {
        let (tx, ty) = ((x / TILE).floor() as i32, (y / TILE).floor() as i32);
        let t = self.get(tx, ty);
        if t.max_hp() <= 0.0 || tx < 0 || ty < 0 || tx >= W as i32 || ty >= H as i32 { return None; }
        let i = ty as usize * W + tx as usize;
        self.hp[i] -= amount;
        if self.hp[i] <= 0.0 { self.tiles[i] = Tile::Rubble; return Some(t); }
        None
    }
    /// Line of sight between two points.
    pub fn sees(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = ((dx * dx + dy * dy).sqrt() / 16.0).ceil().max(1.0) as i32;
        (1..n).all(|i| {
            let t = self.at(a.0 + dx * i as f32 / n as f32, a.1 + dy * i as f32 / n as f32);
            !matches!(t, Tile::Wall | Tile::Door | Tile::Tree)
        })
    }
    fn prop(&mut self, k: PropKind, tx: usize, ty: usize) {
        self.props.push(Prop::new(k, tx as f32 * TILE + TILE / 2.0, ty as f32 * TILE + TILE / 2.0));
    }

    fn building(&mut self, rng: &mut Rng, x: usize, y: usize, w: usize, h: usize) {
        for j in 0..h {
            for i in 0..w {
                let edge = i == 0 || j == 0 || i == w - 1 || j == h - 1;
                let t = if !edge { Tile::Floor } else if (i + j) % 3 == 0 && i % (w - 1) + j % (h - 1) != 0 { Tile::Window } else { Tile::Wall };
                self.set(x + i, y + j, t);
            }
        }
        // Two-tile doorway on the south side so the building is always enterable.
        self.set(x + w / 2, y + h - 1, Tile::Door);
        self.set(x + w / 2 - 1, y + h - 1, Tile::Floor);
        let _ = rng;
    }

    fn furnish(&mut self, rng: &mut Rng, x: usize, y: usize, w: usize, h: usize, kinds: &[PropKind]) {
        for k in kinds {
            let tx = x + 1 + rng.below(w - 2);
            let ty = y + 1 + rng.below(h.saturating_sub(3).max(1));
            self.prop(*k, tx, ty);
        }
    }

    /// A large four-room building: kitchen and bathroom on top, living room and bedroom
    /// below (shops get sales floor, storage and office instead).
    fn house(&mut self, rng: &mut Rng, x: usize, y: usize, w: usize, h: usize, shop: bool) {
        use PropKind::*;
        self.building(rng, x, y, w, h);
        let (mx, my) = (w / 2 + 1, h / 2);
        for i in 1..w - 1 { self.set(x + i, y + my, Tile::Wall); }
        for j in 1..h - 1 { self.set(x + mx, y + j, Tile::Wall); }
        // two-tile doorways in every partition, and a second front door
        for d in 0..2 {
            self.set(x + mx / 2 + d, y + my, Tile::Floor);
            self.set(x + (mx + w) / 2 + d - 1, y + my, Tile::Floor);
            self.set(x + mx, y + my / 2 + d, Tile::Floor);
            self.set(x + mx, y + (my + h) / 2 + d - 1, Tile::Floor);
        }
        self.set(x + mx / 2, y + h - 1, Tile::Door);
        self.set(x + mx / 2 + 1, y + h - 1, Tile::Floor);
        // (left, top, width, height) of the four interiors
        let rooms = [(1, 1, mx - 1, my - 1), (mx + 1, 1, w - mx - 2, my - 1),
                     (1, my + 1, mx - 1, h - my - 2), (mx + 1, my + 1, w - mx - 2, h - my - 2)];
        for (n, (rx, ry, rw, rh)) in rooms.into_iter().enumerate() {
            let tiled = !shop && n < 2;
            if tiled || (shop && n == 0) {
                for j in 0..rh { for i in 0..rw { if self.get((x + rx + i) as i32, (y + ry + j) as i32) == Tile::Floor { self.set(x + rx + i, y + ry + j, Tile::TileFloor); } } }
            }
            let (r, b) = (rw - 1, rh - 1);
            let items: Vec<(PropKind, usize, usize)> = match (shop, n) {
                (false, 0) => vec![(Fridge, 0, 0), (Stove, 1, 0), (Counter, 2, 0), (Table, 2, b / 2 + 1), (Chair, 1, b / 2 + 1), (Chair, 3, b / 2 + 1), (Trash, r, b)],
                (false, 1) => vec![(Toilet, 1, 0), (Bathtub, r, 1), (Shelf, 0, b)],
                (false, 2) => vec![(Sofa, 1, b - 1), (Tv, 1, 0), (Table, 1, b / 2), (Plant, 0, b), (Bookshelf, r, 0)],
                (false, _) => vec![(Bed, r, 1), (Shelf, 0, 0), (Table, r - 2, 0), (Plant, r, b)],
                (true, 0) => vec![(Shelf, 0, 0), (Shelf, 1, 0), (Shelf, 2, 0), (Vending, r, 0), (Counter, 1, b - 1), (Register, 2, b - 1)],
                (true, 1) => vec![(Crate, 0, 0), (Crate, 1, 0), (Crate, r, 0), (Crate, r, 1), (Shelf, r, b)],
                (true, 2) => vec![(Table, 1, 1), (Chair, 2, 1), (Sofa, 1, b), (Tv, r - 1, 0), (Plant, 0, 0)],
                (true, _) => vec![(Table, 1, b - 1), (Chair, 1, b), (Safe, r, b), (Bookshelf, r, 0), (Extinguisher, 0, 0)],
            };
            for (k, i, j) in items { self.prop(k, x + rx + i.min(r), y + ry + j.min(b)); }
        }
    }

    pub fn generate(seed: u64) -> World {
        use PropKind::*;
        let mut rng = Rng(seed | 1);
        let mut w = World { tiles: vec![Tile::Grass; W * H], hp: vec![0.0; W * H], props: Vec::new(), stores: Vec::new(), spawn: (0.0, 0.0) };
        for (di, d) in District::all().iter().enumerate() {
            let (ox, oy) = (di % 3 * CELL, di / 3 * CELL);
            let ground = match d { District::Downtown | District::Industrial | District::Docks => Tile::Concrete, District::Slums => Tile::Sand, _ => Tile::Grass };
            for y in 0..CELL {
                for x in 0..CELL {
                    // Each district has a road on its top and left edge plus one through the middle.
                    let road = |v: usize| v < 4 || (24..28).contains(&v);
                    let walk = |v: usize| v == 4 || v == 23 || v == 28 || v == 49;
                    let t = if road(x) || road(y) { Tile::Road } else if walk(x) || walk(y) { Tile::Sidewalk } else { ground };
                    w.set(ox + x, oy + y, t);
                }
            }
            for (bi, (bx, by)) in [(5usize, 5usize), (29, 5), (5, 29), (29, 29)].iter().enumerate() {
                let (bx, by) = (ox + bx, oy + by);
                let span = if bx - ox == 5 { 18 } else { 20 };
                let spanh = if by - oy == 5 { 18 } else { 20 };
                match d {
                    District::Park | District::Wilds => {
                        let n = if *d == District::Wilds { 55 } else { 26 };
                        for _ in 0..n { let (i, j) = (rng.below(span), rng.below(spanh)); w.set(bx + i, by + j, Tile::Tree); }
                        if *d == District::Park && bi == 1 {
                            for j in 4..12 { for i in 4..14 { w.set(bx + i, by + j, Tile::Water); } }
                        }
                        for _ in 0..3 { let (i, j) = (rng.below(span), rng.below(spanh)); w.prop(Trash, bx + i, by + j); }
                    }
                    District::Rich | District::Suburbs | District::Downtown | District::Slums
                        if bi != 0 && !(*d == District::Downtown && bi == 3) =>
                    {
                        // stop short of the shore so the front doors never open into the sea
                        let tall = (spanh - 2).min(H - 4 - (by + 1));
                        w.house(&mut rng, bx + 1, by + 1, span - 2, tall, *d == District::Downtown);
                        w.prop(Dumpster, bx, by + spanh - 2);
                        w.prop(if rng.below(2) == 0 { Cone } else { Sign }, bx + rng.below(span), by + spanh - 1);
                    }
                    _ => {
                        let (bw, bh) = match d { District::Slums => (6, 6), District::Downtown | District::Industrial => (8, 8), _ => (7, 7) };
                        for (hx, hy) in [(1, 1), (10, 1), (1, 10), (10, 10)] {
                            let (x, y) = (bx + hx, by + hy);
                            if *d == District::Docks && hy == 10 {
                                for _ in 0..7 { let (i, j) = (rng.below(8), rng.below(8)); w.prop(Crate, x + i, y + j); }
                                continue;
                            }
                            w.building(&mut rng, x, y, bw, bh);
                            let kinds: &[PropKind] = match d {
                                District::Industrial => &[Barrel, Barrel, GasTank, Crate, Workbench],
                                District::Slums => &[Chair, Broom, Crate, Table],
                                District::Rich => &[Table, Chair, Bookshelf, Safe],
                                District::Military => &[Crate, Crate, Barrel, Safe],
                                District::Downtown => &[Table, Chair, Extinguisher, Register],
                                _ => &[Table, Chair, Bookshelf, Broom],
                            };
                            w.furnish(&mut rng, x, y, bw, bh, kinds);
                            w.prop(if rng.below(2) == 0 { Trash } else { Dumpster }, x + rng.below(2), y + bh);
                        }
                        for _ in 0..3 { let (i, j) = (rng.below(span), rng.below(2)); w.prop(if rng.below(2) == 0 { Cone } else { Sign }, bx + i, by + 8 + j); }
                        if *d == District::Military {
                            for i in 0..span { if i != span / 2 && i != span / 2 - 1 { w.set(bx + i, by, Tile::Fence); w.set(bx + i, by + spanh - 1, Tile::Fence); } }
                        }
                    }
                }
            }
            for k in 0..8 { w.prop(if k % 3 == 0 { Hydrant } else { Trash }, ox + 4, oy + 8 + k * 5); }
        }
        // Shops, one of each, inside fixed buildings.
        let shops = [(Shop::Corner, 1, 1), (Shop::Hardware, 0, 2), (Shop::Sports, 2, 1), (Shop::Gun, 1, 2), (Shop::Black, 1, 2), (Shop::Corner, 0, 1)];
        for (n, (shop, cx, cy)) in shops.iter().enumerate() {
            let second = if *shop == Shop::Black { 9 } else { 0 };
            let (x, y) = (cx * CELL + 6 + second, cy * CELL + 6);
            w.building(&mut rng, x, y, 7, 7);
            w.props.retain(|p| { let (tx, ty) = ((p.x / TILE) as usize, (p.y / TILE) as usize); !(tx >= x && tx < x + 7 && ty >= y && ty < y + 7) });
            w.prop(Register, x + 3, y + 2);
            if n % 2 == 0 { w.prop(Vending, x + 1, y + 7); }
            w.stores.push(Store { shop: *shop, x: (x + 3) as f32 * TILE + 16.0, y: (y + 3) as f32 * TILE + 16.0 });
        }
        // Gym next to the spawn point, in Downtown.
        let (gx, gy) = (CELL + 30, CELL + 30);
        w.props.retain(|p| { let (tx, ty) = ((p.x / TILE) as usize, (p.y / TILE) as usize); !(tx >= gx && tx < gx + 11 && ty >= gy && ty < gy + 9) });
        w.building(&mut rng, gx, gy, 11, 9);
        for (k, i, j) in [(PunchBag, 2, 2), (PunchBag, 4, 2), (Treadmill, 7, 2), (Weights, 9, 2), (Weights, 9, 5), (Bookshelf, 1, 5), (Workbench, 2, 6)] {
            w.prop(k, gx + i, gy + j);
        }
        // Coast line around the map.
        for i in 0..W { for b in 0..2 { w.set(i, H - 1 - b, Tile::Water); w.set(W - 1 - b, i, Tile::Water); } }
        w.spawn = ((CELL + 26) as f32 * TILE, (CELL + 34) as f32 * TILE);
        let tiles = &w.tiles;
        w.props.retain(|p| !tiles[(p.y / TILE) as usize * W + (p.x / TILE) as usize].solid());
        w
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn city_is_valid() {
        let w = World::generate(7);
        assert!(!w.blocked(w.spawn.0, w.spawn.1, 8.0));
        assert_eq!(w.stores.len(), 6);
        for s in &w.stores { assert!(!w.blocked(s.x, s.y, 4.0)); }
    }
    #[test]
    fn every_room_of_a_house_can_be_reached() {
        let w = World::generate(7);
        let (mut seen, mut todo) = (vec![false; W * H], vec![((w.spawn.0 / TILE) as i32, (w.spawn.1 / TILE) as i32)]);
        while let Some((x, y)) = todo.pop() {
            if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 { continue; }
            let i = y as usize * W + x as usize;
            let t = w.tiles[i];
            if seen[i] || (t.solid() && t != Tile::Door) { continue; }
            seen[i] = true;
            todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        let shut = w.tiles.iter().enumerate().filter(|(i, t)| **t == Tile::TileFloor && !seen[*i]).count();
        assert_eq!(shut, 0);
    }
    #[test]
    fn walls_break_into_rubble() {
        let mut w = World::generate(7);
        let i = w.tiles.iter().position(|t| *t == Tile::Wall).unwrap();
        let (x, y) = ((i % W) as f32 * TILE + 1.0, (i / W) as f32 * TILE + 1.0);
        assert_eq!(w.damage(x, y, 999.0), Some(Tile::Wall));
        assert_eq!(w.at(x, y), Tile::Rubble);
    }
}
