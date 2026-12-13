use crate::ui::text::{draw_text};
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub master: f32,
    pub music: f32,
    pub sfx: f32,
    /// 0 rendah, 1 sedang, 2 tinggi
    pub quality: u8,
    pub render_scale: f32,
    pub sensitivity: f32,
    /// sensitivitas kamera vertikal
    pub sens_y: f32,
    /// balik arah vertikal
    pub invert_y: bool,
    /// bidikan otomatis ke alien saat menyerang
    pub auto_aim: bool,
    /// 0 Indonesia, 1 English
    pub language: u8,
    pub control_scale: f32,
    pub last_addr: String,
    pub name: String,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            master: 0.8,
            music: 0.5,
            sfx: 0.8,
            quality: 1,
            render_scale: 0.7,
            sensitivity: 1.0,
            sens_y: 0.8,
            invert_y: false,
            auto_aim: true,
            language: 0,
            control_scale: 1.0,
            last_addr: String::new(),
            name: "Pilot".to_string(),
        }
    }
}

impl Settings {
    /// tinggi gambar 3D dalam piksel (makin kecil = makin ringan dan makin terasa pixel art)
    pub fn render_height(&self) -> usize {
        let h = 180.0 + 240.0 * self.render_scale.clamp(0.2, 1.0);
        (if self.quality == 0 { h * 0.8 } else { h }) as usize
    }
    pub fn particle_count(&self) -> usize {
        match self.quality {
            0 => 0,
            1 => 40,
            _ => 90,
        }
    }
}

pub fn tr(lang: u8, id: &'static str, en: &'static str) -> &'static str {
    if lang == 0 {
        id
    } else {
        en
    }
}

fn stepper(label: &str, value_text: &str, x: f32, y: f32, w: f32, tap: Option<Vec2>) -> i32 {
    let h = u() * 28.0;
    draw_text(label, x, y + h * 0.7, u() * 17.0, WHITE);
    let bw = u() * 34.0;
    let vx = x + w * 0.5;
    let mut r = 0;
    if button(Rect::new(vx, y, bw, h), "-", tap, true) {
        r = -1;
    }
    text_c(value_text, vx + bw + (w * 0.5 - 2.0 * bw) * 0.5, y + h * 0.5, u() * 16.0, c_accent());
    if button(Rect::new(x + w - bw, y, bw, h), "+", tap, true) {
        r = 1;
    }
    r
}

fn adj(v: &mut f32, d: i32, step: f32, lo: f32, hi: f32) {
    if d != 0 {
        *v = (*v + step * d as f32).clamp(lo, hi);
    }
}

/// Menggambar layar pengaturan. Mengembalikan true jika tombol Kembali ditekan.
pub fn draw(s: &mut Settings, tap: Option<Vec2>) -> bool {
    let (area, closed) = frame(tr(s.language, "PENGATURAN", "SETTINGS"), tap);
    let colw = area.w * 0.48;
    let rh = u() * 36.0;
    let x1 = area.x;
    let x2 = area.x + area.w * 0.52;
    let y0 = area.y + u() * 4.0;
    let pct = |v: f32| format!("{}%", (v * 100.0).round() as i32);

    let d = stepper("Master Volume", &pct(s.master), x1, y0, colw, tap);
    adj(&mut s.master, d, 0.1, 0.0, 1.0);
    let d = stepper("Music Volume", &pct(s.music), x1, y0 + rh, colw, tap);
    adj(&mut s.music, d, 0.1, 0.0, 1.0);
    let d = stepper("Sound Effects", &pct(s.sfx), x1, y0 + rh * 2.0, colw, tap);
    adj(&mut s.sfx, d, 0.1, 0.0, 1.0);
    let qn = ["Rendah", "Sedang", "Tinggi"][s.quality.min(2) as usize];
    let d = stepper("Kualitas Grafis", qn, x1, y0 + rh * 3.0, colw, tap);
    if d != 0 {
        s.quality = (s.quality as i32 + d).clamp(0, 2) as u8;
    }
    let d = stepper("Render Scale", &pct(s.render_scale), x2, y0, colw, tap);
    adj(&mut s.render_scale, d, 0.1, 0.2, 1.0);
    let d = stepper("Sensitivitas Horiz.", &format!("{:.1}x", s.sensitivity), x2, y0 + rh, colw, tap);
    adj(&mut s.sensitivity, d, 0.1, 0.3, 3.0);
    let d = stepper("Bahasa", if s.language == 0 { "Indonesia" } else { "English" }, x2, y0 + rh * 2.0, colw, tap);
    if d != 0 {
        s.language = if s.language == 0 { 1 } else { 0 };
    }
    let d = stepper("Ukuran Kontrol", &format!("{:.1}x", s.control_scale), x2, y0 + rh * 3.0, colw, tap);
    adj(&mut s.control_scale, d, 0.1, 0.6, 1.6);

    let d = stepper("Sensitivitas Vert.", &format!("{:.1}x", s.sens_y), x1, y0 + rh * 4.0, colw, tap);
    adj(&mut s.sens_y, d, 0.1, 0.3, 3.0);
    let d = stepper("Balik Vertikal", if s.invert_y { "Ya" } else { "Tidak" }, x2, y0 + rh * 4.0, colw, tap);
    if d != 0 {
        s.invert_y = !s.invert_y;
    }
    let d = stepper("Auto Aim", if s.auto_aim { "Nyala" } else { "Mati" }, x1, y0 + rh * 5.0, colw, tap);
    if d != 0 {
        s.auto_aim = !s.auto_aim;
    }

    // nickname: tombol - + untuk memilih, atau ketik langsung (keyboard)
    const NICKS: [&str; 16] = ["Pilot", "Kapten", "Navigator", "Teknisi", "Penjelajah", "Pemburu", "Ranger", "Montir", "Astro", "Nova", "Comet", "Orion", "Zeta", "Rocket", "Pixel", "Falcon"];
    let shown = if s.name.is_empty() { "Pilot".to_string() } else { s.name.clone() };
    let d = stepper("Nickname", &shown, x2, y0 + rh * 5.0, colw, tap);
    if d != 0 {
        let cur = NICKS.iter().position(|n| *n == s.name).unwrap_or(0) as i32;
        s.name = NICKS[(cur + d).rem_euclid(NICKS.len() as i32) as usize].to_string();
    }
    while let Some(ch) = get_char_pressed() {
        if (ch.is_alphanumeric() || ch == '_') && s.name.chars().count() < 14 {
            s.name.push(ch);
        }
    }
    if is_key_pressed(KeyCode::Backspace) {
        s.name.pop();
    }

    let note1 = "Sentuh: joystick kiri, geser area kanan untuk melihat (atas/bawah juga). Hotbar: ketuk slot.";
    let note2 = "Keyboard: WASD, panah, E aksi, Spasi serang, Shift lari, F senter, I tas, Tab scanner, 1-0 hotbar, Q senjata, Esc jeda.";
    draw_text(&crate::common::clip(note1, 110), area.x, y0 + rh * 6.2, u() * 12.0, c_dim());
    draw_text(&crate::common::clip(note2, 120), area.x, y0 + rh * 6.2 + u() * 14.0, u() * 12.0, c_dim());
    let back = Rect::new(area.x + area.w * 0.5 - u() * 70.0, area.y + area.h - u() * 36.0, u() * 140.0, u() * 32.0);
    closed || button(back, tr(s.language, "KEMBALI", "BACK"), tap, true)
}
