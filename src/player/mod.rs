pub mod equipment;
pub mod interaction;
pub mod inventory;
pub mod movement;

use crate::common::V2;
use crate::economy::inventory::{ItemKind, WeaponDef};
use inventory::Inventory;
use serde::{Deserialize, Serialize};

/// Jumlah slot hotbar barang dan slot khusus senjata.
pub const HOTBAR: usize = 10;
pub const WEAPON_SLOTS: usize = 4;

fn default_hotbar() -> Vec<Option<ItemKind>> {
    vec![None; HOTBAR]
}

fn default_weapons() -> Vec<Option<ItemKind>> {
    vec![None; WEAPON_SLOTS]
}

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
    /// 10 slot hotbar barang (diisi lewat ketukan, tanpa membuka tas)
    #[serde(default = "default_hotbar")]
    pub hotbar: Vec<Option<ItemKind>>,
    #[serde(default)]
    pub hot_sel: usize,
    /// slot khusus senjata (jarak dekat / jauh)
    #[serde(default = "default_weapons")]
    pub weapons: Vec<Option<ItemKind>>,
    /// indeks slot senjata terpilih; di luar jangkauan = tangan kosong
    #[serde(default)]
    pub weapon_sel: usize,
    #[serde(default)]
    pub slots_init: bool,
    /// 0..1 seberapa dalam terhisap rawa limbah (pasir hisap)
    #[serde(default)]
    pub sink: f32,
    /// sedang ditarik tali penyelamat oleh pemain ini
    #[serde(default)]
    pub pulled_by: Option<u32>,
    #[serde(default)]
    pub pull_t: f32,
    /// titik kait grappling hook (sedang menarik diri)
    #[serde(default)]
    pub grapple: Option<V2>,
    #[serde(default)]
    pub grapple_t: f32,
    /// berada di dalam pesawat yang sedang mendarat
    #[serde(default)]
    pub aboard: bool,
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
            hotbar: default_hotbar(),
            hot_sel: 0,
            weapons: default_weapons(),
            weapon_sel: 99,
            slots_init: false,
            sink: 0.0,
            pulled_by: None,
            pull_t: 0.0,
            grapple: None,
            grapple_t: 0.0,
            aboard: false,
        }
    }

    /// Pastikan jumlah slot benar (save/snapshot lama bisa kosong).
    pub fn ensure_slots(&mut self) {
        if self.hotbar.len() != HOTBAR {
            self.hotbar.resize(HOTBAR, None);
        }
        if self.weapons.len() != WEAPON_SLOTS {
            self.weapons.resize(WEAPON_SLOTS, None);
        }
        if self.hot_sel >= HOTBAR {
            self.hot_sel = 0;
        }
    }

    /// Isi awal hotbar dari isi tas (sekali saja per pemain).
    pub fn init_slots(&mut self) {
        self.ensure_slots();
        if self.slots_init {
            return;
        }
        self.slots_init = true;
        let kinds: Vec<ItemKind> = self.inv.stacks.iter().map(|s| s.kind).collect();
        for k in kinds {
            self.auto_slot(k);
        }
    }

    pub fn hot_item(&self, i: usize) -> Option<ItemKind> {
        self.hotbar.get(i).copied().flatten().filter(|k| self.inv.count(*k) > 0)
    }

    pub fn weapon_item(&self, i: usize) -> Option<ItemKind> {
        self.weapons.get(i).copied().flatten().filter(|k| self.inv.count(*k) > 0)
    }

    /// Senjata yang sedang dipegang (None = tangan kosong).
    pub fn current_weapon(&self) -> Option<(ItemKind, WeaponDef)> {
        let k = self.weapon_item(self.weapon_sel)?;
        let w = k.weapon()?;
        Some((k, w))
    }

    /// Masukkan barang baru ke slot kosong pertama bila cocok untuk hotbar.
    pub fn auto_slot(&mut self, k: ItemKind) {
        self.ensure_slots();
        if k.is_weapon() {
            if self.weapons.contains(&Some(k)) {
                return;
            }
            if let Some(i) = self.weapons.iter().position(|s| s.is_none()) {
                self.weapons[i] = Some(k);
            }
            return;
        }
        let usable = k.def().slot.is_some() || matches!(k, ItemKind::MedKit | ItemKind::OxygenCanister | ItemKind::RescueRope | ItemKind::GrapplingHook);
        if !usable || self.hotbar.contains(&Some(k)) {
            return;
        }
        if let Some(i) = self.hotbar.iter().position(|s| s.is_none()) {
            self.hotbar[i] = Some(k);
        }
    }
}
