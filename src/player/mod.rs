pub mod equipment;
pub mod interaction;
pub mod inventory;
pub mod movement;

use crate::common::V2;
use crate::economy::inventory::ItemKind;
use inventory::Inventory;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlayerData {
    pub id: u32,
    pub name: String,
    pub pos: V2,
    pub angle: f32,
    pub health: f32,
    pub oxygen: f32,
    pub stamina: f32,
    pub flashlight: bool,
    pub sprinting: bool,
    pub alive: bool,
    pub respawn: f32,
    pub atk_cd: f32,
    pub stun_cd: f32,
    pub connected: bool,
    pub inv: Inventory,
}

impl PlayerData {
    pub fn new(id: u32, name: &str) -> PlayerData {
        let mut inv = Inventory::new();
        inv.add(ItemKind::Flashlight, 1);
        let _ = inv.equip(ItemKind::Flashlight);
        PlayerData {
            id,
            name: name.to_string(),
            pos: V2::new(2.5, 5.5),
            angle: 0.0,
            health: 100.0,
            oxygen: 100.0,
            stamina: 100.0,
            flashlight: false,
            sprinting: false,
            alive: true,
            respawn: 0.0,
            atk_cd: 0.0,
            stun_cd: 0.0,
            connected: true,
            inv,
        }
    }
}
