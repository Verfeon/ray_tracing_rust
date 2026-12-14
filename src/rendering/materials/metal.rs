use crate::{geometry::HitRecord, math::{Ray, Vec3, Vec3Like as _}, rendering::{Color, materials::Material}};

pub(crate) struct Metal {
    albedo: Color,
    fuzz: f64
}

impl Material for Metal {
    fn scatter(&self, r_in: &Ray, hit_record: &HitRecord, attenuation: &mut Color) -> Option<Ray> {
        let reflected: Vec3 = Vec3::reflect(&r_in.direction(), &hit_record.normal);
        let mut scattered_direction: Vec3 = reflected.normalize() + self.fuzz * Vec3::random_unit_vector();

        // Catch degenerate scatter direction
        if scattered_direction.near_zero() {
            scattered_direction = reflected;
        }

        *attenuation = self.albedo;
        
        let scattered: Ray = Ray::with_time(hit_record.p, scattered_direction, r_in.time());
        if scattered_direction.dot(&hit_record.normal) > 0. {
            return Some(scattered);
        }

        None
    }
}

impl Default for Metal {
    fn default() -> Metal {
        Metal{albedo: Color::zero(), fuzz: 0.}
    }
}

impl Metal {
    pub(crate) fn new(albedo: &Color, fuzz: f64) -> Metal {
        Metal{albedo: *albedo, fuzz}
    }
}