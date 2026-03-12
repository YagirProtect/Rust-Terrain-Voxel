mod input;
mod resources;
mod misc;
mod renderer;
mod types;

use minifb::{Key, Window, WindowOptions};
use std::ops::Add;
use crate::types::WindowDataType::WindowDataT;
fn main() {

    let window_data = WindowDataT::new(1024, 1024);

    let mut buffer: Vec<u32> = vec![0; window_data.width * window_data.height];

    let mut window = Window::new(
        "Terrain test",
        window_data.width,
        window_data.height,
        WindowOptions::default(),
    )
        .unwrap_or_else(|e| {
            panic!("{}", e);
        });
    window.set_target_fps(60);
    let mut buffers_data = resources::load();
    let mut camera = renderer::make_player();

    while window.is_open() && !window.is_key_down(Key::Escape) {
        for i in buffer.iter_mut() {
            *i = 0; // write something more funny here!
        }

        let (dir, angle) = input::process_input(&window, camera.get_angle());

        camera.move_position(dir);
        camera.rotate(angle);

        renderer::render(&mut buffer, &mut buffers_data, &mut camera, &window_data);

        // We unwrap here as we want this code to exit if it fails. Real applications may want to handle this in a different way
        window
            .update_with_buffer(&buffer, window_data.width, window_data.height)
            .unwrap();
    }
}

