//! Perekat: menu -> permainan, kontrol, render, panel, jaringan, audio.
use crate::aliens::{combat, AiState};
use crate::common::{angle_diff, seed_now, V2};
use crate::economy::inventory::{fist, Category, ItemKind, WeaponDef};
use crate::engine::collision::line_clear;
use crate::engine::lander;
use crate::engine::audio::{Audio, Sfx};
use crate::engine::camera::Camera;
use crate::engine::particles::Particles;
use crate::engine::models;
use crate::engine::models::{Pose, StationFx};
use crate::engine::renderer::{HandState, Held, Renderer, ShipFx, SpaceView, SpriteDraw};
use crate::multiplayer::client::{Client, Conn};
use crate::multiplayer::lan::LanScanner;
use crate::multiplayer::network::local_ip;
use crate::multiplayer::protocol::PORT;
use crate::multiplayer::server::Server;
use crate::planets::{self, Location, Map, PlanetId};
use crate::player::equipment::effects;
use crate::player::interaction::{self, Target};
use crate::player::movement;
use crate::player::WEAPON_SLOTS;
use crate::save::save_manager;
use crate::ui::hotbar::HotbarUi;
use crate::ui::hud::{self, HudInfo};
use crate::ui::main_menu::{self, MenuAction, MenuScene, MenuState};
use crate::ui::mobile_controls::{ControlState, Controls};
use crate::ui::settings::{self, Settings};
use crate::ui::{self, inventory_ui, kitchen_ui, marketplace_ui, ship_ui, Panel, PanelState};
use crate::world::{Cmd, Event, ShopMode, World};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Single,
    Host,
    Client,
}

pub struct Game {
    settings: Settings,
    menu: MenuState,
    in_game: bool,
    role: Role,
    world: World,
    my_id: u32,
    map: Map,
    map_loc: Location,
    /// peta lokasi dunia untuk simulasi host (bisa beda dari yang sedang dilihat)
    sim_map: Map,
    sim_loc: Location,
    board_cd: f32,
    sim_ship: Option<(u32, u32, u32)>,
    last_heading: f32,
    /// animasi perjalanan: sedang terbang, sisa waktu mendarat, dilewati pemain
    travel_seen: bool,
    land_t: f32,
    flight_skip: bool,
    outside: u8,
    cam_yaw: f32,
    cam_override: Option<Camera>,
    drive_cd: f32,
    elev_y: f32,
    roll: [f32; 2],
    last_ship: Option<V2>,
    controls: Controls,
    audio: Audio,
    particles: Particles,
    panel: PanelState,
    skip_tap: bool,
    paused: bool,
    pause_settings: bool,
    notices: Vec<(String, f32)>,
    scan_on: bool,
    flash: f32,
    last_health: f32,
    time: f32,
    server: Option<Server>,
    client: Option<Client>,
    scanner: Option<LanScanner>,
    host_ip: String,
    step_timer: f32,
    growl_timer: f32,
    warn_timer: f32,
    renderer: Renderer,
    hotbar: HotbarUi,
    /// kemiringan pandang vertikal (tan; + = menengadah), hanya lokal
    pitch: f32,
    aim_lock: Option<u32>,
    aim_t: f32,
    swing_t: f32,
    swing_dur: f32,
    flash_t: f32,
    hit_marker: f32,
    tracer: f32,
    spread: f32,
    /// (id pemain, posisi terakhir, sisa waktu dianggap bergerak) untuk animasi pemain lain
    prev_pos: Vec<(u32, V2, f32)>,
    sweep_prev: f32,
    jump_y: f32,
    jump_v: f32,
    crouch: bool,
    crouch_f: f32,
    button_t: f32,
    door_anim: f32,
    lever: f32,
    slam_prev: f32,
}

/// Model untuk barang yang tergeletak.
fn item_look(k: ItemKind) -> (u8, f32) {
    use crate::economy::inventory::ItemKind as K;
    match (k, k.def().cat) {
        (K::MedKit, _) => (models::S_MEDKIT, 0.4),
        (K::OxygenCanister, _) => (models::S_CANISTER, 0.45),
        (_, Category::Minerals) => (models::S_CRYSTAL, 0.55),
        (_, Category::Materials) | (_, Category::Food) => (models::S_JAR, 0.45),
        _ => (models::S_CRATE, 0.45),
    }
}

impl Game {
    pub async fn new() -> Game {
        let settings = save_manager::load_settings();
        let audio = Audio::load().await;
        let mut g = Game {
            settings,
            menu: MenuState::new(),
            in_game: false,
            role: Role::Single,
            world: World::new(1),
            my_id: 0,
            map: planets::ship_map(),
            map_loc: Location::Ship,
            sim_map: planets::ship_map(),
            sim_loc: Location::Ship,
            board_cd: 0.0,
            sim_ship: None,
            last_heading: 0.0,
            travel_seen: false,
            land_t: 0.0,
            flight_skip: false,
            outside: 0,
            cam_yaw: 0.0,
            cam_override: None,
            drive_cd: 0.0,
            elev_y: 0.0,
            roll: [0.0; 2],
            last_ship: None,
            controls: Controls::new(),
            audio,
            particles: Particles::new(),
            panel: PanelState::new(),
            skip_tap: false,
            paused: false,
            pause_settings: false,
            notices: Vec::new(),
            scan_on: false,
            flash: 0.0,
            last_health: 100.0,
            time: 0.0,
            server: None,
            client: None,
            scanner: None,
            host_ip: String::new(),
            step_timer: 0.0,
            growl_timer: 0.0,
            warn_timer: 0.0,
            renderer: Renderer::new(),
            hotbar: HotbarUi::new(),
            pitch: 0.0,
            aim_lock: None,
            aim_t: 0.0,
            swing_t: 0.0,
            swing_dur: 0.4,
            flash_t: 0.0,
            hit_marker: 0.0,
            tracer: 0.0,
            spread: 0.0,
            prev_pos: Vec::new(),
            sweep_prev: 0.0,
            jump_y: 0.0,
            jump_v: 0.0,
            crouch: false,
            crouch_f: 0.0,
            button_t: 0.0,
            door_anim: 0.0,
            lever: 0.0,
            slam_prev: 0.0,
        };
        g.refresh_slots();
        g
    }

    fn refresh_slots(&mut self) {
        for i in 0..3 {
            self.menu.slots[i] = save_manager::slot_info(i);
        }
    }

    fn push_notice(&mut self, t: String) {
        self.notices.push((t, 6.0));
        if self.notices.len() > 6 {
            self.notices.remove(0);
        }
    }

    pub fn frame(&mut self, dt: f32) {
        self.time += dt;
        // sentuhan dibersihkan sekali per frame (ketukan singkat tidak boleh hilang)
        ui::input_begin();
        let tap = ui::tap();
        self.network(dt);
        // game ini landscape: bila layar sempat portrait, minta putar perangkat
        if screen_height() > screen_width() {
            clear_background(BLACK);
            let k = (screen_width() / 360.0).max(0.5);
            ui::text_c("Putar perangkat ke LANDSCAPE", screen_width() * 0.5, screen_height() * 0.46, 17.0 * k, WHITE);
            ui::text_c("(mendatar) untuk bermain", screen_width() * 0.5, screen_height() * 0.52, 14.0 * k, ui::c_dim());
            return;
        }
        if self.in_game {
            self.game_frame(dt, tap);
        } else {
            let idx = 0;
            self.audio.update(idx, &self.settings);
            self.menu_frame(tap);
        }
    }

