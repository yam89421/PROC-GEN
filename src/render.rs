use macroquad::prelude::*;

use crate::model::{AppState, DecorKind, DecorObject, SpeedRange};

pub fn draw_app(app_state: &AppState) {
    clear_background(LIGHTGRAY);

    draw_ui_text();
    draw_scene(app_state);
}

fn draw_ui_text() {
    draw_text("MotoBag Procgen", 20.0, 40.0, 30.0, BLACK);
    draw_text("Prototype avec scene simple", 20.0, 80.0, 24.0, DARKGRAY);
    draw_text("Fleche haut : accelerer", 20.0, 120.0, 24.0, DARKGRAY);
    draw_text("Fleche bas : ralentir", 20.0, 150.0, 24.0, DARKGRAY);
    draw_text("ECHAP : quitter", 20.0, 180.0, 24.0, DARKGRAY);
}

fn draw_scene(app_state: &AppState) {
    let scene_center_x = screen_width() / 2.0;
    let ground_y = screen_height() - 90.0;
    let wheel_radius = 32.0;
    let wheel_y = ground_y - wheel_radius;

    draw_decor_objects(&app_state.decor_objects);
    draw_ground(ground_y, app_state.road_offset);
    draw_motorcycle(scene_center_x, wheel_y, app_state.wheel_rotation);
    draw_rider(scene_center_x, wheel_y, app_state);
    draw_dashboard(scene_center_x + 86.0, wheel_y - 108.0, app_state);

    if app_state.speed >= app_state.max_speed - 1.0 {
        draw_max_warning(app_state.road_offset);
    }
}

fn draw_ground(ground_y: f32, road_offset: f32) {
    draw_rectangle(0.0, ground_y, screen_width(), 20.0, DARKGRAY);

    let spacing = 70.0;
    let dash_width = 30.0;
    let offset = road_offset % spacing;

    let mut current_x = -offset;
    while current_x < screen_width() {
        draw_rectangle(current_x, ground_y + 6.0, dash_width, 8.0, LIGHTGRAY);
        current_x += spacing;
    }
}

fn draw_motorcycle(center_x: f32, wheel_y: f32, wheel_rotation: f32) {
    let left_wheel_x = center_x - 70.0;
    let right_wheel_x = center_x + 70.0;

    draw_wheel(left_wheel_x, wheel_y, 32.0, wheel_rotation);
    draw_wheel(right_wheel_x, wheel_y, 32.0, wheel_rotation);

    draw_line(left_wheel_x + 18.0, wheel_y - 18.0, center_x - 5.0, wheel_y - 62.0, 5.0, BLACK);
    draw_line(center_x - 5.0, wheel_y - 62.0, right_wheel_x - 18.0, wheel_y - 18.0, 5.0, BLACK);
    draw_line(center_x - 20.0, wheel_y - 42.0, center_x + 20.0, wheel_y - 42.0, 5.0, BLACK);

    draw_rectangle(center_x - 16.0, wheel_y - 58.0, 48.0, 12.0, BLACK);

    draw_line(center_x + 18.0, wheel_y - 66.0, center_x + 66.0, wheel_y - 82.0, 4.0, BLACK);
    draw_line(center_x + 64.0, wheel_y - 82.0, center_x + 84.0, wheel_y - 82.0, 4.0, BLACK);
}

fn draw_wheel(center_x: f32, center_y: f32, radius: f32, rotation: f32) {
    draw_circle_lines(center_x, center_y, radius, 4.0, BLACK);

    for spoke_index in 0..3 {
        let angle = rotation + spoke_index as f32 * (2.0 * std::f32::consts::PI / 3.0);
        let dx = angle.cos() * (radius - 4.0);
        let dy = angle.sin() * (radius - 4.0);

        draw_line(center_x, center_y, center_x + dx, center_y + dy, 2.0, BLACK);
    }
}

fn draw_rider(center_x: f32, wheel_y: f32, app_state: &AppState) {
    let body_x = center_x + 2.0;

    draw_circle(body_x, wheel_y - 118.0, 22.0, BLACK);
    draw_rectangle(body_x - 26.0, wheel_y - 102.0, 52.0, 12.0, BLACK);
    draw_rectangle(body_x - 10.0, wheel_y - 90.0, 26.0, 34.0, BLACK);
    draw_rectangle(body_x + 10.0, wheel_y - 97.0, 30.0, 8.0, BLACK);
    draw_rectangle(body_x - 38.0, wheel_y - 97.0, 18.0, 8.0, BLACK);

    draw_bag(body_x, wheel_y - 110.0, app_state);
}

fn draw_bag(center_x: f32, top_y: f32, app_state: &AppState) {
    let bag_color = bag_color_from_speed_range(app_state.speed_range());

    draw_rectangle(center_x - 26.0, top_y, 52.0, 68.0, bag_color);
    draw_rectangle_lines(center_x - 26.0, top_y, 52.0, 68.0, 3.0, BLACK);

    draw_line(center_x - 14.0, top_y, center_x - 10.0, top_y - 14.0, 3.0, BLACK);
    draw_line(center_x + 14.0, top_y, center_x + 10.0, top_y - 14.0, 3.0, BLACK);
}

fn draw_dashboard(left_x: f32, top_y: f32, app_state: &AppState) {
    draw_rectangle(left_x, top_y, 116.0, 42.0, WHITE);
    draw_rectangle_lines(left_x, top_y, 116.0, 42.0, 2.0, BLACK);

    let speed_text = format!("{:.0} km/h", app_state.speed);
    draw_text(&speed_text, left_x + 10.0, top_y + 18.0, 20.0, BLACK);

    let range_text = match app_state.speed_range() {
        SpeedRange::Stopped => "arret",
        SpeedRange::Slow => "lente",
        SpeedRange::Medium => "moyenne",
        SpeedRange::Fast => "rapide",
        SpeedRange::Max => "max",
    };

    draw_text(range_text, left_x + 10.0, top_y + 35.0, 18.0, RED);

    draw_line(left_x, top_y + 21.0, left_x - 10.0, top_y + 21.0, 2.0, BLACK);
}

