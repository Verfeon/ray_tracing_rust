use super::vec3like::macros::*;
use super::Vec3;

#[derive(Copy, Clone)]
pub(crate) struct Point {
    x: f64,
    y: f64,
    z: f64
}


impl super::vec3like::vec3like::Vec3Like for Point {
    fn x(&self) -> f64 {self.x}
    fn y(&self) -> f64 {self.y}
    fn z(&self) -> f64 {self.z}

    fn from_xyz(x: f64, y: f64, z: f64) -> Point { Point {x: x , y: y, z: z} }
}

impl_add_vec3like!(Point, Vec3 => Point);
impl_add_assign_vec3like!(Point, Vec3);

impl_sub_vec3like!(Point, Vec3 => Point);
impl_sub_assign_vec3like!(Point, Vec3);

impl_sub_vec3like!(Point, Point => Vec3);

impl_scalar_mul_vec3like!(Point);
impl_scalar_mul_assign_vec3like!(Point);

impl_scalar_div_vec3like!(Point);

impl_display_vec3like!(Point);