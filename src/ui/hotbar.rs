//! Hotbar 10 slot barang + 4 slot khusus senjata (jarak dekat / jauh).
//! Semuanya cukup diketuk di layar: slot kosong membuka pemilih cepat, tanpa masuk ke tas.
use crate::ui::text::{draw_text};
use super::*;
use crate::economy::inventory::ItemKind;
use crate::player::{PlayerData, HOTBAR, WEAPON_SLOTS};
use crate::world::Cmd;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pick {
    Hot(usize),
    Weapon(usize),
}

pub struct HotbarUi {
    pick: Option<Pick>,
    page: usize,
    /// mode ubah: mengetuk slot mana pun membuka pemilih
    edit: bool,
}

const SLOT: f32 = 26.0;
const GAP: f32 = 3.0;
const WSLOT: f32 = 28.0;
const PER_PAGE: usize = 5;
const ROW: f32 = 22.0;

fn hot_rect(i: usize) -> Rect {
    let k = u();
    let s = SLOT * k;
    let gap = GAP * k;
    let n = HOTBAR as f32;
    let total = s * n + gap * (n - 1.0);
    let x0 = screen_width() * 0.5 - total * 0.5;
    Rect::new(x0 + i as f32 * (s + gap), screen_height() - s - 5.0 * k, s, s)
}

fn weapon_rect(i: usize) -> Rect {
    let k = u();
    let s = WSLOT * k;
    let gap = GAP * k;
    let n = WEAPON_SLOTS as f32;
    let total = s * n + gap * (n - 1.0);
    let x0 = screen_width() * 0.5 - total * 0.5;
    let y = screen_height() - SLOT * k - 5.0 * k - s - 4.0 * k;
    Rect::new(x0 + i as f32 * (s + gap), y, s, s)
}

fn edit_rect() -> Rect {
    let k = u();
    let r = hot_rect(0);
    let s = 24.0 * k;
    Rect::new(r.x - s - 5.0 * k, r.y + (r.h - s) * 0.5, s, s)
}

fn picker_rect() -> Rect {
    let k = u();
    let w = 260.0 * k;
    let h = (22.0 + ROW * PER_PAGE as f32 + 20.0) * k;
    let y = (weapon_rect(0).y - h - 6.0 * k).max(4.0 * k);
    Rect::new(screen_width() * 0.5 - w * 0.5, y, w, h)
}

fn candidates(me: &PlayerData, weapon: bool) -> Vec<ItemKind> {
    me.inv.stacks.iter().map(|s| s.kind).filter(|k| k.is_weapon() == weapon).collect()
}

impl HotbarUi {
    pub fn new() -> HotbarUi {
        HotbarUi { pick: None, page: 0, edit: false }
    }

    /// Area yang ditangani hotbar sendiri (sentuhan di sini tidak menggerakkan joystick/kamera).
    pub fn blocked(&self) -> Vec<Rect> {
        let mut v: Vec<Rect> = Vec::new();
        for i in 0..HOTBAR {
            v.push(hot_rect(i));
        }
        for i in 0..WEAPON_SLOTS {
            v.push(weapon_rect(i));
        }
        v.push(edit_rect());
        if self.pick.is_some() {
            v.push(picker_rect());
        }
        v
    }

    fn tap_hot(&mut self, i: usize, me: &PlayerData, cmds: &mut Vec<Cmd>) {
        if self.edit {
            self.pick = Some(Pick::Hot(i));
            self.page = 0;
            return;
        }
        match me.hot_item(i) {
            Some(kind) => {
                if me.hot_sel == i {
                    if kind == ItemKind::RescueRope {
                        cmds.push(Cmd::Rescue);
                    } else if kind == ItemKind::GrapplingHook {
                        cmds.push(Cmd::Grapple);
                    } else if matches!(kind, ItemKind::MedKit | ItemKind::OxygenCanister) {
                        cmds.push(Cmd::Use(kind));
                    } else if kind.def().slot.is_some() {
                        cmds.push(if me.inv.is_equipped(kind) { Cmd::Unequip(kind) } else { Cmd::Equip(kind) });
                    }
                } else {
                    cmds.push(Cmd::SelectHot(i));
                }
            }
            None => {
                cmds.push(Cmd::SelectHot(i));
                self.pick = Some(Pick::Hot(i));
                self.page = 0;
            }
        }
    }

    fn tap_weapon(&mut self, i: usize, me: &PlayerData, cmds: &mut Vec<Cmd>) {
        if self.edit {
            self.pick = Some(Pick::Weapon(i));
            self.page = 0;
            return;
        }
        match me.weapon_item(i) {
            Some(_) => {
                // ketuk lagi senjata yang dipegang = simpan senjata (tangan kosong)
                cmds.push(Cmd::SelectWeapon(if me.weapon_sel == i { 99 } else { i }));
            }
            None => {
                cmds.push(Cmd::SelectWeapon(i));
                self.pick = Some(Pick::Weapon(i));
                self.page = 0;
            }
        }
    }

