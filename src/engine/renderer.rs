use super::camera::Camera;
use super::lighting::{brightness, fog_factor, shade, Atmosphere};
use super::raycasting::cast;
use crate::common::V2;
use crate::planets::Map;
use macroquad::prelude::*;

/// Sprite billboard.
#[derive(Clone, Copy)]
pub struct SpriteDraw {
    pub pos: V2,
    pub shape: u8,
    pub color: [u8; 3],
    pub eye: [u8; 3],
    pub size: f32,
    pub lift: f32,
}

/// Bitmap pixel art 8x8. '1' warna utama, '2' gelap, 'e' mata/lampu, 'w' putih, '.' kosong.
const SHAPES: [[&str; 8]; 9] = [
    // 0 blob
    ["........", "..1111..", ".111111.", "11e11e11", "11111111", "11222211", ".111111.", "..1..1.."],
    // 1 stalker
    ["...11...", "..1111..", "..e11e..", "..1111..", ".111111.", "1.1111.1", "..1..1..", ".11..11."],
    // 2 lurker (kepiting)
    ["........", "1......1", "11.11.11", ".111111.", "11e11e11", ".111111.", "1.1..1.1", "1......1"],
    // 3 boss
    ["1..11..1", "11.11.11", ".111111.", "11e11e11", "11111111", "12222221", ".111111.", "11.11.11"],
    // 4 melayang
    ["...11...", "..1111..", ".11ee11.", "11111111", ".111111.", "..1221..", "...22...", "....2..."],
    // 5 peti loot
    ["........", "........", ".222222.", ".211112.", ".2wwww2.", ".211112.", ".222222.", "........"],
    // 6 terminal
    ["11111111", "12222221", "12eeee21", "12eeee21", "12222221", "11111111", "..1111..", ".111111."],
    // 7 pintu / loker
    ["11111111", "12222221", "12222221", "12ee2221", "12222221", "12222221", "12222221", "11111111"],
    // 8 awak lain
    ["..1111..", "..1ee1..", "..1111..", ".111111.", "1.1111.1", "..1111..", "..1..1..", ".11..11."],
];

fn dark(c: [u8; 3]) -> [u8; 3] {
    [(c[0] as f32 * 0.55) as u8, (c[1] as f32 * 0.55) as u8, (c[2] as f32 * 0.55) as u8]
}

