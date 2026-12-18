use crate::{math::{Point, Vec3, Vec3Like}};

pub(crate) struct Plane {
    origin: Point,
    normal: Vec3,
    u: Vec3,
    v: Vec3,
    w: Vec3,
    d: f64
}

impl Plane {
    pub(crate) fn new(origin: Point, u: Vec3, v: Vec3) -> Plane {
        let n: Vec3 = u.cross(&v);
        let normal: Vec3 = n.normalize();
        let d: f64 = normal.dot(&origin.to::<Vec3>());
        let w: Vec3 = n / n.dot(&n);

        Plane { origin, normal, u, v, w, d}
    }

    pub(crate) fn origin(&self) -> &Point {
        &self.origin
    }

    pub(crate) fn normal(&self) -> &Vec3 {
        &self.normal
    }

    pub(crate) fn u(&self) -> &Vec3 {
        &self.u
    }

    pub(crate) fn v(&self) -> &Vec3 {
        &self.v
    }

    pub(crate) fn d(&self) -> f64 {
        self.d
    }

    pub(crate) fn get_plane_coordinates(&self, p: &Point) -> Option<(f64, f64)> {
        if (self.normal.dot(&p.to::<Vec3>()) - self.d).abs() > 0.0001 {
            return None;
        }
        
        let planar_point: Vec3 = p - self.origin;
        let alpha: f64 = self.w.dot(&planar_point.cross(&self.v));
        let beta: f64 = self.w.dot(&self.u.cross(&planar_point));

        Some((alpha, beta))
    }

    pub(crate) fn get_plane_coordinates_as_vec3(&self, p: &Point) -> Option<Vec3> {
        let Some((a, b)) = self.get_plane_coordinates(p) else {return None;};

        Some(Vec3::from_xyz(a, b, 0.))
    }
}