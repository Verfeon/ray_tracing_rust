mod geometry;
mod math;
mod rendering;

use std::rc::Rc;

use crate::{
    geometry::{BVHNode, HittableList, Sphere}, math::{Point, Vec3, Vec3Like, random, random_range}, rendering::{Camera, Color, materials::{Dielectric, Lambertian, Material, Metal}}
};

fn main() {
    // World
    let mut world: HittableList = HittableList::new();

    let material_ground: Rc<Lambertian> = Rc::new(Lambertian::new(&Color::from_xyz(0.5, 0.5, 0.5)));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., -1000., -1.), 1000., material_ground)));

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat: f64 = random();
            let center: Point = Point::from_xyz(a as f64 + 0.9*random(), 0.2, b as f64 + 0.9 * random());

            if (center - Point::from_xyz(4., 0.2, 0.)).length() > 0.9 {
                let sphere_material: Rc<dyn Material>;

                if choose_mat < 0.8 {
                    // diffuse
                    let albedo: Color = Color::random() * Color::random();
                    sphere_material = Rc::new(Lambertian::new(&albedo));
                    let center2: Point = center + Vec3::from_xyz(0., random()*0.5, 0.);
                    world.add(Rc::new(Sphere::new_stationary(center, 0.2, sphere_material)));
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo: Color = Color::random_range(0.5, 1.);
                    let fuzz: f64 = random_range(0., 0.5);
                    sphere_material = Rc::new(Metal::new(&albedo, fuzz));
                    world.add(Rc::new(Sphere::new_stationary(center, 0.2, sphere_material)));
                } else {
                    // glass
                    sphere_material = Rc::new(Dielectric::new(1.5));
                    world.add(Rc::new(Sphere::new_stationary(center, 0.2, sphere_material)));
                }
            }
        }
    }

    let material1: Rc<Dielectric> = Rc::new(Dielectric::new(1.5));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., 1., 0.), 1., material1)));

    let material2: Rc<Lambertian> = Rc::new(Lambertian::new(&Color::from_xyz(0.4, 0.2, 0.1)));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(-4., 1., 0.), 1., material2)));

    let material3: Rc<Metal> = Rc::new(Metal::new(&Color::from_xyz(0.7, 0.6, 0.5), 0.0));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(4., 1., 0.), 1., material3)));

    let BVH_world: BVHNode = BVHNode::new(world);

    let mut camera: Camera = Camera::default();
    camera.image_width = 400;
    camera.samples_per_pixel = 80;
    camera.max_depth = 30;

    camera.vfov_deg = 20.;
    camera.lookfrom = Point::from_xyz(13., 2., 3.);
    camera.lookat = Point::zero();
    camera.view_up = Vec3::from_xyz(0., 1., 0.);

    camera.defocus_angle = 0.6;
    camera.focus_dist = 10.;
    
    camera.render(&BVH_world);
}