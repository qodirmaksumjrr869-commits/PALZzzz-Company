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
        atm: Atmosphere { ceiling: [4,12,58], floor: [32,64,135], fog: [55,115,225], fog_density: 0.055, ambient: 0.50, walls: [[55,105,195],[90,100,125],[110,120,140],[30,55,125]], theme: 5 },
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
