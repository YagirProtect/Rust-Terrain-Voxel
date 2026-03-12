use minifb::{Key, Window};
use crate::types::VectorType::Vector;

pub fn process_input(window: &Window, current_angle:f32 ) -> (Vector, f32) {
    let mut x = 0.0;
    let mut y = 0.0;
    let mut z = 0.0;
    let mut angle = current_angle;

    if (window.is_key_down(Key::A)) {
        angle += 0.1;
    }
    if (window.is_key_down(Key::D)) {
        angle -= 0.1;
    }

    let (sin_value, cos_value) = (-angle).sin_cos();


    if (window.is_key_down(Key::W)) {
        x += sin_value;
        y -= cos_value;
    }
    if (window.is_key_down(Key::S)) {
        x -= sin_value;
        y += cos_value;
    }

    if (window.is_key_down(Key::Space)) {
        z += 1.0;
    }
    if (window.is_key_down(Key::LeftShift)) {
        z -= 1.0;
    }

    (Vector::new(x, y, z), angle)
}