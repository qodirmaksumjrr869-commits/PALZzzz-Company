//! Pintu dan tangga pesawat pendarat: tabrakan, tinggi anak tangga, dan ambang masuk.
//! Koordinat lokal mengikuti model di renderer: pintu menghadap +x, tangga dari x=2.45 ke x=1.3.
use crate::common::V2;
use crate::engine::collision::{move_circle, stuck};
use crate::engine::renderer::lander_center;
use crate::planets::Map;

const HALF_W: f32 = 0.58;
const TOP_X: f32 = 1.2;
const FOOT_X: f32 = 2.45;
/// tinggi ambang pintu dari tanah
const FLOOR_Y: f32 = 0.78;

fn yaw(map: &Map) -> f32 {
    map.ship.map_or(0.0, |s| s.2)
}

/// Titik lokal pesawat (x ke arah pintu) menjadi koordinat peta.
pub fn to_world(map: &Map, x: f32, z: f32) -> Option<V2> {
    lander_center(map).map(|(cx, cz)| {
        let (s, c) = yaw(map).sin_cos();
        V2::new(cx + x * c - z * s, cz + x * s + z * c)
    })
}

fn local(map: &Map, p: V2) -> Option<V2> {
    lander_center(map).map(|(cx, cz)| {
        let (s, c) = yaw(map).sin_cos();
        let (dx, dz) = (p.x - cx, p.y - cz);
        V2::new(dx * c + dz * s, dz * c - dx * s)
    })
}

/// Apakah posisi berada di jalur tangga / ambang pintu.
pub fn on_ladder(map: &Map, p: V2) -> bool {
    local(map, p).map_or(false, |l| l.y.abs() <= HALF_W && l.x >= TOP_X && l.x < FOOT_X)
}

/// Tinggi pijakan tambahan di posisi ini.
pub fn height(map: &Map, p: V2) -> f32 {
    match local(map, p) {
        Some(l) if on_ladder(map, p) => FLOOR_Y * ((FOOT_X - l.x) / (FOOT_X - 1.3)).clamp(0.0, 1.0),
        _ => 0.0,
    }
}

/// Sudah sampai di puncak tangga (masuk ke pesawat).
pub fn at_door(map: &Map, p: V2) -> bool {
    on_ladder(map, p) && local(map, p).map_or(false, |l| l.x <= 1.42)
}

/// Cukup dekat dengan pintu (validasi host, ada toleransi lag).
pub fn near_door(map: &Map, p: V2) -> bool {
    local(map, p).map_or(false, |l| l.y.abs() <= 0.9 && l.x >= 1.0 && l.x <= 2.1)
}

/// Titik di puncak tangga untuk pemain yang keluar dari pesawat.
pub fn exit_pos(map: &Map) -> V2 {
    to_world(map, 1.75, 0.0).unwrap_or(map.spawn)
}

fn stopped(map: &Map, from: V2, to: V2, r: f32) -> bool {
    !on_ladder(map, to) && stuck(map, from, to, r)
}

/// Seperti `move_circle`, tetapi tangga bisa diinjak bila `open`.
pub fn walk(map: &Map, pos: V2, delta: V2, r: f32, open: bool) -> V2 {
    if !open || lander_center(map).is_none() {
        return move_circle(map, pos, delta, r);
    }
    let mut p = pos;
    let nx = V2::new(p.x + delta.x, p.y);
    if !stopped(map, p, nx, r) {
        p = nx;
    }
    let ny = V2::new(p.x, p.y + delta.y);
    if !stopped(map, p, ny, r) {
        p = ny;
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planets::ALL_PLANETS;

    #[test]
    fn ladder_is_walkable_on_every_planet() {
        for planet in ALL_PLANETS {
            let map = planet.map();
            let (cx, cz) = lander_center(&map).expect("tidak ada pesawat");
            let mut p = V2::new(cx + 3.0, cz);
            for _ in 0..80 {
                p = walk(&map, p, V2::new(-0.05, 0.0), 0.22, true);
            }
            assert!(at_door(&map, p), "{:?} tangga terhalang di {:?}", planet, p);
            let mut q = V2::new(cx + 3.0, cz);
            for _ in 0..80 {
                q = walk(&map, q, V2::new(-0.05, 0.0), 0.22, false);
            }
            assert!(!on_ladder(&map, q) || q.x - cx > 1.6);
        }
    }
}
