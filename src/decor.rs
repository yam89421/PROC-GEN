use macroquad::prelude::*;

use crate::model::{AppState, DecorKind, DecorObject, SpeedRange};

/// Met à jour tous les objets du décor.
pub fn update_decor(app_state: &mut AppState, delta: f32) {
    let speed_range = app_state.speed_range();

    if speed_range == SpeedRange::Stopped {
        app_state.decor_objects.clear();
        app_state.decor_spawn_timer = 0.0;
        return;
    }

    let move_speed = app_state.speed * 11.5;

    for object in &mut app_state.decor_objects {
        object.x -= move_speed * delta;
        object.age += delta;
    }

    app_state
        .decor_objects
        .retain(|object| object.x + object.width > 0.0);

    app_state.decor_spawn_timer -= delta;

    if app_state.decor_spawn_timer <= 0.0 {
        let object = spawn_decor_object(app_state, speed_range);
        app_state.decor_objects.push(object);
        app_state.decor_spawn_timer = spawn_interval(speed_range);
    }
}

/// Retourne le temps entre deux apparitions selon la plage.
fn spawn_interval(speed_range: SpeedRange) -> f32 {
    match speed_range {
        SpeedRange::Stopped => 999.0,
        SpeedRange::Slow => 1.60,
        SpeedRange::Medium => 1.20,
        SpeedRange::Fast => 0.95,
        SpeedRange::Max => 0.75,
    }
}

/// Génère un nouvel objet de décor à droite de l'écran.
fn spawn_decor_object(app_state: &mut AppState, speed_range: SpeedRange) -> DecorObject {
    let variant = app_state.decor_counter;
    app_state.decor_counter += 1;

    let ground_y = screen_height() - 90.0;
    let start_x = screen_width() + 20.0;

    match speed_range {
        SpeedRange::Stopped => DecorObject {
            x: start_x,
            y: ground_y,
            width: 0.0,
            height: 0.0,
            kind: DecorKind::Rock,
            variant,
            age: 0.0,
        },

        SpeedRange::Slow => {
            if variant % 3 == 0 {
                DecorObject {
                    x: start_x,
                    y: ground_y,
                    width: 24.0 + (variant % 3) as f32 * 6.0,
                    height: 18.0 + (variant % 2) as f32 * 4.0,
                    kind: DecorKind::Rock,
                    variant,
                    age: 0.0,
                }
            } else {
                DecorObject {
                    x: start_x,
                    y: ground_y,
                    width: 34.0 + (variant % 2) as f32 * 4.0,
                    height: 24.0 + (variant % 3) as f32 * 3.0,
                    kind: DecorKind::Bush,
                    variant,
                    age: 0.0,
                }
            }
        }

        SpeedRange::Medium => {
            if variant % 4 == 0 {
                DecorObject {
                    x: start_x,
                    y: ground_y,
                    width: 28.0,
                    height: 20.0,
                    kind: DecorKind::Rock,
                    variant,
                    age: 0.0,
                }
            } else {
                DecorObject {
                    x: start_x,
                    y: ground_y,
                    width: 42.0 + (variant % 2) as f32 * 6.0,
                    height: 78.0 + (variant % 3) as f32 * 10.0,
                    kind: DecorKind::Tree,
                    variant,
                    age: 0.0,
                }
            }
        }
                SpeedRange::Fast => {
            if variant % 3 == 0 {
                DecorObject {
                    x: start_x,
                    y: ground_y,
                    width: 28.0 + (variant % 2) as f32 * 4.0,
                    height: 20.0,
                    kind: DecorKind::Rock,
                    variant,
                    age: 0.0,
                }
            } else {
                DecorObject {
                    x: start_x,
                    y: ground_y,
                    width: 26.0 + (variant % 2) as f32 * 6.0,
                    height: 70.0 + (variant % 3) as f32 * 10.0,
                    kind: DecorKind::Cactus,
                    variant,
                    age: 0.0,
                }
            }
        }

        SpeedRange::Max => DecorObject {
            x: start_x,
            y: ground_y,
            width: 52.0 + (variant % 3) as f32 * 14.0,
            height: 120.0 + (variant % 4) as f32 * 20.0,
            kind: DecorKind::Building,
            variant,
            age: 0.0,
        },
        
    }
}