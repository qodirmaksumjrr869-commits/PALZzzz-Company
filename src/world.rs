//! State dunia yang berwenang (host/single-player). Klien hanya menyimpan salinan hasil snapshot.
use crate::aliens::species::{self, AlienClass};
use crate::aliens::{ai, combat, AiState, Alien};
use crate::common::{fmt_cr, Rng, V2};
use crate::crafting::processing::{self, Job};
use crate::economy::contracts::ContractBoard;
use crate::economy::currency::START_CREDITS;
use crate::economy::inventory::*;
use crate::economy::marketplace::Market;
use crate::economy::pricing::{buy_price, sell_price};
use crate::economy::trading::{record, Transaction};
use crate::missions::mission::{MissionBoard, MissionEvent};
use crate::planets::{Location, Map, PlanetId, ALL_PLANETS};
use crate::player::equipment::effects;
use crate::player::{PlayerData, HOTBAR, WEAPON_SLOTS};
use crate::spaceship::spaceship::{Ship, Travel};
use crate::spaceship::storage::can_store;
use crate::spaceship::upgrades::{UpgradeKind, MAX_LEVEL};
use serde::{Deserialize, Serialize};

/// 1 detik nyata = 10 detik waktu game (kontrak 2 jam game = 12 menit nyata).
pub const TIME_SCALE: f64 = 10.0;
pub const TRAVEL_SECS: f32 = 8.0;
pub const TRAVEL_ENERGY: f32 = 25.0;
pub const MAX_PLAYERS: usize = 4;
pub const SHIP_SPAWN: V2 = V2 { x: 2.5, y: 5.5 };

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GroundItem {
    pub id: u32,
    pub kind: ItemKind,
    pub qty: u32,
    pub pos: V2,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub to: Option<u32>,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Cmd {
    Buy(ItemKind, u32),
    /// (item, jumlah, dari storage kapal?)
    Sell(ItemKind, u32, bool),
    Equip(ItemKind),
    Unequip(ItemKind),
    Use(ItemKind),
    Deposit(ItemKind, u32),
    Withdraw(ItemKind, u32),
    StartJob(usize),
    Upgrade(UpgradeKind),
    Travel(PlanetId),
    Unlock(PlanetId),
    Liftoff,
    Pickup(u32),
    Attack,
    AcceptContract(u32),
    Deliver(u32),
    AcceptMission(u32),
    Rest,
    /// isi (atau kosongkan) slot hotbar barang
    SetHot(usize, Option<ItemKind>),
    SelectHot(usize),
    /// isi (atau kosongkan) slot senjata
    SetWeapon(usize, Option<ItemKind>),
    /// pilih slot senjata (angka di luar slot = tangan kosong)
    SelectWeapon(usize),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Company {
    pub credits: i64,
    pub ship: Ship,
    pub unlocked: Vec<PlanetId>,
    pub jobs: Vec<Job>,
    pub market: Market,
    pub board: ContractBoard,
    pub missions: MissionBoard,
    pub history: Vec<Transaction>,
    pub last_planet: PlanetId,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct World {
    pub started: bool,
    pub lobby_id: u32,
    pub time: f64,
    pub location: Location,
    pub company: Company,
    pub players: Vec<PlayerData>,
    pub aliens: Vec<Alien>,
    pub ground: Vec<GroundItem>,
    pub next_id: u32,
    pub next_pid: u32,
    pub rng: Rng,
    #[serde(skip)]
    pub events: Vec<Event>,
}

impl World {
    pub fn new(seed: u32) -> World {
        let mut rng = Rng::new(seed);
        let board = ContractBoard::new(&mut rng);
        let missions = MissionBoard::new(&mut rng, &ALL_PLANETS);
        let company = Company {
            credits: START_CREDITS,
            ship: Ship::new(),
            unlocked: ALL_PLANETS.to_vec(),
            jobs: Vec::new(),
            market: Market::new(),
            board,
            missions,
            history: Vec::new(),
            last_planet: PlanetId::Mars,
        };
        let lobby_id = 100_000 + rng.int(900_000) as u32;
        World {
            started: false,
            lobby_id,
            time: 0.0,
            location: Location::Ship,
            company,
            players: Vec::new(),
            aliens: Vec::new(),
            ground: Vec::new(),
            next_id: 1,
            next_pid: 0,
            rng,
            events: Vec::new(),
        }
    }

    pub fn add_player(&mut self, name: &str) -> u32 {
        let id = self.next_pid;
        self.next_pid += 1;
        let mut p = PlayerData::new(id, name);
        p.pos = self.spawn_for(id);
        self.players.push(p);
        id
    }

    pub fn remove_player(&mut self, id: u32) {
        self.players.retain(|p| p.id != id);
    }

    pub fn player(&self, id: u32) -> Option<&PlayerData> {
        self.players.iter().find(|p| p.id == id)
    }

    pub fn player_mut(&mut self, id: u32) -> Option<&mut PlayerData> {
        self.players.iter_mut().find(|p| p.id == id)
    }

    fn spawn_for(&self, id: u32) -> V2 {
        let off = 0.25 * (id % 4) as f32;
        match self.location {
            Location::Ship => V2::new(SHIP_SPAWN.x + off, SHIP_SPAWN.y),
            Location::Planet(p) => {
                let m = p.map();
                V2::new(m.spawn.x + off * 0.4, m.spawn.y)
            }
        }
    }

    pub fn note(&mut self, to: Option<u32>, text: impl Into<String>) {
        self.events.push(Event { to, text: text.into() });
    }

    fn new_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    fn pidx(&self, pid: u32) -> Result<usize, String> {
        self.players.iter().position(|p| p.id == pid).ok_or_else(|| "Pemain tidak ditemukan".to_string())
    }

    fn need_ship(&self) -> Result<(), String> {
        if self.location == Location::Ship {
            Ok(())
        } else {
            Err("Hanya bisa dilakukan di pesawat".to_string())
        }
    }

    fn planet(&self) -> Result<PlanetId, String> {
        match self.location {
            Location::Planet(p) => Ok(p),
            Location::Ship => Err("Hanya bisa dilakukan di planet".to_string()),
        }
    }

    pub fn mission_event(&mut self, ev: MissionEvent) {
        let done = self.company.missions.on_event(&ev);
        for (title, reward) in done {
            self.company.credits += reward;
            self.note(None, format!("MISI SELESAI: {} (+{})", title, fmt_cr(reward)));
        }
    }

    /// Jalankan perintah dari pemain `pid`; hasilnya dikirim sebagai notifikasi.
    pub fn exec(&mut self, pid: u32, cmd: Cmd) {
        match self.apply(pid, cmd) {
            Ok(m) => {
                if !m.is_empty() {
                    self.note(Some(pid), m);
                }
            }
            Err(e) => self.note(Some(pid), format!("! {}", e)),
        }
    }

    pub fn apply(&mut self, pid: u32, cmd: Cmd) -> Result<String, String> {
        match cmd {
            Cmd::Buy(kind, qty) => {
                self.need_ship()?;
                let qty = qty.clamp(1, 99);
                let pi = self.pidx(pid)?;
                let d = kind.def();
                if !d.shop {
                    return Err("Barang tidak dijual".to_string());
                }
                let planet = self.company.last_planet;
                let (stock, price) = {
                    let e = self.company.market.entry(kind);
                    (e.stock, buy_price(e, planet))
                };
                if kind.is_machine() && (qty != 1 || self.company.ship.has(kind)) {
                    return Err("Mesin sudah dimiliki".to_string());
                }
                if stock < qty {
                    return Err("Stok tidak cukup".to_string());
                }
                let total = price * qty as i64;
                if self.company.credits < total {
                    return Err(format!("Uang kurang (butuh {})", fmt_cr(total)));
                }
                if !kind.is_machine() {
                    let bonus = effects(&self.players[pi].inv, &self.company.ship.upgrades).cap_bonus;
                    if !self.players[pi].inv.can_add(kind, qty, bonus) {
                        return Err("Kapasitas inventaris penuh".to_string());
                    }
                }
                self.company.credits -= total;
                {
                    let e = self.company.market.entry_mut(kind);
                    e.stock -= qty;
                    e.demand = (e.demand + 0.02 * qty as f32).min(1.8);
                }
                if kind.is_machine() {
                    self.company.ship.machines.push(kind);
                } else {
                    self.players[pi].inv.add(kind, qty);
                    self.players[pi].auto_slot(kind);
                    if kind.is_weapon() && self.players[pi].current_weapon().is_none() {
                        if let Some(i) = self.players[pi].weapons.iter().position(|w| *w == Some(kind)) {
                            self.players[pi].weapon_sel = i;
                        }
                    }
                }
                record(&mut self.company.history, self.time, format!("Beli {} x{}", d.name, qty), -total);
                Ok(format!("Membeli {} x{} ({})", d.name, qty, fmt_cr(total)))
            }
            Cmd::Sell(kind, qty, from_storage) => {
                self.need_ship()?;
                let pi = self.pidx(pid)?;
                let d = kind.def();
                if d.sell <= 0 {
                    return Err("Item tidak bisa dijual".to_string());
                }
                let avail = if from_storage { stack_count(&self.company.ship.storage, kind) } else { self.players[pi].inv.free_qty(kind) };
                let qty = qty.clamp(1, 999).min(avail);
                if qty == 0 {
                    return Err("Tidak ada barang untuk dijual".to_string());
                }
                let bonus = if d.cat == Category::Food { self.company.ship.sell_bonus() } else { 0.0 };
                let planet = self.company.last_planet;
                let unit = sell_price(self.company.market.entry(kind), planet, bonus);
                let total = unit * qty as i64;
                if from_storage {
                    stack_remove(&mut self.company.ship.storage, kind, qty);
                } else {
                    self.players[pi].inv.remove(kind, qty);
                }
                self.company.credits += total;
                self.company.market.entry_mut(kind).supply += qty as f32;
                record(&mut self.company.history, self.time, format!("Jual {} x{}", d.name, qty), total);
                self.mission_event(MissionEvent::Sold(total));
                Ok(format!("Menjual {} x{} (+{})", d.name, qty, fmt_cr(total)))
            }
            Cmd::Equip(kind) => {
                let pi = self.pidx(pid)?;
                self.players[pi].inv.equip(kind)?;
                Ok(format!("{} dipasang", kind.def().name))
            }
            Cmd::Unequip(kind) => {
                let pi = self.pidx(pid)?;
                self.players[pi].inv.unequip(kind);
                Ok(format!("{} dilepas", kind.def().name))
            }
            Cmd::Use(kind) => {
                let pi = self.pidx(pid)?;
                let fx = effects(&self.players[pi].inv, &self.company.ship.upgrades);
                if self.players[pi].inv.count(kind) == 0 {
                    return Err("Item tidak ada".to_string());
                }
                match kind {
                    ItemKind::MedKit => {
                        self.players[pi].inv.remove(kind, 1);
                        let p = &mut self.players[pi];
                        p.health = (p.health + 50.0).min(100.0);
                        Ok("HP dipulihkan".to_string())
                    }
                    ItemKind::OxygenCanister => {
                        self.players[pi].inv.remove(kind, 1);
                        let p = &mut self.players[pi];
                        p.oxygen = (p.oxygen + 50.0).min(fx.oxygen_max);
                        Ok("Oksigen terisi".to_string())
                    }
                    _ => Err("Item tidak bisa dipakai".to_string()),
                }
            }
            Cmd::Deposit(kind, qty) => {
                self.need_ship()?;
                let pi = self.pidx(pid)?;
                let qty = qty.min(self.players[pi].inv.free_qty(kind));
                if qty == 0 {
                    return Err("Tidak ada item yang bisa disimpan".to_string());
                }
                if !can_store(&self.company.ship, kind, qty) {
                    return Err("Storage kapal penuh".to_string());
                }
                self.players[pi].inv.remove(kind, qty);
                stack_add(&mut self.company.ship.storage, kind, qty);
                Ok(format!("Disimpan: {} x{}", kind.def().name, qty))
            }
            Cmd::Withdraw(kind, qty) => {
                self.need_ship()?;
                let pi = self.pidx(pid)?;
                let qty = qty.min(stack_count(&self.company.ship.storage, kind));
                if qty == 0 {
                    return Err("Item tidak ada di storage".to_string());
                }
                let bonus = effects(&self.players[pi].inv, &self.company.ship.upgrades).cap_bonus;
                if !self.players[pi].inv.can_add(kind, qty, bonus) {
                    return Err("Kapasitas inventaris penuh".to_string());
                }
                stack_remove(&mut self.company.ship.storage, kind, qty);
                self.players[pi].inv.add(kind, qty);
                self.players[pi].auto_slot(kind);
                Ok(format!("Diambil: {} x{}", kind.def().name, qty))
            }
            Cmd::StartJob(recipe) => {
                self.need_ship()?;
                processing::start(&mut self.company.ship, &mut self.company.credits, &mut self.company.jobs, recipe, pid)
            }
            Cmd::Upgrade(kind) => {
                self.need_ship()?;
                let lv = self.company.ship.upgrades.level(kind);
                if lv >= MAX_LEVEL {
                    return Err("Sudah level maksimum".to_string());
                }
                let cost = kind.cost(lv);
                if self.company.credits < cost {
                    return Err(format!("Uang kurang (butuh {})", fmt_cr(cost)));
                }
                self.company.credits -= cost;
                self.company.ship.upgrades.inc(kind);
                record(&mut self.company.history, self.time, format!("Upgrade {}", kind.name()), -cost);
                Ok(format!("{} naik ke level {}", kind.name(), lv + 1))
            }
            Cmd::Travel(p) => {
                self.need_ship()?;
                if self.company.ship.travel.is_some() {
                    return Err("Pesawat sedang dalam perjalanan".to_string());
                }
                if !self.company.unlocked.contains(&p) {
                    return Err("Planet belum dibuka".to_string());
                }
                if self.company.ship.energy < TRAVEL_ENERGY {
                    return Err("Energi pesawat kurang".to_string());
                }
                self.company.ship.energy -= TRAVEL_ENERGY;
                self.company.ship.travel = Some(Travel { to: p, progress: 0.0 });
                self.note(None, format!("Pesawat berangkat menuju {}...", p.def().name));
                Ok(String::new())
            }
            Cmd::Unlock(p) => {
                self.need_ship()?;
                if self.company.unlocked.contains(&p) {
                    return Err("Planet sudah terbuka".to_string());
                }
                let cost = p.def().unlock_cost;
                if self.company.credits < cost {
                    return Err(format!("Uang kurang (butuh {})", fmt_cr(cost)));
                }
                self.company.credits -= cost;
                self.company.unlocked.push(p);
                record(&mut self.company.history, self.time, format!("Buka {}", p.def().name), -cost);
                self.mission_event(MissionEvent::PlanetUnlocked);
                Ok(format!("{} terbuka!", p.def().name))
            }
            Cmd::Liftoff => {
                let p = self.planet()?;
                let pi = self.pidx(pid)?;
                if self.players[pi].pos.dist(p.map().spawn) > 3.5 {
                    return Err("Dekati ramp pesawat dulu".to_string());
                }
                self.liftoff();
                self.note(None, "Lepas landas: kembali ke pesawat");
                Ok(String::new())
            }
            Cmd::Pickup(id) => {
                self.planet()?;
                let pi = self.pidx(pid)?;
                let gi = self.ground.iter().position(|g| g.id == id).ok_or_else(|| "Barang sudah tidak ada".to_string())?;
                let item = self.ground[gi].clone();
                if self.players[pi].pos.dist(item.pos) > 2.6 {
                    return Err("Terlalu jauh".to_string());
                }
                let fx = effects(&self.players[pi].inv, &self.company.ship.upgrades);
                if item.kind.def().cat == Category::Minerals && !fx.mining {
                    return Err("Butuh Mining Tool untuk mineral".to_string());
                }
                if !self.players[pi].inv.can_add(item.kind, item.qty, fx.cap_bonus) {
                    return Err("Kapasitas inventaris penuh".to_string());
                }
                self.ground.remove(gi);
                self.players[pi].inv.add(item.kind, item.qty);
                self.players[pi].auto_slot(item.kind);
                self.mission_event(MissionEvent::Collected(item.kind, item.qty));
                Ok(format!("Mengambil {} x{}", item.kind.def().name, item.qty))
            }
            Cmd::Attack => {
                self.planet()?;
                let pi = self.pidx(pid)?;
                if !self.players[pi].alive {
                    return Err("Kamu pingsan".to_string());
                }
                let fx = effects(&self.players[pi].inv, &self.company.ship.upgrades);
                let pos = self.players[pi].pos;
                let ang = self.players[pi].angle;
                let weapon = self.players[pi].current_weapon();
                let use_stun = weapon.is_none() && fx.stun && self.players[pi].stun_cd <= 0.0;
                if !use_stun && self.players[pi].atk_cd > 0.0 {
                    return Ok(String::new());
                }
                let w: WeaponDef = match weapon {
                    Some((_, wd)) => wd,
                    None => {
                        if use_stun {
                            WeaponDef { ranged: true, dmg: 25.0, range: 7.0, cone: 0.4, cd: 0.7, stun: 3.5, targets: 1 }
                        } else {
                            fist()
                        }
                    }
                };
                if use_stun {
                    self.players[pi].stun_cd = 4.0;
                } else {
                    self.players[pi].atk_cd = w.cd;
                }
                let map_for_los: Option<Map> = if w.ranged { Some(self.location_map()) } else { None };
                let idxs = combat::find_targets(&self.aliens, pos, ang, w.range, w.cone, w.targets, map_for_los.as_ref());
                if idxs.is_empty() {
                    return Ok(if use_stun { "Setrum meleset".to_string() } else { String::new() });
                }
                let mut msg = String::new();
                for i in idxs {
                    let killed = combat::damage(&mut self.aliens[i], w.dmg);
                    if w.stun > 0.0 {
                        combat::stun(&mut self.aliens[i], w.stun);
                    }
                    if killed {
                        let (k, q) = combat::drops(&self.aliens[i]);
                        let apos = self.aliens[i].pos;
                        let gid = self.new_id();
                        self.ground.push(GroundItem { id: gid, kind: k, qty: q, pos: apos });
                        msg = format!("{} dikalahkan! Ambil drop-nya.", self.aliens[i].species().name);
                    }
                }
                Ok(msg)
            }
            Cmd::SetHot(i, k) => {
                let pi = self.pidx(pid)?;
                if i >= HOTBAR {
                    return Err("Slot tidak ada".to_string());
                }
                if let Some(kind) = k {
                    if self.players[pi].inv.count(kind) == 0 {
                        return Err("Barang tidak ada di tas".to_string());
                    }
                    if kind.is_weapon() {
                        return Err("Senjata dipasang di slot senjata".to_string());
                    }
                }
                self.players[pi].ensure_slots();
                self.players[pi].hotbar[i] = k;
                Ok(String::new())
            }
            Cmd::SelectHot(i) => {
                let pi = self.pidx(pid)?;
                if i >= HOTBAR {
                    return Err("Slot tidak ada".to_string());
                }
                self.players[pi].ensure_slots();
                self.players[pi].hot_sel = i;
                if let Some(kind) = self.players[pi].hot_item(i) {
                    if kind.def().slot.is_some() && !self.players[pi].inv.is_equipped(kind) {
                        self.players[pi].inv.equip(kind)?;
                        return Ok(format!("{} dipasang", kind.def().name));
                    }
                }
                Ok(String::new())
            }
            Cmd::SetWeapon(i, k) => {
                let pi = self.pidx(pid)?;
                if i >= WEAPON_SLOTS {
                    return Err("Slot tidak ada".to_string());
                }
                if let Some(kind) = k {
                    if !kind.is_weapon() {
                        return Err("Itu bukan senjata".to_string());
                    }
                    if self.players[pi].inv.count(kind) == 0 {
                        return Err("Senjata tidak ada di tas".to_string());
                    }
                }
                self.players[pi].ensure_slots();
                self.players[pi].weapons[i] = k;
                Ok(String::new())
            }
            Cmd::SelectWeapon(i) => {
                let pi = self.pidx(pid)?;
                self.players[pi].weapon_sel = i;
                Ok(String::new())
            }
            Cmd::AcceptContract(id) => {
                self.need_ship()?;
                let now = self.time;
                self.company.board.accept(id, now)
            }
            Cmd::Deliver(id) => {
                self.need_ship()?;
                let now = self.time;
                let (msg, done) = self.company.board.deliver(id, &mut self.company.ship.storage, pid, now, &mut self.company.credits)?;
                if done {
                    self.note(None, msg);
                    self.mission_event(MissionEvent::ContractDone);
                    Ok(String::new())
                } else {
                    Ok(msg)
                }
            }
            Cmd::AcceptMission(id) => {
                self.need_ship()?;
                let now = self.time;
                self.company.missions.accept(id, now)
            }
            Cmd::Rest => {
                self.need_ship()?;
                let pi = self.pidx(pid)?;
                self.players[pi].health = 100.0;
                self.players[pi].stamina = 100.0;
                Ok("Beristirahat: HP pulih".to_string())
            }
        }
    }

    pub fn land(&mut self, p: PlanetId) {
        let map = p.map();
        let def = p.def();
        self.location = Location::Planet(p);
        self.company.last_planet = p;
        self.aliens.clear();
        self.ground.clear();
        let mut boss = false;
        let mut rares = 0;
        for (i, pos) in map.aliens.iter().enumerate() {
            let mut spi = species::by_id(def.species[i % def.species.len()]).unwrap_or(0);
            let class = species::SPECIES[spi].class;
            let mut fallback = false;
            if class == AlienClass::Boss {
                if boss {
                    fallback = true;
                } else {
                    boss = true;
                }
            }
            if class == AlienClass::Rare {
                if rares >= 2 {
                    fallback = true;
                } else {
                    rares += 1;
                }
            }
            if fallback {
                spi = species::by_id(def.species[0]).unwrap_or(0);
            }
            let id = self.new_id();
            self.aliens.push(Alien::new(id, spi, *pos));
        }
        for pos in &map.loot {
            let kind = def.loot[self.rng.int(def.loot.len())];
            let qty = if kind.def().cat == Category::Consumable { 1 } else { 1 + self.rng.int(2) as u32 };
            let id = self.new_id();
            self.ground.push(GroundItem { id, kind, qty, pos: *pos });
        }
        for pos in &map.minerals {
            if def.minerals.is_empty() {
                break;
            }
            let kind = def.minerals[self.rng.int(def.minerals.len())];
            let qty = 1 + self.rng.int(2) as u32;
            let id = self.new_id();
            self.ground.push(GroundItem { id, kind, qty, pos: *pos });
        }
        // Data Chip untuk misi darurat aktif
        let need = self.company.missions.emergency_need(p);
        for i in 0..need as usize {
            if map.loot.is_empty() {
                break;
            }
            let base = map.loot[(i * 3 + 1) % map.loot.len()];
            let id = self.new_id();
            self.ground.push(GroundItem { id, kind: ItemKind::DataChip, qty: 1, pos: V2::new(base.x + 0.2, base.y) });
        }
        let ups = self.company.ship.upgrades.clone();
        for p_ in self.players.iter_mut() {
            let off = 0.1 * (p_.id % 4) as f32;
            p_.pos = V2::new(map.spawn.x + off, map.spawn.y);
            p_.alive = true;
            p_.respawn = 0.0;
            if p_.health <= 0.0 {
                p_.health = 50.0;
            }
            p_.oxygen = effects(&p_.inv, &ups).oxygen_max;
        }
        self.mission_event(MissionEvent::Visited(p));
        self.note(None, format!("Mendarat di {}. Hati-hati.", def.name));
    }

    pub fn liftoff(&mut self) {
        self.location = Location::Ship;
        self.aliens.clear();
        self.ground.clear();
        for p in self.players.iter_mut() {
            let off = 0.25 * (p.id % 4) as f32;
            p.pos = V2::new(SHIP_SPAWN.x + off, SHIP_SPAWN.y);
            p.alive = true;
            p.respawn = 0.0;
            if p.health <= 0.0 {
                p.health = 50.0;
            }
        }
    }

    /// Satu langkah simulasi (hanya host / single-player). `map` = peta lokasi saat ini.
    pub fn step(&mut self, dt: f32, map: &Map) {
        if !self.started {
            return;
        }
        self.time += dt as f64 * TIME_SCALE;
        // semua planet selalu terbuka (save lama ikut terbuka)
        if self.company.unlocked.len() < ALL_PLANETS.len() {
            self.company.unlocked = ALL_PLANETS.to_vec();
        }
        let now = self.time;
        self.company.market.tick(dt, &mut self.rng);

        let mut ev: Vec<String> = Vec::new();
        self.company.board.tick(dt, now, &mut self.rng, &mut self.company.credits, &mut ev);
        let unlocked = self.company.unlocked.clone();
        self.company.missions.tick(dt, now, &mut self.rng, &unlocked, &mut ev);
        for t in ev {
            self.note(None, t);
        }

        let done = processing::tick(&mut self.company.ship, &mut self.company.jobs, dt);
        for k in done {
            self.note(None, format!("Produksi selesai: {}", k.def().name));
            self.mission_event(MissionEvent::Produced(k, 1));
        }

        // perjalanan antarplanet
        let mut arrive = None;
        if let Some(t) = self.company.ship.travel.as_mut() {
            t.progress += dt / TRAVEL_SECS;
            if t.progress >= 1.0 {
                arrive = Some(t.to);
            }
        }
        if let Some(p) = arrive {
            self.company.ship.travel = None;
            self.land(p);
        } else if self.company.ship.travel.is_none() {
            self.company.ship.energy = (self.company.ship.energy + 0.5 * dt).min(100.0);
        }

        // pemain: oksigen, bahaya lingkungan, kematian, respawn
        let def = match self.location {
            Location::Planet(p) => Some(p.def()),
            Location::Ship => None,
        };
        let spawn = match self.location {
            Location::Planet(_) => map.spawn,
            Location::Ship => SHIP_SPAWN,
        };
        let ups = self.company.ship.upgrades.clone();
        let mut deaths: Vec<u32> = Vec::new();
        for p in self.players.iter_mut() {
            p.init_slots();
            p.atk_cd = (p.atk_cd - dt).max(0.0);
            p.stun_cd = (p.stun_cd - dt).max(0.0);
            let fx = effects(&p.inv, &ups);
            if !p.alive {
                p.respawn -= dt;
                if p.respawn <= 0.0 {
                    p.alive = true;
                    p.health = 60.0;
                    p.oxygen = fx.oxygen_max;
                    p.pos = spawn;
                }
                continue;
            }
            match &def {
                Some(d) => {
                    p.oxygen -= d.oxygen_drain * dt * if p.sprinting { 1.6 } else { 1.0 };
                    if p.oxygen <= 0.0 {
                        p.oxygen = 0.0;
                        p.health -= 5.0 * dt;
                    }
                    if !fx.immune && d.hazard_dps > 0.0 {
                        p.health -= d.hazard_dps * dt;
                    }
                }
                None => {
                    p.oxygen = (p.oxygen + 30.0 * dt).min(fx.oxygen_max);
                }
            }
            if p.oxygen > fx.oxygen_max {
                p.oxygen = fx.oxygen_max;
            }
            if p.health <= 0.0 {
                p.health = 0.0;
                p.alive = false;
                p.respawn = 6.0;
                deaths.push(p.id);
                // kehilangan material, mineral, dan makanan yang dibawa
                p.inv.stacks.retain(|s| !matches!(s.kind.def().cat, Category::Materials | Category::Minerals | Category::Food));
            }
        }
        for id in deaths {
            let name = self.player(id).map(|p| p.name.clone()).unwrap_or_default();
            self.note(None, format!("{} pingsan! Material bawaan hilang.", name));
        }

        // alien
        if let Location::Planet(_) = self.location {
            let targets: Vec<ai::Target> =
                self.players.iter().filter(|p| p.alive).map(|p| ai::Target { id: p.id, pos: p.pos, noisy: p.sprinting }).collect();
            let mut hits: Vec<ai::Hit> = Vec::new();
            for a in self.aliens.iter_mut() {
                ai::update(a, dt, &targets, map, &mut self.rng, &mut hits);
            }
            for h in hits {
                if let Some(p) = self.players.iter_mut().find(|p| p.id == h.player && p.alive) {
                    let fx = effects(&p.inv, &ups);
                    if h.drain {
                        p.oxygen = (p.oxygen - 20.0).max(0.0);
                    } else {
                        p.health -= h.damage * fx.dmg_mult;
                    }
                }
            }
            // jasad bertahan sebentar agar animasi roboh terlihat
            for a in self.aliens.iter_mut() {
                if a.state == AiState::Dead {
                    a.dead_t += dt;
                }
            }
            self.aliens.retain(|a| a.state != AiState::Dead || a.dead_t < 1.6);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> (World, u32) {
        let mut w = World::new(42);
        let id = w.add_player("Tes");
        w.started = true;
        (w, id)
    }

    #[test]
    fn cannot_buy_without_money() {
        let (mut w, id) = game();
        w.company.credits = 100;
        assert!(w.apply(id, Cmd::Buy(ItemKind::Flashlight, 1)).is_err());
        assert_eq!(w.company.credits, 100);
    }

    #[test]
    fn buy_and_sell_roundtrip() {
        let (mut w, id) = game();
        assert!(w.apply(id, Cmd::Buy(ItemKind::MedKit, 2)).is_ok());
        assert_eq!(w.player(id).unwrap().inv.count(ItemKind::MedKit), 2);
        assert!(w.company.credits < START_CREDITS);
        assert!(w.apply(id, Cmd::Sell(ItemKind::MedKit, 2, false)).is_ok());
        assert_eq!(w.player(id).unwrap().inv.count(ItemKind::MedKit), 0);
    }

    #[test]
    fn machine_bought_once() {
        let (mut w, id) = game();
        w.company.credits = 20000;
        assert!(w.apply(id, Cmd::Buy(ItemKind::FoodProcessor, 1)).is_ok());
        assert!(w.company.ship.has(ItemKind::FoodProcessor));
        assert!(w.apply(id, Cmd::Buy(ItemKind::FoodProcessor, 1)).is_err());
    }

    #[test]
    fn travel_and_land_spawns_entities() {
        let (mut w, id) = game();
        assert!(w.apply(id, Cmd::Travel(PlanetId::Mars)).is_ok());
        let map = w.location_map();
        for _ in 0..200 {
            w.step(0.05, &map);
        }
        assert_eq!(w.location, Location::Planet(PlanetId::Mars));
        assert!(!w.aliens.is_empty());
        assert!(!w.ground.is_empty());
    }

    #[test]
    fn all_planets_open_from_start() {
        let (mut w, id) = game();
        assert!(w.apply(id, Cmd::Travel(PlanetId::Uranus)).is_ok());
    }
}

impl World {
    /// Peta untuk lokasi saat ini.
    pub fn location_map(&self) -> Map {
        match self.location {
            Location::Ship => crate::planets::ship_map(),
            Location::Planet(p) => p.map(),
        }
    }
}
