use std::rc::Rc;

use crate::{geometry::{Aabb, Hittable2D, Plane}, math::{Point, Vec3, Vec3Like}, rendering::materials::Material};

pub(crate) struct Triangle {
    plane: Plane,
    a: Point,  // point of the triangle such that other points are p + plane.u and p + plane.v
    mat: Rc<dyn Material>,
    bbox: Aabb
}

impl Hittable2D for Triangle {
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
        let Some(bary) = self.barycentric_coordinates(&Point::from_xyz(alpha, beta, 0.)) else {return false;};

        let epsilon: f64 = 1e-8;
        bary.x() >= -epsilon && bary.y() >= -epsilon && bary.z() >= -epsilon
    }

    fn get_uv(&self, alpha: f64, beta: f64) -> (f64, f64) {
        let Some(bary) = self.barycentric_coordinates(&Point::from_xyz(alpha, beta, 0.)) else {return (0., 0.);};
        
        let uv_a: Vec3 = Vec3::from_xyz(0., 0., 0.);
        let uv_b: Vec3 = Vec3::from_xyz(1., 0., 0.);
        let uv_c: Vec3 = Vec3::from_xyz(0.5, 1., 0.);

        (uv_a.x() * bary.x() + uv_b.x() * bary.y() + uv_c.x() * bary.z(), 
        uv_a.y() * bary.x() + uv_b.y() * bary.y() + uv_c.y() * bary.z())
    }
}

impl Triangle {
    pub(crate) fn new<T: Material + 'static>(q: Point, u: Vec3, v: Vec3, mat: Rc<T>) -> Triangle {
        let a: Point = q - (u + v) / 3.;
        let bbox: Aabb = Triangle::compute_bounding_box(&a, &u, &v);

        Triangle { plane: Plane::new(q, u, v), a, mat, bbox }
    }

    fn compute_bounding_box(q: &Point, u: &Vec3, v: &Vec3) -> Aabb {
        let bbox_1: Aabb = Aabb::with_point(q, &(q + u));
        let bbox_2: Aabb = Aabb::with_point(q, &(q + v));
        bbox_1.merge(&bbox_2)
    }

    fn barycentric_coordinates(&self, p: &Point) -> Option<Vec3> {
        let Some(a) = self.plane.get_plane_coordinates_as_vec3(&self.a) else {return None;};
        let Some(b) = self.plane.get_plane_coordinates_as_vec3(&(self.a + self.plane.u())) else {return None;};
        let Some(c) = self.plane.get_plane_coordinates_as_vec3(&(self.a + self.plane.v())) else {return None;};

        let v0: Vec3 = b - a;
        let v1: Vec3 = c - a;
        let v2: Vec3 = p.to::<Vec3>() - a;

        let d00: f64 = v0.dot(&v0);
        let d01: f64 = v0.dot(&v1);
        let d11: f64 = v1.dot(&v1);
        let d20: f64 = v2.dot(&v0);
        let d21: f64 = v2.dot(&v1);

        let denom: f64 = d00 * d11 - d01 * d01;

        if denom.abs() < 1e-12 {
            return None;
        }

        let beta: f64 = (d11 * d20 - d01 * d21) / denom;
        let gamma: f64 = (d00 * d21 - d01 * d20) / denom;
        let alpha: f64 = 1. - beta - gamma;

        Some(Vec3::from_xyz(alpha, beta, gamma))
    } 
}