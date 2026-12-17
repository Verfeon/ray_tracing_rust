use crate::math::{Point, Vec3, Vec3Like, random_i32};

pub(crate) struct Perlin {
    randvec: [Vec3; Self::POINT_COINT],
    perm_x: [i32; Self::POINT_COINT],
    perm_y: [i32; Self::POINT_COINT],
    perm_z: [i32; Self::POINT_COINT]
}

impl Perlin {
    const POINT_COINT: usize = 256;

    pub(crate) fn new() -> Perlin {
        let mut randvec: [Vec3; Self::POINT_COINT] = [Vec3::zero(); Self::POINT_COINT];
        for i in 0..Self::POINT_COINT {
            randvec[i] = Vec3::random_range(-1., 1.);
        }

        Perlin { randvec, perm_x: Self::perlin_generate_perm(), perm_y: Self::perlin_generate_perm(), perm_z: Self::perlin_generate_perm() }
    }

    pub(crate) fn noise(&self, p: &Point) -> f64 {
        let u: f64 = p.x() - p.x().floor();
        let v: f64 = p.y() - p.y().floor();
        let w: f64 = p.z() - p.z().floor();

        let i: i32 = p.x().floor() as i32;
        let j: i32 = p.y().floor() as i32;
        let k: i32 = p.z().floor() as i32;

        let mut c: [[[Vec3; 2]; 2]; 2] = [[[Vec3::zero(); 2]; 2]; 2];

        for di in 0..2 {
            for dj in 0..2 {
                for dk in 0..2 {
                    c[di][dj][dk] = self.randvec[
                        (self.perm_x[((i+di as i32) & 255) as usize] ^
                        self.perm_y[((j+dj as i32) & 255) as usize] ^
                        self.perm_z[((k+dk as i32) & 255) as usize]) as usize
                    ]
                }
            }
        }

        Self::perlin_interpolation(c, u, v, w)
    }

    pub(crate) fn turbulence(&self, p: &Point, depth: i32) -> f64 {
        let mut accum: f64 = 0.;
        let mut temp_p: Point = p.clone();
        let mut weight: f64 = 1.;

        for _i in 0..depth {
            accum += weight * self.noise(&temp_p);
            weight *= 0.5;
            temp_p *= 2.;
        }

        accum.abs()
    }

    fn perlin_interpolation(c: [[[Vec3; 2]; 2]; 2], u: f64, v: f64, w: f64) -> f64 {
        let uu: f64 = u*u*(3.-2.*u);
        let vv: f64 = v*v*(3.-2.*v);
        let ww: f64 = w*w*(3.-2.*w);
        let mut accum: f64 = 0.;

        for i in 0..2 {
            for j in 0..2 {
                for k in 0..2 {
                    let i_f64: f64 = i as f64;
                    let j_f64: f64 = j as f64;
                    let k_f64: f64 = k as f64;
                    let weight_v: Vec3 = Vec3::from_xyz(u-i_f64, v-j_f64, w-k_f64);
                    accum += (i_f64*uu + (1.-i_f64) * (1.-uu)) * 
                             (j_f64*vv + (1.-j_f64) * (1.-vv)) * 
                             (k_f64*ww + (1.-k_f64) * (1.-ww)) * 
                             c[i][j][k].dot(&weight_v);
                }
            }
        }

        accum
    }

    fn perlin_generate_perm() -> [i32; Self::POINT_COINT] {
        let mut p: [i32; Self::POINT_COINT] = [0; Self::POINT_COINT];
        for i in 0..Self::POINT_COINT {
            p[i] = i as i32;
        }

        Self::permute(&mut p, Self::POINT_COINT);
        p
    }

    fn permute(p: &mut [i32], n: usize) {
        for i in (1..n).rev() {
            let target: usize = random_i32(0, i as i32) as usize;
            p.swap(i, target)
        }
    }
}