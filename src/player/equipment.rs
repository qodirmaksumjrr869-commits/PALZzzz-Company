//! Efek nyata dari perlengkapan yang dipasang + upgrade kapal.
use super::inventory::Inventory;
use crate::economy::inventory::ItemKind as K;
use crate::spaceship::upgrades::{UpgradeKind, Upgrades};

#[derive(Clone, Copy, Debug)]
pub struct Effects {
    pub light: f32,
    pub dmg_mult: f32,
    pub oxygen_max: f32,
    pub immune: bool,
    pub motion: f32,
    pub thermal: f32,
    pub radar: bool,
    pub loot_scan: bool,
    pub stun: bool,
    pub mining: bool,
    pub cap_bonus: f32,
    /// Bio-Scan Goggles dipakai: layar kehijauan + bar darah alien
    pub goggles: bool,
}

pub fn effects(inv: &Inventory, up: &Upgrades) -> Effects {
    let has = |k: K| inv.is_equipped(k);
    Effects {
        light: if has(K::AdvFlashlight) {
            13.0
        } else if has(K::Flashlight) {
            8.0
        } else {
            2.5
        },
        dmg_mult: (if has(K::ProtectiveSuit) { 0.65 } else { 1.0 }) * (1.0 - 0.07 * up.level(UpgradeKind::Defense) as f32),
        oxygen_max: 100.0 + (if has(K::OxygenTank) { 50.0 } else { 0.0 }) + 15.0 * up.level(UpgradeKind::ExplorationGear) as f32,
        immune: has(K::ProtectiveSuit),
        motion: if has(K::MotionScanner) { 12.0 } else { 0.0 },
        thermal: if has(K::ThermalScanner) { 18.0 } else { 0.0 },
        radar: has(K::Radar),
        loot_scan: has(K::PortableScanner),
        stun: has(K::StunDevice),
        mining: has(K::MiningTool),
        cap_bonus: 10.0 * up.level(UpgradeKind::InventoryCapacity) as f32,
        goggles: has(K::BioGoggles),
    }
}
