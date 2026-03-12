use crate::types::VectorType::Vector;

pub struct CameraT {
    position: Vector,
    z_far: f32,
    angle: f32, //rads
    horizon: f32
}


impl CameraT {
    pub fn new(position: Vector, z_far: f32) -> CameraT {
        CameraT{position, z_far, angle: 0.0, horizon: 100.0}
    }
    pub(crate) fn set_position(&mut self, vector: Vector) {
        self.position = vector;
    }
    pub(crate) fn set_zfar(&mut self, z_far: f32) {
        self.z_far = z_far;
    }
    
    pub fn get_position(&self) -> Vector {
        self.position.clone()
    }

    pub fn get_zfar(&self) -> f32 {
        self.z_far
    }

    pub fn get_angle(&self) -> f32 {self.angle}

    pub(crate) fn move_position(&mut self, dir: Vector) {
        self.position = self.position.add(dir);
    }

    pub(crate) fn rotate(&mut self, p0: f32) {
       self.angle = p0;
    }
}