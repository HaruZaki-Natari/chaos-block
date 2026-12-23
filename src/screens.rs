//! Screen flow: main menu, save slots, creator, gameplay, pause, shops and dialogue.
use crate::audio::{Audio, Sfx};
use crate::data::*;
use crate::game::*;
use crate::model::*;
use crate::render::*;
use crate::world::district_at;
use crate::ui::*;
use macroquad::prelude::*;
use std::path::PathBuf;

const SLOT_COUNT: usize = 3;

fn save_dir() -> PathBuf {
    if let Ok(d) = std::env::var("CHAOS_BLOCK_DATA") { return d.into(); }
    if cfg!(target_os = "android") { "/data/data/com.haru.chaosblock/files".into() } else { "saves".into() }
}
fn save_path(slot: usize) -> PathBuf { save_dir().join(format!("slot{}.sav", slot + 1)) }
fn load(slot: usize) -> Option<Profile> { Profile::parse(&std::fs::read_to_string(save_path(slot)).ok()?) }
fn store(slot: usize, p: &Profile) -> std::io::Result<()> {
    std::fs::create_dir_all(save_dir())?;
    // Write to a temporary file first so an interrupted save never corrupts a slot.
    let tmp = save_path(slot).with_extension("tmp");
    std::fs::write(&tmp, p.serialize())?;
    std::fs::rename(tmp, save_path(slot))
}

#[derive(Clone, Copy, PartialEq)]
enum Screen { Menu, Slots, Creator, Settings, Credits, Play, Pause, Map, Shop(usize), Talk(u32) }

#[derive(Clone, Copy, PartialEq)]
enum Tab { Items, Weapons, Craft, Stats, System }

pub struct App {
    screen: Screen,
    back: Screen,
    input: Input,
    sticks: Sticks,
    icons: Icons,
    audio: Option<Audio>,
    game: Option<Game>,
    draft: Profile,
    creator: Creator,
    slot: usize,
    tab: Tab,
    page: usize,
    autosave: f32,
    sounds: Vec<Sfx>,
    notice: String,
    reply: String,
    quit: bool,
    /// One-shot cache of all slots so every tap lands in one frame.
    slot_cache: Option<Vec<Option<Profile>>>,
    /// v0.5: ติดตามการสลับดนตรี/ambient ตามหน้าจอ (เมนู = ดนตรี, โลกเกม = ambient เขต)
    last_in_world: bool,
    last_ambient: usize,
}

/// A button in a centred vertical list.
fn row(i: usize, n: usize, width: f32) -> Rect {
    let s = scale();
    let h = (74.0 * s).min((screen_height() - 200.0 * s) / n as f32);
    let w = (width * s).min(screen_width() - 24.0 * s);
    Rect::new((screen_width() - w) / 2.0, 150.0 * s + i as f32 * h, w, h - 8.0 * s)
}

fn title(t: &str) {
    text_in(Rect::new(0.0, 30.0 * scale(), screen_width(), 90.0 * scale()), t, 64.0, hex(0xbfe4ff));
}

impl App {
    pub async fn new() -> App {
        simulate_mouse_with_touch(false);
        App {
            screen: Screen::Menu, back: Screen::Menu, input: Input::default(), sticks: Sticks::default(), icons: Icons::load(),
            audio: Audio::new().await, game: None, draft: load(0).unwrap_or_default(), creator: Creator::default(), slot: 0,
            tab: Tab::Items, page: 0, autosave: 30.0, sounds: Vec::new(), notice: String::new(), reply: String::new(), quit: false,
            slot_cache: None, last_in_world: false, last_ambient: usize::MAX,
        }
    }

    fn save(&mut self) {
        let Some(g) = &self.game else { return };
        self.notice = match store(self.slot, &g.profile) { Ok(()) => format!("Saved to slot {}", self.slot + 1), Err(e) => format!("Save failed: {e}") };
        self.slot_cache = None;
    }

    fn start(&mut self, profile: Profile) {
        self.game = Some(Game::new(profile, (macroquad::miniquad::date::now() * 1000.0) as u64));
        self.sticks = Sticks::default();
        self.screen = Screen::Play;
        self.save();
    }

