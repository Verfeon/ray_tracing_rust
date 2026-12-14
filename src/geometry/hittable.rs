use std::rc::Rc;

use crate::{geometry::Aabb, math::{
    Interval, Point, Ray, Vec3, Vec3Like
}, rendering::materials::Material};

#[derive(Clone)]
pub(crate) struct HitRecord {
    pub p: Point,
    pub normal: Vec3,
    pub mat: Rc<dyn Material>,
    pub t: f64,
    pub front_face: bool
}

impl HitRecord {
    pub fn new(p: Point, normal: Vec3, mat: Rc<dyn Material>, t: f64, front_face: bool) -> HitRecord {
        HitRecord{p: p, normal: normal, mat: mat , t: t, front_face: front_face}
    }

    pub fn from_ray(r: &Ray, t: f64, outward_normal: Vec3, mat: Rc<dyn Material>) -> HitRecord {
        let mut rec: HitRecord = HitRecord{p: r.at(t), normal: outward_normal, mat: mat , t: t, front_face: true};
        rec.set_face_normal(r, &outward_normal);
        rec
    }

    pub fn set_face_normal(&mut self, r:  &Ray, outward_normal: &Vec3) {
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