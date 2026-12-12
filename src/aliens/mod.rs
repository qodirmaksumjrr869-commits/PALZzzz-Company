pub mod ai;
pub mod behavior;
pub mod combat;
pub mod species;

use crate::common::V2;
use serde::{Deserialize, Serialize};
use species::{Species, SPECIES};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AiState {
    Idle,
    Patrol,
    Investigate,
    Detect,
    Chase,
    Attack,
    Retreat,
    Dead,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Alien {
    pub id: u32,
    pub sp: usize,
    pub pos: V2,
    pub home: V2,
    pub hp: f32,
    pub state: AiState,
    pub timer: f32,
    pub target: V2,
    pub stun: f32,
    pub provoked: f32,
    pub ability_cd: f32,
    pub boost: f32,
    pub attack_cd: f32,
    pub hidden: bool,
    /// sisa detik animasi terkena pukulan
    #[serde(default)]
    pub hurt: f32,
    /// lama sejak mati (jasad bertahan sebentar untuk animasi roboh)
    #[serde(default)]
    pub dead_t: f32,
}

impl Alien {
    pub fn new(id: u32, sp: usize, pos: V2) -> Alien {
        let s = &SPECIES[sp % SPECIES.len()];
        Alien {
            id,
            sp: sp % SPECIES.len(),
            pos,
            home: pos,
            hp: s.hp,
            state: AiState::Idle,
            timer: 1.0 + (id % 5) as f32,
            target: pos,
            stun: 0.0,
            provoked: 0.0,
            ability_cd: 3.0,
            boost: 0.0,
            attack_cd: 0.0,
            hidden: s.class == species::AlienClass::Ambush,
            hurt: 0.0,
            dead_t: 0.0,
        }
    }
    pub fn species(&self) -> &'static Species {
        &SPECIES[self.sp % SPECIES.len()]
    }
}
