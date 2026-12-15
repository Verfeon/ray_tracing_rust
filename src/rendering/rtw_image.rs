use std::{env, path::Path};

use stb_image::image;

pub(crate) struct RtwImage {
    fdata: Option<Vec<f32>>,
    bdata: Vec<u8>,
    image_width: usize,
    image_height: usize,
    bytes_per_scanline: usize
}

impl RtwImage {
    const BYTES_PER_PIXEL: usize = 3;

    pub(crate) fn new(image_filename: &str) -> RtwImage {
        let mut image: RtwImage = RtwImage {
            fdata: None,
            bdata: Vec::new(),
            image_width: 0,
            image_height: 0,
            bytes_per_scanline: 0
        };

        // Search in RTW_IMAGES first.
        if let Ok(image_dir) = env::var("RTW_IMAGES") {
            let path: std::path::PathBuf = Path::new(&image_dir).join(image_filename);

            if image.load(path.to_string_lossy().as_ref()) {
                return image;
            }
        }

        // Search in the usual locations.
        let paths: [String; 8] = [
            image_filename.to_string(),
            format!("images/{image_filename}"),
            format!("../images/{image_filename}"),
            format!("../../images/{image_filename}"),
            format!("../../../images/{image_filename}"),
            format!("../../../../images/{image_filename}"),
            format!("../../../../../images/{image_filename}"),
            format!("../../../../../../images/{image_filename}"),
        ];

        for path in paths {
            if image.load(&path) {
                return image;
            }
        }

        eprintln!("ERROR: Could not load image file {}", image_filename);
        println!("Current directory: {:?}", env::current_dir());
        println!("RTW_IMAGES: {:?}", env::var("RTW_IMAGES"));
        println!("Image path exists: {}", Path::new("images/earthmap.jpg").exists());

        image
    }

    pub(crate) fn load(&mut self, filename: &str) -> bool {
        // Load image as floating-point RGB data.
        let result = stb_image::image::load_with_depth(filename, 3, true);
        match result {
            stb_image::image::LoadResult::ImageU8(image) => {
                self.image_width = image.width;
                self.image_height = image.height;
                self.bytes_per_scanline = image.width * Self::BYTES_PER_PIXEL;

                self.bdata = image.data; 

                true
            },
            stb_image::image::LoadResult::ImageF32(image) => {
                self.image_width = image.width;
                self.image_height = image.height;
                self.bytes_per_scanline = image.width * Self::BYTES_PER_PIXEL;

                self.fdata = Some(image.data);
                self.convert_to_bytes();

                true
            },
            _ => {
                eprintln!("Couldn't load file at path {}", filename);
                false
            }
        }
    }

    pub(crate) fn width(&self) -> usize {
        if self.bdata.is_empty() {
            0
        } else {
            self.image_width
        }
    }

    pub(crate) fn height(&self) -> usize {
        if self.bdata.is_empty() {
            0
        } else {
            self.image_height
        }
    }

    pub(crate) fn pixel_data(&self, x: isize, y: isize) -> &[u8] {
        static MAGENTA: [u8; 3] = [255, 0, 255];

        if self.bdata.is_empty() {
            return &MAGENTA;
        }

        let x: isize = Self::clamp(x, 0, self.image_width as isize);
        let y: isize = Self::clamp(y, 0, self.image_width as isize);

        let offset: usize = (y as usize) * self.bytes_per_scanline + (x as usize) * Self::BYTES_PER_PIXEL;

        &self.bdata[offset..(offset + Self::BYTES_PER_PIXEL)]
    }

    pub(crate) fn clamp(x: isize, low: isize, high: isize) -> isize {
        // Return the value clamped to the range [low, high).
        if x < low {
            low
        } else if x < high {
            x
        } else {
            high - 1
        }
    }

    pub(crate) fn float_to_byte(value: f32) -> u8 {
        if value <= 0. {
            0
        } else if value >= 1. {
            255
        } else {
            (256. * value) as u8
        }
    }

    pub(crate) fn convert_to_bytes(&mut self) {
        // Convert the linear floating point pixel data to bytes, storing the resulting byte
        // data in the `bdata` member.

        let Some(ref fdata) = self.fdata else {return;};

        self.bdata = fdata.iter().map(|&value| Self::float_to_byte(value)).collect();
    }
}