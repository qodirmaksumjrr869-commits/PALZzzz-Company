//! Renderer PALZzzyy Company v5: dunia 3D low-poly bertekstur pixel art yang dirender pada
//! resolusi rendah (CPU, z-buffer) lalu diperbesar. Lapangan terbuka berbukit, kompleks industri,
//! interior pesawat, dan makhluk 3D. Semua prosedural.
use super::camera::{Camera, FOV_T};
use super::lighting::Atmosphere;
use super::mesh::{add, dot, mul, sub, Builder, Tri, P3};
use super::models::{self, glow, mat, tint};
use super::raster::*;
use crate::common::V2;
use crate::planets::Map;
use macroquad::prelude::*;
use std::f32::consts::PI;

/// Makhluk / benda yang dirender sebagai model 3D.
#[derive(Clone, Copy)]
pub struct SpriteDraw {
    pub pos: V2,
    pub shape: u8,
    pub color: [u8; 3],
    pub eye: [u8; 3],
    pub size: f32,
    pub lift: f32,
    /// arah hadap (radian, di bidang peta)
    pub yaw: f32,
    /// pose animasi (langkah, serangan, terkena pukul)
    pub pose: models::Pose,
    /// 0..1 progres roboh (makhluk mati)
    pub fall: f32,
}

/// Pemandangan di luar jendela pesawat (planet yang diorbit atau tujuan perjalanan).
#[derive(Clone, Copy)]
pub struct SpaceView {
    pub planet: bool,
    /// tema planet (1 Mars ... 6 Uranus)
    pub theme: u8,
    pub col: [u8; 3],
    pub glow: [u8; 3],
    /// radius sudut planet
    pub radius: f32,
    /// 0..1 kecepatan lompat antarplanet (bintang memanjang)
    pub warp: f32,
}

impl SpaceView {
    pub fn empty() -> SpaceView {
        SpaceView { planet: false, theme: 1, col: [150, 120, 100], glow: [200, 150, 120], radius: 0.3, warp: 0.0 }
    }
}

/// Apa yang dipegang tangan pemain di layar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Held {
    Torch,
    Blade,
    Baton,
    Hammer,
    Pistol,
    Rifle,
    Cannon,
}

#[derive(Clone, Copy, Debug)]
pub struct HandState {
    pub held: Held,
    /// 0 = diam; 0..1 = progres animasi menyerang
    pub swing: f32,
    /// 0..1 kilat moncong senjata
    pub flash: f32,
}

impl HandState {
    pub fn idle() -> HandState {
        HandState { held: Held::Torch, swing: 0.0, flash: 0.0 }
    }
}

/// Keadaan bagian luar pesawat pendarat.
#[derive(Clone, Copy, Debug, Default)]
pub struct ShipFx {
    /// 0 = pintu tertutup, 1 = pintu terbuka penuh dan tangga turun
    pub door: f32,
    /// mode roda: aktif, arah badan, jarak tempuh roda kiri/kanan
    pub wheels: bool,
    pub yaw: f32,
    pub roll: [f32; 2],
    /// 0..1 tombol pintu sedang ditekan
    pub button: f32,
    /// ketinggian di atas tanah saat mendarat
    pub alt: f32,
    /// 0..1 nyala mesin
    pub flame: f32,
}

const CHUNK: usize = 6;
const MAX_DIST: f32 = 34.0;
const EYE: f32 = 0.66;
const SHIP_H: f32 = 2.1;

fn hash2(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393).wrapping_add((y as u32).wrapping_mul(668_265_263));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

fn vnoise(x: f32, y: f32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (ix, iy) = (xi as i32, yi as i32);
    let a = hash2(ix, iy);
    let b = hash2(ix + 1, iy);
    let c = hash2(ix, iy + 1);
    let d = hash2(ix + 1, iy + 1);
    a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy
}

fn fr(x: f32) -> f32 {
    x - x.floor()
}

fn mixc(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

/// Geometri statis satu peta, dikelompokkan per petak.
pub struct Scene {
    key: u64,
    cw: usize,
    chunks: std::collections::HashMap<usize, Vec<Tri>>,
    bh: Vec<f32>,
    /// tinggi tanah di titik sudut sel
    heights: Vec<f32>,
    w: usize,
    h: usize,
}

impl Scene {
    pub fn ground(&self, x: f32, z: f32) -> f32 {
        let x = x.clamp(0.0, self.w as f32 - 0.001);
        let z = z.clamp(0.0, self.h as f32 - 0.001);
        let (ix, iz) = (x as usize, z as usize);
        let (fx, fz) = (x - ix as f32, z - iz as f32);
        let s = self.w + 1;
        let a = self.heights[iz * s + ix];
        let b = self.heights[iz * s + ix + 1];
        let c = self.heights[(iz + 1) * s + ix];
        let d = self.heights[(iz + 1) * s + ix + 1];
        (a + (b - a) * fx) * (1.0 - fz) + (c + (d - c) * fx) * fz
    }

    /// Bangun geometri satu petak saat pertama kali terlihat.
    fn ensure(&mut self, i: usize, map: &Map, atm: &Atmosphere) {
        if self.chunks.contains_key(&i) {
            return;
        }
        let (x0, z0) = ((i % self.cw) * CHUNK, (i / self.cw) * CHUNK);
        let mut b = Builder::new(atm.ambient * 0.95, 0.6);
        build_outdoor(map, atm, &mut b, &self.heights, &self.bh, (x0, (x0 + CHUNK).min(map.w)), (z0, (z0 + CHUNK).min(map.h)));
        self.chunks.insert(i, b.tris);
    }
}

fn map_key(map: &Map, theme: u8) -> u64 {
    map.key ^ theme as u64
}

fn heights(map: &Map, outdoor: bool) -> Vec<f32> {
    let s = map.w + 1;
    let mut out = vec![0.0f32; s * (map.h + 1)];
    if !outdoor {
        return out;
    }
    for z in 0..=map.h {
        for x in 0..=map.w {
            let mut flat = false;
            for (dx, dz) in [(-1i32, -1i32), (0, -1), (-1, 0), (0, 0)] {
                let c = map.cell(x as i32 + dx, z as i32 + dz);
                flat |= c == 2 || c == 3 || c == 5 || c >= 7;
            }
            let spawn_d = V2::new(x as f32, z as f32).dist(map.spawn);
            let k = ((spawn_d - 2.5) / 4.0).clamp(0.0, 1.0);
            let n = vnoise(x as f32 * 0.17, z as f32 * 0.17) - 0.35;
            out[z * s + x] = if flat { 0.0 } else { n * 1.1 * k + (vnoise(x as f32 * 0.6, z as f32 * 0.6) - 0.5) * 0.16 * k };
        }
    }
    out
}

/// Kelompokkan dinding beton yang menyatu agar tinggi satu gedung seragam.
fn building_heights(map: &Map) -> Vec<f32> {
    let mut out = vec![0.0f32; map.w * map.h];
    for start in 0..map.cells.len() {
        if map.cells[start] != 2 || out[start] > 0.0 {
            continue;
        }
        let height = 1.7 + hash2(start as i32, 71) * 2.6;
        let mut stack = vec![start];
        out[start] = height;
        while let Some(i) = stack.pop() {
            let (x, z) = ((i % map.w) as i32, (i / map.w) as i32);
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, nz) = (x + dx, z + dz);
                if nx >= 0 && nz >= 0 && (nx as usize) < map.w && (nz as usize) < map.h {
                    let j = nz as usize * map.w + nx as usize;
                    if map.cells[j] == 2 && out[j] == 0.0 {
                        out[j] = height;
                        stack.push(j);
                    }
                }
            }
        }
    }
    out
}

/// Batu tak beraturan / kristal / kolom sesuai planet.
fn rock(b: &mut Builder, theme: u8, cx: f32, cz: f32, y: f32, height: f32, col: [u8; 3], seed: i32) {
    let m = mat(tint(col, 0.85 + 0.3 * hash2(seed, 5)), T_ROCK);
    b.reset();
    if theme == 6 || (theme == 5 && hash2(seed, 9) > 0.5) {
        // kristal / duri es
        b.tube([cx, y - 0.2, cz], [cx, y + height * 0.45, cz], 0.78, 0.6, 6, m, true);
        for k in 0..3 {
            let a = hash2(seed, k) * 2.0 * PI;
            let top = [cx + a.cos() * 0.45, y + height * (0.8 + 0.5 * hash2(seed, k + 3)), cz + a.sin() * 0.45];
            b.tube([cx + a.cos() * 0.15, y, cz + a.sin() * 0.15], top, 0.42, 0.0, 5, mat(tint(col, 1.3), T_STRIPE), false);
        }
        return;
    }
    let n = 7;
    let pt = |k: usize, ring: usize| -> P3 {
        let k = k % n;
        let a = k as f32 / n as f32 * 2.0 * PI + hash2(seed, 1) * 6.0;
        let j = hash2(seed * 7 + k as i32, ring as i32 + 2);
        let (rad, hy) = match ring {
            0 => (0.86 + 0.14 * j, -0.3),
            1 => (0.66 + 0.24 * j, height * (0.5 + 0.2 * j)),
            _ => (0.28 + 0.2 * j, height * (0.82 + 0.3 * j)),
        };
        let rad = if theme == 2 { rad.min(0.74) } else { rad };
        [cx + a.cos() * rad, y + hy, cz + a.sin() * rad]
    };
    let inside = [cx, y + height * 0.4, cz];
    for k in 0..n {
        let u = k as f32 * 0.6;
        for r in 0..2 {
            let q = [pt(k, r), pt(k + 1, r), pt(k + 1, r + 1), pt(k, r + 1)];
            let (v0, v1) = (height - q[0][1] + y, height - q[3][1] + y);
            b.tri_world([q[0], q[1], q[2]], [[u, v0], [u + 0.6, v0], [u + 0.6, v1]], m, Some(inside));
            b.tri_world([q[0], q[2], q[3]], [[u, v0], [u + 0.6, v1], [u, v1]], m, Some(inside));
        }
        let top = [cx, y + height * 1.02, cz];
        b.tri_world([top, pt(k, 2), pt(k + 1, 2)], [[0.0, 0.0], [u, 0.6], [u + 0.6, 0.6]], m, Some(inside));
    }
}

fn silo(b: &mut Builder, cx: f32, cz: f32, col: [u8; 3], seed: i32) {
    b.reset();
    let body = mat(col, T_METAL);
    let rim = mat(tint(col, 0.55), T_METAL);
    let h = 2.3 + hash2(seed, 3) * 0.9;
    for (dx, dz) in [(-0.3f32, -0.3f32), (0.3, -0.3), (-0.3, 0.3), (0.3, 0.3)] {
        b.tube([cx + dx, 0.0, cz + dz], [cx + dx, 0.9, cz + dz], 0.07, 0.07, 4, rim, false);
    }
    b.tube([cx, 0.45, cz], [cx, 0.85, cz], 0.12, 0.55, 10, rim, false);
    b.tube([cx, 0.85, cz], [cx, h, cz], 0.55, 0.55, 10, body, false);
    for y in [0.85f32, (h + 0.85) * 0.5, h] {
        b.tube([cx, y - 0.05, cz], [cx, y + 0.05, cz], 0.6, 0.6, 10, rim, false);
    }
    b.tube([cx, h, cz], [cx, h + 0.3, cz], 0.55, 0.12, 10, body, true);
}

