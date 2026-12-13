use crate::ui::text::{draw_text, measure_text};
use super::settings::tr;
use super::*;
use crate::common::{clock_text, fmt_cr, V2};
use crate::missions::mission::MStatus;
use crate::planets::{Location, Map};
use crate::player::equipment::Effects;
use crate::player::PlayerData;
use crate::world::World;

pub struct HudInfo<'a> {
    pub world: &'a World,
    pub me: &'a PlayerData,
    pub map: &'a Map,
    pub prompt: Option<String>,
    pub notices: &'a [(String, f32)],
    pub scan_on: bool,
    pub lang: u8,
    pub fx: Effects,
    pub flash: f32,
    pub net: Option<String>,
    /// kemiringan pandang vertikal (untuk memproyeksikan bar darah)
    pub pitch: f32,
    /// titik bidik tepat di alien
    pub aim_hit: bool,
    /// sisa detik penanda "kena" (X)
    pub hit_marker: f32,
    /// sisa detik garis tembakan senjata jarak jauh
    pub tracer: f32,
    /// 0..1 melebarnya titik bidik saat menyerang
    pub spread: f32,
    /// waktu game (untuk animasi sapuan radar)
    pub time: f32,
}

fn right_text(text: &str, rx: f32, y: f32, size: f32, color: Color) {
    let d = measure_text(text, None, size as u16, 1.0);
    draw_text(text, rx - d.width, y, size, color);
}

fn orange() -> Color {
    Color::new(1.0, 0.52, 0.12, 1.0)
}

fn arc(cx: f32, cy: f32, r: f32, a0: f32, a1: f32, t: f32, c: Color) {
    let n = 22;
    for i in 0..n {
        let p = a0 + (a1 - a0) * i as f32 / n as f32;
        let q = a0 + (a1 - a0) * (i + 1) as f32 / n as f32;
        draw_line(cx + p.cos() * r, cy + p.sin() * r, cx + q.cos() * r, cy + q.sin() * r, t, c);
    }
}

fn status(me: &PlayerData, fx: &Effects, k: f32) {
    let (cx, cy) = (46.0 * k, 42.0 * k);
    let hp = (me.health / 100.0).clamp(0.0, 1.0);
    let body = if hp > 0.66 {
        Color::new(0.96, 0.94, 0.9, 0.95)
    } else if hp > 0.33 {
        orange()
    } else {
        Color::new(1.0, 0.15, 0.1, 1.0)
    };
    let l = |x0: f32, y0: f32, x1: f32, y1: f32| draw_line(cx + x0 * k, cy + y0 * k, cx + x1 * k, cy + y1 * k, 2.2 * k, body);
    draw_circle_lines(cx, cy - 22.0 * k, 6.0 * k, 2.2 * k, body);
    l(-8.0, -14.0, 8.0, -14.0);
    l(-8.0, -14.0, -17.0, 3.0);
    l(8.0, -14.0, 17.0, 3.0);
    l(-7.0, -10.0, -6.0, 6.0);
    l(7.0, -10.0, 6.0, 6.0);
    l(-6.0, 6.0, -9.0, 27.0);
    l(6.0, 6.0, 9.0, 27.0);
    l(0.0, 7.0, 0.0, 12.0);
    let st = (me.stamina / 100.0).clamp(0.0, 1.0);
    arc(cx, cy, 36.0 * k, 2.6, 2.6 - 3.4 * st, 4.0 * k, orange());
    draw_text(&format!("HP {:.0}", me.health), cx - 30.0 * k, cy + 48.0 * k, 12.0 * k, body);
    draw_text(&format!("{:.0} kg", me.inv.weight()), cx + 16.0 * k, cy + 48.0 * k, 12.0 * k, orange());
    // O2
    let f = (me.oxygen / fx.oxygen_max.max(1.0)).clamp(0.0, 1.0);
    let (bx, by, bh) = (cx + 44.0 * k, cy - 25.0 * k, 50.0 * k);
    draw_rectangle(bx, by, 8.0 * k, bh, Color::new(0.0, 0.0, 0.0, 0.55));
    draw_rectangle(bx, by + bh * (1.0 - f), 8.0 * k, bh * f, Color::new(0.3, 0.8, 1.0, 0.95));
    draw_rectangle_lines(bx, by, 8.0 * k, bh, 1.5, orange());
    draw_text("O2", bx - 2.0 * k, by - 4.0 * k, 11.0 * k, orange());
}

