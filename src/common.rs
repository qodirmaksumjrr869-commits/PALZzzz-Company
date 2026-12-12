//! Tipe dan fungsi umum: vektor 2D yang bisa diserialisasi, RNG deterministik, format teks.
use serde::{Deserialize, Serialize};
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct V2 {
    pub x: f32,
    pub y: f32,
}

impl V2 {
    pub const ZERO: V2 = V2 { x: 0.0, y: 0.0 };
    pub fn new(x: f32, y: f32) -> V2 {
        V2 { x, y }
    }
    pub fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    pub fn dist(self, o: V2) -> f32 {
        (self - o).len()
    }
    pub fn dot(self, o: V2) -> f32 {
        self.x * o.x + self.y * o.y
    }
    pub fn norm(self) -> V2 {
        let l = self.len();
        if l < 1e-5 {
            V2::ZERO
        } else {
            V2::new(self.x / l, self.y / l)
        }
    }
    pub fn from_angle(a: f32) -> V2 {
        V2::new(a.cos(), a.sin())
    }
}

impl Add for V2 {
    type Output = V2;
    fn add(self, o: V2) -> V2 {
        V2::new(self.x + o.x, self.y + o.y)
    }
}
impl Sub for V2 {
    type Output = V2;
    fn sub(self, o: V2) -> V2 {
        V2::new(self.x - o.x, self.y - o.y)
    }
}
impl Mul<f32> for V2 {
    type Output = V2;
    fn mul(self, k: f32) -> V2 {
        V2::new(self.x * k, self.y * k)
    }
}

/// RNG xorshift32 sederhana dan deterministik (aman untuk disimpan/disinkronkan).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rng(pub u32);

impl Rng {
    pub fn new(seed: u32) -> Rng {
        Rng(if seed == 0 { 0x9E37_79B9 } else { seed })
    }
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
    /// float 0..1
    pub fn f(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn int(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u32() as usize) % n
        }
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
}

pub fn seed_now() -> u32 {
    use std::time::{SystemTime, UNIX_EPOCH};
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => (d.as_nanos() as u32) ^ (d.as_secs() as u32).wrapping_mul(2654435761),
        Err(_) => 12345,
    }
}

/// 1500 -> "1.500 CR"
pub fn fmt_cr(v: i64) -> String {
    let neg = v < 0;
    let s = v.abs().to_string();
    let mut out = String::new();
    let n = s.len();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (n - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    format!("{}{} CR", if neg { "-" } else { "" }, out)
}

/// Waktu game (detik) -> "Hari 1 08:30". Game dimulai pukul 08:00.
pub fn clock_text(t: f64) -> String {
    let s = (t as i64) + 8 * 3600;
    let day = s / 86400 + 1;
    let h = (s % 86400) / 3600;
    let m = (s % 3600) / 60;
    format!("Hari {} {:02}:{:02}", day, h, m)
}

/// Durasi (detik game) -> "01:59"
pub fn dur_text(secs: f64) -> String {
    let s = secs.max(0.0) as i64;
    format!("{:02}:{:02}", s / 3600, (s % 3600) / 60)
}

pub fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let t: String = s.chars().take(max.saturating_sub(2)).collect();
        format!("{}..", t)
    }
}

pub fn angle_diff(a: f32, b: f32) -> f32 {
    let mut d = a - b;
    while d > std::f32::consts::PI {
        d -= 2.0 * std::f32::consts::PI;
    }
    while d < -std::f32::consts::PI {
        d += 2.0 * std::f32::consts::PI;
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fmt_credits() {
        assert_eq!(fmt_cr(1500), "1.500 CR");
        assert_eq!(fmt_cr(25000), "25.000 CR");
        assert_eq!(fmt_cr(7), "7 CR");
        assert_eq!(fmt_cr(-1200), "-1.200 CR");
    }
    #[test]
    fn rng_range() {
        let mut r = Rng::new(5);
        for _ in 0..1000 {
            let v = r.f();
            assert!((0.0..1.0).contains(&v));
        }
    }
}
