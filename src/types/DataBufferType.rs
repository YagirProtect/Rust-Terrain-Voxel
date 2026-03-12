use image::{ImageBuffer, Pixel};
use crate::misc;

pub struct DataBufferT {
    colors_buffer: ImageBuffer<image::Rgba<u8>, Vec<u8>>,
    heights_buffer: ImageBuffer<image::Rgba<u8>, Vec<u8>>,
    width : i32,
    screen_heights_list: Vec<f32>
}
impl DataBufferT {
    // This associated function have the same `constrator` performance
    pub(crate) fn new(colors_buffer: ImageBuffer<image::Rgba<u8>, Vec<u8>>, heights_buffer: ImageBuffer<image::Rgba<u8>, Vec<u8>>, width: u32) -> Self {
        Self { colors_buffer, heights_buffer, width: width as i32, screen_heights_list: vec![0.0; width as usize]}
    }

    pub fn get_world_width(&self) -> i32{
        self.width
    }

    pub fn get_buffer_length(&self) -> usize {
        self.colors_buffer.len()
    }

    pub fn get_pixel_color(&self, x: u32, y: u32) -> &image::Rgba<u8> {
        self.colors_buffer.get_pixel(x, y)
    }
    pub fn get_height(&self, x: u32, y: u32) -> u8 {
        self.heights_buffer.get_pixel(x, y)[0]
    }

    pub fn get_screen_height_id(&self, i:usize) -> f32 {
        self.screen_heights_list[i]
    }

    pub fn set_screen_height_id(&mut self, i:usize, height:f32) {
        self.screen_heights_list[i] = height;
    }

    pub fn clear_heights(&mut self, base_height:f32) {
        for i in 0..self.screen_heights_list.len() {
            self.screen_heights_list[i] = base_height-1.0;
        }
    }
}