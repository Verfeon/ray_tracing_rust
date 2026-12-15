use crate::math::{
    INFINITY, Interval, Point, Ray, Vec3, Vec3Like, deg2rad, random
};
use super::color::*;
use crate::geometry::{HitRecord, Hittable};
use std::fs::File;
use std::io::Write;

pub(crate) struct Camera {
    /// Ratio of image width over height
    pub(crate) aspect_ratio: f64,           
    /// Rendered image width in pixel count
    pub(crate) image_width: i32,            
    /// Count of random samples for each pixel
    pub(crate) samples_per_pixel: i32,      
    /// Maximum number of ray bounces into scene
    pub(crate) max_depth: i32,              
    /// Vertical view angle (field of view)
    pub(crate) vfov_deg: f64,               
    /// Point camera is looking from
    pub(crate) lookfrom: Point,             
    /// Point camera is looking at
    pub(crate) lookat: Point,               
    /// Camera-relative "up" direction
    pub(crate) view_up: Vec3,             
    /// Variation angle of rays through each pixel
    pub(crate) defocus_angle: f64,
    /// Distance from camera lookfrom point to plane of perfect focus
    pub(crate) focus_dist: f64,  

    /// Rendered image height
    image_height: i32,                      
    /// Color scale factor for a sum of pixel samples
    pixel_samples_scale: f64,               
    /// Camera center
    center: Point,                          
    /// Location of pixel 0, 0
    pixel00_loc: Point,                     
    /// Offset to pixel to the right
    pixel_delta_u: Vec3,                    
    /// Offset to pixel below
    pixel_delta_v: Vec3,                    
    /// Camera frame first basis vector
    u: Vec3,  
    /// Camera frame second basis vector
    v: Vec3,  
    /// Camera frame third basis vector
    w: Vec3,
    /// Defocus disk horizontal radius
    defocus_disk_u: Vec3,
    /// Defocus disk vertical radius
    defocus_disk_v: Vec3,
}

impl Default for Camera {
    fn default() -> Camera {
        Camera{aspect_ratio: 16./9., image_width: 400, samples_per_pixel: 100, max_depth: 50, 
            vfov_deg: 90., lookfrom: Point::zero(), lookat: Point::from_xyz(0., 0., -1.), view_up: Vec3::from_xyz(0., 1., 0.),
            defocus_angle: 0., focus_dist: 10., image_height: 1, pixel_samples_scale: 0., center: Point::zero(), 
            pixel00_loc: Point::zero(), pixel_delta_u: Vec3::zero(), pixel_delta_v: Vec3::zero(),
            u: Vec3::zero(), v: Vec3::zero(), w: Vec3::zero(), defocus_disk_u: Vec3::zero(), defocus_disk_v: Vec3::zero()
        }
    }
}

impl Camera {
    fn initialize(&mut self) {
        self.image_height = (self.image_width as f64/self.aspect_ratio) as i32;
        self.image_height = if self.image_height < 1 { 1 } else { self.image_height };

        self.pixel_samples_scale = 1./ self.samples_per_pixel as f64;

        self.center = self.lookfrom;

        // Determine viewport dimensions
        let theta: f64 = deg2rad(self.vfov_deg);
        let h = (theta/2.).tan();
        let viewport_height: f64 = 2. * h * self.focus_dist;
        let viewport_width:f64 = viewport_height * (self.image_width as f64/self.image_height as f64);

        // Calculate the u,v,w unit basis vectors for the camera coordinate frame.
        self.w = (self.lookfrom - self.lookat).normalize();
        self.u = self.view_up.cross(&self.w).normalize();
        self.v = self.w.cross(&self.u);
        
        // Calculate the vectors across the horizontal and down the vertical edges.
        let viewport_u: Vec3 = viewport_width * self.u;     // Vector accross viewport horizontal edge
        let viewport_v: Vec3 = viewport_height * -self.v;   // Vector accross viewport vertical edge 

        // Calculate the horizontal and vertical delta vectors from pixel to pixel.
        self.pixel_delta_u  = viewport_u / (self.image_width as f64); 
        self.pixel_delta_v  = viewport_v / (self.image_height as f64); 

        // Calculate the location of the upper left pixel.
        let viewport_upper_left: Point = self.center - (self.focus_dist * self.w) - viewport_u/2. - viewport_v/2.;
        self.pixel00_loc = viewport_upper_left + 0.5 * (self.pixel_delta_u + self.pixel_delta_v);

        // Calculate the camera defocus disk basis vectors.
        let defocus_radius: f64 = self.focus_dist * deg2rad(self.defocus_angle/2.).tan();
        self.defocus_disk_u = self.u * defocus_radius;
        self.defocus_disk_v = self.v * defocus_radius;
    }

