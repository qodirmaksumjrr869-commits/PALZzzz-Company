//! Teks dengan ukuran font cache yang tetap.
//! Banyak ukuran berbeda membuat atlas huruf macroquad penuh lalu dibuat ulang di tengah frame,
//! sehingga teks berubah menjadi kotak-kotak. Di sini hanya dua ukuran yang di-cache, lalu diskalakan.
use macroquad::prelude::{draw_text_ex, Color, Font, TextDimensions, TextParams};

const SMALL: u16 = 26;
const BIG: u16 = 52;

fn pick(size: f32) -> (u16, f32) {
    let base = if size <= 39.0 { SMALL } else { BIG };
    (base, size / base as f32)
}

pub fn draw_text(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let (font_size, font_scale) = pick(size);
    draw_text_ex(text, x, y, TextParams { font_size, font_scale, color, ..Default::default() });
}

pub fn measure_text(text: &str, font: Option<&Font>, size: u16, scale: f32) -> TextDimensions {
    let (base, s) = pick(size as f32);
    macroquad::prelude::measure_text(text, font, base, s * scale)
}

/// Isi cache huruf sejak awal agar atlas tidak berubah saat bermain.
pub fn warm_up() {
    let ascii: String = (32u8..127).map(|c| c as char).collect();
    for base in [SMALL, BIG] {
        macroquad::prelude::measure_text(&ascii, None, base, 1.0);
    }
}
