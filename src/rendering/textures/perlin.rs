use crate::{math::{Perlin, Point, Vec3Like}, rendering::{Color, textures::Texture}};

pub(crate) struct NoiseTexture {
    noise: Perlin,
    scale: f64
}

impl Texture for NoiseTexture {
    fn value(&self, u: f64, v: f64, p: &Point) -> Color {
        Color::from_xyz(0.4, 0.1, 0.) * 0.5 * (1. + (self.scale * p.z() + self.noise.turbulence(&p, 7)).sin())
    }
}

impl NoiseTexture {
    pub(crate) fn new(scale: f64) -> NoiseTexture {
        NoiseTexture { noise: Perlin::new(), scale }
    }
}