    fn tap_picker(&mut self, pick: Pick, me: &PlayerData, p: Vec2, cmds: &mut Vec<Cmd>) {
        let k = u();
        let pr = picker_rect();
        let close = Rect::new(pr.x + pr.w - 26.0 * k, pr.y + 2.0 * k, 24.0 * k, 18.0 * k);
        if close.contains(p) {
            self.pick = None;
            return;
        }
        let list = candidates(me, matches!(pick, Pick::Weapon(_)));
        let total = list.len() + 1;
        let pages = (total + PER_PAGE - 1) / PER_PAGE;
        let pager_y = pr.y + pr.h - 20.0 * k;
        if p.y >= pager_y {
            if p.x < pr.x + pr.w * 0.5 {
                if self.page > 0 {
                    self.page -= 1;
                }
            } else if self.page + 1 < pages {
                self.page += 1;
            }
            return;
        }
        let top = pr.y + 22.0 * k;
        if p.y < top {
            return;
        }
        let row = ((p.y - top) / (ROW * k)).floor() as usize;
        if row >= PER_PAGE {
            return;
        }
        let idx = self.page * PER_PAGE + row;
        if idx >= total {
            return;
        }
        let item: Option<ItemKind> = if idx == 0 { None } else { Some(list[idx - 1]) };
        match pick {
            Pick::Hot(i) => {
                cmds.push(Cmd::SetHot(i, item));
                if item.is_some() {
                    cmds.push(Cmd::SelectHot(i));
                }
            }
            Pick::Weapon(i) => {
                cmds.push(Cmd::SetWeapon(i, item));
                if item.is_some() {
                    cmds.push(Cmd::SelectWeapon(i));
                }
            }
        }
        self.pick = None;
    }

    /// Proses ketukan lalu gambar. Mengembalikan perintah untuk dunia.
    pub fn run(&mut self, me: &PlayerData, tap: Option<Vec2>) -> Vec<Cmd> {
        let mut cmds: Vec<Cmd> = Vec::new();
        if let Some(p) = tap {
            if let Some(pick) = self.pick {
                if picker_rect().contains(p) {
                    self.tap_picker(pick, me, p, &mut cmds);
                } else {
                    self.pick = None;
                }
            } else if edit_rect().contains(p) {
                self.edit = !self.edit;
            } else {
                for i in 0..HOTBAR {
                    if hot_rect(i).contains(p) {
                        self.tap_hot(i, me, &mut cmds);
                        break;
                    }
                }
                for i in 0..WEAPON_SLOTS {
                    if weapon_rect(i).contains(p) {
                        self.tap_weapon(i, me, &mut cmds);
                        break;
                    }
                }
            }
        }
        self.draw(me);
        cmds
    }

