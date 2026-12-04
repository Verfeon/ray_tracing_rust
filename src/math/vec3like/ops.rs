use crate::math::vec3like::vec3like::Vec3Like;

pub(crate) fn add<A: Vec3Like, B: Vec3Like, O: Vec3Like>(a: &A, b: &B) -> O {
    O::from_xyz(
        a.x() + b.x(),
        a.y() + b.y(),
        a.z() + b.z()
    )
}

pub(crate) fn sub<A: Vec3Like, B: Vec3Like, O: Vec3Like>(a: &A, b: &B) -> O {
    O::from_xyz(
        a.x() - b.x(),
        a.y() - b.y(),
        a.z() - b.z()
    )
}

pub(crate) fn neg<A: Vec3Like>(a: &A) -> A {
    A::from_xyz(
        -a.x(),
        -a.y(),
        -a.z()
    )
}

pub(crate) fn mul<A: Vec3Like, B: Vec3Like, O: Vec3Like>(a: &A, b: &B) -> O {
    O::from_xyz(
        a.x() * b.x(),
        a.y() * b.y(),
        a.z() * b.z()
    )
}

pub(crate) fn scalar_mul<B: Vec3Like>(a: &f64, b: &B) -> B {
    B::from_xyz(
        a * b.x(),
        a * b.y(),
        a * b.z()
    )
}

pub(crate) fn scalar_div<B: Vec3Like>(a: &f64, b: &B) -> B {
    B::from_xyz(
        b.x() / a,
        b.y() / a,
        b.z() / a
    )
}

pub(crate) fn display<T: Vec3Like>(vec: &T, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    write!(f, "({0}, {1}, {2})", vec.x(), vec.y(), vec.z())
}