fn tree_or_pole(b: &mut Builder, theme: u8, cx: f32, cz: f32, y: f32, seed: i32) {
    b.reset();
    if hash2(seed, 21) > 0.6 {
        // tiang listrik
        let m = mat([74, 58, 46], T_WOOD);
        b.tube([cx, y - 0.2, cz], [cx, y + 2.7, cz], 0.09, 0.07, 6, m, true);
        for h in [2.5f32, 2.2] {
            b.bx([cx, y + h, cz], [0.5, 0.035, 0.035], m);
        }
        for dx in [-0.45f32, 0.45] {
            b.ell([cx + dx, y + 2.56, cz], [0.04, 0.06, 0.04], mat([120, 180, 170], T_FLAT));
        }
    } else {
        let col = match theme {
            4 => [104, 96, 56],
            5 => [70, 96, 150],
            6 => [80, 140, 140],
            _ => [72, 52, 42],
        };
        let m = mat(col, T_WOOD);
        let top = [cx + (hash2(seed, 2) - 0.5) * 0.5, y + 1.5 + hash2(seed, 3), cz];
        b.tube([cx, y - 0.2, cz], top, 0.17, 0.05, 6, m, false);
        for k in 0..4 {
            let f = 0.4 + 0.15 * k as f32;
            let from = add([cx, y, cz], mul(sub(top, [cx, y, cz]), f));
            let a = hash2(seed, 10 + k) * 2.0 * PI;
            let to = add(from, [a.cos() * 0.6, 0.35 + 0.2 * hash2(seed, k), a.sin() * 0.6]);
            b.tube(from, to, 0.06, 0.0, 4, m, false);
        }
    }
}

/// Bangunan besar. `v`: 10 = bangkai pesawat, 11/12 = dua bangunan khas tiap planet.
fn prop(b: &mut Builder, theme: u8, v: u8, cx: f32, cz: f32, atm: &Atmosphere) {
    b.reset();
    let open = v == 12 && (theme == 2 || theme == 6);
    let cx = match v {
        10 => cx - 5.0,
        _ if open => cx + 2.0,
        _ => cx,
    };
    let body = mat(atm.walls[2], T_METAL);
    let wall = mat(atm.walls[1], T_CONCRETE);
    let dark = mat([48, 46, 50], T_METAL);
    let rust = mat([140, 80, 48], T_METAL);
    let o = |x: f32, y: f32, z: f32| -> P3 { [cx + x, y, cz + z] };
    match (theme, v) {
        (_, 10) => {
            for z in [0.0f32, 4.0] {
                for k in 0..11 {
                    if z > 0.0 && (k == 5 || k == 6) {
                        continue;
                    }
                    let h = 0.8 + 0.25 * hash2(k, theme as i32);
                    b.bx(o(k as f32, h, z), [0.5, h, 0.25], if k % 4 == 1 { rust } else { body });
                }
            }
            for k in 0..4 {
                let x = 0.5 + k as f32 * 3.0;
                b.tube(o(x, 1.6, 0.0), o(x, 2.7, 2.0), 0.12, 0.12, 5, dark, false);
                if k != 2 {
                    b.tube(o(x, 2.7, 2.0), o(x, 1.6, 4.0), 0.12, 0.12, 5, dark, false);
                }
            }
            b.bx(o(2.0, 2.72, 2.0), [1.5, 0.06, 0.9], body);
            b.bx(o(1.0, 3.3, 0.2), [0.9, 1.1, 0.08], rust); // sirip ekor
            b.bx(o(5.0, 0.35, -2.4), [1.1, 0.07, 2.2], body); // sayap patah
            b.tube(o(10.8, 0.6, 2.0), o(12.4, 0.2, 2.6), 1.1, 0.1, 9, body, true); // hidung terlepas
        }
        (1, 11) => {
            b.ell(o(0.0, 0.2, 0.0), [2.4, 2.2, 2.4], body);
            b.tube(o(0.0, 2.2, 0.0), o(0.0, 3.8, 0.0), 0.08, 0.04, 4, dark, false);
            b.bx(o(2.3, 0.7, 0.0), [0.2, 0.6, 0.5], dark);
        }
        (1, _) | (3, 12) => {
            for (x, z) in [(-2.0f32, -2.0f32), (2.0, -2.0), (-2.0, 2.0), (2.0, 2.0)] {
                b.tube(o(x, 0.0, z), o(x * 0.2, 5.0, z * 0.2), 0.14, 0.1, 5, rust, false);
            }
            b.bx(o(1.2, 5.1, 0.0), [2.2, 0.18, 0.18], body);
            b.tube(o(0.0, 5.0, 0.0), o(0.0, 0.0, 0.0), 0.16, 0.35, 7, dark, false);
        }
        (2, 11) => {
            for (x, z, h) in [(-1.3f32, -1.0f32, 5.5f32), (1.2, 0.0, 4.2), (-0.4, 1.4, 3.4)] {
                b.tube(o(x, 0.0, z), o(x, h, z), 0.75, 0.55, 10, wall, false);
                b.tube(o(x, h, z), o(x, h + 0.25, z), 0.65, 0.65, 10, mat([255, 120, 30], T_HAZARD), true);
            }
        }
        (2, _) => {
            for sd in [-2.0f32, 2.0] {
                b.tube(o(sd, 0.0, 0.0), o(sd * 0.6, 3.2, 0.0), 0.7, 0.45, 6, mat([86, 52, 40], T_ROCK), false);
            }
            b.tube(o(-1.3, 3.1, 0.0), o(1.3, 3.1, 0.0), 0.5, 0.5, 6, mat([86, 52, 40], T_ROCK), true);
        }
        (3, _) => {
            for x in [-1.6f32, 1.6] {
                for z in [-1.6f32, 1.6] {
                    b.tube(o(x, 0.0, z), o(x, 1.4, z), 0.09, 0.09, 4, dark, false);
                    b.bx(o(x, 1.5 + x * 0.1, z), [1.1, 0.04, 0.8], mat([40, 64, 130], T_GRATE));
                }
            }
        }
        (4, 11) => {
            b.ell(o(0.0, 2.1, 0.0), [1.9, 1.9, 1.9], body);
            for x in [-1.3f32, 1.3] {
                for z in [-1.3f32, 1.3] {
                    b.tube(o(x, 0.0, z), o(x * 0.7, 1.4, z * 0.7), 0.16, 0.16, 5, rust, false);
                }
            }
            b.tube(o(1.8, 2.1, 0.0), o(2.4, 0.0, 0.0), 0.18, 0.18, 6, dark, false);
        }
        (4, _) => {
            b.bx(o(0.0, 0.3, 0.0), [2.2, 0.3, 1.0], dark);
            b.tube(o(0.0, 0.5, 0.0), o(0.0, 2.6, 0.0), 0.35, 0.18, 6, rust, false);
            b.tube(o(-2.0, 2.0, 0.0), o(2.0, 3.2, 0.0), 0.2, 0.2, 6, body, true);
            b.bx(o(2.1, 2.9, 0.0), [0.35, 0.6, 0.3], body);
            b.tube(o(2.2, 2.4, 0.0), o(2.2, 0.0, 0.0), 0.05, 0.05, 4, dark, false);
        }
        (5, 11) => {
            b.tube(o(0.0, 0.0, 0.0), o(0.0, 6.5, 0.0), 0.5, 0.08, 6, dark, false);
            for k in 1..5 {
                let y = k as f32 * 1.3;
                b.tube(o(0.0, y, 0.0), o(0.0, y + 0.12, 0.0), 1.2 - k as f32 * 0.18, 1.2 - k as f32 * 0.18, 10, body, true);
            }
            b.ell(o(0.0, 6.7, 0.0), [0.25, 0.25, 0.25], glow([150, 220, 255]));
        }
        (5, _) => {
            b.ell(o(0.0, 0.7, 0.0), [3.0, 1.2, 1.4], body);
            b.bx(o(0.3, 2.1, 0.0), [0.6, 0.55, 0.35], rust);
            b.tube(o(0.3, 2.6, 0.0), o(0.3, 3.5, 0.0), 0.06, 0.06, 4, dark, false);
            for k in 0..3 {
                b.ell(o(-1.2 + k as f32 * 1.2, 1.0, 1.36), [0.2, 0.2, 0.08], glow([255, 210, 120]));
            }
        }
        (_, 11) => {
            let ice = mat([150, 225, 230], T_STRIPE);
            b.tube(o(0.0, 0.0, 0.0), o(0.3, 5.5, 0.0), 1.1, 0.0, 5, ice, false);
            for k in 0..5 {
                let a = k as f32 * 1.26;
                b.tube(o(a.cos() * 1.5, 0.0, a.sin() * 1.5), o(a.cos() * 2.1, 2.0 + hash2(k, 6), a.sin() * 2.1), 0.45, 0.0, 5, ice, false);
            }
        }
        _ => {
            for k in 0..12 {
                let (a, n) = (k as f32 * PI / 6.0, (k + 1) as f32 * PI / 6.0);
                b.tube(o(a.cos() * 2.2, 2.2 + a.sin() * 2.2, 0.0), o(n.cos() * 2.2, 2.2 + n.sin() * 2.2, 0.0), 0.3, 0.3, 5, if k % 3 == 0 { glow([90, 255, 220]) } else { body }, false);
            }
        }
    }
}

