use crate::spaceship::spaceship::Ship;

/// Sisa slot makanan di storage (pengemasan selesai -> disimpan).
pub fn free_food_slots(ship: &Ship) -> u32 {
    ship.food_capacity().saturating_sub(ship.food_count())
}
