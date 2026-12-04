macro_rules! impl_ops_vec3like {
    ($trait:ident, $fn:ident, $lhs:ty, $rhs:ty => $out:ty) => {
        impl std::ops::$trait<$rhs> for $lhs {
            type Output = $out;

            fn $fn(self, other: $rhs) -> $out {
                $crate::math::vec3like::ops::$fn(&self, &other)
            }
        }

        impl std::ops::$trait<&$rhs> for $lhs {
            type Output = $out;

            fn $fn(self, other: &$rhs) -> $out {
                $crate::math::vec3like::ops::$fn(&self, other)
            }
        }

        impl std::ops::$trait<$rhs> for &$lhs {
            type Output = $out;

            fn $fn(self, other: $rhs) -> $out {
                $crate::math::vec3like::ops::$fn(self, &other)
            }
        }

        impl std::ops::$trait<&$rhs> for &$lhs {
            type Output = $out;

            fn $fn(self, other: &$rhs) -> $out {
                $crate::math::vec3like::ops::$fn(self, other)
            }
        }
    }
}
pub(crate) use impl_ops_vec3like;

macro_rules! impl_add_vec3like {
    ($lhs:ty, $rhs:ty => $out:ty) => {
        impl_ops_vec3like!(Add, add, $lhs, $rhs => $out);
    }
}
pub(crate) use impl_add_vec3like;

macro_rules! impl_add_assign_vec3like {
    ($lhs:ty, $rhs:ty) => {
        impl std::ops::AddAssign<$rhs> for $lhs {
            fn add_assign(&mut self, other: $rhs) {
                *self = $crate::math::vec3like::ops::add(self, &other);
            }
        }
    };
}
pub(crate) use impl_add_assign_vec3like;

macro_rules! impl_sub_vec3like {
    ($lhs:ty, $rhs:ty => $out:ty) => {
        impl_ops_vec3like!(Sub, sub, $lhs, $rhs => $out);
    }
}
pub(crate) use impl_sub_vec3like;

macro_rules! impl_sub_assign_vec3like {
    ($lhs:ty, $rhs:ty) => {
        impl std::ops::SubAssign<$rhs> for $lhs {
            fn sub_assign(&mut self, other: $rhs) {
                *self = $crate::math::vec3like::ops::sub(self, &other);
            }
        }
    };
}
pub(crate) use impl_sub_assign_vec3like;


macro_rules! impl_neg_vec3like {
    ($lhs:ty) => {
        impl std::ops::Neg for $lhs {
            type Output = $lhs;

            fn neg(self) -> $lhs {
                $crate::math::vec3like::ops::neg(&self)
            }
        }

        impl std::ops::Neg for &$lhs {
            type Output = $lhs;

            fn neg(self) -> $lhs {
                $crate::math::vec3like::ops::neg(self)
            }
        }
    };
}
pub(crate) use impl_neg_vec3like;

macro_rules! impl_mul_vec3like {
    ($lhs:ty, $rhs:ty => $out:ty) => {
        impl_ops_vec3like!(Mul, mul, $lhs, $rhs => $out);
    }
}
pub(crate) use impl_mul_vec3like;

macro_rules! impl_mul_assign_vec3like {
    ($lhs:ty, $rhs:ty) => {
        impl std::ops::MulAssign<$rhs> for $lhs {
            fn mul_assign(&mut self, other: $rhs) {
                *self = $crate::math::vec3like::ops::mul(self, &other);
            }
        }
    };
}
pub(crate) use impl_mul_assign_vec3like;

macro_rules! impl_scalar_mul_vec3like {
    ($lhs:ty) => {
        impl std::ops::Mul<f64> for $lhs {
            type Output = $lhs;

            fn mul(self, other: f64) -> $lhs {
                $crate::math::vec3like::ops::scalar_mul(&other, &self)
            }
        }

        impl std::ops::Mul<f64> for &$lhs {
            type Output = $lhs;

            fn mul(self, other: f64) -> $lhs {
                $crate::math::vec3like::ops::scalar_mul(&other, self)
            }
        }

        impl std::ops::Mul<$lhs> for f64 {
            type Output = $lhs;

            fn mul(self, other: $lhs) -> $lhs {
                $crate::math::vec3like::ops::scalar_mul(&self, &other)
            }
        }

        impl std::ops::Mul<&$lhs> for f64 {
            type Output = $lhs;

            fn mul(self, other: &$lhs) -> $lhs {
                $crate::math::vec3like::ops::scalar_mul(&self, other)
            }
        }
    }
}
pub(crate) use impl_scalar_mul_vec3like;

macro_rules! impl_scalar_mul_assign_vec3like {
    ($lhs:ty) => {
        impl std::ops::MulAssign<f64> for $lhs {
            fn mul_assign(&mut self, other: f64) {
                *self = $crate::math::vec3like::ops::scalar_mul(&other, self);
            }
        }
    };
}
pub(crate) use impl_scalar_mul_assign_vec3like;

macro_rules! impl_scalar_div_vec3like {
    ($lhs:ty) => {
        impl std::ops::Div<f64> for $lhs {
            type Output = $lhs;

            fn div(self, other: f64) -> $lhs {
                $crate::math::vec3like::ops::scalar_div(&other, &self)
            }
        }

        impl std::ops::Div<f64> for &$lhs {
            type Output = $lhs;

            fn div(self, other: f64) -> $lhs {
                $crate::math::vec3like::ops::scalar_div(&other, self)
            }
        }
    }
}
pub(crate) use impl_scalar_div_vec3like;

macro_rules! impl_scalar_div_assign_vec3like {
    ($lhs:ty) => {
        impl std::ops::DivAssign<f64> for $lhs {
            fn div_assign(&mut self, other: f64) {
                *self = $crate::math::vec3like::ops::scalar_div(&other, self);
            }
        }
    };
}
pub(crate) use impl_scalar_div_assign_vec3like;

macro_rules! impl_display_vec3like {
    ($lhs:ty) => {
        impl std::fmt::Display for $lhs {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                $crate::math::vec3like::ops::display(self, f)
            }
        }
    }
}
pub(crate) use impl_display_vec3like;