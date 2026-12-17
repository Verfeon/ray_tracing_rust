use crate::{math::{Interval, Point, Vec3Like}, rendering::{Color, RtwImage, textures::Texture}};

pub(crate) struct ImageTexture {
    image: RtwImage
}

impl Texture for ImageTexture {
    fn value(&self, u: f64, v: f64, _p: &Point) -> Color {
        // If we have no texture data, then return solid cyan as a debugging aid.
        if self.image.height() <= 0 {return Color::from_xyz(0., 1., 1.);}

        // Clamp input texture coordinates to [0, 1] x [1, 0]
        let interval: Interval = Interval::new(0., 1.);
        let u: f64 = interval.clamp(u);
        let v: f64 = 1. - interval.clamp(v);

        let i: isize = (u * self.image.width() as f64) as isize;
        let j: isize = (v * self.image.height() as f64) as isize;
        let pixel: &[u8] = self.image.pixel_data(i, j);

        let color_scale: f64 = 1./255.;
        color_scale * Color::from_xyz(pixel[0] as f64, pixel[1] as f64, pixel[2] as f64)
    }
}

impl ImageTexture {
    pub(crate) fn new(image: RtwImage) -> ImageTexture {
        ImageTexture { image }
    }

    pub(crate) fn from_str(image_filename: &str) -> ImageTexture {
        ImageTexture { image: RtwImage::new(image_filename) }
    }
}