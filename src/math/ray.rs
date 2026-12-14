use super::Point;
use super::Vec3;

pub(crate) struct Ray {
    origin: Point,
    direction: Vec3,
    time: f64
}

impl Ray {
    pub(crate) fn new(origin: Point, direction: Vec3) -> Ray {
        Ray{origin, direction, time: 0.}
    }

    pub(crate) fn with_time(origin: Point, direction: Vec3, time: f64) -> Ray {
        Ray{origin, direction, time}
    }

    pub(crate) fn origin(&self) -> Point {
        self.origin
    }

    pub(crate) fn direction(&self) -> Vec3 {
        self.direction
    }

    pub(crate) fn time(&self) -> f64 {
        self.time
    }

    pub(crate) fn at(&self, t: f64) -> Point {
        self.origin + self.direction * t
    }
}