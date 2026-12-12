//! Perekat: menu -> permainan, kontrol, render, panel, jaringan, audio.
use crate::aliens::AiState;
use crate::common::{seed_now, V2};
use crate::economy::inventory::{Category, ItemKind};
use crate::engine::audio::{Audio, Sfx};
use crate::engine::camera::Camera;
use crate::engine::particles::Particles;
use crate::engine::models;
use crate::engine::renderer::{Renderer, SpriteDraw};
use crate::multiplayer::client::{Client, Conn};
use crate::multiplayer::lan::LanScanner;
use crate::multiplayer::network::local_ip;
use crate::multiplayer::protocol::PORT;
use crate::multiplayer::server::Server;
use crate::planets::{self, Location, Map, PlanetId};
use crate::player::equipment::effects;
use crate::player::interaction::{self, Target};
use crate::player::movement;
use crate::save::save_manager;
use crate::ui::hud::{self, HudInfo};
use crate::ui::main_menu::{self, MenuAction, MenuScene, MenuState};
use crate::ui::mobile_controls::{ControlState, Controls};
use crate::ui::settings::{self, Settings};
use crate::ui::{self, inventory_ui, kitchen_ui, marketplace_ui, ship_ui, Panel, PanelState};
use crate::world::{Cmd, Event, World};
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
        let tap = ui::tap();
        self.network(dt);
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
        self.map = self.world.location_map();
        self.map_loc = self.world.location;
        self.controls.release();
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
                'M' => self.open_panel(Panel::Missions, 0),
                'E' => self.open_panel(Panel::Inventory, 1),
                'U' => self.open_panel(Panel::Upgrades, 0),
                'R' => self.open_panel(Panel::Rest, 0),
                'S' => self.cmd(Cmd::Liftoff),
                _ => {}
            },
            Target::Ground(id) => {
                self.cmd(Cmd::Pickup(id));
                self.audio.sfx(Sfx::Pickup, &self.settings);
            }
        }
    }

    fn on_location_change(&mut self) {
        self.map_loc = self.world.location;
        self.map = self.world.location_map();
        self.scan_on = false;
        self.panel.panel = Panel::None;
    }

    fn game_frame(&mut self, dt: f32, tap: Option<Vec2>) {
        if self.role != Role::Client && !(self.role == Role::Single && self.paused) {
            self.world.step(dt, &self.map);
        }
        if self.world.location != self.map_loc {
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

        let cs: ControlState = if !overlay {
            self.controls.update(self.settings.sensitivity, self.settings.control_scale, dt)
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

        let mut moved = false;
        let mut target: Option<Target> = None;
        if alive && !overlay {
            moved = movement::apply(&mut self.world.players[pi], &self.map, cs.mv, cs.look, cs.sprint, dt, &fx);
            if cs.flashlight {
                let on = !self.world.players[pi].flashlight;
                self.world.players[pi].flashlight = on;
                self.audio.sfx(Sfx::Blip, &self.settings);
            }
            if cs.attack {
                self.cmd(Cmd::Attack);
            }
            let pos = self.world.players[pi].pos;
            target = interaction::find(&self.map, &self.world.ground, pos);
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
        if let Location::Planet(_) = self.world.location {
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
        let amb = match self.world.location {
            Location::Ship => 0,
            Location::Planet(p) => p.index() + 1,
        };
        self.audio.update(amb, &self.settings);

        // ---------------- gambar
        clear_background(BLACK);
        self.draw_scene(pi, &fx);
        let wind = match self.world.location {
            Location::Planet(p) => p.def().wind,
            Location::Ship => 0.0,
        };
        let tint = match self.world.location {
            Location::Planet(p) => p.def().atm.fog,
            Location::Ship => [120, 160, 200],
        };
        self.particles.update(dt, self.settings.particle_count(), wind);
        self.particles.draw(tint);

        let prompt = target.map(|t| interaction::prompt(t, &self.world.ground, self.world.location));
        let net = match self.client.as_ref().map(|c| c.status.clone()) {
            Some(Conn::Reconnecting) => Some("Koneksi putus - menyambung ulang...".to_string()),
            _ => None,
        };
        {
            let me = &self.world.players[pi];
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
            };
            hud::draw(&info);
        }
        if !overlay {
            self.controls.draw(self.settings.control_scale);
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
        let cam = Camera { pos: map.spawn + V2::new(2.0, 0.0), angle: -0.5 + (self.time * 0.07).sin() * 0.6 };
        let sp = [SpriteDraw { pos: cam.pos + V2::from_angle(-0.25) * 4.2, shape: 1, color: [190, 80, 50], eye: [255, 220, 60], size: 0.85, lift: 0.0, yaw: -0.25 + std::f32::consts::PI }];
        let height = self.settings.render_height();
        self.renderer.render(&map, &cam, &planet.def().atm, &sp, false, 8.0, self.time, height, false);
    }

    fn draw_scene(&mut self, pi: usize, fx: &crate::player::equipment::Effects) {
        let me = &self.world.players[pi];
        let cam = Camera { pos: me.pos, angle: me.angle };
        let atm = match self.world.location {
            Location::Ship => planets::ship::atmosphere(),
            Location::Planet(p) => p.def().atm,
        };
        let face = |from: V2, to: V2| (to.y - from.y).atan2(to.x - from.x);
        let mut sprites: Vec<SpriteDraw> = Vec::new();
        for g in &self.world.ground {
            let (shape, size) = item_look(g.kind);
            sprites.push(SpriteDraw { pos: g.pos, shape, color: g.kind.def().rarity.color(), eye: [255, 255, 255], size, lift: 0.0, yaw: g.id as f32 * 1.3 });
        }
        for a in &self.world.aliens {
            if a.hidden || a.state == AiState::Dead {
                continue;
            }
            let s = a.species();
            let color = if a.stun > 0.0 { [120, 160, 255] } else { s.color };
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
            sprites.push(SpriteDraw { pos: a.pos, shape: s.shape, color, eye: s.eye, size: s.size, lift, yaw: face(a.pos, goal) });
        }
        for p in &self.world.players {
            if p.id != self.my_id && p.alive {
                let color = [[196, 150, 40], [60, 130, 130], [150, 70, 50], [110, 130, 70]][(p.id % 4) as usize];
                sprites.push(SpriteDraw { pos: p.pos, shape: 8, color, eye: [255, 255, 255], size: 0.7, lift: 0.0, yaw: p.angle });
            }
        }
        let torch = me.flashlight && me.alive;
        let height = self.settings.render_height();
        let alive = me.alive;
        self.renderer.render(&self.map, &cam, &atm, &sprites, torch, fx.light, self.time, height, alive);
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
        let can_save = self.role != Role::Client && self.world.location == Location::Ship;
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
        let can_save = self.role != Role::Client && self.world.location == Location::Ship;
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
