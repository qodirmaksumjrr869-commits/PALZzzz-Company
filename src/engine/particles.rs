use crate::common::Rng;
use macroquad::prelude::*;

pub struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    size: f32,
}

pub struct Particles {
    list: Vec<Particle>,
    rng: Rng,
}

impl Particles {
    pub fn new() -> Particles {
        Particles { list: Vec::new(), rng: Rng::new(777) }
    }

    /// `target` = jumlah partikel yang dijaga; `wind` = kecepatan angin horizontal.
    pub fn update(&mut self, dt: f32, target: usize, wind: f32) {
        let w = screen_width();
        let h = screen_height();
        while self.list.len() < target {
            let p = Particle {
                x: self.rng.range(0.0, w),
                y: self.rng.range(0.0, h),
                vx: self.rng.range(-8.0, 8.0) + wind * 60.0,
                vy: self.rng.range(-6.0, 10.0),
                life: self.rng.range(2.0, 6.0),
                size: self.rng.range(1.0, 3.0),
            };
            self.list.push(p);
        }
        for p in self.list.iter_mut() {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.life -= dt;
            if p.x > w {
                p.x = 0.0;
            }
            if p.x < 0.0 {
                p.x = w;
            }
        }
        self.list.retain(|p| p.life > 0.0);
        self.list.truncate(target.max(1) * 2);
    }

    pub fn draw(&self, tint: [u8; 3]) {
        let s = screen_height() / 360.0;
        for p in &self.list {
            let a = (p.life.min(1.0) * 0.35).clamp(0.0, 0.35);
            let c = Color::new(tint[0] as f32 / 255.0, tint[1] as f32 / 255.0, tint[2] as f32 / 255.0, a);
            draw_rectangle(p.x, p.y, p.size * s, p.size * s, c);
        }
    }
}