    fn draw(&self, me: &PlayerData) {
        let k = u();
        let accent = c_accent();
        let cyan = Color::new(0.35, 0.9, 1.0, 1.0);

        // ---- slot senjata
        for i in 0..WEAPON_SLOTS {
            let r = weapon_rect(i);
            let sel = me.weapon_sel == i;
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.0, 0.05, 0.08, 0.55));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, if sel { 3.0 } else { 1.5 }, if sel { cyan } else { Color::new(0.5, 0.7, 0.8, 0.5) });
            match me.weapon_item(i) {
                Some(kind) => {
                    icons::item(kind, r.x + 3.0 * k, r.y + 3.0 * k, r.w - 6.0 * k);
                    let tag = match kind.weapon() {
                        Some(w) if w.ranged => "J",
                        _ => "D",
                    };
                    draw_text(tag, r.x + 2.0 * k, r.y + 9.0 * k, 9.0 * k, cyan);
                }
                None => text_c("+", r.x + r.w * 0.5, r.y + r.h * 0.5, 14.0 * k, Color::new(1.0, 1.0, 1.0, 0.3)),
            }
        }
        // nama senjata yang dipegang
        let wname = match me.current_weapon() {
            Some((kind, _)) => kind.def().name,
            None => "Tangan kosong",
        };
        let wr = weapon_rect(0);
        text_c(wname, screen_width() * 0.5, wr.y - 5.0 * k, 10.0 * k, cyan);

        // ---- hotbar barang
        for i in 0..HOTBAR {
            let r = hot_rect(i);
            let sel = me.hot_sel == i;
            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.5));
            draw_rectangle_lines(r.x, r.y, r.w, r.h, if sel { 3.0 } else { 1.5 }, if sel { accent } else { Color::new(1.0, 1.0, 1.0, 0.35) });
            draw_text(&format!("{}", (i + 1) % 10), r.x + 2.0 * k, r.y + 8.0 * k, 8.0 * k, Color::new(1.0, 1.0, 1.0, 0.6));
            if let Some(kind) = me.hot_item(i) {
                icons::item(kind, r.x + 3.0 * k, r.y + 4.0 * k, r.w - 6.0 * k);
                let n = me.inv.count(kind);
                if n > 1 {
                    draw_text(&format!("{}", n), r.x + r.w - 10.0 * k, r.y + r.h - 2.0 * k, 10.0 * k, WHITE);
                }
                if me.inv.is_equipped(kind) {
                    draw_rectangle(r.x + r.w - 6.0 * k, r.y + 2.0 * k, 4.0 * k, 4.0 * k, Color::new(0.3, 1.0, 0.4, 1.0));
                }
            }
        }

        // ---- tombol mode ubah
        let er = edit_rect();
        draw_rectangle(er.x, er.y, er.w, er.h, if self.edit { Color::new(0.5, 0.24, 0.05, 0.9) } else { Color::new(0.0, 0.0, 0.0, 0.5) });
        draw_rectangle_lines(er.x, er.y, er.w, er.h, 1.5, accent);
        text_c("UBAH", er.x + er.w * 0.5, er.y + er.h * 0.5, 7.5 * k, WHITE);
        if self.edit && self.pick.is_none() {
            text_c("Mode ubah: ketuk slot untuk mengganti isinya", screen_width() * 0.5, wr.y - 18.0 * k, 10.0 * k, accent);
        }

        // ---- pemilih cepat
        if let Some(pick) = self.pick {
            let pr = picker_rect();
            draw_rectangle(pr.x, pr.y, pr.w, pr.h, Color::new(0.05, 0.03, 0.02, 0.92));
            draw_rectangle_lines(pr.x, pr.y, pr.w, pr.h, 2.0, accent);
            let (title, is_weapon, slot_no) = match pick {
                Pick::Hot(i) => ("Isi slot barang", false, i + 1),
                Pick::Weapon(i) => ("Pilih senjata", true, i + 1),
            };
            draw_text(&format!("{} {}", title, slot_no), pr.x + 6.0 * k, pr.y + 14.0 * k, 12.0 * k, accent);
            let close = Rect::new(pr.x + pr.w - 26.0 * k, pr.y + 2.0 * k, 24.0 * k, 18.0 * k);
            draw_rectangle(close.x, close.y, close.w, close.h, Color::new(0.4, 0.1, 0.05, 0.9));
            text_c("X", close.x + close.w * 0.5, close.y + close.h * 0.5, 11.0 * k, WHITE);
            let list = candidates(me, is_weapon);
            let total = list.len() + 1;
            let pages = (total + PER_PAGE - 1) / PER_PAGE;
            for row in 0..PER_PAGE {
                let idx = self.page * PER_PAGE + row;
                if idx >= total {
                    break;
                }
                let y = pr.y + (22.0 + ROW * row as f32) * k;
                let bg = if row % 2 == 0 { Color::new(0.17, 0.1, 0.07, 0.9) } else { Color::new(0.11, 0.06, 0.04, 0.9) };
                draw_rectangle(pr.x + 3.0 * k, y, pr.w - 6.0 * k, ROW * k - 2.0, bg);
                if idx == 0 {
                    draw_text("(kosongkan slot)", pr.x + 10.0 * k, y + 14.0 * k, 11.0 * k, c_dim());
                } else {
                    let kind = list[idx - 1];
                    icons::item(kind, pr.x + 6.0 * k, y + 2.0 * k, 16.0 * k);
                    let d = kind.def();
                    draw_text(&fit(&format!("{} x{}", d.name, me.inv.count(kind)), 11.0 * k, pr.w - 40.0 * k), pr.x + 28.0 * k, y + 14.0 * k, 11.0 * k, WHITE);
                }
            }
            if list.is_empty() {
                let msg = if is_weapon { "Belum punya senjata. Beli di Marketplace." } else { "Tas kosong." };
                draw_text(msg, pr.x + 8.0 * k, pr.y + 22.0 * k + ROW * k * 1.7, 10.0 * k, c_dim());
            }
            let py = pr.y + pr.h - 20.0 * k;
            draw_text("<", pr.x + 12.0 * k, py + 14.0 * k, 14.0 * k, if self.page > 0 { WHITE } else { c_dim() });
            draw_text(">", pr.x + pr.w - 22.0 * k, py + 14.0 * k, 14.0 * k, if self.page + 1 < pages { WHITE } else { c_dim() });
            text_c(&format!("{}/{}", self.page + 1, pages.max(1)), pr.x + pr.w * 0.5, py + 10.0 * k, 10.0 * k, c_dim());
        }
    }
}