/// Pesawat pendarat di belakang titik spawn (sel `X` = tabrakan).
fn lander(b: &mut Builder, cx: f32, cz: f32) {
    b.reset();
    let hull = mat([150, 146, 136], T_METAL);
    let rust = mat([158, 84, 42], T_METAL);
    let dark = mat([54, 54, 60], T_METAL);
    for (dx, dz) in [(-1.3f32, -1.3f32), (1.3, -1.3), (-1.3, 1.3), (1.3, 1.3)] {
        b.tube([cx + dx * 1.15, 0.0, cz + dz * 1.15], [cx + dx * 0.7, 0.8, cz + dz * 0.7], 0.12, 0.16, 6, dark, false);
        b.tube([cx + dx * 1.15, 0.0, cz + dz * 1.15], [cx + dx * 1.15, 0.1, cz + dz * 1.15], 0.3, 0.3, 8, dark, true);
    }
    b.bx([cx, 1.45, cz], [1.25, 0.75, 1.3], hull);
    b.bx([cx, 2.33, cz], [0.95, 0.14, 1.0], rust);
    b.bx([cx, 0.62, cz], [0.9, 0.09, 0.9], dark);
    // pintu dan jendela menghadap spawn (+x)
    b.bx([cx + 1.27, 1.25, cz], [0.02, 0.52, 0.42], dark);
    b.bx([cx + 1.3, 1.25, cz], [0.01, 0.44, 0.34], mat([255, 190, 90], T_GRATE));
    b.bx([cx + 1.28, 1.95, cz], [0.02, 0.09, 0.9], glow([255, 170, 70]));
    b.bx([cx + 1.27, 0.76, cz], [0.03, 0.08, 0.55], mat([230, 180, 40], T_HAZARD));
    b.tube([cx - 0.5, 2.45, cz - 0.4], [cx - 0.5, 3.7, cz - 0.4], 0.05, 0.03, 5, dark, false);
    b.ell([cx - 0.5, 3.75, cz - 0.4], [0.09, 0.09, 0.09], glow([255, 60, 50]));
    b.tube([cx - 1.25, 1.2, cz + 0.6], [cx - 1.7, 1.2, cz + 0.6], 0.3, 0.45, 9, dark, false);
    b.tube([cx - 1.25, 1.2, cz - 0.6], [cx - 1.7, 1.2, cz - 0.6], 0.3, 0.45, 9, dark, false);
}

fn build_outdoor(map: &Map, atm: &Atmosphere, b: &mut Builder, hs: &[f32], bh: &[f32], xr: (usize, usize), zr: (usize, usize)) {
    let theme = atm.theme;
    let s = map.w + 1;
    let hat = |x: i32, z: i32| hs[z.clamp(0, map.h as i32) as usize * s + x.clamp(0, map.w as i32) as usize];
    let vlight = |b: &Builder, x: i32, z: i32| {
        let n = super::mesh::norm([hat(x - 1, z) - hat(x + 1, z), 2.0, hat(x, z - 1) - hat(x, z + 1)]);
        b.light(n)
    };
    let mut lx = Vec::new();
    for z in zr.0 as i32..zr.1 as i32 {
        for x in xr.0 as i32..xr.1 as i32 {
            let seed = z * 977 + x;
            // ---- tanah
            let patch = vnoise(x as f32 * 0.21 + 9.0, z as f32 * 0.21);
            let mut col = tint(atm.floor, 0.78 + 0.5 * patch);
            let mut tex = T_SAND;
            let mut emissive = false;
            let rnd = hash2(x * 3 + 1, z * 5 + 2);
            match theme {
                2 if (vnoise(x as f32 * 0.3, z as f32 * 0.3) - 0.5).abs() < 0.035 => {
                    col = [235, 96, 24];
                    emissive = true;
                }
                3 if rnd > 0.9 => col = tint(col, 0.62),
                4 if vnoise(x as f32 * 0.16, z as f32 * 0.16) > 0.64 => {
                    col = [30, 36, 30];
                    tex = T_FLAT;
                }
                5 if rnd > 0.965 => {
                    col = [60, 220, 190];
                    emissive = true;
                }
                6 => col = mixc(col, [205, 235, 238], 0.35 * patch),
                _ => {}
            }
            if map.sludge(x, z) {
                // rawa limbah hitam berminyak
                col = tint([14, 17, 14], 0.8 + 0.7 * patch);
                tex = T_FLAT;
                emissive = false;
            }
            let pt = |i: i32, k: i32| [i as f32, hat(i, k), k as f32];
            let q = [pt(x, z), pt(x + 1, z), pt(x + 1, z + 1), pt(x, z + 1)];
            let uv = |i: i32, k: i32| [i as f32 * 0.9, k as f32 * 0.9];
            let uvs = [uv(x, z), uv(x + 1, z), uv(x + 1, z + 1), uv(x, z + 1)];
            let ls = [vlight(b, x, z), vlight(b, x + 1, z), vlight(b, x + 1, z + 1), vlight(b, x, z + 1)];
            let m = Mat { col, tex, emissive, outline: false };
            for ids in [[0usize, 1, 2], [0, 2, 3]] {
                b.reset();
                b.tri_world([q[ids[0]], q[ids[1]], q[ids[2]]], [uvs[ids[0]], uvs[ids[1]], uvs[ids[2]]], m, None);
                if let Some(t) = b.tris.last_mut() {
                    t.l = [ls[ids[0]], ls[ids[1]], ls[ids[2]]];
                }
            }
            // ---- rintangan
            let (cx, cz) = (x as f32 + 0.5, z as f32 + 0.5);
            let y = (hat(x, z) + hat(x + 1, z) + hat(x, z + 1) + hat(x + 1, z + 1)) * 0.25;
            let i = z as usize * map.w + x as usize;
            let e = map.elev[i];
            if e > 0.0 {
                b.reset();
                b.boxf([cx, e * 0.5, cz], [0.5, e * 0.5, 0.5], mat(tint(atm.walls[1], 0.7 + 0.1 * (x + z).rem_euclid(3) as f32), T_METAL), 1 | 4 | 8 | 16 | 32);
            }
            if map.roof[i] {
                b.reset();
                b.boxf([cx, 4.25, cz], [0.5, 0.05, 0.5], mat(tint(atm.walls[1], 0.5), T_METAL), 1 | 2);
            }
            match map.cell(x, z) {
                7 => {
                    let mut faces = 1u8;
                    for (bit, dx, dz) in [(4u8, -1i32, 0i32), (8, 1, 0), (16, 0, -1), (32, 0, 1)] {
                        if map.cell(x + dx, z + dz) != 7 {
                            faces |= bit;
                        }
                    }
                    let tex = if (x + z) % 3 == 0 { T_WINDOW } else { T_CONCRETE };
                    b.reset();
                    b.boxf([cx, 2.15, cz], [0.5, 2.15, 0.5], mat(atm.walls[1], tex), faces);
                }
                1 => {
                    let edge = x.min(z).min(map.w as i32 - 1 - x).min(map.h as i32 - 1 - z);
                    let height = if edge < 1 { 2.6 + 2.2 * hash2(seed, 4) } else if edge < 3 { 1.6 + 1.4 * hash2(seed, 4) } else { 0.7 + 1.1 * hash2(seed, 4) };
                    rock(b, theme, cx, cz, y, height, atm.walls[0], seed);
                }
                2 => {
                    let h = bh[z as usize * map.w + x as usize];
                    let col = atm.walls[1];
                    let mut faces = 1u8;
                    for (bit, dx, dz) in [(4u8, -1i32, 0i32), (8, 1, 0), (16, 0, -1), (32, 0, 1)] {
                        if map.cell(x + dx, z + dz) != 2 {
                            faces |= bit;
                        }
                    }
                    let tex = if hash2(seed, 8) > 0.62 { T_WINDOW } else { T_CONCRETE };
                    b.reset();
                    b.boxf([cx, h * 0.5, cz], [0.5, h * 0.5, 0.5], mat(col, tex), faces);
                    // alas garis bahaya dan lis atap
                    b.boxf([cx, 0.14, cz], [0.515, 0.14, 0.515], mat([190, 150, 60], T_HAZARD), faces & !1);
                    b.boxf([cx, h + 0.06, cz], [0.56, 0.08, 0.56], mat(tint(col, 0.6), T_METAL), faces | 1);
                    if hash2(seed, 12) > 0.72 {
                        b.tube([cx, h, cz], [cx, h + 0.5 + hash2(seed, 13), cz], 0.16, 0.16, 7, mat([96, 92, 90], T_METAL), true);
                    }
                    lx.push((x, z, h));
                }
                3 => silo(b, cx, cz, atm.walls[2], seed),
                v @ 10..=12 => prop(b, theme, v, cx, cz, atm),
                4 => tree_or_pole(b, theme, cx, cz, y, seed),
                0 => {
                    // semak gelap dan kerikil (tidak menghalangi)
                    let near_spawn = V2::new(cx, cz).dist(map.spawn) < 4.5;
                    let r = hash2(x * 11 + 3, z * 7 + 1);
                    if !near_spawn && r > 0.93 {
                        let col = match theme {
                            1 | 2 => [88, 26, 24],
                            4 => [76, 82, 36],
                            5 => [40, 90, 150],
                            6 => [40, 130, 120],
                            _ => [80, 80, 86],
                        };
                        b.reset();
                        for k in 0..5 {
                            let a = hash2(seed, k) * 2.0 * PI;
                            let top = [cx + a.cos() * 0.32, y + 0.16 + 0.24 * hash2(seed, k + 7), cz + a.sin() * 0.32];
                            b.tube([cx + a.cos() * 0.06, y - 0.05, cz + a.sin() * 0.06], top, 0.11, 0.0, 3, mat(col, T_SPOTS), false);
                        }
                    } else if r < 0.07 {
                        b.reset();
                        let s = 0.07 + r;
                        b.ell([cx + r * 3.0 - 0.1, y + s * 0.3, cz], [s, s * 0.6, s], mat(tint(atm.walls[0], 0.9), T_ROCK));
                    }
                }
                _ => {}
            }
        }
    }
    // pipa besar di udara menghubungkan gedung
    let mut used = 0;
    for &(x, z, h) in &lx {
        if used >= 1 || hash2(x * 17, z * 23) < 0.55 || map.cell(x + 1, z) == 2 {
            continue;
        }
        for d in 2..12 {
            if map.cell(x + d, z) == 2 {
                let y = (h - 0.35).min(2.3).max(1.7);
                b.reset();
                b.tube([x as f32 + 0.9, y, z as f32 + 0.5], [(x + d) as f32 + 0.1, y, z as f32 + 0.5], 0.17, 0.17, 7, mat([112, 104, 98], T_METAL), false);
                used += 1;
                break;
            }
        }
    }
    // pesawat pendarat digambar dinamis tiap frame (pintu, tangga, antena bergerak)
}

/// Titik tengah pesawat pendarat (sel `X`), bila ada.
pub fn lander_center(map: &Map) -> Option<(f32, f32)> {
    map.ship.map(|s| (s.0, s.1)).or(map.pad)
}


