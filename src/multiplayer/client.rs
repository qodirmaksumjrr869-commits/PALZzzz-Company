//! Klien: kirim input/perintah, terima snapshot dari host, reconnect otomatis bila putus.
use super::network::Net;
use super::protocol::{Msg, StateSnap, PORT, PROTO};
use crate::player::PlayerData;
use crate::world::{Cmd, World};
use std::net::{SocketAddr, ToSocketAddrs};

#[derive(Clone, Debug, PartialEq)]
pub enum Conn {
    Connecting,
    Connected,
    Reconnecting,
    Rejected(String),
}

pub struct Client {
    net: Net,
    pub server: SocketAddr,
    pub my_id: Option<u32>,
    pub status: Conn,
    pub lobby_id: u32,
    pub name: String,
    clock: f64,
    last_rx: f64,
    join_timer: f32,
    input_timer: f32,
}

pub fn parse_addr(s: &str) -> Result<SocketAddr, String> {
    let t = s.trim();
    let full = if t.contains(':') { t.to_string() } else { format!("{}:{}", t, PORT) };
    match full.to_socket_addrs() {
        Ok(mut it) => it.next().ok_or_else(|| "Alamat tidak valid".to_string()),
        Err(_) => Err("Alamat tidak valid (contoh 192.168.43.1:47777)".to_string()),
    }
}

impl Client {
    pub fn connect(addr: &str, name: &str) -> Result<Client, String> {
        let server = parse_addr(addr)?;
        let net = Net::bind(0)?;
        let c = Client { net, server, my_id: None, status: Conn::Connecting, lobby_id: 0, name: name.to_string(), clock: 0.0, last_rx: 0.0, join_timer: 0.0, input_timer: 0.0 };
        Ok(c)
    }

    pub fn poll(&mut self, world: &mut World, dt: f32, events: &mut Vec<String>) {
        self.clock += dt as f64;
        for (_from, msg) in self.net.recv() {
            self.last_rx = self.clock;
            match msg {
                Msg::Welcome { player_id, lobby_id } => {
                    self.my_id = Some(player_id);
                    self.lobby_id = lobby_id;
                    self.status = Conn::Connected;
                    world.lobby_id = lobby_id;
                }
                Msg::Reject { reason } => self.status = Conn::Rejected(reason),
                Msg::State(s) => {
                    apply_state(world, *s, self.my_id);
                }
                Msg::CompanySnap(c) => world.company = *c,
                Msg::Event { to, text } => {
                    if to.is_none() || to == self.my_id {
                        events.push(text);
                    }
                }
                _ => {}
            }
        }
        let silent = self.clock - self.last_rx;
        if self.status == Conn::Connected && silent > 3.0 {
            self.status = Conn::Reconnecting;
        }
        // (re)join sampai berhasil
        if matches!(self.status, Conn::Connecting | Conn::Reconnecting) {
            self.join_timer -= dt;
            if self.join_timer <= 0.0 {
                self.join_timer = 1.0;
                self.net.send(self.server, &Msg::Join { name: self.name.clone(), version: PROTO });
            }
        }
    }

    pub fn send_input(&mut self, p: &PlayerData, dt: f32) {
        self.input_timer -= dt;
        if self.input_timer <= 0.0 && self.status == Conn::Connected {
            self.input_timer = 1.0 / 15.0;
            self.net.send(self.server, &Msg::Input { pos: p.pos, angle: p.angle, flashlight: p.flashlight, sprint: p.sprinting, aboard: p.aboard });
        }
    }

    /// Kirim posisi/arah sekarang juga (tanpa menunggu timer), mis. sebelum menyerang.
    pub fn send_input_now(&self, p: &PlayerData) {
        if self.status == Conn::Connected {
            self.net.send(self.server, &Msg::Input { pos: p.pos, angle: p.angle, flashlight: p.flashlight, sprint: p.sprinting, aboard: p.aboard });
        }
    }

    pub fn send_cmd(&self, cmd: Cmd) {
        self.net.send(self.server, &Msg::Command(cmd));
    }

    pub fn leave(&self) {
        self.net.send(self.server, &Msg::Leave);
    }
}

/// Terapkan snapshot host. Posisi/arah pemain lokal tetap milik klien (kecuali saat pindah lokasi).
pub fn apply_state(world: &mut World, s: StateSnap, my_id: Option<u32>) {
    let old_me = my_id.and_then(|id| world.players.iter().find(|p| p.id == id).cloned());
    let loc_changed = world.location != s.location;
    world.started = s.started;
    world.time = s.time;
    world.location = s.location;
    world.aliens = s.aliens;
    world.ground = s.ground;
    world.door_open = s.door_open;
    world.ship_pos = s.ship_pos;
    world.ship_heading = s.ship_heading;
    world.shop = s.shop;
    world.players = s.players;
    if let Some(old) = old_me {
        if !loc_changed {
            // pindah masuk/keluar pesawat: posisi dari host yang berlaku
            if let Some(p) = world.players.iter_mut().find(|p| p.id == old.id && p.aboard == old.aboard) {
                if p.pulled_by.is_none() && p.grapple.is_none() {
                    p.pos = old.pos;
                }
                p.angle = old.angle;
                p.flashlight = old.flashlight;
                p.sprinting = old.sprinting;
            }
        }
    }
}
