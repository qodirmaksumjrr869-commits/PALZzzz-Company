//! Proses start: tunggu layar siap, tampilkan layar muat, dan catat tahap bila game tertutup paksa.
use crate::save::save_manager::dir;
use crate::ui::text::{draw_text, measure_text};
use macroquad::prelude::*;
use std::fs;

/// Catat tahap start terakhir ("ok" = berhasil masuk).
pub fn mark(stage: &str) {
    let _ = fs::write(dir().join("start.txt"), stage);
}

/// Pasang pencatat panic, lalu kembalikan laporan dari sesi sebelumnya (bila ada).
pub fn begin() -> Option<String> {
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = fs::write(dir().join("crash.txt"), info.to_string());
        old(info);
    }));
    let stage = fs::read_to_string(dir().join("start.txt")).ok().filter(|s| s != "ok");
    let crash = fs::read_to_string(dir().join("crash.txt")).ok();
    let _ = fs::remove_file(dir().join("crash.txt"));
    if stage.is_none() && crash.is_none() {
        return None;
    }
    let stage = stage.unwrap_or_else(|| "sedang bermain".to_string());
    let crash = crash.unwrap_or_else(|| "tanpa pesan".to_string()).replace('\n', " ");
    Some(format!("Tertutup paksa di tahap: {} | {}", stage, crash))
}

pub fn loading(text: &str) {
    let k = screen_height() / 360.0;
    clear_background(BLACK);
    let size = 18.0 * k;
    let d = measure_text(text, None, size as u16, 1.0);
    draw_text(text, (screen_width() - d.width) * 0.5, screen_height() * 0.5, size, ORANGE);
}

/// Tunggu sampai layar landscape dan ukurannya stabil (maksimal 120 frame).
pub async fn wait_screen() {
    let mut last = (0.0, 0.0);
    let mut stable = 0;
    for _ in 0..120 {
        loading("Memuat...");
        next_frame().await;
        let now = (screen_width(), screen_height());
        stable = if now == last && now.0 > now.1 { stable + 1 } else { 0 };
        last = now;
        if stable >= 20 {
            break;
        }
    }
}

pub fn show_report(text: &str) {
    let k = screen_height() / 360.0;
    let short: String = text.chars().take(110).collect();
    draw_text(&short, 6.0 * k, screen_height() - 6.0 * k, 10.0 * k, YELLOW);
}