    // ------------------------------------------------------------------ jaringan
    fn network(&mut self, dt: f32) {
        if let Some(s) = self.server.as_mut() {
            s.poll(&mut self.world, dt);
        }
        let mut evs: Vec<String> = Vec::new();
        let mut reject: Option<String> = None;
        if let Some(c) = self.client.as_mut() {
            c.poll(&mut self.world, dt, &mut evs);
            if let Some(id) = c.my_id {
                self.my_id = id;
            }
            if let Conn::Rejected(r) = &c.status {
                reject = Some(r.clone());
            }
        }
        if let Some(r) = reject {
            self.leave_network();
            self.in_game = false;
            self.menu.msg = r;
            self.menu.scene = MenuScene::Multi;
        }
        for e in evs {
            self.push_notice(e);
        }
        if let Some(sc) = self.scanner.as_mut() {
            sc.poll(dt);
            self.menu.servers = sc.found.iter().map(|s| (format!("{} ({} pemain) {}", s.name, s.players, s.addr), s.addr.to_string())).collect();
        }
        if self.role != Role::Client {
            let evs: Vec<Event> = self.world.events.drain(..).collect();
            if let Some(s) = self.server.as_ref() {
                s.send_events(&evs);
            }
            for e in evs {
                if e.to.is_none() || e.to == Some(self.my_id) {
                    self.push_notice(e.text);
                }
            }
        } else {
            self.world.events.clear();
        }
        // lobi
        if !self.in_game && self.menu.scene == MenuScene::Lobby {
            let my = self.my_id;
            self.menu.lobby_players = self.world.players.iter().map(|p| format!("{}{}", p.name, if p.id == my { " (Anda)" } else { "" })).collect();
            self.menu.lobby_info = match self.role {
                Role::Host => format!("LOBI {} | IP {}:{} | {} pemain", self.world.lobby_id, self.host_ip, PORT, self.world.players.len()),
                _ => match self.client.as_ref().map(|c| c.status.clone()) {
                    Some(Conn::Connected) => format!("Terhubung ke lobi {}", self.world.lobby_id),
                    Some(Conn::Reconnecting) => "Menyambung ulang...".to_string(),
                    _ => "Menyambung ke host...".to_string(),
                },
            };
            if self.role == Role::Client && self.world.started && self.client.as_ref().map_or(false, |c| c.my_id.is_some()) {
                self.begin();
            }
        }
    }

    fn leave_network(&mut self) {
        if let Some(c) = self.client.as_ref() {
            c.leave();
        }
        self.client = None;
        self.server = None;
        self.scanner = None;
        self.role = Role::Single;
    }

    // ------------------------------------------------------------------ menu
    fn menu_frame(&mut self, tap: Option<Vec2>) {
        self.draw_menu_world();
        if let Some(a) = main_menu::draw(&mut self.menu, &mut self.settings, tap) {
            self.handle_menu(a);
        }
    }

    fn begin(&mut self) {
        self.in_game = true;
        self.paused = false;
        self.pause_settings = false;
        self.panel.panel = Panel::None;
        self.notices.clear();
        self.scan_on = false;
        self.flash = 0.0;
        self.sim_map = self.world.location_map();
        self.sim_loc = self.world.location;
        self.map_loc = self.view_loc();
        self.map = self.view_map();
        self.outside = 0;
        self.sim_ship = None;
        self.travel_seen = false;
        self.land_t = 0.0;
        self.renderer.tracks.clear();
        self.controls.release();
        self.pitch = 0.0;
        self.aim_lock = None;
        self.aim_t = 0.0;
        self.swing_t = 0.0;
        self.flash_t = 0.0;
        self.hit_marker = 0.0;
        self.tracer = 0.0;
        self.prev_pos.clear();
    }

    fn start_game(&mut self, world: World, id: u32, role: Role) {
        self.world = world;
        self.my_id = id;
        self.role = role;
        self.begin();
    }

    fn handle_menu(&mut self, a: MenuAction) {
        let name = self.settings.name.clone();
        let online = matches!(a, MenuAction::HostOnline);
        match a {
            MenuAction::NewGame => {
                let mut w = World::new(seed_now());
                let id = w.add_player(&name);
                w.started = true;
                w.note(None, "Selamat datang! Beli perlengkapan di Marketplace, lalu terbang lewat Cockpit.");
                self.start_game(w, id, Role::Single);
            }
            MenuAction::Continue(slot) => match save_manager::load(slot) {
                Ok(mut w) => {
                    w.players.truncate(1);
                    if w.players.is_empty() {
                        w.add_player(&name);
                    }
                    let id = w.players[0].id;
                    // tata letak peta bisa berubah antar versi: jangan muncul di dalam dinding
                    let map = w.location_map();
                    for p in w.players.iter_mut() {
                        p.aboard = false;
                        if crate::engine::collision::blocked(&map, p.pos, 0.22) {
                            p.pos = if w.location == Location::Ship { crate::world::SHIP_SPAWN } else { map.spawn };
                        }
                    }
                    w.started = true;
                    w.events.clear();
                    self.start_game(w, id, Role::Single);
                    self.push_notice("Save dimuat".to_string());
                }
                Err(e) => self.menu.msg = e,
            },
            MenuAction::HostLan | MenuAction::HostOnline => {
                match Server::start(&name) {
                    Ok(s) => {
                        let mut w = World::new(seed_now());
                        let id = w.add_player(&name);
                        self.world = w;
                        self.my_id = id;
                        self.role = Role::Host;
                        self.server = Some(s);
                        self.host_ip = local_ip();
                        self.menu.is_host = true;
                        self.menu.scene = MenuScene::Lobby;
                        self.menu.msg = if online { "Online: buka/forward port UDP 47777 atau pakai VPN (Tailscale/ZeroTier).".to_string() } else { String::new() };
                        self.refresh_slots();
                    }
                    Err(e) => self.menu.msg = e,
                }
            }
            MenuAction::OpenServers => match LanScanner::new() {
                Ok(s) => {
                    self.scanner = Some(s);
                    self.menu.scene = MenuScene::Servers;
                    self.menu.msg.clear();
                }
                Err(e) => self.menu.msg = e,
            },
            MenuAction::CloseScanner => self.scanner = None,
            MenuAction::JoinAddr(addr) => {
                self.settings.last_addr = addr.clone();
                match Client::connect(&addr, &name) {
                    Ok(c) => {
                        self.client = Some(c);
                        self.scanner = None;
                        self.role = Role::Client;
                        self.world = World::new(1);
                        self.world.players.clear();
                        self.menu.is_host = false;
                        self.menu.scene = MenuScene::Lobby;
                        self.menu.msg.clear();
                    }
                    Err(e) => self.menu.msg = e,
                }
            }
            MenuAction::StartLobby(slot) => {
                if let Some(s) = slot {
                    match save_manager::load(s) {
                        Ok(loaded) => {
                            self.world.company = loaded.company.clone();
                            self.world.time = loaded.time;
                            if let Some(lp) = loaded.players.get(0) {
                                let inv = lp.inv.clone();
                                let id = self.my_id;
                                if let Some(me) = self.world.player_mut(id) {
                                    me.inv = inv;
                                }
                            }
                        }
                        Err(e) => {
                            self.menu.msg = e;
                            return;
                        }
                    }
                }
                self.world.started = true;
                self.world.location = Location::Ship;
                self.begin();
            }
            MenuAction::LeaveLobby => {
                self.leave_network();
                self.menu.scene = MenuScene::Multi;
                self.menu.lobby_players.clear();
            }
            MenuAction::SettingsDone => save_manager::save_settings(&self.settings),
            MenuAction::Exit => std::process::exit(0),
        }
    }

    fn quit_to_menu(&mut self) {
        self.leave_network();
        self.in_game = false;
        self.paused = false;
        self.menu.scene = MenuScene::Main;
        self.menu.lobby_players.clear();
        self.refresh_slots();
    }

