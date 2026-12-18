use crate::{geometry::HitRecord, math::{Point, Ray, Vec3Like}, rendering::Color};

pub(crate) trait Material {
    fn scatter(&self, _r_in: &Ray, _hit_record: &HitRecord, _attenuation: &mut Color) -> Option<Ray> {
        None
    }
    
    fn emitted(&self, _u: f64, _v: f64, _p: &Point) -> Color {
        Color::zero()
    }
}