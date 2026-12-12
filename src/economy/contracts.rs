//! ALIEN VIP CONTRACT: pelanggan alien memesan makanan dengan deadline (waktu game) dan penalti.
use super::inventory::{stack_count, stack_remove, ItemKind, Stack};
use crate::common::{dur_text, fmt_cr, Rng};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Customer {
    Collector,
    Devourer,
    Overlord,
    Merchant,
    Ancient,
}

pub const CUSTOMERS: [Customer; 5] = [Customer::Collector, Customer::Devourer, Customer::Overlord, Customer::Merchant, Customer::Ancient];

impl Customer {
    pub fn name(self) -> &'static str {
        match self {
            Customer::Collector => "The Collector",
            Customer::Devourer => "The Devourer",
            Customer::Overlord => "The Overlord",
            Customer::Merchant => "The Merchant",
            Customer::Ancient => "The Ancient",
        }
    }
    fn foods(self) -> &'static [ItemKind] {
        match self {
            Customer::Collector => &[ItemKind::RareCreatureExtract, ItemKind::PremiumSpaceMeal, ItemKind::GalacticNutrientBar],
            Customer::Devourer => &[ItemKind::AlienProteinPack, ItemKind::SyntheticAlienMeat, ItemKind::BioEnergyFood],
            Customer::Overlord => &[ItemKind::AlienProteinPack, ItemKind::GalacticNutrientBar, ItemKind::RareCreatureExtract],
            Customer::Merchant => &[ItemKind::BioEnergyFood, ItemKind::GalacticNutrientBar, ItemKind::SyntheticAlienMeat],
            Customer::Ancient => &[ItemKind::PremiumSpaceMeal, ItemKind::RareCreatureExtract, ItemKind::BioEnergyFood],
        }
    }
    fn reward_mult(self) -> f32 {
        match self {
            Customer::Collector => 1.5,
            Customer::Devourer => 1.2,
            Customer::Overlord => 1.8,
            Customer::Merchant => 1.3,
            Customer::Ancient => 2.2,
        }
    }
    /// durasi dalam jam waktu game
    fn hours(self) -> f64 {
        match self {
            Customer::Collector => 3.0,
            Customer::Devourer => 2.0,
            Customer::Overlord => 2.0,
            Customer::Merchant => 2.5,
            Customer::Ancient => 4.0,
        }
    }
    pub fn difficulty(self) -> u8 {
        match self {
            Customer::Devourer => 1,
            Customer::Merchant => 2,
            Customer::Collector => 3,
            Customer::Overlord => 4,
            Customer::Ancient => 5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Offered,
    Active,
    Completed,
    Failed,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Order {
    pub kind: ItemKind,
    pub qty: u32,
    pub delivered: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Contract {
    pub id: u32,
    pub customer: Customer,
    pub title: String,
    pub orders: Vec<Order>,
    pub reward: i64,
    pub bonus_paid: i64,
    pub deadline: f64,
    pub duration: f64,
    pub status: Status,
    pub penalty_applied: bool,
    pub penalty_paid: i64,
    pub warned: bool,
    pub contributions: Vec<(u32, u32)>,
}

impl Contract {
    pub fn orders_text(&self) -> String {
        let mut parts = Vec::new();
        for o in &self.orders {
            parts.push(format!("{}/{} {}", o.delivered, o.qty, o.kind.def().name));
        }
        parts.join(", ")
    }
    pub fn remaining(&self, now: f64) -> f64 {
        (self.deadline - now).max(0.0)
    }
}

fn round50(v: f32) -> i64 {
    ((v / 50.0).round() as i64) * 50
}

/// Kontrak contoh dari spesifikasi: THE HUNGRY OVERLORD.
pub fn overlord_example(id: u32) -> Contract {
    Contract {
        id,
        customer: Customer::Overlord,
        title: "THE HUNGRY OVERLORD".to_string(),
        orders: vec![
            Order { kind: ItemKind::AlienProteinPack, qty: 5, delivered: 0 },
            Order { kind: ItemKind::GalacticNutrientBar, qty: 3, delivered: 0 },
            Order { kind: ItemKind::RareCreatureExtract, qty: 2, delivered: 0 },
        ],
        reward: 25000,
        bonus_paid: 0,
        deadline: 0.0,
        duration: 2.0 * 3600.0,
        status: Status::Offered,
        penalty_applied: false,
        penalty_paid: 0,
        warned: false,
        contributions: Vec::new(),
    }
}

pub fn generate(rng: &mut Rng, id: u32, customer: Customer) -> Contract {
    let foods = customer.foods();
    let n_kinds = 2 + rng.int(2).min(foods.len() - 2);
    let mut orders: Vec<Order> = Vec::new();
    let mut tries = 0;
    while orders.len() < n_kinds && tries < 20 {
        tries += 1;
        let k = foods[rng.int(foods.len())];
        if orders.iter().any(|o| o.kind == k) {
            continue;
        }
        let max = if customer == Customer::Devourer { 6 } else { 3 };
        orders.push(Order { kind: k, qty: 1 + rng.int(max) as u32, delivered: 0 });
    }
    let base: i64 = orders.iter().map(|o| o.kind.def().sell * o.qty as i64).sum();
    let reward = round50(base as f32 * customer.reward_mult() * 1.4);
    Contract {
        id,
        customer,
        title: format!("Pesanan {}", customer.name()),
        orders,
        reward,
        bonus_paid: 0,
        deadline: 0.0,
        duration: customer.hours() * 3600.0,
        status: Status::Offered,
        penalty_applied: false,
        penalty_paid: 0,
        warned: false,
        contributions: Vec::new(),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContractBoard {
    pub list: Vec<Contract>,
    pub next_id: u32,
    pub offer_timer: f32,
    pub completed: u32,
    pub failed: u32,
}

impl ContractBoard {
    pub fn new(rng: &mut Rng) -> ContractBoard {
        let mut b = ContractBoard { list: Vec::new(), next_id: 1, offer_timer: 40.0, completed: 0, failed: 0 };
        b.list.push(overlord_example(b.next_id));
        b.next_id += 1;
        for c in [Customer::Devourer, Customer::Merchant] {
            let id = b.next_id;
            b.next_id += 1;
            b.list.push(generate(rng, id, c));
        }
        b
    }

    pub fn active_count(&self) -> usize {
        self.list.iter().filter(|c| c.status == Status::Active).count()
    }

    pub fn accept(&mut self, id: u32, now: f64) -> Result<String, String> {
        if self.active_count() >= 2 {
            return Err("Maksimal 2 kontrak aktif".to_string());
        }
        let c = self.list.iter_mut().find(|c| c.id == id).ok_or("Kontrak tidak ditemukan")?;
        if c.status != Status::Offered {
            return Err("Kontrak tidak tersedia".to_string());
        }
        c.status = Status::Active;
        c.deadline = now + c.duration;
        Ok(format!("Kontrak diterima: {} (batas {})", c.title, dur_text(c.duration)))
    }

    pub fn tick(&mut self, dt: f32, now: f64, rng: &mut Rng, credits: &mut i64, ev: &mut Vec<String>) {
        self.offer_timer -= dt;
        let offered = self.list.iter().filter(|c| c.status == Status::Offered).count();
        if offered < 3 && self.offer_timer <= 0.0 {
            let id = self.next_id;
            self.next_id += 1;
            let cust = CUSTOMERS[rng.int(CUSTOMERS.len())];
            self.list.push(generate(rng, id, cust));
            self.offer_timer = 40.0;
        }
        for c in self.list.iter_mut() {
            if c.status != Status::Active {
                continue;
            }
            let remaining = c.deadline - now;
            if remaining <= 0.0 {
                c.status = Status::Failed;
                self.failed += 1;
                // penalti hanya satu kali: 50% seluruh uang
                if !c.penalty_applied {
                    c.penalty_applied = true;
                    let loss = (*credits).max(0) / 2;
                    *credits -= loss;
                    c.penalty_paid = loss;
                    ev.push(format!("KONTRAK GAGAL: {} murka dan mengambil {}!", c.customer.name(), fmt_cr(loss)));
                }
            } else if remaining < c.duration * 0.15 && !c.warned {
                c.warned = true;
                ev.push(format!("PERINGATAN: kontrak {} tinggal {}!", c.customer.name(), dur_text(remaining)));
            }
        }
        while self.list.iter().filter(|c| matches!(c.status, Status::Completed | Status::Failed)).count() > 4 {
            match self.list.iter().position(|c| matches!(c.status, Status::Completed | Status::Failed)) {
                Some(i) => {
                    self.list.remove(i);
                }
                None => break,
            }
        }
    }

    /// Kirim produk dari storage kapal. Mengembalikan (pesan, selesai?).
    pub fn deliver(&mut self, id: u32, storage: &mut Vec<Stack>, pid: u32, now: f64, credits: &mut i64) -> Result<(String, bool), String> {
        let c = self.list.iter_mut().find(|c| c.id == id).ok_or("Kontrak tidak ditemukan")?;
        if c.status != Status::Active {
            return Err("Kontrak tidak aktif".to_string());
        }
        let mut gave = 0u32;
        for o in c.orders.iter_mut() {
            let need = o.qty - o.delivered;
            if need == 0 {
                continue;
            }
            let take = need.min(stack_count(storage, o.kind));
            if take > 0 {
                stack_remove(storage, o.kind, take);
                o.delivered += take;
                gave += take;
            }
        }
        if gave == 0 {
            return Err("Tidak ada produk yang cocok di storage kapal".to_string());
        }
        match c.contributions.iter_mut().find(|x| x.0 == pid) {
            Some(x) => x.1 += gave,
            None => c.contributions.push((pid, gave)),
        }
        if c.orders.iter().all(|o| o.delivered >= o.qty) {
            let remaining = (c.deadline - now).max(0.0);
            let bonus = (c.reward as f64 * 0.25 * (remaining / c.duration)).round() as i64;
            c.status = Status::Completed;
            c.bonus_paid = bonus;
            *credits += c.reward + bonus;
            let total: u32 = c.contributions.iter().map(|x| x.1).sum();
            let mut shares = Vec::new();
            for (p, n) in c.contributions.iter() {
                shares.push(format!("P{} {}%", p, (*n as f32 / total.max(1) as f32 * 100.0).round() as u32));
            }
            let msg = format!(
                "KONTRAK SELESAI: {} membayar {} (+bonus cepat {}). Kontribusi: {}",
                c.customer.name(),
                fmt_cr(c.reward),
                fmt_cr(bonus),
                shares.join(", ")
            );
            self.completed += 1;
            return Ok((msg, true));
        }
        Ok((format!("Terkirim {} item", gave), false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::inventory::stack_add;

    #[test]
    fn penalty_applies_once() {
        let mut rng = Rng::new(3);
        let mut b = ContractBoard::new(&mut rng);
        b.accept(1, 0.0).unwrap();
        let mut credits = 10000i64;
        let mut ev = Vec::new();
        b.tick(1.0, 7300.0, &mut rng, &mut credits, &mut ev);
        assert_eq!(credits, 5000);
        b.tick(1.0, 7400.0, &mut rng, &mut credits, &mut ev);
        assert_eq!(credits, 5000);
        assert_eq!(b.list[0].status, Status::Failed);
    }

    #[test]
    fn deliver_pays_reward() {
        let mut rng = Rng::new(3);
        let mut b = ContractBoard::new(&mut rng);
        b.accept(1, 0.0).unwrap();
        let mut st = Vec::new();
        stack_add(&mut st, ItemKind::AlienProteinPack, 5);
        stack_add(&mut st, ItemKind::GalacticNutrientBar, 3);
        stack_add(&mut st, ItemKind::RareCreatureExtract, 2);
        let mut credits = 0i64;
        let (_, done) = b.deliver(1, &mut st, 0, 0.0, &mut credits).unwrap();
        assert!(done);
        assert!(credits >= 25000);
        assert!(st.is_empty());
    }
}
