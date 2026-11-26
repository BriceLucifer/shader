use crate::vec3::Vec3;
use rayon::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// Original shader, one rayon task per pixel (as in the first version).
    Reference,
    /// Original shader, one rayon task per row.
    ReferenceRows,
    /// Algebraic rewrite, scalar.
    Scalar,
    /// Algebraic rewrite, scalar, 4 pixels interleaved in one loop.
    ScalarX4,
    /// Algebraic rewrite, std::simd with vector sin/cos, N lanes.
    Simd4,
    Simd,
    Simd16,
}

impl Variant {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "reference" => Self::Reference,
            "reference-rows" => Self::ReferenceRows,
            "scalar" => Self::Scalar,
            "scalar-x4" => Self::ScalarX4,
            "simd4" => Self::Simd4,
            "simd" | "simd8" => Self::Simd,
            "simd16" => Self::Simd16,
            _ => return None,
        })
    }
}

pub fn to_u8(x: f32) -> u8 {
    let x = x.clamp(0.0, 1.0).powf(1.0 / 2.0); // gamma
    (x * 255.0) as u8
}

#[inline(always)]
fn frag(x: usize, y: usize, w: usize, h: usize) -> (f32, f32) {
    let aspect = w as f32 / h as f32;
    let fx = (x as f32 / w as f32) * 2.0 - 1.0;
    let fy = (y as f32 / h as f32) * 2.0 - 1.0;
    (fx * aspect, fy)
}

pub fn render_frame(variant: Variant, w: usize, h: usize, t: f32) -> Vec<u8> {
    let mut buf = vec![0u8; w * h * 3];
    let r = Vec3::new(0.5, 0.5, 0.0);

    match variant {
        Variant::Reference => {
            buf.par_chunks_mut(3).enumerate().for_each(|(idx, pix)| {
                let (fx, fy) = frag(idx % w, idx / w, w, h);
                let col = crate::reference::whirl_shader(Vec3::new(fx, fy, 1.0), r, t);
                pix.copy_from_slice(&[to_u8(col.x), to_u8(col.y), to_u8(col.z)]);
            });
        }
        Variant::ReferenceRows | Variant::Scalar => {
            let shade = if variant == Variant::Scalar {
                crate::scalar::whirl_shader
            } else {
                crate::reference::whirl_shader
            };
            buf.par_chunks_mut(w * 3).enumerate().for_each(|(y, row)| {
                for (x, pix) in row.chunks_mut(3).enumerate() {
                    let (fx, fy) = frag(x, y, w, h);
                    let col = shade(Vec3::new(fx, fy, 1.0), r, t);
                    pix.copy_from_slice(&[to_u8(col.x), to_u8(col.y), to_u8(col.z)]);
                }
            });
        }
        Variant::ScalarX4 => {
            buf.par_chunks_mut(w * 3).enumerate().for_each(|(y, row)| {
                for x0 in (0..w).step_by(4) {
                    let fc = std::array::from_fn(|l| {
                        let (fx, fy) = frag((x0 + l).min(w - 1), y, w, h);
                        Vec3::new(fx, fy, 1.0)
                    });
                    let cols = crate::scalar::whirl_shader_x4(fc, r, t);
                    for l in 0..4.min(w - x0) {
                        let c = cols[l];
                        row[(x0 + l) * 3..(x0 + l) * 3 + 3].copy_from_slice(&[to_u8(c.x), to_u8(c.y), to_u8(c.z)]);
                    }
                }
            });
        }
        Variant::Simd4 => render_simd::<4>(&mut buf, w, h, r, t),
        Variant::Simd => render_simd::<8>(&mut buf, w, h, r, t),
        Variant::Simd16 => render_simd::<16>(&mut buf, w, h, r, t),
    }
    buf
}

fn render_simd<const N: usize>(buf: &mut [u8], w: usize, h: usize, r: Vec3, t: f32) {
    use std::simd::Simd;
    buf.par_chunks_mut(w * 3).enumerate().for_each(|(y, row)| {
        for x0 in (0..w).step_by(N) {
            let n = N.min(w - x0);
            let (mut fx, mut fy) = ([0.0f32; N], [0.0f32; N]);
            for l in 0..N {
                // lanes past the right edge repeat the last pixel and are discarded
                (fx[l], fy[l]) = frag((x0 + l).min(w - 1), y, w, h);
            }
            let [ox, oy, oz] =
                crate::simd::whirl_shader::<N>(Simd::from_array(fx), Simd::from_array(fy), (r.x, r.y), t);
            let (ox, oy, oz) = (ox.to_array(), oy.to_array(), oz.to_array());
            for l in 0..n {
                let p = &mut row[(x0 + l) * 3..(x0 + l) * 3 + 3];
                p.copy_from_slice(&[to_u8(ox[l].tanh()), to_u8(oy[l].tanh()), to_u8(oz[l].tanh())]);
            }
        }
    });
}
