mod geometry;
mod math;
mod rendering;

use std::rc::Rc;

use crate::{
    geometry::{BVHNode, Circle, HittableList, Quad, Sphere, Triangle}, math::{Point, Vec3, Vec3Like, random, random_range}, rendering::{Camera, Color, materials::{Dielectric, DiffuseLight, Lambertian, Metal}, textures::{CheckerTexture, ImageTexture, NoiseTexture}}
};

fn bouncing_spheres() {
    // World
    let mut world: HittableList = HittableList::new();

    let material_ground: Rc<Lambertian> = Rc::new(Lambertian::from_color(Color::from_value(0.5)));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., -1000., -1.), 1000., material_ground)));

    for a in -9..9 {
        for b in -9..9 {
            let choose_mat: f64 = random();
            let center: Point = Point::from_xyz(a as f64 + 0.9*random(), 0.2, b as f64 + 0.9 * random());

            if (center - Point::from_xyz(4., 0.2, 0.)).length() > 0.9 {
                if choose_mat < 0.8 {
                    // diffuse
                    let albedo: Color = Color::random() * Color::random();
                    let sphere_material: Rc<Lambertian> = Rc::new(Lambertian::from_color(albedo));
                    let center2: Point = center + Vec3::from_xyz(0., random()*0.5, 0.);
                    world.add(Rc::new(Sphere::new_moving(center, center2, 0.2, sphere_material)));
                } else if choose_mat < 0.95 {
                    // metal
                    let albedo: Color = Color::random_range(0.5, 1.);
                    let fuzz: f64 = random_range(0., 0.5);
                    let sphere_material: Rc<Metal> = Rc::new(Metal::new(albedo, fuzz));
                    world.add(Rc::new(Sphere::new_stationary(center, 0.2, sphere_material)));
                } else {
                    // glass
                    let sphere_material: Rc<Dielectric> = Rc::new(Dielectric::new(1.5));
                    world.add(Rc::new(Sphere::new_stationary(center, 0.2, sphere_material)));
                }
            }
        }
    }

    let material1: Rc<Dielectric> = Rc::new(Dielectric::new(1.5));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., 1., 0.), 1., material1)));

    let material2: Rc<Lambertian> = Rc::new(Lambertian::from_color(Color::from_xyz(0.4, 0.2, 0.1)));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(-4., 1., 0.), 1., material2)));

    let material3: Rc<Metal> = Rc::new(Metal::new(Color::from_xyz(0.7, 0.6, 0.5), 0.0));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(4., 1., 0.), 1., material3)));

    let bvh_world: BVHNode = BVHNode::new(world);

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
    
    camera.render(&bvh_world, "bouncing_spheres");
}

fn checkered_spheres() {
    let mut world: HittableList = HittableList::new();

    let checker: Rc<CheckerTexture> = Rc::new(CheckerTexture::with_color(0.32, Color::from_xyz(0.2, 0.3, 0.1), Color::from_value(0.9)));
    let material: Rc<Lambertian> = Rc::new(Lambertian::new(checker));

    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., -10., 0.), 10., material.clone())));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., 10., 0.), 10., material)));

    let bvh_world: BVHNode = BVHNode::new(world);

    let mut camera: Camera = Camera::default();
    camera.image_width = 400;
    camera.samples_per_pixel = 100;
    camera.max_depth = 50;

    camera.vfov_deg = 20.;
    camera.lookfrom = Point::from_xyz(13., 2., 3.);
    camera.lookat = Point::zero();
    camera.view_up = Vec3::from_xyz(0., 1., 0.);

    camera.defocus_angle = 0.;
    
    camera.render(&bvh_world, "checkered_spheres");
}

fn earth() {
    let earth_texture: Rc<ImageTexture> = Rc::new(ImageTexture::from_str("earthmap.jpg"));
    let earth_surface: Rc<Lambertian> = Rc::new(Lambertian::new(earth_texture));
    let globe: Sphere = Sphere::new_stationary(Point::zero(), 2., earth_surface);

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

fn perlin_spheres() {
    let mut world = HittableList::new();

    let perlin_texture: Rc<NoiseTexture> = Rc::new(NoiseTexture::new(4.));
    let perlin_material: Rc<Lambertian> = Rc::new(Lambertian::new(perlin_texture));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., -1000., 0.), 1000., perlin_material.clone())));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., 2., 0.), 2., perlin_material)));

    let mut cam: Camera = Camera::default();

    cam.aspect_ratio = 16./9.;
    cam.image_width = 400;
    cam.samples_per_pixel = 100;
    cam.max_depth = 50;

    cam.vfov_deg = 20.;
    cam.lookfrom = Point::from_xyz(13., 2., 3.);
    cam.lookat = Point::zero();
    cam.view_up = Vec3::from_xyz(0., 1., 0.);

    cam.defocus_angle = 0.;

    cam.render(&world, "perlin_spheres");
}

