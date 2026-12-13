//! Host: menerima Join/Input/Command, memvalidasi lewat World::exec, dan menyiarkan snapshot.
use super::network::Net;
use super::protocol::{Msg, StateSnap, PORT, PROTO};
use crate::world::{Event, World, MAX_PLAYERS};
use std::net::SocketAddr;

pub struct ClientConn {
    pub addr: SocketAddr,
    pub pid: u32,
    pub last_seen: f64,
}

pub struct Server {
    pub net: Net,
    pub clients: Vec<ClientConn>,
    pub name: String,
    pub port: u16,
    pub clock: f64,
    state_timer: f32,
    company_timer: f32,
}

impl Server {
    pub fn start(name: &str) -> Result<Server, String> {
        let net = Net::bind(PORT)?;
        Ok(Server { net, clients: Vec::new(), name: name.to_string(), port: PORT, clock: 0.0, state_timer: 0.0, company_timer: 0.0 })
    }

    fn pid_of(&self, addr: SocketAddr) -> Option<u32> {
        self.clients.iter().find(|c| c.addr == addr).map(|c| c.pid)
    }

    pub fn poll(&mut self, world: &mut World, dt: f32) {
        self.clock += dt as f64;
        let now = self.clock;
        for (from, msg) in self.net.recv() {
            match msg {
                Msg::Discover => {
                    self.net.send(from, &Msg::DiscoverReply { name: self.name.clone(), lobby_id: world.lobby_id, players: world.players.len() as u8, port: self.port });
                }
                Msg::Join { name, version } => {
                    if version != PROTO {
                        self.net.send(from, &Msg::Reject { reason: "Versi game berbeda".to_string() });
                    } else if let Some(c) = self.clients.iter_mut().find(|c| c.addr == from) {
                        // reconnect dari alamat yang sama
                        c.last_seen = now;
                        let pid = c.pid;
                        if let Some(p) = world.player_mut(pid) {
                            p.connected = true;
                        }
                        self.net.send(from, &Msg::Welcome { player_id: pid, lobby_id: world.lobby_id });
                    } else if world.players.len() >= MAX_PLAYERS {
                        self.net.send(from, &Msg::Reject { reason: "Lobi penuh".to_string() });
                    } else {
                        let pid = world.add_player(&name);
                        self.clients.push(ClientConn { addr: from, pid, last_seen: now });
                        self.net.send(from, &Msg::Welcome { player_id: pid, lobby_id: world.lobby_id });
                        world.note(None, format!("{} bergabung", name));
                    }
                }
                Msg::Input { pos, angle, flashlight, sprint, aboard } => {
                    if let Some(pid) = self.pid_of(from) {
                        if let Some(c) = self.clients.iter_mut().find(|c| c.pid == pid) {
                            c.last_seen = now;
                        }
                        if let Some(p) = world.player_mut(pid) {
                            p.connected = true;
                            // anti-teleport sederhana: abaikan lompatan posisi besar
                            // saat ditarik tali / grappling, posisi diatur host
                            // input basi dari peta sebelumnya (baru masuk/keluar pesawat) diabaikan
                            if aboard == p.aboard {
                                if p.alive && p.pos.dist(pos) < 8.0 && p.pulled_by.is_none() && p.grapple.is_none() {
                                    p.pos = pos;
                                }
                                p.angle = angle;
                            }
                            p.flashlight = flashlight;
                            p.sprinting = sprint;
                        }
                    }
                }
                Msg::Command(cmd) => {
                    if let Some(pid) = self.pid_of(from) {
                        if let Some(c) = self.clients.iter_mut().find(|c| c.pid == pid) {
                            c.last_seen = now;
                        }
                        world.exec(pid, cmd);
                    }
                }
                Msg::Ping(n) => self.net.send(from, &Msg::Pong(n)),
                Msg::Leave => {
                    if let Some(pid) = self.pid_of(from) {
                        self.clients.retain(|c| c.addr != from);
                        world.remove_player(pid);
                        world.note(None, "Seorang pemain keluar");
                    }
                }
                _ => {}
            }
        }
        // koneksi terputus: tandai, lalu hapus setelah 60 detik
        let mut gone: Vec<(SocketAddr, u32)> = Vec::new();
        for c in &self.clients {
            let silent = now - c.last_seen;
            if silent > 6.0 {
                if let Some(p) = world.players.iter_mut().find(|p| p.id == c.pid) {
                    p.connected = false;
                }
            }
            if silent > 60.0 {
                gone.push((c.addr, c.pid));
            }
        }
        for (addr, pid) in gone {
            self.clients.retain(|c| c.addr != addr);
            world.remove_player(pid);
        }

        // siaran snapshot
        self.state_timer -= dt;
        if self.state_timer <= 0.0 && !self.clients.is_empty() {
            self.state_timer = 0.1;
            // peta besar: kirim hanya yang dekat pemain/pesawat agar paket tetap kecil
            let mut focus: Vec<crate::common::V2> = world.players.iter().filter(|p| !p.aboard).map(|p| p.pos).collect();
            focus.extend(crate::engine::renderer::lander_center(&world.location_map()).map(|c| crate::common::V2::new(c.0, c.1)));
            let near = |q: crate::common::V2| focus.iter().any(|f| f.dist(q) < 48.0);
            let snap = StateSnap {
                started: world.started,
                time: world.time,
                location: world.location,
                players: world.players.clone(),
                aliens: world.aliens.iter().filter(|a| near(a.pos)).cloned().collect(),
                ground: world.ground.iter().filter(|g| near(g.pos)).cloned().collect(),
                door_open: world.door_open,
                ship_pos: world.ship_pos,
                ship_heading: world.ship_heading,
                shop: world.shop.clone(),
            };
            let msg = Msg::State(Box::new(snap));
            for c in &self.clients {
                self.net.send(c.addr, &msg);
            }
        }
        self.company_timer -= dt;
        if self.company_timer <= 0.0 && !self.clients.is_empty() {
            self.company_timer = 0.5;
            let msg = Msg::CompanySnap(Box::new(world.company.clone()));
            for c in &self.clients {
                self.net.send(c.addr, &msg);
            }
        }
    }

    /// Kirim event (notifikasi) ke klien yang dituju.
    pub fn send_events(&self, events: &[Event]) {
        for e in events {
            for c in &self.clients {
                if e.to.is_none() || e.to == Some(c.pid) {
                    self.net.send(c.addr, &Msg::Event { to: e.to, text: e.text.clone() });
                }
            }
        }
    }
}
