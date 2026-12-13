//! TOKO ANTARBINTANG: adegan kios 3D dengan penjaga toko, lalu daftar barang bergambar.
use crate::ui::text::{draw_text};
use super::*;
use crate::common::{clock_text, fmt_cr};
use crate::economy::inventory::{stack_count, Category, ItemKind, ALL_ITEMS};
use crate::economy::pricing::{buy_price, sell_price};
use crate::engine::renderer::Renderer;
use crate::world::{Cmd, World};

const PER_PAGE: usize = 4;

struct Card {
    item: Option<ItemKind>,
    title: String,
    sub: String,
    action: String,
    cmd: Option<Cmd>,
}

fn cards(tab: usize, qty: u32, w: &World, me: u32) -> Vec<Card> {
    let mut list = Vec::new();
    let p = match w.player(me) {
        Some(p) => p,
        None => return list,
    };
    let planet = w.company.last_planet;
    let ship = &w.company.ship;
    match tab {
        0 | 1 => {
            for k in ALL_ITEMS {
                let d = k.def();
                if !d.shop {
                    continue;
                }
                // tab 0 = perlengkapan, tab 1 = senjata
                if (tab == 1) != (d.cat == Category::Weapon) {
                    continue;
                }
                let e = w.company.market.entry(*k);
                let price = buy_price(e, planet);
                let owned = k.is_machine() && ship.has(*k);
                let q = if k.is_machine() || k.is_weapon() { 1 } else { qty };
                let ok = !owned && e.stock >= q && w.company.credits >= price * q as i64;
                list.push(Card {
                    item: Some(*k),
                    title: d.name.to_string(),
                    sub: format!("Stok {} | {}", e.stock, d.desc),
                    action: if owned { "Dimiliki".to_string() } else { fmt_cr(price * q as i64) },
                    cmd: if ok { Some(Cmd::Buy(*k, q)) } else { None },
                });
            }
        }
        2 => {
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
                    list.push(Card {
                        item: Some(*k),
                        title: format!("{} x{}", d.name, avail),
                        sub: format!(
                            "{} | {}/unit | permintaan x{:.2}",
                            if from_storage { "Storage" } else { "Tas" },
                            fmt_cr(price),
                            w.company.market.entry(*k).demand
                        ),
                        action: format!("Jual {}", q),
                        cmd: Some(Cmd::Sell(*k, q, from_storage)),
                    });
                }
            }
        }
        _ => {
            for t in w.company.history.iter() {
                list.push(Card { item: None, title: t.text.clone(), sub: format!("{}  {}", clock_text(t.t), fmt_cr(t.amount)), action: String::new(), cmd: None });
            }
        }
    }
    list
}

