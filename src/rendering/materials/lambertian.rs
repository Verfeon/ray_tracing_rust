use crate::{geometry::HitRecord, math::{Ray, Vec3, Vec3Like as _}, rendering::{Color, materials::Material}};

pub(crate) struct Lambertian {
    albedo: Color
}

impl Material for Lambertian {
    fn scatter(&self, r_in: &Ray, hit_record: &HitRecord, attenuation: &mut Color) -> Option<Ray> {
        let mut scatter_direction: Vec3 = hit_record.normal + Vec3::random_unit_vector();

        // Catch degenerate scatter direction
        if scatter_direction.near_zero() {
            scatter_direction = hit_record.normal;
        }

        *attenuation = self.albedo;
        Some(Ray::with_time(hit_record.p, scatter_direction, r_in.time()))
    }
}

impl Default for Lambertian {
    fn default() -> Lambertian {
        Lambertian { albedo: Color::zero() }
    }
}

impl Lambertian {
    pub(crate) fn new(albedo: &Color) -> Lambertian {
        Lambertian {albedo: *albedo}
    }
}