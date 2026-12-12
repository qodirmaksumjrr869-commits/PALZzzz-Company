//! Renderer PALZzzyy Company v4: dunia raycasting halus (gradasi mesh, bukan blok pixel) dengan
//! planet luar ruangan, serta alien/monster/benda 3D (bagian elipsoid & kotak berbayang, dianimasikan,
//! diproyeksikan dengan oklusi dinding). Semua prosedural: tidak butuh file model/tekstur.
use super::camera::{Camera, FOV_T};
use super::lighting::{brightness, fog_factor, rgb, shade, Atmosphere};
use super::raycasting::cast;
use crate::common::V2;
use crate::planets::Map;
use macroquad::prelude::*;
use std::f32::consts::PI;

/// Sprite (monster / benda) yang dirender sebagai model 3D.
#[derive(Clone, Copy)]
pub struct SpriteDraw {
    pub pos: V2,
    pub shape: u8,
    pub color: [u8; 3],
    pub eye: [u8; 3],
    pub size: f32,
    pub lift: f32,
}

fn tint(c: [u8; 3], m: f32) -> [u8; 3] {
    [
        (c[0] as f32 * m).clamp(0.0, 255.0) as u8,
        (c[1] as f32 * m).clamp(0.0, 255.0) as u8,
        (c[2] as f32 * m).clamp(0.0, 255.0) as u8,
    ]
}

fn fr(x: f32) -> f32 {
    x - x.floor()
}

fn hash2(x: i32, y: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393).wrapping_add((y as u32).wrapping_mul(668_265_263));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

/// Tekstur dinding prosedural. Mengembalikan (pengali cahaya, bendera): 0 biasa, 1 lampu cyan, 2 garis bahaya oranye.
fn wall_tex(kind: usize, u: f32, v: f32, seed: i32) -> (f32, u8) {
    match kind {
        0 => {
            // panel logam berpaku keling + lampu status
            let pu = fr(u * 2.0);
            let pv = fr(v * 2.0);
            if pu < 0.05 || pu > 0.95 || pv < 0.04 || pv > 0.96 {
                return (0.5, 0);
            }
            let ru = pu.min(1.0 - pu);
            let rv = pv.min(1.0 - pv);
            if ru > 0.08 && ru < 0.14 && rv > 0.07 && rv < 0.13 {
                return (1.35, 0);
            }
            let pid = (u * 2.0).floor() as i32;
            if v < 0.5 && pv > 0.40 && pv < 0.47 && pu > 0.25 && pu < 0.75 && hash2(seed, pid) > 0.72 {
                return (1.0, 1);
            }
            let g = hash2((u * 16.0) as i32 + seed, (v * 16.0) as i32);
            if g < 0.12 {
                (0.78, 0)
            } else {
                (0.95 + 0.1 * g, 0)
            }
        }
        1 => {
            // panel dengan garis bahaya di bagian bawah
            if v > 0.80 {
                let s = fr((u + v) * 10.0);
                if s < 0.5 {
                    return (1.0, 2);
                }
                return (0.4, 0);
            }
            if fr(u * 4.0) < 0.05 {
                return (0.55, 0);
            }
            (0.9 + 0.15 * hash2((u * 8.0) as i32, (v * 8.0) as i32 + seed), 0)
        }
        2 => {
            // pipa horizontal bersilinder
            let pv = fr(v * 3.0);
            if pv < 0.05 {
                return (0.4, 0);
            }
            if fr(u * 4.0) < 0.04 {
                return (0.5, 0);
            }
            (0.55 + 0.65 * (pv * PI).sin(), 0)
        }
        _ => {
            // karat dan kotoran
            let a = hash2((u * 12.0) as i32 + seed, (v * 10.0) as i32);
            let mut m = 0.7 + 0.45 * a;
            if hash2((u * 12.0) as i32, 99) > 0.75 && v > 0.3 {
                m *= 0.75;
            }
            (m, 0)
        }
    }
}

// ======================= PLANET LUAR RUANGAN =======================

