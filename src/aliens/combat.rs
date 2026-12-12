use super::{AiState, Alien};
use crate::common::{angle_diff, V2};
use crate::engine::collision::line_clear;
use crate::planets::Map;
use crate::economy::inventory::ItemKind;

/// Lama animasi "terkena pukul" (detik).
pub const HURT_TIME: f32 = 0.35;

/// Beri damage. Mengembalikan true jika alien mati.
pub fn damage(a: &mut Alien, amount: f32) -> bool {
    if a.state == AiState::Dead {
        return false;
    }
    a.hp -= amount;
    a.provoked = 15.0;
    a.hidden = false;
    a.hurt = HURT_TIME;
    if a.hp <= 0.0 {
        a.hp = 0.0;
        a.state = AiState::Dead;
        return true;
    }
    if matches!(a.state, AiState::Idle | AiState::Patrol | AiState::Investigate) {
        a.state = AiState::Detect;
        a.timer = 0.3;
    }
    false
}

pub fn stun(a: &mut Alien, secs: f32) {
    if a.state != AiState::Dead {
        a.stun = a.stun.max(secs);
    }
}

/// Alien terdekat di depan penyerang (jarak dan sudut kerucut).
pub fn find_target(aliens: &[Alien], from: V2, angle: f32, range: f32, cone: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, a) in aliens.iter().enumerate() {
        if a.state == AiState::Dead || a.hidden {
            continue;
        }
        let rel = a.pos - from;
        let d = rel.len();
        if d > range {
            continue;
        }
        if d > 0.6 && angle_diff(rel.y.atan2(rel.x), angle).abs() > cone {
            continue;
        }
        if best.map_or(true, |b| d < b.1) {
            best = Some((i, d));
        }
    }
    best.map(|b| b.0)
}

/// Sampai `n` alien terdekat di dalam kerucut bidik. Dengan `map`, dinding menghalangi (senjata jarak jauh).
pub fn find_targets(aliens: &[Alien], from: V2, angle: f32, range: f32, cone: f32, n: usize, map: Option<&Map>) -> Vec<usize> {
    let mut found: Vec<(usize, f32)> = Vec::new();
    for (i, a) in aliens.iter().enumerate() {
        if a.state == AiState::Dead || a.hidden {
            continue;
        }
        let rel = a.pos - from;
        let d = rel.len();
        if d > range {
            continue;
        }
        if d > 0.6 && angle_diff(rel.y.atan2(rel.x), angle).abs() > cone {
            continue;
        }
        if let Some(m) = map {
            if !line_clear(m, from, a.pos) {
                continue;
            }
        }
        found.push((i, d));
    }
    found.sort_by(|x, y| x.1.total_cmp(&y.1));
    found.into_iter().take(n.max(1)).map(|f| f.0).collect()
}

pub fn drops(a: &Alien) -> (ItemKind, u32) {
    let s = a.species();
    (s.drop, s.drop_qty)
}
