//! Panel terminal di dalam pesawat: cockpit, storage, pengolahan, misi/kontrak, upgrade, istirahat.
use crate::ui::text::{draw_text};
use super::*;
use crate::aliens::AiState;
use crate::common::V2;
use crate::engine::renderer::lander_center;
use crate::common::{clip, dur_text, fmt_cr};
use crate::economy::contracts::Status;
use crate::economy::inventory::{stack_count, Category, ALL_ITEMS};
use crate::missions::mission::MStatus;
use crate::planets::{Location, PlanetId, ALL_PLANETS};
use crate::spaceship::upgrades::{ALL_UPGRADES, MAX_LEVEL};
use crate::world::{Cmd, World, TRAVEL_ENERGY};

pub fn cockpit(ps: &mut PanelState, w: &World, tap: Option<Vec2>) -> PanelOut {
    let mut out = PanelOut::default();
    let (area, closed) = frame("COCKPIT - NAVIGASI", tap);
    out.close = closed;
    let ship = &w.company.ship;
    let k = u();
    draw_text(
        &format!("Energi {:.0}% (butuh {:.0}%/lompatan)  |  {}", ship.energy, TRAVEL_ENERGY, fmt_cr(w.company.credits)),
        area.x,
        area.y + 12.0 * k,
        15.0 * k,
        WHITE,
    );
    let crew: Vec<String> = w.players.iter().map(|p| format!("{} {:.0}HP{}", p.name, p.health, if p.connected { "" } else { " (putus)" })).collect();
    draw_text(&clip(&format!("Kru: {}", crew.join(", ")), 100), area.x, area.y + 28.0 * k, 13.0 * k, c_dim());
    let mut area2 = Rect::new(area.x, area.y + 36.0 * k, area.w, area.h - 36.0 * k);
    if let Location::Planet(here) = w.location {
        area2 = tabs(area2, &["Radar", "Navigasi"], &mut ps.tab, tap);
        if ps.tab == 0 {
            radar(area2, w, here, tap, &mut out);
            return out;
        }
        let bh = 26.0 * k;
        if button(Rect::new(area2.x, area2.y, 220.0 * k, bh), "Lepas landas ke orbit", tap, true) {
            out.cmds.push(Cmd::Liftoff);
        }
        if button(Rect::new(area2.x + 228.0 * k, area2.y, 140.0 * k, bh), "Kamera luar", tap, true) {
            out.view = 1;
            out.close = true;
        }
        if button(Rect::new(area2.x + 376.0 * k, area2.y, 140.0 * k, bh), "Setir (roda)", tap, true) {
            out.view = 2;
            out.close = true;
        }
        area2 = Rect::new(area2.x, area2.y + bh + 6.0 * k, area2.w, area2.h - bh - 6.0 * k);
    }
    if let Some(t) = &ship.travel {
        text_c(&format!("Dalam perjalanan ke {} ... {}%", t.to.def().name, (t.progress * 100.0) as i32), area2.x + area2.w * 0.5, area2.y + area2.h * 0.4, 20.0 * k, c_accent());
        bar(area2.x + area2.w * 0.2, area2.y + area2.h * 0.5, area2.w * 0.6, 12.0 * k, t.progress, c_accent());
        return out;
    }
    let mut list = Vec::new();
    let mut cmds = Vec::new();
    for p in ALL_PLANETS {
        let d = p.def();
        let open = w.company.unlocked.contains(&p);
        let stars = "*".repeat(d.danger as usize);
        list.push(Row {
            title: format!("{}  bahaya {}", d.name, stars),
            sub: clip(d.desc, 78),
            action: if open { "Berangkat".to_string() } else { fmt_cr(d.unlock_cost) },
            enabled: if open { ship.energy >= TRAVEL_ENERGY } else { w.company.credits >= d.unlock_cost },
        });
        cmds.push(if open { Cmd::Travel(p) } else { Cmd::Unlock(p) });
    }
    if let Some(i) = rows(area2, &list, &mut ps.page, 5, tap) {
        out.cmds.push(cmds[i].clone());
    }
    out
}

