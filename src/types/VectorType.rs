
#[derive(Clone, Debug, Copy)]
pub struct Vector{
    pub(crate) x:f32,
    pub(crate) y:f32,
    pub(crate) z:f32,
}

impl Vector{
    pub fn new(x:f32,y:f32,z:f32)->Vector{
        Vector{x,y,z}
    }

    pub fn x(&self)->f32{self.x}
    pub fn y(&self)->f32{self.y}
    pub fn z(&self)->f32{self.z}

    pub fn add(&self, other: Vector) -> Vector{

        Vector{
            x: self.x + other.x,
            y: self.y + other.y,
            z: self.z + other.z
        }
    }

    pub(crate) fn mult(&self, val: f32) -> Vector {
        Vector{
            x: self.x * val,
            y: self.y * val,
            z: self.z * val,
        }
    }
}