    // ------------------------------------------------------------------ permainan
    fn cmd(&mut self, c: Cmd) {
        if self.role == Role::Client {
            if let Some(cl) = self.client.as_ref() {
                cl.send_cmd(c);
            }
        } else {
            let id = self.my_id;
            self.world.exec(id, c);
        }
    }

    fn open_panel(&mut self, p: Panel, tab: usize) {
        self.panel.open(p, tab);
        self.skip_tap = true;
        self.audio.sfx(Sfx::Blip, &self.settings);
    }

    fn do_interact(&mut self, t: Target) {
        match t {
            Target::Station(c) => match c {
                'C' => self.open_panel(Panel::Cockpit, 0),
                'G' => self.open_panel(Panel::Storage, 0),
                'F' => self.open_panel(Panel::Processing, 0),
                'B' => {
                    self.open_panel(Panel::Processing, 0);
                    self.panel.lab_only = true;
                }
                'K' => self.open_panel(Panel::Market, 0),
                'D' => {
                    self.cmd(Cmd::Door);
                    self.button_t = 1.0;
                }
                'M' => self.open_panel(Panel::Missions, 0),
                'E' => self.open_panel(Panel::Inventory, 1),
                'U' => self.open_panel(Panel::Upgrades, 0),
                'R' => self.open_panel(Panel::Rest, 0),
                'P' => {
                    if self.world.location == Location::Ship {
                        self.push_notice("Pintu terkunci: pesawat di orbit".to_string());
                    } else if !self.world.door_open {
                        self.cmd(Cmd::Door);
                    } else {
                        self.cmd(Cmd::Disembark);
                    }
                }
                _ => {}
            },
            Target::Ground(id) => {
                self.cmd(Cmd::Pickup(id));
                self.audio.sfx(Sfx::Pickup, &self.settings);
            }
        }
    }

    fn aboard(&self) -> bool {
        self.world.player(self.my_id).map_or(false, |p| p.aboard)
    }

    /// Lokasi yang dilihat pemain ini.
    fn view_loc(&self) -> Location {
        if self.aboard() {
            Location::Ship
        } else {
            self.world.location
        }
    }

    fn view_map(&self) -> Map {
        if self.aboard() {
            planets::ship_map()
        } else {
            self.world.location_map()
        }
    }

    /// Salinan dunia berisi hanya hal yang ada di sisi pemain ini (dalam / luar pesawat).
    fn view_world(&self) -> World {
        let aboard = self.aboard();
        let mut v = self.world.clone();
        v.players.retain(|p| p.id == self.my_id || p.aboard == aboard);
        if aboard {
            v.location = Location::Ship;
            v.aliens.clear();
            v.ground.clear();
        }
        v
    }

    fn on_location_change(&mut self) {
        self.map_loc = self.view_loc();
        self.map = self.view_map();
        self.aim_lock = None;
        self.aim_t = 0.0;
        self.prev_pos.clear();
        self.scan_on = false;
        self.panel.panel = Panel::None;
    }