/// Radar jaga: seluruh peta planet dari atas, kru, alien, barang, dan kontrol pintu.
fn radar(area: Rect, w: &World, planet: PlanetId, tap: Option<Vec2>, out: &mut PanelOut) {
    let k = u();
    let _ = planet;
    let map = w.location_map();
    // radar menampilkan jendela 96x96 petak di sekitar pesawat
    let (vw, vh) = (map.w.min(96), map.h.min(96));
    let center = lander_center(&map).map_or(map.spawn, |(x, z)| V2::new(x, z));
    let ox = (center.x as usize).saturating_sub(vw / 2).min(map.w - vw);
    let oy = (center.y as usize).saturating_sub(vh / 2).min(map.h - vh);
    let cell = (area.w * 0.62 / vw as f32).min(area.h / vh as f32);
    let (mw, mh) = (vw as f32 * cell, vh as f32 * cell);
    let pt = |p: V2| (area.x + (p.x - ox as f32) * cell, area.y + (p.y - oy as f32) * cell);
    let seen = |p: V2| p.x >= ox as f32 && p.y >= oy as f32 && p.x < (ox + vw) as f32 && p.y < (oy + vh) as f32;
    draw_rectangle(area.x, area.y, mw, mh, Color::new(0.0, 0.10, 0.06, 0.95));
    for y in 0..vh {
        for x in 0..vw {
            if map.solid((x + ox) as i32, (y + oy) as i32) {
                draw_rectangle(area.x + x as f32 * cell, area.y + y as f32 * cell, cell, cell, Color::new(0.2, 1.0, 0.5, 0.22));
            }
        }
    }
    let ship = lander_center(&map).map_or(map.spawn, |(x, z)| V2::new(x, z));
    let (sx, sy) = pt(ship);
    // sapuan berputar dari pesawat, dipotong di tepi peta
    let a = (get_time() as f32 / 4.0).fract() * std::f32::consts::TAU;
    let (s, c) = a.sin_cos();
    let reach_x = if s > 0.001 { (area.x + mw - sx) / s } else if s < -0.001 { (area.x - sx) / s } else { f32::MAX };
    let reach_y = if c > 0.001 { (sy - area.y) / c } else if c < -0.001 { (sy - area.y - mh) / c } else { f32::MAX };
    let len = reach_x.min(reach_y);
    draw_line(sx, sy, sx + s * len, sy - c * len, 2.0, Color::new(0.65, 1.0, 0.75, 0.8));
    draw_rectangle(sx - 1.5 * cell, sy - 1.5 * cell, 3.0 * cell, 3.0 * cell, c_accent());
    for g in w.ground.iter().filter(|g| seen(g.pos)) {
        let (x, y) = pt(g.pos);
        draw_circle(x, y, cell * 0.4, Color::new(1.0, 0.9, 0.2, 0.9));
    }
    let threats: Vec<V2> = w.aliens.iter().filter(|a| a.state != AiState::Dead && !a.hidden).map(|a| a.pos).collect();
    for p in threats.iter().filter(|p| seen(**p)) {
        let (x, y) = pt(*p);
        draw_circle(x, y, cell * 0.8, Color::new(1.0, 0.25, 0.2, 1.0));
    }
    for p in w.players.iter().filter(|p| !p.aboard && seen(p.pos)) {
        let (x, y) = pt(p.pos);
        draw_circle(x, y, cell * 0.8, Color::new(0.3, 0.9, 1.0, 1.0));
        text_c(&clip(&p.name, 10), x, y - cell * 1.8, 10.0 * k, Color::new(0.3, 0.9, 1.0, 1.0));
    }
    draw_rectangle_lines(area.x, area.y, mw, mh, 2.0, Color::new(0.2, 1.0, 0.5, 0.9));

    let x = area.x + mw + 10.0 * k;
    let mut y = area.y + 12.0 * k;
    for p in &w.players {
        draw_text(&clip(&p.name, 16), x, y, 13.0 * k, WHITE);
        y += 14.0 * k;
        let (line, col) = if p.aboard {
            ("di pesawat".to_string(), c_dim())
        } else {
            let near = threats.iter().map(|t| t.dist(p.pos)).fold(f32::MAX, f32::min);
            let info = format!("HP {:.0} O2 {:.0} | {:.0} m", p.health, p.oxygen, p.pos.dist(ship));
            if !p.alive {
                ("PINGSAN".to_string(), c_warn())
            } else if near < 9.0 {
                (format!("{} | ALIEN {:.0} m", info, near), c_warn())
            } else {
                (info, Color::new(0.6, 1.0, 0.7, 1.0))
            }
        };
        draw_text(&line, x, y, 11.0 * k, col);
        y += 18.0 * k;
    }
    let label = if w.door_open { "Tutup pintu" } else { "Buka pintu" };
    if button(Rect::new(x, area.y + area.h - 30.0 * k, (area.x + area.w - x).min(150.0 * k), 28.0 * k), label, tap, true) {
        out.cmds.push(Cmd::Door);
    }
}

