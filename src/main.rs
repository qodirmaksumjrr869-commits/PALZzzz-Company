#![allow(dead_code)]
//! PALZzzyy Company - Space Horror 3D bertekstur pixel art ditulis dengan Rust + Macroquad.
mod aliens;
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
    let mut g = game::Game::new().await;
    loop {
        let dt = get_frame_time().min(0.1);
        g.frame(dt);
        next_frame().await;
    }
}