fn quads() {
    let mut world = HittableList::new();

    // Materials
    let left_red: Rc<Lambertian>     = Rc::new(Lambertian::from_color(Color::from_xyz(1., 0.2, 0.2)));
    let back_green: Rc<Lambertian>   = Rc::new(Lambertian::from_color(Color::from_xyz(0.2, 1., 0.2)));
    let right_blue: Rc<Lambertian>   = Rc::new(Lambertian::from_color(Color::from_xyz(0.2, 0.2, 1.)));
    let upper_orange: Rc<Lambertian> = Rc::new(Lambertian::from_color(Color::from_xyz(1., 0.5, 0.)));
    let lower_teal: Rc<Lambertian>   = Rc::new(Lambertian::from_color(Color::from_xyz(0.2, 0.8, 0.8)));

    // Quads
    world.add(Rc::new(Quad::new(Point::from_xyz(-3., 0., 3.), Vec3::from_xyz(0., 0., -2.), Vec3::from_xyz(0., 2., 0.), left_red)));
    world.add(Rc::new(Quad::new(Point::from_xyz(0., 0., 0.), Vec3::from_xyz(2., 0., 0.), Vec3::from_xyz(0., 2., 0.), back_green)));
    world.add(Rc::new(Quad::new(Point::from_xyz(3., 0., 3.),  Vec3::from_xyz(0., 0., 2.), Vec3::from_xyz(0., 2., 0.), right_blue)));
    world.add(Rc::new(Quad::new(Point::from_xyz(0., 3., 3.),  Vec3::from_xyz(2., 0., 0.), Vec3::from_xyz(0., 0., 2.), upper_orange)));
    world.add(Rc::new(Quad::new(Point::from_xyz(0., -3., 3.), Vec3::from_xyz(2., 0., 0.), Vec3::from_xyz(0., 0., -2.), lower_teal)));

    let mut cam: Camera = Camera::default();

    cam.aspect_ratio = 1.;
    cam.image_width = 400;
    cam.samples_per_pixel = 200;
    cam.max_depth = 50;

    cam.vfov_deg = 80.;
    cam.lookfrom = Point::from_xyz(0., 0., 9.);
    cam.lookat = Point::zero();
    cam.view_up = Vec3::from_xyz(0., 1., 0.);

    cam.defocus_angle = 0.;

    cam.render(&world, "quads");
}

fn circles() {
    let mut world = HittableList::new();

    // Materials
    let left_red: Rc<Lambertian>     = Rc::new(Lambertian::from_color(Color::from_xyz(1., 0.2, 0.2)));
    let back_green: Rc<Lambertian>   = Rc::new(Lambertian::from_color(Color::from_xyz(0.2, 1., 0.2)));
    let right_blue: Rc<Lambertian>   = Rc::new(Lambertian::from_color(Color::from_xyz(0.2, 0.2, 1.)));
    let upper_orange: Rc<Lambertian> = Rc::new(Lambertian::from_color(Color::from_xyz(1., 0.5, 0.)));
    let lower_teal: Rc<Lambertian>   = Rc::new(Lambertian::from_color(Color::from_xyz(0.2, 0.8, 0.8)));

    // Circles
    world.add(Rc::new(Circle::new(Point::from_xyz(-3., 0., 3.), Vec3::from_xyz(0., 0., -2.), Vec3::from_xyz(0., 2., 0.), left_red)));
    world.add(Rc::new(Circle::new(Point::from_xyz(0., 0., 0.), Vec3::from_xyz(2., 0., 0.), Vec3::from_xyz(0., 2., 0.), back_green)));
    world.add(Rc::new(Circle::new(Point::from_xyz(3., 0., 3.),  Vec3::from_xyz(0., 0., 2.), Vec3::from_xyz(0., 2., 0.), right_blue)));
    world.add(Rc::new(Circle::new(Point::from_xyz(0., 3., 3.),  Vec3::from_xyz(2., 0., 0.), Vec3::from_xyz(0., 0., 2.), upper_orange)));
    world.add(Rc::new(Circle::new(Point::from_xyz(0., -3., 3.), Vec3::from_xyz(2., 0., 0.), Vec3::from_xyz(0., 0., -2.), lower_teal)));

    let mut cam: Camera = Camera::default();

    cam.aspect_ratio = 1.;
    cam.image_width = 400;
    cam.samples_per_pixel = 200;
    cam.max_depth = 50;

    cam.vfov_deg = 80.;
    cam.lookfrom = Point::from_xyz(0., 0., 9.);
    cam.lookat = Point::zero();
    cam.view_up = Vec3::from_xyz(0., 1., 0.);

    cam.defocus_angle = 0.;

    cam.render(&world, "circles");
}