fn mixc(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

fn vnoise(x: f32, y: f32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let fx = x - xi;
    let fy = y - yi;
    let sx = fx * fx * (3.0 - 2.0 * fx);
    let sy = fy * fy * (3.0 - 2.0 * fy);
    let (ix, iy) = (xi as i32, yi as i32);
    let a = hash2(ix, iy);
    let b = hash2(ix + 1, iy);
    let c = hash2(ix, iy + 1);
    let d = hash2(ix + 1, iy + 1);
    a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy
}

fn wrap_pi(a: f32) -> f32 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

/// Posisi x layar untuk objek langit pada azimut `a` (None bila jauh di luar pandangan).
fn az_x(a: f32, cam_angle: f32, sw: f32) -> Option<f32> {
    let d = wrap_pi(a - cam_angle);
    if d.abs() > 1.3 {
        None
    } else {
        Some(sw * 0.5 * (1.0 + d.tan() / FOV_T))
    }
}

fn glow(x: f32, y: f32, r: f32, c: [u8; 3], a: f32) {
    for k in 0..4 {
        let rr = r * (1.0 + 1.6 * (3 - k) as f32);
        draw_circle(x, y, rr, Color::from_rgba(c[0], c[1], c[2], (a * 255.0 / (1.0 + k as f32 * 0.6)) as u8));
    }
}

/// Tekstur formasi batuan / es per planet. (pengali, bendera) bendera: 1 cyan, 3 lava, 4 kristal.
fn outdoor_tex(theme: u8, u: f32, v: f32, seed: i32) -> (f32, u8) {
    let sd = seed as f32 * 0.37;
    match theme {
        1 => {
            // Mars: lapisan sedimen
            let band = vnoise(v * 14.0, sd);
            let mut m = 0.7 + 0.6 * band;
            if hash2((u * 10.0) as i32, seed) > 0.8 {
                m *= 0.85;
            }
            (m, 0)
        }
        2 => {
            // Venus: kolom basalt dengan retakan lava
            let cu = fr(u * 5.0);
            if cu < 0.06 || cu > 0.94 {
                return (0.5, 0);
            }
            if v > 0.5 && (vnoise(u * 6.0 + sd, v * 3.0) - 0.5).abs() < 0.03 {
                return (1.0, 3);
            }
            (0.65 + 0.3 * vnoise(u * 9.0 + sd, v * 6.0), 0)
        }
        3 => {
            // Mercury: batu abu bergerigi dengan tonjolan
            if fr(v * 5.0) < 0.05 {
                return (0.55, 0);
            }
            (0.7 + 0.5 * vnoise(u * 10.0 + sd, v * 8.0), 0)
        }
        4 => {
            // Titan: kerak organik berembun beku
            if v < 0.15 {
                return (1.3, 0);
            }
            (0.6 + 0.7 * vnoise(u * 6.0 + sd, v * 5.0), 0)
        }
        5 => {
            // Neptune: es biru dengan titik bioluminesen
            if hash2((u * 20.0) as i32 + seed, (v * 20.0) as i32) > 0.985 {
                return (1.0, 1);
            }
            (0.7 + 0.5 * (0.5 + 0.5 * (u * 40.0 + v * 6.0 + sd).sin()), 0)
        }
        _ => {
            // Uranus: kristal berfaset
            let f = fr(u * 4.0 + v * 2.0);
            let g = fr(u * 4.0 - v * 2.0);
            if f < 0.04 || g < 0.04 {
                return (0.45, 0);
            }
            if hash2((u * 24.0) as i32 + seed, (v * 24.0) as i32) > 0.97 {
                return (1.0, 4);
            }
            if (f < 0.5) != (g < 0.5) {
                (1.3, 0)
            } else {
                (0.7, 0)
            }
        }
    }
}

/// Permukaan tanah per planet. (pengali, bendera) bendera: 1 lava, 2 kolam metana, 3 kilau es, 4 bioluminesen.
fn ground(theme: u8, wx: f32, wy: f32, time: f32) -> (f32, u8) {
    let (ix, iy) = ((wx * 5.0).floor() as i32, (wy * 5.0).floor() as i32);
    match theme {
        1 => {
            let n = vnoise(wx * 2.0, wy * 2.0) * 0.6 + vnoise(wx * 7.0, wy * 7.0) * 0.4;
            let mut m = (0.65 + 0.7 * n) * (0.92 + 0.08 * (wx * 4.0 + (wy * 0.7).sin() * 2.0).sin());
            if hash2(ix, iy) > 0.965 {
                m *= 0.5;
            }
            (m, 0)
        }
        2 => {
            let c = vnoise(wx * 1.3, wy * 1.3);
            if (c - 0.5).abs() < 0.025 {
                return (1.0, 1);
            }
            let n = vnoise(wx * 3.0, wy * 3.0);
            let mut m = 0.5 + 0.6 * n;
            if (c - 0.5).abs() < 0.07 {
                m *= 1.25;
            }
            (m, 0)
        }
        3 => {
            let mut m = 0.45 + 0.9 * vnoise(wx * 3.0, wy * 3.0);
            let cx = (wx / 2.5).floor();
            let cy = (wy / 2.5).floor();
            if hash2(cx as i32, cy as i32) > 0.6 {
                let dx = wx - (cx + 0.5) * 2.5;
                let dy = wy - (cy + 0.5) * 2.5;
                let d = (dx * dx + dy * dy).sqrt() / 0.9;
                if d < 1.0 {
                    m *= if d > 0.8 { 1.3 } else { 0.6 };
                }
            }
            (m, 0)
        }
        4 => {
            if vnoise(wx * 0.8, wy * 0.8) > 0.62 {
                return (1.0, 2);
            }
            (0.7 + 0.5 * vnoise(wx * 4.0, wy * 4.0), 0)
        }
        5 => {
            let mut m = 0.7 + 0.4 * vnoise(wx * 1.5, wy * 1.5);
            if (vnoise(wx * 2.2, wy * 2.2) - 0.5).abs() < 0.02 {
                m *= 0.4;
            }
            m *= 1.0 + 0.15 * (wx * 3.0 + wy * 2.0 + time * 0.5).sin();
            if hash2(ix, iy) > 0.985 {
                return (1.0, 4);
            }
            (m, 0)
        }
        _ => {
            let mut m = 0.85 + 0.3 * vnoise(wx * 2.0, wy * 2.0);
            if (vnoise(wx * 5.0, wy * 0.8) - 0.5).abs() < 0.02 {
                m *= 0.7;
            }
            if hash2((wx * 6.0).floor() as i32, (wy * 6.0).floor() as i32) > 0.985 {
                return (1.0, 3);
            }
            (m, 0)
        }
    }
}

fn mountain_h(theme: u8, a: f32, layer: f32) -> f32 {
    let s = (a * 2.3 + layer).sin() * 0.5 + (a * 5.1 + layer * 2.0).sin() * 0.3 + (a * 11.7 + layer * 3.0).sin() * 0.2;
    let smooth = s * 0.5 + 0.5;
    match theme {
        2 => {
            // gunung berapi kerucut
            let t = 1.0 - (fr(a * 0.9 + layer * 0.3) * 2.0 - 1.0).abs();
            t * t * 0.9 + smooth * 0.15
        }
        3 => hash2((a * 14.0) as i32, layer as i32 + 3) * 0.6 + smooth * 0.4,
        5 => smooth * 0.8,
        6 => {
            let t = 1.0 - (fr(a * 1.4 + layer) * 2.0 - 1.0).abs();
            t * t * t * 0.95 + smooth * 0.1
        }
        _ => smooth,
    }
}

fn draw_sky(atm: &Atmosphere, cam: &Camera, sw: f32, sh: f32, horizon: f32, time: f32, lowfx: bool) {
    let theme = atm.theme;
    let hz = tint(atm.fog, 0.62);
    // gradasi langit
    let bands = 22;
    let bh = horizon / bands as f32;
    for i in 0..bands {
        let k0 = i as f32 / bands as f32;
        let k1 = (i as f32 + 1.0) / bands as f32;
        let c0 = rgb(mixc(hz, atm.ceiling, k0.powf(0.6)));
        let c1 = rgb(mixc(hz, atm.ceiling, k1.powf(0.6)));
        quad_v(0.0, horizon - (i as f32 + 1.0) * bh, sw, bh + 0.5, c1, c0);
    }
    // bintang (langit hampir tanpa atmosfer / malam)
    if theme == 3 || theme == 5 || theme == 6 {
        let cnt = if lowfx { 25 } else { 70 };
        for i in 0..cnt {
            let a = hash2(i, 17) * 2.0 * PI;
            let y = hash2(i, 19) * horizon * 0.85;
            if let Some(x) = az_x(a, cam.angle, sw) {
                let tw = 0.5 + 0.5 * (time * 2.0 + i as f32).sin();
                let base_al: f32 = if theme == 3 { 0.9 } else { 0.5 };
                let al = base_al * (0.5 + 0.5 * tw);
                draw_circle(x, y, 0.9, Color::new(1.0, 1.0, 1.0, al));
            }
        }
    }
    // benda langit
    match theme {
        1 => {
            if let Some(x) = az_x(0.9, cam.angle, sw) {
                let y = horizon * 0.55;
                glow(x, y, sh * 0.02, [255, 170, 110], 0.10);
                draw_circle(x, y, sh * 0.025, Color::from_rgba(255, 232, 205, 255));
            }
        }
        2 => {
            if let Some(x) = az_x(0.4, cam.angle, sw) {
                let y = horizon * 0.6;
                glow(x, y, sh * 0.05, [255, 190, 80], 0.10);
                draw_circle(x, y, sh * 0.06, Color::from_rgba(255, 205, 100, 200));
            }
        }
        3 => {
            if let Some(x) = az_x(1.2, cam.angle, sw) {
                let y = horizon * 0.5;
                glow(x, y, sh * 0.09, [255, 240, 210], 0.09);
                draw_circle(x, y, sh * 0.10, Color::from_rgba(255, 252, 240, 255));
            }
        }
        4 => {
            // Saturnus dengan cincin
            if let Some(x) = az_x(2.0, cam.angle, sw) {
                let y = horizon * 0.45;
                let r = sh * 0.14;
                draw_circle(x, y, r, Color::from_rgba(215, 175, 95, 255));
                for b in 0..5 {
                    let by = y - r * 0.7 + b as f32 * r * 0.32;
                    let half = (r * r - (by - y) * (by - y)).max(0.0).sqrt();
                    draw_rectangle(x - half, by, half * 2.0, r * 0.07, Color::from_rgba(170, 130, 70, 150));
                }
                let tilt = 0.28f32;
                for (rm, th) in [(1.7f32, 3.0f32), (2.2, 2.0)] {
                    let mut prev: Option<(f32, f32)> = None;
                    for s in 0..=40 {
                        let ang = s as f32 / 40.0 * 2.0 * PI;
                        let ex = ang.cos() * r * rm;
                        let ey = ang.sin() * r * rm * 0.22;
                        let px = x + ex * tilt.cos() - ey * tilt.sin();
                        let py = y + ex * tilt.sin() + ey * tilt.cos();
                        if let Some((qx, qy)) = prev {
                            draw_line(qx, qy, px, py, th, Color::from_rgba(225, 195, 130, 200));
                        }
                        prev = Some((px, py));
                    }
                }
            }
        }
        5 => {
            // Triton + lapisan awan badai
            if let Some(x) = az_x(1.5, cam.angle, sw) {
                draw_circle(x, horizon * 0.35, sh * 0.035, Color::from_rgba(240, 215, 225, 255));
            }
            for i in 0..5 {
                let off = (time * (6.0 + i as f32 * 3.0) + hash2(i, 5) * sw).rem_euclid(sw * 1.4) - sw * 0.2;
                let y = horizon * (0.15 + 0.14 * i as f32);
                draw_rectangle(off - sw * 0.3, y, sw * 0.7, sh * 0.04, Color::new(0.02, 0.05, 0.2, 0.30));
            }
        }
        _ => {
            // Uranus: matahari kecil pucat + aurora
            if let Some(x) = az_x(0.6, cam.angle, sw) {
                glow(x, horizon * 0.5, sh * 0.015, [220, 250, 255], 0.08);
                draw_circle(x, horizon * 0.5, sh * 0.02, Color::from_rgba(235, 252, 255, 255));
            }
            let strips = if lowfx { 24 } else { 48 };
            let w = sw / strips as f32;
            for i in 0..strips {
                let yt = horizon * 0.15 + (time * 0.4 + i as f32 * 0.25).sin() * horizon * 0.06;
                draw_rectangle(i as f32 * w, yt, w + 1.0, horizon * 0.35, Color::new(0.35, 1.0, 0.8, 0.07));
                draw_rectangle(i as f32 * w, yt + horizon * 0.1, w + 1.0, horizon * 0.2, Color::new(0.3, 0.8, 1.0, 0.07));
            }
        }
    }
    // pegunungan jauh dan dekat (siluet halus bergradasi)
    let samples = ((sw / 5.0) as usize).clamp(60, 240);
    let mcol = tint(atm.floor, 0.55);
    for layer in 0..2 {
        let lf = layer as f32 * 4.0 + 1.0;
        let scale = if layer == 0 { 0.22 } else { 0.15 };
        let base = mixc(hz, mcol, if layer == 0 { 0.35 } else { 0.7 });
        let mut verts: Vec<Vertex> = Vec::with_capacity(samples * 2 + 2);
        let mut idx: Vec<u16> = Vec::with_capacity(samples * 6);
        for s in 0..=samples {
            let px = sw * s as f32 / samples as f32;
            let d = ((px / sw * 2.0 - 1.0) * FOV_T).atan();
            let hf = mountain_h(theme, cam.angle + d, lf);
            let h = hf * sh * scale;
            let mut top = base;
            if theme == 2 && layer == 1 {
                top = mixc(base, [255, 110, 20], ((hf - 0.75) * 4.0).clamp(0.0, 1.0));
            }
            verts.push(Vertex::new(px, horizon - h, 0.0, 0.0, 0.0, rgb(top)));
            verts.push(Vertex::new(px, horizon + 1.0, 0.0, 0.0, 0.0, rgb(base)));
            if s > 0 {
                let i = (s * 2) as u16;
                idx.extend_from_slice(&[i - 2, i - 1, i, i - 1, i + 1, i]);
            }
        }
        draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
    }
    // siluet fasilitas terbengkalai: menara komunikasi, tangki, antena parabola
    let scol = rgb(mixc(hz, tint(atm.floor, 0.3), 0.75));
    for i in 0..6 {
        let a = hash2(i, theme as i32 * 11 + 1) * 2.0 * PI;
        if let Some(x) = az_x(a, cam.angle, sw) {
            let kind = i % 3;
            let unit = sh * 0.2;
            match kind {
                0 => {
                    let h = unit * (0.7 + hash2(i, 9) * 0.5);
                    draw_rectangle(x - sh * 0.003, horizon - h, sh * 0.006, h, scol);
                    let mut yy = horizon - h * 0.9;
                    while yy < horizon - 2.0 {
                        draw_rectangle(x - sh * 0.01, yy, sh * 0.02, 1.5, scol);
                        yy += sh * 0.025;
                    }
                    if (time * 2.0 + i as f32).sin() > 0.4 {
                        draw_circle(x, horizon - h, 2.5, Color::from_rgba(255, 50, 40, 255));
                    }
                }
                1 => {
                    let w = sh * 0.05;
                    draw_rectangle(x - w * 0.5, horizon - w * 1.6, w, w, scol);
                    draw_circle(x, horizon - w * 1.6, w * 0.5, scol);
                    draw_rectangle(x - w * 0.4, horizon - w * 0.6, sh * 0.006, w * 0.6, scol);
                    draw_rectangle(x + w * 0.4, horizon - w * 0.6, sh * 0.006, w * 0.6, scol);
                }
                _ => {
                    let h = unit * 0.35;
                    draw_rectangle(x - sh * 0.003, horizon - h, sh * 0.006, h, scol);
                    draw_circle(x, horizon - h, sh * 0.025, scol);
                    draw_circle(x + sh * 0.006, horizon - h, sh * 0.02, rgb(mixc(hz, atm.ceiling, 0.2)));
                }
            }
        }
    }
}

fn lightning(time: f32) -> f32 {
    let t = time * 0.5;
    let k = t.floor() as i32;
    if hash2(k, 77) > 0.7 {
        let f = fr(t);
        if f < 0.08 {
            return 0.35 * (1.0 - f / 0.08);
        }
    }
    0.0
}

fn draw_weather(theme: u8, sw: f32, sh: f32, time: f32, lowfx: bool) {
    let cnt: i32 = if lowfx { 14 } else { 40 };
    match theme {
        1 => {
            for i in 0..cnt {
                let h = hash2(i, 31);
                let h2 = hash2(i, 32);
                let x = (h * sw + time * sw * (0.4 + 0.5 * h2)).rem_euclid(sw * 1.2) - sw * 0.1;
                draw_rectangle(x, h2 * sh, 30.0 + 40.0 * h, 1.5, Color::new(0.9, 0.6, 0.4, 0.18));
            }
        }
        2 => {
            for i in 0..cnt {
                let h = hash2(i, 41);
                let h2 = hash2(i, 42);
                let x = h * sw + (time + i as f32).sin() * 12.0;
                let y = sh - (time * 40.0 * (0.5 + h2) + h * sh).rem_euclid(sh);
                draw_circle(x, y, 1.6, Color::new(1.0, 0.55, 0.1, 0.6));
            }
        }
        4 => {
            for i in 0..6 {
                let x = (hash2(i, 51) * sw + time * 8.0).rem_euclid(sw * 1.4) - sw * 0.2;
                draw_circle(x, sh * (0.3 + 0.1 * i as f32), sh * 0.3, Color::new(0.85, 0.55, 0.2, 0.025));
            }
        }
        5 => {
            for i in 0..cnt {
                let h = hash2(i, 61);
                let h2 = hash2(i, 62);
                let y = (time * 600.0 * (0.7 + h2) + h * sh).rem_euclid(sh);
                let x = (h * sw + time * 100.0).rem_euclid(sw);
                draw_line(x, y, x - 6.0, y + 16.0, 1.0, Color::new(0.6, 0.75, 1.0, 0.35));
            }
            let l = lightning(time);
            if l > 0.0 {
                draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.8, 0.9, 1.0, l));
            }
        }
        6 => {
            for i in 0..cnt {
                let h = hash2(i, 71);
                let h2 = hash2(i, 72);
                let x = (h * sw + (time * 0.7 + i as f32).sin() * 20.0 + time * 15.0).rem_euclid(sw);
                let y = (time * 40.0 * (0.5 + h2) + h * sh).rem_euclid(sh);
                draw_circle(x, y, 1.5 + h2, Color::new(1.0, 1.0, 1.0, 0.7));
            }
        }
        _ => {}
    }
}


