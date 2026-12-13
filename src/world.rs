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
    /// lempar tali penyelamat ke teman yang terjebak
    Rescue,
    /// buka / tutup pintu dan tangga pesawat
    Door,
    /// lempar grappling hook untuk menarik diri sendiri
    Grapple,
    /// naik ke pesawat lewat tangga
    Board,
    /// turun dari pesawat lewat pintu di dalam
    Disembark,
    /// (gas, belok) mode roda
    Drive(f32, f32),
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

/// Perilaku penjaga toko (Marketplace).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShopMode {
    /// di balik meja
    Behind,
    /// mengejar pemain yang memukulnya
    Chase,
    /// kecapekan, kembali ke meja
    Return,
    /// mengundurkan diri (pergi), lalu diganti alien lain
    Resign,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Shopkeeper {
    pub mode: ShopMode,
    /// jenis alien penjaga (0..4)
    pub variant: u8,
    pub anger: f32,
    /// progres animasi menggebrak meja (0 = tidak)
    pub slam: f32,
    pub slam_cd: f32,
    pub pos: V2,
    pub stamina: f32,
    /// pukulan terbaru yang diterima (meluruh pelan)
    pub hits: f32,
    pub hit_cd: f32,
    pub resign_t: f32,
    pub prev_flash: Vec<(u32, bool)>,
}

impl Default for Shopkeeper {
    fn default() -> Shopkeeper {
        Shopkeeper { mode: ShopMode::Behind, variant: 0, anger: 0.0, slam: 0.0, slam_cd: 0.0, pos: V2::new(0.0, 0.0), stamina: 100.0, hits: 0.0, hit_cd: 0.0, resign_t: 0.0, prev_flash: Vec::new() }
    }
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
    /// pintu + tangga pesawat terbuka (hanya saat di planet)
    #[serde(default)]
    pub door_open: bool,
    /// posisi pesawat setelah disetir (None = titik pendaratan)
    #[serde(default)]
    pub ship_pos: Option<V2>,
    #[serde(default)]
    pub ship_heading: f32,
    #[serde(skip)]
    pub drive: (f32, f32, f32),
    #[serde(default)]
    pub shop: Shopkeeper,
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
            door_open: false,
            ship_pos: None,
            ship_heading: 0.0,
            drive: (0.0, 0.0, 0.0),
            shop: Shopkeeper::default(),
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

    /// Pemain berada di dalam pesawat (di orbit, atau sudah naik saat mendarat).
    pub fn in_ship(&self, pid: u32) -> bool {
        self.location == Location::Ship || self.player(pid).map_or(false, |p| p.aboard)
    }

    fn need_outside(&self, pid: u32) -> Result<(), String> {
        if self.in_ship(pid) {
            Err("Hanya bisa dilakukan di luar pesawat".to_string())
        } else {
            Ok(())
        }
    }

    /// Semua kru yang masih terhubung sudah di dalam pesawat?
    fn crew_aboard(&self) -> Result<(), String> {
        if self.location == Location::Ship {
            return Ok(());
        }
        let out: Vec<&str> = self.players.iter().filter(|p| p.connected && !p.aboard).map(|p| p.name.as_str()).collect();
        if out.is_empty() {
            Ok(())
        } else {
            Err(format!("Tunggu kru di luar: {}", out.join(", ")))
        }
    }

