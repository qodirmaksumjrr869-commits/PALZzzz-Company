use super::equipment::Effects;
use super::PlayerData;
use crate::common::V2;
use crate::engine::lander;
use crate::planets::Map;

pub const WALK: f32 = 3.0;
pub const RUN: f32 = 5.2;

/// `mv.x` = geser kanan, `mv.y` = maju. `look` = perubahan sudut (radian).
/// Mengembalikan true bila pemain bergerak (untuk suara langkah).
pub fn apply(p: &mut PlayerData, map: &Map, mv: V2, look: f32, sprint: bool, dt: f32, _fx: &Effects, ramp: bool) -> bool {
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
    let mut speed = if run { RUN } else { WALK };
    // rawa limbah memperlambat; makin terhisap makin sulit bergerak
    if map.sludge(p.pos.x.floor() as i32, p.pos.y.floor() as i32) {
        speed *= 0.65;
    }
    speed *= 1.0 - 0.85 * p.sink.clamp(0.0, 1.0);
    p.pos = lander::walk(map, p.pos, d * (speed * dt), 0.22, ramp);
    moving
}
