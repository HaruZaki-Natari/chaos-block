//! Chaos Block: a top-down action sandbox.
mod audio;
mod data;
mod events;
mod furniture;
mod game;
mod model;
mod render;
mod screens;
mod sprite_data;
mod tiles_data;
mod prop_sprite_data;
mod sprites;
mod tutorial;
mod ui;
mod weapon_art;
mod world;

use macroquad::prelude::*;

fn window() -> Conf {
    Conf { window_title: "Chaos Block".into(), window_width: 1280, window_height: 720, ..Default::default() }
}

#[macroquad::main(window)]
async fn main() {
    let mut app = screens::App::new().await;
    while app.frame() {
        next_frame().await;
    }
}
