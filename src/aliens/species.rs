//! Ekosistem alien orisinal: 26 spesies, 6 kelas perilaku.
use crate::economy::inventory::ItemKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlienClass {
    Passive,
    Defensive,
    Aggressive,
    Ambush,
    Rare,
    Boss,
}

impl AlienClass {
    pub fn name(self) -> &'static str {
        match self {
            AlienClass::Passive => "Passive",
            AlienClass::Defensive => "Defensive",
            AlienClass::Aggressive => "Aggressive",
            AlienClass::Ambush => "Ambush",
            AlienClass::Rare => "Rare",
            AlienClass::Boss => "Boss",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ability {
    None,
    /// lonjakan kecepatan periodik
    Charge,
    /// berteleportasi pendek saat terdesak
    Blink,
    /// serangan menguras oksigen, bukan HP
    Drain,
}

pub struct Species {
    pub id: &'static str,
    pub name: &'static str,
    pub class: AlienClass,
    pub hp: f32,
    pub speed: f32,
    pub danger: u8,
    pub detect: f32,
    pub damage: f32,
    pub ability: Ability,
    pub drop: ItemKind,
    pub drop_qty: u32,
    pub shape: u8,
    pub color: [u8; 3],
    pub eye: [u8; 3],
    pub size: f32,
}

macro_rules! sp {
    ($id:expr, $name:expr, $class:ident, $hp:expr, $speed:expr, $danger:expr, $detect:expr, $dmg:expr, $ab:ident, $drop:ident, $q:expr, $shape:expr, $col:expr, $eye:expr, $size:expr) => {
        Species {
            id: $id,
            name: $name,
            class: AlienClass::$class,
            hp: $hp,
            speed: $speed,
            danger: $danger,
            detect: $detect,
            damage: $dmg,
            ability: Ability::$ab,
            drop: ItemKind::$drop,
            drop_qty: $q,
            shape: $shape,
            color: $col,
            eye: $eye,
            size: $size,
        }
    };
}

pub const SPECIES: &[Species] = &[
    // MARS
    sp!("dust_grazer", "Dust Grazer", Passive, 30.0, 1.2, 1, 4.0, 5.0, None, ProtoplasmGel, 2, 0, [200, 170, 110], [255, 240, 120], 0.55),
    sp!("rust_stalker", "Rust Stalker", Aggressive, 45.0, 2.4, 2, 9.0, 12.0, None, SporeMeat, 1, 1, [190, 80, 50], [255, 220, 60], 0.8),
    sp!("burrow_lurker", "Burrow Lurker", Ambush, 40.0, 3.0, 3, 3.0, 18.0, None, CrystalScales, 1, 2, [150, 100, 70], [255, 60, 40], 0.6),
    // VENUS
    sp!("smog_drifter", "Smog Drifter", Passive, 25.0, 1.0, 1, 4.0, 4.0, None, ProtoplasmGel, 2, 4, [220, 160, 60], [255, 255, 160], 0.6),
    sp!("furnace_guard", "Furnace Guard", Defensive, 80.0, 1.8, 2, 6.0, 16.0, None, CrystalScales, 2, 1, [230, 110, 40], [255, 255, 120], 0.9),
    sp!("ash_hunter", "Ash Hunter", Aggressive, 55.0, 2.8, 3, 10.0, 14.0, None, SporeMeat, 2, 2, [120, 100, 100], [255, 80, 60], 0.7),
    sp!("cinder_queen", "Cinder Queen", Boss, 300.0, 2.0, 5, 12.0, 30.0, Charge, AncientRoe, 1, 3, [255, 90, 30], [255, 255, 80], 1.2),
    // MERCURY
    sp!("slag_beetle", "Slag Beetle", Defensive, 70.0, 1.6, 2, 5.0, 14.0, None, CrystalScales, 2, 2, [110, 110, 120], [255, 200, 80], 0.6),
    sp!("glint_wraith", "Glint Wraith", Rare, 35.0, 3.2, 3, 8.0, 10.0, Blink, VoidEssence, 1, 4, [200, 220, 255], [120, 255, 255], 0.7),
    sp!("lode_titan", "Lode Titan", Boss, 350.0, 1.8, 5, 11.0, 34.0, Charge, AncientRoe, 1, 3, [150, 140, 90], [255, 120, 40], 1.25),
    // TITAN
    sp!("frost_mole", "Frost Mole", Passive, 35.0, 1.3, 1, 4.0, 6.0, None, SporeMeat, 2, 0, [170, 200, 190], [255, 255, 255], 0.55),
    sp!("hydrocarbon_leech", "Hydrocarbon Leech", Ambush, 45.0, 2.8, 3, 3.5, 12.0, Drain, GlowGland, 1, 2, [60, 70, 40], [255, 90, 160], 0.6),
    sp!("ice_howler", "Ice Howler", Aggressive, 65.0, 2.9, 3, 10.0, 15.0, None, SporeMeat, 2, 1, [190, 220, 230], [90, 200, 255], 0.85),
    // NEPTUNE
    sp!("storm_ray", "Storm Ray", Aggressive, 60.0, 3.0, 4, 11.0, 16.0, Charge, GlowGland, 2, 4, [70, 100, 220], [255, 255, 255], 0.8),
    sp!("deep_whisper", "Deep Whisper", Rare, 40.0, 3.3, 4, 9.0, 12.0, Blink, VoidEssence, 1, 4, [30, 40, 120], [255, 120, 255], 0.75),
    sp!("abyssal_mother", "Abyssal Mother", Boss, 450.0, 2.0, 5, 13.0, 36.0, Charge, AncientRoe, 2, 3, [40, 60, 170], [255, 80, 80], 1.3),
    // URANUS
    sp!("tunnel_weaver", "Tunnel Weaver", Ambush, 55.0, 3.1, 4, 3.5, 16.0, Drain, GlowGland, 2, 2, [40, 140, 130], [255, 255, 80], 0.65),
    sp!("teal_brute", "Teal Brute", Defensive, 110.0, 1.9, 4, 6.5, 22.0, None, CrystalScales, 3, 1, [30, 170, 160], [255, 255, 255], 1.0),
    sp!("prism_stalker", "Prism Stalker", Rare, 50.0, 3.4, 4, 9.0, 14.0, Blink, VoidEssence, 2, 1, [160, 255, 220], [255, 100, 255], 0.85),
    // spesies tambahan per planet
    sp!("canyon_crawler", "Canyon Crawler", Defensive, 60.0, 1.5, 2, 6.0, 11.0, None, CrystalScales, 1, 1, [170, 120, 90], [255, 200, 80], 0.75),
    sp!("acid_mothling", "Acid Mothling", Aggressive, 40.0, 2.6, 2, 9.0, 10.0, None, GlowGland, 1, 4, [240, 200, 90], [255, 90, 60], 0.55),
    sp!("sun_skimmer", "Sun Skimmer", Passive, 30.0, 1.4, 1, 4.0, 4.0, None, ProtoplasmGel, 2, 4, [230, 230, 200], [255, 255, 120], 0.5),
    sp!("tar_wader", "Tar Wader", Defensive, 90.0, 1.5, 3, 6.0, 14.0, None, GlowGland, 2, 2, [25, 30, 22], [120, 255, 120], 0.8),
    sp!("reef_drifter", "Reef Drifter", Passive, 35.0, 1.1, 1, 4.0, 5.0, None, ProtoplasmGel, 2, 0, [90, 150, 230], [255, 255, 255], 0.6),
    sp!("prism_crawler", "Prism Crawler", Aggressive, 70.0, 2.7, 3, 9.0, 15.0, None, SporeMeat, 2, 2, [110, 230, 230], [255, 255, 120], 0.7),
    sp!("core_devourer", "Core Devourer", Boss, 600.0, 2.2, 5, 14.0, 40.0, Charge, AncientRoe, 2, 3, [20, 110, 110], [255, 60, 60], 1.35),
];

pub fn by_id(id: &str) -> Option<usize> {
    SPECIES.iter().position(|s| s.id == id)
}
