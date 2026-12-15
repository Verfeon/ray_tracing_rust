use crate::{math::Point, rendering::Color};

pub(crate) trait Texture {
    fn value(&self, u: f64, v: f64, p: &Point) -> Color;
}

pub(crate) struct SolidColor {
    albedo: Color
}

impl Texture for SolidColor {
    fn value(&self, u: f64, v: f64, p: &Point) -> Color {
        self.albedo
    }
}

impl SolidColor {
    pub(crate) fn new(albedo: Color) -> SolidColor {
        SolidColor { albedo }
    }

    pub(crate) fn from_rgb(red: f64, green: f64, blue: f64) -> SolidColor {
        SolidColor { albedo: Color { r: red, g: green, b: blue } }
    }
}