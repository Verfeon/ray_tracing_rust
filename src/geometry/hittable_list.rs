use super::hittable::{
    Hittable,
    HitRecord
};
use crate::math::{
    Interval, Ray
};

pub(crate) struct HittableList {
    objects: Vec<Box<dyn Hittable>>
}

impl HittableList {
    pub(crate) fn new() -> Self {
        Self { objects: Vec::new() }
    }

    pub(crate) fn add<T: Hittable + 'static>(&mut self, object: T) {
        self.objects.push(Box::new(object));
    }

    pub(crate) fn clear(&mut self) {
        self.objects.clear();
    }
}

impl Hittable for HittableList  {
    fn hit(&self, r: &Ray, ray_t: &Interval, hit_record: &mut HitRecord) -> bool {
        let mut temp_rec: HitRecord = HitRecord::default();
        let mut hit_anything: bool = false;
        let mut closest_so_far: f64 = ray_t.max();

        for object in &self.objects {
            if object.hit(r, &Interval::create(ray_t.min(), closest_so_far), &mut temp_rec) {
                hit_anything = true;
                closest_so_far = temp_rec.t;
                *hit_record = temp_rec.clone();
            }
        }

        hit_anything
    }
}