use crate::common::V2;
use crate::planets::Map;

pub fn blocked(map: &Map, p: V2, r: f32) -> bool {
    for (dx, dy) in [(-r, -r), (r, -r), (-r, r), (r, r)] {
        if map.solid((p.x + dx).floor() as i32, (p.y + dy).floor() as i32) {
            return true;
        }
    }
    false
}

/// Gerakkan lingkaran dengan tabrakan per sumbu (bisa "meluncur" di dinding).
pub fn move_circle(map: &Map, pos: V2, delta: V2, r: f32) -> V2 {
    let mut p = pos;
    let nx = V2::new(p.x + delta.x, p.y);
    if !blocked(map, nx, r) {
        p = nx;
    }
    let ny = V2::new(p.x, p.y + delta.y);
    if !blocked(map, ny, r) {
        p = ny;
    }
    p
}

/// Apakah garis pandang antara a dan b bebas dari dinding.
pub fn line_clear(map: &Map, a: V2, b: V2) -> bool {
    let d = a.dist(b);
    let steps = (d / 0.25).ceil() as i32;
    for i in 1..steps {
        let t = i as f32 / steps as f32;
        let x = a.x + (b.x - a.x) * t;
        let y = a.y + (b.y - a.y) * t;
        if map.solid(x.floor() as i32, y.floor() as i32) {
            return false;
        }
    }
    true
}
