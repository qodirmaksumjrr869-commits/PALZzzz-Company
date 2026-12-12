//! MERCURY - Tambang tandus dengan cahaya kontras tinggi. Mineral langka tersebar di gua-gua.
use super::{PlanetDef, PlanetId};
use crate::economy::inventory::ItemKind as K;
use crate::engine::lighting::Atmosphere;

/// Legenda: # = &% dinding (4 jenis), . lantai, S titik pendaratan/ramp, L loot, M mineral, A sarang alien.
pub const MAP: &str = r"
%####&##########&##%%%##&#%##&%%##%&##%%%%##
###%##%#####%%%#&##%#&%#&&%%%###%=#&#####%#%
%%#%#%&#%####%&#######&#%##%%#############%#
#%#####%%####%#######%##%#######&#########%#
#%%#%#%=####=#&%#%#%%%%#&##&####&#########&#
###%%=#&%####%%%##&%&##%#&##&##%#&#%#%####%&
&###%###%###%&%&.L...A&&####%#####%%%%%#%#&%
%#&###%%#%&####%.....A.###&##%####%%###%####
%=#=####%%=%###%........#%.LL&%##%#=&%##=#%=
&%#%#%&#%.L#=#%%.....A..A....&###&%#####=##&
#####%#=....#%=#%...&##..L..%%%#%########%%=
%####&#......####....#.....#%%#%#####%%%&#%&
&####&S.......&&.L.........###%########&%%%&
##=%%#........%#MM.......M.#=##########&#%#&
&####.........%#........M..#############&#%#
%####........###%..M.A.....%=%##########=##%
=##%.....##%####%...ML..M...#%=%=#####%##%%#
%##.....#%%&%###..L........A##########%##%#%
###.....#%&&=#=............&#####%#%###%###&
=%#......#%##%...........L#%%=%#%#####%#%#&#
%%%.........L...M.......%#%##%=##%#########&
###%A............L.....%##&##%###########=#%
%#%%...###%#....A...L..&#&####%##########%#%
#%##..&#%##&%#######....#&=###%#####%###%%##
&###%.#%#%&##&#=%%#%#...%%%#&&###%%#&#######
%##%#%####&%#%%#&#%##=.#&&%######=&####%####
%%##########%%#&%=%%#&###%&&%&=&#####%#&=%#%
%%&%####%###&%%=%##%%%&%####%##&%#%#%#&%##%#
";

pub fn def() -> PlanetDef {
    PlanetDef {
        id: PlanetId::Mercury,
        name: "MERCURY",
        desc: "Tambang tandus dengan cahaya kontras tinggi. Mineral langka tersebar di gua-gua.",
        mission: "Tambang mineral (butuh Mining Tool) dan buru Glint Wraith.",
        danger: 3,
        unlock_cost: 6000,
        atm: Atmosphere { ceiling: [20,20,25], floor: [60,58,55], fog: [30,30,40], fog_density: 0.03, ambient: 0.22, walls: [[140,135,130],[90,90,100],[170,160,120],[60,60,70]] },
        hazard_dps: 0.8,
        oxygen_drain: 0.45,
        wind: 0.1,
        species: &["slag_beetle", "glint_wraith", "lode_titan"],
        loot: &[K::CrystalScales, K::SporeMeat, K::MedKit, K::OxygenCanister],
        minerals: &[K::Cobaltite, K::Cobaltite, K::Lumium],
        demand: &[(K::GalacticNutrientBar, 1.4), (K::Cobaltite, 1.3), (K::Lumium, 1.2)],
        map: MAP,
    }
}
