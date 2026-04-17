mod app;
mod decor;
mod input;
mod model;
mod render;

use macroquad::prelude::*;

use app::update_app;
use model::AppState;
use render::draw_app;

#[macroquad::main("MotoBag Procgen")]
async fn main() {
    let mut app_state = AppState::new();

    loop {
        let delta = get_frame_time();

        update_app(&mut app_state, delta);
        draw_app(&app_state);

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        next_frame().await;
    }
}
