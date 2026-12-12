use super::*;
use crate::common::{clip, fmt_cr};
use crate::economy::inventory::{stack_count, Category, ALL_ITEMS};
use crate::economy::pricing::{buy_price, sell_price};
use crate::world::{Cmd, World};

/// GALACTIC MARKETPLACE: tab Beli / Jual / Riwayat.
pub fn draw(ps: &mut PanelState, w: &World, me: u32, tap: Option<Vec2>) -> PanelOut {
    let mut out = PanelOut::default();
    let (area, closed) = frame("GALACTIC MARKETPLACE", tap);
    out.close = closed;
    let p = match w.player(me) {
        Some(p) => p,
        None => return out,
    };
    let planet = w.company.last_planet;
    let ship = &w.company.ship;
    let top = area;
    let area = tabs(area, &["Beli", "Jual", "Riwayat"], &mut ps.tab, tap);
    qty_button(top, &mut ps.qty, tap);
    draw_text(
        &format!("{}  |  Pasar: {}", fmt_cr(w.company.credits), planet.def().name),
        area.x,
        area.y + u() * 12.0,
        u() * 14.0,
        Color::new(1.0, 0.9, 0.3, 1.0),
    );
    let area = Rect::new(area.x, area.y + u() * 18.0, area.w, area.h - u() * 18.0);
    let qty = ps.qty;

    match ps.tab {
        0 => {
            let mut list = Vec::new();
            let mut cmds = Vec::new();
            for k in ALL_ITEMS {
                let d = k.def();
                if !d.shop {
                    continue;
                }
                let e = w.company.market.entry(*k);
                let price = buy_price(e, planet);
                let owned = k.is_machine() && ship.has(*k);
                let q = if k.is_machine() { 1 } else { qty };
                let ok = !owned && e.stock >= q && w.company.credits >= price * q as i64;
                let label = if owned { "Dimiliki".to_string() } else { format!("{}", fmt_cr(price * q as i64)) };
                list.push(Row {
                    title: format!("{}  {}", d.name, fmt_cr(price)),
                    sub: format!("Stok {} | {} | {}", e.stock, d.cat.name(), clip(d.desc, 44)),
                    action: label,
                    enabled: ok,
                });
                cmds.push(Cmd::Buy(*k, q));
            }
            if let Some(i) = rows(area, &list, &mut ps.page, 5, tap) {
                out.cmds.push(cmds[i].clone());
            }
        }
        1 => {
            let mut list = Vec::new();
            let mut cmds = Vec::new();
            for k in ALL_ITEMS {
                let d = k.def();
                if d.sell <= 0 {
                    continue;
                }
                let bonus = if d.cat == Category::Food { ship.sell_bonus() } else { 0.0 };
                let price = sell_price(w.company.market.entry(*k), planet, bonus);
                for from_storage in [false, true] {
                    let avail = if from_storage { stack_count(&ship.storage, *k) } else { p.inv.free_qty(*k) };
                    if avail == 0 {
                        continue;
                    }
                    let q = qty.min(avail);
                    list.push(Row {
                        title: format!("{} x{}  @ {}", d.name, avail, fmt_cr(price)),
                        sub: format!("{} | permintaan x{:.2}", if from_storage { "Storage kapal" } else { "Inventori" }, w.company.market.entry(*k).demand),
                        action: format!("Jual {}", q),
                        enabled: true,
                    });
                    cmds.push(Cmd::Sell(*k, q, from_storage));
                }
            }
            if list.is_empty() {
                draw_text("Tidak ada barang yang bisa dijual.", area.x + u() * 6.0, area.y + u() * 30.0, u() * 16.0, c_dim());
            }
            if let Some(i) = rows(area, &list, &mut ps.page, 5, tap) {
                out.cmds.push(cmds[i].clone());
            }
        }
        _ => {
            let mut list = Vec::new();
            for t in w.company.history.iter() {
                list.push(Row {
                    title: format!("{}", t.text),
                    sub: format!("{}  {}", crate::common::clock_text(t.t), fmt_cr(t.amount)),
                    action: String::new(),
                    enabled: false,
                });
            }
            let _ = rows(area, &list, &mut ps.page, 5, tap);
        }
    }
    out
}
