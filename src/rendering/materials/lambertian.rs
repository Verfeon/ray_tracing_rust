use std::rc::Rc;

use crate::{geometry::HitRecord, math::{Ray, Vec3, Vec3Like as _}, rendering::{Color, materials::Material, textures::{SolidColorTexture, Texture}}};

pub(crate) struct Lambertian {
    tex: Rc<dyn Texture>
}

impl Material for Lambertian {
    fn scatter(&self, r_in: &Ray, hit_record: &HitRecord, attenuation: &mut Color) -> Option<Ray> {
        let mut scatter_direction: Vec3 = hit_record.normal + Vec3::random_unit_vector();

        // Catch degenerate scatter direction
        if scatter_direction.near_zero() {
            scatter_direction = hit_record.normal;
        }

        *attenuation = self.tex.value(hit_record.u, hit_record.v, &hit_record.p);
        Some(Ray::with_time(hit_record.p, scatter_direction, r_in.time()))
    }
}

impl Default for Lambertian {
    fn default() -> Lambertian {
        Lambertian { tex: Rc::new(SolidColorTexture::new(Color::zero())) }
    }
}

impl Lambertian {
    pub(crate) fn new<T: Texture + 'static>(tex: &Rc<T>) -> Lambertian {
        Lambertian {tex: tex.clone()}
    }

    pub(crate) fn from_color(albedo: &Color) -> Lambertian {
        Lambertian {tex: Rc::new(SolidColorTexture::new(*albedo))}
    }
}