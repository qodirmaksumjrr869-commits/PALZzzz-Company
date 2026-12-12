//! MARS - Fasilitas penelitian terbengkalai di permukaan merah. Badai debu dan terowongan laboratorium.
use super::{PlanetDef, PlanetId};
use crate::economy::inventory::ItemKind as K;
use crate::engine::lighting::Atmosphere;

/// Legenda: # = &% dinding (4 jenis), . lantai, S titik pendaratan/ramp, L loot, M mineral, A sarang alien.
pub const MAP: &str = r"
##%##=###%####=###=#####%##%######=&####
%#####=##=########%###%####%%##&####%=##
#######%#####%#%%##%##L...##.....##=##%#
###%&##S....##=###=&=%L....L.....=####=#
####%##.....#=#%&#####L...##.....%==####
#=#####.....=#=##=###%#%.###.....#=#=#=#
%#==###....................A.....%#==#%#
=##%==#.....####%#######.#&#.###.#######
#######.....%#&#=#%=####.###.##=L##=###=
=####&#%#.%%######=####......%##.=###=##
#####=&#%.#####%%##%##=A.....###.#%#####
#####=##.................L...#.....#####
#%####%#..L.%#%%###=%##......#.....#####
####%##=.....A.......A.....A.L.L...#=##%
#=#####.....##............=#.=...L.####%
%##=###.....##.......%##.#%=.=....A#####
%##%##&.....%=####==##=%.#=&.#%#%%##%##&
&%%####.##=%##%###%=####.%##.#%###=%##&#
==#&##&.#######%#######=.=%#.######%####
###.....L..===#==%##=%#%.#...L.&###%%#=#
###......L.###%####%#%=%.A.....&#=##=#=#
&##........##%##&=%%##=###...A.#=###%&%=
###..L.....%%######=##########=##%#####%
##%#####%&%####%###%=%###%#####%###=%###
###=##=##%#=###=%&##=#=###&##%=%#=######
#=%#=#%####%=%###&#%#===#######=####%###
";

pub fn def() -> PlanetDef {
    PlanetDef {
        id: PlanetId::Mars,
        name: "MARS",
        desc: "Fasilitas penelitian terbengkalai di permukaan merah. Badai debu dan terowongan laboratorium.",
        mission: "Telusuri laboratorium dan kumpulkan sampel biologis.",
        danger: 1,
        unlock_cost: 0,
        atm: Atmosphere { ceiling: [90,45,30], floor: [70,35,25], fog: [150,70,40], fog_density: 0.05, ambient: 0.30, walls: [[150,80,55],[120,95,85],[170,110,70],[100,60,50]] },
        hazard_dps: 0.0,
        oxygen_drain: 0.35,
        wind: 1.0,
        species: &["dust_grazer", "rust_stalker", "burrow_lurker"],
        loot: &[K::ProtoplasmGel, K::ProtoplasmGel, K::SporeMeat, K::MedKit, K::OxygenCanister],
        minerals: &[],
        demand: &[(K::AlienProteinPack, 1.3), (K::Cobaltite, 1.2)],
        map: MAP,
    }
}
