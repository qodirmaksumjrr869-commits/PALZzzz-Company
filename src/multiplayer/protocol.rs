//! Protokol pesan UDP (JSON). Server-authoritative: klien hanya mengirim input & perintah.
use crate::aliens::Alien;
use crate::common::V2;
use crate::planets::Location;
use crate::player::PlayerData;
use crate::world::{Cmd, Company, GroundItem};
use serde::{Deserialize, Serialize};

pub const PORT: u16 = 47777;
pub const MAGIC: u32 = 0x50414C5A;
pub const PROTO: u32 = 3;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StateSnap {
    pub started: bool,
    pub time: f64,
    pub location: Location,
    pub players: Vec<PlayerData>,
    pub aliens: Vec<Alien>,
    pub ground: Vec<GroundItem>,
    #[serde(default)]
    pub door_open: bool,
    pub ship_pos: Option<V2>,
    pub ship_heading: f32,
    #[serde(default)]
    pub shop: crate::world::Shopkeeper,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Msg {
    Join { name: String, version: u32 },
    Welcome { player_id: u32, lobby_id: u32 },
    Reject { reason: String },
    /// posisi, rotasi kamera, status pemain
    Input { pos: V2, angle: f32, flashlight: bool, sprint: bool, aboard: bool },
    Command(Cmd),
    State(Box<StateSnap>),
    CompanySnap(Box<Company>),
    Event { to: Option<u32>, text: String },
    Ping(u64),
    Pong(u64),
    Leave,
    Discover,
    DiscoverReply { name: String, lobby_id: u32, players: u8, port: u16 },
}

#[derive(Serialize, Deserialize)]
struct Packet {
    magic: u32,
    msg: Msg,
}

pub fn encode(msg: &Msg) -> Vec<u8> {
    serde_json::to_vec(&Packet { magic: MAGIC, msg: msg.clone() }).unwrap_or_default()
}

pub fn decode(b: &[u8]) -> Option<Msg> {
    let p: Packet = serde_json::from_slice(b).ok()?;
    if p.magic == MAGIC {
        Some(p.msg)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;

    #[test]
    fn roundtrip() {
        let m = Msg::Input { pos: V2::new(1.0, 2.0), angle: 0.5, flashlight: true, sprint: false, aboard: false };
        let b = encode(&m);
        match decode(&b) {
            Some(Msg::Input { pos, flashlight, .. }) => {
                assert_eq!(pos.x, 1.0);
                assert!(flashlight);
            }
            _ => panic!("decode gagal"),
        }
        assert!(decode(b"sampah").is_none());
    }

    #[test]
    fn company_snapshot_fits_udp() {
        let w = World::new(1);
        let b = encode(&Msg::CompanySnap(Box::new(w.company.clone())));
        assert!(b.len() < 60000, "snapshot terlalu besar: {}", b.len());
    }
}
