pub(crate) mod material;
pub(crate) mod lambertian;
pub(crate) mod metal;
pub(crate) mod dielectric;
pub(crate) mod diffuse_light;

pub(crate) use material::Material;
pub(crate) use lambertian::Lambertian;
pub(crate) use metal::Metal;
pub(crate) use dielectric::Dielectric;
pub(crate) use diffuse_light::*;