    fn game_frame(&mut self, dt: f32, tap: Option<Vec2>) {
        if self.role != Role::Client && !(self.role == Role::Single && self.paused) {
            self.world.step(dt, &self.sim_map);
        }
        let ship_cell = self.world.ship_pos.map(|p| (p.x.to_bits(), p.y.to_bits(), self.world.ship_heading.to_bits()));
        if self.world.location != self.sim_loc || ship_cell != self.sim_ship {
            if self.world.location != self.sim_loc {
                self.renderer.tracks.clear();
            }
            self.sim_loc = self.world.location;
            self.sim_ship = ship_cell;
            self.sim_map = self.world.location_map();
            if !self.aboard() {
                self.map = self.view_map();
            }
        }
        // jejak dan putaran roda (lokal di tiap perangkat)
        if let (Some(now), Some(old)) = (self.world.ship_pos, self.last_ship) {
            let d = now.dist(old);
            // maju/mundur + selisih kiri/kanan saat berbelok
            let h = self.world.ship_heading;
            let turn = (h - self.last_heading) * 1.6;
            let step = if (now - old).x * h.cos() + (now - old).y * h.sin() < 0.0 { -d } else { d };
            if d < 2.0 && turn.abs() < 2.0 {
                self.roll[0] += step + turn;
                self.roll[1] += step - turn;
            }
            if d > 0.001 && self.renderer.tracks.last().map_or(true, |t| V2::new(t[0], t[1]).dist(now) > 0.5) {
                self.renderer.tracks.push([now.x, now.y, self.world.ship_heading]);
                if self.renderer.tracks.len() > 90 {
                    self.renderer.tracks.remove(0);
                }
            }
        }
        self.last_ship = self.world.ship_pos;
        self.last_heading = self.world.ship_heading;
        self.board_cd = (self.board_cd - dt).max(0.0);
        if self.view_loc() != self.map_loc {
            self.on_location_change();
        }
        for n in self.notices.iter_mut() {
            n.1 -= dt;
        }
        self.notices.retain(|n| n.1 > 0.0);

        let pi = match self.world.players.iter().position(|p| p.id == self.my_id) {
            Some(i) => i,
            None => {
                clear_background(BLACK);
                let k = ui::u();
                ui::text_c("Menyambung ke host...", screen_width() * 0.5, screen_height() * 0.45, 22.0 * k, WHITE);
                let r = Rect::new(screen_width() * 0.5 - 70.0 * k, screen_height() * 0.55, 140.0 * k, 32.0 * k);
                if ui::button(r, "Batal", tap, true) {
                    self.quit_to_menu();
                }
                return;
            }
        };
        let fx = effects(&self.world.players[pi].inv, &self.world.company.ship.upgrades);
        let alive = self.world.players[pi].alive;
        let overlay = self.panel.panel != Panel::None || self.paused;

        let blocked = if overlay { Vec::new() } else { self.hotbar.blocked() };
        let sens_y = self.settings.sens_y * if self.settings.invert_y { -1.0 } else { 1.0 };
        let cs: ControlState = if !overlay {
            self.controls.update(self.settings.sensitivity, sens_y, self.settings.control_scale, dt, &blocked)
        } else {
            self.controls.release();
            ControlState::default()
        };
        if cs.pause {
            self.paused = true;
        }
        if cs.inventory {
            self.open_panel(Panel::Inventory, 0);
        }
        if cs.equipment {
            self.open_panel(Panel::Inventory, 1);
        }
        if cs.scanner {
            self.scan_on = !self.scan_on;
        }

        if self.flight_frame(pi, dt, tap) {
            return;
        }

        if self.outside > 0 {
            self.outside_frame(pi, cs, dt);
            return;
        }

        let mut moved = false;
        let mut target: Option<Target> = None;
        if alive && !overlay {
            // lompat & jongkok (tinggi mata); jongkok memperlambat dan melarang lari
            if cs.crouch {
                self.crouch = !self.crouch;
            }
            if cs.jump && self.jump_y <= 0.0 && !self.crouch {
                self.jump_v = 3.8;
            }
            let mv_scaled = if self.crouch { cs.mv * 0.5 } else { cs.mv };
            let ramp = self.ramp_ready();
            moved = movement::apply(&mut self.world.players[pi], &self.map, mv_scaled, cs.look, cs.sprint && !self.crouch, dt, &fx, ramp);
            if cs.flashlight {
                let on = !self.world.players[pi].flashlight;
                self.world.players[pi].flashlight = on;
                self.audio.sfx(Sfx::Blip, &self.settings);
            }
            // pandangan vertikal
            self.pitch = (self.pitch - cs.look_y).clamp(-0.5, 0.5);
            self.hotbar_keys(pi);
            let want_attack = cs.attack || (cs.attack_held && self.world.players[pi].atk_cd <= 0.0 && self.swing_t <= 0.0);
            if want_attack {
                self.do_attack(pi, fx.stun);
            }
            self.aim_follow(pi, dt, cs.look);
            // sampai di puncak tangga: masuk ke pesawat
            if ramp && self.board_cd <= 0.0 && lander::at_door(&self.map, self.world.players[pi].pos) {
                self.board_cd = 0.6;
                if let Some(c) = self.client.as_ref() {
                    c.send_input_now(&self.world.players[pi]);
                }
                self.cmd(Cmd::Board);
            }
            let pos = self.world.players[pi].pos;
            if self.aboard() && self.world.door_open && self.world.location != Location::Ship && self.board_cd <= 0.0 {
                let door = self.map.stations.iter().find(|s| s.0 == 'P').map(|s| s.1);
                if door.map_or(false, |d| pos.x <= d.x && (pos.y - d.y).abs() < 0.48) {
                    self.board_cd = 1.0;
                    if let Some(c) = self.client.as_ref() {
                        c.send_input_now(&self.world.players[pi]);
                    }
                    self.cmd(Cmd::Disembark);
                }
            }
            // barang planet tidak bisa diambil dari dalam pesawat
            let ground: &[_] = if self.aboard() { &[] } else { &self.world.ground };
            target = interaction::find(&self.map, ground, pos);
            if cs.interact {
                if let Some(t) = target {
                    self.do_interact(t);
                }
            }
        } else {
            self.world.players[pi].sprinting = false;
        }
        if moved {
            self.step_timer -= dt;
            if self.step_timer <= 0.0 {
                self.audio.sfx(Sfx::Step, &self.settings);
                self.step_timer = if self.world.players[pi].sprinting { 0.28 } else { 0.45 };
            }
        }

        // kirim input ke host
        if let Some(c) = self.client.as_mut() {
            let p = &self.world.players[pi];
            c.send_input(p, dt);
        }

        // efek damage / peringatan
        let hp = self.world.players[pi].health;
        if hp < self.last_health - 0.5 {
            self.flash = 0.6;
            self.audio.sfx(Sfx::Hit, &self.settings);
        }
        self.last_health = hp;
        self.flash = (self.flash - dt).max(0.0);
        if let Location::Planet(_) = self.map_loc {
            self.growl_timer -= dt;
            self.warn_timer -= dt;
            let ppos = self.world.players[pi].pos;
            let near = self.world.aliens.iter().any(|a| matches!(a.state, AiState::Chase | AiState::Attack | AiState::Detect) && a.pos.dist(ppos) < 9.0);
            if near && self.growl_timer <= 0.0 {
                self.audio.sfx(Sfx::Growl, &self.settings);
                self.growl_timer = 3.0;
            }
            if self.world.players[pi].oxygen < 25.0 && self.warn_timer <= 0.0 {
                self.audio.sfx(Sfx::Warn, &self.settings);
                self.warn_timer = 2.5;
            }
        }
        let amb = match self.map_loc {
            Location::Ship => 0,
            Location::Planet(p) => p.index() + 1,
        };
        self.audio.update(amb, &self.settings);

        // animasi pintu pesawat, tombol, tuas kokpit, dan penjaga toko
        let planet_now = matches!(self.world.location, Location::Planet(_));
        let door_target = if planet_now && self.world.door_open { 1.0f32 } else { 0.0 };
        if !planet_now {
            self.door_anim = 0.0;
        }
        let dd = door_target - self.door_anim;
        self.door_anim += dd.signum() * (dt * 0.45).min(dd.abs());
        self.button_t = (self.button_t - dt * 3.0).max(0.0);
        let lever_target = if self.world.company.ship.travel.is_some() { 1.0f32 } else { 0.0 };
        self.lever += (lever_target - self.lever) * (dt * 2.5).min(1.0);
        if self.slam_prev < 0.45 && self.world.shop.slam >= 0.45 {
            self.audio.sfx(Sfx::Hit, &self.settings);
        }
        self.slam_prev = self.world.shop.slam;
        self.renderer.ship_fx = self.ship_fx();
        self.renderer.station_fx = StationFx {
            lever: self.lever,
            shop_anger: self.world.shop.anger,
            shop_slam: self.world.shop.slam,
            shop_away: self.world.shop.mode != ShopMode::Behind,
            shop_look: [0.0, 0.0],
            shop_variant: self.world.shop.variant,
            door: self.door_anim,
        };
        // fisika lompat dan transisi jongkok
        if self.jump_v != 0.0 || self.jump_y > 0.0 {
            self.jump_v -= 11.0 * dt;
            self.jump_y += self.jump_v * dt;
            if self.jump_y <= 0.0 {
                self.jump_y = 0.0;
                self.jump_v = 0.0;
            }
        }
        let crouch_target = if self.crouch { 1.0 } else { 0.0 };
        self.crouch_f += (crouch_target - self.crouch_f) * (dt * 10.0).min(1.0);
        // suara sonar radar tiap satu putaran sapuan
        if self.scan_on {
            let ph = (self.time / 4.0).fract();
            if ph < self.sweep_prev {
                self.audio.sfx(Sfx::Blip, &self.settings);
            }
            self.sweep_prev = ph;
        }
        // animasi serangan & penanda
        self.swing_t = (self.swing_t - dt).max(0.0);
        self.flash_t = (self.flash_t - dt).max(0.0);
        self.hit_marker = (self.hit_marker - dt).max(0.0);
        self.tracer = (self.tracer - dt).max(0.0);
        self.spread = (self.spread - dt * 4.0).max(0.0);

        // ---------------- gambar
        clear_background(BLACK);
        // gambar hanya isi sisi pemain ini, lalu kembalikan dunia asli
        let view = self.view_world();
        let real = std::mem::replace(&mut self.world, view);
        let pi_view = self.world.players.iter().position(|p| p.id == self.my_id).unwrap_or(0);
        self.draw_scene(pi_view, &fx, dt);
        let wind = match self.map_loc {
            Location::Planet(p) => p.def().wind,
            Location::Ship => 0.0,
        };
        let tint = match self.map_loc {
            Location::Planet(p) => p.def().atm.fog,
            Location::Ship => [120, 160, 200],
        };
        self.particles.update(dt, self.settings.particle_count(), wind);
        self.particles.draw(tint);

        let aim_hit = self.aim_on_alien(pi_view);
        let prompt = target.map(|t| match t {
            Target::Station('P') if real.location == Location::Ship => "Pintu terkunci (di orbit)".to_string(),
            Target::Station('P') if !real.door_open => "Buka pintu pesawat".to_string(),
            Target::Station('P') => "Turun lewat tangga".to_string(),
            t => interaction::prompt(t, &self.world.ground, self.world.location),
        });
        let net = match self.client.as_ref().map(|c| c.status.clone()) {
            Some(Conn::Reconnecting) => Some("Koneksi putus - menyambung ulang...".to_string()),
            _ => None,
        };
        {
            let me = &self.world.players[pi_view];
            let info = HudInfo {
                world: &self.world,
                me,
                map: &self.map,
                prompt,
                notices: &self.notices,
                scan_on: self.scan_on,
                lang: self.settings.language,
                fx,
                flash: self.flash,
                net,
                pitch: self.pitch,
                aim_hit,
                hit_marker: self.hit_marker,
                tracer: self.tracer,
                spread: self.spread,
                time: self.time,
            };
            hud::draw(&info);
        }
        self.world = real;
        if !overlay {
            self.controls.draw(self.settings.control_scale);
            if alive {
                let hcmds = self.hotbar.run(&self.world.players[pi], tap);
                for c in hcmds {
                    self.cmd(c);
                }
            }
        }
        self.draw_panels(tap);
        if self.paused {
            self.draw_pause(tap);
        }
    }

