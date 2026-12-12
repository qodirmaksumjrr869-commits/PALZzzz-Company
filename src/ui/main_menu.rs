//! Menu utama, Play, Multiplayer, Server List, Join (keypad IP), Lobby, Settings, Credits.
use super::settings::{self, tr, Settings};
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuScene {
    Main,
    Play,
    Continue,
    Multi,
    Servers,
    JoinIp,
    Players,
    Lobby,
    Settings,
    Credits,
}

#[derive(Clone, Debug)]
pub enum MenuAction {
    NewGame,
    Continue(usize),
    HostLan,
    HostOnline,
    OpenServers,
    JoinAddr(String),
    /// None = dunia baru, Some(slot) = lanjut dari slot
    StartLobby(Option<usize>),
    LeaveLobby,
    SettingsDone,
    CloseScanner,
    Exit,
}

pub struct MenuState {
    pub scene: MenuScene,
    pub ip: String,
    pub msg: String,
    pub slots: [Option<String>; 3],
    /// (label, alamat)
    pub servers: Vec<(String, String)>,
    pub lobby_players: Vec<String>,
    pub is_host: bool,
    pub lobby_info: String,
    pub t: f32,
}

impl MenuState {
    pub fn new() -> MenuState {
        MenuState {
            scene: MenuScene::Main,
            ip: String::new(),
            msg: String::new(),
            slots: [None, None, None],
            servers: Vec::new(),
            lobby_players: Vec::new(),
            is_host: false,
            lobby_info: String::new(),
            t: 0.0,
        }
    }
}

fn backdrop(t: f32) {
    let sw = screen_width();
    let sh = screen_height();
    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.01, 0.02, 0.05, 1.0));
    for i in 0..90 {
        let fi = i as f32;
        let x = ((fi * 97.13).sin() * 0.5 + 0.5) * sw;
        let y = ((fi * 53.71).cos() * 0.5 + 0.5) * sh;
        let tw = 0.4 + 0.6 * ((t * 1.5 + fi).sin() * 0.5 + 0.5);
        let s = (if i % 7 == 0 { 3.0 } else { 2.0 }) * u();
        draw_rectangle(x, y, s, s, Color::new(0.7, 0.85, 1.0, tw * 0.8));
    }
    // planet pixelado
    let px = sw * 0.82;
    let py = sh * 0.78;
    for r in (1..8).rev() {
        let rad = r as f32 * 12.0 * u();
        let sh_ = 0.15 + 0.07 * (8 - r) as f32;
        draw_circle(px, py, rad, Color::new(0.45 * sh_ * 2.0, 0.18 * sh_ * 2.0, 0.12 * sh_ * 2.0, 1.0));
    }
}

fn title(t: f32, lang: u8) {
    let sw = screen_width();
    let k = u();
    let glow = 0.75 + 0.25 * (t * 2.0).sin();
    text_c("PALZzzyy COMPANY", sw * 0.5 + 2.0, 42.0 * k + 2.0, 40.0 * k, Color::new(0.0, 0.3, 0.4, 1.0));
    text_c("PALZzzyy COMPANY", sw * 0.5, 42.0 * k, 40.0 * k, Color::new(0.25 * glow, 0.9 * glow, 1.0 * glow, 1.0));
    text_c(tr(lang, "Space Horror  -  Eksplorasi  -  Bisnis Makanan Alien", "Space Horror  -  Exploration  -  Alien Food Business"), sw * 0.5, 72.0 * k, 14.0 * k, c_dim());
}

fn vmenu(labels: &[String], enabled: &[bool], top: f32, tap: Option<Vec2>) -> Option<usize> {
    let k = u();
    let w = 270.0 * k;
    let h = 30.0 * k;
    let gap = 6.0 * k;
    let x = screen_width() * 0.5 - w * 0.5;
    let mut r = None;
    for (i, l) in labels.iter().enumerate() {
        let en = enabled.get(i).copied().unwrap_or(true);
        if button(Rect::new(x, top + i as f32 * (h + gap), w, h), l, tap, en) {
            r = Some(i);
        }
    }
    r
}

