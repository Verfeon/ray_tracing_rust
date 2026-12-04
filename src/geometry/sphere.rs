use super::hittable::Hittable;
use super::hittable::HitRecord;
use crate::math::{
    vec3like::vec3like::Vec3Like,
    point::Point,
    ray::Ray,
    vec3::Vec3
};


pub(crate) struct Sphere {
    center: Point,
    radius: f64
}

impl Sphere  {
    pub fn create(center: Point, radius: f64) -> Sphere {
        Sphere{center, radius}
    }
}

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, ray_tmin: f64, ray_tmax: f64, hit_record: &mut HitRecord) -> bool {
        let oc: Vec3 = self.center - r.origin();
        let a: f64 = r.direction().length_squared();
        let h: f64 = r.direction().dot(&oc);
        let c: f64 = oc.length_squared() - self.radius*self.radius;
        let discriminant: f64 = h*h - a*c;
        if discriminant < 0. {
            return false;
        }
        let sqrtd: f64 = discriminant.sqrt();

        // Find the nearest root that lies in the acceptable range.
        let mut root = (h - sqrtd) / a;
        if root <= ray_tmin || root >= ray_tmax {
            root = (h + sqrtd) / a;
            if root <= ray_tmin || root >= ray_tmax {
                return false;
            }
        }

        hit_record.t = root;
        hit_record.p = r.at(root);
        let outward_normal: Vec3 = (hit_record.p - self.center) / self.radius;
        hit_record.set_face_normal(r, &outward_normal);
        
        true
    } 
}