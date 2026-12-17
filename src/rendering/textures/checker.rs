use std::{rc::Rc};

use crate::{math::{Point, Vec3Like}, rendering::{Color, textures::SolidColorTexture}};
use super::Texture;

pub(crate) struct CheckerTexture {
    inv_scale: f64,
    even: Rc<dyn Texture>,
    odd: Rc<dyn Texture>
}

impl Texture for CheckerTexture {
    fn value(&self, u: f64, v: f64, p: &Point) -> Color {
        let x_int: i64 = (self.inv_scale * p.x()).floor() as i64;
        let y_int: i64 = (self.inv_scale * p.y()).floor() as i64;
        let z_int: i64 = (self.inv_scale * p.z()).floor() as i64;

        if (x_int + y_int + z_int) % 2 == 0 {self.even.value(u, v, p)} else {self.odd.value(u, v, p)}
    }
}

impl CheckerTexture {
    pub(crate) fn new(scale: f64, even: Rc<dyn Texture>, odd: Rc<dyn Texture>) -> CheckerTexture {
        CheckerTexture { inv_scale: 1./scale, even, odd }
    }

    pub(crate) fn with_color(scale: f64, c1: &Color, c2: &Color) -> CheckerTexture {
        CheckerTexture { inv_scale: 1./scale, even: Rc::new(SolidColorTexture::new(*c1)), odd: Rc::new(SolidColorTexture::new(*c2)) }
    }
}