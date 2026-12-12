//! Resep makanan. Setiap resep butuh bahan spesifik dan mesin spesifik.
use crate::economy::inventory::ItemKind as K;

pub struct Recipe {
    pub product: K,
    pub inputs: &'static [(K, u32)],
    pub machines: &'static [K],
    /// detik nyata untuk satu batch
    pub time: f32,
    /// harga produksi
    pub cost: i64,
}

pub const RECIPES: &[Recipe] = &[
    Recipe { product: K::AlienProteinPack, inputs: &[(K::ProtoplasmGel, 2), (K::SporeMeat, 1)], machines: &[K::FoodProcessor, K::PackagingMachine], time: 20.0, cost: 50 },
    Recipe { product: K::SyntheticAlienMeat, inputs: &[(K::SporeMeat, 2), (K::GlowGland, 1)], machines: &[K::FoodProcessor, K::IndustrialCooker], time: 30.0, cost: 80 },
    Recipe { product: K::GalacticNutrientBar, inputs: &[(K::CrystalScales, 1), (K::ProtoplasmGel, 1), (K::Cobaltite, 1)], machines: &[K::FoodProcessor, K::IndustrialCooker, K::PackagingMachine], time: 30.0, cost: 70 },
    Recipe { product: K::BioEnergyFood, inputs: &[(K::GlowGland, 2), (K::ProtoplasmGel, 1)], machines: &[K::IndustrialCooker, K::VacuumSealer], time: 40.0, cost: 120 },
    Recipe { product: K::RareCreatureExtract, inputs: &[(K::VoidEssence, 1), (K::GlowGland, 1)], machines: &[K::AdvancedLab, K::VacuumSealer], time: 60.0, cost: 250 },
    Recipe { product: K::PremiumSpaceMeal, inputs: &[(K::SyntheticAlienMeat, 1), (K::GalacticNutrientBar, 1), (K::RareCreatureExtract, 1)], machines: &[K::FoodProcessor, K::IndustrialCooker, K::PackagingMachine, K::AdvancedLab], time: 90.0, cost: 400 },
];

pub fn needs_lab(r: &Recipe) -> bool {
    r.machines.contains(&K::AdvancedLab)
}
