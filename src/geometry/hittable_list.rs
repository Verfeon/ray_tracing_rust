use std::rc::Rc;

use super::hittable::{
    Hittable,
    HitRecord
};
use crate::{geometry::Aabb, math::{
    Interval, Ray
}};

pub(crate) struct HittableList {
    pub(crate) objects: Vec<Rc<dyn Hittable>>,
    bbox: Aabb
}

impl HittableList {
    pub(crate) fn new() -> Self {
        Self {objects: Vec::new(), bbox: Aabb::default()}
    }

    pub(crate) fn add(&mut self, object: Rc<dyn Hittable>) {
        self.bbox.merge(object.bounding_box());
        self.objects.push(object);
    }

    pub(crate) fn clear(&mut self) {
        self.objects.clear();
        self.bbox = Aabb::default();
    }
}

impl Hittable for HittableList  {
    fn hit(&self, r: &Ray, ray_t: &Interval) -> Option<HitRecord> {
        let mut hit_record: Option<HitRecord> = None;
        let mut closest_so_far: f64 = ray_t.max;

        for object in &self.objects {
            if let Some(temp_rec) = object.hit(r, &Interval::new(ray_t.min, closest_so_far)) {
                closest_so_far = temp_rec.t;
                hit_record = Some(temp_rec.clone());
            }
        }

        hit_record
    }

    fn bounding_box(&self) -> &Aabb {
        &self.bbox
    }
}