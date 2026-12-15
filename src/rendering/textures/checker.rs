use std::{ffi::c_char, rc::Rc};

use crate::{math::{Point, Vec3Like}, rendering::{Color, textures::SolidColor}};
use super::Texture;

pub(crate) struct Checker {
    inv_scale: f64,
    even: Rc<dyn Texture>,
    odd: Rc<dyn Texture>
}

impl Texture for Checker {
    fn value(&self, u: f64, v: f64, p: &Point) -> Color {
        let x_int: i64 = (self.inv_scale * p.x()).floor() as i64;
        let y_int: i64 = (self.inv_scale * p.y()).floor() as i64;
        let z_int: i64 = (self.inv_scale * p.z()).floor() as i64;

        if (x_int + y_int + z_int) % 2 == 0 {self.even.value(u, v, p)} else {self.odd.value(u, v, p)}
    }
}

impl Checker {
    pub(crate) fn new(scale: f64, even: Rc<dyn Texture>, odd: Rc<dyn Texture>) -> Checker {
        Checker { inv_scale: 1./scale, even, odd }
    }

    pub(crate) fn with_color(scale: f64, c1: &Color, c2: &Color) -> Checker {
        Checker { inv_scale: 1./scale, even: Rc::new(SolidColor::new(*c1)), odd: Rc::new(SolidColor::new(*c2)) }
    }
}