    pub fn frame(&mut self) -> bool {
        self.input.update();
        let back = is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Back);
        match self.screen {
            Screen::Menu => self.menu(),
            Screen::Slots => self.slots(back),
            Screen::Creator => self.creator(back),
            Screen::Settings => self.settings(back),
            Screen::Credits => self.credits(back),
            Screen::Play => self.play(back),
            Screen::Pause => self.pause(back),
            Screen::Map => {
                if let Some(g) = &self.game { if full_map(g, &self.input, &mut self.sounds) || back { self.screen = Screen::Play; } }
            }
            Screen::Shop(i) => self.shop(i, back),
            Screen::Talk(id) => self.talk(id, back),
        }
        // v0.5: ดนตรีเฉพาะหน้าเมนู (เบ๊า) — เข้าสู่โลกเกม → ambient ตามเขต, ออกจากโลก → กลับดนตรี
        let in_world = matches!(self.screen, Screen::Play | Screen::Pause | Screen::Map | Screen::Shop(_) | Screen::Talk(_));
        if in_world != self.last_in_world {
            self.last_in_world = in_world;
            self.last_ambient = usize::MAX;
            if let Some(a) = &self.audio {
                if in_world { a.music(false); } else { a.ambient(usize::MAX); a.music(true); }
            }
        }
        if in_world {
            if let (Some(a), Some(g)) = (&self.audio, &self.game) {
                let k = crate::audio::ambient_kind(district_at(g.profile.pos.0, g.profile.pos.1));
                if k != self.last_ambient { self.last_ambient = k; a.ambient(k); }
            }
        }
        if let Some(g) = &mut self.game { self.sounds.append(&mut g.sounds); }
        // Play each kind of sound at most once per frame.
        let mut played = 0u16;
        for s in self.sounds.drain(..) {
            if played & (1 << s as u16) == 0 { played |= 1 << s as u16; if let Some(a) = &self.audio { a.play(s); } }
        }
        !self.quit
    }

    fn menu(&mut self) {
        blueprint();
        let s = scale();
        let (sw, sh) = (screen_width(), screen_height());
        let landscape = sw > sh * 1.2;
        panel(Rect::new(sw / 2.0 - 300.0f32.min(sw / s * 0.46) * s, 20.0 * s, 600.0f32.min(sw / s * 0.92) * s, 100.0 * s), false);
        title("CHAOS BLOCK");
        label(vec2(sw / 2.0, 144.0 * s), "VERSION v0.7", 24.0 * s, hex(0x9fc0d8));
        let w = if landscape { sw * 0.4 } else { sw * 0.8 };
        let x = if landscape { sw * 0.1 } else { sw * 0.1 };
        let top = if landscape { 165.0 * s } else { sh * 0.46 };
        let h = ((sh - top - 20.0 * s) / 5.0).min(86.0 * s);
        let at = |i: usize| Rect::new(x, top + i as f32 * h, w, h - 10.0 * s);
        let preview = if landscape { Rect::new(sw * 0.57, 170.0 * s, sw * 0.33, sh - 230.0 * s) } else { Rect::new(sw * 0.2, 170.0 * s, sw * 0.6, sh * 0.46 - 210.0 * s) };
        panel(preview, false);
        let pose = Pose { time: get_time() as f32, portrait: true, ..Default::default() };
        // v0.5: สเกลพอตัว (สูงสไปรต์ ≈39.7u) ให้หัวไม่โดนครอป — เท้าที่ 88% ของแผง
        let u = crate::sprites::fit_u(preview.w, preview.h * 0.90, true);
        character(&self.draft.look, &pose, vec2(preview.x + preview.w / 2.0, preview.y + preview.h * 0.88), u);
        label(vec2(preview.x + preview.w / 2.0, preview.bottom() + 28.0 * s), &self.draft.name, 26.0 * s, WHITE);
        if button(&self.input, &mut self.sounds, at(0), "PLAY", true) { self.screen = Screen::Slots; }
        if button(&self.input, &mut self.sounds, at(1), "CHARACTER CREATOR", false) { self.screen = Screen::Creator; }
        if button(&self.input, &mut self.sounds, at(2), "SETTINGS", false) { self.back = Screen::Menu; self.screen = Screen::Settings; }
        if button(&self.input, &mut self.sounds, at(3), "CREDITS", false) { self.screen = Screen::Credits; }
        if button(&self.input, &mut self.sounds, at(4), "QUIT", false) { self.quit = true; }
    }

    fn slots(&mut self, back: bool) {
        blueprint();
        title("SELECT SAVE SLOT");
        // Load every slot once per visit; later frames reuse the cached data.
        if self.slot_cache.is_none() {
            self.slot_cache = Some((0..SLOT_COUNT).map(load).collect());
        }
        let cached = self.slot_cache.take().unwrap();
        for i in 0..SLOT_COUNT {
            let saved = &cached[i];
            let text = match saved { Some(p) => format!("CONTINUE SLOT {}  (LV {}, ${})", i + 1, p.level(), p.cash), None => format!("NEW GAME IN SLOT {}", i + 1) };
            if button(&self.input, &mut self.sounds, row(i, 4, 640.0), &text, false) {
                self.slot = i;
                self.creator.save_slot = i;
                match saved { Some(p) => self.start(p.clone()), None => { self.draft = Profile::default(); self.screen = Screen::Creator; } }
                return;
            }
        }
        if button(&self.input, &mut self.sounds, row(3, 4, 640.0), "BACK", false) || back { self.screen = Screen::Menu; }
    }

    fn creator(&mut self, back: bool) {
        match creator(&mut self.creator, &mut self.draft.look, &self.input, &mut self.sounds, get_time() as f32) {
            CreatorResult::Back => self.screen = Screen::Menu,
            CreatorResult::Randomize => {
                let mut r = crate::world::Rng((get_time() * 1e6) as u64 | 1);
                self.draft.look = Look::random(|n| r.below(n));
            }
            CreatorResult::Save => {
                // Saving only replaces the look when the slot already has progress.
                let i = self.creator.save_slot;
                let mut p = load(i).unwrap_or_else(|| self.draft.clone());
                p.look = self.draft.look.clone();
                self.notice = match store(i, &p) { Ok(()) => format!("Saved to slot {}", i + 1), Err(e) => format!("Save failed: {e}") };
                self.slot_cache = None;
                self.creator.save_slot = (i + 1) % SLOT_COUNT;
            }
            CreatorResult::Enter => { self.slot = self.creator.save_slot; let mut p = load(self.slot).unwrap_or_else(|| self.draft.clone()); p.look = self.draft.look.clone(); self.start(p); }
            CreatorResult::None => if back { self.screen = Screen::Menu; },
        }
    }

    fn settings(&mut self, back: bool) {
        blueprint();
        title("SETTINGS");
        if let Some(a) = &mut self.audio {
            if button(&self.input, &mut self.sounds, row(0, 3, 520.0), if a.sound_on { "SOUND: ON" } else { "SOUND: OFF" }, false) { a.sound_on = !a.sound_on; }
            if button(&self.input, &mut self.sounds, row(1, 3, 520.0), if a.music_on { "MUSIC: ON" } else { "MUSIC: OFF" }, false) { let on = !a.music_on; a.set_music(on); a.music(on); }
        }
        if button(&self.input, &mut self.sounds, row(2, 3, 520.0), "BACK", false) || back { self.screen = self.back; }
    }

    fn credits(&mut self, back: bool) {
        blueprint();
        title("CREDITS");
        let s = scale();
        for (i, t) in ["Chaos Block v0.7", "Built with Rust and macroquad", "All art and audio generated by code"].iter().enumerate() {
            label(vec2(screen_width() / 2.0, 180.0 * s + i as f32 * 44.0 * s), t, 30.0 * s, WHITE);
        }
        if button(&self.input, &mut self.sounds, row(5, 6, 400.0), "BACK", false) || back { self.screen = Screen::Menu; }
    }

    fn play(&mut self, back: bool) {
        let Some(g) = &mut self.game else { self.screen = Screen::Menu; return };
        let dt = get_frame_time().min(1.0 / 30.0);
        let v = view_for(g);
        world(g, &v);
        let mut c = Controls::default();
        let result = hud(g, &self.input, &mut self.sticks, &self.icons, &mut c);
        // Shops and conversations open their own screens.
        let mut next = None;
        if c.action {
            match g.context() {
                Some(Context::Shop(i)) => { next = Some(Screen::Shop(i)); c.action = false; }
                Some(Context::Talk(id)) => { next = Some(Screen::Talk(id)); c.action = false; self.reply = "Hey. What do you want?".into(); }
                _ => {}
            }
        }
        g.update(&c, dt);
        self.autosave -= dt;
        if self.autosave <= 0.0 { self.autosave = 30.0; if g.dead <= 0.0 { self.save(); } }
        match result { HudResult::Pause => next = Some(Screen::Pause), HudResult::Map => next = Some(Screen::Map), HudResult::None => {} }
        if back { next = Some(Screen::Pause); }
        if let Some(n) = next { self.page = 0; self.notice.clear(); self.screen = n; }
    }

    fn pause(&mut self, back: bool) {
        if back { self.screen = Screen::Play; return; }
        blueprint();
        let s = scale();
        let sw = screen_width();
        let tabs = [(Tab::Items, "ITEMS"), (Tab::Weapons, "WEAPONS"), (Tab::Craft, "CRAFT"), (Tab::Stats, "STATS"), (Tab::System, "SYSTEM")];
        for (i, (t, name)) in tabs.iter().enumerate() {
            if button(&self.input, &mut self.sounds, Rect::new(8.0 * s + i as f32 * (sw - 16.0 * s) / 5.0, 8.0 * s, (sw - 40.0 * s) / 5.0, 62.0 * s), name, self.tab == *t) { self.tab = *t; self.page = 0; }
        }
        let Some(g) = &mut self.game else { return };
        let top = 80.0 * s;
        let bottom = screen_height() - 86.0 * s;
        let line = |i: usize| Rect::new(12.0 * s, top + i as f32 * 58.0 * s, sw - 24.0 * s, 52.0 * s);
        let per_page = (((bottom - top) / (58.0 * s)) as usize).saturating_sub(1).max(1);
        let mut total = 0;
        match self.tab {
            Tab::Items => {
                text_in(line(0), &format!("Cash ${}   Ammo {}   Weight {:.1}/{:.0}", g.profile.cash, g.profile.ammo, g.profile.weight(), g.profile.capacity()), 30.0, hex(0xfff0c0));
                let have: Vec<_> = ITEMS.iter().filter(|(i, ..)| g.profile.items[*i as usize] > 0).collect();
                total = have.len();
                for (n, (item, name, ..)) in have.iter().skip(self.page * per_page).take(per_page).enumerate() {
                    let count = g.profile.items[*item as usize];
                    let usable = matches!(item, Item::Medkit | Item::Painkillers | Item::Burger | Item::Protein | Item::EnergyDrink | Item::Book
                        | Item::Scope | Item::ExtMag);
                    if button(&self.input, &mut self.sounds, line(n + 1), &format!("{name} x{count}{}", if usable { "   [USE]" } else { "" }), false) { g.use_item(*item); }
                }
            }
            Tab::Weapons => {
                text_in(line(0), "Tap to equip. Equipped weapon is highlighted.", 28.0, hex(0xfff0c0));
                total = g.profile.weapons.len();
                for (n, i) in (0..total).skip(self.page * per_page).take(per_page).enumerate() {
                    let w = &WEAPONS[g.profile.weapons[i].weapon];
                    if button(&self.input, &mut self.sounds, line(n + 1), &format!("{} [{}]  DMG {}  {:.1}kg  {}", w.name, w.rarity.name(), w.damage, w.weight, w.source.name()), g.profile.equipped == i) { g.profile.equipped = i; }
                }
            }
            Tab::Craft => {
                text_in(line(0), &format!("Intelligence {}", g.profile.stats.level[INT]), 30.0, hex(0xfff0c0));
                total = RECIPES.len();
                for (n, r) in RECIPES.iter().skip(self.page * per_page).take(per_page).enumerate() {
                    let needs: Vec<String> = r.needs.iter().map(|(i, c)| format!("{} {}/{c}", ITEMS[*i as usize].1, g.profile.items[*i as usize])).chain(r.base.map(String::from)).collect();
                    let ok = g.can_craft(r);
                    if button(&self.input, &mut self.sounds, line(n + 1), &format!("{} (INT {}): {}", r.out, r.intelligence, needs.join(", ")), ok) { g.craft(r); }
                }
                if let Some(m) = g.messages.last() { self.notice = m.0.clone(); }
            }
            Tab::Stats => {
                text_in(line(0), &format!("Level {}   Perk points {}   Rep: Red Fangs {}  Blue Tide {}  People {}", g.profile.level(), g.profile.skill_points, g.profile.rep[0], g.profile.rep[1], g.profile.rep[2]), 28.0, hex(0xfff0c0));
                total = STAT_NAMES.len() + PERKS.len() + ACHIEVEMENTS.len();
                for (n, i) in (0..total).skip(self.page * per_page).take(per_page).enumerate() {
                    if i < 9 {
                        let st = &g.profile.stats;
                        panel(line(n + 1), false);
                        text_in(line(n + 1), &format!("{}  {}   ({:.0}/{:.0} XP)", STAT_NAMES[i], st.level[i], st.xp[i], xp_for(st.level[i])), 30.0, WHITE);
                    } else if i < 9 + PERKS.len() {
                        let p = i - 9;
                        let owned = g.profile.has_perk(p);
                        if button(&self.input, &mut self.sounds, line(n + 1), &format!("PERK {}: {}{}", PERKS[p].0, PERKS[p].1, if owned { " (OWNED)" } else { "" }), owned) && !owned && g.profile.skill_points > 0 {
                            g.profile.skill_points -= 1;
                            g.profile.perks |= 1 << p;
                        }
                    } else {
                        let a = i - 9 - PERKS.len();
                        let owned = g.profile.achievements & (1 << a) != 0;
                        text_in(line(n + 1), &format!("TROPHY {}: {}   [{}]", a + 1, ACHIEVEMENTS[a], if owned { "UNLOCKED" } else { "LOCKED" }), 30.0,
                            if owned { hex(0x8ff0a0) } else { hex(0x7a8090) });
                    }
                }
            }
            Tab::System => {
                if button(&self.input, &mut self.sounds, line(0), "RESUME", true) { self.screen = Screen::Play; }
                if button(&self.input, &mut self.sounds, line(1), &format!("SAVE (SLOT {})", self.slot + 1), false) { self.save(); }
                if button(&self.input, &mut self.sounds, line(2), "CHANGE SAVE SLOT", false) { self.slot = (self.slot + 1) % SLOT_COUNT; }
                if button(&self.input, &mut self.sounds, line(3), "CITY MAP", false) { self.screen = Screen::Map; }
                if button(&self.input, &mut self.sounds, line(4), "SETTINGS", false) { self.back = Screen::Pause; self.screen = Screen::Settings; }
                if button(&self.input, &mut self.sounds, line(5), "SAVE AND QUIT TO MENU", false) {
                    self.save();
                    if let Some(g) = &self.game { self.draft = g.profile.clone(); }
                    self.game = None;
                    self.screen = Screen::Menu;
                    return;
                }
            }
        }
        label(vec2(sw / 2.0, bottom - 4.0 * s), &self.notice, 24.0 * s, hex(0x8ff0a0));
        let y = screen_height() - 74.0 * s;
        let w = (sw - 48.0 * s) / 3.0;
        if total > per_page && button(&self.input, &mut self.sounds, Rect::new(12.0 * s, y, w, 64.0 * s), "< PREV", false) { self.page = self.page.saturating_sub(1); }
        if button(&self.input, &mut self.sounds, Rect::new(24.0 * s + w, y, w, 64.0 * s), "RESUME", true) { self.screen = Screen::Play; }
        if total > per_page && button(&self.input, &mut self.sounds, Rect::new(36.0 * s + 2.0 * w, y, w, 64.0 * s), "NEXT >", false) && (self.page + 1) * per_page < total { self.page += 1; }
    }

    fn shop(&mut self, i: usize, back: bool) {
        let Some(g) = &mut self.game else { return };
        let shop = g.world.stores[i].shop;
        blueprint();
        title(shop.name());
        let s = scale();
        label(vec2(screen_width() / 2.0, 135.0 * s), &format!("Cash ${}", g.profile.cash), 30.0 * s, hex(0x8ff0a0));
        crate::tutorial::hint(g, crate::tutorial::SHOP, "HINT: Weapon mods are permanent once installed.");
        if shop.legal() && g.stars() >= 3 {
            label(vec2(screen_width() / 2.0, 220.0 * s), "\"You're wanted! Get out before I call the cops!\"", 28.0 * s, hex(0xff9090));
            if button(&self.input, &mut self.sounds, row(3, 4, 500.0), "LEAVE", false) || back { self.screen = Screen::Play; }
            return;
        }
        // Stock: (label, price, loot)
        let mut stock: Vec<(String, u32, Loot)> = shop.items().iter().map(|it| { let (_, n, _, p) = ITEMS[*it as usize]; (n.to_string(), g.price(p), Loot::Item(*it, 1)) }).collect();
        for (w, def) in WEAPONS.iter().enumerate() {
            if def.source == shop.source() { stock.push((format!("{} [{}]", def.name, def.rarity.name()), g.price(rarity_price(def.rarity)), Loot::Weapon(w))); }
        }
        let per = (((screen_height() - 250.0 * s) / (58.0 * s)) as usize).max(1);
        let pages = stock.len().div_ceil(per);
        self.page %= pages.max(1);
        for (n, (name, price, loot)) in stock.iter().skip(self.page * per).take(per).enumerate() {
            let r = Rect::new(12.0 * s, 155.0 * s + n as f32 * 58.0 * s, screen_width() - 24.0 * s, 52.0 * s);
            if button(&self.input, &mut self.sounds, r, &format!("{name}  -  ${price}"), false) {
                if g.profile.cash < *price { self.notice = "Not enough cash".into(); }
                else if g.collect(loot) { g.profile.cash -= price; self.notice = format!("Bought {name}"); }
                else { self.notice = "Too heavy to carry".into(); }
            }
        }
        label(vec2(screen_width() / 2.0, screen_height() - 90.0 * s), &self.notice, 24.0 * s, WHITE);
        let w = (screen_width() - 48.0 * s) / 3.0;
        let y = screen_height() - 74.0 * s;
        let valuables = g.profile.items[Item::Valuables as usize];
        if valuables > 0 && shop == Shop::Black && button(&self.input, &mut self.sounds, Rect::new(12.0 * s, y, w, 64.0 * s), "SELL VALUABLES", false) {
            g.profile.items[Item::Valuables as usize] -= 1;
            g.profile.cash += 90;
        }
        if button(&self.input, &mut self.sounds, Rect::new(24.0 * s + w, y, w, 64.0 * s), "LEAVE", true) || back { self.screen = Screen::Play; }
        if pages > 1 && button(&self.input, &mut self.sounds, Rect::new(36.0 * s + 2.0 * w, y, w, 64.0 * s), "MORE >", false) { self.page = (self.page + 1) % pages; }
    }

    fn talk(&mut self, id: u32, back: bool) {
        let Some(g) = &mut self.game else { return };
        let Some(idx) = g.actors.iter().position(|a| a.id == id) else { self.screen = Screen::Play; return };
        blueprint();
        title("CONVERSATION");
        let s = scale();
        let pose = Pose { time: get_time() as f32, swing: 0.0, portrait: true, ..Default::default() };
        // v0.6: portrait บทสนทนาเต็มพื้นที่ใต้ title
        let tu = crate::sprites::fit_u(screen_width() * 0.18, 132.0 * s, true);
        character(&g.actors[idx].look, &pose, vec2(screen_width() * 0.12, 252.0 * s), tu);
        text_in(Rect::new(screen_width() * 0.2, 130.0 * s, screen_width() * 0.78, 110.0 * s), &self.reply, 32.0, WHITE);
        let at = |i: usize| { let mut r = row(i, 5, 560.0); r.y += 120.0 * s; r.h = r.h.min((screen_height() - 280.0 * s) / 5.0 - 6.0 * s); r.y = 275.0 * s + i as f32 * (r.h + 6.0 * s); r };
        let charm = g.profile.stats.level[CHA] as i32 + g.profile.look.impact().0;
        if button(&self.input, &mut self.sounds, at(0), "\"How's it going?\"", false) {
            self.reply = if charm >= 1 { "Not bad! Watch out for the Red Fangs in the slums." } else { "...Stay away from me." }.into();
            g.train(CHA, 2.0);
        }
        if button(&self.input, &mut self.sounds, at(1), "\"Got any work?\"", false) {
            g.start_job();
            self.reply = g.messages.last().map_or_else(String::new, |m| m.0.clone());
        }
        if button(&self.input, &mut self.sounds, at(2), "\"Here, take $20.\"", false) {
            if g.profile.cash >= 20 { g.profile.cash -= 20; g.profile.rep[2] += 3; g.train(CHA, 6.0); self.reply = "Wow, thank you!".into(); }
            else { self.reply = "You're as broke as I am.".into(); }
        }
        if button(&self.input, &mut self.sounds, at(3), "\"Hand over your money.\"", false) {
            let at_pos = g.actors[idx].pos;
            let cash = 10 + g.rng.below(40) as u32;
            g.profile.cash += cash;
            g.profile.rep[2] -= 5;
            g.actors[idx].fleeing = true;
            g.actors[idx].think = 5.0;
            g.crime(at_pos, 70.0);
            g.say(format!("Took ${cash}"));
            self.screen = Screen::Play;
        }
        if button(&self.input, &mut self.sounds, at(4), "Goodbye", true) || back { self.screen = Screen::Play; }
    }
}

