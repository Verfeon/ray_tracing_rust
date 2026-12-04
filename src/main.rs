mod geometry;
mod math;
mod rendering;

use std::fs::File;
use std::io::prelude::*;
use crate::{
    geometry::{
        hittable::Hittable, 
        hittable::HitRecord,
        sphere::Sphere
    }, 
    math::{point::Point, ray::Ray, vec3::Vec3, vec3like::vec3like::Vec3Like}, rendering::color::*
};


fn ray_color(r: &Ray) -> Color {
    let sphere = Sphere::create(Point::from_xyz(1., 0., -1.), 0.5);
    let mut hit_record = HitRecord::default();
    if sphere.hit(r, 0., 100., &mut hit_record) {
        let n: Vec3 = hit_record.normal;
        return 0.5 * Color::from_xyz(n.x()+1., n.y()+1., n.z()+1.);
    }

    let unit_direction = r.direction().normalize();
    let a = 0.5 * (unit_direction.y() + 1.0);
    (1.0 - a) * Color::from_xyz(1.0, 1.0, 1.0) + a * Color::from_xyz(0.5, 0.7, 1.0)
}

fn main() {
    // Image

    let aspect_ratio: f64 = 16./9.;
    let image_width : i32 = 400;

    // Calculate the image height an ensure that it's at least 1
    let mut image_height : i32 = (image_width as f64/aspect_ratio) as i32;
    image_height = if image_height < 1 { 1 } else { image_height };

    // Camera

    let focal_length : f64 = 1.0;
    let viewport_height : f64 = 2.0;
    let viewport_width : f64 = (image_width as f64 / image_height as f64) * viewport_height;
    let camera_center : Point = Point::zero();

    // Calculate the vectors across the horizontal and down the vertical edges.
    let viewport_u: Vec3 = Vec3::from_xyz(viewport_width, 0., 0.);
    let viewport_v: Vec3 = Vec3::from_xyz(0., -viewport_height, 0.);

    // Calculate the horizontal and vertical delta vectors from pixel to pixel.
    let pixel_delta_u: Vec3  = viewport_u / (image_width as f64); 
    let pixel_delta_v: Vec3  = viewport_v / (image_height as f64); 

    // Calculate the location of the upper left pixel.
    let viewport_upper_left: Point = camera_center - Vec3::from_xyz(0., 0., focal_length) - viewport_u/2. - viewport_v/2.;
    let pixel00_loc: Point = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

    // Render

    let mut file: File = File::create("images/image.ppm").expect("An image file should be opened");

    writeln!(file, "P3\n{0} {1}\n255", image_width, image_height).expect("It should be possible to write the header of the image file");

    for j in 0..image_height {
        let j_f: f64 = j as f64;
        println!("Scanlines remaining: {}", image_height-j);
        for i in 0..image_width {
            let i_f = i as f64;
            let pixel_center: Point = pixel00_loc + (i_f * pixel_delta_u) + (j_f * pixel_delta_v);
            let ray_direction = pixel_center - camera_center;

            let r : Ray = Ray::create(camera_center, ray_direction);
            let pixel_color: Color = ray_color(&r);

            write_color(&file, &pixel_color);
        }
    }
    println!("Done !");
}