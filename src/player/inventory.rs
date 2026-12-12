use crate::economy::inventory::{stack_add, stack_count, stack_remove, stack_weight, ItemKind, Stack};
use serde::{Deserialize, Serialize};

pub const BASE_CAPACITY: f32 = 30.0;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Inventory {
    pub stacks: Vec<Stack>,
    pub equipped: Vec<ItemKind>,
}

impl Inventory {
    pub fn new() -> Inventory {
        Inventory { stacks: Vec::new(), equipped: Vec::new() }
    }
    pub fn count(&self, k: ItemKind) -> u32 {
        stack_count(&self.stacks, k)
    }
    pub fn weight(&self) -> f32 {
        stack_weight(&self.stacks)
    }
    pub fn is_equipped(&self, k: ItemKind) -> bool {
        self.equipped.contains(&k)
    }
    pub fn capacity(&self, bonus: f32) -> f32 {
        BASE_CAPACITY + bonus + if self.is_equipped(ItemKind::StorageBackpack) { 25.0 } else { 0.0 }
    }
    pub fn can_add(&self, k: ItemKind, q: u32, bonus: f32) -> bool {
        self.weight() + k.def().weight * q as f32 <= self.capacity(bonus) + 0.001
    }
    /// Jumlah yang boleh dijual/disimpan (item yang sedang dipasang tidak dihitung).
    pub fn free_qty(&self, k: ItemKind) -> u32 {
        self.count(k).saturating_sub(if self.is_equipped(k) { 1 } else { 0 })
    }
    pub fn add(&mut self, k: ItemKind, q: u32) {
        stack_add(&mut self.stacks, k, q);
    }
    pub fn remove(&mut self, k: ItemKind, q: u32) -> bool {
        let ok = stack_remove(&mut self.stacks, k, q);
        if ok && self.count(k) == 0 {
            self.equipped.retain(|e| *e != k);
        }
        ok
    }
    pub fn equip(&mut self, k: ItemKind) -> Result<(), String> {
        let slot = match k.def().slot {
            Some(s) => s,
            None => return Err("Item ini tidak bisa dipasang".to_string()),
        };
        if self.count(k) == 0 {
            return Err("Item tidak ada di inventaris".to_string());
        }
        self.equipped.retain(|e| e.def().slot != Some(slot));
        self.equipped.push(k);
        Ok(())
    }
    pub fn unequip(&mut self, k: ItemKind) {
        self.equipped.retain(|e| *e != k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn equip_replaces_same_slot() {
        let mut inv = Inventory::new();
        inv.add(ItemKind::Flashlight, 1);
        inv.add(ItemKind::AdvFlashlight, 1);
        inv.equip(ItemKind::Flashlight).unwrap();
        inv.equip(ItemKind::AdvFlashlight).unwrap();
        assert_eq!(inv.equipped, vec![ItemKind::AdvFlashlight]);
        assert!(inv.equip(ItemKind::SporeMeat).is_err());
    }
    #[test]
    fn capacity_limits() {
        let mut inv = Inventory::new();
        assert!(inv.can_add(ItemKind::SporeMeat, 30, 0.0));
        assert!(!inv.can_add(ItemKind::SporeMeat, 31, 0.0));
        inv.add(ItemKind::StorageBackpack, 1);
        inv.equip(ItemKind::StorageBackpack).unwrap();
        assert!(inv.capacity(0.0) > 50.0);
    }
}
