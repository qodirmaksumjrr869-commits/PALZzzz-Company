use macroquad::prelude::Color;

#[derive(Clone, Copy, Debug)]
pub struct Atmosphere {
    pub ceiling: [u8; 3],
    pub floor: [u8; 3],
    pub fog: [u8; 3],
    pub fog_density: f32,
    pub ambient: f32,
    pub walls: [[u8; 3]; 4],
    /// 0 = interior (pesawat), 1 Mars, 2 Venus, 3 Mercury, 4 Titan, 5 Neptune, 6 Uranus (luar ruangan, ada langit)
    pub theme: u8,
}

pub fn rgb(c: [u8; 3]) -> Color {
    Color::from_rgba(c[0], c[1], c[2], 255)
}

pub fn fog_factor(dist: f32, density: f32) -> f32 {
    (1.0 - (-density * dist).exp()).clamp(0.0, 0.95)
}

/// Warna akhir: cahaya (bright) dikalikan warna dasar, lalu dicampur kabut.
pub fn shade(base: [u8; 3], bright: f32, fog: [u8; 3], fogt: f32) -> Color {
    let b = bright.clamp(0.0, 1.25);
    let mut c = [0.0f32; 3];
    for i in 0..3 {
        let lit = base[i] as f32 * b;
        let fogc = fog[i] as f32 * 0.75 * b.max(0.5);
        c[i] = (lit * (1.0 - fogt) + fogc * fogt).clamp(0.0, 255.0);
    }
    Color::from_rgba(c[0] as u8, c[1] as u8, c[2] as u8, 255)
}

/// Kecerahan pada jarak tertentu. `cone` = |posisi horizontal layar| (0 tengah, 1 tepi).
pub fn brightness(dist: f32, atm: &Atmosphere, torch: bool, range: f32, cone: f32, flicker: f32) -> f32 {
    let amb = atm.ambient * flicker / (1.0 + dist * 0.10);
    let mut t = 0.0;
    if torch {
        let fall = (1.0 - dist / range.max(1.0)).max(0.0);
        let c = (1.0 - cone / 0.95).clamp(0.0, 1.0);
        t = fall * fall * (0.25 + 0.75 * c) * 1.1;
    }
    (amb + t).min(1.2)
}
