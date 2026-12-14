use crate::math::INFINITY;

#[derive(Clone)]
pub(crate) struct Interval {
    pub(crate) min: f64,
    pub(crate) max: f64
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

    pub(crate) fn merge(&self, other: &Interval) -> Interval {
        let min: f64 = if self.min <= other.min {self.min} else {other.min};
        let max: f64 = if self.max >= other.max {self.max} else {other.max};

        Interval{min, max}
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

    pub(crate) fn expand(&self, delta: f64) -> Interval {
        let padding: f64 = delta/2.;
        Interval { min: self.min - padding, max: self.max + padding }
    }
}

pub(crate) const EMPTY: Interval = Interval{min: INFINITY, max: -INFINITY};
pub(crate) const UNIVERSE: Interval = Interval{min: -INFINITY, max: INFINITY};