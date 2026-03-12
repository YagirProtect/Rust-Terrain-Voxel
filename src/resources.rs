use image::{GenericImageView, ImageBuffer};
use types::DataBufferType::DataBufferT;
use crate::types;

const MAP_NAME: &str = "map0";

pub fn get_base_path() -> String {
    let mut base_path = "src/assets/".to_string();
    base_path.push_str(MAP_NAME);
    base_path.push_str("/");
    base_path.push_str(MAP_NAME);

    base_path
}

pub fn load() -> DataBufferT {


    let mut color_path = get_base_path().clone();
    color_path.push_str(".color.gif");

    let mut height_path = get_base_path().clone();
    height_path.push_str(".height.gif");

    let color = image::open(color_path).unwrap();
    let height = image::open(height_path).unwrap();

    let mut colors_buffer = color.to_rgba8();
    let mut heights_buffer = height.to_rgba8();


    let mut data_buffer = DataBufferT::new(colors_buffer, heights_buffer, color.width());

    data_buffer
}