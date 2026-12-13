//! Definisi planet, peta (grid ASCII) dan lokasi.
pub mod mars;
pub mod mercury;
pub mod neptune;
pub mod ship;
pub mod titan;
pub mod uranus;
pub mod venus;

use crate::common::V2;
use crate::economy::inventory::ItemKind;
use crate::engine::lighting::Atmosphere;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlanetId {
    Mars,
    Venus,
    Mercury,
    Titan,
    Neptune,
    Uranus,
}

pub const ALL_PLANETS: [PlanetId; 6] = [
    PlanetId::Mars,
    PlanetId::Venus,
    PlanetId::Mercury,
    PlanetId::Titan,
    PlanetId::Neptune,
    PlanetId::Uranus,
];

impl PlanetId {
    pub fn def(self) -> PlanetDef {
        match self {
            PlanetId::Mars => mars::def(),
            PlanetId::Venus => venus::def(),
            PlanetId::Mercury => mercury::def(),
            PlanetId::Titan => titan::def(),
            PlanetId::Neptune => neptune::def(),
            PlanetId::Uranus => uranus::def(),
        }
    }
    pub fn map(self) -> Map {
        let mut m = Map::parse(self.def().map, false);
        m.expand(self.index());
        m
    }
    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Location {
    Ship,
    Planet(PlanetId),
}

pub struct PlanetDef {
    pub id: PlanetId,
    pub name: &'static str,
    pub desc: &'static str,
    pub mission: &'static str,
    pub danger: u8,
    pub unlock_cost: i64,
    pub atm: Atmosphere,
    /// Damage per detik tanpa Protective Suit.
    pub hazard_dps: f32,
    /// Penurunan oksigen per detik.
    pub oxygen_drain: f32,
    pub wind: f32,
    pub species: &'static [&'static str],
    pub loot: &'static [ItemKind],
    pub minerals: &'static [ItemKind],
    /// Pengali permintaan pasar khusus planet ini.
    pub demand: &'static [(ItemKind, f32)],
    pub map: &'static str,
}

pub struct Map {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<u8>,
    pub spawn: V2,
    pub loot: Vec<V2>,
    pub minerals: Vec<V2>,
    pub aliens: Vec<V2>,
    pub stations: Vec<(char, V2)>,
    /// tinggi pijakan per sel (anak tangga dan lantai atas)
    pub elev: Vec<f32>,
    pub roof: Vec<bool>,
}

impl Map {
    /// `ship = true`: huruf kapital = stasiun interaktif. Planet: S/L/M/A = spawn/loot/mineral/alien.
    pub fn parse(src: &str, ship: bool) -> Map {
        let rows: Vec<&str> = src.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
        let h = rows.len().max(1);
        let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(1).max(1);
        let mut cells = vec![1u8; w * h];
        let mut spawn = V2::new(1.5, 1.5);
        let mut loot = Vec::new();
        let mut minerals = Vec::new();
        let mut aliens = Vec::new();
        let mut stations = Vec::new();
        if ship {
            spawn = V2::new(2.5, 5.5);
        }
        for (y, row) in rows.iter().enumerate() {
            for (x, ch) in row.chars().enumerate() {
                let p = V2::new(x as f32 + 0.5, y as f32 + 0.5);
                let c = match ch {
                    '#' => 1u8,
                    '=' => 2,
                    '%' => 3,
                    '&' => 4,
                    // rawa limbah (Titan): bisa dilewati, memperlambat dan menghisap
                    '~' => 6,
                    // badan pesawat pendarat: hanya tabrakan, digambar sebagai model
                    'X' if !ship => 5,
                    '.' => 0,
                    other => {
                        if ship {
                            if other.is_ascii_uppercase() {
                                stations.push((other, p));
                            }
                        } else {
                            match other {
                                'S' => {
                                    spawn = p;
                                    stations.push(('S', p));
                                }
                                'L' => loot.push(p),
                                'M' => minerals.push(p),
                                'A' => aliens.push(p),
                                _ => {}
                            }
                        }
                        0
                    }
                };
                cells[y * w + x] = c;
            }
        }
        Map { w, h, cells, spawn, loot, minerals, aliens, stations, elev: vec![0.0; w * h], roof: vec![false; w * h] }
    }