/// Pesawat pendarat ala stasiun luar angkasa: modul samping + panel surya, jendela menyala, mesin 3 nozzle,
/// antena radar berputar, pintu geser dan tangga yang turun, serta tombol pintu yang bisa ditekan.
/// Koordinat lokal: pintu menghadap +x.
fn lander_dynamic(b: &mut Builder, cx: f32, cz: f32, gy: f32, fx: &ShipFx, time: f32) {
    b.tris.clear();
    b.reset();
    let hull = mat([150, 146, 136], T_METAL);
    let rust = mat([158, 84, 42], T_METAL);
    let dark = mat([54, 54, 60], T_METAL);
    let steel = mat([120, 126, 132], T_METAL);
    let o = |x: f32, y: f32, z: f32| -> P3 { [cx + x, gy + y, cz + z] };
    let win = glow([150, 215, 255]);
    // kaki pendarat (diganti roda setelah mode roda dipakai)
    let gy = gy + if fx.wheels { ((fx.roll[0] + fx.roll[1]) * 3.5).sin() * 0.035 } else { 0.0 };
    let o = |x: f32, y: f32, z: f32| -> P3 { [cx + x, gy + y, cz + z] };
    if fx.wheels {
        let tire = mat([34, 34, 38], T_METAL);
        for (side, sd) in [-1.0f32, 1.0].into_iter().enumerate() {
            let spin = -fx.roll[side] / 0.36;
            for x in [-1.1f32, 0.0, 1.1] {
                // ban pejal: tertutup di sisi luar dan dalam
                b.tube(o(x, 0.36, sd * 1.4), o(x, 0.36, sd * 1.75), 0.33, 0.33, 12, tire, true);
                b.tube(o(x, 0.36, sd * 1.42), o(x, 0.36, sd * 1.4), 0.33, 0.33, 12, tire, true);
                // kembang ban yang ikut berputar
                for k in 0..8 {
                    let (s, c) = (spin + k as f32 * PI / 4.0).sin_cos();
                    b.bx(o(x + c * 0.32, 0.36 + s * 0.32, sd * 1.575), [0.055, 0.055, 0.19], if k % 2 == 0 { steel } else { dark });
                }
                // velg dan jari-jari di kedua sisi
                for z in [1.38f32, 1.77] {
                    for k in 0..3 {
                        let (s, c) = (spin + k as f32 * PI / 3.0).sin_cos();
                        let col = if k == 0 { rust } else { steel };
                        b.tube(o(x - c * 0.26, 0.36 - s * 0.26, sd * z), o(x + c * 0.26, 0.36 + s * 0.26, sd * z), 0.045, 0.045, 4, col, false);
                    }
                }
                // peredam kejut
                b.tube(o(x, 0.36, sd * 1.4), o(x * 0.8, 0.8, sd * 1.0), 0.07, 0.07, 6, steel, false);
            }
        }
    }
    for (dx, dz) in [(-1.3f32, -1.3f32), (1.3, -1.3), (-1.3, 1.3), (1.3, 1.3)].into_iter().filter(|_| !fx.wheels) {
        b.tube(o(dx * 1.15, 0.0, dz * 1.15), o(dx * 0.7, 0.8, dz * 0.7), 0.12, 0.16, 6, dark, false);
        b.tube(o(dx * 1.15, 0.0, dz * 1.15), o(dx * 1.15, 0.1, dz * 1.15), 0.3, 0.3, 8, dark, true);
    }
    // badan utama
    b.bx(o(0.0, 1.45, 0.0), [1.25, 0.75, 1.3], hull);
    b.bx(o(0.0, 2.33, 0.0), [0.95, 0.14, 1.0], rust);
    b.bx(o(0.0, 0.62, 0.0), [0.9, 0.09, 0.9], dark);
    // modul samping + panel surya
    for sd in [-1.0f32, 1.0] {
        b.tube(o(0.0, 1.3, sd * 1.3), o(0.0, 1.3, sd * 1.7), 0.22, 0.22, 8, steel, true);
        b.bx(o(0.0, 1.3, sd * 2.05), [0.75, 0.4, 0.35], hull);
        b.bx(o(0.0, 1.72, sd * 2.05), [0.7, 0.04, 0.3], rust);
        for k in 0..3 {
            b.bx(o(-0.45 + k as f32 * 0.45, 1.34, sd * 2.403), [0.14, 0.14, 0.012], win);
        }
        b.tube(o(0.0, 1.7, sd * 2.2), o(0.0, 2.05, sd * 2.9), 0.04, 0.04, 4, steel, false);
        b.bx(o(0.0, 2.1, sd * 3.3), [0.95, 0.025, 0.55], mat([40, 64, 130], T_GRATE));
    }
    // jendela badan utama (belakang dan samping)
    for x in [-0.7f32, 0.0, 0.7] {
        for sd in [-1.0f32, 1.0] {
            b.bx(o(x, 1.6, sd * 1.305), [0.24, 0.2, 0.01], dark);
            b.bx(o(x, 1.6, sd * 1.312), [0.2, 0.16, 0.01], win);
        }
    }
    // pintu geser ke samping, bukaan terang di baliknya
    let door = fx.door.clamp(0.0, 1.0);
    let slide = (door * 2.0).min(1.0);
    let lad = ((door - 0.45) / 0.55).clamp(0.0, 1.0);
    b.bx(o(1.255, 1.25, 0.0), [0.01, 0.55, 0.56], mat([30, 24, 22], T_METAL));
    b.bx(o(1.27, 1.25, -slide * 1.14), [0.02, 0.55, 0.56], dark);
    b.bx(o(1.28, 1.95, 0.0), [0.02, 0.09, 0.9], glow([255, 170, 70]));
    // tangga turun dari ambang pintu sampai ke tanah
    if lad > 0.02 {
        for sd in [-0.56f32, 0.56] {
            b.tube(o(1.3, 0.78, sd), o(1.3 + 1.15 * lad, 0.78 - 0.78 * lad, sd), 0.03, 0.03, 4, steel, false);
        }
        for i in 0..=6 {
            let t = i as f32 / 6.0 * lad;
            b.tube(o(1.3 + 1.15 * t, 0.78 - 0.78 * t, -0.56), o(1.3 + 1.15 * t, 0.78 - 0.78 * t, 0.56), 0.022, 0.022, 4, steel, false);
        }
    }
    // tombol pintu (menjorok saat ditekan)
    let pr = fx.button.clamp(0.0, 1.0);
    b.bx(o(1.265, 1.2, 0.88), [0.015, 0.14, 0.1], dark);
    let bc = if door > 0.5 { [255, 70, 60] } else { [70, 255, 110] };
    b.bx(o(1.29 - 0.022 * pr, 1.2, 0.88), [0.012, 0.06, 0.06], glow(bc));
    // antena radar berputar
    b.tube(o(-0.5, 2.45, -0.4), o(-0.5, 3.5, -0.4), 0.05, 0.03, 5, dark, false);
    b.tube(o(-0.5, 3.5, -0.4), o(-0.5, 3.6, -0.4), 0.12, 0.12, 8, steel, true);
    let a = time * 1.1;
    let d = [a.cos(), 0.28, a.sin()];
    let base = o(-0.5, 3.68, -0.4);
    let tip = [base[0] + d[0] * 0.28, base[1] + d[1] * 0.28, base[2] + d[2] * 0.28];
    let horn = [base[0] + d[0] * 0.75, base[1] + d[1] * 0.75, base[2] + d[2] * 0.75];
    b.tube(base, tip, 0.1, 0.62, 12, mat([225, 228, 230], T_METAL), true);
    b.tube(tip, horn, 0.025, 0.025, 4, dark, false);
    b.ell(horn, [0.05, 0.05, 0.05], glow([255, 200, 90]));
    // lampu suar
    b.tube(o(0.6, 2.45, 0.5), o(0.6, 3.2, 0.5), 0.05, 0.03, 5, dark, false);
    b.ell(o(0.6, 3.25, 0.5), [0.09, 0.09, 0.09], glow(if (time * 2.0).sin() > 0.0 { [255, 60, 50] } else { [110, 30, 30] }));
    // mesin belakang: rumah mesin + 3 nozzle berbentuk lonceng
    b.bx(o(-1.35, 1.2, 0.0), [0.12, 0.55, 0.95], dark);
    for (z, r) in [(-0.75f32, 0.3f32), (0.0, 0.4), (0.75, 0.3)] {
        b.tube(o(-1.45, 1.2, z), o(-2.05, 1.2, z), r * 0.65, r, 12, dark, false);
        b.tube(o(-1.5, 1.2, z), o(-1.54, 1.2, z), r * 0.72, r * 0.72, 12, rust, true);
        b.tube(o(-2.04, 1.2, z), o(-2.07, 1.2, z), r * 0.85, r * 0.85, 12, glow([255, 150, 70]), true);
        if fx.flame > 0.02 {
            let len = 1.3 * fx.flame * (0.85 + 0.15 * (time * 30.0 + z * 5.0).sin());
            b.tube(o(-2.07, 1.2, z), o(-2.07 - len, 1.2, z), r * 0.8, 0.03, 10, glow([255, 190, 90]), false);
        }
    }
    // semburan pendorong ke bawah saat turun
    if fx.alt > 0.05 {
        for (x, z) in [(-0.8f32, -0.8f32), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] {
            let len = (0.9 + 0.25 * (time * 37.0 + x * 3.0 + z).sin()).min(fx.alt + 0.4);
            b.tube(o(x, 0.55, z), o(x, 0.55 - len, z), 0.24, 0.02, 8, glow([255, 180, 80]), false);
        }
    }
    let (s, c) = fx.yaw.sin_cos();
    for t in b.tris.iter_mut() {
        for p in t.p.iter_mut() {
            let (dx, dz) = (p[0] - cx, p[2] - cz);
            p[0] = cx + dx * c - dz * s;
            p[2] = cz + dx * s + dz * c;
        }
        let n = t.n;
        t.n = [n[0] * c - n[2] * s, n[1], n[0] * s + n[2] * c];
    }
}