    fn ray_color(r: &Ray, depth: i32, world: &dyn Hittable) -> Color {
        if depth <= 0 {
            return Color::zero();
        }

        if let Some(hit_record) = world.hit(r, &Interval::new(0.001, INFINITY)) {
            let attenuation: &mut Color = &mut Color::zero();
            if let Some(scattered) = hit_record.mat.scatter(r, &hit_record, attenuation) {
                return *attenuation * Camera::ray_color(&scattered, depth-1, world);
            }
            return Color::zero();
        }

        let unit_direction = r.direction().normalize();
        let a = 0.5 * (unit_direction.y() + 1.0);
        (1.0 - a) * Color::from_xyz(1.0, 1.0, 1.0) + a * Color::from_xyz(0.5, 0.7, 1.0)
    }

    fn get_ray(&self, i: i32, j: i32) -> Ray {
        // Construct a camera ray originating from the defocus disk and directed at a randomly sampled
        // point around the pixel location i, j.
        let offset: Vec3 = Self::sample_square();
        let pixel_sample: Point = self.pixel00_loc 
                        + ((i as f64 + offset.x()) * self.pixel_delta_u)
                        + ((j as f64 + offset.y()) * self.pixel_delta_v);

        let ray_origin: Point = if self.defocus_angle <= 0. {self.center} else {self.defocus_disk_sample()};
        let ray_direction: Vec3 = pixel_sample - ray_origin;
        let ray_time: f64 = random();

        Ray::with_time(ray_origin, ray_direction, ray_time)
    }

    fn sample_square() -> Vec3 {
        // Returns the vector to a random point in the [-.5,-.5]-[+.5,+.5] unit square.
        Vec3::from_xyz(random() - 0.5, random() - 0.5, 0.)
    }

    fn defocus_disk_sample(&self) -> Point {
        // Returns a random point in the camera defocus disk.
        let p: Vec3 = Vec3::random_in_unit_disk();
        self.center + (p.x() * self.defocus_disk_u) + (p.y() * self.defocus_disk_v)
    }

    pub(crate) fn new(aspect_ratio: f64, image_width: i32, samples_per_pixel: i32, max_depth: i32, vfov_deg: f64) -> Camera {
        Camera{aspect_ratio, image_width, samples_per_pixel, max_depth, vfov_deg, ..Self::default()}
    }

    pub(crate) fn render(&mut self, world: &dyn Hittable, filename: &str) {
        self.initialize();

        let mut file: File = File::create(format!("images/{filename}.ppm")).expect("An image file should be opened");

        writeln!(file, "P3\n{0} {1}\n255", self.image_width, self.image_height).expect("It should be possible to write the header of the image file");

        for j in 0..self.image_height {
            println!("Scanlines remaining: {}", self.image_height-j);
            for i in 0..self.image_width {
                let mut pixel_color: Color = Color::zero();
                for sample in 0..self.samples_per_pixel {
                    let r: Ray = self.get_ray(i, j);
                    pixel_color += Self::ray_color(&r, self.max_depth, world);
                }

                write_color(&file, &(pixel_color * self.pixel_samples_scale));
            }
        }
        println!("Done !");
    }
}