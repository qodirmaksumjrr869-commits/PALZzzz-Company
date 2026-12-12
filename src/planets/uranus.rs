//! URANUS - Labirin industri bawah tanah biru kehijauan. Terowongan sempit penuh alien unik.
use super::{PlanetDef, PlanetId};
use crate::economy::inventory::ItemKind as K;
use crate::engine::lighting::Atmosphere;

/// Legenda: # = &% dinding (4 jenis), . lantai, S titik pendaratan/ramp, L loot, M mineral, A sarang alien.
pub const MAP: &str = r"
##&%%&=&###&&&###=#&%##&#%%%##%&=####
&S........#......L......&....A......#
%#.##&###.%########.&#%.&.##&%#.#&#.=
#.........#A......=.&.=.#.L.........#
%.&&##.%#.&.&&&=%.%.&.&.#&=#......#&&
%...=.......&...&...#...&.#A........#
%##.=.&.%=%&###.##=.#.###.#.......#&=
&...#.&.......#..L..%...#........A..%
&.###&#&=&&#&L&.###L#L#.%=&.##&.%#%.#
%...........&.#.......&.......#...#.&
#%#%=&&.#&#.#.&.L.....#&%##&&.%.##%.&
#.....%...=...#....A........&.#.#...&
#.#.#.#%%.##&&&.......&#=&###.##%.#.#
#.#A#...#...%.......A.%...#...#...&.&
&=&.=&#.#.=.&.%.......&.%.=.##=.#&%&%
=...#.#...%...#....L....=.=...%.....=
=.&=%.##&#&##&%.%#%#&#.#&.##=.=.&&#.#
#...........................&.%.#...&
%.#......%&%##=###&#&%&&%&#%#.&.#.&&#
=.#........A.....L.L=LA.......#.#...=
&%&.....L.#&#####=%.#.%&###%#&&##.=.=
#...........L.=.....#...#...#...%.#.#
%.&##.%.=&%#=.#.%.#L&=#.=.&...&.##%.#
&.....%.........#.&.......#...=.....=
#&###&##==##%#&#&###&%#%&#%&#%&#&#&##
";

pub fn def() -> PlanetDef {
    PlanetDef {
        id: PlanetId::Uranus,
        name: "URANUS",
        desc: "Labirin industri bawah tanah biru kehijauan. Terowongan sempit penuh alien unik.",
        mission: "Temukan jalan di labirin dan kalahkan Core Devourer.",
        danger: 5,
        unlock_cost: 28000,
        atm: Atmosphere { ceiling: [10,45,45], floor: [15,70,65], fog: [25,110,100], fog_density: 0.09, ambient: 0.22, walls: [[40,150,140],[30,100,100],[80,190,170],[20,70,80]] },
        hazard_dps: 0.9,
        oxygen_drain: 0.8,
        wind: 0.3,
        species: &["tunnel_weaver", "teal_brute", "prism_stalker", "core_devourer"],
        loot: &[K::GlowGland, K::CrystalScales, K::VoidEssence, K::AncientRoe],
        minerals: &[],
        demand: &[(K::PremiumSpaceMeal, 1.6), (K::AncientRoe, 1.3), (K::VoidEssence, 1.3)],
        map: MAP,
    }
}