/// Titik bidik berbentuk +; merah saat tepat mengenai alien.
const SWEEP_PERIOD: f32 = 4.0;

/// Satu titik di radar: muncul terang saat disapu lalu memudar, dengan cincin gema.
fn blip(cx: f32, cy: f32, r: f32, range: f32, me: &PlayerData, sweep: f32, p: V2, col: (f32, f32, f32), size: f32, k: f32, label: Option<&str>) {
    let f = V2::from_angle(me.angle);
    let rt = V2::new(-f.y, f.x);
    let rel = p - me.pos;
    let x = rel.dot(rt) / range * r;
    let yu = rel.dot(f) / range * r;
    if x * x + yu * yu > r * r {
        return;
    }
    let mut ang = x.atan2(yu);
    if ang < 0.0 {
        ang += std::f32::consts::TAU;
    }
    let age = ((sweep - ang).rem_euclid(std::f32::consts::TAU)) / std::f32::consts::TAU;
    let al = 0.12 + 0.88 * (1.0 - age) * (1.0 - age);
    let (sx, sy) = (cx + x, cy - yu);
    draw_circle(sx, sy, size, Color::new(col.0, col.1, col.2, al));
    if age < 0.08 {
        draw_circle_lines(sx, sy, size * (1.5 + age * 40.0), 1.0, Color::new(col.0, col.1, col.2, (0.08 - age) / 0.08));
    }
    if let Some(t) = label {
        if al > 0.3 {
            text_c(t, sx, sy - size - 6.0 * k, 9.0 * k, Color::new(col.0, col.1, col.2, al));
        }
    }
}

/// Radar ala kapal selam: cincin jarak, tanda arah, sapuan berputar, barang/alien/teman.
fn radar_draw(h: &HudInfo, cx: f32, cy: f32, r: f32, k: f32) {
    let me = h.me;
    let tau = std::f32::consts::TAU;
    let range = if h.fx.radar { 30.0 } else { 22.0 };
    let green = (0.2f32, 1.0f32, 0.5f32);
    let gc = |a: f32| Color::new(green.0, green.1, green.2, a);
    draw_circle(cx, cy, r, Color::new(0.0, 0.10, 0.06, 0.78));
    for i in 1..=3 {
        draw_circle_lines(cx, cy, r * i as f32 / 3.0, 1.0, gc(if i == 3 { 0.9 } else { 0.3 }));
    }
    draw_line(cx - r, cy, cx + r, cy, 1.0, gc(0.25));
    draw_line(cx, cy - r, cx, cy + r, 1.0, gc(0.25));
    for i in 0..24 {
        let a = i as f32 * tau / 24.0;
        let (s, c) = a.sin_cos();
        let r0 = if i % 2 == 0 { r * 0.9 } else { r * 0.95 };
        draw_line(cx + s * r0, cy - c * r0, cx + s * r, cy - c * r, 1.0, gc(0.8));
    }
    // dinding (bila punya Radar)
    if h.fx.radar {
        let f = V2::from_angle(me.angle);
        let rt = V2::new(-f.y, f.x);
        let (px, py) = (me.pos.x.floor() as i32, me.pos.y.floor() as i32);
        let rr = 14;
        let cell = r / range * 0.95;
        for y in (py - rr)..=(py + rr) {
            for x in (px - rr)..=(px + rr) {
                if !h.map.solid(x, y) {
                    continue;
                }
                let c = V2::new(x as f32 + 0.5, y as f32 + 0.5) - me.pos;
                if c.len() > range * 0.95 {
                    continue;
                }
                let (sx, sy) = (cx + c.dot(rt) / range * r, cy - c.dot(f) / range * r);
                draw_rectangle(sx - cell * 0.5, sy - cell * 0.5, cell, cell, gc(0.22));
            }
        }
    }
    let sweep = (h.time / SWEEP_PERIOD).fract() * tau;
    for i in 0..26 {
        let a = sweep - i as f32 * 0.03;
        let al = 0.32 * (1.0 - i as f32 / 26.0);
        let (s, c) = a.sin_cos();
        draw_line(cx, cy, cx + s * r, cy - c * r, 2.0, gc(al));
    }
    let (s, c) = sweep.sin_cos();
    draw_line(cx, cy, cx + s * r, cy - c * r, 2.0, Color::new(0.65, 1.0, 0.75, 0.95));
    // barang di tanah
    for g in &h.world.ground {
        blip(cx, cy, r, range, me, sweep, g.pos, (1.0, 0.9, 0.2), 2.0 * k, k, None);
    }
    // alien
    for a in &h.world.aliens {
        if a.state == crate::aliens::AiState::Dead {
            continue;
        }
        if a.hidden && h.fx.thermal <= 0.0 {
            continue;
        }
        blip(cx, cy, r, range, me, sweep, a.pos, (1.0, 0.25, 0.2), 3.0 * k, k, None);
    }
    // teman + nickname
    for p in &h.world.players {
        if p.id == me.id || !p.alive {
            continue;
        }
        blip(cx, cy, r, range, me, sweep, p.pos, (0.3, 0.9, 1.0), 3.0 * k, k, Some(p.name.as_str()));
    }
    draw_circle(cx, cy, 2.5 * k, WHITE);
    draw_text("RADAR", cx - r + 2.0 * k, cy - r - 2.0 * k, 9.0 * k, gc(0.9));
    text_c(&format!("{:.0} m", range), cx, cy + r + 9.0 * k, 9.0 * k, gc(0.8));
}

