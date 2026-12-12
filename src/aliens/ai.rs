//! AI alien: finite state machine (Idle, Patrol, Investigate, Detect, Chase, Attack, Retreat, Dead).
use super::behavior;
use super::species::{Ability, AlienClass};
use super::{AiState, Alien};
use crate::common::{Rng, V2};
use crate::engine::collision::{line_clear, move_circle};
use crate::planets::Map;

pub struct Target {
    pub id: u32,
    pub pos: V2,
    pub noisy: bool,
}

pub struct Hit {
    pub player: u32,
    pub damage: f32,
    pub drain: bool,
}

fn step_toward(a: &mut Alien, map: &Map, goal: V2, speed: f32, dt: f32) {
    let dir = (goal - a.pos).norm();
    a.pos = move_circle(map, a.pos, dir * (speed * dt), 0.25);
}

fn step_away(a: &mut Alien, map: &Map, from: V2, speed: f32, dt: f32) {
    let dir = (a.pos - from).norm();
    a.pos = move_circle(map, a.pos, dir * (speed * dt), 0.25);
}

fn pick_patrol(a: &mut Alien, map: &Map, rng: &mut Rng) {
    a.target = a.home;
    for _ in 0..8 {
        let p = V2::new(a.home.x + rng.range(-6.0, 6.0), a.home.y + rng.range(-6.0, 6.0));
        if !map.solid(p.x.floor() as i32, p.y.floor() as i32) {
            a.target = p;
            break;
        }
    }
}

pub fn update(a: &mut Alien, dt: f32, targets: &[Target], map: &Map, rng: &mut Rng, out: &mut Vec<Hit>) {
    if a.state == AiState::Dead {
        return;
    }
    a.hurt = (a.hurt - dt).max(0.0);
    let sp = a.species();
    a.provoked = (a.provoked - dt).max(0.0);
    a.attack_cd = (a.attack_cd - dt).max(0.0);
    a.ability_cd = (a.ability_cd - dt).max(0.0);
    a.boost = (a.boost - dt).max(0.0);
    if a.stun > 0.0 {
        a.stun -= dt;
        return;
    }

    // target terdekat
    let mut best: Option<(f32, V2, u32, bool)> = None;
    for t in targets {
        let d = a.pos.dist(t.pos);
        if best.map_or(true, |b| d < b.0) {
            best = Some((d, t.pos, t.id, t.noisy));
        }
    }
    let (dist, tpos, tid, noisy) = match best {
        Some(b) => b,
        None => (1000.0, a.pos, 0, false),
    };
    let los = dist < 2.5 || (dist < sp.detect * 2.2 && line_clear(map, a.pos, tpos));
    let notice = los && behavior::notices(sp.class, dist, sp.detect, noisy, a.provoked);
    let speed = sp.speed * if a.boost > 0.0 { 2.4 } else { 1.0 };

    match a.state {
        AiState::Idle => {
            a.timer -= dt;
            if notice {
                a.hidden = false;
                a.state = AiState::Detect;
                a.timer = if sp.class == AlienClass::Ambush { 0.15 } else { 0.6 };
            } else if !behavior::hides(sp.class) && los && noisy && dist < sp.detect * 1.8 {
                a.state = AiState::Investigate;
                a.timer = 4.0;
            } else if a.timer <= 0.0 && !a.hidden {
                pick_patrol(a, map, rng);
                a.state = AiState::Patrol;
                a.timer = rng.range(4.0, 8.0);
            }
        }
        AiState::Patrol => {
            a.timer -= dt;
            let tgt = a.target;
            step_toward(a, map, tgt, speed * 0.6, dt);
            if notice {
                a.state = AiState::Detect;
                a.timer = 0.6;
            } else if a.pos.dist(a.target) < 0.4 || a.timer <= 0.0 {
                a.state = AiState::Idle;
                a.timer = rng.range(1.0, 3.0);
            }
        }
        AiState::Investigate => {
            a.timer -= dt;
            step_toward(a, map, tpos, speed * 0.7, dt);
            if notice {
                a.state = AiState::Detect;
                a.timer = 0.5;
            } else if a.timer <= 0.0 {
                a.state = AiState::Idle;
                a.timer = 2.0;
            }
        }
        AiState::Detect => {
            a.timer -= dt;
            if a.timer <= 0.0 {
                a.state = if behavior::flees(sp.class) { AiState::Retreat } else { AiState::Chase };
            }
        }
        AiState::Chase => {
            if sp.ability == Ability::Charge && a.ability_cd <= 0.0 && dist < sp.detect && dist > 2.0 {
                a.boost = 1.2;
                a.ability_cd = 6.0;
            }
            step_toward(a, map, tpos, speed, dt);
            let lost = dist > sp.detect * 2.4 || (behavior::territorial(sp.class) && a.pos.dist(a.home) > behavior::LEASH);
            if dist < 1.1 {
                a.state = AiState::Attack;
            } else if lost {
                a.state = AiState::Idle;
                a.timer = 2.0;
                if behavior::hides(sp.class) {
                    a.hidden = true;
                }
            }
        }
        AiState::Attack => {
            if dist > 1.6 {
                a.state = AiState::Chase;
            } else if a.attack_cd <= 0.0 {
                out.push(Hit { player: tid, damage: sp.damage, drain: sp.ability == Ability::Drain });
                a.attack_cd = 1.3;
            }
        }
        AiState::Retreat => {
            step_away(a, map, tpos, speed * 1.1, dt);
            if sp.ability == Ability::Blink && a.ability_cd <= 0.0 && dist < 2.5 {
                let dir = (a.pos - tpos).norm();
                let np = a.pos + dir * 4.0;
                if !map.solid(np.x.floor() as i32, np.y.floor() as i32) {
                    a.pos = np;
                    a.ability_cd = 5.0;
                }
            }
            if dist > sp.detect * 2.0 {
                a.state = AiState::Idle;
                a.timer = 3.0;
            }
        }
        AiState::Dead => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aliens::species::by_id;
    use crate::planets::PlanetId;

    #[test]
    fn aggressive_alien_chases_and_attacks() {
        let map = PlanetId::Mars.map();
        let sp = by_id("rust_stalker").unwrap();
        // cari sel lantai berdekatan
        let mut start = map.spawn;
        start.x += 0.0;
        let mut a = Alien::new(1, sp, start);
        let player = Target { id: 0, pos: V2::new(start.x + 0.5, start.y), noisy: true };
        let mut rng = Rng::new(9);
        let mut hits = Vec::new();
        for _ in 0..600 {
            update(&mut a, 0.05, &[player_clone(&player)], &map, &mut rng, &mut hits);
        }
        assert!(!hits.is_empty());
    }

    fn player_clone(t: &Target) -> Target {
        Target { id: t.id, pos: t.pos, noisy: t.noisy }
    }

    #[test]
    fn species_table_ok() {
        assert_eq!(crate::aliens::species::SPECIES.len(), 20);
        for p in crate::planets::ALL_PLANETS {
            for id in p.def().species {
                assert!(by_id(id).is_some(), "spesies {} tidak ada", id);
            }
        }
    }
}
