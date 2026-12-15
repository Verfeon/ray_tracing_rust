mod geometry;
mod math;
mod rendering;

use std::{any::Any, rc::Rc};

use crate::{
    geometry::{BVHNode, HittableList, Sphere}, math::{Point, Vec3, Vec3Like, random, random_range}, rendering::{Camera, Color, materials::{Dielectric, Lambertian, Material, Metal}, textures::{Checker, Image}}
};

fn bouncing_spheres() {
    // World
    let mut world: HittableList = HittableList::new();

    let material_ground: Rc<Lambertian> = Rc::new(Lambertian::from_color(&Color::from_value(0.5)));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., -1000., -1.), 1000., &material_ground)));

    for a in -9..9 {
        for b in -9..9 {
            let choose_mat: f64 = random();
            let center: Point = Point::from_xyz(a as f64 + 0.9*random(), 0.2, b as f64 + 0.9 * random());

            if (center - Point::from_xyz(4., 0.2, 0.)).length() > 0.9 {
                if choose_mat < 0.8 {
                    // diffuse
                    let albedo: Color = Color::random() * Color::random();
                    let sphere_material: Rc<Lambertian> = Rc::new(Lambertian::from_color(&albedo));
                    let center2: Point = center + Vec3::from_xyz(0., random()*0.5, 0.);
                    world.add(Rc::new(Sphere::new_moving(center, center2, 0.2, &sphere_material)));
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo: Color = Color::random_range(0.5, 1.);
                    let fuzz: f64 = random_range(0., 0.5);
                    let sphere_material: Rc<Metal> = Rc::new(Metal::new(&albedo, fuzz));
                    world.add(Rc::new(Sphere::new_stationary(center, 0.2, &sphere_material)));
                } else {
                    // glass
                    let sphere_material: Rc<Dielectric> = Rc::new(Dielectric::new(1.5));
                    world.add(Rc::new(Sphere::new_stationary(center, 0.2, &sphere_material)));
                }
            }
        }
    }

    let material1: Rc<Dielectric> = Rc::new(Dielectric::new(1.5));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., 1., 0.), 1., &material1)));

    let material2: Rc<Lambertian> = Rc::new(Lambertian::from_color(&Color::from_xyz(0.4, 0.2, 0.1)));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(-4., 1., 0.), 1., &material2)));

    let material3: Rc<Metal> = Rc::new(Metal::new(&Color::from_xyz(0.7, 0.6, 0.5), 0.0));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(4., 1., 0.), 1., &material3)));

    let BVH_world: BVHNode = BVHNode::new(world);

    let mut camera: Camera = Camera::default();
    camera.image_width = 400;
    camera.samples_per_pixel = 60;
    camera.max_depth = 25;

    camera.vfov_deg = 20.;
    camera.lookfrom = Point::from_xyz(13., 2., 3.);
    camera.lookat = Point::zero();
    camera.view_up = Vec3::from_xyz(0., 1., 0.);

    camera.defocus_angle = 0.6;
    camera.focus_dist = 10.;
    
    camera.render(&BVH_world, "bouncing_spheres");
}

fn checkered_spheres() {
    let mut world: HittableList = HittableList::new();

    let checker: Rc<Checker> = Rc::new(Checker::with_color(0.32, &Color::from_xyz(0.2, 0.3, 0.1), &Color::from_value(0.9)));
    let material: Rc<Lambertian> = Rc::new(Lambertian::new(&checker));

    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., -10., 0.), 10., &material)));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., 10., 0.), 10., &material)));

    let BVH_world: BVHNode = BVHNode::new(world);

    let mut camera: Camera = Camera::default();
    camera.image_width = 400;
    camera.samples_per_pixel = 100;
    camera.max_depth = 50;

    camera.vfov_deg = 20.;
    camera.lookfrom = Point::from_xyz(13., 2., 3.);
    camera.lookat = Point::zero();
    camera.view_up = Vec3::from_xyz(0., 1., 0.);

    camera.defocus_angle = 0.;
    
    camera.render(&BVH_world, "checkered_spheres");
}

fn earth() {
    let earth_texture: Rc<Image> = Rc::new(Image::from_str("earthmap.jpg"));
    let earth_surface: Rc<Lambertian> = Rc::new(Lambertian::new(&earth_texture));
    let globe: Sphere = Sphere::new_stationary(Point::zero(), 2., &earth_surface);

    let mut cam: Camera = Camera::default();

    cam.aspect_ratio = 16./9.;
    cam.image_width = 1920;
    cam.samples_per_pixel = 100;
    cam.max_depth = 50;

    cam.vfov_deg = 20.;
    cam.lookfrom = Point::from_xyz(0., 0., 12.);
    cam.lookat = Point::zero();
    cam.view_up = Vec3::from_xyz(0., 1., 0.);

    cam.defocus_angle = 0.;

    cam.render(&globe, "earth");
}

fn main() {
    match 1 {
        1 => bouncing_spheres(),
        2 => checkered_spheres(),
        3 => earth(),
        _ => panic!("Choose a valid function")
    }
}