//! Dapur / laboratorium: adegan kompor 3D, deretan slot produksi, dan daftar resep bergambar.
use crate::ui::text::{draw_text, measure_text};
use super::*;
use crate::common::{clip, fmt_cr};
use crate::crafting::cooking::stage_name;
use crate::crafting::processing::{max_jobs, missing_machine, production_cost};
use crate::crafting::recipes::{needs_lab, RECIPES};
use crate::economy::inventory::stack_count;
use crate::engine::renderer::Renderer;
use crate::world::{Cmd, World};

const PER_PAGE: usize = 3;
const SLOTS: usize = 8;

fn teal() -> Color {
    Color::from_rgba(70, 230, 190, 255)
}

fn mmss(s: f32) -> String {
    let s = s.max(0.0).ceil() as i32;
    format!("{:02}:{:02}", s / 60, s % 60)
}

pub fn draw(ps: &mut PanelState, w: &World, view: &mut Renderer, time: f32, tap: Option<Vec2>) -> PanelOut {
    let mut out = PanelOut::default();
    let sw = screen_width();
    let sh = screen_height();
    let k = u();
    let ship = &w.company.ship;
    let jobs = &w.company.jobs;
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(12, 18, 22, 255));
    let left_w = sw * 0.58;

    // ---------- adegan ----------
    let scene = Rect::new(8.0 * k, 36.0 * k, left_w - 12.0 * k, sh - 116.0 * k);
    view.vignette(if ps.lab_only { 'B' } else { 'F' }, scene, time);
    draw_rectangle_lines(scene.x, scene.y, scene.w, scene.h, 3.0, Color::from_rgba(60, 76, 84, 255));
    out.close = button(Rect::new(8.0 * k, 6.0 * k, 46.0 * k, 26.0 * k), "<", tap, true);
    draw_text(if ps.lab_only { "Laboratorium" } else { "Kompor" }, 62.0 * k, 26.0 * k, 20.0 * k, teal());

    // spanduk status
    let banner = match jobs.first() {
        Some(j) => {
            let frac = j.elapsed / j.total.max(0.01);
            format!("{}: {} {}%", RECIPES[j.recipe].product.def().name, stage_name(frac), (frac * 100.0) as i32)
        }
        None => "Menunggu koki untuk memasak".to_string(),
    };
    let br = Rect::new(scene.x + scene.w * 0.08, scene.y + 6.0 * k, scene.w * 0.84, 22.0 * k);
    draw_rectangle(br.x, br.y, br.w, br.h, Color::from_rgba(44, 34, 22, 235));
    draw_rectangle_lines(br.x, br.y, br.w, br.h, 2.0, Color::from_rgba(150, 116, 70, 255));
    text_c(&clip(&banner, 46), br.x + br.w * 0.5, br.y + br.h * 0.5, 12.0 * k, Color::from_rgba(255, 224, 160, 255));

    // waktu tersisa
    let remain = jobs.first().map(|j| mmss((j.total - j.elapsed) / ship.speed_mult().max(0.1)));
    let tr = Rect::new(scene.x + scene.w * 0.5 - 40.0 * k, scene.y + scene.h - 22.0 * k, 80.0 * k, 18.0 * k);
    draw_rectangle(tr.x, tr.y, tr.w, tr.h, Color::from_rgba(40, 12, 10, 230));
    text_c(remain.as_deref().unwrap_or("--:--"), tr.x + tr.w * 0.5, tr.y + tr.h * 0.5, 13.0 * k, Color::from_rgba(255, 120, 90, 255));

    // ---------- slot produksi ----------
    let gap = 4.0 * k;
    let s = ((scene.w - gap * (SLOTS as f32 - 1.0)) / SLOTS as f32).min(44.0 * k);
    let sy = sh - 72.0 * k;
    let open = max_jobs(ship).min(SLOTS);
    for i in 0..SLOTS {
        let x = scene.x + i as f32 * (s + gap);
        let locked = i >= open && i >= jobs.len();
        let fill = if locked { Color::from_rgba(20, 52, 66, 255) } else { Color::from_rgba(24, 74, 52, 255) };
        draw_rectangle(x, sy, s, s, fill);
        draw_rectangle_lines(x, sy, s, s, 2.0, if locked { Color::from_rgba(50, 110, 130, 255) } else { teal() });
        if let Some(j) = jobs.get(i) {
            icons::item(RECIPES[j.recipe].product, x + s * 0.12, sy + s * 0.08, s * 0.76);
            bar(x + 2.0, sy + s - 6.0 * k, s - 4.0, 4.0 * k, j.elapsed / j.total.max(0.01), teal());
        } else if locked {
            icons::lock(x + s * 0.2, sy + s * 0.2, s * 0.6);
        }
    }
    draw_text(&format!("Antrian {}/{}   Kecepatan x{:.2}", jobs.len(), max_jobs(ship), ship.speed_mult()), scene.x, sh - 10.0 * k, 12.0 * k, c_dim());

    // ---------- daftar resep ----------
    let panel = Rect::new(left_w + 4.0 * k, 6.0 * k, sw - left_w - 12.0 * k, sh - 12.0 * k);
    draw_rectangle(panel.x, panel.y, panel.w, panel.h, Color::from_rgba(14, 58, 58, 255));
    draw_rectangle_lines(panel.x, panel.y, panel.w, panel.h, 2.0, teal());
    draw_text(if ps.lab_only { "Resep Laboratorium" } else { "Resep Makanan" }, panel.x + 8.0 * k, panel.y + 18.0 * k, 15.0 * k, teal());
    draw_text(&fmt_cr(w.company.credits), panel.x + 8.0 * k, panel.y + 34.0 * k, 12.0 * k, Color::from_rgba(255, 220, 90, 255));

    let list: Vec<usize> = (0..RECIPES.len()).filter(|i| !ps.lab_only || needs_lab(&RECIPES[*i])).collect();
    let pages = ((list.len() + PER_PAGE - 1) / PER_PAGE).max(1);
    ps.page = ps.page.min(pages - 1);
    let nav_h = 24.0 * k;
    let top = panel.y + 40.0 * k;
    let card_h = (panel.y + panel.h - nav_h - 8.0 * k - top) / PER_PAGE as f32;
    for (n, &ri) in list.iter().skip(ps.page * PER_PAGE).take(PER_PAGE).enumerate() {
        let r = &RECIPES[ri];
        let d = r.product.def();
        let c = Rect::new(panel.x + 4.0 * k, top + n as f32 * card_h, panel.w - 8.0 * k, card_h - 4.0 * k);
        draw_rectangle(c.x, c.y, c.w, c.h, Color::from_rgba(18, 82, 80, 255));
        draw_text(&clip(d.name, 24), c.x + 6.0 * k, c.y + 14.0 * k, 13.0 * k, WHITE);
        let own = format!("Punya:{}", stack_count(&ship.storage, r.product));
        let m = measure_text(&own, None, (10.0 * k) as u16, 1.0);
        draw_text(&own, c.x + c.w - m.width - 6.0 * k, c.y + 13.0 * k, 10.0 * k, c_dim());

        let is = (c.h - 38.0 * k).clamp(20.0 * k, 38.0 * k);
        let iy = c.y + 19.0 * k;
        draw_rectangle(c.x + 6.0 * k, iy, is, is, Color::from_rgba(24, 56, 110, 255));
        draw_rectangle_lines(c.x + 6.0 * k, iy, is, is, 2.0, Color::from_rgba(90, 150, 255, 255));
        icons::item(r.product, c.x + 6.0 * k + is * 0.1, iy + is * 0.1, is * 0.8);
        let mut x = c.x + 14.0 * k + is;
        for (item, q) in r.inputs {
            let have = stack_count(&ship.storage, *item);
            icons::item(*item, x, iy, 16.0 * k);
            let col = if have >= *q { Color::from_rgba(150, 255, 170, 255) } else { c_warn() };
            draw_text(&format!("{}/{}", have, q), x, iy + 27.0 * k, 11.0 * k, col);
            x += 34.0 * k;
        }
        let missing = missing_machine(ship, ri);
        let cost = production_cost(ship, ri);
        let has_all = r.inputs.iter().all(|(i, q)| stack_count(&ship.storage, *i) >= *q);
        let (info, col) = match missing {
            Some(m) => (format!("Butuh mesin: {}", m.def().name), c_warn()),
            None => (format!("{}  biaya {}  jual ~{}", mmss(r.time), fmt_cr(cost), fmt_cr(d.sell)), Color::from_rgba(150, 255, 170, 255)),
        };
        draw_text(&clip(&info, 40), c.x + 6.0 * k, c.y + c.h - 6.0 * k, 10.0 * k, col);
        let bw = 62.0 * k;
        let b = Rect::new(c.x + c.w - bw - 6.0 * k, c.y + 22.0 * k, bw, 26.0 * k);
        let ok = missing.is_none() && has_all && w.company.credits >= cost && jobs.len() < max_jobs(ship);
        if button(b, "Buat", tap, ok) {
            out.cmds.push(Cmd::StartJob(ri));
        }
    }
    pager(Rect::new(panel.x + 4.0 * k, panel.y + panel.h - nav_h - 4.0 * k, panel.w - 8.0 * k, nav_h), &mut ps.page, pages, tap);
    draw_text("Bahan diambil dari Storage kapal", panel.x + 62.0 * k, panel.y + panel.h - 2.0 * k - nav_h, 9.0 * k, c_dim());
    out
}
