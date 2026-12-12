//! TITAN - Bulan Saturnus yang dingin. Danau hidrokarbon fiksi mengelilingi fasilitas penelitian.
use super::{PlanetDef, PlanetId};
use crate::economy::inventory::ItemKind as K;
use crate::engine::lighting::Atmosphere;

/// Legenda: # = &% dinding (4 jenis), . lantai, S titik pendaratan/ramp, L loot, M mineral, A sarang alien.
pub const MAP: &str = r"
##%####%######%######################%##
#S.....................................#
#.........................A............#
#..%%%%%%%........=...........%%%%%%%..#
#..%.....%................A...%.....%..#
#..%.....%......L.L....L...L..%A....%..#
#..%.....%..............=.....%.....%..%
#..%.....%.........=..........%...=.%..#
#..%%%.%%%........L.....=..A..%%%.%%%..#
#................&&&&&&&...=...........#
%..............&&&&&&&&&&&.............#
#............&&&&&&&&&&&&&&&..........A#
#............&&&&&&&&&&&&&&&...=.......#
#...........&&&&&&&&&&&&&&&&&...=......#
#...........&&&&&&&&&&&&&&&&&...A......#
#...........&&&&&&&&&&&&&&&&&..........#
#............&&&&&&&&&&&&&&&...........%
#............&&&&&&&&&&&&&&&...........#
#.......L....A.&&&&&&&&&&&.............#
#..%%%.%%%.......&&&&&&&......%%%.%%%..#
#..%.....%......L.........=...%L....%..#
%..%.....%..................A.%.L...%..#
#..%.....%..................=.%.....%..#
#..%.....%...................=%.....%..#
#..%%%%%%%.L............L.....%%%%%%%..#
#.L.............L.....=................#
#.......L..............................#
#####%#######%#####%######%#############
";

pub fn def() -> PlanetDef {
    PlanetDef {
        id: PlanetId::Titan,
        name: "TITAN",
        desc: "Bulan Saturnus yang dingin. Danau hidrokarbon fiksi mengelilingi fasilitas penelitian.",
        mission: "Jelajahi fasilitas sudut dan hindari tepi danau hidrokarbon.",
        danger: 3,
        unlock_cost: 11000,
        atm: Atmosphere { ceiling: [95,55,12], floor: [100,78,42], fog: [215,150,65], fog_density: 0.085, ambient: 0.48, walls: [[112,92,62],[100,100,95],[130,125,110],[62,54,46]], theme: 4 },
        hazard_dps: 1.2,
        oxygen_drain: 0.5,
        wind: 0.6,
        species: &["frost_mole", "hydrocarbon_leech", "ice_howler"],
        loot: &[K::GlowGland, K::ProtoplasmGel, K::SporeMeat, K::OxygenCanister],
        minerals: &[],
        demand: &[(K::RareCreatureExtract, 1.3), (K::AlienProteinPack, 1.2)],
        map: MAP,
    }
}
