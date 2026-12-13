//! Katalog item + helper tumpukan (stack) yang dipakai inventaris pemain dan storage kapal.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemKind {
    Flashlight,
    AdvFlashlight,
    MotionScanner,
    ThermalScanner,
    Radar,
    ProtectiveSuit,
    OxygenTank,
    StorageBackpack,
    StunDevice,
    MiningTool,
    PortableScanner,
    FoodProcessor,
    IndustrialCooker,
    VacuumSealer,
    RefrigeratedStorage,
    QualityScanner,
    PackagingMachine,
    AdvancedLab,
    ProtoplasmGel,
    SporeMeat,
    CrystalScales,
    GlowGland,
    VoidEssence,
    AncientRoe,
    Cobaltite,
    Lumium,
    AlienProteinPack,
    SyntheticAlienMeat,
    GalacticNutrientBar,
    BioEnergyFood,
    RareCreatureExtract,
    PremiumSpaceMeal,
    MedKit,
    OxygenCanister,
    DataChip,
    BioGoggles,
    PlasmaBlade,
    ShockBaton,
    PowerHammer,
    PulsePistol,
    PlasmaRifle,
    ScatterCannon,
    RescueRope,
    GrapplingHook,
}

pub const ALL_ITEMS: &[ItemKind] = &[
    ItemKind::Flashlight,
    ItemKind::AdvFlashlight,
    ItemKind::MotionScanner,
    ItemKind::ThermalScanner,
    ItemKind::Radar,
    ItemKind::ProtectiveSuit,
    ItemKind::OxygenTank,
    ItemKind::StorageBackpack,
    ItemKind::StunDevice,
    ItemKind::MiningTool,
    ItemKind::PortableScanner,
    ItemKind::FoodProcessor,
    ItemKind::IndustrialCooker,
    ItemKind::VacuumSealer,
    ItemKind::RefrigeratedStorage,
    ItemKind::QualityScanner,
    ItemKind::PackagingMachine,
    ItemKind::AdvancedLab,
    ItemKind::ProtoplasmGel,
    ItemKind::SporeMeat,
    ItemKind::CrystalScales,
    ItemKind::GlowGland,
    ItemKind::VoidEssence,
    ItemKind::AncientRoe,
    ItemKind::Cobaltite,
    ItemKind::Lumium,
    ItemKind::AlienProteinPack,
    ItemKind::SyntheticAlienMeat,
    ItemKind::GalacticNutrientBar,
    ItemKind::BioEnergyFood,
    ItemKind::RareCreatureExtract,
    ItemKind::PremiumSpaceMeal,
    ItemKind::MedKit,
    ItemKind::OxygenCanister,
    ItemKind::DataChip,
    ItemKind::BioGoggles,
    ItemKind::PlasmaBlade,
    ItemKind::ShockBaton,
    ItemKind::PowerHammer,
    ItemKind::PulsePistol,
    ItemKind::PlasmaRifle,
    ItemKind::ScatterCannon,
    ItemKind::RescueRope,
    ItemKind::GrapplingHook,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Category {
    Hunting,
    Cooking,
    Materials,
    Food,
    Minerals,
    Mission,
    Consumable,
    Weapon,
}

impl Category {
    pub fn name(self) -> &'static str {
        match self {
            Category::Hunting => "Hunting Equipment",
            Category::Cooking => "Cooking Equipment",
            Category::Materials => "Alien Materials",
            Category::Food => "Food Products",
            Category::Minerals => "Minerals",
            Category::Mission => "Mission Items",
            Category::Consumable => "Consumables",
            Category::Weapon => "Weapons",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}

impl Rarity {
    pub fn name(self) -> &'static str {
        match self {
            Rarity::Common => "Umum",
            Rarity::Uncommon => "Tidak Umum",
            Rarity::Rare => "Langka",
            Rarity::Epic => "Epik",
        }
    }
    pub fn color(self) -> [u8; 3] {
        match self {
            Rarity::Common => [200, 200, 200],
            Rarity::Uncommon => [90, 220, 120],
            Rarity::Rare => [90, 150, 255],
            Rarity::Epic => [230, 110, 255],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EquipSlot {
    Light,
    Suit,
    Tank,
    Pack,
    Scanner,
    Radar,
    Stun,
    Mining,
    Portable,
    Eyes,
}

/// Parameter satu senjata. Tangan kosong = `fist()`.
#[derive(Clone, Copy, Debug)]
pub struct WeaponDef {
    pub ranged: bool,
    pub dmg: f32,
    pub range: f32,
    /// setengah sudut kerucut bidik (radian)
    pub cone: f32,
    /// jeda antar serangan (detik)
    pub cd: f32,
    pub stun: f32,
    /// jumlah alien maksimum yang kena sekali serang
    pub targets: usize,
}

pub fn fist() -> WeaponDef {
    WeaponDef { ranged: false, dmg: 8.0, range: 1.9, cone: 0.7, cd: 0.7, stun: 0.0, targets: 1 }
}

#[derive(Clone, Copy, Debug)]
pub struct ItemDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub cat: Category,
    pub rarity: Rarity,
    /// harga beli di marketplace
    pub price: i64,
    /// harga jual dasar
    pub sell: i64,
    pub weight: f32,
    pub slot: Option<EquipSlot>,
    pub shop: bool,
}

#[allow(clippy::too_many_arguments)]
fn d(name: &'static str, desc: &'static str, cat: Category, rarity: Rarity, price: i64, sell: i64, weight: f32, slot: Option<EquipSlot>, shop: bool) -> ItemDef {
    ItemDef { name, desc, cat, rarity, price, sell, weight, slot, shop }
}

impl ItemKind {
    pub fn def(self) -> ItemDef {
        use Category as C;
        use EquipSlot as S;
        use ItemKind::*;
        use Rarity as R;
        match self {
            Flashlight => d("Flashlight", "Senter standar, jangkauan 8 m.", C::Hunting, R::Common, 250, 100, 0.6, Some(S::Light), true),
            AdvFlashlight => d("Advanced Flashlight", "Senter kuat, jangkauan 13 m.", C::Hunting, R::Uncommon, 1100, 450, 0.9, Some(S::Light), true),
            MotionScanner => d("Motion Scanner", "Radar gerak: alien yang bergerak terlihat dalam 12 m.", C::Hunting, R::Uncommon, 900, 350, 1.0, Some(S::Scanner), true),
            ThermalScanner => d("Thermal Scanner", "Mendeteksi semua alien dalam 18 m, termasuk yang diam.", C::Hunting, R::Rare, 1800, 700, 1.2, Some(S::Scanner), true),
            Radar => d("Radar", "Menampilkan peta dinding di sekitar pada radar.", C::Hunting, R::Uncommon, 1200, 480, 1.0, Some(S::Radar), true),
            ProtectiveSuit => d("Protective Suit", "Damage -35% dan kebal bahaya lingkungan.", C::Hunting, R::Uncommon, 1500, 600, 3.0, Some(S::Suit), true),
            OxygenTank => d("Oxygen Tank", "Oksigen maksimum +50.", C::Hunting, R::Common, 700, 280, 2.0, Some(S::Tank), true),
            StorageBackpack => d("Storage Backpack", "Kapasitas bawaan +25 kg.", C::Hunting, R::Common, 800, 320, 1.0, Some(S::Pack), true),
            StunDevice => d("Stun Device", "Setrum jarak jauh: damage 25 + stun. Tombol ATK.", C::Hunting, R::Rare, 1300, 520, 1.5, Some(S::Stun), true),
            MiningTool => d("Mining Tool", "Wajib untuk mengambil mineral.", C::Hunting, R::Common, 950, 380, 2.0, Some(S::Mining), true),
            PortableScanner => d("Portable Scanner", "Menandai lokasi barang pada radar.", C::Hunting, R::Uncommon, 1000, 400, 0.8, Some(S::Portable), true),
            FoodProcessor => d("Food Processor", "Mesin pengolah bahan mentah.", C::Cooking, R::Uncommon, 3000, 0, 0.0, None, true),
            IndustrialCooker => d("Industrial Cooker", "Mesin memasak skala industri.", C::Cooking, R::Rare, 4500, 0, 0.0, None, true),
            VacuumSealer => d("Vacuum Sealer", "Mengemas vakum produk bernilai tinggi.", C::Cooking, R::Uncommon, 2200, 0, 0.0, None, true),
            RefrigeratedStorage => d("Refrigerated Storage", "Kapasitas penyimpanan makanan +40.", C::Cooking, R::Uncommon, 1800, 0, 0.0, None, true),
            QualityScanner => d("Quality Scanner", "Harga jual makanan +15%.", C::Cooking, R::Uncommon, 2000, 0, 0.0, None, true),
            PackagingMachine => d("Packaging Machine", "Mengemas produk makanan.", C::Cooking, R::Uncommon, 2500, 0, 0.0, None, true),
            AdvancedLab => d("Advanced Laboratory", "Membuka resep ekstrak langka dan hidangan premium.", C::Cooking, R::Epic, 9000, 0, 0.0, None, true),
            ProtoplasmGel => d("Protoplasm Gel", "Gel biologis dasar alien.", C::Materials, R::Common, 0, 60, 0.5, None, false),
            SporeMeat => d("Spore Meat", "Daging berspora, bahan protein.", C::Materials, R::Common, 0, 90, 1.0, None, false),
            CrystalScales => d("Crystal Scales", "Sisik kristal bernutrisi.", C::Materials, R::Uncommon, 0, 140, 0.8, None, false),
            GlowGland => d("Glow Gland", "Kelenjar berpendar penuh energi.", C::Materials, R::Uncommon, 0, 200, 0.6, None, false),
            VoidEssence => d("Void Essence", "Esens langka dari alien rahasia.", C::Materials, R::Rare, 0, 650, 0.4, None, false),
            AncientRoe => d("Ancient Roe", "Telur kuno dari alien bos.", C::Materials, R::Epic, 0, 1200, 1.5, None, false),
            Cobaltite => d("Cobaltite", "Mineral kobalt.", C::Minerals, R::Uncommon, 0, 110, 1.5, None, false),
            Lumium => d("Lumium", "Mineral berpendar langka.", C::Minerals, R::Rare, 0, 480, 1.0, None, false),
            AlienProteinPack => d("Alien Protein Pack", "Paket protein alien siap jual.", C::Food, R::Common, 0, 420, 0.8, None, false),
            SyntheticAlienMeat => d("Synthetic Alien Meat", "Daging sintetis olahan.", C::Food, R::Uncommon, 0, 600, 1.0, None, false),
            GalacticNutrientBar => d("Galactic Nutrient Bar", "Batang nutrisi galaksi.", C::Food, R::Uncommon, 0, 520, 0.5, None, false),
            BioEnergyFood => d("Bio-Energy Food", "Makanan berenergi hayati.", C::Food, R::Rare, 0, 780, 0.8, None, false),
            RareCreatureExtract => d("Rare Creature Extract", "Ekstrak makhluk langka.", C::Food, R::Rare, 0, 1800, 0.5, None, false),
            PremiumSpaceMeal => d("Premium Space Meal", "Hidangan luar angkasa kelas atas.", C::Food, R::Epic, 0, 3000, 1.0, None, false),
            MedKit => d("Med Kit", "Memulihkan 50 HP.", C::Consumable, R::Common, 200, 60, 0.4, None, true),
            OxygenCanister => d("Oxygen Canister", "Memulihkan 50 oksigen.", C::Consumable, R::Common, 150, 40, 0.5, None, true),
            DataChip => d("Data Chip", "Chip data misi darurat.", C::Mission, R::Rare, 0, 0, 0.1, None, false),
            BioGoggles => d("Bio-Scan Goggles", "Kacamata hijau: layar kehijauan + bar darah alien (sehat/sekarat).", C::Hunting, R::Rare, 1600, 640, 0.5, Some(S::Eyes), true),
            PlasmaBlade => d("Plasma Blade", "Pisau plasma jarak dekat. Damage 18, cepat.", C::Weapon, R::Uncommon, 900, 360, 1.0, None, true),
            ShockBaton => d("Shock Baton", "Tongkat setrum jarak dekat: damage 12 + setrum 1 dtk.", C::Weapon, R::Uncommon, 1100, 440, 1.2, None, true),
            PowerHammer => d("Power Hammer", "Palu berat jarak dekat: damage 34, ayunan lambat.", C::Weapon, R::Rare, 2400, 960, 3.0, None, true),
            PulsePistol => d("Pulse Pistol", "Pistol energi jarak jauh. Damage 14, jangkauan 14 m.", C::Weapon, R::Uncommon, 1500, 600, 1.0, None, true),
            PlasmaRifle => d("Plasma Rifle", "Senapan plasma jarak jauh. Damage 22, jangkauan 18 m.", C::Weapon, R::Rare, 3200, 1280, 2.5, None, true),
            RescueRope => d("Tali Penyelamat", "Lempar ke teman yang terjebak (rawa Titan) lalu tarik pelan-pelan. Butuh teman.", C::Hunting, R::Uncommon, 450, 180, 1.0, None, true),
            GrapplingHook => d("Grappling Hook", "Pengait 3 cakar besi + tali kuat. Lempar ke mana saja untuk menarik diri keluar dari rawa.", C::Hunting, R::Rare, 1800, 720, 1.8, None, true),
            ScatterCannon => d("Scatter Cannon", "Shotgun energi: damage besar, bisa kena beberapa alien.", C::Weapon, R::Epic, 3800, 1520, 3.5, None, true),
        }
    }

    /// Data senjata (None = bukan senjata).
    pub fn weapon(self) -> Option<WeaponDef> {
        use ItemKind::*;
        let w = |ranged: bool, dmg: f32, range: f32, cone: f32, cd: f32, stun: f32, targets: usize| WeaponDef { ranged, dmg, range, cone, cd, stun, targets };
        match self {
            PlasmaBlade => Some(w(false, 18.0, 2.0, 0.8, 0.45, 0.0, 1)),
            ShockBaton => Some(w(false, 12.0, 2.0, 0.8, 0.55, 1.0, 1)),
            PowerHammer => Some(w(false, 34.0, 2.1, 0.9, 1.1, 0.0, 2)),
            PulsePistol => Some(w(true, 14.0, 14.0, 0.35, 0.4, 0.0, 1)),
            PlasmaRifle => Some(w(true, 22.0, 18.0, 0.3, 0.7, 0.0, 1)),
            ScatterCannon => Some(w(true, 40.0, 8.0, 0.6, 1.3, 0.0, 3)),
            _ => None,
        }
    }

    pub fn is_weapon(self) -> bool {
        self.weapon().is_some()
    }

    pub fn is_machine(self) -> bool {
        self.def().cat == Category::Cooking
    }
    pub fn is_food(self) -> bool {
        self.def().cat == Category::Food
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stack {
    pub kind: ItemKind,
    pub qty: u32,
}

pub fn stack_count(v: &[Stack], k: ItemKind) -> u32 {
    v.iter().filter(|s| s.kind == k).map(|s| s.qty).sum()
}

pub fn stack_add(v: &mut Vec<Stack>, k: ItemKind, q: u32) {
    if q == 0 {
        return;
    }
    if let Some(s) = v.iter_mut().find(|s| s.kind == k) {
        s.qty += q;
    } else {
        v.push(Stack { kind: k, qty: q });
    }
}

pub fn stack_remove(v: &mut Vec<Stack>, k: ItemKind, q: u32) -> bool {
    if stack_count(v, k) < q {
        return false;
    }
    if let Some(i) = v.iter().position(|s| s.kind == k) {
        v[i].qty -= q;
        if v[i].qty == 0 {
            v.remove(i);
        }
    }
    true
}

pub fn stack_weight(v: &[Stack]) -> f32 {
    v.iter().map(|s| s.kind.def().weight * s.qty as f32).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stacks() {
        let mut v = Vec::new();
        stack_add(&mut v, ItemKind::SporeMeat, 3);
        stack_add(&mut v, ItemKind::SporeMeat, 2);
        assert_eq!(stack_count(&v, ItemKind::SporeMeat), 5);
        assert!(!stack_remove(&mut v, ItemKind::SporeMeat, 9));
        assert!(stack_remove(&mut v, ItemKind::SporeMeat, 5));
        assert!(v.is_empty());
    }
    #[test]
    fn weapons_have_stats() {
        let n = ALL_ITEMS.iter().filter(|k| k.is_weapon()).count();
        assert_eq!(n, 6);
        for k in ALL_ITEMS {
            if k.def().cat == Category::Weapon {
                assert!(k.is_weapon(), "{:?} tanpa data senjata", k);
            }
        }
        assert!(ItemKind::PlasmaRifle.weapon().map_or(false, |w| w.ranged));
        assert!(ItemKind::BioGoggles.def().shop);
    }

    #[test]
    fn catalog_complete() {
        assert_eq!(ALL_ITEMS.len(), 44);
        assert_eq!(ItemKind::Flashlight.def().price, 250);
        assert_eq!(ItemKind::ProtectiveSuit.def().price, 1500);
        assert_eq!(ItemKind::IndustrialCooker.def().price, 4500);
    }
}
