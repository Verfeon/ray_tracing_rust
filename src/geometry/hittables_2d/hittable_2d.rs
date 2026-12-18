use std::rc::Rc;

use crate::{geometry::{Aabb, HitRecord, Hittable, hittables_2d::Plane}, math::{Interval, Ray, Vec3, Vec3Like}, rendering::materials::Material};

pub(crate) trait Hittable2D : Hittable {
    fn plane(&self) -> &Plane;
    fn mat(&self) -> &Rc<dyn Material>;
    fn bounding_box(&self) -> &Aabb;
    fn is_interior(&self, alpha: f64, beta: f64) -> bool;
    fn get_uv(&self, alpha: f64, beta: f64) -> (f64, f64);
}

impl<T: Hittable2D> Hittable for T {
    fn hit(&self, r: &Ray, ray_t: &Interval) -> Option<HitRecord> {
        let denom: f64 = self.plane().normal().dot(&r.direction());

        // No hit if the ray is parallel to the plane.
        if denom.abs() < 1e-8 {
            return None;
        }

        // Returns false if the hit point parameter t is outside the ray interval.
        let t: f64 = (self.plane().d() - self.plane().normal().dot(&r.origin().to::<Vec3>())) / denom;
        if !ray_t.contains(t) {
            return None;
        }

        // Determine if the hit point lies within the planar shape using its plane coordinates.
        let Some((alpha, beta)) = self.plane().get_plane_coordinates(&r.at(t)) else {return None;};
        
        if !self.is_interior(alpha, beta)  {
            return None;
        }

        let (u, v) = self.get_uv(alpha, beta);
        return Some(HitRecord::from_ray(r, t, self.plane().normal().clone(), self.mat().clone(), u, v));
    }
    
    fn bounding_box(&self) -> &Aabb {
        Hittable2D::bounding_box(self)
    }
}