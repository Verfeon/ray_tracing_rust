use std::rc::Rc;

use crate::{geometry::Aabb, math::{
    Interval, Point, Ray, Vec3, Vec3Like
}, rendering::materials::Material};

#[derive(Clone)]
pub(crate) struct HitRecord {
    pub(crate) p: Point,
    pub(crate) normal: Vec3,
    pub(crate) mat: Rc<dyn Material>,
    pub(crate) t: f64,
    pub(crate) u: f64,
    pub(crate) v: f64,
    pub(crate) front_face: bool
}

impl HitRecord {
    pub(crate) fn new(p: Point, normal: Vec3, mat: Rc<dyn Material>, t: f64, u: f64, v: f64, front_face: bool) -> HitRecord {
        HitRecord{p, normal, mat , t, u, v, front_face}
    }

    pub(crate) fn from_ray(r: &Ray, t: f64, outward_normal: &Vec3, mat: &Rc<dyn Material>, u: f64, v: f64) -> HitRecord {
        let mut rec: HitRecord = HitRecord{p: r.at(t), normal: *outward_normal, mat: mat.clone(), t, u, v, front_face: true};
        rec.set_face_normal(r, outward_normal);
        rec
    }

    pub(crate) fn set_face_normal(&mut self, r:  &Ray, outward_normal: &Vec3) {
        // Sets the hit record normal vector
        // NOTE: the parameter "outward_normal" is assumed to have unit length

        if r.direction().dot(outward_normal) < 0. {
            self.front_face = true;
            self.normal = *outward_normal;
        } else {
            self.front_face = false;
            self.normal = -*outward_normal;
        }
    }
}

pub(crate) trait Hittable {
    fn hit(&self, r: &Ray, ray_t: &Interval) -> Option<HitRecord>;

    fn bounding_box(&self) -> &Aabb;
}