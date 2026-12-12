use super::equipment::Effects;
use super::PlayerData;
use crate::common::V2;
use crate::engine::collision::move_circle;
use crate::planets::Map;

pub const WALK: f32 = 3.0;
pub const RUN: f32 = 5.2;

/// `mv.x` = geser kanan, `mv.y` = maju. `look` = perubahan sudut (radian).
/// Mengembalikan true bila pemain bergerak (untuk suara langkah).
pub fn apply(p: &mut PlayerData, map: &Map, mv: V2, look: f32, sprint: bool, dt: f32, _fx: &Effects) -> bool {
    p.angle += look;
    let dir = V2::from_angle(p.angle);
    let right = V2::new(-dir.y, dir.x);
    let mut d = dir * mv.y + right * mv.x;
    let l = d.len();
    if l > 1.0 {
        d = d * (1.0 / l);
    }
    let moving = l > 0.1;
    let run = sprint && moving && p.stamina > 5.0;
    p.sprinting = run;
    if run {
        p.stamina = (p.stamina - 22.0 * dt).max(0.0);
    } else {
        p.stamina = (p.stamina + 16.0 * dt).min(100.0);
    }
    let speed = if run { RUN } else { WALK };
    p.pos = move_circle(map, p.pos, d * (speed * dt), 0.22);
    moving
}