fn strs(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

pub fn draw(m: &mut MenuState, s: &mut Settings, tap: Option<Vec2>) -> Option<MenuAction> {
    m.t += get_frame_time();
    backdrop(m.t);
    let lang = s.language;
    let k = u();
    let top = 96.0 * k;
    let mut action = None;
    match m.scene {
        MenuScene::Settings => {
            if settings::draw(s, tap) {
                m.scene = MenuScene::Main;
                action = Some(MenuAction::SettingsDone);
            }
            return action;
        }
        MenuScene::Main => {
            title(m.t, lang);
            let labels = vec![
                tr(lang, "Main (Play)", "Play").to_string(),
                "Multiplayer".to_string(),
                tr(lang, "Pengaturan", "Settings").to_string(),
                tr(lang, "Kredit", "Credits").to_string(),
                tr(lang, "Keluar", "Exit").to_string(),
            ];
            match vmenu(&labels, &[], top, tap) {
                Some(0) => m.scene = MenuScene::Play,
                Some(1) => m.scene = MenuScene::Multi,
                Some(2) => m.scene = MenuScene::Settings,
                Some(3) => m.scene = MenuScene::Credits,
                Some(4) => action = Some(MenuAction::Exit),
                _ => {}
            }
        }
        MenuScene::Play => {
            title(m.t, lang);
            let has_save = m.slots.iter().any(|x| x.is_some());
            let labels = strs(&["New Game", "Continue", "Save Slots", "Kembali"]);
            match vmenu(&labels, &[true, has_save, true, true], top, tap) {
                Some(0) => action = Some(MenuAction::NewGame),
                Some(1) | Some(2) => {
                    m.msg.clear();
                    m.scene = MenuScene::Continue;
                }
                Some(3) => m.scene = MenuScene::Main,
                _ => {}
            }
        }
        MenuScene::Continue => {
            title(m.t, lang);
            let mut labels = Vec::new();
            let mut en = Vec::new();
            for i in 0..3 {
                match &m.slots[i] {
                    Some(info) => {
                        labels.push(format!("Slot {}: {}", i + 1, crate::common::clip(info, 30)));
                        en.push(true);
                    }
                    None => {
                        labels.push(format!("Slot {}: kosong", i + 1));
                        en.push(false);
                    }
                }
            }
            labels.push("Kembali".to_string());
            en.push(true);
            match vmenu(&labels, &en, top, tap) {
                Some(i) if i < 3 => action = Some(MenuAction::Continue(i)),
                Some(_) => m.scene = MenuScene::Play,
                None => {}
            }
            text_c(&m.msg, screen_width() * 0.5, top + 4.0 * 36.0 * k + 10.0 * k, 13.0 * k, c_warn());
        }
        MenuScene::Multi => {
            title(m.t, lang);
            let labels = strs(&["LAN Multiplayer: Host Game", "Online Multiplayer: Host Game", "Join Game (IP:Port)", "Server List (LAN)", "Player List", "Kembali"]);
            match vmenu(&labels, &[], 92.0 * k, tap) {
                Some(0) => action = Some(MenuAction::HostLan),
                Some(1) => action = Some(MenuAction::HostOnline),
                Some(2) => {
                    m.scene = MenuScene::JoinIp;
                    m.msg.clear();
                }
                Some(3) => action = Some(MenuAction::OpenServers),
                Some(4) => m.scene = MenuScene::Players,
                Some(5) => m.scene = MenuScene::Main,
                _ => {}
            }
            text_c(&m.msg, screen_width() * 0.5, screen_height() - 14.0 * k, 13.0 * k, c_warn());
        }
        MenuScene::Players => {
            title(m.t, lang);
            let mut y = top;
            if m.lobby_players.is_empty() {
                text_c("Belum ada lobi. Host atau gabung dulu.", screen_width() * 0.5, y + 10.0 * k, 16.0 * k, c_dim());
            }
            for p in &m.lobby_players {
                text_c(p, screen_width() * 0.5, y + 10.0 * k, 16.0 * k, WHITE);
                y += 22.0 * k;
            }
            if button(Rect::new(screen_width() * 0.5 - 70.0 * k, screen_height() - 46.0 * k, 140.0 * k, 32.0 * k), "Kembali", tap, true) {
                m.scene = MenuScene::Multi;
            }
        }
        MenuScene::Servers => {
            title(m.t, lang);
            text_c("Mencari server LAN... (Wi-Fi sama / hotspot HP)", screen_width() * 0.5, 92.0 * k, 14.0 * k, c_dim());
            let mut labels: Vec<String> = m.servers.iter().take(5).map(|(l, _)| l.clone()).collect();
            let n = labels.len();
            labels.push("Kembali".to_string());
            match vmenu(&labels, &[], 106.0 * k, tap) {
                Some(i) if i < n => action = Some(MenuAction::JoinAddr(m.servers[i].1.clone())),
                Some(_) => {
                    m.scene = MenuScene::Multi;
                    action = Some(MenuAction::CloseScanner);
                }
                None => {}
            }
            text_c(&m.msg, screen_width() * 0.5, screen_height() - 14.0 * k, 13.0 * k, c_warn());
        }
        MenuScene::JoinIp => {
            title(m.t, lang);
            let sw = screen_width();
            let lx = sw * 0.06;
            draw_text("Alamat host (IP:Port):", lx, 100.0 * k, 15.0 * k, WHITE);
            let box_r = Rect::new(lx, 108.0 * k, sw * 0.42, 34.0 * k);
            draw_rectangle(box_r.x, box_r.y, box_r.w, box_r.h, Color::new(0.0, 0.0, 0.0, 0.6));
            draw_rectangle_lines(box_r.x, box_r.y, box_r.w, box_r.h, 2.0, c_accent());
            draw_text(&format!("{}_", m.ip), box_r.x + 6.0 * k, box_r.y + 24.0 * k, 20.0 * k, WHITE);
            draw_text("Contoh: 192.168.43.1:47777", lx, 160.0 * k, 12.0 * k, c_dim());
            draw_text(&crate::common::clip(&m.msg, 50), lx, 176.0 * k, 13.0 * k, c_warn());
            if button(Rect::new(lx, 190.0 * k, sw * 0.42, 34.0 * k), "Hubungkan", tap, !m.ip.is_empty()) {
                action = Some(MenuAction::JoinAddr(m.ip.clone()));
            }
            if button(Rect::new(lx, 232.0 * k, sw * 0.2, 30.0 * k), "Kembali", tap, true) {
                m.scene = MenuScene::Multi;
            }
            // keypad
            let keys = ["1", "2", "3", "4", "5", "6", "7", "8", "9", ".", "0", ":"];
            let kx = sw * 0.58;
            let kw = 54.0 * k;
            let kh = 40.0 * k;
            for (i, key) in keys.iter().enumerate() {
                let r = Rect::new(kx + (i % 3) as f32 * (kw + 6.0 * k), 100.0 * k + (i / 3) as f32 * (kh + 6.0 * k), kw, kh);
                if button(r, key, tap, true) && m.ip.len() < 40 {
                    m.ip.push_str(key);
                }
            }
            let r = Rect::new(kx + 3.0 * (kw + 6.0 * k), 100.0 * k, kw * 1.3, kh);
            if button(r, "DEL", tap, true) {
                m.ip.pop();
            }
            let r = Rect::new(kx + 3.0 * (kw + 6.0 * k), 100.0 * k + kh + 6.0 * k, kw * 1.3, kh);
            if button(r, "CLR", tap, true) {
                m.ip.clear();
            }
        }
        MenuScene::Lobby => {
            title(m.t, lang);
            let sw = screen_width();
            text_c(&m.lobby_info, sw * 0.5, 92.0 * k, 14.0 * k, c_accent());
            let mut y = 112.0 * k;
            for p in &m.lobby_players {
                text_c(p, sw * 0.5, y, 16.0 * k, WHITE);
                y += 20.0 * k;
            }
            let mut labels: Vec<String> = Vec::new();
            let mut ids: Vec<Option<MenuAction>> = Vec::new();
            if m.is_host {
                labels.push("Mulai (dunia baru)".to_string());
                ids.push(Some(MenuAction::StartLobby(None)));
                for i in 0..3 {
                    if let Some(info) = &m.slots[i] {
                        labels.push(format!("Mulai dari Slot {} ({})", i + 1, crate::common::clip(info, 22)));
                        ids.push(Some(MenuAction::StartLobby(Some(i))));
                    }
                }
            } else {
                text_c("Menunggu host memulai permainan...", sw * 0.5, y + 8.0 * k, 14.0 * k, c_dim());
            }
            labels.push("Keluar Lobi".to_string());
            ids.push(Some(MenuAction::LeaveLobby));
            let base = (y + 20.0 * k).max(170.0 * k).min(screen_height() - (labels.len() as f32 * 36.0 * k) - 4.0 * k);
            if let Some(i) = vmenu(&labels, &[], base, tap) {
                action = ids[i].clone();
            }
            text_c(&m.msg, sw * 0.5, screen_height() - 8.0 * k, 12.0 * k, c_warn());
        }
        MenuScene::Credits => {
            title(m.t, lang);
            let lines = [
                "PALZzzyy COMPANY",
                "Dibuat dengan Rust + Macroquad",
                "Semua aset (sprite, suara, peta) dibuat prosedural dan orisinal.",
                "Terinspirasi genre eksplorasi horor luar angkasa.",
                "Tidak ada aset atau kode berhak cipta dari game lain.",
            ];
            for (i, l) in lines.iter().enumerate() {
                text_c(l, screen_width() * 0.5, 110.0 * k + i as f32 * 24.0 * k, 16.0 * k, WHITE);
            }
            if button(Rect::new(screen_width() * 0.5 - 70.0 * k, screen_height() - 50.0 * k, 140.0 * k, 32.0 * k), "Kembali", tap, true) {
                m.scene = MenuScene::Main;
            }
        }
    }
    action
}
