use std::rc::Rc;

use crate::{math::Point, rendering::{Color, materials::Material, textures::{SolidColorTexture, Texture}}};

pub(crate) struct DiffuseLight {
    tex: Rc< dyn Texture>
}

impl Material for DiffuseLight {
    fn emitted(&self, u: f64, v: f64, p: &Point) -> Color {
        self.tex.value(u, v, p)
    }
}

impl DiffuseLight {
    pub(crate) fn new<T: Texture + 'static>(tex : Rc<T>) -> DiffuseLight {
        DiffuseLight { tex }
    }

    pub(crate) fn from_color(emit: Color) -> DiffuseLight {
        DiffuseLight { tex: Rc::new(SolidColorTexture::new(emit)) }
    }
}