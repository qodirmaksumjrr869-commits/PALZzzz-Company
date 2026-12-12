//! Pembuat geometri low-poly: kotak, elipsoid, tabung/kerucut, dan bidang.
use super::raster::Mat;

pub type P3 = [f32; 3];

#[derive(Clone, Copy)]
pub struct Tri {
    pub p: [P3; 3],
    pub uv: [[f32; 2]; 3],
    pub l: [f32; 3],
    pub n: P3,
    pub mat: Mat,
    pub two_sided: bool,
}

pub fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn mul(a: P3, k: f32) -> P3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: P3, b: P3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norm(a: P3) -> P3 {
    let l = dot(a, a).sqrt();
    if l < 1e-6 {
        [0.0, 1.0, 0.0]
    } else {
        mul(a, 1.0 / l)
    }
}

pub struct Builder {
    pub tris: Vec<Tri>,
    pub ambient: f32,
    pub sun: f32,
    origin: P3,
    fwd: (f32, f32),
    scale: f32,
    /// miring ke depan (radian, rotasi sumbu x lokal); positif = condong maju
    lean: f32,
    /// miring ke samping (radian, rotasi sumbu z lokal); dipakai untuk roboh/oleng
    roll: f32,
    /// true = koordinat sudah koordinat dunia (tanpa transformasi)
    raw: bool,
}

impl Builder {
    pub fn new(ambient: f32, sun: f32) -> Builder {
        Builder { tris: Vec::new(), ambient, sun, origin: [0.0; 3], fwd: (0.0, 1.0), scale: 1.0, lean: 0.0, roll: 0.0, raw: true }
    }

    /// Tempatkan model lokal: +z lokal menghadap sudut `yaw` (di bidang peta).
    pub fn place(&mut self, origin: P3, yaw: f32, scale: f32) {
        self.origin = origin;
        self.fwd = (yaw.cos(), yaw.sin());
        self.scale = scale;
        self.lean = 0.0;
        self.roll = 0.0;
        self.raw = false;
    }

    /// Atur kemiringan model yang sedang ditempatkan (animasi lari, roboh, dan oleng).
    pub fn set_tilt(&mut self, lean: f32, roll: f32) {
        self.lean = lean;
        self.roll = roll;
    }

    pub fn reset(&mut self) {
        self.origin = [0.0; 3];
        self.fwd = (0.0, 1.0);
        self.scale = 1.0;
        self.lean = 0.0;
        self.roll = 0.0;
        self.raw = true;
    }

    pub fn world(&self, p: P3) -> P3 {
        if self.raw {
            return p;
        }
        let (fx, fz) = self.fwd;
        let s = self.scale;
        let (mut x, mut y, mut z) = (p[0] * s, p[1] * s, p[2] * s);
        if self.lean != 0.0 {
            let (sl, cl) = self.lean.sin_cos();
            let ny = y * cl - z * sl;
            let nz = y * sl + z * cl;
            y = ny;
            z = nz;
        }
        if self.roll != 0.0 {
            let (sr, cr) = self.roll.sin_cos();
            let nx = x * cr - y * sr;
            let ny = x * sr + y * cr;
            x = nx;
            y = ny;
        }
        [self.origin[0] + (-fz * x + fx * z), self.origin[1] + y, self.origin[2] + (fx * x + fz * z)]
    }

    pub fn light(&self, n: P3) -> f32 {
        let d = dot(n, [-0.48, 0.74, -0.47]).max(0.0);
        self.ambient * (0.82 + 0.18 * n[1]) + self.sun * d
    }

    /// Segitiga dalam koordinat dunia. `inside` = titik di dalam benda padat (untuk arah normal).
    pub fn tri_world(&mut self, p: [P3; 3], uv: [[f32; 2]; 3], mat: Mat, inside: Option<P3>) {
        let mut n = norm(cross(sub(p[1], p[0]), sub(p[2], p[0])));
        if let Some(c) = inside {
            let mid = mul(add(add(p[0], p[1]), p[2]), 1.0 / 3.0);
            if dot(n, sub(mid, c)) < 0.0 {
                n = mul(n, -1.0);
            }
        } else if n[1] < 0.0 {
            n = mul(n, -1.0);
        }
        let l = self.light(n);
        self.tris.push(Tri { p, uv, l: [l; 3], n, mat, two_sided: inside.is_none() });
    }

    fn quad_world(&mut self, q: [P3; 4], uv: [[f32; 2]; 4], mat: Mat, inside: Option<P3>) {
        self.tri_world([q[0], q[1], q[2]], [uv[0], uv[1], uv[2]], mat, inside);
        self.tri_world([q[0], q[2], q[3]], [uv[0], uv[2], uv[3]], mat, inside);
    }

    /// Bidang dua sisi dalam koordinat lokal.
    pub fn quad(&mut self, q: [P3; 4], uv_w: f32, uv_h: f32, mat: Mat) {
        let q = [self.world(q[0]), self.world(q[1]), self.world(q[2]), self.world(q[3])];
        self.quad_world(q, [[0.0, uv_h], [uv_w, uv_h], [uv_w, 0.0], [0.0, 0.0]], mat, None);
    }

