use super::upgrades::{UpgradeKind, Upgrades};
use crate::economy::inventory::{stack_weight, Category, ItemKind, Stack};
use crate::planets::PlanetId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Travel {
    pub to: PlanetId,
    pub progress: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ship {
    pub energy: f32,
    pub travel: Option<Travel>,
    pub machines: Vec<ItemKind>,
    pub storage: Vec<Stack>,
    pub upgrades: Upgrades,
}

impl Ship {
    pub fn new() -> Ship {
        Ship { energy: 100.0, travel: None, machines: Vec::new(), storage: Vec::new(), upgrades: Upgrades::default() }
    }
    pub fn has(&self, k: ItemKind) -> bool {
        self.machines.contains(&k)
    }
    pub fn capacity(&self) -> f32 {
        150.0 + 60.0 * self.upgrades.level(UpgradeKind::ShipCapacity) as f32
    }
    pub fn used(&self) -> f32 {
        stack_weight(&self.storage)
    }
    pub fn food_capacity(&self) -> u32 {
        20 + if self.has(ItemKind::RefrigeratedStorage) { 40 } else { 0 } + 15 * self.upgrades.level(UpgradeKind::StorageSystem) as u32
    }
    pub fn food_count(&self) -> u32 {
        self.storage.iter().filter(|s| s.kind.def().cat == Category::Food).map(|s| s.qty).sum()
    }
    pub fn speed_mult(&self) -> f32 {
        1.0 + 0.25 * self.upgrades.level(UpgradeKind::ProcessingSpeed) as f32
    }
    pub fn cost_mult(&self) -> f32 {
        1.0 - 0.1 * self.upgrades.level(UpgradeKind::ProductionEfficiency) as f32
    }
    pub fn sell_bonus(&self) -> f32 {
        (if self.has(ItemKind::QualityScanner) { 0.15 } else { 0.0 }) + 0.04 * self.upgrades.level(UpgradeKind::Laboratory) as f32
    }
}