pub fn draw(ps: &mut PanelState, w: &World, me: u32, view: &mut Renderer, time: f32, tap: Option<Vec2>) -> PanelOut {
    let mut out = PanelOut::default();
    let sw = screen_width();
    let sh = screen_height();
    let k = u();
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(20, 10, 10, 255));
    let left_w = sw * 0.46;

    // ---------- adegan kios ----------
    let scene = Rect::new(8.0 * k, 8.0 * k, left_w - 12.0 * k, sh - 16.0 * k);
    view.vignette('K', scene, time);
    draw_rectangle_lines(scene.x, scene.y, scene.w, scene.h, 3.0, Color::from_rgba(120, 66, 40, 255));
    let sign = Rect::new(scene.x + scene.w * 0.12, scene.y + 8.0 * k, scene.w * 0.76, 30.0 * k);
    draw_rectangle(sign.x, sign.y, sign.w, sign.h, Color::from_rgba(226, 212, 176, 255));
    draw_rectangle_lines(sign.x, sign.y, sign.w, sign.h, 3.0, Color::from_rgba(90, 50, 30, 255));
    text_c("TOKO PALZzz", sign.x + sign.w * 0.5, sign.y + sign.h * 0.5, 19.0 * k, Color::from_rgba(70, 34, 24, 255));
    let line = match ps.tab {
        0 => "Grrk! Lihat-lihat dulu, kru.",
        1 => "Senjata bagus, harga bagus. Grrk!",
        2 => "Bawa apa dari luar sana?",
        _ => "Semua tercatat di buku.",
    };
    let bubble = Rect::new(scene.x + 8.0 * k, scene.y + scene.h - 30.0 * k, scene.w - 16.0 * k, 22.0 * k);
    draw_rectangle(bubble.x, bubble.y, bubble.w, bubble.h, Color::new(0.05, 0.02, 0.02, 0.85));
    text_c(line, bubble.x + bubble.w * 0.5, bubble.y + bubble.h * 0.5, 12.0 * k, Color::from_rgba(255, 214, 150, 255));

    // ---------- daftar ----------
    let panel = Rect::new(left_w + 4.0 * k, 8.0 * k, sw - left_w - 12.0 * k, sh - 16.0 * k);
    let area = tabs(Rect::new(panel.x, panel.y, panel.w - 40.0 * k, panel.h), &["Beli", "Senjata", "Jual", "Riwayat"], &mut ps.tab, tap);
    out.close = button(Rect::new(panel.x + panel.w - 34.0 * k, panel.y, 34.0 * k, 26.0 * k), "X", tap, true);
    draw_text(
        &format!("{}  |  Pasar: {}", fmt_cr(w.company.credits), w.company.last_planet.def().name),
        area.x,
        area.y + 16.0 * k,
        14.0 * k,
        Color::from_rgba(255, 220, 90, 255),
    );
    if ps.tab == 0 || ps.tab == 2 {
        qty_button(Rect::new(panel.x, area.y, panel.w, 26.0 * k), &mut ps.qty, tap);
    }

    let list = cards(ps.tab, ps.qty, w, me);
    let pages = ((list.len() + PER_PAGE - 1) / PER_PAGE).max(1);
    ps.page = ps.page.min(pages - 1);
    let nav_h = 26.0 * k;
    let top = area.y + 30.0 * k;
    let card_h = (panel.y + panel.h - nav_h - 4.0 * k - top) / PER_PAGE as f32;
    if list.is_empty() {
        draw_text("Belum ada apa-apa di sini.", panel.x + 6.0 * k, top + 24.0 * k, 14.0 * k, c_dim());
    }
    for (n, card) in list.iter().skip(ps.page * PER_PAGE).take(PER_PAGE).enumerate() {
        let c = Rect::new(panel.x, top + n as f32 * card_h, panel.w, card_h - 4.0 * k);
        draw_rectangle(c.x, c.y, c.w, c.h, Color::from_rgba(52, 26, 20, 255));
        draw_rectangle_lines(c.x, c.y, c.w, c.h, 2.0, Color::from_rgba(130, 74, 44, 255));
        let is = c.h - 10.0 * k;
        let mut tx = c.x + 8.0 * k;
        if let Some(item) = card.item {
            draw_rectangle(c.x + 5.0 * k, c.y + 5.0 * k, is, is, Color::from_rgba(24, 14, 12, 255));
            icons::item(item, c.x + 5.0 * k + is * 0.1, c.y + 5.0 * k + is * 0.1, is * 0.8);
            tx = c.x + is + 12.0 * k;
        }
        let bw = if card.action.is_empty() { 0.0 } else { 88.0 * k };
        let max_w = c.x + c.w - bw - tx - 14.0 * k;
        draw_text(&fit(&card.title, 13.0 * k, max_w), tx, c.y + c.h * 0.42, 13.0 * k, WHITE);
        draw_text(&fit(&card.sub, 10.0 * k, max_w), tx, c.y + c.h * 0.78, 10.0 * k, c_dim());
        if !card.action.is_empty() {
            let b = Rect::new(c.x + c.w - bw - 6.0 * k, c.y + c.h * 0.16, bw, c.h * 0.68);
            if button(b, &card.action, tap, card.cmd.is_some()) {
                if let Some(cmd) = &card.cmd {
                    out.cmds.push(cmd.clone());
                }
            }
        }
    }
    pager(Rect::new(panel.x, panel.y + panel.h - nav_h, panel.w, nav_h), &mut ps.page, pages, tap);
    out
}
