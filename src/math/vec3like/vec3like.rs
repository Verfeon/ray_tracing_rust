use crate::math::{random, random_range};

pub(crate) trait Vec3Like : Sized + Copy {
    fn x(&self) -> f64;
    fn y(&self) -> f64;
    fn z(&self) -> f64;

    fn from_xyz(x: f64, y: f64, z: f64) -> Self;

    fn from_value(x: f64) -> Self {
        Self::from_xyz(x, x, x)
    }

    fn to<T: Vec3Like>(&self) -> T {
        T::from_xyz(self.x(), self.y(), self.z())
    }

    fn zero() -> Self {
        Self::from_xyz(0.0, 0.0, 0.0)
    }

    fn axis(&self, n: i32) -> f64 {
        if n == 1 {
            self.y()
        } else if n == 2 {
            self.z()
        } else {
            self.x()
        }
    }

    fn dot(&self, other: &Self) -> f64 {
        self.x() * other.x() + self.y() * other.y() + self.z() * other.z()
    }

    fn cross(&self, other: &Self) -> Self {
        Self::from_xyz(
            self.y() * other.z() - self.z() * other.y(),
            self.z() * other.x() - self.x() * other.z(),
            self.x() * other.y() - self.y() * other.x()
        )
    }

    fn length_squared(&self) -> f64 {
        self.dot(self)
    }

    fn length(&self) -> f64 {
        self.length_squared().sqrt()
    }

    fn normalize(&self) -> Self {
        let len: f64 = self.length();
        Self::from_xyz(
            self.x()/len,
            self.y()/len,
            self.z()/len
        )
    }

    fn random() -> Self {
        Self::from_xyz(random(), random(), random())
    }

    fn random_range(min: f64, max: f64) -> Self {
        Self::from_xyz(random_range(min, max), random_range(min, max), random_range(min, max))
    }
}
