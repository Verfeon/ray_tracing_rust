use rand;

pub(crate) const INFINITY: f64 = f64::INFINITY;
pub(crate) const PI: f64 = std::f64::consts::PI;

pub(crate) fn deg2rad(degrees: f64) -> f64 {
    degrees * PI / 180.
}

pub(crate) fn random() -> f64 {
    rand::random()
}

pub(crate) fn random_range(min: f64, max: f64) -> f64 {
    rand::random_range(min..max)
}

pub(crate) fn random_i32(min: i32, max: i32) -> i32 {
    rand::random_range(min..(max+1))
}