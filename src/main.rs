mod geometry;
mod math;
mod rendering;

use std::rc::Rc;

use crate::{
    geometry::{HittableList, Sphere}, math::{Point, Vec3Like}, rendering::{Camera, Color, materials::{Dielectric, Lambertian, Metal}}
};

fn main() {
    // World

    let material_ground: Rc<Lambertian> = Rc::new(Lambertian::new(&Color::from_xyz(0.8, 0.8, 0.0)));
    let material_center: Rc<Lambertian> = Rc::new(Lambertian::new(&Color::from_xyz(0.1, 0.2, 0.5)));
    let material_left: Rc<Dielectric> = Rc::new(Dielectric::new(1.5));
    let material_bubble: Rc<Dielectric> = Rc::new(Dielectric::new(1./1.5));
    let material_right: Rc<Metal> = Rc::new(Metal::new(&Color::from_xyz(0.8, 0.6, 0.2), 1.0));

    let mut world: HittableList = HittableList::new();
    world.add(Rc::new(Sphere::new(Point::from_xyz(0., -100.5, -1.), 100., material_ground)));
    world.add(Rc::new(Sphere::new(Point::from_xyz(0., 0., -1.2), 0.5, material_center)));
    world.add(Rc::new(Sphere::new(Point::from_xyz(-1., 0., -1.), 0.5, material_left)));
    world.add(Rc::new(Sphere::new(Point::from_xyz(-1., 0., -1.), 0.35, material_bubble)));
    world.add(Rc::new(Sphere::new(Point::from_xyz(1., 0., -1.), 0.5, material_right)));

    let mut camera: Camera = Camera::new(16./9., 400, 100, 60);

    camera.render(&world);
}