    /// Perluas lapangan menjadi 140x128 dengan batu tersebar dan empat menara bertangga.
    fn expand(&mut self, seed: usize) {
        const TOWER: [&str; 7] = ["#########", "#.123456#", "#.#####7#", "#..#88888", "#..#88888", "#...#####", "###..####"];
        let (ow, oh, w, h) = (self.w, self.h, 140usize, 128usize);
        let mut cells = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                let inside_old = x > 0 && y > 0 && x + 1 < ow && y + 1 < oh;
                let far = x > ow + 1 || y > oh + 1;
                cells[y * w + x] = if x == 0 || y == 0 || x + 1 == w || y + 1 == h {
                    1
                } else if inside_old {
                    self.cells[y * ow + x]
                } else if far && x % 7 == 3 && y % 6 == 2 && (x * 31 + y * 17 + seed * 13) % 5 < 3 {
                    1
                } else {
                    0
                };
            }
        }
        self.elev = vec![0.0; w * h];
        self.roof = vec![false; w * h];
        for (tx, ty) in [(72usize, 18usize), (112, 46), (28, 82), (94, 98)] {
            for y in ty - 1..ty + 8 {
                for x in tx - 1..tx + 10 {
                    cells[y * w + x] = 0;
                }
            }
            for (dy, row) in TOWER.iter().enumerate() {
                for (dx, ch) in row.chars().enumerate() {
                    let i = (ty + dy) * w + tx + dx;
                    // kolom paling kanan selalu dinding
                    if ch == '#' || dx == 8 {
                        cells[i] = 7;
                        continue;
                    }
                    self.roof[i] = true;
                    self.elev[i] = ch.to_digit(10).map_or(0.0, |n| n as f32 * 0.3);
                }
            }
            let deck = |dx: f32, dy: f32| V2::new(tx as f32 + dx, ty as f32 + dy);
            self.loot.push(deck(4.5, 3.5));
            self.loot.push(deck(6.5, 4.5));
            self.minerals.push(deck(5.5, 4.5));
            self.aliens.push(deck(4.5, 9.5));
        }
        for p in [V2::new(64.5, 60.5), V2::new(120.5, 16.5), V2::new(60.5, 112.5), V2::new(126.5, 112.5)] {
            self.aliens.push(p);
            self.loot.push(p + V2::new(1.0, 0.0));
            self.minerals.push(p + V2::new(0.0, 1.0));
        }
        self.w = w;
        self.h = h;
        self.cells = cells;
    }

    pub fn elev_at(&self, p: V2) -> f32 {
        let (x, y) = (p.x as usize, p.y as usize);
        if x < self.w && y < self.h {
            self.elev[y * self.w + x]
        } else {
            0.0
        }
    }

    pub fn cell(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            1
        } else {
            self.cells[y as usize * self.w + x as usize]
        }
    }

    pub fn solid(&self, x: i32, y: i32) -> bool {
        let c = self.cell(x, y);
        c != 0 && c != 6
    }

    /// Rawa limbah / pasir hisap?
    pub fn sludge(&self, x: i32, y: i32) -> bool {
        self.cell(x, y) == 6
    }
}

pub fn ship_map() -> Map {
    Map::parse(ship::MAP, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    fn reachable(map: &Map) -> usize {
        let mut seen = vec![false; map.w * map.h];
        let sx = map.spawn.x as usize;
        let sy = map.spawn.y as usize;
        let mut q = VecDeque::new();
        q.push_back((sx, sy));
        seen[sy * map.w + sx] = true;
        let mut n = 0;
        while let Some((x, y)) = q.pop_front() {
            n += 1;
            let d: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            for (dx, dy) in d {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if map.solid(nx, ny) {
                    continue;
                }
                let i = ny as usize * map.w + nx as usize;
                if !seen[i] {
                    seen[i] = true;
                    q.push_back((nx as usize, ny as usize));
                }
            }
        }
        n
    }

    #[test]
    fn all_planet_maps_valid() {
        for p in ALL_PLANETS {
            let m = p.map();
            assert!(m.w >= 20 && m.h >= 20, "{:?} terlalu kecil", p);
            assert!(!m.solid(m.spawn.x as i32, m.spawn.y as i32), "{:?} spawn di dinding", p);
            let floors = m.cells.iter().filter(|c| **c == 0 || **c == 6).count();
            assert_eq!(reachable(&m), floors, "{:?} punya area terpisah", p);
            assert!(m.aliens.len() >= 6, "{:?} sarang alien kurang", p);
            assert!(m.loot.len() >= 10, "{:?} loot kurang", p);
            // lapangan luas: sebagian besar petak bisa dijelajahi
            assert!(floors * 100 / m.cells.len() >= 70, "{:?} kurang lapang", p);
            assert!(m.aliens.iter().all(|a| a.dist(m.spawn) >= 18.0), "{:?} alien terlalu dekat spawn", p);
            let d = p.def();
            assert!(!d.species.is_empty());
            assert!(!d.loot.is_empty());
        }
    }

    #[test]
    fn ship_map_valid() {
        let m = ship_map();
        assert_eq!(m.stations.len(), 10);
        for (i, a) in m.stations.iter().enumerate() {
            for b in &m.stations[i + 1..] {
                assert!(a.1.dist(b.1) >= 3.0, "stasiun {} dan {} terlalu dekat", a.0, b.0);
            }
        }
        assert!(!m.solid(m.spawn.x as i32, m.spawn.y as i32));
        let floors = m.cells.iter().filter(|c| **c == 0).count();
        assert_eq!(reachable(&m), floors);
    }
}