fn draw_decor_objects(decor_objects: &[DecorObject]) {
    for object in decor_objects {
        draw_decor_object(object);
    }
}

fn draw_decor_object(object: &DecorObject) {
    let grow = (object.age / 0.25).min(1.0);

    match object.kind {
        DecorKind::Bush => draw_bush(object, grow),
        DecorKind::Rock => draw_rock(object, grow),
        DecorKind::Tree => draw_tree(object, grow),
        DecorKind::Cactus => draw_cactus(object, grow),
        DecorKind::Building => draw_building(object, grow),
    }
}

fn draw_bush(object: &DecorObject, grow: f32) {
    let width = object.width * grow;
    let height = object.height * grow;
    let base_y = object.y;

    let green = Color::new(0.1, 0.45, 0.1, 1.0);

    draw_circle(object.x + width * 0.3, base_y - height * 0.35, height * 0.35, green);
    draw_circle(object.x + width * 0.55, base_y - height * 0.45, height * 0.40, green);
    draw_circle(object.x + width * 0.8, base_y - height * 0.32, height * 0.32, green);
}

fn draw_rock(object: &DecorObject, grow: f32) {
    let width = object.width * grow;
    let height = object.height * grow;
    let base_y = object.y;

    let rock = Color::new(0.9, 0.9, 0.9, 1.0);

    draw_triangle(
        vec2(object.x, base_y),
        vec2(object.x + width * 0.4, base_y - height),
        vec2(object.x + width, base_y),
        rock,
    );

    draw_triangle(
        vec2(object.x + width * 0.2, base_y),
        vec2(object.x + width * 0.65, base_y - height * 0.75),
        vec2(object.x + width * 1.05, base_y),
        rock,
    );
}

fn draw_tree(object: &DecorObject, grow: f32) {
    let width = object.width * grow;
    let height = object.height * grow;
    let base_y = object.y;

    let trunk = Color::new(0.45, 0.24, 0.08, 1.0);
    let foliage = Color::new(0.08, 0.42, 0.08, 1.0);

    let trunk_w = width * 0.18;
    let trunk_h = height * 0.35;
    let trunk_x = object.x + width * 0.4;

    draw_rectangle(trunk_x, base_y - trunk_h, trunk_w, trunk_h, trunk);

    draw_triangle(
        vec2(object.x + width * 0.15, base_y - trunk_h),
        vec2(object.x + width * 0.5, base_y - height),
        vec2(object.x + width * 0.85, base_y - trunk_h),
        foliage,
    );
}
fn draw_cactus(object: &DecorObject, grow: f32) {
    let width = object.width * grow;
    let height = object.height * grow;
    let base_y = object.y;

    let green = Color::new(0.0, 0.55, 0.0, 1.0);

    let trunk_w = width * 0.35;
    let trunk_x = object.x + width * 0.32;

    // tronc principal
    draw_rectangle(trunk_x, base_y - height, trunk_w, height, green);

    // bras gauche
    draw_rectangle(
        trunk_x - width * 0.22,
        base_y - height * 0.65,
        width * 0.22,
        height * 0.14,
        green,
    );
    draw_rectangle(
        trunk_x - width * 0.12,
        base_y - height * 0.78,
        width * 0.12,
        height * 0.20,
        green,
    );

    // bras droit
    draw_rectangle(
        trunk_x + trunk_w,
        base_y - height * 0.48,
        width * 0.22,
        height * 0.14,
        green,
    );
    draw_rectangle(
        trunk_x + trunk_w + width * 0.10,
        base_y - height * 0.62,
        width * 0.12,
        height * 0.18,
        green,
    );
}

fn draw_building(object: &DecorObject, grow: f32) {
    let width = object.width * grow;
    let height = object.height * grow;
    let base_y = object.y;

    let building = Color::new(0.35, 0.35, 0.35, 1.0);

    draw_rectangle(object.x, base_y - height, width, height, building);

    let window_color = YELLOW;
    let cols = 3;
    let rows = 4;

    for col in 0..cols {
        for row in 0..rows {
            let wx = object.x + 8.0 + col as f32 * (width / 3.5);
            let wy = base_y - height + 10.0 + row as f32 * (height / 5.5);

            if wx + 8.0 < object.x + width && wy + 8.0 < base_y {
                draw_rectangle(wx, wy, 8.0, 8.0, window_color);
            }
        }
    }
}

fn draw_max_warning(offset: f32) {
    let spacing = 90.0;
    let scroll = offset % spacing;

    let mut y = -scroll;

    while y < screen_height() + spacing {
        let thickness = if ((y / spacing) as i32) % 2 == 0 { 12.0 } else { 7.0 };

        draw_rectangle(0.0, y, screen_width(), thickness, Color::new(1.0, 0.0, 0.0, 0.28));

        y += spacing;
    }

    draw_text(
        "RALENTIR",
        screen_width() / 2.0 - 90.0,
        90.0,
        38.0,
        RED,
    );
}

fn bag_color_from_speed_range(speed_range: SpeedRange) -> Color {
    match speed_range {
        SpeedRange::Stopped => BLUE,
        SpeedRange::Slow => GREEN,
        SpeedRange::Medium => YELLOW,
        SpeedRange::Fast => ORANGE,
        SpeedRange::Max => RED,
    }
}