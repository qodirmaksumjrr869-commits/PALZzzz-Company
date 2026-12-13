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
    /// Peta 1000x1000 dibuat sekali lalu dipakai bersama (salinan murah).
    pub fn map(self) -> Map {
        use std::sync::OnceLock;
        static CACHE: [OnceLock<Map>; 6] = [OnceLock::new(), OnceLock::new(), OnceLock::new(), OnceLock::new(), OnceLock::new(), OnceLock::new()];
        CACHE[self.index()]
            .get_or_init(|| {
                let mut m = Map::parse(self.def().map, false);
                m.expand(self.index());
                m
            })
            .clone()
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

#[derive(Clone)]
pub struct Map {
    pub w: usize,
    pub h: usize,
    pub cells: std::sync::Arc<Vec<u8>>,
    pub spawn: V2,
    pub loot: Vec<V2>,
    pub minerals: Vec<V2>,
    pub aliens: Vec<V2>,
    pub stations: Vec<(char, V2)>,
    /// tinggi pijakan per sel (anak tangga dan lantai atas)
    pub elev: std::sync::Arc<Vec<f32>>,
    pub roof: std::sync::Arc<Vec<bool>>,
    /// titik tengah pesawat bawaan peta & sidik jari sel (dihitung sekali)
    pub pad: Option<(f32, f32)>,
    pub key: u64,
    /// pose pesawat yang sudah dipindahkan: (x, z, arah)
    pub ship: Option<(f32, f32, f32)>,
}

pub const SIZE: usize = 1000;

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
        let mut m = Map { w, h, cells: cells.into(), spawn, loot, minerals, aliens, stations, elev: vec![0.0; w * h].into(), roof: vec![false; w * h].into(), ship: None, pad: None, key: 0 };
        m.finish();
        m
    }

    /// Perluas lapangan menjadi 1000x1000 dengan batu tersebar dan empat menara bertangga.
    fn expand(&mut self, seed: usize) {
        const TOWER: [&str; 7] = ["#########", "#.123456#", "#.#####7#", "#..#88888", "#..#88888", "#...#####", "###..####"];
        let (ow, oh, w, h) = (self.w, self.h, SIZE, SIZE);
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
        let mut elev = vec![0.0f32; w * h];
        let mut roof = vec![false; w * h];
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
                    roof[i] = true;
                    elev[i] = ch.to_digit(10).map_or(0.0, |n| n as f32 * 0.3);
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
        self.districts(seed, &mut cells, &mut roof);
        self.seal_pockets(w, &mut cells);
        self.w = w;
        self.h = h;
        self.cells = cells.into();
        self.elev = elev.into();
        self.roof = roof.into();
        self.finish();
    }

    fn finish(&mut self) {
        let (mut sx, mut sz, mut n, mut key) = (0.0f32, 0.0f32, 0.0f32, 1469598103934665603u64);
        for (i, c) in self.cells.iter().enumerate() {
            if *c == 5 {
                sx += (i % self.w) as f32 + 0.5;
                sz += (i / self.w) as f32 + 0.5;
                n += 1.0;
            }
            key = (key ^ if *c == 5 { 0 } else { *c } as u64).wrapping_mul(1099511628211);
        }
        self.pad = if n > 0.0 { Some((sx / n, sz / n)) } else { None };
        self.key = key ^ ((self.w as u64) << 32);
    }

    /// Celah yang terkurung batu ditutup, agar tidak ada barang/alien yang tak bisa dicapai.
    fn seal_pockets(&mut self, w: usize, cells: &mut [u8]) {
        let mut seen = vec![false; cells.len()];
        let start = self.spawn.y as usize * w + self.spawn.x as usize;
        seen[start] = true;
        let mut stack = vec![start];
        // tepi peta selalu dinding, jadi tetangga tidak pernah keluar batas
        while let Some(i) = stack.pop() {
            for n in [i - 1, i + 1, i - w, i + w] {
                if !seen[n] && (cells[n] == 0 || cells[n] == 6) {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
        for (i, c) in cells.iter_mut().enumerate() {
            if !seen[i] && (*c == 0 || *c == 6) {
                *c = 1;
            }
        }
        let open = |p: &V2| seen[p.y as usize * w + p.x as usize];
        self.loot.retain(|p| open(p));
        self.minerals.retain(|p| open(p));
        self.aliens.retain(|p| open(p));
    }

    /// Kawasan per petak 32x32: gedung berongga, bangkai pesawat, bangunan khas planet, gudang, batu.
    /// Sel 7 = dinding gedung, 9 = bagian padat model, 10/11/12 = titik model (bangkai / khas planet).
    fn districts(&mut self, seed: usize, cells: &mut [u8], roof: &mut [bool]) {
        const LOT: usize = 32;
        let w = SIZE;
        let theme = seed + 1;
        let rnd = |a: usize, b: usize| -> usize {
            let mut h = (a as u32).wrapping_mul(374_761_393) ^ (b as u32).wrapping_mul(668_265_263) ^ (seed as u32 + 7).wrapping_mul(2_246_822_519);
            h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
            (h ^ (h >> 16)) as usize
        };
        for ly in 0..SIZE / LOT {
            for lx in 0..SIZE / LOT {
                let (ox, oy) = (lx * LOT, ly * LOT);
                if ox < 140 && oy < 128 {
                    continue;
                }
                let id = ly * 64 + lx;
                let (cx, cy) = (ox + 16, oy + 16);
                let at = |x: usize, y: usize| y * w + x;
                let point = |x: usize, y: usize| V2::new(x as f32 + 0.5, y as f32 + 0.5);
                // batu tersebar di tepi petak
                for k in 0..10 {
                    let (x, y) = (ox + 1 + rnd(id, k) % 30, oy + 1 + rnd(id, k + 40) % 4);
                    cells[at(x, y)] = if k % 4 == 0 { 4 } else { 1 };
                }
                match rnd(id, 99) % 100 {
                    0..=27 => {
                        let h = 5 + (rnd(id, 1) % 3) as i32;
                        let inside = |dx: i32, dz: i32| -> bool {
                            let (ax, az) = (dx.abs(), dz.abs());
                            match theme {
                                1 => ax <= h && az < h,
                                2 => ax.max(az) <= h && ax + az <= h + 3,
                                3 => (ax <= h && az <= 2) || (az <= h && ax <= 2),
                                4 => (ax * ax) * (h - 1) * (h - 1) + (az * az) * h * h <= h * h * (h - 1) * (h - 1),
                                5 => ax + az <= h + 1,
                                _ => ax <= h && az <= h && !(dx > 1 && dz < -1),
                            }
                        };
                        for dz in -h - 1..=h + 1 {
                            for dx in -h - 1..=h + 1 {
                                if !inside(dx, dz) {
                                    continue;
                                }
                                let i = at((cx as i32 + dx) as usize, (cy as i32 + dz) as usize);
                                let edge = (-1..=1).any(|a| (-1..=1).any(|b| !inside(dx + a, dz + b)));
                                roof[i] = true;
                                if edge && !(dz > 2 && dx.abs() <= 1) {
                                    cells[i] = 7;
                                }
                            }
                        }
                        self.loot.push(point(cx, cy - 1));
                        self.minerals.push(point(cx + 1, cy));
                    }
                    28..=47 => {
                        // lorong bangkai: dua dinding lambung, ujung terbuka
                        for x in cx - 5..=cx + 5 {
                            cells[at(x, cy - 2)] = 9;
                            if x != cx && x != cx + 1 {
                                cells[at(x, cy + 2)] = 9;
                            }
                        }
                        cells[at(cx, cy - 2)] = 10;
                        self.loot.push(point(cx - 2, cy));
                        self.loot.push(point(cx + 3, cy));
                    }
                    48..=77 => {
                        let kind = 11 + (rnd(id, 2) % 2) as u8;
                        let open = kind == 12 && (theme == 2 || theme == 6);
                        for dy in 0..5 {
                            for dx in 0..5 {
                                if !open || (dy == 2 && (dx == 0 || dx == 4)) {
                                    cells[at(cx + dx - 2, cy + dy - 2)] = 9;
                                }
                            }
                        }
                        // gerbang/lengkungan: titik model di tiang kiri agar tengahnya bisa dilewati
                        cells[at(if open { cx - 2 } else { cx }, cy)] = kind;
                        self.minerals.push(point(cx + 4, cy));
                    }
                    78..=90 => {
                        for k in 0..3 {
                            let (bx, by) = (ox + 6 + k * 8, oy + 10 + rnd(id, 5 + k) % 10);
                            for dy in 0..3 + k % 2 {
                                for dx in 0..4 {
                                    cells[at(bx + dx, by + dy)] = 2;
                                }
                            }
                            cells[at(bx + 1, by + 6)] = 3;
                        }
                        self.loot.push(point(cx, oy + 26));
                    }
                    _ => {
                        for k in 0..60 {
                            cells[at(ox + 4 + rnd(id, 100 + k) % 24, oy + 6 + rnd(id, 200 + k) % 22)] = 1;
                        }
                        self.minerals.push(point(cx, oy + 29));
                    }
                }
                if rnd(id, 3) % 5 == 0 {
                    self.aliens.push(point(cx, oy + 29));
                }
            }
        }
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
        if let Some((sx, sy, yaw)) = self.ship {
            let (sn, cs) = yaw.sin_cos();
            let (rx, ry) = (x as f32 + 0.5 - sx, y as f32 + 0.5 - sy);
            if (rx * cs + ry * sn).abs() <= 1.45 && (ry * cs - rx * sn).abs() <= 1.45 {
                return 5;
            }
        }
        let base = self.base_cell(x, y);
        if base == 5 && self.ship.is_some() {
            0
        } else {
            base
        }
    }

    fn base_cell(&self, x: i32, y: i32) -> u8 {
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
