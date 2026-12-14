use std::ops::RangeFrom;

use crate::{geometry::HitRecord, math::{Ray, Vec3, Vec3Like, random}, rendering::{Color, materials::Material}};

pub(crate) struct Dielectric {
    refraction_index: f64
}

impl Material for Dielectric {
    fn scatter(&self, r_in: &Ray, hit_record: &HitRecord, attenuation: &mut Color) -> Option<Ray> {
        *attenuation = Color::from_xyz(1., 1., 1.);
        let ri: f64 = if hit_record.front_face {1./self.refraction_index} else {self.refraction_index};

        let unit_direction: crate::math::Vec3 = r_in.direction().normalize();

        let cos_theta: f64 = -unit_direction.dot(&hit_record.normal).min(1.0);
        let sin_theta: f64 = (1.0 - cos_theta*cos_theta).sqrt();

        let cannot_refract: bool = ri * sin_theta > 1.0;

        let direction: Vec3 = if cannot_refract || Self::reflectance(cos_theta, ri) > random() {
            // Must Reflect
            Vec3::reflect(&unit_direction, &hit_record.normal)
        } else {
            // Can Refract
            Vec3::refract(&unit_direction, &hit_record.normal, ri)
        };

        Some(Ray::with_time(hit_record.p, direction, r_in.time()))
    }
}

impl Default for Dielectric {
    fn default() -> Dielectric {
        Dielectric { refraction_index: 1. }
    }
}

impl Dielectric {
    pub(crate) fn new(refraction_index: f64) -> Dielectric {
        Dielectric { refraction_index }
    }

    fn reflectance(cosine: f64, refraction_index: f64) -> f64 {
        // Use Shlick's approximation for reflectance
        let mut r0: f64 = (1. - refraction_index) / (1. + refraction_index);
        r0 *= r0;
        r0 + (1.-r0)*(1.-cosine).powi(5)
    }
}