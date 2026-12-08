mod geometry;
mod math;
mod rendering;

use crate::{
    geometry::{HittableList, Sphere}, 
    math::{Point, Vec3Like},
    rendering::Camera
};

fn main() {
    // World

    let mut world: HittableList = HittableList::new();

    world.add(Sphere::create(Point::from_xyz(0., 0., -1.), 0.5));
    world.add(Sphere::create(Point::from_xyz(0., -100.5, -1.), 100.));

    let mut camera: Camera = Camera::new();
    camera.aspect_ratio = 16./9.;
    camera.image_width = 400;
    camera.samples_per_pixel = 100;
    camera.max_depth = 50;

    camera.render(&world);
}