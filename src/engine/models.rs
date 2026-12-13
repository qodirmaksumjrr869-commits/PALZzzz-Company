//! Model low-poly orisinal bertekstur pixel art: alien, awak, barang, dan perabot pesawat.
use super::mesh::{Builder, P3};
use super::raster::*;
use std::f32::consts::PI;

pub const SHAPES: u8 = 13;
pub const S_CRATE: u8 = 5;
pub const S_CRYSTAL: u8 = 9;
pub const S_JAR: u8 = 10;
pub const S_MEDKIT: u8 = 11;
pub const S_CANISTER: u8 = 12;

pub fn mat(col: [u8; 3], tex: u8) -> Mat {
    Mat { col, tex, emissive: false, outline: false }
}
pub fn glow(col: [u8; 3]) -> Mat {
    Mat { col, tex: T_FLAT, emissive: true, outline: false }
}
fn skin(col: [u8; 3], tex: u8) -> Mat {
    Mat { col, tex, emissive: false, outline: true }
}
fn light(col: [u8; 3]) -> Mat {
    Mat { col, tex: T_FLAT, emissive: true, outline: true }
}
/// Pose animasi satu makhluk pada frame ini.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// fase langkah (radian); berasal dari jarak tempuh sehingga kaki tidak "meluncur"
    pub walk: f32,
    /// 0 = diam, 1 = berlari penuh
    pub amt: f32,
    /// 0..1 puncak gerakan menyerang (menerkam, rahang terbuka)
    pub atk: f32,
    /// 0..1 kilat saat terkena pukulan
    pub hurt: f32,
}