fn build_interior(map: &Map, atm: &Atmosphere, b: &mut Builder) {
    for z in 0..map.h as i32 {
        for x in 0..map.w as i32 {
            let (cx, cz) = (x as f32 + 0.5, z as f32 + 0.5);
            let c = map.cell(x, z);
            b.reset();
            if c == 0 {
                let strip = z == map.h as i32 / 2;
                let fm = if strip { mat([120, 104, 60], T_GRATE) } else { mat(tint(atm.floor, 0.95 + 0.1 * hash2(x, z)), T_METAL) };
                b.quad([[x as f32, 0.0, z as f32], [cx + 0.5, 0.0, z as f32], [cx + 0.5, 0.0, cz + 0.5], [x as f32, 0.0, cz + 0.5]], 1.0, 1.0, fm);
                b.quad([[x as f32, SHIP_H, z as f32], [cx + 0.5, SHIP_H, z as f32], [cx + 0.5, SHIP_H, cz + 0.5], [x as f32, SHIP_H, cz + 0.5]], 1.0, 1.0, mat(atm.ceiling, T_METAL));
                if x % 5 == 2 {
                    b.boxf([cx, SHIP_H - 0.06, cz], [0.09, 0.06, 0.5], mat([96, 62, 44], T_METAL), 2 | 4 | 8);
                }
                if x % 5 == 4 && z % 3 == 1 {
                    b.boxf([cx, SHIP_H - 0.04, cz], [0.3, 0.035, 0.12], glow([255, 214, 150]), 2 | 4 | 8 | 16 | 32);
                }
                continue;
            }
            // dinding: hanya sisi yang berbatasan dengan lantai
            let mut faces = 0u8;
            for (bit, dx, dz) in [(4u8, -1i32, 0i32), (8, 1, 0), (16, 0, -1), (32, 0, 1)] {
                let open = (x + dx) >= 0 && (z + dz) >= 0 && (x + dx) < map.w as i32 && (z + dz) < map.h as i32 && map.cell(x + dx, z + dz) == 0;
                if open {
                    faces |= bit;
                }
            }
            match c {
                2 => {
                    // tumpukan peti kargo
                    for (i, s) in [(0.0f32, 0.48f32), (0.96, 0.36)].iter().enumerate() {
                        if i == 1 && hash2(x, z) < 0.45 {
                            break;
                        }
                        b.bx([cx, s.0 + s.1, cz], [s.1, s.1, s.1], mat([134, 92, 54], T_WOOD));
                        b.bx([cx, s.0 + s.1, cz], [s.1 + 0.012, 0.07, s.1 + 0.012], mat([200, 150, 40], T_HAZARD));
                    }
                }
                4 => {
                    // jendela antariksa
                    b.boxf([cx, 0.3, cz], [0.5, 0.3, 0.5], mat(atm.walls[0], T_METAL), faces);
                    b.boxf([cx, 1.15, cz], [0.5, 0.55, 0.5], Mat { col: [0, 0, 0], tex: T_VIEW, emissive: true, outline: false }, faces);
                    b.boxf([cx, 1.9, cz], [0.5, 0.2, 0.5], mat(atm.walls[0], T_METAL), faces);
                    for y in [0.6f32, 1.7] {
                        b.boxf([cx, y, cz], [0.53, 0.04, 0.53], mat([150, 90, 50], T_METAL), faces | 1);
                    }
                }
                _ => {
                    let col = tint(atm.walls[0], 0.92 + 0.16 * hash2(x, z));
                    b.boxf([cx, SHIP_H * 0.5, cz], [0.5, SHIP_H * 0.5, 0.5], mat(col, T_METAL), faces);
                    b.boxf([cx, 0.11, cz], [0.52, 0.11, 0.52], mat([200, 150, 40], T_HAZARD), faces);
                    if c == 3 || (x + z) % 4 == 0 {
                        for y in [1.55f32, 1.82] {
                            b.boxf([cx, y, cz], [0.58, 0.07, 0.58], mat([150, 86, 52], T_STRIPE), faces | 1 | 2);
                        }
                    }
                }
            }
        }
    }
}

pub fn build_scene(map: &Map, atm: &Atmosphere) -> Scene {
    let outdoor = atm.theme != 0;
    let hs = heights(map, outdoor);
    let cw = (map.w + CHUNK - 1) / CHUNK;
    let ch = (map.h + CHUNK - 1) / CHUNK;
    let bh = if outdoor { building_heights(map) } else { Vec::new() };
    let mut scene = Scene { key: map_key(map, atm.theme), cw, chunks: Default::default(), bh, heights: hs, w: map.w, h: map.h };
    if !outdoor {
        let mut b = Builder::new(atm.ambient * 1.45, 0.25);
        build_interior(map, atm, &mut b);
        // interior kecil: satu petak saja
        scene.chunks.insert(0, b.tris);
    }
    let _ = ch;
    scene
}

// ======================= LANGIT =======================

fn mountain_h(theme: u8, a: f32, layer: f32) -> f32 {
    let s = (a * 2.3 + layer).sin() * 0.5 + (a * 5.1 + layer * 2.0).sin() * 0.3 + (a * 11.7 + layer * 3.0).sin() * 0.2;
    let smooth = s * 0.5 + 0.5;
    match theme {
        2 => {
            let t = 1.0 - (fr(a * 0.9 + layer * 0.3) * 2.0 - 1.0).abs();
            t * t * 0.9 + smooth * 0.15
        }
        3 => hash2((a * 14.0) as i32, layer as i32 + 3) * 0.6 + smooth * 0.4,
        6 => {
            let t = 1.0 - (fr(a * 1.4 + layer) * 2.0 - 1.0).abs();
            t * t * t * 0.95 + smooth * 0.1
        }
        _ => smooth,
    }
}

fn wrap_pi(a: f32) -> f32 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

fn draw_sky(c: &mut Canvas, atm: &Atmosphere, angle: f32, time: f32) {
    let theme = atm.theme;
    let (w, h) = (c.w as f32, c.h as f32);
    let hz = c.horizon;
    let low = tint(atm.fog, 0.92);
    for y in 0..c.h {
        let k = ((hz - y as f32) / hz).clamp(0.0, 1.0).powf(0.7);
        let col = if (y as f32) < hz { mixc(low, atm.ceiling, k) } else { atm.fog };
        for x in 0..c.w {
            let i = (y * c.w + x) * 4;
            c.rgba[i] = col[0];
            c.rgba[i + 1] = col[1];
            c.rgba[i + 2] = col[2];
            c.rgba[i + 3] = 255;
        }
    }
    let az_x = |a: f32| -> Option<f32> {
        let d = wrap_pi(a - angle);
        if d.abs() > 1.3 {
            None
        } else {
            Some(w * 0.5 * (1.0 + d.tan() / FOV_T))
        }
    };
    if theme == 3 || theme == 5 || theme == 6 {
        for i in 0..90 {
            if let Some(x) = az_x(hash2(i, 17) * 2.0 * PI) {
                let y = hash2(i, 19) * hz * 0.85;
                let a = 0.55 + 0.4 * (time * 2.0 + i as f32).sin();
                c.blend(x as i32, y as i32, [255, 255, 255], a);
            }
        }
    }
    match theme {
        1 => {
            if let Some(x) = az_x(0.5) {
                for (r, a) in [(0.14f32, 0.1f32), (0.08, 0.18), (0.035, 1.0)] {
                    c.disc(x, hz * 0.42, h * r, [255, 222, 185], a);
                }
            }
        }
        2 => {
            if let Some(x) = az_x(0.4) {
                for (r, a) in [(0.2f32, 0.12f32), (0.11, 0.3), (0.06, 0.85)] {
                    c.disc(x, hz * 0.5, h * r, [255, 196, 90], a);
                }
            }
        }
        3 => {
            if let Some(x) = az_x(0.6) {
                for (r, a) in [(0.2f32, 0.12f32), (0.13, 0.25), (0.1, 1.0)] {
                    c.disc(x, hz * 0.45, h * r, [255, 246, 220], a);
                }
            }
        }
        4 => {
            if let Some(x) = az_x(0.3) {
                let (y, r) = (hz * 0.4, h * 0.14);
                c.disc(x, y, r, [214, 172, 98], 1.0);
                for b in 0..4 {
                    let by = y - r * 0.6 + b as f32 * r * 0.36;
                    let half = (r * r - (by - y) * (by - y)).max(0.0).sqrt();
                    c.rect(x - half, by, half * 2.0, r * 0.08, [160, 120, 70], 0.6);
                }
                for rm in [1.65f32, 1.75, 2.1] {
                    for s in 0..220 {
                        let a = s as f32 / 220.0 * 2.0 * PI;
                        let (ex, ey) = (a.cos() * r * rm, a.sin() * r * rm * 0.22);
                        if ey < 0.0 && ex.abs() < r {
                            continue;
                        }
                        c.rect(x + ex * 0.96 - ey * 0.27, y + ex * 0.27 + ey * 0.96, 2.0, 2.0, [230, 204, 140], 0.85);
                    }
                }
            }
        }
        5 => {
            if let Some(x) = az_x(0.7) {
                c.disc(x, hz * 0.3, h * 0.04, [240, 215, 225], 1.0);
            }
            for i in 0..5 {
                let off = (time * (6.0 + i as f32 * 3.0) + hash2(i, 5) * w).rem_euclid(w * 1.5) - w * 0.4;
                c.rect(off, hz * (0.14 + 0.15 * i as f32), w * 0.6, h * 0.035, [6, 14, 52], 0.35);
            }
        }
        _ => {
            if let Some(x) = az_x(0.6) {
                c.disc(x, hz * 0.45, h * 0.025, [235, 252, 255], 1.0);
            }
            for x in 0..c.w {
                let a = angle + x as f32 / w;
                let top = hz * (0.12 + 0.08 * (time * 0.4 + a * 7.0).sin());
                let len = hz * (0.3 + 0.12 * (a * 19.0 - time).sin());
                for y in top as i32..(top + len) as i32 {
                    let f = (y as f32 - top) / len;
                    c.blend(x as i32, y, [90, 255, 200], 0.22 * (1.0 - f));
                }
            }
        }
    }
    // pegunungan berfaset
    for layer in 0..2 {
        let lf = layer as f32 * 4.0 + 1.0;
        let scale = if layer == 0 { 0.26 } else { 0.15 };
        let base = mixc(low, tint(atm.floor, 0.6), if layer == 0 { 0.3 } else { 0.55 });
        for x in 0..c.w {
            let d = ((x as f32 / w * 2.0 - 1.0) * FOV_T).atan();
            let a = angle + d;
            let mh = mountain_h(theme, a, lf) * h * scale;
            let face = if fr(a * 4.0 + lf * 0.37) < 0.5 { 1.0 } else { 0.9 };
            let top = (hz - mh).max(0.0) as usize;
            for y in top..(hz as usize).min(c.h) {
                let t = (y as f32 - top as f32) / (mh + 1.0);
                let col = mixc(tint(base, face), low, t * 0.75);
                let i = (y * c.w + x) * 4;
                c.rgba[i] = col[0];
                c.rgba[i + 1] = col[1];
                c.rgba[i + 2] = col[2];
            }
        }
    }
}

fn draw_weather(c: &mut Canvas, theme: u8, time: f32) {
    let (w, h) = (c.w as f32, c.h as f32);
    for i in 0..44 {
        let h1 = hash2(i, 31);
        let h2 = hash2(i, 32);
        match theme {
            1 => {
                let x = (h1 * w + time * w * (0.3 + 0.4 * h2)).rem_euclid(w * 1.2) - w * 0.1;
                c.rect(x, h2 * h, 3.0 + 9.0 * h1, 1.0, [235, 160, 110], 0.35);
            }
            2 => {
                let y = h - (time * 20.0 * (0.5 + h2) + h1 * h).rem_euclid(h);
                c.rect(h1 * w + (time + i as f32).sin() * 6.0, y, 1.0, 1.0, [255, 150, 40], 0.85);
            }
            5 => {
                let y = (time * 300.0 * (0.7 + h2) + h1 * h).rem_euclid(h);
                let x = (h1 * w + time * 50.0).rem_euclid(w);
                for k in 0..6 {
                    c.blend((x - k as f32 * 0.5) as i32, (y + k as f32) as i32, [160, 195, 255], 0.3);
                }
            }
            6 => {
                let x = (h1 * w + (time * 0.7 + i as f32).sin() * 10.0 + time * 7.0).rem_euclid(w);
                let y = (time * 20.0 * (0.5 + h2) + h2 * h).rem_euclid(h);
                c.rect(x, y, 1.0 + h1, 1.0 + h1, [255, 255, 255], 0.75);
            }
            _ => {}
        }
    }
}

// ======================= RENDER =======================

struct View {
    pos: P3,
    s: f32,
    c: f32,
}

