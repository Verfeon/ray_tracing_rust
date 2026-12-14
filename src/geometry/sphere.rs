use std::rc::Rc;

use super::Hittable;
use super::HitRecord;
use crate::geometry::Aabb;
use crate::math::{
    Vec3Like,
    Point,
    Ray,
    Vec3,
    Interval
};
use crate::rendering::materials::Material;


pub(crate) struct Sphere {
    center: Ray,
    radius: f64,
    mat: Rc<dyn Material>,
    bbox: Aabb
}

impl Sphere  {
    pub(crate) fn new_stationary(static_center: Point, radius: f64, mat: Rc<dyn Material>) -> Sphere {
        let rvec: Vec3 = Vec3::from_value(radius);
        let bbox: Aabb = Aabb::with_point(&(static_center - rvec), &(static_center + rvec));

        Sphere{center: Ray::new(static_center, Vec3::zero()), radius: radius.max(0.), mat, bbox}
    }

    pub(crate) fn new_moving(center1: Point, center2: Point, radius: f64, mat: Rc<dyn Material>) -> Sphere {
        let rvec: Vec3 = Vec3::from_value(radius);
        let bbox1: Aabb = Aabb::with_point(&(center1 - rvec), &(center1 + rvec));
        let bbox2: Aabb = Aabb::with_point(&(center2 - rvec), &(center2 + rvec));

        Sphere {center: Ray::new(center1, center2 - center1), radius: radius.max(0.), mat, bbox: Aabb::merge(&bbox1, &bbox2)}
    }
}

impl Hittable for Sphere {
    fn hit(&self, r: &Ray, ray_t: &Interval) -> Option<HitRecord> {
        let current_center: Point = self.center.at(r.time());
        let oc: Vec3 = current_center - r.origin();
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

        let outward_normal: Vec3 = (r.at(root) - current_center) / self.radius;
        let mut hit_record: HitRecord = HitRecord::from_ray(r, root, outward_normal, self.mat.clone());
        hit_record.t = root;
        hit_record.p = r.at(root);
        hit_record.set_face_normal(r, &outward_normal);
        
        Some(hit_record)
    } 

    fn bounding_box(&self) -> &Aabb {
        &self.bbox
    }
}