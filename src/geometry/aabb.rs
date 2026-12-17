use crate::math::{Interval, Point, Ray, Vec3, Vec3Like};

pub(crate) struct Aabb {
    pub(crate) x: Interval,
    pub(crate) y: Interval,
    pub(crate) z: Interval
}

impl Default for Aabb {
    fn default() -> Self {
        Aabb{x: Interval::default(), y: Interval::default(), z: Interval::default()}
    }
}

impl Aabb {
    pub(crate) fn new(x: &Interval, y: &Interval, z: &Interval) -> Aabb {
        let mut bbox: Aabb = Aabb{x: x.clone(), y: y.clone(), z: z.clone()};
        bbox.pad_to_minimum();
        bbox
    }

    pub(crate) fn with_point(a: &Point, b: &Point) -> Aabb {
        // Treat the two points a and b as extrema for the bouding box,
        // so we don't require a particular minimum/maximum coordinate order.

        let x: Interval = if a.x() <= b.x() {Interval::new(a.x(), b.x())} else {Interval::new(b.x(), a.x())};   
        let y: Interval = if a.y() <= b.y() {Interval::new(a.y(), b.y())} else {Interval::new(b.y(), a.y())};   
        let z: Interval = if a.z() <= b.z() {Interval::new(a.z(), b.z())} else {Interval::new(b.z(), a.z())};   
        
        let mut bbox: Aabb = Aabb{x, y, z};
        bbox.pad_to_minimum();
        bbox
    }

    pub(crate) fn merge(&self, other: &Aabb) -> Aabb {
        let x: Interval = self.x.merge(&other.x);
        let y: Interval = self.y.merge(&other.y);
        let z: Interval = self.z.merge(&other.z);

        Aabb{x, y, z}
    }

    pub(crate) fn axis_interval(&self, n: i32) -> &Interval {
        if n == 1 {
            &self.y
        } else if n == 2 {
            &self.z
        } else {
            &self.x
        }
    }

    pub(crate) fn longest_axis(&self) -> i32 {
        if self.x.size() > self.y.size() {
            if self.x.size() > self.z.size() {0} else {2}
        } else {
            if self.y.size() > self.z.size() {1} else {2}
        }
    }

    pub(crate) fn hit(&self, r: &Ray, ray_t: &Interval) -> Option<Interval> {
        let ray_origin: Point = r.origin(); 
        let ray_direction: Vec3 = r.direction();
        let mut interval: Interval = ray_t.clone();

        for axis in 0..3 {
            let ax: &Interval = self.axis_interval(axis);
            let axis_direction_inv: f64 = 1./ray_direction.axis(axis);

            let t0: f64 = (ax.min - ray_origin.axis(axis)) * axis_direction_inv;
            let t1: f64 = (ax.max - ray_origin.axis(axis)) * axis_direction_inv;

            if t0 < t1 {
                if t0 > interval.min {
                    interval.min = t0;
                }
                if t1 < interval.max {
                    interval.max = t1;
                }
            } else {
                if t1 > interval.min {
                    interval.min = t1;
                }
                if t0 < interval.max {
                    interval.max = t0;
                }
            }

            if interval.max < interval.min {
                return None;
            }
        }

        Some(interval)
    } 

    fn pad_to_minimum(&mut self) {
        // Adjusts th AABB so that no side is narrower than some delta, padding if necessary.

        let delta: f64 = 0.0001;
        if self.x.size() < delta {self.x = self.x.expand(delta);}
        if self.y.size() < delta {self.y = self.y.expand(delta);}
        if self.z.size() < delta {self.z = self.z.expand(delta);}
    }
}