/// Gambar tali penyelamat dan grappling hook (melorot saat dilempar, menegang saat menarik).
fn rope_line(a: (f32, f32), b: (f32, f32), tension: f32, k: f32, col: Color) {
    let n = 14;
    let sag = (1.0 - tension.clamp(0.0, 1.0)) * 26.0 * k;
    let mut prev = a;
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let x = a.0 + (b.0 - a.0) * t;
        let y = a.1 + (b.1 - a.1) * t + (t * std::f32::consts::PI).sin() * sag;
        draw_line(prev.0, prev.1, x, y, 2.2 * k, col);
        prev = (x, y);
    }
}

/// Proyeksi titik dunia ke layar (sesuai kamera renderer).
fn project(h: &HudInfo, p: V2, height: f32) -> Option<(f32, f32)> {
    let sw = screen_width();
    let sh = screen_height();
    let me = h.me;
    let f = V2::from_angle(me.angle);
    let rt = V2::new(-f.y, f.x);
    let rel = p - me.pos;
    let z = rel.dot(f);
    if z < 0.3 {
        return None;
    }
    let fs = sw * 0.5 / crate::engine::camera::FOV_T;
    let horizon = sh * 0.5 + (h.pitch * fs).clamp(-0.45 * sh, 0.45 * sh);
    Some((sw * 0.5 + rel.dot(rt) / z * fs, horizon - (height - 0.66) / z * fs))
}

fn ropes(h: &HudInfo, k: f32) {
    let sw = screen_width();
    let sh = screen_height();
    let me = h.me;
    let rope_col = Color::new(0.85, 0.65, 0.3, 1.0);
    let steel = Color::new(0.75, 0.78, 0.82, 1.0);
    for p in &h.world.players {
        // tali penyelamat: dari penolong ke korban
        if let Some(rid) = p.pulled_by {
            if let Some(r) = h.world.players.iter().find(|q| q.id == rid) {
                let throw = (p.pull_t / 0.35).clamp(0.0, 1.0);
                let from = if r.id == me.id { Some((sw * 0.72, sh * 0.86)) } else { project(h, r.pos, 1.0) };
                let to_world = r.pos + (p.pos - r.pos) * throw;
                let to = if p.id == me.id { Some((sw * 0.5, sh * 0.97)) } else { project(h, to_world, 0.6) };
                if let (Some(a), Some(b)) = (from, to) {
                    rope_line(a, b, if throw >= 1.0 { 0.9 } else { 0.3 }, k, rope_col);
                    draw_circle(b.0, b.1, 3.0 * k, rope_col);
                }
            }
        }
        // grappling hook: dari tangan ke titik kait
        if let Some(a) = p.grapple {
            let throw = (p.grapple_t / 0.25).clamp(0.0, 1.0);
            let anchor = p.pos + (a - p.pos) * throw;
            let from = if p.id == me.id { Some((sw * 0.70, sh * 0.88)) } else { project(h, p.pos, 1.0) };
            if let (Some(f0), Some(t0)) = (from, project(h, anchor, 0.9)) {
                rope_line(f0, t0, if throw >= 1.0 { 1.0 } else { 0.5 }, k, rope_col);
                // pengait 3 cakar
                for i in -1..=1 {
                    let ang = i as f32 * 0.7 - std::f32::consts::FRAC_PI_2;
                    draw_line(t0.0, t0.1, t0.0 + ang.cos() * 9.0 * k, t0.1 - ang.sin().abs() * 9.0 * k + 12.0 * k, 2.4 * k, steel);
                }
                draw_circle(t0.0, t0.1, 3.0 * k, steel);
            }
        }
    }
}

