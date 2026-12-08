use super::vec3like::{Vec3Like, macros::*};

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

impl Vec3 {
    pub(crate) fn random_unit_vector() -> Vec3 {
        loop {
            let p: Vec3 = Vec3::random_range(-1., 1.);
            let lensq = p.length_squared();
            if 1e-160 < lensq && lensq <= 1. {
                break p/(lensq.sqrt());
            }
        }
    }

    pub(crate) fn random_on_hemisphere(normal: &Vec3) -> Vec3 {
        let on_unit_sphere: Vec3 = Vec3::random_unit_vector();
        if normal.dot(&on_unit_sphere) > 0. {
            on_unit_sphere
        } else {
            -on_unit_sphere
        }
    }
}