fn mix_col(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

pub fn tint(c: [u8; 3], m: f32) -> [u8; 3] {
    [
        (c[0] as f32 * m).clamp(0.0, 255.0) as u8,
        (c[1] as f32 * m).clamp(0.0, 255.0) as u8,
        (c[2] as f32 * m).clamp(0.0, 255.0) as u8,
    ]
}

/// Anggota badan dua ruas.
fn leg(b: &mut Builder, a: P3, knee: P3, foot: P3, r: f32, m: Mat) {
    b.tube(a, knee, r, r * 0.75, 5, m, true);
    b.tube(knee, foot, r * 0.75, r * 0.4, 5, m, false);
}

fn tentacle(b: &mut Builder, base: P3, dir: P3, len: f32, r: f32, m: Mat, t: f32, ph: f32, amp: f32) {
    let segs = 4;
    let at = |k: usize| -> P3 {
        let f = k as f32 / segs as f32;
        let w = (t * 2.2 + ph + f * 3.0).sin() * amp * f;
        let w2 = (t * 1.7 + ph * 1.3 + f * 2.5).cos() * amp * f;
        [base[0] + dir[0] * len * f + w, base[1] + dir[1] * len * f, base[2] + dir[2] * len * f + w2]
    };
    for k in 0..segs {
        let r0 = r * (1.0 - 0.18 * k as f32);
        b.tube(at(k), at(k + 1), r0, r0 - r * 0.18, 5, m, false);
    }
}

/// Bangun model `shape` di posisi yang sudah diatur `Builder::place`.
/// Tinggi model sekitar 0..1, menghadap +z.
pub fn build(shape: u8, color: [u8; 3], eye: [u8; 3], t: f32, p: f32, blink: bool, b: &mut Builder) {
    let idle = Pose { walk: t * 4.5 + p, amt: 0.0, atk: 0.0, hurt: 0.0 };
    build_pose(shape, color, eye, t, p, blink, &idle, b);
}

/// Seperti `build`, tetapi dengan pose animasi (berjalan, menyerang, terkena pukul).
#[allow(clippy::too_many_arguments)]
pub fn build_pose(shape: u8, color: [u8; 3], eye: [u8; 3], t: f32, p: f32, blink: bool, pose: &Pose, b: &mut Builder) {
    let w = pose.walk;
    let g = pose.amt;
    let atk = pose.atk;
    let color = if pose.hurt > 0.0 { mix_col(color, [255, 255, 255], (pose.hurt * 0.75).min(0.75)) } else { color };
    let base = skin(color, T_SPOTS);
    let dark = skin(tint(color, 0.55), T_SKIN);
    let pale = skin(tint(color, 1.35), T_SKIN);
    let eyes = if blink { skin(tint(color, 0.4), T_FLAT) } else { light(eye) };
    let bio = light(eye);
    let tooth = skin([232, 224, 196], T_FLAT);
    let maw = skin([70, 16, 22], T_SKIN);
    match shape {
        0 => {
            // Grazer: herbivora gemuk berkaki empat, bersirip punggung dan berantena
            let br = 1.0 + 0.04 * (t * 3.0 + p).sin();
            b.ell([0.0, 0.40 * br, -0.03], [0.30, 0.23 * br, 0.34], base);
            b.ell([0.0, 0.30, 0.0], [0.24, 0.14, 0.27], pale);
            b.ell([0.0, 0.44, 0.31], [0.18, 0.15, 0.15], dark);
            for sd in [-1.0f32, 1.0] {
                b.ell([sd * 0.085, 0.51, 0.42], [0.048, 0.055, 0.035], eyes);
                let sway = (t * 2.0 + p + sd).sin() * 0.07;
                b.tube([sd * 0.07, 0.56, 0.30], [sd * 0.17 + sway, 0.83, 0.34], 0.022, 0.012, 4, dark, false);
                b.ell([sd * 0.17 + sway, 0.85, 0.34], [0.045, 0.045, 0.045], bio);
                b.tube([sd * 0.06, 0.40, 0.44], [sd * 0.09, 0.30, 0.50], 0.025, 0.0, 4, tooth, false);
            }
            for k in 0..4 {
                let z = 0.12 - k as f32 * 0.13;
                b.tube([0.0, 0.58, z], [0.0, 0.73 - k as f32 * 0.025, z - 0.07], 0.05, 0.0, 4, dark, false);
            }
            for (i, (lx, lz)) in [(-0.19f32, 0.17f32), (0.19, 0.17), (-0.19, -0.2), (0.19, -0.2)].iter().enumerate() {
                let off = (w + i as f32 * 1.57).sin() * 0.06 * g;
                leg(b, [*lx, 0.3, *lz], [lx * 1.25, 0.16 + off.max(0.0), lz + off], [lx * 1.2, 0.0, lz + off], 0.075, dark);
            }
        }
        1 => {
            // Stalker: jangkung, kepala memanjang ke belakang, cakar panjang, ekor
            b.ell([0.0, 0.57, 0.02], [0.14, 0.20, 0.11], base);
            b.ell([0.0, 0.40, -0.02], [0.08, 0.12, 0.07], dark);
            b.ell([0.0, 0.81, 0.08], [0.095, 0.095, 0.11], base);
            b.tube([0.0, 0.86, 0.05], [0.0, 1.03, -0.24], 0.085, 0.0, 6, dark, false);
            b.ell([0.0, 0.74 - atk * 0.03, 0.16], [0.06, 0.04 + atk * 0.05, 0.06], maw);
            for k in 0..3 {
                let x = -0.035 + k as f32 * 0.035;
                b.tube([x, 0.765, 0.205], [x, 0.725, 0.21], 0.012, 0.0, 3, tooth, false);
            }
            for sd in [-1.0f32, 1.0] {
                b.ell([sd * 0.048, 0.83, 0.175], [0.028, 0.022, 0.02], eyes);
                let ph = w + if sd > 0.0 { PI } else { 0.0 };
                let sw = ph.sin() * 0.07 * g;
                let elbow = [sd * 0.25, 0.48 + atk * 0.1, 0.02 + sw + atk * 0.12];
                let hand = [sd * 0.24, 0.29 + atk * 0.2, 0.19 + sw + atk * 0.3];
                leg(b, [sd * 0.13, 0.67, 0.0], elbow, hand, 0.045, dark);
                for f in [-0.035f32, 0.0, 0.035] {
                    b.tube(hand, [hand[0] + f, hand[1] - 0.09, hand[2] + 0.07], 0.012, 0.0, 3, tooth, false);
                }
                let lg = ph.sin() * 0.08 * g;
                leg(b, [sd * 0.08, 0.38, 0.0], [sd * 0.14, 0.24, 0.14 + lg], [sd * 0.11, 0.03, -0.02 + lg], 0.06, dark);
                b.bx([sd * 0.11, 0.02, 0.05 + lg], [0.04, 0.022, 0.08], dark);
                b.tube([sd * 0.09, 0.66, -0.08], [sd * 0.17, 0.82, -0.2], 0.03, 0.0, 4, pale, false);
            }
            let tail = (t * 2.0 + p).sin() * 0.12;
            b.tube([0.0, 0.36, -0.06], [tail * 0.5, 0.22, -0.3], 0.055, 0.03, 5, dark, false);
            b.tube([tail * 0.5, 0.22, -0.3], [tail, 0.3, -0.52], 0.03, 0.0, 5, dark, false);
        }
        2 => {
            // Lurker: artropoda berkaki enam, cangkang bertulang, capit besar
            b.ell([0.0, 0.29, -0.04], [0.26, 0.15, 0.25], base);
            b.ell([0.0, 0.36, -0.08], [0.20, 0.12, 0.19], dark);
            for k in 0..3 {
                let z = 0.06 - k as f32 * 0.11;
                b.tube([0.0, 0.43, z], [0.0, 0.56, z - 0.05], 0.035, 0.0, 4, tooth, false);
            }
            b.ell([0.0, 0.25, 0.2], [0.1, 0.07 + atk * 0.05, 0.07], maw);
            for (ex, ey) in [(-0.07f32, 0.35f32), (0.07, 0.35), (-0.14, 0.32), (0.14, 0.32)] {
                b.ell([ex, ey, 0.19], [0.032, 0.032, 0.028], eyes);
            }
            for sd in [-1.0f32, 1.0] {
                b.tube([sd * 0.05, 0.22, 0.25], [sd * 0.02, 0.14, 0.31], 0.022, 0.0, 4, tooth, false);
                let snap = ((t * 2.5 + p + sd).sin() * 0.5 + 0.5) * 0.06 + atk * 0.2;
                leg(b, [sd * 0.19, 0.28, 0.1], [sd * 0.36, 0.34, 0.2], [sd * 0.31, 0.27, 0.34], 0.06, base);
                b.ell([sd * 0.31, 0.27, 0.36], [0.08, 0.065, 0.09], pale);
                b.tube([sd * 0.27, 0.3, 0.4], [sd * (0.27 - snap), 0.32, 0.55], 0.038, 0.0, 4, dark, false);
                b.tube([sd * 0.36, 0.25, 0.4], [sd * (0.33 + snap), 0.22, 0.55], 0.038, 0.0, 4, dark, false);
                for i in 0..3 {
                    let z = -0.2 + i as f32 * 0.14;
                    let sw = (w + i as f32 * 2.0 + sd).sin() * 0.07 * g;
                    leg(b, [sd * 0.2, 0.28, z], [sd * 0.4, 0.45, z], [sd * 0.48, 0.0, z + sw], 0.034, dark);
                }
            }
        }
        3 => {
            // Boss: raksasa bertentakel dengan mahkota tanduk dan mulut bergigi
            let br = 1.0 + 0.03 * (t * 2.0 + p).sin();
            b.ell([0.0, 0.52, -0.02], [0.32, 0.30 * br, 0.28], dark);
            b.ell([0.0, 0.76, 0.04], [0.27, 0.21 * br, 0.23], base);
            b.ell([0.0, 0.58, 0.22], [0.19, 0.105 + atk * 0.08, 0.09], maw);
            for k in 0..6 {
                let x = -0.14 + k as f32 * 0.056;
                b.tube([x, 0.66, 0.29], [x, 0.585, 0.31], 0.018, 0.0, 3, tooth, false);
                b.tube([x, 0.495 - atk * 0.06, 0.29], [x, 0.565 - atk * 0.04, 0.31], 0.018, 0.0, 3, tooth, false);
            }
            for sd in [-1.0f32, 1.0] {
                b.ell([sd * 0.12, 0.79, 0.23], [0.072, 0.06, 0.045], eyes);
                b.ell([sd * 0.12, 0.79, 0.275], [0.022, 0.04, 0.012], skin([20, 6, 10], T_FLAT));
                b.ell([sd * 0.235, 0.71, 0.17], [0.032, 0.032, 0.032], eyes);
                for k in 0..3 {
                    let x = sd * (0.08 + k as f32 * 0.085);
                    b.tube([x, 0.89 - k as f32 * 0.04, -0.02], [x * 1.55, 1.12 - k as f32 * 0.07, -0.1], 0.038, 0.0, 4, pale, false);
                }
                b.ell([sd * 0.3, 0.6, 0.06], [0.07, 0.07, 0.07], bio);
                let sw = (t * 2.0 + p + sd).sin() * 0.06;
                let hy = 0.3 + sw + atk * 0.35;
                let hz = 0.32 + atk * 0.25;
                leg(b, [sd * 0.28, 0.66, 0.02], [sd * 0.5, 0.55 + atk * 0.15, 0.12 + atk * 0.1], [sd * 0.45, hy, hz], 0.085, base);
                for f in [-0.05f32, 0.05] {
                    b.tube([sd * 0.45, hy, hz], [sd * 0.45 + f, hy - 0.14, hz + 0.08], 0.028, 0.0, 4, tooth, false);
                }
            }
            for i in 0..6 {
                let a = i as f32 * PI / 3.0 + 0.3;
                tentacle(b, [a.cos() * 0.19, 0.33, a.sin() * 0.19], [a.cos() * 0.55, -0.68, a.sin() * 0.55], 0.48, 0.078, dark, t, p + i as f32, 0.08 + 0.07 * g);
            }
        }
        4 => {
            // Floater: ubur-ubur bersayap dengan inti bercahaya
            let pulse = 1.0 + 0.08 * (t * 2.2 + p).sin();
            b.ell([0.0, 0.80, 0.0], [0.24 * pulse, 0.17, 0.24 * pulse], base);
            b.ell([0.0, 0.69, 0.0], [0.27 * pulse, 0.045, 0.27 * pulse], pale);
            b.ell([0.0, 0.74, 0.21 * pulse], [0.075, 0.075, 0.05], eyes);
            for sd in [-1.0f32, 1.0] {
                let flap = (t * (3.0 + 5.0 * g) + p).sin() * 0.14;
                b.quad([[sd * 0.2, 0.78, 0.08], [sd * 0.56, 0.84 + flap, -0.08], [sd * 0.46, 0.66 + flap, -0.2], [sd * 0.2, 0.68, -0.08]], 2.0, 1.0, pale);
                b.ell([sd * 0.11, 0.88, 0.17], [0.028, 0.028, 0.028], bio);
            }
            for i in 0..6 {
                let a = i as f32 * PI / 3.0;
                tentacle(b, [a.cos() * 0.15, 0.66, a.sin() * 0.15], [0.0, -1.0, 0.0], 0.52, 0.032, dark, t, p + i as f32, 0.09 + atk * 0.12);
            }
        }
        S_CRATE => {
            // Rongsokan berharga: peti logam dengan roda gigi
            b.bx([0.0, 0.26, 0.0], [0.36, 0.26, 0.27], skin([120, 112, 96], T_METAL));
            b.bx([0.0, 0.55, 0.0], [0.39, 0.05, 0.3], skin(color, T_HAZARD));
            b.tube([-0.12, 0.62, 0.0], [-0.12, 0.72, 0.0], 0.11, 0.11, 7, skin([168, 110, 60], T_METAL), true);
            b.bx([0.16, 0.66, 0.02], [0.09, 0.06, 0.09], skin([90, 96, 104], T_METAL));
            b.ell([0.0, 0.36, 0.28], [0.06, 0.06, 0.03], light(color));
        }
        S_CRYSTAL => {
            b.ell([0.0, 0.08, 0.0], [0.34, 0.1, 0.28], skin([88, 76, 70], T_ROCK));
            for (x, h, lean, r) in [(0.0f32, 0.82f32, 0.04f32, 0.12f32), (-0.2, 0.55, -0.16, 0.09), (0.22, 0.48, 0.18, 0.085), (0.05, 0.38, 0.1, 0.07)] {
                b.tube([x, 0.06, 0.0], [x + lean, h, 0.03], r, 0.0, 5, light(color), false);
            }
        }
        S_JAR => {
            // tabung sampel berisi organ alien
            b.tube([0.0, 0.0, 0.0], [0.0, 0.1, 0.0], 0.24, 0.24, 8, skin([92, 96, 102], T_METAL), true);
            let bob = (t * 2.0 + p).sin() * 0.03;
            b.ell([0.0, 0.33 + bob, 0.0], [0.16, 0.19, 0.16], light(color));
            for i in 0..4 {
                let a = i as f32 * PI * 0.5 + 0.4;
                b.tube([a.cos() * 0.21, 0.1, a.sin() * 0.21], [a.cos() * 0.21, 0.6, a.sin() * 0.21], 0.018, 0.018, 4, skin([170, 200, 210], T_FLAT), false);
            }
            b.tube([0.0, 0.6, 0.0], [0.0, 0.7, 0.0], 0.24, 0.17, 8, skin([92, 96, 102], T_METAL), true);
        }
        S_MEDKIT => {
            b.bx([0.0, 0.22, 0.0], [0.34, 0.22, 0.18], skin([214, 214, 206], T_SKIN));
            b.bx([0.0, 0.23, 0.185], [0.12, 0.038, 0.008], light([220, 50, 50]));
            b.bx([0.0, 0.23, 0.185], [0.038, 0.12, 0.008], light([220, 50, 50]));
            b.bx([0.0, 0.49, 0.0], [0.12, 0.03, 0.04], skin([60, 60, 66], T_FLAT));
        }
        S_CANISTER => {
            b.tube([0.0, 0.0, 0.0], [0.0, 0.55, 0.0], 0.17, 0.17, 9, skin([50, 150, 190], T_METAL), true);
            b.tube([0.0, 0.55, 0.0], [0.0, 0.66, 0.0], 0.17, 0.06, 9, skin([180, 186, 192], T_METAL), true);
            b.bx([0.0, 0.7, 0.0], [0.09, 0.03, 0.03], skin([200, 60, 50], T_FLAT));
            b.bx([0.0, 0.3, 0.172], [0.08, 0.09, 0.006], light(color));
        }
        20 => {
            // penjaga toko yang keluar dari tokonya (mengejar / kembali / mengundurkan diri)
            let fx = StationFx { shop_anger: 1.0, shop_variant: eye[0], ..StationFx::default() };
            merchant(t, &fx, w, g.max(0.4), b);
        }
        6 => {
            // Terminal CRT di meja
            b.bx([0.0, 0.22, 0.0], [0.4, 0.22, 0.2], mat([84, 78, 66], T_METAL));
            b.bx([0.0, 0.66, -0.02], [0.3, 0.22, 0.16], mat([150, 140, 112], T_SKIN));
            b.bx([0.0, 0.67, 0.145], [0.23, 0.16, 0.008], mat(color, T_SCREEN));
            b.bx([0.0, 0.46, 0.24], [0.24, 0.022, 0.08], mat([60, 58, 52], T_GRATE));
            b.ell([0.25, 0.9, 0.0], [0.04, 0.04, 0.04], glow([255, 90, 40]));
        }
        7 => {
            // Loker
            for x in [-0.27f32, 0.0, 0.27] {
                b.bx([x, 0.52, -0.05], [0.128, 0.52, 0.16], mat(color, T_METAL));
                b.bx([x, 0.78, 0.115], [0.07, 0.045, 0.006], mat([40, 40, 44], T_GRATE));
                b.bx([x + 0.07, 0.52, 0.12], [0.014, 0.07, 0.012], mat([200, 200, 190], T_FLAT));
            }
        }
        _ => {
            // Awak: baju pelindung berhelm kubah dengan lampu kepala
            let suit = skin(color, T_SKIN);
            b.ell([0.0, 0.52, 0.0], [0.19, 0.23, 0.14], suit);
            b.bx([0.0, 0.54, -0.18], [0.14, 0.19, 0.07], skin([92, 96, 104], T_METAL));
            b.tube([0.0, 0.7, 0.0], [0.0, 0.76, 0.0], 0.12, 0.12, 8, skin([60, 62, 70], T_METAL), false);
            b.ell([0.0, 0.87, 0.0], [0.16, 0.14, 0.16], suit);
            b.bx([0.0, 0.87, 0.145], [0.1, 0.055, 0.025], light([120, 230, 220]));
            b.ell([0.11, 0.98, 0.07], [0.03, 0.03, 0.03], light([255, 240, 190]));
            for sd in [-1.0f32, 1.0] {
                let sw = (w + if sd > 0.0 { PI } else { 0.0 }).sin() * 0.07 * g;
                leg(b, [sd * 0.19, 0.66, 0.0], [sd * 0.27, 0.48, sw * 0.5], [sd * 0.27, 0.32, sw], 0.06, suit);
                leg(b, [sd * 0.09, 0.34, 0.0], [sd * 0.1, 0.18, sw * 0.6], [sd * 0.1, 0.04, -sw], 0.078, suit);
                b.bx([sd * 0.1, 0.035, 0.03 - sw], [0.065, 0.035, 0.1], skin([52, 44, 40], T_SKIN));
            }
        }
    }
}

/// Perabot stasiun di pesawat (huruf stasiun), menghadap +z.
/// Keadaan dinamis perabot stasiun (tuas kokpit, penjaga toko).
#[derive(Clone, Copy, Debug, Default)]
pub struct StationFx {
    /// 0..1 tuas kokpit (0 = ditarik, 1 = didorong penuh)
    pub lever: f32,
    /// 0..1 kemarahan penjaga toko
    pub shop_anger: f32,
    /// 0..1 progres pukulan ke meja (0 = tidak memukul)
    pub shop_slam: f32,
    /// penjaga sedang tidak di tempat
    pub shop_away: bool,
    /// arah pandang bola mata (-1..1)
    pub shop_look: [f32; 2],
    /// jenis alien penjaga toko (0..4)
    pub shop_variant: u8,
    /// 0..1 bukaan pintu keluar pesawat
    pub door: f32,
}

pub fn build_station(c: char, t: f32, b: &mut Builder) {
    build_station_fx(c, t, &StationFx::default(), b);
}

pub fn build_station_fx(c: char, t: f32, fx: &StationFx, b: &mut Builder) {
    let steel = mat([104, 108, 112], T_METAL);
    let dark = mat([52, 52, 56], T_METAL);
    let wood = mat([128, 86, 52], T_WOOD);
    match c {
        'P' => {
            // pintu keluar: kusen, daun pintu geser, lampu status
            let open = (fx.door * 2.0).clamp(0.0, 1.0);
            b.bx([0.0, 0.9, -0.14], [0.5, 0.9, 0.04], dark);
            b.bx([0.0, 0.86, -0.09], [0.38, 0.8, 0.012], glow([255, 190, 90]));
            b.bx([-0.76 * open, 0.86, -0.06], [0.38, 0.8, 0.02], steel);
            b.bx([-0.76 * open, 1.2, -0.035], [0.14, 0.1, 0.006], glow([150, 215, 255]));
            b.bx([0.0, 1.82, -0.07], [0.42, 0.05, 0.03], glow(if open > 0.5 { [70, 255, 110] } else { [255, 70, 60] }));
        }
        'C' => {
            // konsol kokpit, dua layar, tuas, dan kursi
            b.bx([0.0, 0.24, -0.1], [0.8, 0.24, 0.2], steel);
            b.bx([0.0, 0.5, -0.02], [0.82, 0.02, 0.28], dark);
            for x in [-0.45f32, 0.45] {
                b.bx([x, 0.76, -0.2], [0.3, 0.22, 0.05], dark);
                b.bx([x, 0.76, -0.145], [0.25, 0.17, 0.006], mat([90, 255, 140], T_SCREEN));
            }
            for i in 0..7 {
                let on = ((t * 2.0) as i32 + i * 3) % 4 != 0;
                b.bx([-0.3 + i as f32 * 0.1, 0.53, 0.12], [0.028, 0.012, 0.028], glow(if on { [255, 150, 40] } else { [90, 40, 20] }));
            }
            // tuas: ditarik ke arah pemain saat diam, didorong ke depan saat terbang/mendarat
            let lv = fx.lever.clamp(0.0, 1.0);
            let ang = 0.45 - lv * 1.0;
            let tip = [0.0, 0.52 + 0.29 * ang.cos(), 0.02 + 0.29 * ang.sin()];
            b.tube([0.0, 0.52, 0.02], tip, 0.025, 0.025, 6, steel, false);
            b.ell([tip[0], tip[1] + 0.02, tip[2]], [0.055, 0.055, 0.055], glow(if lv > 0.5 { [255, 130, 50] } else { [220, 60, 50] }));
            b.bx([0.0, 0.515, 0.02], [0.05, 0.012, 0.05], dark);
            if lv > 0.5 {
                b.bx([0.0, 0.53, 0.2], [0.2, 0.012, 0.02], glow([90, 255, 140]));
            }
        }
        'G' => {
            for y in [0.08f32, 0.52, 0.96] {
                b.bx([0.0, y, -0.08], [0.72, 0.025, 0.2], steel);
            }
            for x in [-0.72f32, 0.72] {
                b.bx([x, 0.6, -0.08], [0.03, 0.6, 0.2], dark);
            }
            for (x, y, s) in [(-0.42f32, 0.25f32, 0.16f32), (0.02, 0.22, 0.13), (0.42, 0.27, 0.17), (-0.3, 0.68, 0.13), (0.3, 0.7, 0.15), (-0.02, 1.09, 0.11)] {
                b.bx([x, y, -0.06], [s, s, s * 0.9], wood);
                b.bx([x, y, s * 0.9 - 0.055], [s * 0.3, s * 0.3, 0.006], mat([214, 140, 40], T_HAZARD));
            }
        }
        'F' => {
            // kompor dengan wajan dan panci
            b.bx([0.0, 0.25, -0.05], [0.7, 0.25, 0.22], steel);
            b.bx([0.0, 0.51, -0.05], [0.74, 0.015, 0.24], dark);
            for x in [-0.34f32, 0.34] {
                let f = 0.04 + (t * 9.0 + x * 7.0).sin().abs() * 0.03;
                b.tube([x, 0.525, 0.0], [x, 0.525 + f, 0.0], 0.11, 0.06, 7, glow([80, 160, 255]), false);
            }
            b.tube([-0.34, 0.58, 0.0], [-0.34, 0.63, 0.0], 0.17, 0.2, 9, dark, true);
            b.ell([-0.34, 0.64, 0.0], [0.13, 0.025, 0.11], mat([196, 90, 60], T_SPOTS));
            b.bx([-0.34, 0.62, 0.27], [0.025, 0.014, 0.1], wood);
            b.tube([0.34, 0.58, 0.0], [0.34, 0.84, 0.0], 0.17, 0.17, 9, steel, true);
            b.ell([0.34, 0.85, 0.0], [0.14, 0.035, 0.14], mat([236, 190, 70], T_SPOTS));
            b.bx([0.0, 1.32, -0.16], [0.72, 0.16, 0.16], dark);
            b.tube([0.0, 1.45, -0.2], [0.0, 1.9, -0.2], 0.13, 0.13, 8, steel, false);
        }
        'B' => {
            b.bx([0.0, 0.46, -0.05], [0.72, 0.03, 0.22], mat([196, 200, 196], T_GRATE));
            for x in [-0.66f32, 0.66] {
                b.bx([x, 0.22, -0.05], [0.04, 0.22, 0.18], dark);
            }
            for (i, col) in [[90u8, 255, 150], [220, 90, 255], [255, 170, 50], [80, 200, 255]].iter().enumerate() {
                let x = -0.5 + i as f32 * 0.33;
                let h = 0.12 + (i % 2) as f32 * 0.09;
                b.tube([x, 0.49, 0.0], [x, 0.49 + h, 0.0], 0.09, 0.03, 8, glow(*col), false);
                b.tube([x, 0.49 + h, 0.0], [x, 0.57 + h, 0.0], 0.03, 0.035, 6, mat([200, 220, 230], T_FLAT), false);
            }
            b.tube([0.0, 0.49, -0.2], [0.0, 1.2, -0.2], 0.03, 0.03, 6, steel, false);
            b.tube([0.0, 1.2, -0.2], [0.25, 1.05, 0.05], 0.03, 0.06, 6, steel, true);
        }
        'K' => {
            // meja toko, rak, dan penjaga toko (makhluk orisinal)
            b.bx([0.0, 0.23, 0.12], [0.74, 0.23, 0.14], wood);
            b.bx([0.0, 0.48, 0.14], [0.8, 0.025, 0.18], mat([70, 66, 70], T_METAL));
            if !fx.shop_away {
                merchant(t, fx, 0.0, 0.0, b);
            }
            for y in [0.8f32, 1.15] {
                b.bx([0.0, y, -0.34], [0.74, 0.02, 0.07], wood);
                for i in 0..5 {
                    let x = -0.58 + i as f32 * 0.29;
                    if i == 2 && y < 1.0 {
                        continue;
                    }
                    b.bx([x, y + 0.11, -0.34], [0.09, 0.09 - (i % 3) as f32 * 0.015, 0.06], mat(tint([170, 130, 90], 0.8 + 0.15 * (i % 3) as f32), T_WOOD));
                }
            }
            b.bx([0.0, 1.55, -0.2], [0.66, 0.13, 0.03], mat([120, 40, 34], T_HAZARD));
            b.bx([0.0, 1.55, -0.165], [0.5, 0.075, 0.006], mat([255, 196, 90], T_SCREEN));
            b.tube([0.48, 0.5, 0.16], [0.48, 0.72, 0.16], 0.09, 0.09, 8, mat([170, 210, 220], T_SPOTS), true);
        }
        'M' => build(6, [90, 255, 130], [255, 255, 255], t, 0.0, false, b),
        'E' => {
            // rak baju pelindung
            b.bx([0.0, 1.15, -0.2], [0.7, 0.025, 0.03], steel);
            for (x, col) in [(-0.42f32, [196u8, 150, 40]), (0.0, [60, 130, 130]), (0.42, [150, 70, 50])] {
                b.ell([x, 0.68, -0.16], [0.15, 0.24, 0.09], mat(col, T_SKIN));
                b.ell([x, 1.0, -0.14], [0.11, 0.11, 0.11], mat(col, T_SKIN));
                b.bx([x, 0.99, -0.03], [0.07, 0.035, 0.008], glow([90, 180, 190]));
                for sd in [-1.0f32, 1.0] {
                    b.tube([x + sd * 0.06, 0.48, -0.16], [x + sd * 0.07, 0.1, -0.16], 0.055, 0.05, 5, mat(col, T_SKIN), true);
                }
            }
        }
        'U' => {
            // meja bengkel dengan lengan robot
            b.bx([0.0, 0.28, -0.05], [0.62, 0.28, 0.2], mat([150, 100, 40], T_METAL));
            b.bx([0.0, 0.58, -0.05], [0.66, 0.02, 0.23], dark);
            let a = (t * 1.3).sin() * 0.18;
            b.tube([-0.4, 0.6, -0.1], [-0.3, 1.1, -0.1], 0.06, 0.045, 6, steel, true);
            b.tube([-0.3, 1.1, -0.1], [0.05 + a, 0.98, 0.0], 0.045, 0.035, 6, steel, true);
            b.tube([0.05 + a, 0.98, 0.0], [0.08 + a, 0.76, 0.02], 0.02, 0.0, 4, glow([255, 140, 40]), false);
            b.bx([0.2, 0.66, 0.0], [0.14, 0.06, 0.1], steel);
        }
        'R' => {
            // ranjang susun
            for x in [-0.68f32, 0.68] {
                b.bx([x, 0.68, -0.05], [0.035, 0.68, 0.22], dark);
            }
            for y in [0.22f32, 0.9] {
                b.bx([0.0, y, -0.05], [0.66, 0.04, 0.22], steel);
                b.bx([0.0, y + 0.09, -0.05], [0.62, 0.055, 0.2], mat([86, 116, 90], T_SKIN));
                b.bx([-0.44, y + 0.17, -0.05], [0.15, 0.04, 0.15], mat([214, 206, 184], T_SKIN));
            }
        }
        _ => {}
    }
}

/// Penjaga toko: makhluk bermata bola (jumlah dan warna berbeda tiap jenis) memakai celemek dan topi las.
/// `walk`/`amt` hanya dipakai saat ia berjalan keluar dari tokonya.
fn merchant(t: f32, fx: &StationFx, walk: f32, amt: f32, b: &mut Builder) {
    let variants: [[u8; 3]; 5] = [[96, 150, 108], [150, 100, 170], [176, 124, 80], [90, 130, 190], [172, 170, 92]];
    let base = variants[(fx.shop_variant % 5) as usize];
    let hide = skin(mix_col(base, [225, 50, 40], fx.shop_anger.clamp(0.0, 1.0) * 0.7), T_SPOTS);
    let apron = skin([86, 60, 44], T_SKIN);
    let bob = (t * 1.6).sin() * 0.015 + if fx.shop_anger > 0.5 { (t * 22.0).sin() * 0.006 } else { 0.0 };
    b.ell([0.0, 0.66 + bob, -0.1], [0.24, 0.24, 0.16], apron);
    b.ell([0.0, 0.98 + bob, -0.08], [0.19, 0.17, 0.16], hide);
    // bola mata: putih + pupil yang mengikuti pemain
    let eyes: Vec<(f32, f32, f32)> = match fx.shop_variant % 5 {
        0 => vec![(-0.085, 1.0, 0.04), (0.085, 1.0, 0.04), (0.0, 1.07, 0.033)],
        1 => vec![(-0.075, 1.02, 0.055), (0.075, 1.02, 0.055)],
        2 => vec![(-0.09, 0.98, 0.035), (0.09, 0.98, 0.035), (-0.045, 1.07, 0.03), (0.045, 1.07, 0.03)],
        3 => vec![(0.0, 1.02, 0.085)],
        _ => vec![(-0.1, 0.98, 0.03), (0.1, 0.98, 0.03), (-0.05, 1.06, 0.03), (0.05, 1.06, 0.03), (0.0, 1.0, 0.035)],
    };
    let iris = if fx.shop_anger > 0.4 { [255, 70, 50] } else { [255, 205, 60] };
    for (x, y, r) in &eyes {
        b.ell([*x, *y + bob, 0.05], [*r, *r, 0.03], light([248, 246, 240]));
        let px = x + fx.shop_look[0].clamp(-1.0, 1.0) * r * 0.45;
        let py = y + bob + fx.shop_look[1].clamp(-1.0, 1.0) * r * 0.35;
        b.ell([px, py, 0.075], [r * 0.58, r * 0.58, 0.012], light(iris));
        b.ell([px, py, 0.085], [r * 0.3, r * 0.3, 0.012], mat([10, 10, 16], T_FLAT));
        if fx.shop_anger > 0.3 {
            // alis marah miring ke dalam
            b.tube([*x - r * 1.1 * x.signum(), *y + bob + r * 1.35, 0.07], [*x + r * 0.9 * x.signum(), *y + bob + r * 0.8, 0.07], 0.012, 0.012, 4, hide, false);
        }
    }
    for i in 0..5 {
        let x = -0.1 + i as f32 * 0.05;
        tentacle(b, [x, 0.91 + bob, 0.06], [x * 0.4, -1.0, 0.15], 0.17, 0.022, hide, t, i as f32, 0.015);
    }
    b.tube([0.0, 1.1 + bob, -0.08], [0.0, 1.2 + bob, -0.1], 0.17, 0.11, 8, skin([70, 74, 82], T_METAL), true);
    // lengan kanan: menggebrak meja saat marah
    let sl = fx.shop_slam.clamp(0.0, 1.0);
    let hand_y = if sl <= 0.0 {
        0.62
    } else if sl < 0.4 {
        0.62 + 0.5 * (sl / 0.4)
    } else if sl < 0.55 {
        1.12 - 0.58 * ((sl - 0.4) / 0.15)
    } else {
        0.54
    };
    let hand = [0.3, hand_y, if sl > 0.0 { 0.2 } else { 0.1 }];
    b.tube([0.2, 0.8 + bob, -0.06], hand, 0.05, 0.045, 6, hide, false);
    b.ell(hand, [0.07, 0.06, 0.07], hide);
    b.tube([-0.2, 0.8 + bob, -0.06], [-0.3, 0.6, 0.08], 0.05, 0.045, 6, hide, false);
    for sd in [-1.0f32, 1.0] {
        if amt > 0.0 {
            // di luar toko: dua kaki yang melangkah bergantian, dengan sepatu bot
            let step = (walk + if sd > 0.0 { std::f32::consts::PI } else { 0.0 }).sin() * amt;
            let up = step.max(0.0) * 0.07;
            let z = -0.08 + step * 0.17;
            leg(b, [sd * 0.12, 0.5, -0.09], [sd * 0.14, 0.27 + up, z * 0.5 + 0.06], [sd * 0.14, 0.07 + up, z], 0.085, hide);
            b.bx([sd * 0.14, 0.04 + up, z + 0.05], [0.075, 0.04, 0.12], skin([52, 44, 40], T_SKIN));
        } else {
            leg(b, [sd * 0.22, 0.76 + bob, -0.08], [sd * 0.36, 0.6, 0.05], [sd * 0.24, 0.53, 0.2], 0.055, hide);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_build_for_all_shapes() {
        for s in 0..SHAPES {
            let mut b = Builder::new(0.5, 0.6);
            build(s, [100, 100, 100], [255, 255, 255], 1.0, 0.5, false, &mut b);
            assert!(!b.tris.is_empty(), "model {} kosong", s);
            for t in &b.tris {
                for p in t.p {
                    assert!(p.iter().all(|v| v.is_finite()));
                    assert!(p[1] > -0.25 && p[1] < 1.3, "model {} di luar tinggi: {}", s, p[1]);
                }
            }
        }
    }

    #[test]
    fn every_station_has_a_prop() {
        for c in ['C', 'G', 'F', 'B', 'K', 'M', 'E', 'U', 'R'] {
            let mut b = Builder::new(0.5, 0.6);
            build_station(c, 1.0, &mut b);
            assert!(!b.tris.is_empty(), "stasiun {} kosong", c);
        }
    }
}
