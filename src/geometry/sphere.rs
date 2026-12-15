use std::rc::Rc;

use super::Hittable;
use super::HitRecord;
use crate::geometry::Aabb;
use crate::math::{
    Vec3Like,
    Point,
    Ray,
    Vec3,
    Interval,
    PI
};
use crate::rendering::materials::Material;


pub(crate) struct Sphere {
    center: Ray,
    radius: f64,
    mat: Rc<dyn Material>,
    bbox: Aabb
}

impl Sphere {
    pub(crate) fn new_stationary<T: Material + 'static>(static_center: Point, radius: f64, mat: &Rc<T>) -> Sphere {
        let rvec: Vec3 = Vec3::from_value(radius);
        let bbox: Aabb = Aabb::with_point(&(static_center - rvec), &(static_center + rvec));

        Sphere{center: Ray::new(static_center, Vec3::zero()), radius: radius.max(0.), mat: mat.clone(), bbox}
    }

    pub(crate) fn new_moving<T: Material + 'static>(center1: Point, center2: Point, radius: f64, mat: &Rc<T>) -> Sphere {
        let rvec: Vec3 = Vec3::from_value(radius);
        let bbox1: Aabb = Aabb::with_point(&(center1 - rvec), &(center1 + rvec));
        let bbox2: Aabb = Aabb::with_point(&(center2 - rvec), &(center2 + rvec));

        Sphere {center: Ray::new(center1, center2 - center1), radius: radius.max(0.), mat: mat.clone(), bbox: Aabb::merge(&bbox1, &bbox2)}
    }

    pub(crate) fn get_uv(p: &Point) -> (f64, f64) {
        let theta: f64 = (-p.y()).acos();
        let phi: f64 = (-p.z()).atan2(p.x()) + PI;

        (phi/(2.*PI), theta/PI)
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
        let (u, v) = Self::get_uv(&outward_normal.to::<Point>());
        let mut hit_record: HitRecord = HitRecord::from_ray(r, root, outward_normal, self.mat.clone(), u, v);
        hit_record.t = root;
        hit_record.p = r.at(root);
        hit_record.set_face_normal(r, &outward_normal);
        
        Some(hit_record)
    } 

    fn bounding_box(&self) -> &Aabb {
        &self.bbox
    }
}