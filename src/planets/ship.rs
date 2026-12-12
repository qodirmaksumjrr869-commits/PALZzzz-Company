//! Interior pesawat. Huruf = stasiun interaktif:
//! C cockpit, G storage, F food processing, B laboratory, K marketplace,
//! M mission terminal, E equipment room, U upgrade station, R rest area.
use crate::engine::lighting::Atmosphere;

pub const MAP: &str = r"
########################
#C....#G....#F....#B...#
#.....#.....#.....#....#
#.....#.....#.....#....#
###.#####.#####.####.###
#......................#
#......................#
###.#####.#####.####.###
#K....#M....#E....#U..R#
#.....#.....#.....#....#
#.....#.....#.....#....#
########################
";

pub fn atmosphere() -> Atmosphere {
    Atmosphere {
        ceiling: [18, 24, 34],
        floor: [30, 36, 48],
        fog: [10, 16, 26],
        fog_density: 0.03,
        ambient: 0.42,
        walls: [[90, 105, 125], [60, 80, 110], [110, 100, 90], [50, 60, 80]],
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
        _ => "",
    }
}
