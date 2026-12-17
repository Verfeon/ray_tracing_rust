use crate::{math::Point, rendering::Color};

pub(crate) trait Texture {
    fn value(&self, u: f64, v: f64, p: &Point) -> Color;
}

pub(crate) struct SolidColorTexture {
    albedo: Color
}

impl Texture for SolidColorTexture {
    fn value(&self, _u: f64, _v: f64, _p: &Point) -> Color {
        self.albedo
    }
}

impl SolidColorTexture {
    pub(crate) fn new(albedo: Color) -> SolidColorTexture {
        SolidColorTexture { albedo }
    }

    pub(crate) fn from_rgb(red: f64, green: f64, blue: f64) -> SolidColorTexture {
        SolidColorTexture { albedo: Color { r: red, g: green, b: blue } }
    }
}