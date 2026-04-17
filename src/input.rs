use macroquad::prelude::*;

use crate::model::AppState;

/// Gère les entrées clavier principales du programme.
pub fn handle_input(app_state: &mut AppState, delta: f32) {
    let is_accelerating = is_key_down(KeyCode::Up);

    if is_accelerating {
        app_state.accelerate(delta);
    } else {
        app_state.apply_natural_brake(delta);
    }

    if is_key_down(KeyCode::Down) {
        app_state.brake(delta);
    }
}