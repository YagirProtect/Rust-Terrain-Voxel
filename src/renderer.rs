use crate::misc::{from_u8_rgb, u32_to_rgb};
use crate::types::CameraType::CameraT;
use crate::types::DataBufferType::DataBufferT;
use crate::types::VectorType::Vector;
use crate::types::WindowDataType::WindowDataT;
use lerp::Lerp;
use crate::misc;

const SCALE_FACTOR : f32 = 1.5;

pub fn draw_vertical_line(x : f32, mut ytop: f32, ybottom: f32, col: u32, window:&WindowDataT, buffer: &mut Vec<u32>) {
    if (ytop < 0.0) {
        ytop = 0.0
    }
    if (ytop > ybottom) {
        return;
    }

    // get offset on screen for the vertical line
    let mut offset = xy_to_iterator(window.width_f32, x, ytop);

    for k in ytop as i32..ybottom as i32 {
        buffer[offset] = col;
        offset = offset + window.width;
    }



}



pub fn render(buffer: &mut Vec<u32>, buffers_data: &mut DataBufferT, camera: &mut CameraT, window: &WindowDataT) {


    let mapwidthperiod = buffers_data.get_world_width() - 1;
    let mapheightperiod = buffers_data.get_world_width() - 1;

    let (sinang, cosang) = camera.get_angle().sin_cos();


    buffers_data.clear_heights(window.height_f32);

    let camera_pos = camera.get_position();
    let shift = 10;


    let mut deltaz = 1.0;

    let mut z = 1.0;
    while z < camera.get_zfar() {
        let mut plx = -cosang * z - sinang * z;
        let mut ply = sinang * z - cosang * z;
        let prx = cosang * z - sinang * z;
        let pry = -sinang * z - cosang * z;


        let dx = (prx - plx) / window.width_f32;
        let dy = (pry - ply) / window.height_f32;

        plx += camera_pos.x;
        ply += camera_pos.y;


        let invz = 1. / z * 240.0;

        let mut i = 0.0;

        while i < window.width_f32 {
            let i_usize = i as usize;

            let mapoffset = ((ply.floor() as i32 & mapwidthperiod) << shift) + (plx.floor() as i32 & mapheightperiod);

            let (x, y) = iterator_to_xy(buffers_data.get_world_width(), mapoffset);

            let mut heightonscreen = ((camera_pos.z - (buffers_data.get_height(x, y) as f32 * SCALE_FACTOR)) * invz + 100.0).round();

            let color_u8_4 = buffers_data.get_pixel_color(x, y);

            let height_screen = buffers_data.get_screen_height_id(i_usize);

            draw_vertical_line(i, heightonscreen, height_screen, from_u8_rgb(color_u8_4[0], color_u8_4[1], color_u8_4[2]), &window, buffer);


            if (heightonscreen < height_screen) {
                buffers_data.set_screen_height_id(i_usize, heightonscreen);
            }

            plx += dx;
            ply += dy;


            i += 1.0;
        }


        z += deltaz;
        deltaz += 0.005;
    }


    let sky_col = from_u8_rgb(66, 114, 245);

    for i in 0..window.width {

        let height_screen= 0.0;

        let heightonscreen = buffers_data.get_screen_height_id(i);

        let mut offset = xy_to_iterator(window.width_f32, i as f32, height_screen);

        for k in height_screen as i32..heightonscreen as i32 {
            buffer[offset] = sky_col;
            offset = offset + window.width;
        }

    }

}

pub fn xy_to_iterator(width: f32, x: f32, y: f32) -> usize{
    ((width * y) + x).floor() as usize
}

pub fn iterator_to_xy(width: i32, i: i32) -> (u32, u32) {
    let y = i / width;
    let x = i % width;
    (x as u32, y as u32)
}

pub fn make_player() -> CameraT {
    CameraT::new(
        Vector::new(512.0, 512.0, 200.0),
        1024.0
    )
}