// ======================= UTIL MESH HALUS =======================

fn lerpc(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

fn quad_v(x: f32, y: f32, w: f32, h: f32, ct: Color, cb: Color) {
    let m = Mesh {
        vertices: vec![
            Vertex::new(x, y, 0.0, 0.0, 0.0, ct),
            Vertex::new(x + w, y, 0.0, 0.0, 0.0, ct),
            Vertex::new(x + w, y + h, 0.0, 0.0, 0.0, cb),
            Vertex::new(x, y + h, 0.0, 0.0, 0.0, cb),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    draw_mesh(&m);
}

/// Quad dengan gradasi horizontal 3 warna (kiri-tengah-kanan), dipakai untuk silinder.
fn quad_h3(x: f32, y: f32, w: f32, h: f32, cl: Color, cm: Color, cr: Color) {
    let m = Mesh {
        vertices: vec![
            Vertex::new(x, y, 0.0, 0.0, 0.0, cl),
            Vertex::new(x + w * 0.5, y, 0.0, 0.0, 0.0, cm),
            Vertex::new(x + w, y, 0.0, 0.0, 0.0, cr),
            Vertex::new(x, y + h, 0.0, 0.0, 0.0, cl),
            Vertex::new(x + w * 0.5, y + h, 0.0, 0.0, 0.0, cm),
            Vertex::new(x + w, y + h, 0.0, 0.0, 0.0, cr),
        ],
        indices: vec![0, 1, 3, 1, 4, 3, 1, 2, 4, 2, 5, 4],
        texture: None,
    };
    draw_mesh(&m);
}

/// Gambar grid warna halus: `ys` = batas baris (y layar), `f(x, y, kolom)` = warna di titik grid.
fn draw_grid<F: FnMut(f32, f32, usize) -> Color>(cols: usize, sw: f32, ys: &[f32], mut f: F) {
    let fcw = sw / cols as f32;
    let nv = cols + 1;
    let mut prev: Vec<Vertex> = Vec::new();
    for (j, &y) in ys.iter().enumerate() {
        let mut row: Vec<Vertex> = Vec::with_capacity(nv);
        for i in 0..nv {
            let x = i as f32 * fcw;
            row.push(Vertex::new(x, y, 0.0, 0.0, 0.0, f(x, y, i)));
        }
        if j > 0 {
            let mut verts = prev.clone();
            verts.extend_from_slice(&row);
            let mut idx: Vec<u16> = Vec::with_capacity(cols * 6);
            for i in 0..cols {
                let a = i as u16;
                let b = a + 1;
                let c = a + nv as u16;
                let d = c + 1;
                idx.extend_from_slice(&[a, b, c, b, d, c]);
            }
            draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
        }
        prev = row;
    }
}

fn draw_wall_mesh(verts: &[Vertex]) {
    let nb = verts.len() / 2;
    if nb < 2 {
        return;
    }
    let mut idx: Vec<u16> = Vec::with_capacity((nb - 1) * 6);
    for r in 0..nb - 1 {
        let i = (r * 2) as u16;
        idx.extend_from_slice(&[i, i + 1, i + 2, i + 1, i + 3, i + 2]);
    }
    draw_mesh(&Mesh { vertices: verts.to_vec(), indices: idx, texture: None });
}

// ======================= MODEL 3D PROSEDURAL =======================

#[derive(Clone, Copy, PartialEq)]
enum PK {
    E, // elipsoid
    B, // kotak
}

#[derive(Clone, Copy)]
struct Part {
    k: PK,
    c: [f32; 3],
    r: [f32; 3],
    col: u8,
}

// kode warna: 0 utama, 1 gelap, 2 terang, 3 mata (menyala), 4 bioluminesen, 5 putih, 6 logam, 7 layar cyan, 8 oranye
fn ell(o: &mut Vec<Part>, c: [f32; 3], r: [f32; 3], col: u8) {
    o.push(Part { k: PK::E, c, r, col });
}
fn bx(o: &mut Vec<Part>, c: [f32; 3], r: [f32; 3], col: u8) {
    o.push(Part { k: PK::B, c, r, col });
}
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}
/// Anggota badan: rangkaian bola dari a ke b dengan ketebalan berubah.
fn limb(o: &mut Vec<Part>, a: [f32; 3], b: [f32; 3], r0: f32, r1: f32, col: u8, n: usize) {
    for i in 0..=n {
        let k = i as f32 / n as f32;
        let r = r0 + (r1 - r0) * k;
        ell(o, lerp3(a, b, k), [r, r, r], col);
    }
}
/// Tentakel melambai.
fn tentacle(o: &mut Vec<Part>, base: [f32; 3], dir: [f32; 3], len: f32, segs: usize, r0: f32, r1: f32, col: u8, t: f32, ph: f32, amp: f32) {
    for k in 0..=segs {
        let f = k as f32 / segs as f32;
        let w = (t * 2.2 + ph + f * 3.0).sin() * amp * f;
        let w2 = (t * 1.7 + ph * 1.3 + f * 2.5).cos() * amp * f;
        let c = [base[0] + dir[0] * len * f + w, base[1] + dir[1] * len * f, base[2] + dir[2] * len * f + w2];
        let r = r0 + (r1 - r0) * f;
        ell(o, c, [r, r, r], col);
    }
}

fn build_model(shape: u8, t: f32, p: f32, o: &mut Vec<Part>) {
    let w = t * 4.5 + p;
    match shape {
        0 => {
            // Grazer: herbivora bulat berkaki empat dengan antena bercahaya
            let br = 1.0 + 0.03 * (t * 3.0 + p).sin();
            ell(o, [0.0, 0.42 * br, 0.0], [0.32, 0.24 * br, 0.27], 0);
            ell(o, [0.0, 0.33, 0.03], [0.27, 0.15, 0.23], 1);
            ell(o, [0.0, 0.5, 0.25], [0.17, 0.14, 0.15], 2);
            ell(o, [-0.075, 0.55, 0.38], [0.04, 0.045, 0.03], 3);
            ell(o, [0.075, 0.55, 0.38], [0.04, 0.045, 0.03], 3);
            ell(o, [0.0, 0.45, 0.38], [0.06, 0.025, 0.02], 1);
            for sd in [-1.0f32, 1.0] {
                let sway = (t * 2.0 + p + sd).sin() * 0.06;
                limb(o, [sd * 0.08, 0.6, 0.25], [sd * 0.14 + sway, 0.82, 0.3], 0.02, 0.014, 2, 3);
                ell(o, [sd * 0.14 + sway, 0.84, 0.3], [0.035, 0.035, 0.035], 4);
            }
            let legs = [(-0.17f32, 0.14f32), (0.17, 0.14), (-0.17, -0.14), (0.17, -0.14)];
            for (i, &(lx, lz)) in legs.iter().enumerate() {
                let off = (w + i as f32 * 1.57).sin() * 0.04;
                ell(o, [lx, 0.1 + off.max(0.0), lz + off], [0.08, 0.1, 0.08], 1);
            }
        }
        1 => {
            // Stalker: kepala memanjang, lengan panjang, kaki digitigrade, ekor
            let sw = (w).sin();
            ell(o, [0.0, 0.5, 0.0], [0.12, 0.2, 0.1], 1);
            ell(o, [0.0, 0.52, 0.06], [0.07, 0.13, 0.05], 2);
            ell(o, [0.0, 0.32, -0.02], [0.1, 0.08, 0.08], 1);
            ell(o, [0.0, 0.62, 0.0], [0.08, 0.06, 0.07], 1);
            ell(o, [0.0, 0.8, 0.02], [0.08, 0.1, 0.09], 0);
            ell(o, [0.0, 0.88, -0.05], [0.07, 0.12, 0.09], 0);
            ell(o, [0.0, 0.97, -0.12], [0.05, 0.07, 0.07], 0);
            ell(o, [0.0, 0.73, 0.1], [0.05, 0.04, 0.05], 2);
            ell(o, [-0.035, 0.78, 0.09], [0.018, 0.018, 0.018], 4);
            ell(o, [0.035, 0.78, 0.09], [0.018, 0.018, 0.018], 4);
            for sd in [-1.0f32, 1.0] {
                let ph = w + if sd > 0.0 { PI } else { 0.0 };
                let sw_a = ph.sin() * 0.06;
                limb(o, [sd * 0.13, 0.62, 0.0], [sd * 0.22, 0.45, 0.04 + sw_a], 0.04, 0.03, 1, 3);
                limb(o, [sd * 0.22, 0.45, 0.04 + sw_a], [sd * 0.25, 0.28, 0.12 + sw_a], 0.03, 0.02, 1, 3);
                ell(o, [sd * 0.26, 0.25, 0.14 + sw_a], [0.035, 0.04, 0.03], 2);
                let lg = ph.sin() * 0.05;
                limb(o, [sd * 0.07, 0.3, 0.0], [sd * 0.12, 0.2, 0.1 + lg], 0.05, 0.035, 1, 3);
                limb(o, [sd * 0.12, 0.2, 0.1 + lg], [sd * 0.1, 0.05, -0.02 + lg], 0.035, 0.022, 1, 3);
                ell(o, [sd * 0.1, 0.02, 0.06 + lg], [0.04, 0.02, 0.07], 1);
            }
            for k in 0..6 {
                let f = k as f32 / 5.0;
                let x = (t * 2.0 + p + f * 2.0).sin() * 0.09 * f;
                ell(o, [x, 0.3 - f * 0.18, -0.06 - f * 0.4], [0.035 - f * 0.02, 0.035 - f * 0.02, 0.035 - f * 0.02], 1);
            }
            ell(o, [0.0, 0.5, -0.1], [0.02 + 0.01 * sw, 0.02, 0.02], 4);
        }
        2 => {
            // Lurker: kepiting berkaki enam dengan capit besar dan banyak mata
            ell(o, [0.0, 0.3, 0.0], [0.22, 0.12, 0.2], 0);
            ell(o, [0.0, 0.38, 0.0], [0.2, 0.1, 0.18], 2);
            for (ex, ey, ez) in [(-0.06f32, 0.4f32, 0.17f32), (0.06, 0.4, 0.17), (-0.12, 0.37, 0.14), (0.12, 0.37, 0.14)] {
                ell(o, [ex, ey, ez], [0.03, 0.03, 0.025], 3);
            }
            for sd in [-1.0f32, 1.0] {
                let snap = ((t * 2.5 + p + sd).sin() * 0.5 + 0.5) * 0.05;
                limb(o, [sd * 0.17, 0.28, 0.1], [sd * 0.26, 0.26, 0.26], 0.05, 0.04, 0, 3);
                ell(o, [sd * 0.28, 0.27, 0.34], [0.07, 0.05, 0.08], 1);
                ell(o, [sd * (0.28 - 0.03 - snap), 0.3, 0.41], [0.03, 0.035, 0.07], 2);
                ell(o, [sd * (0.28 + 0.03 + snap), 0.24, 0.41], [0.03, 0.03, 0.06], 2);
                for i in 0..3 {
                    let z = -0.1 + i as f32 * 0.1;
                    let sw = (t * 6.0 + p + i as f32 * 2.0 + sd).sin() * 0.05;
                    limb(o, [sd * 0.18, 0.28, z], [sd * 0.34, 0.42, z], 0.03, 0.025, 1, 3);
                    limb(o, [sd * 0.34, 0.42, z], [sd * 0.42, 0.02, z + sw], 0.025, 0.015, 1, 4);
                }
            }
        }
        3 => {
            // Boss: raksasa bertentakel dengan mata besar bercahaya dan mulut bergigi
            let br = 1.0 + 0.025 * (t * 2.0 + p).sin();
            ell(o, [0.0, 0.5, 0.0], [0.3, 0.3 * br, 0.26], 1);
            ell(o, [0.0, 0.72, 0.05], [0.25, 0.2 * br, 0.2], 0);
            ell(o, [0.0, 0.88, -0.02], [0.14, 0.09, 0.12], 0);
            for sd in [-1.0f32, 1.0] {
                ell(o, [sd * 0.11, 0.74, 0.2], [0.075, 0.075, 0.05], 3);
                ell(o, [sd * 0.11, 0.74, 0.24], [0.035, 0.035, 0.03], 5);
                ell(o, [sd * 0.2, 0.55, 0.18], [0.04, 0.04, 0.04], 4);
                for k in 0..3 {
                    ell(o, [sd * (0.16 + k as f32 * 0.08), 0.95 - k as f32 * 0.04, -0.1], [0.025, 0.07, 0.025], 2);
                }
            }
            ell(o, [0.0, 0.55, 0.22], [0.16, 0.07, 0.07], 1);
            for k in 0..5 {
                ell(o, [-0.1 + k as f32 * 0.05, 0.59, 0.27], [0.012, 0.03, 0.012], 5);
            }
            for i in 0..6 {
                let ang = i as f32 * PI / 3.0 + 0.3;
                tentacle(o, [ang.cos() * 0.2, 0.35, ang.sin() * 0.2], [ang.cos(), -0.7, ang.sin()], 0.5, 7, 0.07, 0.025, 1, t, p + i as f32, 0.07);
            }
        }
        4 => {
            // Floater: ubur-ubur bioluminesen
            let pulse = 1.0 + 0.06 * (t * 2.2 + p).sin();
            ell(o, [0.0, 0.76, 0.0], [0.22 * pulse, 0.17, 0.22 * pulse], 0);
            ell(o, [0.0, 0.72, 0.0], [0.13, 0.1, 0.13], 4);
            ell(o, [0.0, 0.62, 0.0], [0.24 * pulse, 0.04, 0.24 * pulse], 2);
            for k in 0..5 {
                let ang = k as f32 * 1.2566 + t * 0.3;
                ell(o, [ang.cos() * 0.16, 0.86, ang.sin() * 0.16], [0.02, 0.02, 0.02], 4);
            }
            for i in 0..7 {
                let ang = i as f32 * PI * 2.0 / 7.0;
                tentacle(o, [ang.cos() * 0.15, 0.62, ang.sin() * 0.15], [0.0, -1.0, 0.0], 0.5, 6, 0.03, 0.012, 2, t, p + i as f32, 0.07);
            }
        }
        5 => {
            // Peti loot
            bx(o, [0.0, 0.3, 0.0], [0.4, 0.3, 0.28], 6);
            bx(o, [0.0, 0.64, 0.0], [0.42, 0.07, 0.3], 0);
            bx(o, [0.0, 0.34, 0.0], [0.43, 0.03, 0.31], 1);
            ell(o, [0.0, 0.42, 0.29], [0.06, 0.07, 0.03], 4);
        }
        6 => {
            // Terminal komputer
            bx(o, [0.0, 0.4, 0.0], [0.32, 0.4, 0.2], 6);
            bx(o, [0.0, 0.55, 0.205], [0.24, 0.17, 0.012], 7);
            bx(o, [0.0, 0.22, 0.205], [0.25, 0.05, 0.03], 1);
            ell(o, [0.24, 0.78, 0.17], [0.025, 0.025, 0.025], 4);
            ell(o, [-0.24, 0.78, 0.17], [0.025, 0.025, 0.025], 8);
        }
        7 => {
            // Pintu / loker
            bx(o, [0.0, 0.5, 0.0], [0.35, 0.5, 0.08], 6);
            bx(o, [0.0, 0.5, 0.085], [0.28, 0.42, 0.012], 1);
            bx(o, [0.0, 0.88, 0.1], [0.2, 0.025, 0.006], 7);
            ell(o, [0.2, 0.5, 0.11], [0.03, 0.06, 0.02], 2);
        }
        _ => {
            // Awak lain: astronot
            ell(o, [0.0, 0.5, 0.0], [0.2, 0.22, 0.14], 0);
            bx(o, [0.0, 0.52, -0.17], [0.14, 0.2, 0.06], 6);
            ell(o, [0.0, 0.84, 0.02], [0.16, 0.16, 0.15], 5);
            ell(o, [0.0, 0.84, 0.13], [0.11, 0.09, 0.06], 7);
            for sd in [-1.0f32, 1.0] {
                let ph = w + if sd > 0.0 { PI } else { 0.0 };
                let sw = ph.sin() * 0.05;
                limb(o, [sd * 0.2, 0.62, 0.0], [sd * 0.26, 0.4, sw], 0.05, 0.045, 0, 3);
                limb(o, [sd * 0.08, 0.3, 0.0], [sd * 0.09, 0.04, -sw], 0.07, 0.06, 0, 3);
            }
        }
    }
}

struct Lite {
    bright: f32,
    fog: f32,
    afog: [u8; 3],
}

fn part_base(col: u8, color: [u8; 3], eye: [u8; 3]) -> [u8; 3] {
    match col {
        0 => color,
        1 => tint(color, 0.55),
        2 => tint(color, 1.4),
        3 | 4 => eye,
        5 => [235, 235, 235],
        6 => [112, 120, 130],
        7 => [90, 225, 235],
        _ => [215, 130, 40],
    }
}

fn lit(nx: f32, ny: f32, nz: f32) -> f32 {
    let d = -0.45 * nx - 0.55 * ny + 0.7 * nz;
    0.28 + 0.9 * d.max(0.0)
}

fn draw_ellipsoid(cx: f32, cy: f32, rx: f32, ry: f32, base: [u8; 3], emissive: bool, lt: &Lite, seg: usize) {
    if emissive {
        let c = shade(base, 1.0, lt.afog, lt.fog * 0.4);
        let hi = lerpc(c, WHITE, 0.45);
        let mut verts = vec![Vertex::new(cx - rx * 0.2, cy - ry * 0.25, 0.0, 0.0, 0.0, hi)];
        let mut idx: Vec<u16> = Vec::new();
        for k in 0..seg {
            let a = k as f32 / seg as f32 * 2.0 * PI;
            verts.push(Vertex::new(cx + a.cos() * rx, cy + a.sin() * ry, 0.0, 0.0, 0.0, c));
            let n = if k + 1 == seg { 1 } else { k as u16 + 2 };
            idx.extend_from_slice(&[0, k as u16 + 1, n]);
        }
        draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
        if rx > 1.5 {
            let gl = Color::new(c.r, c.g, c.b, 0.16 * (1.0 - lt.fog));
            draw_circle(cx, cy, rx.max(ry) * 2.3, gl);
        }
        return;
    }
    // titik sorot + cincin dalam + cincin luar => bola berbayang halus
    let hx = cx - rx * 0.30;
    let hy = cy - ry * 0.35;
    let mut verts: Vec<Vertex> = Vec::with_capacity(1 + seg * 2);
    verts.push(Vertex::new(hx, hy, 0.0, 0.0, 0.0, shade(base, lt.bright * lit(-0.3, -0.35, 0.89), lt.afog, lt.fog)));
    for k in 0..seg {
        let a = k as f32 / seg as f32 * 2.0 * PI;
        let (ca, sa) = (a.cos(), a.sin());
        let i = lit(0.5 * ca, 0.5 * sa, 0.866);
        verts.push(Vertex::new(
            cx - rx * 0.12 + ca * rx * 0.5,
            cy - ry * 0.14 + sa * ry * 0.5,
            0.0,
            0.0,
            0.0,
            shade(base, lt.bright * i, lt.afog, lt.fog),
        ));
    }
    for k in 0..seg {
        let a = k as f32 / seg as f32 * 2.0 * PI;
        let (ca, sa) = (a.cos(), a.sin());
        let i = lit(ca, sa, 0.0) * 0.85;
        verts.push(Vertex::new(cx + ca * rx, cy + sa * ry, 0.0, 0.0, 0.0, shade(base, lt.bright * i, lt.afog, lt.fog)));
    }
    let mut idx: Vec<u16> = Vec::with_capacity(seg * 9);
    for k in 0..seg {
        let k1 = (k + 1) % seg;
        let in0 = 1 + k as u16;
        let in1 = 1 + k1 as u16;
        let out0 = 1 + seg as u16 + k as u16;
        let out1 = 1 + seg as u16 + k1 as u16;
        idx.extend_from_slice(&[0, in0, in1, in0, out0, in1, in1, out0, out1]);
    }
    draw_mesh(&Mesh { vertices: verts, indices: idx, texture: None });
}

fn draw_box(p: &Part, yaw: f32, scr_x: f32, bottom: f32, hpx: f32, base: [u8; 3], emissive: bool, lt: &Lite) {
    let (cy_, sy_) = (yaw.cos(), yaw.sin());
    let proj = |x: f32, y: f32, z: f32| -> (Vec2, f32) {
        let xr = x * cy_ + z * sy_;
        let zr = -x * sy_ + z * cy_;
        (Vec2::new(scr_x + xr * hpx, bottom - (y * 0.98 - zr * 0.15) * hpx), zr)
    };
    let (c, r) = (p.c, p.r);
    let corner = |sx: f32, sy: f32, sz: f32| proj(c[0] + r[0] * sx, c[1] + r[1] * sy, c[2] + r[2] * sz).0;
    // (normal, 4 sudut)
    let faces: [([f32; 3], [Vec2; 4]); 5] = [
        ([0.0, 1.0, 0.0], [corner(-1.0, 1.0, -1.0), corner(1.0, 1.0, -1.0), corner(1.0, 1.0, 1.0), corner(-1.0, 1.0, 1.0)]),
        ([0.0, 0.0, 1.0], [corner(-1.0, -1.0, 1.0), corner(1.0, -1.0, 1.0), corner(1.0, 1.0, 1.0), corner(-1.0, 1.0, 1.0)]),
        ([0.0, 0.0, -1.0], [corner(-1.0, -1.0, -1.0), corner(1.0, -1.0, -1.0), corner(1.0, 1.0, -1.0), corner(-1.0, 1.0, -1.0)]),
        ([-1.0, 0.0, 0.0], [corner(-1.0, -1.0, -1.0), corner(-1.0, -1.0, 1.0), corner(-1.0, 1.0, 1.0), corner(-1.0, 1.0, -1.0)]),
        ([1.0, 0.0, 0.0], [corner(1.0, -1.0, -1.0), corner(1.0, -1.0, 1.0), corner(1.0, 1.0, 1.0), corner(1.0, 1.0, -1.0)]),
    ];
    for (n, q) in faces.iter() {
        let nx = n[0] * cy_ + n[2] * sy_;
        let nz = -n[0] * sy_ + n[2] * cy_;
        let ny = n[1];
        if ny * 0.15 + nz * 0.99 <= 0.0 {
            continue;
        }
        let col = if emissive {
            shade(base, 1.0, lt.afog, lt.fog * 0.4)
        } else {
            shade(base, lt.bright * lit(nx, -ny, nz), lt.afog, lt.fog)
        };
        draw_triangle(q[0], q[1], q[2], col);
        draw_triangle(q[0], q[2], q[3], col);
    }
}

pub fn render(
    map: &Map,
    cam: &Camera,
    atm: &Atmosphere,
    sprites: &mut Vec<SpriteDraw>,
    torch: bool,
    range: f32,
    time: f32,
    columns: usize,
) {
    let sw = screen_width();
    let sh = screen_height();
    let horizon = sh * 0.5;
    let flicker = 1.0 + (time * 7.0).sin() * 0.04 + (time * 23.0).sin() * 0.03;
    let n = columns.max(40);
    let cw = sw / n as f32;
    let dir = cam.dir();
    let plane = cam.plane();
    let lowfx = n < 140;
    let theme = atm.theme;
    let outdoor = theme != 0;

    draw_rectangle(0.0, 0.0, sw, sh, rgb(tint(atm.fog, 0.2)));

    // ---------- Lantai: grid warna halus ----------
    let fcols = (n / 2).clamp(30, 110);
    let ystep = (sh / 46.0).max(6.0);
    let mut ys: Vec<f32> = Vec::new();
    let mut yy = horizon;
    while yy < sh {
        ys.push(yy);
        yy += ystep;
    }
    ys.push(sh);
    let fcw = sw / fcols as f32;
    draw_grid(fcols, sw, &ys, |x, y, i| {
        let rd = 0.5 * sh / (y - horizon).max(1.0);
        let fogt = fog_factor(rd, atm.fog_density);
        let cx = 2.0 * (i as f32) / fcols as f32 - 1.0;
        let _ = (x, fcw);
        let wx = cam.pos.x + (dir.x + plane.x * cx) * rd;
        let wy = cam.pos.y + (dir.y + plane.y * cx) * rd;
        let cxa = cx.abs();
        if outdoor {
            let (m, fl) = ground(theme, wx, wy, time);
            match fl {
                1 => shade([255, 95, 15], 0.8 + 0.2 * (time * 2.0 + wx * 3.0).sin(), atm.fog, fogt * 0.6),
                2 => shade(mixc([10, 12, 10], tint(atm.fog, 0.6), 0.25 + 0.3 * (1.0 - cxa)), 0.9, atm.fog, fogt),
                3 => shade([190, 245, 255], 0.9, atm.fog, fogt),
                4 => shade([60, 240, 200], 0.9, atm.fog, fogt),
                _ => {
                    let b = brightness(rd, atm, torch, range, cxa, flicker).max(0.05) * m * 1.15;
                    shade(atm.floor, b, atm.fog, fogt)
                }
            }
        } else {
            let sx = wx * 2.0;
            let sy = wy * 2.0;
            let tx = sx.floor() as i32;
            let ty = sy.floor() as i32;
            let mut m = if (tx + ty) & 1 == 0 { 1.0 } else { 0.9 };
            if fr(sx) < 0.05 || fr(sy) < 0.05 {
                m = 0.6;
            }
            if hash2(tx * 7 + 3, ty * 13 + 5) < 0.12 {
                m *= 0.8;
            }
            let b = brightness(rd, atm, torch, range, cxa, flicker).max(0.04) * m * 1.15;
            shade(atm.floor, b, atm.fog, fogt)
        }
    });

    // ---------- Langit (planet) atau langit-langit (pesawat) ----------
    if outdoor {
        draw_sky(atm, cam, sw, sh, horizon, time, lowfx);
    } else {
        let mut cys: Vec<f32> = Vec::new();
        let mut y2 = horizon;
        while y2 > 0.0 {
            cys.push(y2);
            y2 -= ystep * 1.3;
        }
        cys.push(0.0);
        draw_grid(fcols, sw, &cys, |_x, y, i| {
            let rd = 0.5 * sh / (horizon - y).max(1.0);
            let fogt = fog_factor(rd, atm.fog_density);
            let cx = 2.0 * (i as f32) / fcols as f32 - 1.0;
            let wx = cam.pos.x + (dir.x + plane.x * cx) * rd;
            let wy = cam.pos.y + (dir.y + plane.y * cx) * rd;
            let tx = wx.floor() as i32;
            let ty = wy.floor() as i32;
            let fx = fr(wx);
            let fy = fr(wy);
            let lamp = tx.rem_euclid(3) == 1 && ty.rem_euclid(3) == 1 && fx > 0.2 && fx < 0.8 && fy > 0.3 && fy < 0.7 && hash2(tx, ty) > 0.35;
            if lamp {
                shade(tint(atm.fog, 1.8), 0.95, atm.fog, fogt * 0.6)
            } else {
                let mut m = 1.0;
                if fx < 0.05 || fy < 0.05 {
                    m = 0.6;
                }
                if ty.rem_euclid(3) == 0 {
                    m *= 0.85;
                }
                let b = brightness(rd, atm, torch, range, cx.abs(), flicker).max(0.04) * m * 0.9;
                shade(atm.ceiling, b, atm.fog, fogt)
            }
        });
    }

    // ---------- Dinding: kolom bergradasi halus ----------
    let mut zbuf = vec![0.0f32; n];
    let mut walls: Vec<Vec<Vertex>> = Vec::with_capacity(n);
    for c in 0..n {
        let cx = 2.0 * (c as f32 + 0.5) / n as f32 - 1.0;
        let ray = V2::new(dir.x + plane.x * cx, dir.y + plane.y * cx);
        let hit = cast(map, cam.pos, ray);
        zbuf[c] = hit.dist;
        let line_h = sh / hit.dist;
        let wall_h = if outdoor { line_h * 0.72 } else { line_h };
        let y0 = horizon + line_h * 0.5 - wall_h;
        let hx = cam.pos.x + ray.x * hit.dist;
        let hy = cam.pos.y + ray.y * hit.dist;
        let seed = if hit.side {
            (hy.round() as i32) * 131 + hx.floor() as i32
        } else {
            (hx.round() as i32) * 131 + hy.floor() as i32
        };
        let kind = ((hit.cell.max(1) - 1) as usize) % 4;
        let base = atm.walls[kind];
        let mut b = brightness(hit.dist, atm, torch, range, cx.abs(), flicker);
        if hit.side {
            b *= 0.8;
        }
        let fog = fog_factor(hit.dist, atm.fog_density);
        let x = c as f32 * cw;
        let rows: usize = if lowfx { 3 } else { (wall_h / 8.0).clamp(4.0, 14.0) as usize };
        let th = wall_h / rows as f32;
        let mut cols: Vec<Color> = Vec::with_capacity(rows);
        for r in 0..rows {
            let v = (r as f32 + 0.5) / rows as f32;
            let (m, fl) = if outdoor && (kind == 0 || kind == 3) {
                outdoor_tex(theme, hit.wall_x, v, seed)
            } else {
                wall_tex(kind, hit.wall_x, v, seed)
            };
            let ao = 0.7 + 0.3 * (v.min(1.0 - v) * 5.0).min(1.0);
            cols.push(match fl {
                1 => shade([90, 225, 235], 0.85, atm.fog, fog),
                2 => shade([215, 130, 40], (b * m).max(0.12), atm.fog, fog),
                3 => shade([255, 110, 20], 0.9, atm.fog, fog * 0.5),
                4 => shade([200, 255, 255], 0.9, atm.fog, fog),
                _ => shade(base, b * m * ao, atm.fog, fog),
            });
        }
        let mut verts: Vec<Vertex> = Vec::with_capacity((rows + 1) * 2);
        for bi in 0..=rows {
            let col = if bi == 0 {
                cols[0]
            } else if bi == rows {
                cols[rows - 1]
            } else {
                lerpc(cols[bi - 1], cols[bi], 0.5)
            };
            let yv = (y0 + bi as f32 * th).clamp(0.0, sh);
            verts.push(Vertex::new(x, yv, 0.0, 0.0, 0.0, col));
            verts.push(Vertex::new(x + cw + 1.0, yv, 0.0, 0.0, 0.0, col));
        }
        draw_wall_mesh(&verts);
        walls.push(verts);
    }

    // ---------- Monster & benda 3D (jauh -> dekat) ----------
    let inv_det = 1.0 / (plane.x * dir.y - dir.x * plane.y);
    sprites.sort_by(|a, b| {
        let da = a.pos.dist(cam.pos);
        let db = b.pos.dist(cam.pos);
        db.partial_cmp(&da).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut parts: Vec<Part> = Vec::with_capacity(64);
    for s in sprites.iter() {
        let rel = s.pos - cam.pos;
        let tx = inv_det * (dir.y * rel.x - dir.x * rel.y);
        let ty = inv_det * (-plane.y * rel.x + plane.x * rel.y);
        if ty < 0.2 || ty > 26.0 {
            continue;
        }
        let creature = s.shape <= 4;
        let phase = s.pos.x * 1.7 + s.pos.y * 2.3;
        let scr_x = sw * 0.5 * (1.0 + tx / ty);
        let unit = sh / ty;
        let bob_amp = if s.shape == 4 { 0.06 } else { 0.02 };
        let bob = if creature { (time * 2.4 + phase).sin() * bob_amp * unit } else { 0.0 };
        let hpx = unit * s.size * 1.25;
        if scr_x < -hpx || scr_x > sw + hpx {
            continue;
        }
        let floor_y = horizon + unit * 0.5;
        let bottom = floor_y - s.lift * unit - bob;
        let fog = fog_factor(ty, atm.fog_density);
        let bright = brightness(ty, atm, torch, range, (tx / ty).abs().min(1.0), flicker).max(0.16);
        let lt = Lite { bright, fog, afog: atm.fog };
        // bayangan di tanah
        draw_ellipse(scr_x, floor_y - s.lift * unit * 0.0, hpx * 0.32, hpx * 0.07, 0.0, Color::new(0.0, 0.0, 0.0, 0.35 * (1.0 - fog)));
        parts.clear();
        build_model(s.shape, time, phase, &mut parts);
        let yaw = if creature { (time * 0.6 + phase).sin() * 0.55 } else { 0.0 };
        let (cyw, syw) = (yaw.cos(), yaw.sin());
        // urutkan jauh -> dekat setelah rotasi
        parts.sort_by(|a, b| {
            let za = -a.c[0] * syw + a.c[2] * cyw;
            let zb = -b.c[0] * syw + b.c[2] * cyw;
            za.partial_cmp(&zb).unwrap_or(std::cmp::Ordering::Equal)
        });
        let seg = if ty > 12.0 || lowfx { 8 } else { 14 };
        let blink = creature && (time * 0.55 + phase).sin() > 0.985;
        for p in parts.iter() {
            let mut base = part_base(p.col, s.color, s.eye);
            if p.col == 3 && blink {
                base = tint(s.color, 0.4);
            }
            let emissive = (p.col == 3 && !blink) || p.col == 4 || p.col == 7;
            match p.k {
                PK::E => {
                    let xr = p.c[0] * cyw + p.c[2] * syw;
                    let zr = -p.c[0] * syw + p.c[2] * cyw;
                    let px = scr_x + xr * hpx;
                    let py = bottom - (p.c[1] * 0.98 - zr * 0.15) * hpx;
                    let rx = p.r[0] * hpx;
                    let ry = p.r[1] * hpx;
                    if rx < 0.5 && ry < 0.5 {
                        continue;
                    }
                    draw_ellipsoid(px, py, rx, ry, base, emissive, &lt, seg);
                }
                PK::B => draw_box(p, yaw, scr_x, bottom, hpx, base, emissive, &lt),
            }
        }
        // gambar ulang dinding yang lebih dekat dari objek ini (oklusi)
        let c0 = ((scr_x - hpx) / cw).floor().max(0.0) as usize;
        let c1 = (((scr_x + hpx) / cw).ceil().max(0.0) as usize).min(n);
        for c in c0..c1 {
            if zbuf[c] < ty {
                draw_wall_mesh(&walls[c]);
            }
        }
    }

    // ---------- Efek layar ----------
    let motes = if lowfx { 0 } else { (n / 8).min(48) };
    for i in 0..motes {
        let h1 = hash2(i as i32, 1);
        let h2 = hash2(i as i32, 2);
        let px = (h1 * sw + time * (6.0 + 14.0 * h2)).rem_euclid(sw);
        let py = (h2 * sh + (time * 0.8 + i as f32).sin() * 10.0).rem_euclid(sh);
        let f = tint(atm.fog, 1.4);
        draw_circle(px, py, 1.3, Color::from_rgba(f[0], f[1], f[2], 70));
    }
    draw_weather(theme, sw, sh, time, lowfx);
    if torch {
        for k in 0..3 {
            let r = sh * (0.20 + 0.12 * k as f32);
            draw_circle(sw * 0.5, horizon, r, Color::new(1.0, 0.95, 0.80, 0.035));
        }
    }
    // vinyet halus: gradasi tepi
    let vg = Color::new(0.0, 0.0, 0.0, 0.38);
    let vz = Color::new(0.0, 0.0, 0.0, 0.0);
    quad_v(0.0, 0.0, sw, sh * 0.16, vg, vz);
    quad_v(0.0, sh - sh * 0.16, sw, sh * 0.16, vz, vg);
    let side = sw * 0.07;
    let ml = Mesh {
        vertices: vec![
            Vertex::new(0.0, 0.0, 0.0, 0.0, 0.0, vg),
            Vertex::new(side, 0.0, 0.0, 0.0, 0.0, vz),
            Vertex::new(side, sh, 0.0, 0.0, 0.0, vz),
            Vertex::new(0.0, sh, 0.0, 0.0, 0.0, vg),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    draw_mesh(&ml);
    let mr = Mesh {
        vertices: vec![
            Vertex::new(sw, 0.0, 0.0, 0.0, 0.0, vg),
            Vertex::new(sw - side, 0.0, 0.0, 0.0, 0.0, vz),
            Vertex::new(sw - side, sh, 0.0, 0.0, 0.0, vz),
            Vertex::new(sw, sh, 0.0, 0.0, 0.0, vg),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    draw_mesh(&mr);

    // ---------- Senter genggam (model halus) ----------
    let u = sh / 100.0;
    let bx0 = sw * 0.66 + (time * 1.7).sin() * u * 0.4;
    let by0 = sh - 36.0 * u + (time * 3.4).sin().abs() * u * 0.5;
    let metal_d = Color::from_rgba(30, 34, 40, 255);
    let metal_m = Color::from_rgba(120, 130, 142, 255);
    let metal_l = Color::from_rgba(70, 78, 88, 255);
    quad_h3(bx0 - 4.0 * u, by0 + 6.0 * u, 8.0 * u, 34.0 * u, metal_d, metal_m, metal_d);
    quad_h3(bx0 - 6.0 * u, by0, 12.0 * u, 8.0 * u, metal_d, metal_l, metal_d);
    quad_h3(bx0 - 4.0 * u, by0 + 20.0 * u, 8.0 * u, 1.2 * u, Color::from_rgba(20, 150, 160, 255), Color::from_rgba(90, 230, 240, 255), Color::from_rgba(20, 150, 160, 255));
    let lens = if torch { Color::from_rgba(255, 244, 205, 255) } else { Color::from_rgba(60, 70, 78, 255) };
    draw_ellipse(bx0, by0, 5.2 * u, 1.8 * u, 0.0, lens);
    if torch {
        draw_circle(bx0, by0, 9.0 * u, Color::new(1.0, 0.95, 0.75, 0.10));
    }
    let glove = Color::from_rgba(44, 48, 42, 255);
    let glove_l = Color::from_rgba(80, 86, 74, 255);
    draw_ellipse(bx0, by0 + 30.0 * u, 8.5 * u, 9.0 * u, 0.0, glove);
    for k in 0..4 {
        let fy = by0 + 17.0 * u + k as f32 * 4.6 * u;
        draw_ellipse(bx0 - 5.0 * u, fy, 3.4 * u, 2.3 * u, 0.0, glove);
        draw_ellipse(bx0 - 5.6 * u, fy - 0.6 * u, 1.6 * u, 0.9 * u, 0.0, glove_l);
    }
    draw_ellipse(bx0 + 6.5 * u, by0 + 24.0 * u, 3.0 * u, 5.0 * u, 0.0, glove);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_build_for_all_shapes() {
        for s in 0..9u8 {
            let mut v = Vec::new();
            build_model(s, 1.0, 0.5, &mut v);
            assert!(!v.is_empty(), "model {} kosong", s);
            for p in &v {
                assert!(p.r[0] > 0.0 && p.r[1] > 0.0 && p.r[2] > 0.0);
                assert!(p.c[1] > -0.2 && p.c[1] < 1.4, "model {} di luar bounding", s);
            }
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
