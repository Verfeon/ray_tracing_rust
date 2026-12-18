use std::rc::Rc;

use crate::{geometry::{Aabb, hittables_2d::{Hittable2D, Plane}}, math::{Interval, Point, Vec3}, rendering::materials::Material};

pub(crate) struct Quad {
    plane: Plane,
    mat: Rc<dyn Material>,
    bbox: Aabb
}

impl Hittable2D for Quad {
    fn plane(&self) -> &Plane {
        &self.plane
    }

    fn mat(&self) -> &Rc<dyn Material> {
        &self.mat
    }

    fn bounding_box(&self) -> &Aabb {
        &self.bbox
    }

    fn is_interior(&self, alpha: f64, beta: f64) -> bool {
        let interval: Interval = Interval::new(-1., 1.);

        interval.contains(alpha) && interval.contains(beta)
    }

    fn get_uv(&self, alpha: f64, beta: f64) -> (f64, f64) {
        ((alpha + 1.) / 2., (beta + 1.) / 2.)
    }
}

impl Quad {
    pub(crate) fn new<T: Material + 'static>(q: Point, u: Vec3, v: Vec3, mat: Rc<T>) -> Quad {
        let bbox: Aabb = Quad::compute_bounding_box(&q, &u, &v);

        Quad { plane: Plane::new(q, u, v), mat: mat.clone(), bbox }
    }

    fn compute_bounding_box(q: &Point, u: &Vec3, v: &Vec3) -> Aabb {
        let bbox_diagonal1: Aabb = Aabb::with_point(&(q - u - v), &(q + u + v));
        let bbox_diagonal2: Aabb = Aabb::with_point(&(q + u - v), &(q - u + v));
        bbox_diagonal1.merge(&bbox_diagonal2)
    }
}