impl View {
    fn cam(&self, p: P3) -> P3 {
        let (dx, dz) = (p[0] - self.pos[0], p[2] - self.pos[2]);
        [-dx * self.s + dz * self.c, p[1] - self.pos[1], dx * self.c + dz * self.s]
    }

    fn draw(&self, canvas: &mut Canvas, t: &Tri) {
        if !t.two_sided && dot(t.n, sub(self.pos, t.p[0])) <= 0.0 {
            return;
        }
        let v = [0, 1, 2].map(|i| {
            let c = self.cam(t.p[i]);
            CV { x: c[0], y: c[1], z: c[2], u: t.uv[i][0], v: t.uv[i][1], l: t.l[i] }
        });
        canvas.triangle(&v, &t.mat);
    }
}

pub struct Renderer {
    pub canvas: Canvas,
    scene: Option<Scene>,
    texture: Option<Texture2D>,
    image: Image,
    /// kanvas kedua untuk adegan di panel dapur / toko
    side: Canvas,
    side_texture: Option<Texture2D>,
    /// pemandangan di luar jendela pesawat (diatur oleh game tiap frame)
    pub space: SpaceView,
    /// tangan / senjata yang sedang dipegang dan animasi serangannya
    pub hand: HandState,
    /// keadaan dinamis perabot (tuas kokpit, penjaga toko)
    pub station_fx: models::StationFx,
    /// keadaan bagian luar pesawat pendarat (pintu, tangga, tombol, antena)
    pub ship_fx: ShipFx,
    pub tracks: Vec<[f32; 3]>,
}

impl Renderer {
    pub fn new() -> Renderer {
        Renderer {
            canvas: Canvas::new(16, 16),
            scene: None,
            texture: None,
            image: Image { bytes: Vec::new(), width: 0, height: 0 },
            side: Canvas::new(16, 16),
            side_texture: None,
            space: SpaceView::empty(),
            hand: HandState::idle(),
            station_fx: models::StationFx::default(),
            ship_fx: ShipFx::default(),
            tracks: Vec::new(),
        }
    }

    /// Gambar adegan 3D satu stasiun (kompor, meja lab, kios) di dalam kotak `r` pada layar.
    pub fn vignette(&mut self, station: char, r: Rect, time: f32) {
        let h = 210usize;
        let w = ((h as f32 * r.w / r.h.max(1.0)) as usize).clamp(64, 640) & !1;
        if self.side.w != w || self.side.h != h {
            self.side = Canvas::new(w, h);
            self.side_texture = None;
        }
        draw_vignette(&mut self.side, station, time);
        let c = &self.side;
        self.image.width = c.w as u16;
        self.image.height = c.h as u16;
        self.image.bytes.clear();
        self.image.bytes.extend_from_slice(&c.rgba);
        if self.side_texture.is_none() {
            let t = Texture2D::from_image(&self.image);
            t.set_filter(FilterMode::Nearest);
            self.side_texture = Some(t);
        }
        if let Some(t) = &self.side_texture {
            t.update(&self.image);
            draw_texture_ex(t, r.x, r.y, WHITE, DrawTextureParams { dest_size: Some(vec2(r.w, r.h)), ..Default::default() });
        }
    }

    fn resize(&mut self, height: usize) {
        let aspect = screen_width() / screen_height().max(1.0);
        let h = height.max(120);
        let w = ((h as f32 * aspect) as usize).clamp(160, 960) & !1;
        if self.canvas.w != w || self.canvas.h != h {
            self.canvas = Canvas::new(w, h);
            self.texture = None;
        }
    }

    fn present(&mut self) {
        let c = &self.canvas;
        self.image.width = c.w as u16;
        self.image.height = c.h as u16;
        self.image.bytes.clear();
        self.image.bytes.extend_from_slice(&c.rgba);
        if self.texture.is_none() {
            let t = Texture2D::from_image(&self.image);
            t.set_filter(FilterMode::Nearest);
            self.texture = Some(t);
        }
        if let Some(t) = &self.texture {
            t.update(&self.image);
            draw_texture_ex(t, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(screen_width(), screen_height())), ..Default::default() });
        }
    }

    /// Gambar dunia ke buffer resolusi rendah (tanpa menampilkannya).
    #[allow(clippy::too_many_arguments)]
    pub fn draw_world(&mut self, map: &Map, cam: &Camera, atm: &Atmosphere, sprites: &[SpriteDraw], torch: bool, range: f32, time: f32, hand: bool) {
        let outdoor = atm.theme != 0;
        let space = self.space;
        let hand_state = self.hand;
        let station_fx = self.station_fx;
        let ship_fx = self.ship_fx;
        let key = map_key(map, atm.theme);
        if self.scene.as_ref().map_or(true, |s| s.key != key) {
            self.scene = Some(build_scene(map, atm));
        }
        let scene = match &mut self.scene {
            Some(s) => s,
            None => return,
        };
        let c = &mut self.canvas;
        let max_dist = if outdoor { MAX_DIST } else { 30.0 };
        let density = if outdoor { atm.fog_density } else { atm.fog_density * 0.6 };
        c.begin(atm.fog, density, max_dist, torch, range);
        // pandangan vertikal: horizon digeser (shear) sesuai kemiringan kamera
        let shift = (cam.pitch * c.focal).clamp(-0.45 * c.h as f32, 0.45 * c.h as f32);
        c.horizon = c.h as f32 * 0.5 + shift;
        let lift = if outdoor { scene.ground(cam.pos.x, cam.pos.y) } else { 0.0 };
        let view = View { pos: [cam.pos.x, lift + EYE + cam.dy, cam.pos.y], s: cam.angle.sin(), c: cam.angle.cos() };
        if outdoor {
            draw_sky(c, atm, cam.angle, time);
        } else {
            for i in 0..c.w * c.h {
                c.rgba[i * 4..i * 4 + 4].copy_from_slice(&[6, 8, 12, 255]);
            }
        }

        // ---------- geometri statis ----------
        // dilebihkan agar bangunan besar tidak hilang di tepi layar
        let radius = CHUNK as f32 * 0.75 + 5.0;
        if outdoor {
            let reach = ((max_dist + radius) / CHUNK as f32) as i32 + 1;
            let (px, pz) = ((view.pos[0] / CHUNK as f32) as i32, (view.pos[2] / CHUNK as f32) as i32);
            let rows = ((map.h + CHUNK - 1) / CHUNK) as i32;
            if scene.chunks.len() > 500 {
                let cw = scene.cw as i32;
                scene.chunks.retain(|i, _| (*i as i32 % cw - px).abs() <= reach && (*i as i32 / cw - pz).abs() <= reach);
            }
            for gz in (pz - reach).max(0)..(pz + reach + 1).min(rows) {
                for gx in (px - reach).max(0)..(px + reach + 1).min(scene.cw as i32) {
                    let p = view.cam([(gx as f32 + 0.5) * CHUNK as f32, 0.0, (gz as f32 + 0.5) * CHUNK as f32]);
                    if p[2] < -radius || p[2] > max_dist + radius || p[0].abs() > p[2].max(0.0) * FOV_T + radius * 1.6 {
                        continue;
                    }
                    let i = gz as usize * scene.cw + gx as usize;
                    scene.ensure(i, map, atm);
                    for t in scene.chunks.get(&i).into_iter().flatten() {
                        view.draw(c, t);
                    }
                }
            }
        } else {
            for t in scene.chunks.values().flatten() {
                view.draw(c, t);
            }
        }

        // ---------- makhluk, barang, perabot ----------
        let amb = if outdoor { atm.ambient } else { atm.ambient * 1.4 };
        let mut b = Builder::new(amb.max(0.42) * 1.05, 0.7);
        for s in sprites {
            let rel = view.cam([s.pos.x, 0.0, s.pos.y]);
            if rel[2] < -1.5 || rel[2] > max_dist * 0.85 || rel[0].abs() > rel[2].max(0.0) * FOV_T + 2.5 {
                continue;
            }
            let gy = scene.ground(s.pos.x, s.pos.y) + map.elev_at(s.pos);
            let phase = s.pos.x * 1.7 + s.pos.y * 2.3;
            b.tris.clear();
            // bayangan bulat
            b.place([s.pos.x, gy + 0.015, s.pos.y], 0.0, s.size);
            let shadow = mat([14, 8, 8], T_FLAT);
            for k in 0..8 {
                let a0 = k as f32 / 8.0 * 2.0 * PI;
                let a1 = (k + 1) as f32 / 8.0 * 2.0 * PI;
                let p = [b.world([0.0, 0.0, 0.0]), b.world([a0.cos() * 0.42, 0.0, a0.sin() * 0.42]), b.world([a1.cos() * 0.42, 0.0, a1.sin() * 0.42])];
                b.tri_world(p, [[0.0; 2]; 3], shadow, None);
            }
            let bob = if s.shape == 4 || (s.shape >= 40 && crate::aliens::species::SPECIES[(s.shape - 40) as usize].shape == 4) { (time * 2.4 + phase).sin() * 0.07 } else { 0.0 };
            let pose = s.pose;
            let fall = s.fall.clamp(0.0, 1.0);
            // naik-turun tiap langkah; jasad terangkat sedikit agar tidak tenggelam
            let step_bob = pose.amt * (pose.walk * 2.0).sin().abs() * 0.04;
            b.place([s.pos.x, gy + s.lift + bob + step_bob + fall * 0.12 * s.size, s.pos.y], s.yaw, s.size * 1.3);
            // condong saat berlari/menerkam, terdorong mundur saat terkena pukul, oleng saat berjalan, roboh saat mati
            let sway = (time * 1.3 + phase).sin() * 0.025 * (1.0 - pose.amt);
            let waddle = pose.walk.sin() * 0.05 * pose.amt;
            let lean = pose.amt * 0.12 + pose.atk * 0.22 - pose.hurt * 0.3;
            let side = if (phase * 7.0).sin() > 0.0 { 1.0f32 } else { -1.0 };
            if fall > 0.0 {
                b.set_tilt(0.0, side * fall * 1.45);
            } else {
                b.set_tilt(lean, sway + waddle);
            }
            let blink = s.shape != 8 && fall <= 0.0 && (time * 0.55 + phase).sin() > 0.985;
            models::build_pose(s.shape, s.color, s.eye, time, phase, blink, &pose, &mut b);
            for t in &b.tris {
                view.draw(c, t);
            }
        }
        if outdoor {
            if let Some((lx, lz)) = lander_center(map) {
                let gy = scene.ground(lx, lz);
                lander_dynamic(&mut b, lx, lz, gy + ship_fx.alt, &ship_fx, time);
                for t in &b.tris {
                    view.draw(c, t);
                }
            }
        }
        if outdoor {
            // jejak roda di tanah
            b.tris.clear();
            b.reset();
            for t in &self.tracks {
                let (s, co) = t[2].sin_cos();
                for side in [-1.6f32, 1.6] {
                    let p = |a: f32, w: f32| {
                        let (x, z) = (t[0] + co * a - s * (side + w), t[1] + s * a + co * (side + w));
                        [x, scene.ground(x, z) + 0.025, z]
                    };
                    b.quad([p(-0.18, -0.15), p(0.18, -0.15), p(0.18, 0.15), p(-0.18, 0.15)], 1.0, 1.0, mat([40, 26, 22], T_GRATE));
                }
            }
            for t in &b.tris {
                view.draw(c, t);
            }
        }
        if !outdoor {
            for (ch, pos) in &map.stations {
                let (yaw, dx, dz) = wall_side(map, *pos);
                b.tris.clear();
                b.place([pos.x + dx * 0.3, 0.0, pos.y + dz * 0.3], yaw, 1.0);
                let mut sfx = station_fx;
                if *ch == 'K' {
                    // bola mata penjaga toko mengikuti kamera
                    let (ox, oz) = (pos.x + dx * 0.3, pos.y + dz * 0.3);
                    let (fxd, fzd) = (yaw.cos(), yaw.sin());
                    let (wx, wz) = (cam.pos.x - ox, cam.pos.y - oz);
                    let lx = -fzd * wx + fxd * wz;
                    let lz = fxd * wx + fzd * wz;
                    let dl = (lx * lx + lz * lz).sqrt().max(0.3);
                    sfx.shop_look = [lx / dl, -0.3];
                }
                models::build_station_fx(*ch, time, &sfx, &mut b);
                for t in &b.tris {
                    view.draw(c, t);
                }
            }
        }
        if !outdoor {
            draw_windows(c, cam, &space, time);
        }
        c.outline();
        draw_weather(c, atm.theme, time);
        if hand {
            // tangan digambar di ruang kamera: horizon kembali ke tengah
            c.horizon = c.h as f32 * 0.5;
            draw_hand(c, torch, time, &hand_state);
        }
        c.grade();
    }

    /// Gambar dunia lalu tampilkan memenuhi layar.
    #[allow(clippy::too_many_arguments)]
    pub fn render(&mut self, map: &Map, cam: &Camera, atm: &Atmosphere, sprites: &[SpriteDraw], torch: bool, range: f32, time: f32, height: usize, hand: bool) {
        self.resize(height);
        self.draw_world(map, cam, atm, sprites, torch, range, time, hand);
        self.present();
    }
}

