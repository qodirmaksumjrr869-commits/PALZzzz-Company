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
        atm: Atmosphere { ceiling: [40,45,30], floor: [60,60,40], fog: [160,150,90], fog_density: 0.10, ambient: 0.30, walls: [[120,130,120],[170,170,140],[90,100,90],[40,60,50]] },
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
