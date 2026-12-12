use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpgradeKind {
    ShipCapacity,
    ProcessingSpeed,
    InventoryCapacity,
    ExplorationGear,
    StorageSystem,
    Defense,
    Laboratory,
    ProductionEfficiency,
}

pub const ALL_UPGRADES: [UpgradeKind; 8] = [
    UpgradeKind::ShipCapacity,
    UpgradeKind::ProcessingSpeed,
    UpgradeKind::InventoryCapacity,
    UpgradeKind::ExplorationGear,
    UpgradeKind::StorageSystem,
    UpgradeKind::Defense,
    UpgradeKind::Laboratory,
    UpgradeKind::ProductionEfficiency,
];

pub const MAX_LEVEL: u8 = 5;

impl UpgradeKind {
    pub fn name(self) -> &'static str {
        match self {
            UpgradeKind::ShipCapacity => "Kapasitas Pesawat",
            UpgradeKind::ProcessingSpeed => "Kecepatan Mesin Pengolah",
            UpgradeKind::InventoryCapacity => "Kapasitas Inventaris",
            UpgradeKind::ExplorationGear => "Peralatan Eksplorasi",
            UpgradeKind::StorageSystem => "Sistem Penyimpanan",
            UpgradeKind::Defense => "Sistem Pertahanan",
            UpgradeKind::Laboratory => "Laboratorium",
            UpgradeKind::ProductionEfficiency => "Efisiensi Produksi",
        }
    }
    pub fn desc(self) -> &'static str {
        match self {
            UpgradeKind::ShipCapacity => "+60 kg storage kapal per level",
            UpgradeKind::ProcessingSpeed => "+25% kecepatan produksi per level",
            UpgradeKind::InventoryCapacity => "+10 kg bawaan pemain per level",
            UpgradeKind::ExplorationGear => "+15 oksigen maksimum per level",
            UpgradeKind::StorageSystem => "+15 slot makanan di storage per level",
            UpgradeKind::Defense => "-7% damage diterima per level",
            UpgradeKind::Laboratory => "+4% harga jual makanan per level",
            UpgradeKind::ProductionEfficiency => "-10% biaya produksi per level",
        }
    }
    pub fn base_cost(self) -> i64 {
        match self {
            UpgradeKind::ShipCapacity => 1500,
            UpgradeKind::ProcessingSpeed => 2000,
            UpgradeKind::InventoryCapacity => 1200,
            UpgradeKind::ExplorationGear => 1500,
            UpgradeKind::StorageSystem => 1000,
            UpgradeKind::Defense => 2500,
            UpgradeKind::Laboratory => 3000,
            UpgradeKind::ProductionEfficiency => 2000,
        }
    }
    /// biaya naik dari level `lv` ke `lv+1`
    pub fn cost(self, lv: u8) -> i64 {
        self.base_cost() * (lv as i64 + 1)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Upgrades {
    pub lv: [u8; 8],
}

impl Upgrades {
    pub fn level(&self, k: UpgradeKind) -> u8 {
        self.lv[k as usize]
    }
    pub fn inc(&mut self, k: UpgradeKind) {
        let i = k as usize;
        if self.lv[i] < MAX_LEVEL {
            self.lv[i] += 1;
        }
    }
}
