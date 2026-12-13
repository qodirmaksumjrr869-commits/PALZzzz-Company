//! UI immediate-mode bertema terminal industri oranye. Semua ukuran relatif terhadap tinggi layar.
pub mod text;
use text::{draw_text, measure_text};
pub mod hotbar;
pub mod hud;
pub mod icons;
pub mod inventory_ui;
pub mod kitchen_ui;
pub mod main_menu;
pub mod marketplace_ui;
pub mod mobile_controls;
pub mod settings;
pub mod ship_ui;

use crate::world::Cmd;
use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashSet;

/// Satuan UI: layar setinggi 360 unit.
pub fn u() -> f32 {
    screen_height() / 360.0
}

pub fn c_bg() -> Color {
    Color::new(0.07, 0.04, 0.03, 0.95)
}
pub fn c_accent() -> Color {
    Color::new(1.0, 0.56, 0.16, 1.0)
}
pub fn c_dim() -> Color {
    Color::new(0.74, 0.66, 0.58, 1.0)
}
pub fn c_warn() -> Color {
    Color::new(1.0, 0.45, 0.35, 1.0)
}

/// Fase sentuhan yang sudah dibersihkan.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ph {
    Down,
    Move,
    Up,
}

/// Satu kejadian sentuhan pada frame ini.
#[derive(Clone, Copy, Debug)]
pub struct TouchEv {
    pub id: u64,
    pub pos: Vec2,
    pub ph: Ph,
}

thread_local! {
    static KNOWN: RefCell<HashSet<u64>> = RefCell::new(HashSet::new());
    static FRAME: RefCell<Vec<TouchEv>> = RefCell::new(Vec::new());
}

/// Baca sentuhan mentah dan bersihkan. WAJIB dipanggil tepat sekali per frame (awal `Game::frame`).
///
/// Perbaikan bug "kadang tidak menerima sentuhan": pada frame lambat (renderer perangkat lunak),
/// ketukan singkat bisa mulai dan berakhir dalam SATU frame sehingga fase `Started` hilang dan
/// ketukan tidak terdeteksi. Di sini ketukan seperti itu dijadikan pasangan Down+Up, sentuhan yang
/// awalnya terlewat dijadikan Down, dan sentuhan yang lenyap tanpa `Ended` dijadikan Up
/// (agar joystick/kamera tidak macet).
pub fn input_begin() {
    let raw = touches();
    let mut out: Vec<TouchEv> = Vec::new();
    KNOWN.with(|k| {
        let mut known = k.borrow_mut();
        let mut seen: HashSet<u64> = HashSet::new();
        for t in &raw {
            seen.insert(t.id);
            match t.phase {
                TouchPhase::Started => {
                    known.insert(t.id);
                    out.push(TouchEv { id: t.id, pos: t.position, ph: Ph::Down });
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if !known.contains(&t.id) {
                        out.push(TouchEv { id: t.id, pos: t.position, ph: Ph::Down });
                    }
                    known.remove(&t.id);
                    out.push(TouchEv { id: t.id, pos: t.position, ph: Ph::Up });
                }
                _ => {
                    if known.contains(&t.id) {
                        out.push(TouchEv { id: t.id, pos: t.position, ph: Ph::Move });
                    } else {
                        known.insert(t.id);
                        out.push(TouchEv { id: t.id, pos: t.position, ph: Ph::Down });
                    }
                }
            }
        }
        let lost: Vec<u64> = known.iter().filter(|id| !seen.contains(*id)).copied().collect();
        for id in lost {
            known.remove(&id);
            out.push(TouchEv { id, pos: Vec2::ZERO, ph: Ph::Up });
        }
    });
    FRAME.with(|f| {
        *f.borrow_mut() = out;
    });
}

/// Kejadian sentuhan frame ini (hasil `input_begin`).
pub fn frame_touches() -> Vec<TouchEv> {
    FRAME.with(|f| f.borrow().clone())
}

