use crate::decor::update_decor;
use crate::input::handle_input;
use crate::model::AppState;

/// Met à jour l'état du programme à chaque frame.
pub fn update_app(app_state: &mut AppState, delta: f32) {
    handle_input(app_state, delta);
    app_state.update_motion(delta);
    update_decor(app_state, delta);
}