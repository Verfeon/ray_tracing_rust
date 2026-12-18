use std::rc::Rc;

use crate::{geometry::{Aabb, Hittable2D, Plane}, math::{PI, Point, Vec3}, rendering::materials::Material};

pub(crate) struct Circle {
    plane: Plane,
    mat: Rc<dyn Material>,
    bbox: Aabb
}

impl Hittable2D for Circle {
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
        alpha*alpha + beta*beta <= 1.
    }

    fn get_uv(&self, alpha: f64, beta: f64) -> (f64, f64) {
        let u: f64 = beta.atan2(alpha) / (2. * PI) + 0.5;
        let v: f64 = (alpha * alpha + beta * beta).sqrt();  
        (u, v) 
    }
}

impl Circle {
    pub(crate) fn new<T: Material + 'static>(q: Point, u: Vec3, v: Vec3, mat: Rc<T>) -> Circle {
        let bbox: Aabb = Circle::compute_bounding_box(&q, &u, &v);

        Circle { plane: Plane::new(q, u, v), mat, bbox }
    }

    fn compute_bounding_box(q: &Point, u: &Vec3, v: &Vec3) -> Aabb {
        Aabb::with_point(&(q - u - v), &(q + u + v))
    }
}