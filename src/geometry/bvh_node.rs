use std::{cmp::Ordering, rc::Rc};

use crate::{geometry::{Aabb, HitRecord, Hittable, HittableList}, math::{Interval, Ray, random_i32}};

pub(crate) struct BVHNode {
    left: Rc<dyn Hittable>,
    right: Rc<dyn Hittable>,
    bbox: Aabb
}

impl Hittable for BVHNode {
    fn hit(&self, r: &Ray, ray_t: &Interval) -> Option<HitRecord> {
        if self.bbox.hit(r, ray_t).is_none() {
            return None;
        }

        let hit_left: Option<HitRecord>  = self.left.hit(r, ray_t);
        let interval: Interval = Interval::new(ray_t.min, hit_left.as_ref().map_or(ray_t.max, |hit| hit.t));
        let hit_right: Option<HitRecord> = self.right.hit(r, &interval);

        hit_right.or(hit_left)
    }

    fn bounding_box(&self) -> &Aabb {
        &self.bbox
    }
}

impl BVHNode {
    pub(crate) fn new(mut list: HittableList) -> BVHNode {
        assert!(!list.objects.is_empty());
        let end: usize = list.objects.len();
        Self::from_objects(&mut list.objects, 0, end)
    }

    fn from_objects(objects: &mut [Rc<dyn Hittable>], start: usize, end: usize) -> BVHNode {
        let mut bbox: Aabb = Aabb::default();
        for object in objects.iter(){
            bbox = bbox.merge(object.bounding_box());
        }
        let axis: i32 = bbox.longest_axis();

        let object_span: usize = end-start;

        let left: Rc<dyn Hittable>;
        let right: Rc<dyn Hittable>;

        if object_span == 1 {
            left = objects.get(start).unwrap().clone();
            right = left.clone();
        } else if object_span == 2 {
            left = objects.get(start).unwrap().clone();
            right = objects.get(start+1).unwrap().clone();
        } else {
            objects[start..end].sort_by(|a: &Rc<dyn Hittable + 'static>, b: &Rc<dyn Hittable + 'static>| Self::box_compare(a, b, axis));

            let mid: usize = start + object_span/2;
            left = Rc::new(BVHNode::from_objects(objects, start, mid));
            right = Rc::new(BVHNode::from_objects(objects, mid, end));
        }

        BVHNode { left, right, bbox }
    }

    fn box_compare(a: &Rc<dyn Hittable>, b: &Rc<dyn Hittable>, axis_index: i32) -> Ordering {
        let a_axis_interval: &Interval = a.bounding_box().axis_interval(axis_index);
        let b_axis_interval: &Interval = b.bounding_box().axis_interval(axis_index);

        if a_axis_interval.min < b_axis_interval.min {
            Ordering::Less
        } else if a_axis_interval.min > b_axis_interval.min {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }
}