    fn need_ship(&self, pid: u32) -> Result<(), String> {
        if self.in_ship(pid) {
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
            Cmd::Door => {
                self.planet()?;
                // peta dengan posisi & arah pesawat saat ini
                let map = self.location_map();
                if self.door_open && self.players.iter().any(|p| !p.aboard && crate::engine::lander::on_ladder(&map, p.pos)) {
                    return Err("Masih ada kru di tangga".to_string());
                }
                self.door_open = !self.door_open;
                Ok(if self.door_open { "Pintu terbuka, tangga turun".to_string() } else { "Tangga naik, pintu tertutup".to_string() })
            }
            Cmd::Drive(gas, turn) => {
                self.planet()?;
                self.need_ship(pid)?;
                self.crew_aboard()?;
                if self.ship_pos.is_none() {
                    self.ship_pos = crate::engine::renderer::lander_center(&self.location_map()).map(|c| V2::new(c.0, c.1));
                }
                self.door_open = false;
                self.drive = (gas.clamp(-1.0, 1.0), turn.clamp(-1.0, 1.0), 0.35);
                Ok(String::new())
            }
            Cmd::Board => {
                self.planet()?;
                // peta dengan posisi & arah pesawat saat ini
                let map = self.location_map();
                let pi = self.pidx(pid)?;
                let p = &mut self.players[pi];
                if !self.door_open || p.aboard || !p.alive || !crate::engine::lander::near_door(&map, p.pos) {
                    return Ok(String::new());
                }
                p.aboard = true;
                p.pos = V2::new(SHIP_SPAWN.x + 0.1, SHIP_SPAWN.y);
                p.angle = 0.0;
                p.sink = 0.0;
                p.pulled_by = None;
                p.grapple = None;
                Ok("Masuk ke pesawat. Pantau kru lewat radar di Cockpit.".to_string())
            }
            Cmd::Disembark => {
                self.planet()?;
                // peta dengan posisi & arah pesawat saat ini
                let map = self.location_map();
                if !self.door_open {
                    return Err("Buka pintu dulu".to_string());
                }
                let pi = self.pidx(pid)?;
                let door = crate::planets::ship_map().stations.iter().find(|s| s.0 == 'P').map(|s| s.1);
                let p = &mut self.players[pi];
                if !p.aboard || !p.alive || door.map_or(true, |d| p.pos.dist(d) > 2.6) {
                    return Ok(String::new());
                }
                p.aboard = false;
                p.pos = crate::engine::lander::exit_pos(&map);
                p.angle = map.ship.map_or(0.0, |s| s.2);
                Ok(String::new())
            }
            Cmd::Buy(kind, qty) => {
                if self.in_ship(pid) && self.shop.mode != ShopMode::Behind {
                    return Err("Penjaga toko sedang tidak di tempat!".to_string());
                }
                self.need_ship(pid)?;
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
                if self.in_ship(pid) && self.shop.mode != ShopMode::Behind {
                    return Err("Penjaga toko sedang tidak di tempat!".to_string());
                }
                self.need_ship(pid)?;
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
                self.need_ship(pid)?;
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
                self.need_ship(pid)?;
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
                self.need_ship(pid)?;
                processing::start(&mut self.company.ship, &mut self.company.credits, &mut self.company.jobs, recipe, pid)
            }
            Cmd::Upgrade(kind) => {
                self.need_ship(pid)?;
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
                self.need_ship(pid)?;
                self.crew_aboard()?;
                if self.company.ship.travel.is_some() {
                    return Err("Pesawat sedang dalam perjalanan".to_string());
                }
                if !self.company.unlocked.contains(&p) {
                    return Err("Planet belum dibuka".to_string());
                }
                if self.company.ship.energy < TRAVEL_ENERGY {
                    return Err("Energi pesawat kurang".to_string());
                }
                if self.location != Location::Ship {
                    self.liftoff();
                }
                self.company.ship.energy -= TRAVEL_ENERGY;
                self.company.ship.travel = Some(Travel { to: p, progress: 0.0 });
                self.note(None, format!("Pesawat berangkat menuju {}...", p.def().name));
                Ok(String::new())
            }
            Cmd::Unlock(p) => {
                self.need_ship(pid)?;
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
                self.planet()?;
                self.need_ship(pid)?;
                self.crew_aboard()?;
                self.liftoff();
                self.note(None, "Lepas landas: kembali ke pesawat");
                Ok(String::new())
            }
            Cmd::Pickup(id) => {
                self.planet()?;
                self.need_outside(pid)?;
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
                if self.in_ship(pid) {
                    return self.attack_shopkeeper(pid);
                }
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
            Cmd::Rescue => {
                self.planet()?;
                self.need_outside(pid)?;
                let pi = self.pidx(pid)?;
                if !self.players[pi].alive {
                    return Err("Kamu pingsan".to_string());
                }
                if self.players[pi].inv.count(ItemKind::RescueRope) == 0 {
                    return Err("Tidak punya Tali Penyelamat".to_string());
                }
                let me_pos = self.players[pi].pos;
                let mut best: Option<(usize, f32)> = None;
                for (i, p) in self.players.iter().enumerate() {
                    if p.id == pid || p.aboard || !p.alive || p.sink <= 0.02 {
                        continue;
                    }
                    let d = p.pos.dist(me_pos);
                    if d <= 10.0 && best.map_or(true, |b| d < b.1) {
                        best = Some((i, d));
                    }
                }
                let (ti, _) = best.ok_or("Tidak ada teman yang terjebak dalam 10 m".to_string())?;
                self.players[ti].pulled_by = Some(pid);
                self.players[ti].pull_t = 0.0;
                Ok("Tali dilempar! Teman ditarik pelan-pelan...".to_string())
            }
            Cmd::Grapple => {
                self.planet()?;
                self.need_outside(pid)?;
                let pi = self.pidx(pid)?;
                if !self.players[pi].alive {
                    return Err("Kamu pingsan".to_string());
                }
                if self.players[pi].inv.count(ItemKind::GrapplingHook) == 0 {
                    return Err("Tidak punya Grappling Hook".to_string());
                }
                let map = self.location_map();
                let pos = self.players[pi].pos;
                let dir = V2::from_angle(self.players[pi].angle);
                // tersangkut di benda pertama; bila tidak ada, mengait titik di depan
                let mut anchor = pos + dir * 9.0;
                let mut d = 0.5f32;
                while d <= 14.0 {
                    let q = pos + dir * d;
                    if map.solid(q.x.floor() as i32, q.y.floor() as i32) {
                        anchor = pos + dir * (d - 0.3);
                        break;
                    }
                    d += 0.25;
                }
                self.players[pi].grapple = Some(anchor);
                self.players[pi].grapple_t = 0.0;
                self.players[pi].pulled_by = None;
                Ok("Grappling Hook tersangkut! Menarik diri...".to_string())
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
                self.need_ship(pid)?;
                let now = self.time;
                self.company.board.accept(id, now)
            }
            Cmd::Deliver(id) => {
                self.need_ship(pid)?;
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
                self.need_ship(pid)?;
                let now = self.time;
                self.company.missions.accept(id, now)
            }
            Cmd::Rest => {
                self.need_ship(pid)?;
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
        self.ship_pos = None;
        self.ship_heading = 0.0;
        self.door_open = true;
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
                if rares >= 8 {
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
            p_.aboard = true;
            p_.alive = true;
            p_.respawn = 0.0;
            if p_.health <= 0.0 {
                p_.health = 50.0;
            }
            p_.oxygen = effects(&p_.inv, &ups).oxygen_max;
        }
        self.mission_event(MissionEvent::Visited(p));
        self.note(None, format!("Mendarat di {}. Keluar lewat pintu pesawat.", def.name));
    }

    pub fn liftoff(&mut self) {
        self.location = Location::Ship;
        self.ship_pos = None;
        self.ship_heading = 0.0;
        self.drive = (0.0, 0.0, 0.0);
        self.door_open = false;
        self.aliens.clear();
        self.ground.clear();
        for p in self.players.iter_mut() {
            if !p.aboard {
                let off = 0.25 * (p.id % 4) as f32;
                p.pos = V2::new(SHIP_SPAWN.x + off, SHIP_SPAWN.y);
            }
            p.aboard = false;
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
        if let (Some(pos), true) = (self.ship_pos, self.drive.2 > 0.0) {
            let (gas, turn, left) = self.drive;
            let heading = self.ship_heading + turn * 1.4 * dt;
            let next = pos + V2::from_angle(heading) * (gas * 3.5 * dt);
            // badan + ruang tangga di depan pintu harus kosong, mengikuti arah pesawat
            let clear = |c: V2, h: f32| {
                let (fwd, side) = (V2::from_angle(h), V2::from_angle(h + std::f32::consts::FRAC_PI_2));
                [-1.45f32, -0.5, 0.5, 1.45, 2.4].iter().all(|a| {
                    [-1.45f32, -0.5, 0.5, 1.45].iter().all(|b| {
                        let q = c + fwd * *a + side * *b;
                        matches!(map.cell(q.x.floor() as i32, q.y.floor() as i32), 0 | 5 | 6) && map.elev_at(q) == 0.0
                    })
                })
            };
            // bila posisi sekarang sudah mepet, tetap boleh bergerak agar tidak macet
            if clear(next, heading) || !clear(pos, self.ship_heading) {
                self.ship_pos = Some(next);
                self.ship_heading = heading;
            }
            // posisi & arah dibiarkan persis seperti saat berhenti
            self.drive.2 = left - dt;
        }
        if self.location == Location::Ship {
            self.shop_step(dt, map);
        } else if self.players.iter().any(|p| p.aboard) {
            let inside = crate::planets::ship_map();
            self.shop_step(dt, &inside);
        }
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
        let positions: Vec<(u32, V2)> = self.players.iter().filter(|p| !p.aboard).map(|p| (p.id, p.pos)).collect();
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
                    p.pos = if p.aboard { SHIP_SPAWN } else { spawn };
                }
                continue;
            }
            match def.as_ref().filter(|_| !p.aboard) {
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
            if def.is_some() && !p.aboard {
                let (cx, cy) = (p.pos.x.floor() as i32, p.pos.y.floor() as i32);
                // rawa limbah: damage kecil; makin ke tengah makin terhisap
                if map.sludge(cx, cy) {
                    let mut n = 0;
                    for dy in -2..=2 {
                        for dx in -2..=2 {
                            if map.sludge(cx + dx, cy + dy) {
                                n += 1;
                            }
                        }
                    }
                    let depth = n as f32 / 25.0;
                    p.health -= (if fx.immune { 0.3 } else { 0.6 } + 1.4 * depth) * dt;
                    if depth > 0.45 {
                        p.sink = (p.sink + dt * 0.10 * depth).min(1.0);
                    } else {
                        p.sink = (p.sink - dt * 0.4).max(0.0);
                    }
                    if p.sink >= 1.0 {
                        p.health -= 6.0 * dt;
                        p.oxygen = (p.oxygen - 4.0 * dt).max(0.0);
                    }
                } else {
                    p.sink = (p.sink - dt * 0.8).max(0.0);
                }
                // ditarik tali penyelamat teman
                if let Some(rid) = p.pulled_by {
                    p.pull_t += dt;
                    let rpos = positions.iter().find(|q| q.0 == rid).map(|q| q.1);
                    match rpos {
                        Some(rp) if p.pos.dist(rp) < 14.0 && p.pull_t < 12.0 => {
                            let dv = rp - p.pos;
                            let dl = dv.len();
                            if dl > 1.6 {
                                p.pos = crate::engine::collision::move_circle(map, p.pos, dv * (1.7 * dt / dl), 0.22);
                            }
                            p.sink = (p.sink - 0.45 * dt).max(0.0);
                            if dl <= 1.6 && !map.sludge(cx, cy) {
                                p.pulled_by = None;
                            }
                        }
                        _ => p.pulled_by = None,
                    }
                }
                // grappling hook menarik diri sendiri
                if let Some(a) = p.grapple {
                    p.grapple_t += dt;
                    let dv = a - p.pos;
                    let dl = dv.len();
                    if dl > 1.0 && p.grapple_t < 4.0 {
                        let np = crate::engine::collision::move_circle(map, p.pos, dv * (5.0 * dt / dl), 0.22);
                        let moved = np.dist(p.pos);
                        p.pos = np;
                        p.sink = (p.sink - 1.2 * dt).max(0.0);
                        if moved < 0.5 * dt && p.grapple_t > 0.3 {
                            p.grapple = None;
                        }
                    } else {
                        p.grapple = None;
                    }
                }
            } else {
                p.sink = 0.0;
                p.pulled_by = None;
                p.grapple = None;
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
                self.players.iter().filter(|p| p.alive && !p.aboard).map(|p| ai::Target { id: p.id, pos: p.pos, noisy: p.sprinting }).collect();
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
    fn crew_can_stay_aboard_while_others_explore() {
        let (mut w, a) = game();
        let b = w.add_player("Dua");
        w.land(PlanetId::Mars);
        assert!(w.in_ship(a) && w.in_ship(b));
        let door = crate::planets::ship_map().stations.iter().find(|s| s.0 == 'P').unwrap().1;
        w.player_mut(b).unwrap().pos = door;
        assert!(w.apply(b, Cmd::Disembark).is_ok());
        assert!(!w.in_ship(b) && w.in_ship(a));
        // penjaga tidak bisa meninggalkan kru
        assert!(w.apply(a, Cmd::Liftoff).is_err());
        assert!(w.apply(a, Cmd::Travel(PlanetId::Venus)).is_err());
        let map = PlanetId::Mars.map();
        let (cx, cz) = crate::engine::renderer::lander_center(&map).unwrap();
        w.player_mut(b).unwrap().pos = V2::new(cx + 1.4, cz);
        assert!(w.apply(b, Cmd::Board).is_ok());
        assert!(w.in_ship(b));
        assert!(w.apply(a, Cmd::Travel(PlanetId::Venus)).is_ok());
        assert_eq!(w.location, Location::Ship);
    }

    #[test]
    fn all_planets_open_from_start() {
        let (mut w, id) = game();
        assert!(w.apply(id, Cmd::Travel(PlanetId::Uranus)).is_ok());
    }
}

impl World {
    /// Peta untuk lokasi saat ini.
    /// Posisi meja penjaga toko di peta pesawat.
    fn shop_home(map: &Map) -> Option<V2> {
        map.stations.iter().find(|s| s.0 == 'K').map(|s| s.1)
    }

    /// Pemain memukul penjaga toko (di pesawat): ia marah, mengejar, dan akhirnya mengundurkan diri.
    fn attack_shopkeeper(&mut self, pid: u32) -> Result<String, String> {
        let pi = self.pidx(pid)?;
        if !self.players[pi].alive {
            return Err("Kamu pingsan".to_string());
        }
        if self.players[pi].atk_cd > 0.0 {
            return Ok(String::new());
        }
        let cd = match self.players[pi].current_weapon() {
            Some((_, w)) => w.cd,
            None => fist().cd,
        };
        self.players[pi].atk_cd = cd;
        let map = crate::planets::ship_map();
        let home = match Self::shop_home(&map) {
            Some(h) => h,
            None => return Ok(String::new()),
        };
        if self.shop.mode == ShopMode::Resign {
            return Ok(String::new());
        }
        let target = if self.shop.mode == ShopMode::Behind { home } else { self.shop.pos };
        let rel = target - self.players[pi].pos;
        let ang = self.players[pi].angle;
        if rel.len() > 2.4 || crate::common::angle_diff(rel.y.atan2(rel.x), ang).abs() > 0.9 {
            return Ok(String::new());
        }
        self.shop.hits += 1.0;
        self.shop.anger = 1.0;
        if self.shop.hits >= 3.0 {
            self.shop.mode = ShopMode::Resign;
            self.shop.resign_t = 0.0;
            self.shop.pos = target;
            return Ok("Penjaga toko tidak tahan lagi dan mengundurkan diri!".to_string());
        }
        if self.shop.mode == ShopMode::Behind {
            self.shop.mode = ShopMode::Chase;
            self.shop.pos = home;
            self.shop.stamina = 100.0;
            return Ok("Penjaga toko marah dan keluar mengejarmu!".to_string());
        }
        Ok(String::new())
    }

    /// Perilaku penjaga toko tiap frame.
    fn shop_step(&mut self, dt: f32, map: &Map) {
        let home = match Self::shop_home(map) {
            Some(h) => h,
            None => return,
        };
        let mut sh = self.shop.clone();
        let flying = self.location == Location::Ship;
        let alive: Vec<(usize, u32, V2, f32, bool)> = self.players.iter().enumerate().filter(|(_, p)| p.alive && (flying || p.aboard)).map(|(i, p)| (i, p.id, p.pos, p.angle, p.flashlight)).collect();
        sh.slam_cd = (sh.slam_cd - dt).max(0.0);
        sh.hit_cd = (sh.hit_cd - dt).max(0.0);
        sh.hits = (sh.hits - 0.06 * dt).max(0.0);
        if sh.slam > 0.0 {
            sh.slam += dt / 0.9;
            if sh.slam >= 1.0 {
                sh.slam = 0.0;
            }
        }
        let mut say: Option<String> = None;
        match sh.mode {
            ShopMode::Behind => {
                sh.pos = home;
                sh.stamina = (sh.stamina + 20.0 * dt).min(100.0);
                let mut harass = 0.0f32;
                for (_, id, pos, ang, fl) in &alive {
                    if pos.dist(home) > 5.0 {
                        continue;
                    }
                    let rel = home - *pos;
                    let facing = crate::common::angle_diff(rel.y.atan2(rel.x), *ang).abs() < 0.55;
                    if !facing {
                        continue;
                    }
                    if *fl {
                        // disorot senter terus-menerus
                        harass += 0.2 * dt;
                    }
                    if let Some(pf) = sh.prev_flash.iter().find(|q| q.0 == *id).map(|q| q.1) {
                        if pf != *fl {
                            // senter dinyalakan-dimatikan berulang kali
                            harass += 0.18;
                        }
                    }
                }
                sh.prev_flash = alive.iter().map(|a| (a.1, a.4)).collect();
                sh.anger = (sh.anger + harass - 0.04 * dt).clamp(0.0, 1.0);
                if sh.anger > 0.55 && sh.slam_cd <= 0.0 && sh.slam <= 0.0 {
                    sh.slam = 0.001;
                    sh.slam_cd = 2.4;
                    say = Some("Penjaga toko marah dan menggebrak meja!".to_string());
                }
            }
            ShopMode::Chase => {
                sh.stamina -= 14.0 * dt;
                let mut best: Option<(usize, V2, f32)> = None;
                for (i, _, pos, _, _) in &alive {
                    let d = pos.dist(sh.pos);
                    if best.map_or(true, |b| d < b.2) {
                        best = Some((*i, *pos, d));
                    }
                }
                match best {
                    Some((i, tp, d)) => {
                        if d > 1.0 {
                            let dv = tp - sh.pos;
                            sh.pos = crate::engine::collision::move_circle(map, sh.pos, dv * (2.3 * dt / d.max(0.01)), 0.25);
                        } else if sh.hit_cd <= 0.0 {
                            // pukulan ringan, tidak terlalu sakit
                            self.players[i].health -= 3.0;
                            sh.hit_cd = 1.2;
                        }
                        if sh.stamina <= 0.0 {
                            sh.mode = ShopMode::Return;
                            say = Some("Penjaga toko kecapekan dan kembali ke mejanya.".to_string());
                        }
                    }
                    None => sh.mode = ShopMode::Return,
                }
            }
            ShopMode::Return => {
                sh.stamina = (sh.stamina + 8.0 * dt).min(100.0);
                let dv = home - sh.pos;
                let d = dv.len();
                if d < 0.35 {
                    sh.mode = ShopMode::Behind;
                    sh.pos = home;
                    sh.anger = 0.25;
                } else {
                    sh.pos = crate::engine::collision::move_circle(map, sh.pos, dv * (1.7 * dt / d), 0.25);
                }
            }
            ShopMode::Resign => {
                sh.resign_t += dt;
                sh.pos = crate::engine::collision::move_circle(map, sh.pos, V2::new(0.0, -1.7 * dt), 0.25);
                if sh.resign_t > 2.6 {
                    sh.variant = (sh.variant + 1) % 5;
                    sh.mode = ShopMode::Behind;
                    sh.pos = home;
                    sh.anger = 0.0;
                    sh.hits = 0.0;
                    sh.resign_t = 0.0;
                    sh.stamina = 100.0;
                    say = Some("Penjaga toko baru datang menggantikan!".to_string());
                }
            }
        }
        self.shop = sh;
        if let Some(t) = say {
            self.note(None, t);
        }
    }

    pub fn location_map(&self) -> Map {
        match self.location {
            Location::Ship => crate::planets::ship_map(),
            Location::Planet(p) => {
                let mut m = p.map();
                if let Some(s) = self.ship_pos {
                    m.ship = Some((s.x, s.y, self.ship_heading));
                }
                m
            }
        }
    }
}