fn draw_vignette(c: &mut Canvas, station: char, time: f32) {
    let shop = station == 'K';
    c.begin([16, 8, 8], 0.04, 20.0, false, 1.0);
    for p in c.rgba.chunks_mut(4) {
        p.copy_from_slice(&[16, 8, 8, 255]);
    }
    // bingkai agar perabot selebar kira-kira 1.8 unit selalu muat
    let dist = 2.1f32;
    c.focal = (c.w as f32 * dist / 1.85).min(c.h as f32 * dist / 1.75);
    c.horizon = c.h as f32 * 0.5;
    let mid = if shop { 0.9 } else { 0.85 };
    let view = View { pos: [0.0, mid, -dist], s: 1.0, c: 0.0 };
    let mut b = Builder::new(0.62, 0.5);
    let wall = if shop { mat([104, 52, 40], T_WOOD) } else if station == 'B' { mat([70, 92, 96], T_GRATE) } else { mat([96, 88, 76], T_GRATE) };
    b.quad([[-3.0, 0.0, 0.45], [3.0, 0.0, 0.45], [3.0, 3.0, 0.45], [-3.0, 3.0, 0.45]], 6.0, 3.0, wall);
    b.quad([[-3.0, 0.0, -1.6], [3.0, 0.0, -1.6], [3.0, 0.0, 0.45], [-3.0, 0.0, 0.45]], 6.0, 2.0, mat([80, 66, 58], T_METAL));
    for x in [-1.05f32, 1.05] {
        b.tube([x, 0.0, 0.3], [x, 2.6, 0.3], 0.06, 0.06, 6, mat([128, 84, 52], T_STRIPE), false);
        b.ell([x * 0.82, 1.45, 0.2], [0.06, 0.09, 0.06], glow([255, 190, 96]));
    }
    b.place([0.0, 0.0, 0.0], -PI / 2.0, 1.0);
    models::build_station(station, time, &mut b);
    for t in &b.tris {
        view.draw(c, t);
    }
    c.outline();
    c.grade();
}

/// Arah perabot: membelakangi dinding terdekat. Mengembalikan (yaw, geser x, geser z).
fn wall_side(map: &Map, p: V2) -> (f32, f32, f32) {
    let (x, z) = (p.x as i32, p.y as i32);
    for (dx, dz) in [(1, 0), (0, -1), (0, 1), (-1, 0)] {
        if map.solid(x + dx, z + dz) {
            let yaw = (-dz as f32).atan2(-dx as f32);
            return (yaw, dx as f32, dz as f32);
        }
    }
    (PI, 0.0, 0.0)
}

// ======================= JENDELA: PEMANDANGAN LUAR =======================

/// Isi piksel panel jendela (mark = 2) dengan pemandangan luar angkasa menurut arah pandang.
fn draw_windows(c: &mut Canvas, cam: &Camera, sv: &SpaceView, time: f32) {
    let (w, h) = (c.w, c.h);
    let cx = w as f32 * 0.5;
    let focal = c.focal;
    let hz = c.horizon;
    let mut az: Vec<f32> = Vec::with_capacity(w);
    for x in 0..w {
        az.push(cam.angle + ((x as f32 + 0.5 - cx) / focal).atan());
    }
    for y in 0..h {
        let e = (hz - (y as f32 + 0.5)) / focal;
        for x in 0..w {
            let i = y * w + x;
            if c.mark[i] != 2 {
                continue;
            }
            let col = space_pixel(az[x], e, sv, time);
            let o = i * 4;
            c.rgba[o] = col[0];
            c.rgba[o + 1] = col[1];
            c.rgba[o + 2] = col[2];
        }
    }
}

/// Warna satu arah pandang di luar pesawat: bintang, nebula, matahari, dan planet.
fn space_pixel(a: f32, e: f32, sv: &SpaceView, time: f32) -> [u8; 3] {
    let neb = vnoise(a * 2.2 + 11.0, e * 2.2 + 3.0) * 0.6 + vnoise(a * 5.0 + 2.0, e * 5.0 + 7.0) * 0.4;
    let mut r = 3.0 + neb * 16.0;
    let mut g = 4.0 + neb * 9.0;
    let mut bl = 12.0 + neb * 32.0;
    // bintang (1 piksel, berkelip)
    let ia = (a / 0.0032).floor() as i32;
    let ie = (e / 0.0032).floor() as i32;
    let hs = hash2(ia, ie);
    if hs > 0.9965 {
        let tw = 0.7 + 0.3 * (time * 3.0 + hs * 400.0).sin();
        let br = (150.0 + (hs - 0.9965) * 30000.0).min(255.0) * tw * (1.0 - sv.warp * 0.5);
        r += br;
        g += br;
        bl += br * 1.05;
    }
    // garis kecepatan saat pesawat melompat
    if sv.warp > 0.0 {
        let row = (e / 0.006).floor() as i32;
        let rr = hash2(row, 91);
        if rr > 0.7 {
            let speed = 0.5 + rr * 2.5;
            let ph = fr(a * 2.2 - time * speed * sv.warp + rr * 9.0);
            if ph < 0.12 {
                let k = (1.0 - ph / 0.12) * sv.warp;
                r += 170.0 * k;
                g += 200.0 * k;
                bl += 255.0 * k;
            }
        }
    }
    // matahari kecil di sisi utara
    let da = wrap_pi(a + 1.9);
    let de = e - 0.15;
    let sd = (da * da + de * de).sqrt();
    if sd < 0.05 {
        r = 255.0;
        g = 244.0;
        bl = 214.0;
    } else {
        let gl = (0.03 / (sd + 0.02)).powi(2) * 0.3;
        r += 255.0 * gl;
        g += 230.0 * gl;
        bl += 180.0 * gl;
    }
    // planet (di timur, terlihat dari kokpit)
    if sv.planet {
        let rad = sv.radius.max(0.02);
        let dx = wrap_pi(a + 0.18);
        let dy = e + 0.08;
        let d = (dx * dx + dy * dy).sqrt() / rad;
        let glow = [sv.glow[0] as f32, sv.glow[1] as f32, sv.glow[2] as f32];
        if d < 1.0 {
            let nx = dx / rad;
            let ny = dy / rad;
            let nz = (1.0 - d * d).max(0.0).sqrt();
            let lam = (nx * -0.55 + ny * 0.45 + nz * 0.70).clamp(0.0, 1.0);
            let patch = vnoise(nx * 3.2 + sv.theme as f32 * 9.0, ny * 3.2 + 4.0);
            let mut base = [sv.col[0] as f32, sv.col[1] as f32, sv.col[2] as f32];
            let mut tex = 0.65 + 0.7 * patch;
            if sv.theme >= 4 {
                // planet berpita (Titan, Neptunus, Uranus)
                let band = (ny * 9.0 + vnoise(nx * 2.0, ny * 2.0) * 2.5).sin() * 0.5 + 0.5;
                for k in 0..3 {
                    base[k] = base[k] * (0.55 + 0.6 * band) + glow[k] * 0.25 * (1.0 - band);
                }
                tex = 0.9 + 0.2 * patch;
            } else if sv.theme == 3 && patch > 0.72 {
                tex *= 0.6;
            }
            let lit = 0.10 + 0.95 * lam;
            let rim = (1.0 - nz).powi(2) * 0.6 * lam;
            r = base[0] * tex * lit + glow[0] * rim;
            g = base[1] * tex * lit + glow[1] * rim;
            bl = base[2] * tex * lit + glow[2] * rim;
        } else if d < 1.14 {
            let hh = (1.14 - d) / 0.14;
            let k = hh * hh * 0.55;
            r += glow[0] * k;
            g += glow[1] * k;
            bl += glow[2] * k;
        }
    }
    [r.clamp(0.0, 255.0) as u8, g.clamp(0.0, 255.0) as u8, bl.clamp(0.0, 255.0) as u8]
}

// ======================= TANGAN / SENJATA =======================

/// Putar titik lokal (pitch pada sumbu x, lalu roll pada sumbu z) dan geser ke posisi genggaman.
fn hand_place(p: P3, o: P3, pitch: f32, roll: f32) -> P3 {
    let (sp, cp) = pitch.sin_cos();
    let y1 = p[1] * cp + p[2] * sp;
    let z1 = -p[1] * sp + p[2] * cp;
    let (sr, cr) = roll.sin_cos();
    let x2 = p[0] * cr - y1 * sr;
    let y2 = p[0] * sr + y1 * cr;
    [o[0] + x2, o[1] + y2, o[2] + z1]
}

