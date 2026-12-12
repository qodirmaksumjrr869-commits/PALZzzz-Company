use super::recipes::RECIPES;
use crate::economy::inventory::{stack_add, stack_count, stack_remove, ItemKind};
use crate::spaceship::spaceship::Ship;
use crate::spaceship::storage::can_store;
use crate::spaceship::upgrades::UpgradeKind;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Job {
    pub recipe: usize,
    pub elapsed: f32,
    pub total: f32,
    pub by: u32,
}

pub fn max_jobs(ship: &Ship) -> usize {
    2 + (ship.upgrades.level(UpgradeKind::ProductionEfficiency) as usize) / 2 + (ship.upgrades.level(UpgradeKind::ProcessingSpeed) as usize) / 2
}

pub fn missing_machine(ship: &Ship, recipe: usize) -> Option<ItemKind> {
    RECIPES[recipe].machines.iter().copied().find(|m| !ship.has(*m))
}

pub fn production_cost(ship: &Ship, recipe: usize) -> i64 {
    ((RECIPES[recipe].cost as f32) * ship.cost_mult()).round() as i64
}

pub fn start(ship: &mut Ship, credits: &mut i64, jobs: &mut Vec<Job>, recipe: usize, pid: u32) -> Result<String, String> {
    let r = match RECIPES.get(recipe) {
        Some(r) => r,
        None => return Err("Resep tidak ada".to_string()),
    };
    if let Some(m) = missing_machine(ship, recipe) {
        return Err(format!("Butuh mesin: {}", m.def().name));
    }
    if jobs.len() >= max_jobs(ship) {
        return Err("Antrian produksi penuh".to_string());
    }
    for (k, q) in r.inputs {
        if stack_count(&ship.storage, *k) < *q {
            return Err(format!("Bahan kurang: {} x{}", k.def().name, q));
        }
    }
    let cost = production_cost(ship, recipe);
    if *credits < cost {
        return Err("Uang tidak cukup untuk biaya produksi".to_string());
    }
    for (k, q) in r.inputs {
        stack_remove(&mut ship.storage, *k, *q);
    }
    *credits -= cost;
    jobs.push(Job { recipe, elapsed: 0.0, total: r.time, by: pid });
    Ok(format!("Produksi dimulai: {}", r.product.def().name))
}

/// Maju satu langkah; mengembalikan produk yang selesai dan masuk storage.
pub fn tick(ship: &mut Ship, jobs: &mut Vec<Job>, dt: f32) -> Vec<ItemKind> {
    let speed = ship.speed_mult();
    let mut finished = Vec::new();
    let mut keep = Vec::new();
    for mut j in jobs.drain(..) {
        j.elapsed = (j.elapsed + dt * speed).min(j.total);
        if j.elapsed >= j.total {
            let k = RECIPES[j.recipe].product;
            if can_store(ship, k, 1) {
                stack_add(&mut ship.storage, k, 1);
                finished.push(k);
                continue;
            }
        }
        keep.push(j);
    }
    *jobs = keep;
    finished
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recipe_needs_machines_and_materials() {
        let mut ship = Ship::new();
        let mut credits = 1000;
        let mut jobs = Vec::new();
        assert!(start(&mut ship, &mut credits, &mut jobs, 0, 0).is_err());
        ship.machines.push(ItemKind::FoodProcessor);
        ship.machines.push(ItemKind::PackagingMachine);
        assert!(start(&mut ship, &mut credits, &mut jobs, 0, 0).is_err());
        stack_add(&mut ship.storage, ItemKind::ProtoplasmGel, 2);
        stack_add(&mut ship.storage, ItemKind::SporeMeat, 1);
        assert!(start(&mut ship, &mut credits, &mut jobs, 0, 0).is_ok());
        assert_eq!(credits, 950);
        let done = tick(&mut ship, &mut jobs, 25.0);
        assert_eq!(done, vec![ItemKind::AlienProteinPack]);
        assert_eq!(stack_count(&ship.storage, ItemKind::AlienProteinPack), 1);
    }
}
