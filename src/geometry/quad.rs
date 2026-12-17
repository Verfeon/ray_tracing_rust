use std::rc::Rc;

use crate::{geometry::{Aabb, HitRecord, Hittable}, math::{Interval, Point, Ray, Vec3, Vec3Like}, rendering::materials::Material};

pub(crate) struct Quad {
    q: Point,
    u: Vec3,
    v: Vec3,
    w: Vec3,
    mat: Rc<dyn Material>,
    bbox: Aabb,
    normal: Vec3,
    d: f64
}

impl Hittable for Quad {
    fn hit(&self, r: &Ray, ray_t: &Interval) -> Option<HitRecord> {
        let denom: f64 = self.normal.dot(&r.direction());

        // No hit if the ray is parallel to the plane.
        if denom.abs() < 1e-8 {
            return None;
        }

        // Returns false if the hit point parameter t is outside the ray interval.
        let t: f64 = (self.d - self.normal.dot(&r.origin().to::<Vec3>())) / denom;
        if !ray_t.contains(t) {
            return None;
        }

        // Determine if the hit point lies within the planar shape using its plane coordinates.
        let planar_hitpt_vector = r.at(t) - self.q;
        let alpha: f64 = self.w.dot(&planar_hitpt_vector.cross(&self.v));
        let beta: f64 = self.w.dot(&self.u.cross(&planar_hitpt_vector));
        let unit_interval: Interval = Interval::new(0., 1.);
        
        if !unit_interval.contains(alpha) || !unit_interval.contains(beta)  {
            return None;
        }

        Some(HitRecord::from_ray(r, t, &self.normal, &self.mat, alpha, beta))
    }

    fn bounding_box(&self) -> &Aabb {
        &self.bbox
    }
}

impl Quad {
    pub(crate) fn new<T: Material + 'static>(q: &Point, u: &Vec3, v: &Vec3, mat: &Rc<T>) -> Quad {
        let bbox: Aabb = Quad::compute_bounding_box(q, u, v);
        let n: Vec3 = u.cross(v);
        let normal: Vec3 = n.normalize();
        let d: f64 = normal.dot(&(*q).to::<Vec3>());
        let w: Vec3 = n / n.dot(&n);

        Quad { q: *q, u: *u, v: *v, w, mat: mat.clone(), bbox, normal, d}
    }

    fn compute_bounding_box(q: &Point, u: &Vec3, v: &Vec3) -> Aabb {
        let bbox_diagonal1: Aabb = Aabb::with_point(q, &(q + u + v));
        let bbox_diagonal2: Aabb = Aabb::with_point(&(q + u), &(q + v));
        bbox_diagonal1.merge(&bbox_diagonal2)
    }
}