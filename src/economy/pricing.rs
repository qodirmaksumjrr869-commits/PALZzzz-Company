//! Harga dinamis: permintaan (demand), pasokan (supply), pengali planet.
use super::inventory::ItemKind;
use super::marketplace::Entry;
use crate::planets::PlanetId;

pub fn planet_mult(planet: PlanetId, kind: ItemKind) -> f32 {
    for (k, m) in planet.def().demand.iter() {
        if *k == kind {
            return *m;
        }
    }
    1.0
}

pub fn buy_price(e: &Entry, planet: PlanetId) -> i64 {
    let d = e.kind.def();
    let m = 1.0 + (e.demand - 1.0) * 0.3;
    (((d.price as f32) * m * planet_mult(planet, e.kind).max(1.0).min(1.15)).round() as i64).max(1)
}

/// `bonus` = tambahan persentase (mis. 0.15 untuk Quality Scanner).
pub fn sell_price(e: &Entry, planet: PlanetId, bonus: f32) -> i64 {
    let d = e.kind.def();
    let sup = 1.0 / (1.0 + e.supply * 0.04);
    ((d.sell as f32) * e.demand * planet_mult(planet, e.kind) * sup * (1.0 + bonus)).round().max(0.0) as i64
}
