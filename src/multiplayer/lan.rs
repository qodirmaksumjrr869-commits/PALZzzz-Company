//! Pencarian server LAN lewat broadcast UDP.
use super::network::Net;
use super::protocol::{Msg, PORT};
use std::net::SocketAddr;

#[derive(Clone, Debug)]
pub struct ServerInfo {
    pub addr: SocketAddr,
    pub name: String,
    pub lobby_id: u32,
    pub players: u8,
    pub age: f32,
}

pub struct LanScanner {
    net: Net,
    pub found: Vec<ServerInfo>,
    timer: f32,
}

impl LanScanner {
    pub fn new() -> Result<LanScanner, String> {
        Ok(LanScanner { net: Net::bind(0)?, found: Vec::new(), timer: 0.0 })
    }

    pub fn poll(&mut self, dt: f32) {
        self.timer -= dt;
        if self.timer <= 0.0 {
            self.timer = 1.0;
            self.net.broadcast(PORT, &Msg::Discover);
        }
        for (from, msg) in self.net.recv() {
            if let Msg::DiscoverReply { name, lobby_id, players, port } = msg {
                let addr = SocketAddr::new(from.ip(), port);
                match self.found.iter_mut().find(|s| s.addr == addr) {
                    Some(s) => {
                        s.name = name;
                        s.lobby_id = lobby_id;
                        s.players = players;
                        s.age = 0.0;
                    }
                    None => self.found.push(ServerInfo { addr, name, lobby_id, players, age: 0.0 }),
                }
            }
        }
        for s in self.found.iter_mut() {
            s.age += dt;
        }
        self.found.retain(|s| s.age < 5.0);
    }
}