    /// Latar menu: pemandangan Mars 3D yang berputar pelan.
    fn draw_menu_world(&mut self) {
        let planet = PlanetId::Mars;
        let map = planet.map();
        let cam = Camera { pos: map.spawn + V2::new(2.0, 0.0), angle: -0.5 + (self.time * 0.07).sin() * 0.6, pitch: 0.0, dy: 0.0 };
        let sp = [SpriteDraw { pos: cam.pos + V2::from_angle(-0.25) * 4.2, shape: 1, color: [190, 80, 50], eye: [255, 220, 60], size: 0.85, lift: 0.0, yaw: -0.25 + std::f32::consts::PI, pose: Pose::default(), fall: 0.0 }];
        let height = self.settings.render_height();
        self.renderer.render(&map, &cam, &planet.def().atm, &sp, false, 8.0, self.time, height, false);
    }

    /// Senjata terpilih -> model tangan.
    fn held_of(kind: Option<ItemKind>) -> Held {
        match kind {
            Some(ItemKind::PlasmaBlade) => Held::Blade,
            Some(ItemKind::ShockBaton) => Held::Baton,
            Some(ItemKind::PowerHammer) => Held::Hammer,
            Some(ItemKind::PulsePistol) => Held::Pistol,
            Some(ItemKind::PlasmaRifle) => Held::Rifle,
            Some(ItemKind::ScatterCannon) => Held::Cannon,
            _ => Held::Torch,
        }
    }

    /// Senjata yang sedang dipegang pemain `pi` (tangan kosong = tinju).
    fn weapon_of(&self, pi: usize, stun: bool) -> WeaponDef {
        let p = &self.world.players[pi];
        match p.current_weapon() {
            Some((_, w)) => w,
            None => {
                if stun && p.stun_cd <= 0.0 {
                    WeaponDef { ranged: true, dmg: 25.0, range: 7.0, cone: 0.4, cd: 0.7, stun: 3.5, targets: 1 }
                } else {
                    fist()
                }
            }
        }
    }

