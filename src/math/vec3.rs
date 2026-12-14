use crate::math::{random, random_range};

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
    
    pub(crate) fn random_in_unit_disk() -> Vec3 {
        loop {
            let p: Vec3 = Vec3::from_xyz(random_range(-1., 1.), random_range(-1., 1.), 0.);
            if p.length_squared() < 1. {
                return p;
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

    pub(crate) fn near_zero(&self) -> bool {
        // Returns true if the vector is close to zero in all directions
        let s: f64 = 1e-8;
        self.x.abs() < s && self.y.abs() < s && self.z.abs() < s
    }

    pub(crate) fn reflect(vec: &Vec3, normal: &Vec3) -> Vec3 {
        vec - 2.*vec.dot(normal) * normal
    }

    pub(crate) fn refract(vec: &Vec3, normal: &Vec3, etai_over_etat: f64) -> Vec3 {
        let cos_theta = -vec.dot(normal).min(1.0);
        let r_out_perp = etai_over_etat * (vec + cos_theta * normal);
        let r_ou_parallel = -(1.0 - r_out_perp.length_squared()).abs().sqrt() * normal;
         r_out_perp + r_ou_parallel
    }
}