fn triangles() {
    let mut world = HittableList::new();

    // Materials
    let left_red: Rc<Lambertian>     = Rc::new(Lambertian::from_color(Color::from_xyz(1., 0.2, 0.2)));
    let back_green: Rc<Lambertian>   = Rc::new(Lambertian::from_color(Color::from_xyz(0.2, 1., 0.2)));
    let right_blue: Rc<Lambertian>   = Rc::new(Lambertian::from_color(Color::from_xyz(0.2, 0.2, 1.)));
    let upper_orange: Rc<Lambertian> = Rc::new(Lambertian::from_color(Color::from_xyz(1., 0.5, 0.)));
    let lower_teal: Rc<Lambertian>   = Rc::new(Lambertian::from_color(Color::from_xyz(0.2, 0.8, 0.8)));

    // Triangles
    world.add(Rc::new(Triangle::new(Point::from_xyz(-3., -2./3., 3. + 2./3.), Vec3::from_xyz(0., 0., -4.), Vec3::from_xyz(0., 4., 0.), left_red.clone())));
    world.add(Rc::new(Triangle::new(Point::from_xyz(-3., 2./3., 3. - 2./3.), -Vec3::from_xyz(0., 0., -4.), -Vec3::from_xyz(0., 4., 0.), back_green.clone())));
    
    world.add(Rc::new(Triangle::new(Point::from_xyz(-2./3., -2./3., 0.), Vec3::from_xyz(4., 0., 0.), Vec3::from_xyz(0., 4., 0.), back_green)));
    world.add(Rc::new(Triangle::new(Point::from_xyz(2./3., 2./3., 0.), -Vec3::from_xyz(4., 0., 0.), -Vec3::from_xyz(0., 4., 0.), right_blue.clone())));
    
    world.add(Rc::new(Triangle::new(Point::from_xyz(3., -2./3., 3. - 2./3.),  Vec3::from_xyz(0., 0., 4.), Vec3::from_xyz(0., 4., 0.), right_blue)));
    world.add(Rc::new(Triangle::new(Point::from_xyz(3., 2./3., 3. + 2./3.),  -Vec3::from_xyz(0., 0., 4.), -Vec3::from_xyz(0., 4., 0.), upper_orange.clone())));
    
    world.add(Rc::new(Triangle::new(Point::from_xyz(-2./3., 3., 3. - 2./3.),  Vec3::from_xyz(4., 0., 0.), Vec3::from_xyz(0., 0., 4.), upper_orange)));
    world.add(Rc::new(Triangle::new(Point::from_xyz(2./3., 3., 3. + 2./3.),  -Vec3::from_xyz(4., 0., 0.), -Vec3::from_xyz(0., 0., 4.), lower_teal.clone())));
    
    world.add(Rc::new(Triangle::new(Point::from_xyz(-2./3., -3., 3. + 2./3.), Vec3::from_xyz(4., 0., 0.), Vec3::from_xyz(0., 0., -4.), lower_teal)));
    world.add(Rc::new(Triangle::new(Point::from_xyz(2./3., -3., 3. - 2./3.), -Vec3::from_xyz(4., 0., 0.), -Vec3::from_xyz(0., 0., -4.), left_red)));

    let mut cam: Camera = Camera::default();

    cam.aspect_ratio = 1.;
    cam.image_width = 400;
    cam.samples_per_pixel = 200;
    cam.max_depth = 50;

    cam.vfov_deg = 80.;
    cam.lookfrom = Point::from_xyz(0., 0., 9.);
    cam.lookat = Point::zero();
    cam.view_up = Vec3::from_xyz(0., 1., 0.);

    cam.defocus_angle = 0.;

    cam.render(&world, "triangles");
}