    /// Tombol angka 1-0 memilih slot hotbar, Q mengganti senjata (desktop).
    fn hotbar_keys(&mut self, pi: usize) {
        let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4, KeyCode::Key5, KeyCode::Key6, KeyCode::Key7, KeyCode::Key8, KeyCode::Key9, KeyCode::Key0];
        for (i, kc) in keys.iter().enumerate() {
            if is_key_pressed(*kc) {
                let (sel, item) = {
                    let p = &self.world.players[pi];
                    (p.hot_sel, p.hot_item(i))
                };
                let use_it = sel == i && item.is_some();
                match (use_it, item) {
                    (true, Some(ItemKind::RescueRope)) => self.cmd(Cmd::Rescue),
                    (true, Some(ItemKind::GrapplingHook)) => self.cmd(Cmd::Grapple),
                    (true, Some(k)) if matches!(k, ItemKind::MedKit | ItemKind::OxygenCanister) => self.cmd(Cmd::Use(k)),
                    _ => self.cmd(Cmd::SelectHot(i)),
                }
            }
        }
        if is_key_pressed(KeyCode::Q) {
            let next = {
                let p = &self.world.players[pi];
                let start = if p.weapon_sel < WEAPON_SLOTS { p.weapon_sel + 1 } else { 0 };
                let mut n = 99usize;
                for j in start..WEAPON_SLOTS {
                    if p.weapon_item(j).is_some() {
                        n = j;
                        break;
                    }
                }
                n
            };
            self.cmd(Cmd::SelectWeapon(next));
        }
    }

    /// Alien terbaik untuk dibidik otomatis: paling dekat dengan arah pandang, tanpa terhalang dinding.
    fn best_aim(&self, pos: V2, angle: f32, range: f32) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (i, a) in self.world.aliens.iter().enumerate() {
            if a.state == AiState::Dead || a.hidden {
                continue;
            }
            let rel = a.pos - pos;
            let d = rel.len();
            if d > range * 1.1 {
                continue;
            }
            let diff = if d < 0.6 { 0.0 } else { angle_diff(rel.y.atan2(rel.x), angle).abs() };
            if diff > 1.0 {
                continue;
            }
            if d > 1.0 && !line_clear(&self.map, pos, a.pos) {
                continue;
            }
            let score = diff + d * 0.02;
            if best.map_or(true, |b| score < b.1) {
                best = Some((i, score));
            }
        }
        best.map(|b| b.0)
    }

    /// Serang: animasi, bidik otomatis, lalu perintah ke dunia.
    fn do_attack(&mut self, pi: usize, stun_dev: bool) {
        let wd = self.weapon_of(pi, stun_dev);
        let (atk_cd, pos) = {
            let p = &self.world.players[pi];
            (p.atk_cd, p.pos)
        };
        let using_stun = self.world.players[pi].current_weapon().is_none() && stun_dev && self.world.players[pi].stun_cd <= 0.0;
        if !using_stun && atk_cd > 0.0 {
            return;
        }
        let on_planet = matches!(self.map_loc, Location::Planet(_));
        // bidik otomatis: putar pandangan ke alien terdekat saat menyerang
        if on_planet && self.settings.auto_aim {
            let angle = self.world.players[pi].angle;
            if let Some(i) = self.best_aim(pos, angle, wd.range) {
                let (tp, size, id) = {
                    let a = &self.world.aliens[i];
                    (a.pos, a.species().size, a.id)
                };
                let rel = tp - pos;
                self.world.players[pi].angle = rel.y.atan2(rel.x);
                let d = rel.len().max(0.5);
                self.pitch = (((0.5 * size * 1.3) - 0.66) / d).clamp(-0.5, 0.5);
                self.aim_lock = Some(id);
                self.aim_t = 0.7;
            }
        }
        // animasi pukulan / tembakan
        self.swing_dur = wd.cd.clamp(0.28, 0.6);
        self.swing_t = self.swing_dur;
        self.spread = 1.0;
        self.audio.sfx(Sfx::Blip, &self.settings);
        if wd.ranged {
            self.flash_t = 0.12;
            self.tracer = 0.12;
        }
        let angle = self.world.players[pi].angle;
        let map_opt = if wd.ranged { Some(&self.map) } else { None };
        let hits = combat::find_targets(&self.world.aliens, pos, angle, wd.range, wd.cone, 1, map_opt);
        if on_planet && !hits.is_empty() {
            self.hit_marker = 0.25;
            self.audio.sfx(Sfx::Hit, &self.settings);
        }
        // klien: kirim arah terbaru lebih dulu agar host membidik benar
        if self.role == Role::Client {
            let snapshot = self.world.players[pi].clone();
            if let Some(c) = self.client.as_mut() {
                c.send_input_now(&snapshot);
            }
        }
        self.cmd(Cmd::Attack);
    }

    /// Pandangan mengikuti alien yang dibidik beberapa saat setelah menyerang.
    fn aim_follow(&mut self, pi: usize, dt: f32, user_look: f32) {
        if self.aim_t <= 0.0 {
            self.aim_lock = None;
            return;
        }
        self.aim_t -= dt;
        if user_look.abs() > 0.015 || !self.settings.auto_aim {
            self.aim_lock = None;
            self.aim_t = 0.0;
            return;
        }
        let id = match self.aim_lock {
            Some(i) => i,
            None => return,
        };
        let (pos, ang) = {
            let p = &self.world.players[pi];
            (p.pos, p.angle)
        };
        let target = self.world.aliens.iter().find(|a| a.id == id && a.state != AiState::Dead).map(|a| (a.pos, a.species().size));
        let (tp, size) = match target {
            Some(t) => t,
            None => {
                self.aim_lock = None;
                self.aim_t = 0.0;
                return;
            }
        };
        let rel = tp - pos;
        let d = rel.len().max(0.5);
        let diff = angle_diff(rel.y.atan2(rel.x), ang);
        self.world.players[pi].angle = ang + diff * (1.0 - (-14.0 * dt).exp());
        let want = (((0.5 * size * 1.3) - 0.66) / d).clamp(-0.5, 0.5);
        self.pitch += (want - self.pitch) * (1.0 - (-10.0 * dt).exp());
    }

    /// Apakah titik bidik (tengah layar) tepat di atas alien?
    fn aim_on_alien(&self, pi: usize) -> bool {
        let p = &self.world.players[pi];
        let wd = self.weapon_of(pi, false);
        let range = if wd.ranged { wd.range } else { wd.range + 0.6 };
        for a in &self.world.aliens {
            if a.state == AiState::Dead || a.hidden {
                continue;
            }
            let rel = a.pos - p.pos;
            let d = rel.len();
            if d > range || d < 0.3 {
                continue;
            }
            let size = a.species().size;
            let half = (size * 0.45 / d).atan() + 0.06;
            if angle_diff(rel.y.atan2(rel.x), p.angle).abs() > half {
                continue;
            }
            let elev = ((0.5 * size * 1.3) - 0.66) / d;
            if (elev - self.pitch).abs() > size * 0.7 / d + 0.12 {
                continue;
            }
            if d > 1.0 && !line_clear(&self.map, p.pos, a.pos) {
                continue;
            }
            return true;
        }
        false
    }

    fn draw_scene(&mut self, pi: usize, fx: &crate::player::equipment::Effects, dt: f32) {
        let over = self.cam_override.take();
        let e = self.map.elev_at(self.world.players[pi].pos);
        self.elev_y += (e - self.elev_y) * (dt * 12.0).min(1.0);
        let me = &self.world.players[pi];
        let step_y = if self.world.door_open { lander::height(&self.map, me.pos) } else { 0.0 };
        let cam = Camera { pos: me.pos, angle: me.angle, pitch: self.pitch, dy: self.jump_y - 0.3 * self.crouch_f + step_y + self.elev_y };
        let is_over = over.is_some();
        let cam = over.unwrap_or(cam);
        let atm = match self.world.location {
            Location::Ship => planets::ship::atmosphere(),
            Location::Planet(p) => p.def().atm,
        };
        let face = |from: V2, to: V2| (to.y - from.y).atan2(to.x - from.x);
        let mut sprites: Vec<SpriteDraw> = Vec::new();
        for g in &self.world.ground {
            let (shape, size) = item_look(g.kind);
            sprites.push(SpriteDraw { pos: g.pos, shape, color: g.kind.def().rarity.color(), eye: [255, 255, 255], size, lift: 0.0, yaw: g.id as f32 * 1.3, pose: Pose::default(), fall: 0.0 });
        }
        for a in &self.world.aliens {
            if a.hidden {
                continue;
            }
            let s = a.species();
            let dead = a.state == AiState::Dead;
            let color = if a.stun > 0.0 && !dead { [120, 160, 255] } else { s.color };
            let lift = if s.shape == 4 { 0.15 } else { 0.0 };
            // hadap ke pemain terdekat saat waspada, selain itu ke arah jalannya
            let goal = match a.state {
                AiState::Detect | AiState::Chase | AiState::Attack | AiState::Investigate => {
                    self.world.players.iter().map(|p| p.pos).min_by(|x, y| x.dist(a.pos).total_cmp(&y.dist(a.pos))).unwrap_or(me.pos)
                }
                AiState::Retreat => a.pos + (a.pos - me.pos),
                AiState::Patrol => a.target,
                _ => a.pos + V2::from_angle(a.id as f32 * 2.4),
            };
            let yaw = face(a.pos, goal);
            let fwd = V2::from_angle(yaw);
            let moving = match a.state {
                AiState::Patrol => 0.5,
                AiState::Investigate => 0.6,
                AiState::Retreat => 0.8,
                AiState::Chase => 1.0,
                AiState::Attack => 0.25,
                _ => 0.0,
            };
            let amt = if a.stun > 0.0 || dead { 0.0 } else if a.boost > 0.0 { 1.0 } else { moving };
            // fase langkah dari jarak tempuh: kaki tidak meluncur di tanah
            let walk = a.pos.dot(fwd) * 5.5 / s.size.max(0.4);
            let atk = if a.state == AiState::Attack && a.attack_cd > 0.85 { (((1.3 - a.attack_cd) / 0.45) * std::f32::consts::PI).sin().max(0.0) } else { 0.0 };
            let hurt = (a.hurt / combat::HURT_TIME).clamp(0.0, 1.0);
            let fall = if dead { (a.dead_t / 0.5).clamp(0.0, 1.0) } else { 0.0 };
            // lima model lama masing-masing untuk satu spesies, sisanya model sendiri
            let shape = match a.sp {
                i @ 0..=2 => i as u8,
                3 => 4,
                6 => 3,
                i => 40 + i as u8,
            };
            sprites.push(SpriteDraw { pos: a.pos, shape, color, eye: s.eye, size: s.size, lift, yaw, pose: Pose { walk, amt, atk, hurt }, fall });
        }
        // penjaga toko yang keluar dari mejanya
        if matches!(self.world.location, Location::Ship) && self.world.shop.mode != ShopMode::Behind {
            let sh = &self.world.shop;
            let home = self.map.stations.iter().find(|s| s.0 == 'K').map(|s| s.1).unwrap_or(sh.pos);
            let target = match sh.mode {
                ShopMode::Chase => self.world.players.iter().filter(|p| p.alive).map(|p| p.pos).min_by(|x, y| x.dist(sh.pos).total_cmp(&y.dist(sh.pos))).unwrap_or(home),
                ShopMode::Return => home,
                _ => sh.pos + V2::new(0.0, -1.0),
            };
            let yaw = face(sh.pos, target);
            let fwd = V2::from_angle(yaw);
            let atk = if sh.hit_cd > 0.9 { (((1.2 - sh.hit_cd) / 0.3) * std::f32::consts::PI).sin().max(0.0) } else { 0.0 };
            let amt = if sh.mode == ShopMode::Chase { 1.0 } else { 0.7 };
            sprites.push(SpriteDraw { pos: sh.pos, shape: 20, color: [100, 150, 110], eye: [sh.variant, 0, 0], size: 0.75, lift: 0.0, yaw, pose: Pose { walk: sh.pos.dot(fwd) * 5.5 / 0.75, amt, atk, hurt: 0.0 }, fall: 0.0 });
        }
        let mut new_prev: Vec<(u32, V2, f32)> = Vec::new();
        for p in &self.world.players {
            let old = self.prev_pos.iter().find(|q| q.0 == p.id).map(|q| (q.1, q.2));
            let mut timer = old.map_or(0.0, |o| o.1 - dt);
            if let Some(o) = old {
                if o.0.dist(p.pos) > 0.002 {
                    timer = 0.25;
                }
            }
            new_prev.push((p.id, p.pos, timer.max(0.0)));
            if p.id != self.my_id && p.alive {
                let color = [[196, 150, 40], [60, 130, 130], [150, 70, 50], [110, 130, 70]][(p.id % 4) as usize];
                let fwd = V2::from_angle(p.angle);
                let amt = if timer > 0.0 { if p.sprinting { 1.0 } else { 0.6 } } else { 0.0 };
                let pose = Pose { walk: p.pos.dot(fwd) * 5.5 / 0.7, amt, atk: 0.0, hurt: 0.0 };
                sprites.push(SpriteDraw { pos: p.pos, shape: 8, color, eye: [255, 255, 255], size: 0.7, lift: if self.world.door_open { lander::height(&self.map, p.pos) } else { 0.0 }, yaw: p.angle, pose, fall: 0.0 });
            }
        }
        let torch = me.flashlight && me.alive && !is_over;
        let alive = me.alive && !is_over;
        let held = Self::held_of(me.current_weapon().map(|w| w.0));
        let ranged = me.current_weapon().map_or(false, |w| w.1.ranged);
        self.prev_pos = new_prev;

        // pemandangan di luar jendela pesawat
        let sv = match &self.world.company.ship.travel {
            Some(t) => {
                let d = t.to.def();
                let pr = t.progress;
                SpaceView {
                    planet: pr > 0.35,
                    theme: (t.to.index() + 1) as u8,
                    col: d.atm.floor,
                    glow: d.atm.fog,
                    radius: 0.05 + 0.5 * ((pr - 0.35) / 0.65).clamp(0.0, 1.0).powi(2),
                    warp: if pr < 0.85 { 1.0 } else { ((1.0 - pr) / 0.15).clamp(0.0, 1.0) },
                }
            }
            None => {
                let lp = self.world.company.last_planet;
                let d = lp.def();
                SpaceView { planet: true, theme: (lp.index() + 1) as u8, col: d.atm.floor, glow: d.atm.fog, radius: 0.34, warp: 0.0 }
            }
        };
        self.renderer.space = sv;
        let swing = if self.swing_t > 0.0 { (1.0 - self.swing_t / self.swing_dur.max(0.05)).clamp(0.001, 1.0) } else { 0.0 };
        self.renderer.hand = HandState { held, swing, flash: if ranged { (self.flash_t / 0.12).clamp(0.0, 1.0) } else { 0.0 } };
        let height = self.settings.render_height();
        self.renderer.render(&self.map, &cam, &atm, &sprites, torch, fx.light, self.time, height, alive);
    }

    /// Animasi meluncur di luar angkasa lalu mendarat. `true` = layar dipakai animasi.
    fn flight_frame(&mut self, pi: usize, dt: f32, tap: Option<Vec2>) -> bool {
        const LAND_SECS: f32 = 6.0;
        let travel = self.world.company.ship.travel.as_ref().map(|t| (t.progress.clamp(0.0, 1.0), t.to));
        if travel.is_some() && !self.travel_seen {
            self.travel_seen = true;
            self.flight_skip = false;
            self.land_t = 0.0;
            self.outside = 0;
            self.panel.panel = Panel::None;
        }
        if travel.is_none() && self.travel_seen {
            self.travel_seen = false;
            if !self.flight_skip && matches!(self.world.location, Location::Planet(_)) {
                self.land_t = LAND_SECS;
                self.panel.panel = Panel::None;
            }
        }
        if (travel.is_none() && self.land_t <= 0.0) || self.flight_skip || self.paused || self.panel.panel != Panel::None {
            return false;
        }
        if let Some(c) = self.client.as_mut() {
            c.send_input(&self.world.players[pi], dt);
        }
        let (sw, sh, k) = (screen_width(), screen_height(), ui::u());
        let time = get_time() as f32;
        let label = if let Some((pr, to)) = travel {
            let def = to.def();
            // 0..0.65 melesat penuh, sesudahnya mengerem
            let brake = ((pr - 0.65) / 0.35).clamp(0.0, 1.0);
            let speed = 1.0 - 0.93 * brake * (2.0 - brake);
            clear_background(Color::new(0.01, 0.01, 0.04, 1.0));
            // jarak bintang dihitung dari progres agar tidak melompat saat melambat
            let dist = pr.min(0.65) * 9.0 + brake * (1.0 - 0.5 * brake) * 6.3;
            for i in 0..150 {
                let r = |n: f32| ((i as f32 * n).sin() * 43758.547).rem_euclid(1.0);
                let x = (r(12.9) - dist * (0.5 + r(4.1))).rem_euclid(1.0) * sw * 1.3 - sw * 0.15;
                let y = r(78.2) * sh;
                let len = (2.0 + 130.0 * speed * (0.3 + r(3.7))) * k;
                draw_line(x, y, x + len, y, (0.6 + 1.6 * r(9.3)) * k, Color::new(0.7, 0.85, 1.0, 0.35 + 0.6 * r(5.5)));
            }
            // planet tujuan membesar di depan (kanan)
            let col = def.atm.floor;
            let grow = sh * (0.04 + 0.95 * pr.powi(4));
            let px = sw * 0.92 + grow * 0.25;
            draw_circle(px, sh * 0.5, grow * 1.08, Color::from_rgba(def.atm.fog[0], def.atm.fog[1], def.atm.fog[2], 90));
            draw_circle(px, sh * 0.5, grow, Color::from_rgba(col[0], col[1], col[2], 255));
            // kapal tampak samping, hidung ke kanan, bergetar saat ngebut
            let (x, y) = (sw * (0.36 + 0.06 * brake), sh * 0.5 + (time * 40.0).sin() * 1.6 * speed * k + (time * 2.0).sin() * 3.0 * k);
            let rect = |dx: f32, dy: f32, w: f32, h: f32, c: Color| draw_rectangle(x + dx * k, y + dy * k, w * k, h * k, c);
            let hull = Color::from_rgba(150, 146, 136, 255);
            let dark = Color::from_rgba(54, 54, 60, 255);
            for dy in [-22.0f32, 0.0, 22.0] {
                let len = (20.0 + 90.0 * speed + (time * 45.0 + dy).sin() * 8.0) * k;
                draw_triangle(vec2(x - 74.0 * k, y + (dy - 8.0) * k), vec2(x - 74.0 * k, y + (dy + 8.0) * k), vec2(x - 74.0 * k - len, y + dy * k), Color::new(1.0, 0.65, 0.25, 0.9));
                rect(-76.0, dy - 9.0, 18.0, 18.0, dark);
            }
            rect(-60.0, -34.0, 120.0, 68.0, hull);
            rect(-44.0, -44.0, 88.0, 10.0, Color::from_rgba(158, 84, 42, 255));
            rect(-36.0, 34.0, 72.0, 8.0, dark);
            draw_triangle(vec2(x + 60.0 * k, y - 34.0 * k), vec2(x + 60.0 * k, y + 34.0 * k), vec2(x + 96.0 * k, y), hull);
            for i in 0..3 {
                rect(-38.0 + i as f32 * 30.0, -14.0, 17.0, 13.0, Color::from_rgba(150, 215, 255, 255));
            }
            rect(-12.0, -70.0, 4.0, 26.0, dark);
            rect(-40.0, -78.0, 60.0, 9.0, Color::from_rgba(40, 64, 130, 255));
            format!("{} {}", if brake > 0.0 { "Mengerem, mendekati" } else { "Melesat menuju" }, def.name)
        } else {
            self.land_t = (self.land_t - dt).max(0.0);
            // turun cepat lalu makin pelan menjelang menyentuh tanah
            let left = self.land_t / LAND_SECS;
            let alt = 9.0 * left * left;
            let map = self.sim_map.clone();
            let ship = crate::engine::renderer::lander_center(&map).map_or(map.spawn, |c| V2::new(c.0, c.1));
            let shake = (time * 31.0).sin() * 0.012 * left;
            let dir = 0.6f32;
            let cam = Camera { pos: ship + V2::from_angle(dir) * 10.0, angle: dir + std::f32::consts::PI + shake, pitch: (0.5 * alt - 0.9) / 10.0, dy: 1.6 + 0.5 * alt };
            if let Location::Planet(p) = self.world.location {
                self.renderer.ship_fx = ShipFx { alt, ..Default::default() };
                let height = self.settings.render_height();
                self.renderer.render(&map, &cam, &p.def().atm, &[], false, 8.0, self.time, height, false);
            }
            "Mendarat...".to_string()
        };
        ui::text_c(&label, sw * 0.5, 30.0 * k, 18.0 * k, ui::c_accent());
        if ui::button(Rect::new(sw - 120.0 * k, sh - 46.0 * k, 104.0 * k, 32.0 * k), "Lewati", tap, true) {
            self.flight_skip = true;
            self.land_t = 0.0;
        }
        true
    }

    /// Keadaan visual pesawat di planet (pintu, roda, posisi saat bergerak).
    fn ship_fx(&self) -> ShipFx {
        let mut fx = ShipFx { door: self.door_anim, button: 1.0 - (self.button_t * 2.0 - 1.0).abs(), flame: 0.0, ..Default::default() };
        if self.world.ship_pos.is_some() {
            fx.wheels = true;
            fx.yaw = self.world.ship_heading;
            fx.roll = self.roll;
        }
        fx
    }

    /// Monitor kokpit: kamera luar (1) atau menyetir mode roda (2).
    fn outside_frame(&mut self, pi: usize, cs: ControlState, dt: f32) {
        if cs.interact || cs.pause || !self.aboard() || self.world.location == Location::Ship {
            self.outside = 0;
            self.paused = false;
            return;
        }
        if let Some(c) = self.client.as_mut() {
            c.send_input(&self.world.players[pi], dt);
        }
        self.drive_cd -= dt;
        if self.outside == 2 && self.drive_cd <= 0.0 && cs.mv.len() > 0.15 {
            self.drive_cd = 0.1;
            self.cmd(Cmd::Drive(cs.mv.y, cs.mv.x));
        }
        self.cam_yaw += cs.look;
        let center = match self.world.ship_pos {
            Some(p) => p,
            None => crate::engine::renderer::lander_center(&self.sim_map).map_or(self.sim_map.spawn, |c| V2::new(c.0, c.1)),
        };
        let cam = if self.outside == 2 {
            let h = self.world.ship_heading;
            Camera { pos: center - V2::from_angle(h) * 7.0, angle: h, pitch: -0.25, dy: 2.6 }
        } else {
            Camera { pos: center, angle: self.cam_yaw, pitch: -0.35, dy: 3.6 }
        };
        self.renderer.ship_fx = self.ship_fx();
        let mut view = self.world.clone();
        view.players.retain(|p| p.id == self.my_id || !p.aboard);
        let pv = view.players.iter().position(|p| p.id == self.my_id).unwrap_or(0);
        let real = std::mem::replace(&mut self.world, view);
        std::mem::swap(&mut self.map, &mut self.sim_map);
        self.cam_override = Some(cam);
        let fx = effects(&self.world.players[pv].inv, &self.world.company.ship.upgrades);
        clear_background(BLACK);
        self.draw_scene(pv, &fx, dt);
        std::mem::swap(&mut self.map, &mut self.sim_map);
        self.world = real;
        let (sw, sh, k) = (screen_width(), screen_height(), ui::u());
        let mut y = 0.0;
        while y < sh {
            draw_rectangle(0.0, y, sw, 1.0, Color::new(0.0, 0.2, 0.1, 0.25));
            y += 4.0 * k;
        }
        draw_rectangle_lines(0.0, 0.0, sw, sh, 16.0 * k, Color::new(0.08, 0.08, 0.09, 1.0));
        let label = if self.outside == 2 { "MODE RODA: joystick maju/belok, AKSI untuk keluar" } else { "KAMERA LUAR: geser untuk memutar, AKSI untuk keluar" };
        ui::text_c(label, sw * 0.5, 24.0 * k, 14.0 * k, ui::c_accent());
        for (i, n) in self.notices.iter().rev().take(2).enumerate() {
            ui::text_c(&n.0, sw * 0.5, (44.0 + 16.0 * i as f32) * k, 12.0 * k, WHITE);
        }
        self.controls.draw(self.settings.control_scale);
    }

    /// Tangga sudah turun penuh dan bisa diinjak.
    fn ramp_ready(&self) -> bool {
        self.world.door_open && self.door_anim > 0.9 && matches!(self.map_loc, Location::Planet(_))
    }

    fn draw_panels(&mut self, tap: Option<Vec2>) {
        if self.panel.panel == Panel::None {
            return;
        }
        let tap = if self.skip_tap {
            self.skip_tap = false;
            None
        } else {
            tap
        };
        let can_save = self.role != Role::Client && self.world.in_ship(self.my_id);
        let id = self.my_id;
        let out = {
            let ps = &mut self.panel;
            match ps.panel {
                Panel::Inventory => inventory_ui::draw(ps, &self.world, id, tap),
                Panel::Market => marketplace_ui::draw(ps, &self.world, id, &mut self.renderer, self.time, tap),
                Panel::Cockpit => ship_ui::cockpit(ps, &self.world, tap),
                Panel::Storage => ship_ui::storage(ps, &self.world, id, tap),
                Panel::Processing => kitchen_ui::draw(ps, &self.world, &mut self.renderer, self.time, tap),
                Panel::Missions => ship_ui::missions(ps, &self.world, tap),
                Panel::Upgrades => ship_ui::upgrades(ps, &self.world, tap),
                Panel::Rest => ship_ui::rest(&self.world, can_save, tap),
                Panel::None => ui::PanelOut::default(),
            }
        };
        for c in out.cmds {
            self.cmd(c);
        }
        if out.view > 0 {
            self.outside = out.view;
            self.cam_yaw = 0.0;
        }
        if let Some(s) = out.save_slot {
            match save_manager::save(s, &self.world) {
                Ok(()) => self.push_notice(format!("Game disimpan ke slot {}", s + 1)),
                Err(e) => self.push_notice(format!("! {}", e)),
            }
        }
        if out.close {
            self.panel.panel = Panel::None;
        }
    }

    fn draw_pause(&mut self, tap: Option<Vec2>) {
        let k = ui::u();
        if self.pause_settings {
            if settings::draw(&mut self.settings, tap) {
                self.pause_settings = false;
                save_manager::save_settings(&self.settings);
            }
            return;
        }
        let sw = screen_width();
        let sh = screen_height();
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.65));
        ui::text_c("JEDA", sw * 0.5, 60.0 * k, 34.0 * k, ui::c_accent());
        if self.role != Role::Single {
            ui::text_c("(Mode multiplayer: dunia tetap berjalan)", sw * 0.5, 84.0 * k, 12.0 * k, ui::c_dim());
        }
        let bw = 240.0 * k;
        let bh = 32.0 * k;
        let x = sw * 0.5 - bw * 0.5;
        let can_save = self.role != Role::Client && self.world.in_ship(self.my_id);
        if ui::button(Rect::new(x, 100.0 * k, bw, bh), "Lanjutkan", tap, true) {
            self.paused = false;
        }
        if ui::button(Rect::new(x, 140.0 * k, bw, bh), "Simpan Cepat (Slot 1)", tap, can_save) {
            match save_manager::save(0, &self.world) {
                Ok(()) => self.push_notice("Game disimpan ke slot 1".to_string()),
                Err(e) => self.push_notice(format!("! {}", e)),
            }
            self.paused = false;
        }
        if ui::button(Rect::new(x, 180.0 * k, bw, bh), "Pengaturan", tap, true) {
            self.pause_settings = true;
        }
        if ui::button(Rect::new(x, 220.0 * k, bw, bh), "Keluar ke Menu", tap, true) {
            self.quit_to_menu();
        }
        if !can_save {
            ui::text_c("Simpan hanya di pesawat (host/single-player).", sw * 0.5, 268.0 * k, 12.0 * k, ui::c_dim());
        }
    }
}
