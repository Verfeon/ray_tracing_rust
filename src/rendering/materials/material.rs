use crate::{geometry::HitRecord, math::Ray, rendering::Color};

pub(crate) trait Material {
    fn scatter(&self, r_in: &Ray, hit_record: &HitRecord, attenuation: &mut Color) -> Option<Ray>;
}