fn simple_light() {
    let mut world = HittableList::new();

    let perlin_texture: Rc<NoiseTexture> = Rc::new(NoiseTexture::new(4.));
    let perlin_material: Rc<Lambertian> = Rc::new(Lambertian::new(perlin_texture));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., -1000., 0.), 1000.,perlin_material.clone())));
    world.add(Rc::new(Sphere::new_stationary(Point::from_xyz(0., 2., 0.), 2.,perlin_material)));
    
    let diffuse_light: Rc<DiffuseLight> = Rc::new(DiffuseLight::from_color(Color::from_value(4.)));
    world.add(Rc::new(Quad::new(Point::from_xyz(4., 2., -2.), Vec3::from_xyz(1., 0., 0.), Vec3::from_xyz(0., 1., 0.), diffuse_light)));

    let mut cam: Camera = Camera::default();

    cam.aspect_ratio = 16./9.;
    cam.image_width = 400;
    cam.samples_per_pixel = 200;
    cam.max_depth = 50;
    cam.background = Color::zero();

    cam.vfov_deg = 20.;
    cam.lookfrom = Point::from_xyz(26., 3., 6.);
    cam.lookat = Point::from_xyz(0., 2., 0.);
    cam.view_up = Vec3::from_xyz(0., 1., 0.);

    cam.defocus_angle = 0.;

    cam.render(&world, "simple_light");
}

fn cornell_box() {
    let mut world: HittableList = HittableList::new();

    let red: Rc<Lambertian> = Rc::new(Lambertian::from_color(Color::from_xyz(0.65, 0.05, 0.05)));
    let white: Rc<Lambertian> = Rc::new(Lambertian::from_color(Color::from_value(0.73)));
    let green: Rc<Lambertian> = Rc::new(Lambertian::from_color(Color::from_xyz(0.12, 0.45, 0.15)));
    let light: Rc<DiffuseLight> = Rc::new(DiffuseLight::from_color(Color::from_xyz(15., 15., 15.)));
    
    world.add(Rc::new(Quad::new(Point::from_xyz(555., 277.5, 277.5), Vec3::from_xyz(0., 277.5, 0.), Vec3::from_xyz(0., 0., 277.5), green)));
    world.add(Rc::new(Quad::new(Point::from_xyz(0., 277.5, 277.5), Vec3::from_xyz(0., 277.5, 0.), Vec3::from_xyz(0., 0., 277.5), red)));
    world.add(Rc::new(Quad::new(Point::from_xyz(278., 554., 279.5), Vec3::from_xyz(-65., 0., 0.), Vec3::from_xyz(0., 0., -55.), light)));
    world.add(Rc::new(Quad::new(Point::from_xyz(277.5, 0., 277.5), Vec3::from_xyz(277.5, 0., 0.), Vec3::from_xyz(0., 0., 277.5), white.clone())));
    world.add(Rc::new(Quad::new(Point::from_xyz(277.5, 555., 277.5), Vec3::from_xyz(-277.5, 0., 0.), Vec3::from_xyz(0., 0., -277.5), white.clone())));
    world.add(Rc::new(Quad::new(Point::from_xyz(277.5, 277.5, 555.), Vec3::from_xyz(277.5, 0., 0.), Vec3::from_xyz(0., 277.5, 0.), white)));

    let mut cam: Camera = Camera::default();

    cam.aspect_ratio = 1.;
    cam.image_width = 600;
    cam.samples_per_pixel = 200;
    cam.max_depth = 50;
    cam.background = Color::zero();

    cam.vfov_deg = 40.;
    cam.lookfrom = Point::from_xyz(278., 278., -800.);
    cam.lookat = Point::from_xyz(278., 278., 0.);
    cam.view_up = Vec3::from_xyz(0., 1., 0.);

    cam.defocus_angle = 0.;

    cam.render(&world, "cornell_box");
}

fn main() {
    match 9 {
        1 => bouncing_spheres(),
        2 => checkered_spheres(),
        3 => earth(),
        4 => perlin_spheres(),
        5 => quads(),
        6 => circles(),
        7 => triangles(),
        8 => simple_light(),
        9 => cornell_box(),
        _ => panic!("Choose a valid function")
    }
}