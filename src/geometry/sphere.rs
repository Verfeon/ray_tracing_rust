use std::rc::Rc;

use super::Hittable;
use super::HitRecord;
use crate::math::{
    Vec3Like,
    Point,
    Ray,
    Vec3,
    Interval
};
use crate::rendering::materials::Material;


pub(crate) struct Sphere {
    center: Point,
    radius: f64,
    mat: Rc<dyn Material>
}

impl Sphere  {
    pub fn new(center: Point, radius: f64, mat: Rc<dyn Material>) -> Sphere {
        Sphere{center, radius, mat}
    }
}

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, ray_t: &Interval) -> Option<HitRecord> {
        let oc: Vec3 = self.center - r.origin();
        let a: f64 = r.direction().length_squared();
        let h: f64 = r.direction().dot(&oc);
        let c: f64 = oc.length_squared() - self.radius*self.radius;
        let discriminant: f64 = h*h - a*c;
        if discriminant < 0. {
            return None;
        }
        let sqrtd: f64 = discriminant.sqrt();

        // Find the nearest root that lies in the acceptable range.
        let mut root = (h - sqrtd) / a;
        if !ray_t.surrounds(root) {
            root = (h + sqrtd) / a;
            if !ray_t.surrounds(root) {
                return None;
            }
        }

        let outward_normal: Vec3 = (r.at(root) - self.center) / self.radius;
        let mut hit_record: HitRecord = HitRecord::from_ray(r, root, outward_normal, self.mat.clone());
        hit_record.t = root;
        hit_record.p = r.at(root);
        hit_record.set_face_normal(r, &outward_normal);
        
        Some(hit_record)
    } 
}