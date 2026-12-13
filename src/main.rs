#![allow(dead_code)]
//! PALZzzyy Company - Space Horror 3D bertekstur pixel art ditulis dengan Rust + Macroquad.
mod aliens;
mod boot;
mod common;
mod crafting;
mod economy;
mod engine;
mod game;
mod missions;
mod multiplayer;
mod planets;
mod player;
mod save;
mod spaceship;
mod ui;
mod world;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "PALZzzyy Company".to_owned(),
        window_width: 1000,
        window_height: 520,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let report = boot::begin();
    boot::mark("menyiapkan layar");
    boot::wait_screen().await;
    ui::text::warm_up();
    boot::mark("memuat suara");
    let mut g = game::Game::new().await;
    boot::mark("frame pertama");
    let mut frames = 0u32;
    loop {
        let dt = get_frame_time().min(0.1);
        g.frame(dt);
        frames = frames.saturating_add(1);
        if frames == 90 {
            boot::mark("ok");
        }
        if let Some(r) = report.as_deref().filter(|_| frames < 900) {
            boot::show_report(r);
        }
        next_frame().await;
    }
}