/// Tangan pemain di ruang kamera: senter atau senjata terpilih, lengkap dengan animasi menyerang.
fn draw_hand(c: &mut Canvas, torch: bool, time: f32, hs: &HandState) {
    c.clear_depth();
    let mut b = Builder::new(0.62, 0.55);
    let body = models::mat([188, 126, 38], T_METAL);
    let dark = models::mat([48, 50, 56], T_METAL);
    let steel = models::mat([156, 162, 170], T_METAL);
    let wood = models::mat([112, 78, 48], T_WOOD);
    let glove = models::mat([74, 66, 52], T_SKIN);
    let sleeve = models::mat([150, 96, 36], T_SKIN);
    let bob = (time * 1.7).sin() * 0.004;
    // kurva ayunan: aba-aba, tebasan cepat, lalu pemulihan
    let s = hs.swing.clamp(0.0, 1.0);
    let wnd = (s / 0.28).min(1.0);
    let strike = ((s - 0.28) / 0.22).clamp(0.0, 1.0);
    let rec = ((s - 0.5) / 0.5).clamp(0.0, 1.0);
    let hit = strike * (1.0 - rec);
    let raise = wnd * (1.0 - strike);
    let active = s > 0.0;
    let push = 0.17;

    match hs.held {
        Held::Torch => {
            // koordinat: x kanan, y atas, z depan
            let (x, y) = (0.30 + bob, -0.225 + bob);
            // senter terpasang di kepala (lampu kepala): tangan kanan kosong dan bebas
            let _ = (torch, body, dark);
            b.ell([x + 0.022, y - 0.05, 0.52], [0.064, 0.056, 0.07], glove);
            for k in 0..3 {
                b.ell([x - 0.02 + k as f32 * 0.03, y - 0.02, 0.6], [0.016, 0.02, 0.04], glove);
            }
            b.tube([x + 0.04, y - 0.11, 0.46], [x + 0.2, y - 0.25, 0.3], 0.055, 0.085, 7, sleeve, false);
            if active {
                // tinju tangan kiri: terlihat jelas saat memukul tanpa senjata
                let fx = -0.36 + 0.30 * hit - 0.05 * raise;
                let fy = -0.34 + 0.20 * hit - 0.03 * raise;
                let fz = 0.36 + 0.50 * hit - 0.08 * raise;
                b.ell([fx, fy, fz], [0.078, 0.07, 0.085], glove);
                for k in 0..3 {
                    b.ell([fx - 0.04 + k as f32 * 0.04, fy + 0.03, fz + 0.07], [0.022, 0.025, 0.025], glove);
                }
                b.tube([fx - 0.16, fy - 0.2, fz - 0.34], [fx, fy, fz], 0.075, 0.06, 7, sleeve, false);
                if hit > 0.6 {
                    // kilatan benturan
                    b.ell([fx + 0.02, fy + 0.04, fz + 0.14], [0.07, 0.07, 0.03], glow([255, 235, 170]));
                }
            }
        }
        Held::Blade | Held::Baton | Held::Hammer => {
            // genggaman, ujung senjata menghadap atas-depan
            let o = [0.30 - 0.50 * hit + 0.05 * raise + bob, -0.22 + 0.16 * raise - 0.10 * hit + bob, 0.50 + 0.22 * hit - 0.05 * raise];
            let pitch = -0.35 + 0.9 * raise - 1.5 * hit;
            let roll = -0.15 * raise + 0.8 * hit;
            let pt = |p: P3| hand_place(p, o, pitch, roll);
            match hs.held {
                Held::Blade => {
                    b.tube(pt([0.0, -0.09, 0.0]), pt([0.0, 0.06, 0.0]), 0.032, 0.032, 6, dark, true);
                    b.tube(pt([-0.075, 0.065, 0.0]), pt([0.075, 0.065, 0.0]), 0.02, 0.02, 4, steel, true);
                    b.tube(pt([0.0, 0.07, 0.0]), pt([0.0, 0.50, 0.0]), 0.034, 0.012, 4, glow([110, 230, 255]), false);
                    b.tube(pt([0.0, 0.07, 0.0]), pt([0.0, 0.46, 0.0]), 0.014, 0.006, 4, glow([230, 255, 255]), false);
                }
                Held::Baton => {
                    b.tube(pt([0.0, -0.10, 0.0]), pt([0.0, 0.12, 0.0]), 0.036, 0.036, 6, dark, true);
                    b.tube(pt([0.0, 0.12, 0.0]), pt([0.0, 0.46, 0.0]), 0.03, 0.028, 6, steel, true);
                    b.tube(pt([0.0, 0.46, 0.0]), pt([0.0, 0.53, 0.0]), 0.038, 0.034, 6, glow([255, 226, 90]), true);
                    b.ell(pt([0.0, 0.55, 0.0]), [0.05, 0.05, 0.05], glow([255, 244, 170]));
                }
                _ => {
                    b.tube(pt([0.0, -0.14, 0.0]), pt([0.0, 0.52, 0.0]), 0.034, 0.03, 6, wood, true);
                    b.tube(pt([-0.15, 0.52, 0.0]), pt([0.15, 0.52, 0.0]), 0.08, 0.08, 6, steel, true);
                    b.ell(pt([-0.17, 0.52, 0.0]), [0.04, 0.07, 0.07], glow([255, 150, 50]));
                    b.ell(pt([0.17, 0.52, 0.0]), [0.04, 0.07, 0.07], glow([255, 150, 50]));
                }
            }
            b.ell(pt([0.0, 0.0, 0.0]), [0.062, 0.058, 0.062], glove);
            b.tube([o[0] + 0.14, o[1] - 0.14, o[2] - 0.22], [o[0] + 0.01, o[1] - 0.04, o[2] - 0.03], 0.085, 0.055, 7, sleeve, false);
            if hit > 0.55 {
                let tip = pt([0.0, 0.6, 0.0]);
                b.ell([tip[0], tip[1], tip[2] + 0.08], [0.09, 0.09, 0.04], glow([255, 240, 190]));
            }
        }
        Held::Pistol | Held::Rifle | Held::Cannon => {
            // senjata menunjuk lurus ke depan; menyentak ke belakang saat menembak
            let kick = if s > 0.0 && s < 0.4 { (s / 0.4 * std::f32::consts::PI).sin() } else { 0.0 };
            let o = [0.27 + bob, -0.235 + bob + 0.02 * kick, 0.50 - 0.09 * kick];
            let pitch = 0.16 * kick;
            let pt = |p: P3| hand_place(p, o, pitch, 0.0);
            let muzzle_z: f32;
            match hs.held {
                Held::Pistol => {
                    b.tube(pt([0.0, 0.0, -0.03]), pt([0.0, 0.0, 0.30]), 0.042, 0.036, 4, dark, true);
                    b.tube(pt([0.0, 0.0, 0.0]), pt([0.0, -0.14, -0.03]), 0.034, 0.03, 4, dark, true);
                    b.tube(pt([0.0, 0.046, 0.06]), pt([0.0, 0.046, 0.22]), 0.012, 0.012, 4, glow([90, 255, 200]), false);
                    b.ell(pt([0.0, 0.0, 0.31]), [0.03, 0.03, 0.02], glow([90, 255, 200]));
                    muzzle_z = 0.34;
                }
                Held::Rifle => {
                    b.tube(pt([0.0, 0.0, -0.18]), pt([0.0, 0.0, 0.58]), 0.048, 0.04, 4, steel, true);
                    b.tube(pt([0.0, -0.02, -0.18]), pt([0.0, -0.06, -0.40]), 0.036, 0.04, 4, dark, true);
                    b.tube(pt([0.0, 0.0, 0.02]), pt([0.0, -0.15, -0.02]), 0.034, 0.03, 4, dark, true);
                    b.tube(pt([0.0, -0.03, 0.2]), pt([0.0, -0.13, 0.18]), 0.03, 0.03, 4, glow([90, 200, 255]), true);
                    for z in [0.25f32, 0.38, 0.5] {
                        b.tube(pt([0.0, 0.0, z]), pt([0.0, 0.0, z + 0.025]), 0.058, 0.058, 6, glow([90, 255, 200]), true);
                    }
                    muzzle_z = 0.62;
                }
                _ => {
                    for sx in [-0.04f32, 0.04] {
                        b.tube(pt([sx, 0.0, -0.05]), pt([sx, 0.0, 0.50]), 0.062, 0.056, 6, dark, true);
                        b.tube(pt([sx, 0.0, 0.46]), pt([sx, 0.0, 0.52]), 0.07, 0.07, 6, steel, true);
                    }
                    b.tube(pt([0.0, -0.01, 0.12]), pt([0.0, -0.01, 0.2]), 0.1, 0.1, 6, steel, true);
                    b.tube(pt([0.0, 0.0, 0.0]), pt([0.0, -0.15, -0.03]), 0.036, 0.032, 4, dark, true);
                    b.tube(pt([0.0, 0.06, 0.1]), pt([0.0, 0.06, 0.4]), 0.014, 0.014, 4, glow([255, 150, 60]), false);
                    muzzle_z = 0.56;
                }
            }
            b.ell(pt([0.0, -0.02, 0.0]), [0.06, 0.06, 0.06], glove);
            b.tube([o[0] + 0.15, o[1] - 0.14, o[2] - 0.22], [o[0] + 0.01, o[1] - 0.06, o[2] - 0.04], 0.085, 0.055, 7, sleeve, false);
            if hs.flash > 0.0 {
                let m = pt([0.0, 0.0, muzzle_z]);
                let f = hs.flash.clamp(0.0, 1.0);
                b.ell([m[0], m[1], m[2] + 0.05], [0.05 + 0.07 * f, 0.05 + 0.07 * f, 0.05], glow([255, 244, 170]));
                b.ell([m[0], m[1], m[2] + 0.03], [0.1 + 0.08 * f, 0.1 + 0.08 * f, 0.03], glow([255, 170, 60]));
            }
        }
    }
    for t in &b.tris {
        let v = [0, 1, 2].map(|i| CV { x: t.p[i][0], y: t.p[i][1], z: t.p[i][2] + push, u: t.uv[i][0], v: t.uv[i][1], l: t.l[i] });
        c.triangle(&v, &t.mat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planets::{ship, ship_map, ALL_PLANETS};

    #[test]
    fn every_map_builds_and_renders() {
        let mut maps: Vec<(Map, Atmosphere)> = ALL_PLANETS.iter().map(|p| (p.map(), p.def().atm)).collect();
        maps.push((ship_map(), ship::atmosphere()));
        for (map, atm) in maps {
            let mut r = Renderer::new();
            r.canvas = Canvas::new(160, 90);
            let cam = Camera { pos: map.spawn, angle: 0.3, pitch: 0.1, dy: 0.0 };
            r.draw_world(&map, &cam, &atm, &[], true, 8.0, 1.0, true);
            assert!(r.canvas.depth.iter().any(|d| *d > 0.0));
        }
    }

    #[test]
    fn hash_in_range() {
        for i in -50..50 {
            let h = hash2(i, i * 3);
            assert!((0.0..=1.0).contains(&h));
        }
    }
}
