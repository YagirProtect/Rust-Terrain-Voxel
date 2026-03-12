pub struct WindowDataT {
    pub(crate) width: usize,
    pub(crate) height: usize,

    pub(crate) width_f32: f32,
    pub(crate) height_f32: f32
}

impl WindowDataT {
    pub fn new(width: usize, height: usize) -> WindowDataT {
        WindowDataT {
            width,
            height,
            width_f32: width as f32,
            height_f32: height as f32
        }
    }
}