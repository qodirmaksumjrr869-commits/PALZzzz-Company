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

    // status
    let bx = 8.0 * k;
    let bw = 110.0 * k;
    let bh = 9.0 * k;
    draw_text(tr(h.lang, "HP", "HP"), bx, 16.0 * k, 12.0 * k, WHITE);
    bar(bx + 22.0 * k, 8.0 * k, bw, bh, me.health / 100.0, Color::new(0.9, 0.2, 0.25, 1.0));
    draw_text("O2", bx, 30.0 * k, 12.0 * k, WHITE);
    bar(bx + 22.0 * k, 22.0 * k, bw, bh, me.oxygen / h.fx.oxygen_max.max(1.0), Color::new(0.2, 0.8, 1.0, 1.0));
    draw_text("ST", bx, 44.0 * k, 12.0 * k, WHITE);
    bar(bx + 22.0 * k, 36.0 * k, bw, bh, me.stamina / 100.0, Color::new(1.0, 0.85, 0.2, 1.0));

    // lokasi + jam
    let loc = match h.world.location {
        Location::Ship => "PESAWAT PALZzzyy".to_string(),
        Location::Planet(p) => p.def().name.to_string(),
    };
    text_c(&format!("{}  |  {}", loc, clock_text(h.world.time)), sw * 0.5, 12.0 * k, 15.0 * k, WHITE);

    // kredit + berat
    right_text(&fmt_cr(h.world.company.credits), sw - 8.0 * k, 16.0 * k, 17.0 * k, Color::new(1.0, 0.9, 0.3, 1.0));
    let cap = me.inv.capacity(h.fx.cap_bonus);
    right_text(&format!("Tas {:.1}/{:.0} kg", me.inv.weight(), cap), sw - 8.0 * k, 32.0 * k, 12.0 * k, c_dim());

    // objective misi
    if let Some(m) = h.world.company.missions.list.iter().find(|m| m.status == MStatus::Active) {
        let t = format!("Misi: {} ({}/{})", m.objective, m.progress, m.target);
        text_c(&crate::common::clip(&t, 70), sw * 0.5, 70.0 * k, 12.0 * k, Color::new(0.7, 1.0, 0.7, 1.0));
    }

    // notifikasi
    for (i, (t, life)) in h.notices.iter().enumerate() {
        let a = (life / 1.0).clamp(0.0, 1.0);
        let y = 84.0 * k + i as f32 * 15.0 * k;
        draw_text(&crate::common::clip(t, 90), 10.0 * k, y, 13.0 * k, Color::new(1.0, 1.0, 1.0, a));
    }

    // perjalanan
    if let Some(t) = &h.world.company.ship.travel {
        let w = 220.0 * k;
        text_c(&format!("MENUJU {}  {}%", t.to.def().name, (t.progress * 100.0) as i32), sw * 0.5, sh - 64.0 * k, 15.0 * k, c_accent());
        bar(sw * 0.5 - w * 0.5, sh - 54.0 * k, w, 10.0 * k, t.progress, c_accent());
    }

    // prompt interaksi
    if let Some(p) = &h.prompt {
        let y = sh - 40.0 * k;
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
