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
        // titik pendaratan planet bukan lagi tombol: naik pesawat lewat tangga
        if *c == 'S' {
            continue;
        }
        let d = pos.dist(*p);
        if d < 1.9 && best.map_or(true, |b| d < b.0) {
            best = Some((d, Target::Station(*c)));
        }
    }
    // tombol pintu & tangga di badan pesawat pendarat
    if let Some((cx, cz)) = crate::engine::renderer::lander_center(map) {
        let btn = V2::new(cx + 1.4, cz + 0.88);
        let d = pos.dist(btn);
        if d < 1.9 && best.map_or(true, |b| d < b.0) {
            best = Some((d, Target::Station('D')));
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
        Target::Station('D') => "Tekan tombol pintu & tangga pesawat".to_string(),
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