    /// Kotak (pusat, setengah ukuran). `faces`: bit 0 atas, 1 bawah, 2 -x, 3 +x, 4 -z, 5 +z.
    pub fn boxf(&mut self, c: P3, r: P3, mat: Mat, faces: u8) {
        let s = self.scale;
        let v = |sx: f32, sy: f32, sz: f32| [c[0] + r[0] * sx, c[1] + r[1] * sy, c[2] + r[2] * sz];
        let inside = self.world(c);
        let (ux, uy, uz) = (r[0] * 2.0 * s, r[1] * 2.0 * s, r[2] * 2.0 * s);
        let list: [(u8, [P3; 4], f32, f32); 6] = [
            (1, [v(-1., 1., -1.), v(1., 1., -1.), v(1., 1., 1.), v(-1., 1., 1.)], ux, uz),
            (2, [v(-1., -1., -1.), v(1., -1., -1.), v(1., -1., 1.), v(-1., -1., 1.)], ux, uz),
            (4, [v(-1., -1., -1.), v(-1., -1., 1.), v(-1., 1., 1.), v(-1., 1., -1.)], uz, uy),
            (8, [v(1., -1., 1.), v(1., -1., -1.), v(1., 1., -1.), v(1., 1., 1.)], uz, uy),
            (16, [v(1., -1., -1.), v(-1., -1., -1.), v(-1., 1., -1.), v(1., 1., -1.)], ux, uy),
            (32, [v(-1., -1., 1.), v(1., -1., 1.), v(1., 1., 1.), v(-1., 1., 1.)], ux, uy),
        ];
        for (bit, q, w, h) in list {
            if faces & bit != 0 {
                let q = [self.world(q[0]), self.world(q[1]), self.world(q[2]), self.world(q[3])];
                self.quad_world(q, [[0.0, h], [w, h], [w, 0.0], [0.0, 0.0]], mat, Some(inside));
            }
        }
    }

    pub fn bx(&mut self, c: P3, r: P3, mat: Mat) {
        self.boxf(c, r, mat, 63);
    }

    /// Elipsoid bersegi (low-poly).
    pub fn ell(&mut self, c: P3, r: P3, mat: Mat) {
        let big = r[0].max(r[1]).max(r[2]) * self.scale;
        let (seg, ring) = if big > 0.12 { (9, 6) } else if big > 0.045 { (6, 4) } else { (4, 3) };
        let inside = self.world(c);
        let pt = |i: usize, j: usize| -> P3 {
            let a = i as f32 / seg as f32 * std::f32::consts::TAU;
            let b = j as f32 / ring as f32 * std::f32::consts::PI - std::f32::consts::FRAC_PI_2;
            [c[0] + r[0] * b.cos() * a.cos(), c[1] + r[1] * b.sin(), c[2] + r[2] * b.cos() * a.sin()]
        };
        let k = big * 4.0 + 0.4;
        for j in 0..ring {
            for i in 0..seg {
                let q = [pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)];
                let q = [self.world(q[0]), self.world(q[1]), self.world(q[2]), self.world(q[3])];
                let (u0, u1) = (i as f32 / seg as f32 * k * 2.0, (i + 1) as f32 / seg as f32 * k * 2.0);
                let (v0, v1) = (j as f32 / ring as f32 * k, (j + 1) as f32 / ring as f32 * k);
                if j > 0 {
                    self.tri_world([q[0], q[1], q[2]], [[u0, v0], [u1, v0], [u1, v1]], mat, Some(inside));
                } else {
                    self.tri_world([q[0], q[2], q[3]], [[u0, v0], [u1, v1], [u0, v1]], mat, Some(inside));
                    continue;
                }
                if j < ring - 1 {
                    self.tri_world([q[0], q[2], q[3]], [[u0, v0], [u1, v1], [u0, v1]], mat, Some(inside));
                }
            }
        }
    }

    /// Tabung dari `a` ke `b` (radius r0 -> r1; r1 = 0 menjadi kerucut).
    pub fn tube(&mut self, a: P3, b: P3, r0: f32, r1: f32, seg: usize, mat: Mat, cap: bool) {
        let axis = norm(sub(b, a));
        let ref_ = if axis[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let e1 = norm(cross(axis, ref_));
        let e2 = cross(axis, e1);
        let ring = |c: P3, r: f32, i: usize| -> P3 {
            let t = i as f32 / seg as f32 * std::f32::consts::TAU;
            add(c, add(mul(e1, t.cos() * r), mul(e2, t.sin() * r)))
        };
        let inside = self.world(mul(add(a, b), 0.5));
        let len = dot(sub(b, a), sub(b, a)).sqrt() * self.scale;
        let circ = (r0.max(r1) * std::f32::consts::TAU * self.scale).max(0.3);
        for i in 0..seg {
            let q = [self.world(ring(a, r0, i)), self.world(ring(a, r0, i + 1)), self.world(ring(b, r1, i + 1)), self.world(ring(b, r1, i))];
            let (u0, u1) = (i as f32 / seg as f32 * circ, (i + 1) as f32 / seg as f32 * circ);
            self.tri_world([q[0], q[1], q[2]], [[u0, len], [u1, len], [u1, 0.0]], mat, Some(inside));
            if r1 > 0.0 {
                self.tri_world([q[0], q[2], q[3]], [[u0, len], [u1, 0.0], [u0, 0.0]], mat, Some(inside));
                if cap {
                    let (c, p, q2) = (self.world(b), self.world(ring(b, r1, i)), self.world(ring(b, r1, i + 1)));
                    self.tri_world([c, p, q2], [[0.0, 0.0], [r1, 0.0], [r1, r1]], mat, Some(inside));
                }
            }
        }
    }
}
