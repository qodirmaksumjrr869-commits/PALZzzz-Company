//! VENUS - Kompleks industri berkabut dengan pipa dan mesin. Suhu lingkungan berbahaya tanpa Protective Suit.
use super::{PlanetDef, PlanetId};
use crate::economy::inventory::ItemKind as K;
use crate::engine::lighting::Atmosphere;

/// Legenda: # = &% dinding (4 jenis), . lantai, S titik pendaratan/ramp, L loot, M mineral, A sarang alien.
pub const MAP: &str = r"
&#&####&#######%###&#&######&&#&#&##
#S.........&#..........#&..........#
%......==..##L......==.##..........%
#......==..#%.......==.&#..........#
#..........##..........##..........#
#..................................#
%......A.............A....A........#
&..........##.A........##..........#
#...==..A..&#..........#&.......==.#
#...==.....##..........##.......==.#
%......L...##..........&#..........#
&&###..&#######&%..###&%#&###..%&%#&
#&###..&#&####&##..##########..####%
#..........##..........##..........&
%..LA......#%......A...##..........#
&..........&#..........##.......==.#
#..........##.L....A...%#.==....==.#
#.........................==.L..L..#
#........L.....L........L..........#
#..........##..L.......##..........#
#..........&#..........##..........#
#....AL....%#L.........&#..........&
%L.........##.........L&&..........#
##%#######&#%%###%&#################
#########%############%#&##%&##%####
##&&########%#######%######&##%#####
";

pub fn def() -> PlanetDef {
    PlanetDef {
        id: PlanetId::Venus,
        name: "VENUS",
        desc: "Kompleks industri berkabut dengan pipa dan mesin. Suhu lingkungan berbahaya tanpa Protective Suit.",
        mission: "Cari bahan di area industri dan waspadai Cinder Queen.",
        danger: 2,
        unlock_cost: 2500,
        atm: Atmosphere { ceiling: [120,60,15], floor: [90,50,20], fog: [220,120,30], fog_density: 0.08, ambient: 0.32, walls: [[190,100,40],[140,80,40],[100,70,60],[210,140,60]] },
        hazard_dps: 1.4,
        oxygen_drain: 0.5,
        wind: 0.4,
        species: &["smog_drifter", "furnace_guard", "ash_hunter", "cinder_queen"],
        loot: &[K::SporeMeat, K::CrystalScales, K::GlowGland, K::MedKit, K::OxygenCanister],
        minerals: &[],
        demand: &[(K::BioEnergyFood, 1.4), (K::SyntheticAlienMeat, 1.2)],
        map: MAP,
    }
}
