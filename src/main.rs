//! Chaos Block: a top-down action sandbox.
mod audio;
mod tex_bytes;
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
    // preload bytes ของ texture ทุกไฟล์จาก assets dir (กัน APK ฝังรูป ×3 ABI) — ต้องเสร็จก่อน App::new
    macroquad::file::set_pc_assets_folder("assets");
    for p in tex_bytes::ALL {
        let bytes = macroquad::file::load_file(p)
            .await
            .unwrap_or_else(|e| panic!("load {p}: {e:?}"));
        tex_bytes::put(p, bytes);
    }
    let mut app = screens::App::new().await;
    while app.frame() {
        next_frame().await;
    }
}