/// Satu ketukan (sentuh/klik) pada frame ini.
pub fn tap() -> Option<Vec2> {
    let t: Option<Vec2> = FRAME.with(|f| f.borrow().iter().find(|e| e.ph == Ph::Down).map(|e| e.pos));
    if t.is_some() {
        return t;
    }
    if is_mouse_button_pressed(MouseButton::Left) {
        let (x, y) = mouse_position();
        return Some(vec2(x, y));
    }
    None
}

pub fn text_c(text: &str, cx: f32, cy: f32, size: f32, color: Color) {
    let d = measure_text(text, None, size as u16, 1.0);
    draw_text(text, cx - d.width * 0.5, cy + d.height * 0.5, size, color);
}

/// Potong teks (dengan "..") sampai lebarnya muat.
pub fn fit(text: &str, size: f32, max_w: f32) -> String {
    let wide = |s: &str| measure_text(s, None, size as u16, 1.0).width > max_w;
    if !wide(text) {
        return text.to_string();
    }
    let mut s = text.to_string();
    while !s.is_empty() && wide(&format!("{}..", s)) {
        s.pop();
    }
    format!("{}..", s)
}

pub fn button(r: Rect, label: &str, tap: Option<Vec2>, enabled: bool) -> bool {
    let hover = tap.map_or(false, |p| r.contains(p));
    let fill = if !enabled {
        Color::new(0.12, 0.09, 0.08, 0.9)
    } else if hover {
        Color::new(0.5, 0.24, 0.05, 1.0)
    } else {
        Color::new(0.2, 0.09, 0.04, 0.95)
    };
    draw_rectangle(r.x, r.y, r.w, r.h, fill);
    let border = if enabled { c_accent() } else { Color::new(0.38, 0.3, 0.26, 1.0) };
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, border);
    let mut size = (r.h * 0.5).min(u() * 20.0);
    // kecilkan teks agar tidak keluar dari tombol
    let w = measure_text(label, None, size as u16, 1.0).width;
    let max = r.w - 8.0;
    if w > max {
        size *= max / w;
    }
    let col = if enabled { WHITE } else { c_dim() };
    text_c(label, r.x + r.w * 0.5, r.y + r.h * 0.5, size, col);
    enabled && hover
}

pub fn bar(x: f32, y: f32, w: f32, h: f32, frac: f32, color: Color) {
    draw_rectangle(x, y, w, h, Color::new(0.0, 0.0, 0.0, 0.55));
    draw_rectangle(x, y, w * frac.clamp(0.0, 1.0), h, color);
    draw_rectangle_lines(x, y, w, h, 1.0, Color::new(1.0, 1.0, 1.0, 0.5));
}

/// Bingkai panel layar penuh. Mengembalikan (area isi, tombol X ditekan).
pub fn frame(title: &str, tap: Option<Vec2>) -> (Rect, bool) {
    let sw = screen_width();
    let sh = screen_height();
    let m = u() * 6.0;
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.0, 0.0, 0.0, 0.55));
    let r = Rect::new(m, m, sw - 2.0 * m, sh - 2.0 * m);
    draw_rectangle(r.x, r.y, r.w, r.h, c_bg());
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, c_accent());
    draw_text(title, r.x + u() * 10.0, r.y + u() * 24.0, u() * 22.0, c_accent());
    let close = Rect::new(r.x + r.w - u() * 60.0, r.y + u() * 6.0, u() * 52.0, u() * 26.0);
    let closed = button(close, "X", tap, true);
    (Rect::new(r.x + u() * 8.0, r.y + u() * 40.0, r.w - u() * 16.0, r.h - u() * 48.0), closed)
}

/// Baris tab. Mengembalikan sisa area di bawah tab.
pub fn tabs(area: Rect, names: &[&str], cur: &mut usize, tap: Option<Vec2>) -> Rect {
    let h = u() * 26.0;
    let w = (area.w / names.len().max(1) as f32).min(u() * 130.0);
    for (i, n) in names.iter().enumerate() {
        let r = Rect::new(area.x + i as f32 * (w + u() * 4.0), area.y, w, h);
        let active = *cur == i;
        if button(r, n, tap, !active) {
            *cur = i;
        }
    }
    Rect::new(area.x, area.y + h + u() * 6.0, area.w, area.h - h - u() * 6.0)
}