fn crosshair(cx: f32, cy: f32, k: f32, hot: bool, hit: f32, spread: f32) {
    let col = if hot { Color::new(1.0, 0.15, 0.1, 1.0) } else { Color::new(1.0, 1.0, 1.0, 0.9) };
    let gap = (3.0 + spread * 5.0) * k;
    let len = 7.0 * k;
    let t = 1.8 * k;
    draw_line(cx - gap - len, cy, cx - gap, cy, t, col);
    draw_line(cx + gap, cy, cx + gap + len, cy, t, col);
    draw_line(cx, cy - gap - len, cx, cy - gap, t, col);
    draw_line(cx, cy + gap, cx, cy + gap + len, t, col);
    draw_circle(cx, cy, 1.0 * k, col);
    if hit > 0.0 {
        let a = (hit / 0.25).clamp(0.0, 1.0);
        let m = Color::new(1.0, 0.3, 0.2, a);
        let (n, f) = (6.0 * k, 12.0 * k);
        for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            draw_line(cx + sx * n, cy + sy * n, cx + sx * f, cy + sy * f, 2.0 * k, m);
        }
    }
}

/// Bio-Scan Goggles: layar kehijauan + bar darah alien (sehat / terluka / sekarat).
fn goggles(h: &HudInfo, k: f32) {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.1, 0.9, 0.35, 0.11));
    let step = (3.0 * k).max(2.0);
    let mut y = 0.0;
    while y < sh {
        draw_rectangle(0.0, y, sw, 1.0, Color::new(0.0, 0.3, 0.1, 0.10));
        y += step;
    }
    text_c("BIO-SCAN AKTIF", sw * 0.5, 30.0 * k, 11.0 * k, Color::new(0.5, 1.0, 0.6, 0.9));
    let me = h.me;
    let f = V2::from_angle(me.angle);
    let rt = V2::new(-f.y, f.x);
    let fs = sw * 0.5 / crate::engine::camera::FOV_T;
    let horizon = sh * 0.5 + (h.pitch * fs).clamp(-0.45 * sh, 0.45 * sh);
    for a in &h.world.aliens {
        if a.state == crate::aliens::AiState::Dead || a.hidden {
            continue;
        }
        let rel = a.pos - me.pos;
        let z = rel.dot(f);
        if z < 0.6 || z > 24.0 {
            continue;
        }
        let x = rel.dot(rt);
        let sp = a.species();
        let sx = sw * 0.5 + x / z * fs;
        if sx < -40.0 || sx > sw + 40.0 {
            continue;
        }
        let head = sp.size * 1.3 * 1.05 + 0.1;
        let sy = horizon - (head - 0.66) / z * fs;
        let frac = (a.hp / sp.hp.max(1.0)).clamp(0.0, 1.0);
        let bw = (sp.size * 1.3 * 0.9 * fs / z).clamp(26.0, 120.0);
        let bh = 5.0 * k;
        let (col, label) = if frac <= 0.25 {
            (Color::new(1.0, 0.2, 0.15, 1.0), "SEKARAT!")
        } else if frac <= 0.66 {
            (Color::new(1.0, 0.85, 0.2, 1.0), "TERLUKA")
        } else {
            (Color::new(0.3, 1.0, 0.4, 1.0), "SEHAT")
        };
        bar(sx - bw * 0.5, sy - bh - 12.0 * k, bw, bh, frac, col);
        text_c(label, sx, sy - bh - 18.0 * k, 10.0 * k, col);
    }
}

