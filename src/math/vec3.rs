use super::vec3like::macros::*;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Vec3 {
    x: f64, 
    y: f64, 
    z: f64
}

impl super::vec3like::vec3like::Vec3Like for Vec3 {
    fn x(&self) -> f64 {self.x}
    fn y(&self) -> f64 {self.y}
    fn z(&self) -> f64 {self.z}

    fn from_xyz(x: f64, y: f64, z: f64) -> Vec3 {Vec3 {x: x, y: y, z: z}}
}

impl_add_vec3like!(Vec3, Vec3 => Vec3);
impl_add_assign_vec3like!(Vec3, Vec3);

impl_sub_vec3like!(Vec3, Vec3 => Vec3);
impl_sub_assign_vec3like!(Vec3, Vec3);

impl_neg_vec3like!(Vec3);

impl_scalar_mul_vec3like!(Vec3);
impl_scalar_mul_assign_vec3like!(Vec3);

impl_scalar_div_vec3like!(Vec3);
impl_scalar_div_assign_vec3like!(Vec3);

impl_display_vec3like!(Vec3);