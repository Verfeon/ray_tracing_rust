use super::point::Point;
use super::vec3::Vec3;

pub(crate) struct Ray {
    origin: Point,
    direction: Vec3
}

impl Ray {
    pub fn create(origin : Point, direction : Vec3) -> Ray {
        Ray{origin, direction}
    }

    pub fn origin(&self) -> Point {
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    pub fn at(&self, t: f64) -> Point {
        self.origin + self.direction * t
    }
}