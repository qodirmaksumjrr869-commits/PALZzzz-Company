//! GALACTIC MARKETPLACE: stok terbatas, permintaan/pasokan dinamis.
use super::inventory::{Category, ItemKind, ALL_ITEMS};
use crate::common::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub kind: ItemKind,
    pub stock: u32,
    pub max_stock: u32,
    pub demand: f32,
    pub supply: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Market {
    pub entries: Vec<Entry>,
    pub timer: f32,
}

impl Market {
    pub fn new() -> Market {
        let mut entries = Vec::new();
        for k in ALL_ITEMS {
            let d = k.def();
            let max = if !d.shop {
                0
            } else {
                match d.cat {
                    Category::Cooking => 1,
                    Category::Consumable => 20,
                    _ => 4,
                }
            };
            entries.push(Entry { kind: *k, stock: max, max_stock: max, demand: 1.0, supply: 0.0 });
        }
        Market { entries, timer: 0.0 }
    }

    pub fn entry(&self, k: ItemKind) -> &Entry {
        // katalog selalu lengkap (lihat Market::new)
        match self.entries.iter().find(|e| e.kind == k) {
            Some(e) => e,
            None => &self.entries[0],
        }
    }

    pub fn entry_mut(&mut self, k: ItemKind) -> &mut Entry {
        let i = self.entries.iter().position(|e| e.kind == k).unwrap_or(0);
        &mut self.entries[i]
    }

    pub fn tick(&mut self, dt: f32, rng: &mut Rng) {
        for e in self.entries.iter_mut() {
            e.supply = (e.supply - dt * 0.03).max(0.0);
            e.demand += rng.range(-0.02, 0.02) * dt.min(1.0) + (1.0 - e.demand) * 0.002 * dt;
            e.demand = e.demand.clamp(0.6, 1.8);
        }
        self.timer += dt;
        if self.timer >= 45.0 {
            self.timer = 0.0;
            for e in self.entries.iter_mut() {
                // mesin hanya bisa dibeli sekali, tidak restock
                if e.kind.def().cat != Category::Cooking && e.stock < e.max_stock {
                    e.stock += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::pricing::{buy_price, sell_price};
    use crate::planets::PlanetId;

    #[test]
    fn prices_follow_supply() {
        let mut m = Market::new();
        let before = sell_price(m.entry(ItemKind::AlienProteinPack), PlanetId::Venus, 0.0);
        m.entry_mut(ItemKind::AlienProteinPack).supply += 50.0;
        let after = sell_price(m.entry(ItemKind::AlienProteinPack), PlanetId::Venus, 0.0);
        assert!(after < before);
        assert_eq!(buy_price(m.entry(ItemKind::Flashlight), PlanetId::Mars), 250);
    }
}