pub fn storage(ps: &mut PanelState, w: &World, me: u32, tap: Option<Vec2>) -> PanelOut {
    let mut out = PanelOut::default();
    let (area, closed) = frame("STORAGE ROOM", tap);
    out.close = closed;
    let p = match w.player(me) {
        Some(p) => p,
        None => return out,
    };
    let ship = &w.company.ship;
    let top = area;
    let area = tabs(area, &["Simpan", "Ambil"], &mut ps.tab, tap);
    qty_button(top, &mut ps.qty, tap);
    draw_text(
        &format!("Storage {:.0}/{:.0} kg | Makanan {}/{}", ship.used(), ship.capacity(), ship.food_count(), ship.food_capacity()),
        area.x,
        area.y + u() * 12.0,
        u() * 14.0,
        WHITE,
    );
    let area = Rect::new(area.x, area.y + u() * 18.0, area.w, area.h - u() * 18.0);
    let mut list = Vec::new();
    let mut cmds = Vec::new();
    for k in ALL_ITEMS {
        let d = k.def();
        if d.cat == Category::Cooking {
            continue;
        }
        let have = if ps.tab == 0 { p.inv.free_qty(*k) } else { stack_count(&ship.storage, *k) };
        if have == 0 {
            continue;
        }
        let q = ps.qty.min(have);
        list.push(Row { title: format!("{} x{}", d.name, have), sub: format!("{} | {:.1} kg/unit", d.cat.name(), d.weight), action: if ps.tab == 0 { format!("Simpan {}", q) } else { format!("Ambil {}", q) }, enabled: true });
        cmds.push(if ps.tab == 0 { Cmd::Deposit(*k, q) } else { Cmd::Withdraw(*k, q) });
    }
    if let Some(i) = rows(area, &list, &mut ps.page, 5, tap) {
        out.cmds.push(cmds[i].clone());
    }
    out
}

