//! NEPTUNE - Stasiun penelitian terpencil bercincin koridor di bawah badai ekstrem. Material langka.
use super::{PlanetDef, PlanetId};
use crate::economy::inventory::ItemKind as K;
use crate::engine::lighting::Atmosphere;

/// Legenda: # = &% dinding (4 jenis), . lantai, S titik pendaratan/ramp, L loot, M mineral, A sarang alien.
pub const MAP: &str = r"
###&%&##%&#####%##&##%##&#&&#&=#%#&#
#&&#%######%#%&#%&########%##%%##%&#
##S.........................A.....&&
#%....=.....=.....=.....=.......L.#%
%#......L.........................&#
##...##&#&#%%=#&#..#&#=&%#%#%#&...#%
&%...%&&###&&###=..###&=#%##&#&...##
%#...#&####&&%#&&..###########&...##
&=...&&#####&L.=..A.=..########...&&
#&...#=####&&.........L#######&...##
##...#&#%%&#%..........&##&%#&&...##
&#...##&#&#&#..=....=..%&#&###&..L%&
#&...#......................L.&...&#
##...&.....L..................&...=#
%#...%###&##%..=....=.L&#&%#%##...&#
##...&&##=#%&..........#&%#&&&%...#%
&&...#=####&&....A.....&######%...#&
&&...&#######L.=....=..=#####%&...=&
&#...######%#%#&&.A#&###%######...&&
#&L..#&##%%######..#&&%&###%&##...%#
##...%#####=##&#&..&###%###%#%&.A.#%
##...........A...L.....A..........##
%#....=.L...=.L...=.L...=.........%#
##..........A.....................#%
#&##%&#&########%###%#%##&&#&###=&##
##%&=##=###%&####%#%###%&&=#%#&#####
";

pub fn def() -> PlanetDef {
    PlanetDef {
        id: PlanetId::Neptune,
        name: "NEPTUNE",
        desc: "Stasiun penelitian terpencil bercincin koridor di bawah badai ekstrem. Material langka.",
        mission: "Susuri koridor cincin dan hub pusat; buru Deep Whisper.",
        danger: 4,
        unlock_cost: 18000,
        atm: Atmosphere { ceiling: [10,15,50], floor: [15,25,70], fog: [20,40,110], fog_density: 0.07, ambient: 0.24, walls: [[40,70,160],[30,50,110],[70,110,200],[20,30,80]] },
        hazard_dps: 1.0,
        oxygen_drain: 0.7,
        wind: 1.6,
        species: &["storm_ray", "deep_whisper", "abyssal_mother"],
        loot: &[K::GlowGland, K::CrystalScales, K::VoidEssence, K::MedKit, K::OxygenCanister],
        minerals: &[],
        demand: &[(K::PremiumSpaceMeal, 1.5), (K::RareCreatureExtract, 1.4)],
        map: MAP,
    }
}
