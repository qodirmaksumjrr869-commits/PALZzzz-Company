//! Panel terminal di dalam pesawat: cockpit, storage, pengolahan, misi/kontrak, upgrade, istirahat.
use super::*;
use crate::common::{clip, dur_text, fmt_cr};
use crate::crafting::cooking::stage_name;
use crate::crafting::processing::{max_jobs, missing_machine, production_cost};
use crate::crafting::recipes::{needs_lab, RECIPES};
use crate::economy::contracts::Status;
use crate::economy::inventory::{stack_count, Category, ALL_ITEMS};
use crate::missions::mission::MStatus;
use crate::planets::ALL_PLANETS;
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
    let area2 = Rect::new(area.x, area.y + 36.0 * k, area.w, area.h - 36.0 * k);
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

pub fn processing(ps: &mut PanelState, w: &World, tap: Option<Vec2>) -> PanelOut {
    let mut out = PanelOut::default();
    let (area, closed) = frame(if ps.lab_only { "LABORATORY" } else { "FOOD PROCESSING ROOM" }, tap);
    out.close = closed;
    let ship = &w.company.ship;
    let area = tabs(area, &["Resep", "Antrian"], &mut ps.tab, tap);
    draw_text(
        &format!("Antrian {}/{} | {} | Kecepatan x{:.2}", w.company.jobs.len(), max_jobs(ship), fmt_cr(w.company.credits), ship.speed_mult()),
        area.x,
        area.y + u() * 12.0,
        u() * 14.0,
        WHITE,
    );
    let area = Rect::new(area.x, area.y + u() * 18.0, area.w, area.h - u() * 18.0);
    let mut list = Vec::new();
    let mut idx = Vec::new();
    if ps.tab == 0 {
        for (i, r) in RECIPES.iter().enumerate() {
            if ps.lab_only && !needs_lab(r) {
                continue;
            }
            let ing: Vec<String> = r.inputs.iter().map(|(k, q)| format!("{}x {}", q, k.def().name)).collect();
            let missing = missing_machine(ship, i);
            let has_all = r.inputs.iter().all(|(k, q)| stack_count(&ship.storage, *k) >= *q);
            let cost = production_cost(ship, i);
            let sub = match missing {
                Some(m) => format!("[Butuh mesin: {}] {}", m.def().name, ing.join(" + ")),
                None => format!("{} | {:.0}s | biaya {}", ing.join(" + "), r.time, fmt_cr(cost)),
            };
            list.push(Row {
                title: format!("{}  (jual ~{})", r.product.def().name, fmt_cr(r.product.def().sell)),
                sub,
                action: "Produksi".to_string(),
                enabled: missing.is_none() && has_all && w.company.credits >= cost && w.company.jobs.len() < max_jobs(ship),
            });
            idx.push(i);
        }
        if let Some(i) = rows(area, &list, &mut ps.page, 5, tap) {
            out.cmds.push(Cmd::StartJob(idx[i]));
        }
    } else {
        for j in &w.company.jobs {
            let frac = j.elapsed / j.total.max(0.01);
            list.push(Row {
                title: format!("{}  {}%", RECIPES[j.recipe].product.def().name, (frac * 100.0) as i32),
                sub: format!("Tahap: {}", stage_name(frac)),
                action: String::new(),
                enabled: false,
            });
        }
        if list.is_empty() {
            draw_text("Tidak ada produksi berjalan.", area.x + u() * 6.0, area.y + u() * 30.0, u() * 16.0, c_dim());
        }
        let _ = rows(area, &list, &mut ps.page, 5, tap);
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
