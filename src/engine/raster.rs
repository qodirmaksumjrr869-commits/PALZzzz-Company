//! Rasterizer 3D perangkat lunak beresolusi rendah: z-buffer, tekstur pixel art 16x16,
//! kabut, senter, dan dithering halus. Hasilnya diperbesar dengan filter "nearest".

pub const NEAR: f32 = 0.08;

// ---------------- tekstur pixel art (pengali terang; 128 = 1.0, 255 = menyala) ----------------
pub const T_FLAT: u8 = 0;
pub const T_SKIN: u8 = 1;
pub const T_SPOTS: u8 = 2;
pub const T_STRIPE: u8 = 3;
pub const T_ROCK: u8 = 4;
pub const T_CONCRETE: u8 = 5;
pub const T_METAL: u8 = 6;
pub const T_HAZARD: u8 = 7;
pub const T_SAND: u8 = 8;
pub const T_GRATE: u8 = 9;
pub const T_SCREEN: u8 = 10;
pub const T_WINDOW: u8 = 11;
pub const T_WOOD: u8 = 12;
pub const T_STARS: u8 = 13;
/// panel jendela: piksel ditandai (mark = 2) lalu diisi pemandangan luar pesawat
pub const T_VIEW: u8 = 14;
const T_COUNT: usize = 15;

fn hash(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374_761_393).wrapping_add((y as u32).wrapping_mul(668_265_263));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

fn texel(kind: u8, x: i32, y: i32) -> u8 {
    let n = (hash(x + kind as i32 * 31, y) % 100) as i32;
    let v: i32 = match kind {
        T_SKIN => 112 + n / 3,
        T_SPOTS => {
            let b = hash(x / 3 + 7, y / 3 + 3) % 100;
            if b < 24 { 80 + n / 8 } else { 122 + n / 7 }
        }
        T_STRIPE => {
            if (y + (x / 4) % 2) % 5 < 2 { 82 + n / 8 } else { 126 + n / 8 }
        }
        T_ROCK => {
            let b = (hash(x / 4, y / 3) % 50) as i32;
            92 + b + n / 6
        }
        T_CONCRETE => {
            if x == 0 || y == 0 { 80 } else if (hash(x, 3) % 7 == 0) && y > 6 { 108 - n / 10 } else { 122 + n / 8 }
        }
        T_METAL => {
            if x % 8 == 0 || y == 0 { 74 } else if (x % 8 == 2 || x % 8 == 6) && (y == 2 || y == 13) { 185 } else { 120 + n / 8 }
        }
        T_HAZARD => if (x + y) % 8 < 4 { 140 } else { 35 },
        T_SAND => {
            if n < 5 { 88 } else if n > 94 { 156 } else { 120 + n / 8 }
        }
        T_GRATE => {
            if x % 4 == 0 || y % 8 == 0 { 92 } else { 124 + n / 10 }
        }
        T_SCREEN => {
            if y % 3 == 1 && x > 1 && x < 4 + (hash(3, y) % 11) as i32 { 255 } else { 45 }
        }
        T_WINDOW => {
            if x % 8 >= 2 && x % 8 <= 4 && y >= 5 && y <= 9 {
                if x < 8 { 255 } else { 40 }
            } else if x == 0 || y == 0 {
                84
            } else {
                120 + n / 10
            }
        }
        T_WOOD => {
            if x % 5 == 0 { 80 } else { 112 + (hash(x / 5, y / 2) % 30) as i32 }
        }
        T_STARS => if hash(x * 3, y * 7) % 37 == 0 { 255 } else { 20 },
        _ => 128,
    };
    v.clamp(0, 255) as u8
}

pub fn build_textures() -> Vec<[u8; 256]> {
    (0..T_COUNT)
        .map(|k| {
            let mut t = [128u8; 256];
            for (i, p) in t.iter_mut().enumerate() {
                *p = texel(k as u8, (i % 16) as i32, (i / 16) as i32);
            }
            t
        })
        .collect()
}

/// Titik dalam ruang kamera (x kanan, y atas, z depan) + UV + cahaya.
#[derive(Clone, Copy, Debug)]
pub struct CV {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub u: f32,
    pub v: f32,
    pub l: f32,
}

#[derive(Clone, Copy)]
pub struct Mat {
    pub col: [u8; 3],
    pub tex: u8,
    pub emissive: bool,
    /// ditandai sebagai makhluk/benda agar diberi garis tepi
    pub outline: bool,
}