pub fn draw(h: &HudInfo) {
    let sw = screen_width();
    let sh = screen_height();
    let k = u();
    let me = h.me;

    // vinyet horor
    for i in 0..6 {
        let a = 0.05 * (6 - i) as f32;
        let t = i as f32 * 5.0 * k;
        draw_rectangle(0.0, 0.0, sw, t + 2.0, Color::new(0.0, 0.0, 0.0, a * 0.5));
        draw_rectangle(0.0, sh - t - 2.0, sw, t + 2.0, Color::new(0.0, 0.0, 0.0, a * 0.5));
        draw_rectangle(0.0, 0.0, t + 2.0, sh, Color::new(0.0, 0.0, 0.0, a * 0.5));
        draw_rectangle(sw - t - 2.0, 0.0, t + 2.0, sh, Color::new(0.0, 0.0, 0.0, a * 0.5));
    }
    if h.flash > 0.0 {
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.9, 0.05, 0.05, (h.flash * 0.5).min(0.5)));
    }

    // siluet badan (HP), busur stamina, batang O2, dan beban
    status(me, &h.fx, k);
    // titik bidik +
    crosshair(sw * 0.5, sh * 0.5, k, h.aim_hit, h.hit_marker, h.spread);
    if h.tracer > 0.0 {
        draw_line(sw * 0.66, sh * 0.8, sw * 0.5, sh * 0.5, 2.0 * k, Color::new(0.5, 1.0, 0.9, (h.tracer / 0.12).clamp(0.0, 1.0)));
    }
    if h.fx.goggles {
        goggles(h, k);
    }

    // lokasi + jam
    let loc = match h.world.location {
        Location::Ship => "PESAWAT PALZzzyy".to_string(),
        Location::Planet(p) => p.def().name.to_string(),
    };
    text_c(&format!("{}  |  {}", loc, clock_text(h.world.time)), sw * 0.5, 12.0 * k, 15.0 * k, orange());

    // kredit
    right_text(&fmt_cr(h.world.company.credits), sw - 8.0 * k, 16.0 * k, 17.0 * k, Color::new(1.0, 0.9, 0.3, 1.0));

    // objective misi
    if let Some(m) = h.world.company.missions.list.iter().find(|m| m.status == MStatus::Active) {
        let t = format!("Misi: {} ({}/{})", m.objective, m.progress, m.target);
        text_c(&crate::common::clip(&t, 70), sw * 0.5, 70.0 * k, 12.0 * k, Color::new(0.7, 1.0, 0.7, 1.0));
    }

    // notifikasi
    for (i, (t, life)) in h.notices.iter().enumerate() {
        let a = (life / 1.0).clamp(0.0, 1.0);
        let y = 100.0 * k + i as f32 * 15.0 * k;
        draw_text(&crate::common::clip(t, 90), 10.0 * k, y, 13.0 * k, Color::new(1.0, 1.0, 1.0, a));
    }

    // perjalanan
    if let Some(t) = &h.world.company.ship.travel {
        let w = 220.0 * k;
        text_c(&format!("MENUJU {}  {}%", t.to.def().name, (t.progress * 100.0) as i32), sw * 0.5, sh - 118.0 * k, 15.0 * k, c_accent());
        bar(sw * 0.5 - w * 0.5, sh - 108.0 * k, w, 10.0 * k, t.progress, c_accent());
    }

    // prompt interaksi
    if let Some(p) = &h.prompt {
        let y = sh - 86.0 * k;
        text_c(&format!("[AKSI] {}", p), sw * 0.5, y, 17.0 * k, Color::new(1.0, 1.0, 0.5, 1.0));
    }

    if let Some(n) = &h.net {
        text_c(n, sw * 0.5, sh - 98.0 * k, 12.0 * k, c_warn());
    }

    // radar sonar (sapuan berputar)
    if h.scan_on {
        radar_draw(h, sw - 62.0 * k, 112.0 * k, 52.0 * k, k);
    }
    ropes(h, k);
    if me.sink > 0.02 {
        // terhisap rawa: cairan hitam naik dari bawah layar
        let a = (me.sink * 0.85).clamp(0.0, 0.9);
        let top = sh * (1.0 - me.sink * 0.55);
        draw_rectangle(0.0, top, sw, sh - top, Color::new(0.03, 0.04, 0.03, a));
        draw_rectangle(0.0, top, sw, 3.0 * k, Color::new(0.1, 0.12, 0.1, a));
        if me.sink > 0.15 {
            text_c("TERHISAP RAWA LIMBAH! Minta teman melempar Tali, atau pakai Grappling Hook", sw * 0.5, sh * 0.30, 13.0 * k, c_warn());
        }
    }

    if !me.alive {
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.6));
        text_c("KAMU PINGSAN", sw * 0.5, sh * 0.45, 34.0 * k, c_warn());
        text_c(&format!("Bangun dalam {:.0} detik", me.respawn.max(0.0)), sw * 0.5, sh * 0.55, 18.0 * k, WHITE);
    }
}
