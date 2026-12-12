use super::spaceship::Ship;
use crate::economy::inventory::{Category, ItemKind};

/// Apakah `q` buah `k` masih muat di storage kapal (berat dan kuota makanan)?
pub fn can_store(ship: &Ship, k: ItemKind, q: u32) -> bool {
    let d = k.def();
    if ship.used() + d.weight * q as f32 > ship.capacity() + 0.001 {
        return false;
    }
    if d.cat == Category::Food && ship.food_count() + q > ship.food_capacity() {
        return false;
    }
    true
}