const FOG_N: usize = 512;
const FOG_STEP: f32 = 8.0;

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
    /// 1/z (makin besar makin dekat; 0 = langit)
    pub depth: Vec<f32>,
    pub mark: Vec<u8>,
    pub focal: f32,
    pub horizon: f32,
    fog_col: [f32; 3],
    fog: Vec<f32>,
    /// terang senter menurut jarak
    torch_z: Vec<f32>,
    /// kerucut senter per piksel
    cone: Vec<f32>,
    tex: Vec<[u8; 256]>,
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Canvas {
        let mut cone = vec![0.0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                let dx = (x as f32 - w as f32 * 0.5) / (h as f32 * 0.72);
                let dy = (y as f32 - h as f32 * 0.52) / (h as f32 * 0.62);
                cone[y * w + x] = (1.0 - (dx * dx + dy * dy)).clamp(0.0, 1.0);
            }
        }
        Canvas {
            w,
            h,
            rgba: vec![255; w * h * 4],
            depth: vec![0.0; w * h],
            mark: vec![0; w * h],
            focal: w as f32 * 0.5 / super::camera::FOV_T,
            horizon: h as f32 * 0.5,
            fog_col: [0.0; 3],
            fog: vec![0.0; FOG_N],
            torch_z: vec![0.0; FOG_N],
            cone,
            tex: build_textures(),
        }
    }

    pub fn begin(&mut self, fog_col: [u8; 3], density: f32, max_dist: f32, torch: bool, range: f32) {
        self.fog_col = [fog_col[0] as f32, fog_col[1] as f32, fog_col[2] as f32];
        for i in 0..FOG_N {
            let z = i as f32 / FOG_STEP;
            let mut t = (1.0 - (-density * z).exp()).clamp(0.0, 0.93);
            let far = ((z - max_dist * 0.7) / (max_dist * 0.3)).clamp(0.0, 1.0);
            t += (1.0 - t) * far;
            self.fog[i] = t;
            let fall = (1.0 - z / range.max(1.0)).max(0.0);
            self.torch_z[i] = if torch { fall * fall * 0.95 } else { 0.0 };
        }
        for d in self.depth.iter_mut() {
            *d = 0.0;
        }
        for m in self.mark.iter_mut() {
            *m = 0;
        }
    }

    pub fn clear_depth(&mut self) {
        for d in self.depth.iter_mut() {
            *d = 0.0;
        }
    }

    #[inline]
    pub fn put(&mut self, x: usize, y: usize, c: [f32; 3]) {
        let i = (y * self.w + x) * 4;
        self.rgba[i] = c[0].clamp(0.0, 255.0) as u8;
        self.rgba[i + 1] = c[1].clamp(0.0, 255.0) as u8;
        self.rgba[i + 2] = c[2].clamp(0.0, 255.0) as u8;
    }

    #[inline]
    pub fn blend(&mut self, x: i32, y: i32, c: [u8; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let i = (y as usize * self.w + x as usize) * 4;
        for k in 0..3 {
            let o = self.rgba[i + k] as f32;
            self.rgba[i + k] = (o + (c[k] as f32 - o) * a).clamp(0.0, 255.0) as u8;
        }
    }

    pub fn disc(&mut self, cx: f32, cy: f32, r: f32, c: [u8; 3], a: f32) {
        let ya = (cy - r).floor().max(0.0) as i32;
        let yb = (cy + r).ceil().min(self.h as f32) as i32;
        for y in ya..yb {
            let dy = y as f32 + 0.5 - cy;
            let half = (r * r - dy * dy).max(0.0).sqrt();
            for x in (cx - half).round() as i32..(cx + half).round() as i32 {
                self.blend(x, y, c, a);
            }
        }
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: [u8; 3], a: f32) {
        for yy in y.max(0.0) as i32..(y + h).ceil().min(self.h as f32) as i32 {
            for xx in x.max(0.0) as i32..(x + w).ceil().min(self.w as f32) as i32 {
                self.blend(xx, yy, c, a);
            }
        }
    }

    /// Gambar segitiga ruang kamera dengan pemotongan bidang dekat.
    pub fn triangle(&mut self, v: &[CV; 3], m: &Mat) {
        let inside = [v[0].z > NEAR, v[1].z > NEAR, v[2].z > NEAR];
        if inside.iter().all(|b| *b) {
            self.raster(&v[0], &v[1], &v[2], m);
            return;
        }
        if !inside.iter().any(|b| *b) {
            return;
        }
        let mut poly = [v[0]; 4];
        let mut n = 0;
        for i in 0..3 {
            let a = v[i];
            let b = v[(i + 1) % 3];
            if inside[i] {
                poly[n] = a;
                n += 1;
            }
            if inside[i] != inside[(i + 1) % 3] {
                let t = (NEAR - a.z) / (b.z - a.z);
                let lp = |p: f32, q: f32| p + (q - p) * t;
                poly[n] = CV { x: lp(a.x, b.x), y: lp(a.y, b.y), z: NEAR, u: lp(a.u, b.u), v: lp(a.v, b.v), l: lp(a.l, b.l) };
                n += 1;
            }
        }
        for i in 1..n.saturating_sub(1) {
            let (a, b, c) = (poly[0], poly[i], poly[i + 1]);
            self.raster(&a, &b, &c, m);
        }
    }

    fn raster(&mut self, a: &CV, b: &CV, c: &CV, m: &Mat) {
        let (cx, hz, f) = (self.w as f32 * 0.5, self.horizon, self.focal);
        let proj = |p: &CV| -> (f32, f32, f32) {
            let iz = 1.0 / p.z;
            (cx + p.x * f * iz, hz - p.y * f * iz, iz)
        };
        let (p0, p1, p2) = (proj(a), proj(b), proj(c));
        let area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p1.1 - p0.1) * (p2.0 - p0.0);
        if area.abs() < 1e-4 {
            return;
        }
        let miny = p0.1.min(p1.1).min(p2.1);
        let maxy = p0.1.max(p1.1).max(p2.1);
        let minx = p0.0.min(p1.0).min(p2.0);
        let maxx = p0.0.max(p1.0).max(p2.0);
        if maxx < 0.0 || maxy < 0.0 || minx > self.w as f32 || miny > self.h as f32 {
            return;
        }
        let y0 = (miny - 0.5).ceil().max(0.0) as usize;
        let y1 = (maxy - 0.5).floor().min(self.h as f32 - 1.0);
        if y1 < 0.0 {
            return;
        }
        let y1 = y1 as usize;
        // bidang linear di layar: nilai = n0 + dx*(x-x0) + dy*(y-y0)
        let plane = |q0: f32, q1: f32, q2: f32| -> (f32, f32, f32) {
            let dx = ((q1 - q0) * (p2.1 - p0.1) - (q2 - q0) * (p1.1 - p0.1)) / area;
            let dy = ((q2 - q0) * (p1.0 - p0.0) - (q1 - q0) * (p2.0 - p0.0)) / area;
            (q0, dx, dy)
        };
        let pz = plane(p0.2, p1.2, p2.2);
        let pu = plane(a.u * p0.2, b.u * p1.2, c.u * p2.2);
        let pv = plane(a.v * p0.2, b.v * p1.2, c.v * p2.2);
        let pl = plane(a.l * p0.2, b.l * p1.2, c.l * p2.2);
        let edges = [(p0, p1), (p1, p2), (p2, p0)];
        let tex = self.tex[m.tex as usize % T_COUNT];
        let col = [m.col[0] as f32, m.col[1] as f32, m.col[2] as f32];
        let fogc = self.fog_col;
        for y in y0..=y1 {
            let yc = y as f32 + 0.5;
            let mut xl = f32::MAX;
            let mut xr = f32::MIN;
            for (s, e) in edges.iter() {
                if (s.1 <= yc && e.1 > yc) || (e.1 <= yc && s.1 > yc) {
                    let x = s.0 + (yc - s.1) / (e.1 - s.1) * (e.0 - s.0);
                    xl = xl.min(x);
                    xr = xr.max(x);
                }
            }
            if xl > xr {
                continue;
            }
            let xa = (xl - 0.5).ceil().max(0.0) as usize;
            let xb = (xr - 0.5).floor().min(self.w as f32 - 1.0);
            if xb < 0.0 {
                continue;
            }
            let xb = xb as usize;
            let dy = yc - p0.1;
            let dx0 = xa as f32 + 0.5 - p0.0;
            let mut iz = pz.0 + pz.1 * dx0 + pz.2 * dy;
            let mut uz = pu.0 + pu.1 * dx0 + pu.2 * dy;
            let mut vz = pv.0 + pv.1 * dx0 + pv.2 * dy;
            let mut lz = pl.0 + pl.1 * dx0 + pl.2 * dy;
            let row = y * self.w;
            for x in xa..=xb {
                let i = row + x;
                if iz > self.depth[i] {
                    let z = 1.0 / iz;
                    let tu = ((uz * z * 16.0) as i32 & 15) as usize;
                    let tv = ((vz * z * 16.0) as i32 & 15) as usize;
                    let t = tex[tv * 16 + tu];
                    let fi = ((z * FOG_STEP) as usize).min(FOG_N - 1);
                    let mut fg = self.fog[fi];
                    let k = if m.emissive || t == 255 {
                        fg *= 0.45;
                        if m.emissive { 1.0 } else { 1.35 }
                    } else {
                        (lz * z + self.torch_z[fi] * self.cone[i]).min(1.45) * t as f32 * (1.0 / 128.0)
                    };
                    let o = i * 4;
                    for ch in 0..3 {
                        let lit = col[ch] * k;
                        self.rgba[o + ch] = (lit + (fogc[ch] - lit) * fg).clamp(0.0, 255.0) as u8;
                    }
                    self.depth[i] = iz;
                    self.mark[i] = if m.tex == T_VIEW { 2 } else { m.outline as u8 };
                }
                iz += pz.1;
                uz += pu.1;
                vz += pv.1;
                lz += pl.1;
            }
        }
    }

    /// Garis tepi gelap di sekeliling makhluk dan benda (ciri pixel art).
    pub fn outline(&mut self) {
        let (w, h) = (self.w, self.h);
        for y in 1..h.saturating_sub(1) {
            for x in 1..w - 1 {
                let i = y * w + x;
                if self.mark[i] == 1 {
                    continue;
                }
                let d = self.depth[i];
                let edge = [i - 1, i + 1, i - w, i + w].iter().any(|&j| self.mark[j] == 1 && self.depth[j] > d);
                if edge {
                    for k in 0..3 {
                        self.rgba[i * 4 + k] = (self.rgba[i * 4 + k] as f32 * 0.35) as u8;
                    }
                }
            }
        }
    }

    /// Dithering Bayer 4x4 + pengurangan tingkat warna: terasa pixel art tanpa terlalu kasar.
    pub fn grade(&mut self) {
        const B: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
        let (w, h) = (self.w, self.h);
        for y in 0..h {
            let vy = (y as f32 / h as f32 - 0.5) * 2.0;
            for x in 0..w {
                let vx = (x as f32 / w as f32 - 0.5) * 2.0;
                let vig = (256.0 * (1.0 - 0.16 * (vx * vx * vx * vx + vy * vy * vy * vy))) as i32;
                let d = B[(y & 3) * 4 + (x & 3)] / 2;
                let i = (y * w + x) * 4;
                for k in 0..3 {
                    let v = (self.rgba[i + k] as i32 * vig) >> 8;
                    self.rgba[i + k] = (((v + d) >> 3) << 3).clamp(0, 255) as u8;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_at(z: f32) -> [CV; 3] {
        let p = |x: f32, y: f32| CV { x, y, z, u: 0.0, v: 0.0, l: 1.0 };
        [p(-9.0, -9.0), p(9.0, -9.0), p(0.0, 9.0)]
    }

    #[test]
    fn depth_keeps_nearest_triangle() {
        let mut c = Canvas::new(64, 36);
        c.begin([0, 0, 0], 0.0, 100.0, false, 1.0);
        let red = Mat { col: [200, 0, 0], tex: T_FLAT, emissive: true, outline: false };
        let blue = Mat { col: [0, 0, 200], tex: T_FLAT, emissive: true, outline: false };
        c.triangle(&quad_at(2.0), &red);
        c.triangle(&quad_at(5.0), &blue);
        let i = (18 * 64 + 32) * 4;
        assert_eq!((c.rgba[i], c.rgba[i + 2]), (200, 0));
    }

    #[test]
    fn clipping_near_plane_is_safe() {
        let mut c = Canvas::new(64, 36);
        c.begin([0, 0, 0], 0.05, 30.0, true, 8.0);
        let mut t = quad_at(3.0);
        t[0].z = -1.0;
        c.triangle(&t, &Mat { col: [99, 99, 99], tex: T_ROCK, emissive: false, outline: true });
        c.outline();
        c.grade();
    }
}