pub fn missions(ps: &mut PanelState, w: &World, tap: Option<Vec2>) -> PanelOut {
    let mut out = PanelOut::default();
    let (area, closed) = frame("MISSION TERMINAL", tap);
    out.close = closed;
    let area = tabs(area, &["Kontrak VIP", "Misi"], &mut ps.tab, tap);
    let now = w.time;
    let mut list = Vec::new();
    let mut cmds: Vec<Option<Cmd>> = Vec::new();
    if ps.tab == 0 {
        for c in &w.company.board.list {
            let (sub, action, cmd) = match c.status {
                Status::Offered => (
                    format!("{} | Reward {} | Waktu {}", c.orders_text(), fmt_cr(c.reward), dur_text(c.duration)),
                    "Terima".to_string(),
                    Some(Cmd::AcceptContract(c.id)),
                ),
                Status::Active => (
                    format!("{} | sisa {} | gagal = -50% uang", c.orders_text(), dur_text(c.remaining(now))),
                    "Kirim".to_string(),
                    Some(Cmd::Deliver(c.id)),
                ),
                Status::Completed => (format!("SELESAI +{} (bonus {})", fmt_cr(c.reward), fmt_cr(c.bonus_paid)), String::new(), None),
                Status::Failed => (format!("GAGAL, penalti {}", fmt_cr(c.penalty_paid)), String::new(), None),
            };
            list.push(Row { title: format!("{} - {} [{}*]", c.customer.name(), c.title, c.customer.difficulty()), sub, enabled: cmd.is_some(), action });
            cmds.push(cmd);
        }
    } else {
        for m in &w.company.missions.list {
            let loc = m.location.map(|p| p.def().name).unwrap_or("Bebas");
            let (action, cmd) = match m.status {
                MStatus::Offered => ("Terima".to_string(), Some(Cmd::AcceptMission(m.id))),
                MStatus::Active => (String::new(), None),
                MStatus::Done => ("Selesai".to_string(), None),
                MStatus::Failed => ("Gagal".to_string(), None),
            };
            let time = match (m.status, m.deadline) {
                (MStatus::Active, Some(d)) => format!(" | sisa {}", dur_text(d - now)),
                (_, _) => match m.time_limit {
                    Some(t) => format!(" | batas {}", dur_text(t)),
                    None => String::new(),
                },
            };
            list.push(Row {
                title: format!("{} [{}] {}", m.title, m.kind.name(), "*".repeat(m.difficulty as usize)),
                sub: format!("{} ({}/{}) | {} | {}{}", m.objective, m.progress.min(m.target), m.target, loc, fmt_cr(m.reward), time),
                enabled: cmd.is_some(),
                action,
            });
            cmds.push(cmd);
        }
    }
    if let Some(i) = rows(area, &list, &mut ps.page, 5, tap) {
        if let Some(Some(c)) = cmds.get(i) {
            out.cmds.push(c.clone());
        }
    }
    out
}

pub fn upgrades(ps: &mut PanelState, w: &World, tap: Option<Vec2>) -> PanelOut {
    let mut out = PanelOut::default();
    let (area, closed) = frame("UPGRADE STATION", tap);
    out.close = closed;
    let ship = &w.company.ship;
    draw_text(&fmt_cr(w.company.credits), area.x, area.y + u() * 12.0, u() * 15.0, Color::new(1.0, 0.9, 0.3, 1.0));
    let area = Rect::new(area.x, area.y + u() * 18.0, area.w, area.h - u() * 18.0);
    let mut list = Vec::new();
    for k in ALL_UPGRADES {
        let lv = ship.upgrades.level(k);
        let maxed = lv >= MAX_LEVEL;
        let cost = k.cost(lv);
        list.push(Row {
            title: format!("{}  Lv {}/{}", k.name(), lv, MAX_LEVEL),
            sub: k.desc().to_string(),
            action: if maxed { "MAX".to_string() } else { fmt_cr(cost) },
            enabled: !maxed && w.company.credits >= cost,
        });
    }
    if let Some(i) = rows(area, &list, &mut ps.page, 5, tap) {
        out.cmds.push(Cmd::Upgrade(ALL_UPGRADES[i]));
    }
    out
}

pub fn rest(w: &World, can_save: bool, tap: Option<Vec2>) -> PanelOut {
    let mut out = PanelOut::default();
    let (area, closed) = frame("REST AREA", tap);
    out.close = closed;
    let k = u();
    let bw = 200.0 * k;
    let bh = 32.0 * k;
    let x = area.x + area.w * 0.5 - bw * 0.5;
    if button(Rect::new(x, area.y + 10.0 * k, bw, bh), "Istirahat (pulihkan HP)", tap, true) {
        out.cmds.push(Cmd::Rest);
    }
    text_c(&format!("Simpan game ({})", clock_label(w)), area.x + area.w * 0.5, area.y + 64.0 * k, 14.0 * k, c_dim());
    for s in 0..3 {
        let r = Rect::new(x, area.y + 76.0 * k + s as f32 * (bh + 6.0 * k), bw, bh);
        if button(r, &format!("Simpan ke Slot {}", s + 1), tap, can_save) {
            out.save_slot = Some(s);
        }
    }
    if !can_save {
        text_c("Hanya host / single-player yang bisa menyimpan.", area.x + area.w * 0.5, area.y + area.h - 14.0 * k, 12.0 * k, c_warn());
    }
    out
}

fn clock_label(w: &World) -> String {
    crate::common::clock_text(w.time)
}