pub fn render(
    map: &Map,
    cam: &Camera,
    atm: &Atmosphere,
    sprites: &mut Vec<SpriteDraw>,
    torch: bool,
    range: f32,
    time: f32,
    columns: usize,
) {
    let sw = screen_width();
    let sh = screen_height();
    let horizon = sh * 0.5;
    let flicker = 1.0 + (time * 7.0).sin() * 0.04 + (time * 23.0).sin() * 0.03;

    // Langit-langit dan lantai dengan pita gradasi (murah untuk HP kelas bawah)
    let bands = 14;
    let bh = horizon / bands as f32;
    for i in 0..bands {
        let k = (i as f32 + 1.0) / bands as f32; // 0 jauh (horizon) -> 1 dekat
        let fogt = ((1.0 - k) * atm.fog_density * 7.0).min(0.9);
        let b = atm.ambient * (0.5 + 0.8 * k) * flicker;
        let tb = if torch { 0.35 * k * k } else { 0.0 };
        let cc = shade(atm.ceiling, b + tb * 0.5, atm.fog, fogt);
        let fc = shade(atm.floor, b + tb, atm.fog, fogt);
        draw_rectangle(0.0, horizon - (i as f32 + 1.0) * bh, sw, bh + 1.0, cc);
        draw_rectangle(0.0, horizon + i as f32 * bh, sw, bh + 1.0, fc);
    }

    let n = columns.max(40);
    let cw = sw / n as f32;
    let dir = cam.dir();
    let plane = cam.plane();
    let mut zbuf = vec![0.0f32; n];

    for c in 0..n {
        let cx = 2.0 * (c as f32 + 0.5) / n as f32 - 1.0;
        let ray = V2::new(dir.x + plane.x * cx, dir.y + plane.y * cx);
        let hit = cast(map, cam.pos, ray);
        zbuf[c] = hit.dist;
        let line_h = sh / hit.dist;
        let y0 = horizon - line_h * 0.5;
        let top = y0.max(0.0);
        let bot = (y0 + line_h).min(sh);
        let base = atm.walls[((hit.cell - 1) as usize) % 4];
        let mut b = brightness(hit.dist, atm, torch, range, cx.abs(), flicker);
        if hit.side {
            b *= 0.8;
        }
        let fog = fog_factor(hit.dist, atm.fog_density);
        let x = c as f32 * cw;
        draw_rectangle(x, top, cw + 1.0, bot - top, shade(base, b, atm.fog, fog));
        // sambungan panel horizontal
        let th = (line_h * 0.025).max(1.0);
        let seam = shade(base, b * 0.55, atm.fog, fog);
        draw_rectangle(x, y0 + line_h * 0.33, cw + 1.0, th, seam);
        draw_rectangle(x, y0 + line_h * 0.66, cw + 1.0, th, seam);
        // sambungan vertikal
        let f = (hit.wall_x * 4.0).fract();
        if f < 0.06 {
            draw_rectangle(x, top, cw + 1.0, bot - top, Color::new(0.0, 0.0, 0.0, 0.28));
        }
    }

    // Sprite billboard (urut jauh -> dekat)
    let inv_det = 1.0 / (plane.x * dir.y - dir.x * plane.y);
    sprites.sort_by(|a, b| {
        let da = a.pos.dist(cam.pos);
        let db = b.pos.dist(cam.pos);
        db.partial_cmp(&da).unwrap_or(std::cmp::Ordering::Equal)
    });
    for s in sprites.iter() {
        let rel = s.pos - cam.pos;
        let tx = inv_det * (dir.y * rel.x - dir.x * rel.y);
        let ty = inv_det * (-plane.y * rel.x + plane.x * rel.y);
        if ty < 0.2 {
            continue;
        }
        let scr_x = sw * 0.5 * (1.0 + tx / ty);
        let unit = sh / ty;
        let sprite_h = unit * s.size;
        let sprite_w = sprite_h;
        let floor_y = horizon + unit * 0.5;
        let bottom = floor_y - s.lift * unit;
        let top = bottom - sprite_h;
        let left = scr_x - sprite_w * 0.5;
        let c0 = (left / cw).floor().max(0.0) as i32;
        let c1 = ((left + sprite_w) / cw).ceil().min(n as f32) as i32;
        let fog = fog_factor(ty, atm.fog_density);
        let bright = brightness(ty, atm, torch, range, (tx / ty).abs().min(1.0), flicker).max(0.12);
        let shape = &SHAPES[(s.shape as usize) % SHAPES.len()];
        let cell_h = sprite_h / 8.0;
        for c in c0..c1 {
            let cu = c as usize;
            if cu >= n || ty >= zbuf[cu] {
                continue;
            }
            let colx = (c as f32 + 0.5) * cw;
            let u = ((colx - left) / sprite_w * 8.0).floor() as i32;
            if !(0..8).contains(&u) {
                continue;
            }
            for row in 0..8 {
                let ch = shape[row].as_bytes()[u as usize];
                if ch == b'.' {
                    continue;
                }
                let col = match ch {
                    b'1' => shade(s.color, bright, atm.fog, fog),
                    b'2' => shade(dark(s.color), bright, atm.fog, fog),
                    b'e' => shade(s.eye, bright.max(0.95), atm.fog, fog * 0.4),
                    _ => shade([235, 235, 235], bright, atm.fog, fog),
                };
                draw_rectangle(c as f32 * cw, top + row as f32 * cell_h, cw + 1.0, cell_h + 1.0, col);
            }
        }
    }
}
