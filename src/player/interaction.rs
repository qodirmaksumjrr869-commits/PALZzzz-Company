use crate::common::V2;
use crate::planets::ship::station_name;
use crate::planets::{Location, Map};
use crate::world::GroundItem;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    Station(char),
    Ground(u32),
}

/// Objek interaktif terdekat dalam jangkauan.
pub fn find(map: &Map, ground: &[GroundItem], pos: V2) -> Option<Target> {
    let mut best: Option<(f32, Target)> = None;
    for (c, p) in &map.stations {
        let d = pos.dist(*p);
        if d < 1.9 && best.map_or(true, |b| d < b.0) {
            best = Some((d, Target::Station(*c)));
        }
    }
    for g in ground {
        let d = pos.dist(g.pos);
        if d < 1.8 && best.map_or(true, |b| d < b.0) {
            best = Some((d, Target::Ground(g.id)));
        }
    }
    best.map(|b| b.1)
}

pub fn prompt(t: Target, ground: &[GroundItem], loc: Location) -> String {
    match t {
        Target::Station('S') => "Kembali ke pesawat (lepas landas)".to_string(),
        Target::Station(c) => {
            let _ = loc;
            station_name(c).to_string()
        }
        Target::Ground(id) => match ground.iter().find(|g| g.id == id) {
            Some(g) => format!("Ambil {} x{}", g.kind.def().name, g.qty),
            None => String::new(),
        },
    }
}
