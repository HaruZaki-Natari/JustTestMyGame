//! Chaos District v0.1 — entry point.
//!
//! The whole game lives in `game::run()` (an async macroquad loop).
//! Modules:
//! - `data`        weapons / items / recipes / perks / loot tables / RNG
//! - `appearance`  12+ layer modular character appearance + pixel rendering
//! - `world`       procedural city: districts, buildings, props, vehicles
//! - `game`        loop: title, creator, gameplay, HUD, events, saves

mod appearance;
mod data;
mod game;
mod world;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Chaos District".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        fullscreen: false,
        high_dpi: true,
        sample_count: 1,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    game::run().await;
}
