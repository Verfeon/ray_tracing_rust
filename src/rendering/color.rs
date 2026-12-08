use crate::math::vec3like::macros::*;
use crate::math::{Interval, Vec3Like};
use std::io::Write;

#[derive(Clone, Copy)]
pub struct Color {
    pub(crate) r: f64,
    pub(crate) g: f64,
    pub(crate) b: f64
}

impl Vec3Like for Color {
    fn x(&self) -> f64 {self.r}
    fn y(&self) -> f64 {self.g}
    fn z(&self) -> f64 {self.b}

    fn from_xyz(x: f64, y: f64, z: f64) -> Color { Color {r: x , g: y, b: z} }
}

impl_add_vec3like!(Color, Color => Color);
impl_add_assign_vec3like!(Color, Color);

impl_sub_vec3like!(Color, Color => Color);
impl_sub_assign_vec3like!(Color, Color);

impl_mul_vec3like!(Color, Color => Color);
impl_mul_assign_vec3like!(Color, Color);

impl_scalar_mul_vec3like!(Color);
impl_scalar_mul_assign_vec3like!(Color);

impl_scalar_div_vec3like!(Color);
impl_scalar_div_assign_vec3like!(Color);

impl_display_vec3like!(Color);

pub(crate) fn write_color(mut f: &std::fs::File, color: &Color) {
    // Translate the [0, 1] component values to the byte range [0, 255].
    let intensity: Interval = Interval::create(0., 1.);
    let r_byte: u8 = (255. * intensity.clamp(color.r)) as u8;
    let g_byte: u8 = (255. * intensity.clamp(color.g)) as u8;
    let b_byte: u8 = (255. * intensity.clamp(color.b)) as u8;

    writeln!(f, "{0} {1} {2}", r_byte, g_byte, b_byte).expect("Couldn't write in file");
}