pub struct Row {
    pub title: String,
    pub sub: String,
    pub action: String,
    pub enabled: bool,
}

/// Daftar baris dengan tombol aksi dan halaman. Mengembalikan indeks baris yang aksinya ditekan.
pub fn rows(area: Rect, list: &[Row], page: &mut usize, per_page: usize, tap: Option<Vec2>) -> Option<usize> {
    let pages = ((list.len() + per_page - 1) / per_page).max(1);
    if *page >= pages {
        *page = pages - 1;
    }
    let nav_h = u() * 26.0;
    let row_h = ((area.h - nav_h - u() * 4.0) / per_page as f32).max(u() * 20.0);
    let start = *page * per_page;
    let mut pressed = None;
    for k in 0..per_page {
        let i = start + k;
        if i >= list.len() {
            break;
        }
        let row = &list[i];
        let y = area.y + k as f32 * row_h;
        let bg = if k % 2 == 0 { Color::new(0.17, 0.1, 0.07, 0.9) } else { Color::new(0.11, 0.06, 0.04, 0.9) };
        draw_rectangle(area.x, y, area.w, row_h - 2.0, bg);
        let bw = area.w * 0.2;
        draw_text(&crate::common::clip(&row.title, 46), area.x + u() * 6.0, y + row_h * 0.42, (row_h * 0.38).min(u() * 17.0), WHITE);
        draw_text(&crate::common::clip(&row.sub, 78), area.x + u() * 6.0, y + row_h * 0.82, (row_h * 0.27).min(u() * 13.0), c_dim());
        let br = Rect::new(area.x + area.w - bw - u() * 4.0, y + row_h * 0.12, bw, row_h * 0.72);
        if button(br, &row.action, tap, row.enabled) {
            pressed = Some(i);
        }
    }
    pager(Rect::new(area.x, area.y + area.h - nav_h, area.w, nav_h), page, pages, tap);
    pressed
}

/// Tombol halaman sebelumnya / berikutnya.
pub fn pager(r: Rect, page: &mut usize, pages: usize, tap: Option<Vec2>) {
    let bw = u() * 50.0;
    if button(Rect::new(r.x, r.y, bw, r.h), "<", tap, *page > 0) {
        *page -= 1;
    }
    if button(Rect::new(r.x + r.w - bw, r.y, bw, r.h), ">", tap, *page + 1 < pages) {
        *page += 1;
    }
    text_c(&format!("{}/{}", *page + 1, pages), r.x + r.w * 0.5, r.y + r.h * 0.5, u() * 15.0, c_dim());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    None,
    Inventory,
    Market,
    Cockpit,
    Storage,
    Processing,
    Missions,
    Upgrades,
    Rest,
}

pub struct PanelState {
    pub panel: Panel,
    pub tab: usize,
    pub page: usize,
    pub qty: u32,
    pub lab_only: bool,
}

impl PanelState {
    pub fn new() -> PanelState {
        PanelState { panel: Panel::None, tab: 0, page: 0, qty: 1, lab_only: false }
    }
    pub fn open(&mut self, p: Panel, tab: usize) {
        self.panel = p;
        self.tab = tab;
        self.page = 0;
        self.lab_only = false;
    }
}

#[derive(Default)]
pub struct PanelOut {
    pub cmds: Vec<Cmd>,
    pub close: bool,
    pub save_slot: Option<usize>,
    /// 1 = kamera luar, 2 = setir mode roda
    pub view: u8,
}

/// Tombol pengubah jumlah (1/5/25) di pojok kanan atas area.
pub fn qty_button(area: Rect, qty: &mut u32, tap: Option<Vec2>) {
    let r = Rect::new(area.x + area.w - u() * 90.0, area.y, u() * 90.0, u() * 26.0);
    if button(r, &format!("Jumlah x{}", *qty), tap, true) {
        *qty = match *qty {
            1 => 5,
            5 => 25,
            _ => 1,
        };
    }
}
