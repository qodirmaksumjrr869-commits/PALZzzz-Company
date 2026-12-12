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

fn slots(me: &PlayerData, k: f32) {
    let s = 34.0 * k;
    let gap = 8.0 * k;
    let x0 = screen_width() * 0.5 - (s * 4.0 + gap * 3.0) * 0.5;
    let y = screen_height() - s - 8.0 * k;
    for i in 0..4 {
        let x = x0 + i as f32 * (s + gap);
        let stack = me.inv.stacks.get(i);
        let eq = stack.map_or(false, |st| me.inv.is_equipped(st.kind));
        let col = if eq { orange() } else { Color::new(0.55, 0.4, 0.95, 0.85) };
        let c = 9.0 * k;
        for (px, py, dx, dy) in [(x, y, 1.0, 1.0), (x + s, y, -1.0, 1.0), (x, y + s, 1.0, -1.0), (x + s, y + s, -1.0, -1.0)] {
            draw_line(px, py, px + c * dx, py, 2.0 * k, col);
            draw_line(px, py, px, py + c * dy, 2.0 * k, col);
        }
        if let Some(st) = stack {
            icons::item(st.kind, x + 6.0 * k, y + 5.0 * k, 22.0 * k);
            if st.qty > 1 {
                draw_text(&format!("{}", st.qty), x + s - 10.0 * k, y + s - 3.0 * k, 11.0 * k, WHITE);
            }
        }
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
    // titik bidik
    draw_circle(sw * 0.5, sh * 0.5, 2.2 * k, Color::new(1.0, 1.0, 1.0, 0.9));
    // empat slot barang
    slots(me, k);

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
        text_c(&format!("MENUJU {}  {}%", t.to.def().name, (t.progress * 100.0) as i32), sw * 0.5, sh - 94.0 * k, 15.0 * k, c_accent());
        bar(sw * 0.5 - w * 0.5, sh - 84.0 * k, w, 10.0 * k, t.progress, c_accent());
    }

    // prompt interaksi
    if let Some(p) = &h.prompt {
        let y = sh - 62.0 * k;
        text_c(&format!("[AKSI] {}", p), sw * 0.5, y, 17.0 * k, Color::new(1.0, 1.0, 0.5, 1.0));
    }

    if let Some(n) = &h.net {
        text_c(n, sw * 0.5, sh - 14.0 * k, 12.0 * k, c_warn());
    }

    // radar / scanner
    if h.scan_on {
        let cx = sw - 62.0 * k;
        let cy = 112.0 * k;
        let r = 52.0 * k;
        let range = 18.0f32;
        draw_circle(cx, cy, r, Color::new(0.0, 0.12, 0.1, 0.65));
        draw_circle_lines(cx, cy, r, 2.0, Color::new(0.2, 1.0, 0.6, 0.9));
        draw_circle_lines(cx, cy, r * 0.5, 1.0, Color::new(0.2, 1.0, 0.6, 0.35));
        let f = V2::from_angle(me.angle);
        let rt = V2::new(-f.y, f.x);
        let to = |p: V2| -> (f32, f32) {
            let rel = p - me.pos;
            (cx + rel.dot(rt) / range * r, cy - rel.dot(f) / range * r)
        };
        if h.fx.radar {
            let px = me.pos.x.floor() as i32;
            let py = me.pos.y.floor() as i32;
            let rr = 12;
            let cell = r / range * 0.95;
            for y in (py - rr)..=(py + rr) {
                for x in (px - rr)..=(px + rr) {
                    if !h.map.solid(x, y) {
                        continue;
                    }
                    let c = V2::new(x as f32 + 0.5, y as f32 + 0.5);
                    if c.dist(me.pos) > range * 0.95 {
                        continue;
                    }
                    let (sx, sy) = to(c);
                    draw_rectangle(sx - cell * 0.5, sy - cell * 0.5, cell, cell, Color::new(0.2, 0.9, 0.6, 0.35));
                }
            }
        }
        for a in &h.world.aliens {
            let d = a.pos.dist(me.pos);
            let moving = a.state != crate::aliens::AiState::Idle;
            let thermal = h.fx.thermal > 0.0 && d < h.fx.thermal;
            let motion = h.fx.motion > 0.0 && d < h.fx.motion && moving && !a.hidden;
            if thermal || motion {
                let (sx, sy) = to(a.pos);
                draw_circle(sx, sy, 3.0 * k, Color::new(1.0, 0.2, 0.2, 1.0));
            }
        }
        if h.fx.loot_scan {
            for g in &h.world.ground {
                if g.pos.dist(me.pos) < range * 0.95 {
                    let (sx, sy) = to(g.pos);
                    draw_circle(sx, sy, 2.0 * k, Color::new(1.0, 0.9, 0.2, 1.0));
                }
            }
        }
        draw_circle(cx, cy, 2.5 * k, WHITE);
        if !(h.fx.radar || h.fx.thermal > 0.0 || h.fx.motion > 0.0 || h.fx.loot_scan) {
            text_c("Tidak ada scanner", cx, cy + r + 10.0 * k, 11.0 * k, c_dim());
        }
    }

    if !me.alive {
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.6));
        text_c("KAMU PINGSAN", sw * 0.5, sh * 0.45, 34.0 * k, c_warn());
        text_c(&format!("Bangun dalam {:.0} detik", me.respawn.max(0.0)), sw * 0.5, sh * 0.55, 18.0 * k, WHITE);
    }
}
