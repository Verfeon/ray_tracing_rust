use crate::math::{
    vec3like::vec3like::Vec3Like,
    point::Point,
    vec3::Vec3,
    ray::Ray
};

pub(crate) struct HitRecord {
    pub p: Point,
    pub normal: Vec3,
    pub t: f64,
    pub front_face: bool
}

impl HitRecord {
    pub fn default() -> HitRecord {
        HitRecord{p: Point::zero(), normal: Vec3::zero(), t: 0., front_face: true}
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
    fn hit(&self, r: &crate::math::ray::Ray, ray_tmin: f64, ray_tmax: f64, hit_record: &mut HitRecord) -> bool;
}