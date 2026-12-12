//! Sistem misi: 8 jenis misi dengan objective, reward, difficulty, lokasi, batas waktu, status, progress.
use crate::common::{fmt_cr, Rng};
use crate::economy::inventory::{Category, ItemKind, Rarity};
use crate::planets::{PlanetId, ALL_PLANETS};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionKind {
    Exploration,
    AlienCollection,
    RareMaterial,
    FoodProduction,
    Trading,
    VipContract,
    Emergency,
    PlanetDiscovery,
}

impl MissionKind {
    pub fn name(self) -> &'static str {
        match self {
            MissionKind::Exploration => "Exploration",
            MissionKind::AlienCollection => "Alien Collection",
            MissionKind::RareMaterial => "Rare Material",
            MissionKind::FoodProduction => "Food Production",
            MissionKind::Trading => "Trading",
            MissionKind::VipContract => "VIP Contract",
            MissionKind::Emergency => "Emergency",
            MissionKind::PlanetDiscovery => "Planet Discovery",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MStatus {
    Offered,
    Active,
    Done,
    Failed,
}

#[derive(Clone, Debug)]
pub enum MissionEvent {
    Visited(PlanetId),
    Collected(ItemKind, u32),
    Produced(ItemKind, u32),
    Sold(i64),
    ContractDone,
    PlanetUnlocked,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Mission {
    pub id: u32,
    pub kind: MissionKind,
    pub title: String,
    pub objective: String,
    pub target: u32,
    pub progress: u32,
    pub reward: i64,
    pub difficulty: u8,
    pub location: Option<PlanetId>,
    /// batas waktu dalam detik game (relatif), jika ada
    pub time_limit: Option<f64>,
    pub deadline: Option<f64>,
    pub status: MStatus,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MissionBoard {
    pub list: Vec<Mission>,
    pub next_id: u32,
    pub timer: f32,
}

impl MissionBoard {
    pub fn new(rng: &mut Rng, unlocked: &[PlanetId]) -> MissionBoard {
        let mut b = MissionBoard { list: Vec::new(), next_id: 1, timer: 30.0 };
        for _ in 0..5 {
            b.generate(rng, unlocked);
        }
        b
    }

    pub fn generate(&mut self, rng: &mut Rng, unlocked: &[PlanetId]) {
        let id = self.next_id;
        self.next_id += 1;
        let planet = if unlocked.is_empty() { PlanetId::Mars } else { unlocked[rng.int(unlocked.len())] };
        let pd = planet.def();
        let any_locked = ALL_PLANETS.iter().any(|p| !unlocked.contains(p));
        let mut k = rng.int(8);
        if k == 7 && !any_locked {
            k = 0;
        }
        let m = match k {
            0 => Mission {
                id,
                kind: MissionKind::Exploration,
                title: format!("Eksplorasi {}", pd.name),
                objective: format!("Mendarat di {}", pd.name),
                target: 1,
                progress: 0,
                reward: 600 + pd.danger as i64 * 250,
                difficulty: pd.danger,
                location: Some(planet),
                time_limit: None,
                deadline: None,
                status: MStatus::Offered,
            },
            1 => {
                let t = 4 + rng.int(5) as u32;
                Mission {
                    id,
                    kind: MissionKind::AlienCollection,
                    title: "Koleksi Alien".to_string(),
                    objective: format!("Kumpulkan {} material alien", t),
                    target: t,
                    progress: 0,
                    reward: t as i64 * 130,
                    difficulty: 2,
                    location: None,
                    time_limit: None,
                    deadline: None,
                    status: MStatus::Offered,
                }
            }
            2 => {
                let t = 1 + rng.int(2) as u32;
                Mission {
                    id,
                    kind: MissionKind::RareMaterial,
                    title: "Material Langka".to_string(),
                    objective: format!("Kumpulkan {} material/mineral langka", t),
                    target: t,
                    progress: 0,
                    reward: t as i64 * 900,
                    difficulty: 3,
                    location: None,
                    time_limit: None,
                    deadline: None,
                    status: MStatus::Offered,
                }
            }
            3 => {
                let t = 3 + rng.int(4) as u32;
                Mission {
                    id,
                    kind: MissionKind::FoodProduction,
                    title: "Produksi Makanan".to_string(),
                    objective: format!("Produksi {} makanan", t),
                    target: t,
                    progress: 0,
                    reward: t as i64 * 260,
                    difficulty: 2,
                    location: None,
                    time_limit: None,
                    deadline: None,
                    status: MStatus::Offered,
                }
            }
            4 => {
                let t = 3000 + rng.int(4) as u32 * 1000;
                Mission {
                    id,
                    kind: MissionKind::Trading,
                    title: "Perdagangan".to_string(),
                    objective: format!("Hasilkan {} dari penjualan", fmt_cr(t as i64)),
                    target: t,
                    progress: 0,
                    reward: t as i64 / 4,
                    difficulty: 2,
                    location: None,
                    time_limit: None,
                    deadline: None,
                    status: MStatus::Offered,
                }
            }
            5 => Mission {
                id,
                kind: MissionKind::VipContract,
                title: "Kontrak VIP".to_string(),
                objective: "Selesaikan 1 kontrak VIP".to_string(),
                target: 1,
                progress: 0,
                reward: 2500,
                difficulty: 3,
                location: None,
                time_limit: None,
                deadline: None,
                status: MStatus::Offered,
            },
            6 => Mission {
                id,
                kind: MissionKind::Emergency,
                title: format!("DARURAT {}", pd.name),
                objective: format!("Ambil 2 Data Chip di {} sebelum waktu habis", pd.name),
                target: 2,
                progress: 0,
                reward: 3000 + pd.danger as i64 * 500,
                difficulty: pd.danger.max(2),
                location: Some(planet),
                time_limit: Some(5400.0),
                deadline: None,
                status: MStatus::Offered,
            },
            _ => Mission {
                id,
                kind: MissionKind::PlanetDiscovery,
                title: "Temukan Planet Baru".to_string(),
                objective: "Buka (unlock) satu planet baru".to_string(),
                target: 1,
                progress: 0,
                reward: 2000,
                difficulty: 2,
                location: None,
                time_limit: None,
                deadline: None,
                status: MStatus::Offered,
            },
        };
        self.list.push(m);
    }

    pub fn accept(&mut self, id: u32, now: f64) -> Result<String, String> {
        if self.list.iter().filter(|m| m.status == MStatus::Active).count() >= 3 {
            return Err("Maksimal 3 misi aktif".to_string());
        }
        let m = self.list.iter_mut().find(|m| m.id == id).ok_or("Misi tidak ditemukan")?;
        if m.status != MStatus::Offered {
            return Err("Misi tidak tersedia".to_string());
        }
        m.status = MStatus::Active;
        if let Some(t) = m.time_limit {
            m.deadline = Some(now + t);
        }
        Ok(format!("Misi diterima: {}", m.title))
    }

    /// Jumlah Data Chip yang masih dibutuhkan misi darurat aktif di planet `p`.
    pub fn emergency_need(&self, p: PlanetId) -> u32 {
        self.list
            .iter()
            .filter(|m| m.status == MStatus::Active && m.kind == MissionKind::Emergency && m.location == Some(p))
            .map(|m| m.target.saturating_sub(m.progress))
            .sum()
    }

    /// Mengembalikan daftar (judul, reward) misi yang selesai karena event ini.
    pub fn on_event(&mut self, ev: &MissionEvent) -> Vec<(String, i64)> {
        let mut done = Vec::new();
        for m in self.list.iter_mut() {
            if m.status != MStatus::Active {
                continue;
            }
            match (m.kind, ev) {
                (MissionKind::Exploration, MissionEvent::Visited(p)) if m.location == Some(*p) => m.progress = m.target,
                (MissionKind::AlienCollection, MissionEvent::Collected(k, q)) if k.def().cat == Category::Materials => m.progress += *q,
                (MissionKind::RareMaterial, MissionEvent::Collected(k, q))
                    if matches!(k.def().cat, Category::Materials | Category::Minerals) && k.def().rarity >= Rarity::Rare =>
                {
                    m.progress += *q
                }
                (MissionKind::FoodProduction, MissionEvent::Produced(_, q)) => m.progress += *q,
                (MissionKind::Trading, MissionEvent::Sold(v)) => m.progress += (*v).max(0) as u32,
                (MissionKind::VipContract, MissionEvent::ContractDone) => m.progress += 1,
                (MissionKind::Emergency, MissionEvent::Collected(ItemKind::DataChip, q)) => m.progress += *q,
                (MissionKind::PlanetDiscovery, MissionEvent::PlanetUnlocked) => m.progress += 1,
                _ => {}
            }
            if m.progress >= m.target {
                m.status = MStatus::Done;
                done.push((m.title.clone(), m.reward));
            }
        }
        done
    }

    pub fn tick(&mut self, dt: f32, now: f64, rng: &mut Rng, unlocked: &[PlanetId], ev: &mut Vec<String>) {
        for m in self.list.iter_mut() {
            if m.status == MStatus::Active {
                if let Some(d) = m.deadline {
                    if now >= d {
                        m.status = MStatus::Failed;
                        ev.push(format!("Misi gagal (waktu habis): {}", m.title));
                    }
                }
            }
        }
        while self.list.iter().filter(|m| matches!(m.status, MStatus::Done | MStatus::Failed)).count() > 3 {
            match self.list.iter().position(|m| matches!(m.status, MStatus::Done | MStatus::Failed)) {
                Some(i) => {
                    self.list.remove(i);
                }
                None => break,
            }
        }
        self.timer -= dt;
        let offered = self.list.iter().filter(|m| m.status == MStatus::Offered).count();
        if self.timer <= 0.0 && offered < 5 {
            self.generate(rng, unlocked);
            self.timer = 30.0;
        }
    }
}
