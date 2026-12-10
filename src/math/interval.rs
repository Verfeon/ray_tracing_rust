use crate::math::INFINITY;

#[derive(Clone)]
pub(crate) struct Interval {
    min: f64,
    max: f64
}

impl Default for Interval {
    fn default() -> Interval {
        Interval { min: INFINITY, max: -INFINITY }
    }
}

impl Interval {
    pub(crate) fn new(min: f64, max: f64) -> Interval {
        Interval { min, max }
    }

    pub(crate) fn min(&self) -> f64 {
        self.min
    }

    pub(crate) fn max(&self) -> f64 {
        self.max
    }

    pub(crate) fn size(&self) -> f64 {
        self.max - self.min
    }

    pub(crate) fn contains(&self, x: f64) -> bool {
        self.min <= x && x <= self.max
    }

    pub(crate) fn surrounds(&self, x: f64) -> bool {
        self.min < x && x < self.max
    }

    pub(crate) fn clamp(&self, x: f64) -> f64 {
        if x < self.min {
            self.min
        } else if x > self.max {
            self.max
        } else {
            x
        }
    }
}

pub(crate) const EMPTY: Interval = Interval{min: INFINITY, max: -INFINITY};
pub(crate) const UNIVERSE: Interval = Interval{min: -INFINITY, max: INFINITY};