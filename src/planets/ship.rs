//! Interior pesawat. Huruf = stasiun interaktif:
//! C cockpit, G storage, F food processing, B laboratory, K marketplace,
//! M mission terminal, E equipment room, U upgrade station, R rest area, P pintu keluar.
//! Dinding: # logam, % pipa, = peti kargo, & jendela antariksa.
use crate::engine::lighting::Atmosphere;

pub const MAP: &str = r"
#########&&&&&&#########
#..G.......F.......B...#
#......................#
#....==..........==....#
#......................&
#P....................C&
#......................&
#....==..........==....#
#......................&
#..K....M....E....U...R#
########################
";

pub fn atmosphere() -> Atmosphere {
    Atmosphere {
        ceiling: [78, 62, 52],
        floor: [104, 90, 80],
        fog: [22, 16, 14],
        fog_density: 0.05,
        ambient: 0.55,
        walls: [[140, 108, 88], [132, 92, 54], [120, 110, 100], [50, 60, 80]],
        theme: 0,
    }
}

pub fn station_name(c: char) -> &'static str {
    match c {
        'C' => "COCKPIT - NAVIGASI",
        'G' => "STORAGE ROOM",
        'F' => "FOOD PROCESSING ROOM",
        'B' => "LABORATORY",
        'K' => "MARKETPLACE TERMINAL",
        'M' => "MISSION TERMINAL",
        'E' => "EQUIPMENT ROOM",
        'U' => "UPGRADE STATION",
        'R' => "REST AREA",
        'P' => "PINTU PESAWAT",
        _ => "",
    }
}
