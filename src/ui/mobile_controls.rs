//! Kontrol layar sentuh: joystick kiri, area lihat kanan, tombol aksi. Keyboard/mouse untuk uji desktop.
use super::{c_accent, frame_touches, text_c, u, Ph};
use crate::common::V2;
use macroquad::prelude::*;

#[derive(Default, Clone, Copy)]
pub struct ControlState {
    /// x = geser kanan, y = maju
    pub mv: V2,
    /// perubahan sudut kamera (radian)
    pub look: f32,
    /// perubahan pandangan vertikal (+ = jari bergeser ke bawah)
    pub look_y: f32,
    /// tombol ATK sedang ditahan (serangan berulang)
    pub attack_held: bool,
    pub interact: bool,
    pub attack: bool,
    pub sprint: bool,
    pub flashlight: bool,
    pub inventory: bool,
    pub scanner: bool,
    pub equipment: bool,
    pub pause: bool,
    pub jump: bool,
    pub crouch: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum B {
    Interact,
    Attack,
    Sprint,
    Flash,
    Inv,
    Scan,
    Equip,
    Pause,
    Jump,
    Crouch,
}

struct Btn {
    b: B,
    c: Vec2,
    r: f32,
    label: &'static str,
}

fn layout(scale: f32) -> Vec<Btn> {
    let s = u() * scale;
    let sw = screen_width();
    let sh = screen_height();
    let mut v = vec![
        Btn { b: B::Interact, c: vec2(sw - 55.0 * s, sh - 55.0 * s), r: 32.0 * s, label: "AKSI" },
        Btn { b: B::Attack, c: vec2(sw - 128.0 * s, sh - 42.0 * s), r: 26.0 * s, label: "ATK" },
        Btn { b: B::Sprint, c: vec2(sw - 55.0 * s, sh - 128.0 * s), r: 26.0 * s, label: "LARI" },
        Btn { b: B::Flash, c: vec2(sw - 128.0 * s, sh - 108.0 * s), r: 24.0 * s, label: "SENTER" },
        Btn { b: B::Jump, c: vec2(sw - 205.0 * s, sh - 62.0 * s), r: 22.0 * s, label: "LONCAT" },
        Btn { b: B::Crouch, c: vec2(sw - 205.0 * s, sh - 122.0 * s), r: 22.0 * s, label: "JONGKOK" },
    ];
    let names: [(B, &'static str); 4] = [(B::Inv, "TAS"), (B::Scan, "SCAN"), (B::Equip, "EQUIP"), (B::Pause, "||")];
    for (i, (b, l)) in names.iter().enumerate() {
        v.push(Btn { b: *b, c: vec2(sw * 0.5 - 84.0 * u() + i as f32 * 56.0 * u(), 40.0 * u()), r: 20.0 * u(), label: *l });
    }
    v
}

fn hit(lay: &[Btn], p: Vec2) -> Option<B> {
    for b in lay {
        if (p - b.c).length() <= b.r * 1.15 {
            return Some(b.b);
        }
    }
    None
}

/// Ikon garis untuk tombol aksi. `false` bila tombol hanya berupa teks.
fn icon(b: B, c: Vec2, r: f32, col: Color) -> bool {
    let k = r / 32.0;
    let t = 3.0 * k;
    let l = |x0: f32, y0: f32, x1: f32, y1: f32| draw_line(c.x + x0 * k, c.y + (y0 - 4.0) * k, c.x + x1 * k, c.y + (y1 - 4.0) * k, t, col);
    match b {
        B::Sprint => {
            draw_circle(c.x + 5.0 * k, c.y - 18.0 * k, 4.0 * k, col);
            l(3.0, -8.0, -3.0, 3.0);
            l(2.0, -6.0, 12.0, -2.0);
            l(2.0, -6.0, -9.0, -5.0);
            l(-3.0, 3.0, 7.0, 7.0);
            l(7.0, 7.0, 5.0, 16.0);
            l(-3.0, 3.0, -8.0, 12.0);
            l(-8.0, 12.0, -16.0, 11.0);
        }
        B::Interact => {
            for x in [-8.0f32, -2.0, 4.0] {
                l(x, -14.0, x, 2.0);
            }
            l(10.0, -9.0, 10.0, 6.0);
            l(-8.0, 2.0, -8.0, 8.0);
            l(-8.0, 8.0, -2.0, 14.0);
            l(-2.0, 14.0, 6.0, 14.0);
            l(6.0, 14.0, 10.0, 6.0);
            l(-8.0, 6.0, -15.0, -1.0);
        }
        B::Attack => {
            l(-10.0, 8.0, 10.0, -12.0);
            l(-12.0, -2.0, 0.0, 10.0);
            l(-10.0, 8.0, -14.0, 12.0);
        }
        B::Flash => {
            l(-12.0, 8.0, 0.0, -4.0);
            l(-2.0, -10.0, 6.0, -2.0);
            l(6.0, -12.0, 12.0, -18.0);
            l(2.0, -15.0, 3.0, -20.0);
            l(10.0, -8.0, 16.0, -8.0);
        }
        B::Jump => {
            l(0.0, -14.0, 0.0, 10.0);
            l(0.0, -14.0, -8.0, -6.0);
            l(0.0, -14.0, 8.0, -6.0);
        }
        B::Crouch => {
            l(0.0, -10.0, 0.0, 14.0);
            l(0.0, 14.0, -8.0, 6.0);
            l(0.0, 14.0, 8.0, 6.0);
        }
        _ => return false,
    }
    true
}

pub struct Controls {
    joy_id: Option<u64>,
    joy_origin: Vec2,
    joy_vec: Vec2,
    look_id: Option<u64>,
    look_last: Vec2,
    sprint_id: Option<u64>,
    attack_id: Option<u64>,
    mouse_last: Option<Vec2>,
    pub touch_mode: bool,
}

impl Controls {
    pub fn new() -> Controls {
        Controls {
            joy_id: None,
            joy_origin: Vec2::ZERO,
            joy_vec: Vec2::ZERO,
            look_id: None,
            look_last: Vec2::ZERO,
            sprint_id: None,
            attack_id: None,
            mouse_last: None,
            touch_mode: cfg!(target_os = "android") || cfg!(target_os = "ios"),
        }
    }

    pub fn release(&mut self) {
        self.joy_id = None;
        self.joy_vec = Vec2::ZERO;
        self.look_id = None;
        self.sprint_id = None;
        self.attack_id = None;
        self.mouse_last = None;
    }

    fn apply_button(cs: &mut ControlState, b: B) {
        match b {
            B::Interact => cs.interact = true,
            B::Attack => cs.attack = true,
            B::Flash => cs.flashlight = true,
            B::Inv => cs.inventory = true,
            B::Scan => cs.scanner = true,
            B::Equip => cs.equipment = true,
            B::Pause => cs.pause = true,
            B::Jump => cs.jump = true,
            B::Crouch => cs.crouch = true,
            B::Sprint => {}
        }
    }

    /// `sens` = sensitivitas horizontal, `sens_y` = vertikal (sudah memuat tanda invert).
    /// `blocked` = area HUD (hotbar dll.) yang ditangani sendiri: sentuhan di sana tidak menggerakkan joystick/kamera.
    pub fn update(&mut self, sens: f32, sens_y: f32, scale: f32, dt: f32, blocked: &[Rect]) -> ControlState {
        let mut cs = ControlState::default();
        let lay = layout(scale);
        let evs = frame_touches();
        if !evs.is_empty() {
            self.touch_mode = true;
        }
        let sw = screen_width();
        let joy_r = 60.0 * u() * scale;
        for t in &evs {
            match t.ph {
                Ph::Down => {
                    if blocked.iter().any(|r| r.contains(t.pos)) {
                        continue;
                    }
                    if let Some(b) = hit(&lay, t.pos) {
                        if b == B::Sprint {
                            self.sprint_id = Some(t.id);
                        } else {
                            if b == B::Attack {
                                self.attack_id = Some(t.id);
                            }
                            Self::apply_button(&mut cs, b);
                        }
                    } else if t.pos.x < sw * 0.4 {
                        if self.joy_id.is_none() {
                            self.joy_id = Some(t.id);
                            self.joy_origin = t.pos;
                            self.joy_vec = Vec2::ZERO;
                        }
                    } else if self.look_id.is_none() {
                        self.look_id = Some(t.id);
                        self.look_last = t.pos;
                    }
                }
                Ph::Move => {
                    if Some(t.id) == self.joy_id {
                        let mut v = (t.pos - self.joy_origin) / joy_r;
                        if v.length() > 1.0 {
                            v = v.normalize();
                        }
                        self.joy_vec = v;
                    } else if Some(t.id) == self.look_id {
                        let d = t.pos - self.look_last;
                        self.look_last = t.pos;
                        cs.look += d.x / u() * 0.0045 * sens;
                        cs.look_y += d.y / u() * 0.0045 * sens_y;
                    }
                }
                Ph::Up => {
                    if Some(t.id) == self.joy_id {
                        self.joy_id = None;
                        self.joy_vec = Vec2::ZERO;
                    }
                    if Some(t.id) == self.look_id {
                        self.look_id = None;
                    }
                    if Some(t.id) == self.sprint_id {
                        self.sprint_id = None;
                    }
                    if Some(t.id) == self.attack_id {
                        self.attack_id = None;
                    }
                }
            }
        }
        cs.attack_held = self.attack_id.is_some();
        let mut mv = V2::new(0.0, 0.0);
        if self.joy_vec.length() > 0.15 {
            mv = V2::new(self.joy_vec.x, -self.joy_vec.y);
        }
        cs.sprint = self.sprint_id.is_some();

        // keyboard
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            mv.y += 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            mv.y -= 1.0;
        }
        if is_key_down(KeyCode::A) {
            mv.x -= 1.0;
        }
        if is_key_down(KeyCode::D) {
            mv.x += 1.0;
        }
        if is_key_down(KeyCode::Left) {
            cs.look -= 2.0 * dt * sens;
        }
        if is_key_down(KeyCode::Right) {
            cs.look += 2.0 * dt * sens;
        }
        if is_key_down(KeyCode::LeftShift) {
            cs.sprint = true;
        }
        cs.interact |= is_key_pressed(KeyCode::E);
        cs.attack |= is_key_pressed(KeyCode::Space);
        cs.attack_held |= is_key_down(KeyCode::Space);
        cs.flashlight |= is_key_pressed(KeyCode::F);
        cs.inventory |= is_key_pressed(KeyCode::I);
        cs.scanner |= is_key_pressed(KeyCode::Tab);
        cs.equipment |= is_key_pressed(KeyCode::G);
        cs.pause |= is_key_pressed(KeyCode::Escape);
        cs.jump |= is_key_pressed(KeyCode::J);
        cs.crouch |= is_key_pressed(KeyCode::C);
        cs.mv = mv;

        // mouse (desktop)
        if evs.is_empty() {
            let (mx, my) = mouse_position();
            let mp = vec2(mx, my);
            if is_mouse_button_pressed(MouseButton::Left) {
                if let Some(b) = hit(&lay, mp) {
                    Self::apply_button(&mut cs, b);
                    self.mouse_last = None;
                } else {
                    self.mouse_last = Some(mp);
                }
            } else if is_mouse_button_down(MouseButton::Left) {
                if let Some(l) = self.mouse_last {
                    cs.look += (mp.x - l.x) * 0.004 * sens;
                    cs.look_y += (mp.y - l.y) * 0.004 * sens_y;
                    self.mouse_last = Some(mp);
                }
            } else {
                self.mouse_last = None;
            }
        }
        cs
    }

    pub fn draw(&self, scale: f32) {
        if !self.touch_mode {
            return;
        }
        let s = u() * scale;
        let base = if self.joy_id.is_some() { self.joy_origin } else { vec2(95.0 * s, screen_height() - 95.0 * s) };
        let a = if self.joy_id.is_some() { 0.45 } else { 0.2 };
        draw_circle(base.x, base.y, 60.0 * s, Color::new(1.0, 1.0, 1.0, a * 0.4));
        draw_circle_lines(base.x, base.y, 60.0 * s, 2.0, Color::new(1.0, 1.0, 1.0, a + 0.1));
        let knob = base + self.joy_vec * (60.0 * s);
        draw_circle(knob.x, knob.y, 24.0 * s, Color::new(1.0, 1.0, 1.0, a));
        for b in layout(scale) {
            let active = b.b == B::Sprint && self.sprint_id.is_some();
            let fill = if active { Color::new(1.0, 0.56, 0.16, 0.55) } else { Color::new(0.0, 0.0, 0.0, 0.28) };
            draw_circle(b.c.x, b.c.y, b.r, fill);
            draw_circle_lines(b.c.x, b.c.y, b.r, 2.0, Color::new(1.0, 1.0, 1.0, 0.7));
            let ink = Color::new(1.0, 1.0, 1.0, 0.92);
            if icon(b.b, b.c, b.r, ink) {
                text_c(b.label, b.c.x, b.c.y + b.r * 0.62, (b.r * 0.32).min(u() * 10.0), ink);
            } else {
                text_c(b.label, b.c.x, b.c.y, (b.r * 0.55).min(u() * 15.0), c_accent());
            }
        }
    }
}
