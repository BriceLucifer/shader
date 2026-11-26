//! N pixels per call with `std::simd` (N = 8 is two 128-bit NEON registers on Apple silicon).
//!
//! `f32::sin/cos` are scalar libm calls, so a vector version needs its own
//! sin/cos: Cody–Waite range reduction to [-pi/4, pi/4] by multiples of pi/2, then
//! the Cephes minimax polynomials, choosing sin/cos and the sign by quadrant.
//! Max error ~1e-7 relative for |x| < 1e4, which covers this shader's arguments.
use std::simd::prelude::*;
use std::simd::StdFloat;

#[inline(always)]
fn splat<const N: usize>(x: f32) -> Simd<f32, N> {
    Simd::splat(x)
}

/// (sin x, cos x) for N lanes at once.
#[inline(always)]
pub fn sin_cos<const N: usize>(x: Simd<f32, N>) -> (Simd<f32, N>, Simd<f32, N>) {
    type I<const N: usize> = Simd<i32, N>;
    // j = nearest integer to x / (pi/2); r = x - j*(pi/2) in three parts (exact first two).
    let j = (x * splat(std::f32::consts::FRAC_2_PI)).round();
    let r = x - j * splat(1.570_312_5) - j * splat(4.837_513e-4) - j * splat(7.549_79e-8);
    let r2 = r * r;

    let s = r + r * r2 * (splat(-1.666_665_5e-1) + r2 * (splat(8.332_161e-3) + r2 * splat(-1.951_529_6e-4)));
    let c = splat(1.0) - splat(0.5) * r2
        + r2 * r2 * (splat(4.166_664_6e-2) + r2 * (splat(-1.388_731_6e-3) + r2 * splat(2.443_315_7e-5)));

    // Quadrant q = j mod 4: sin = [s, c, -s, -c][q], cos = [c, -s, -c, s][q].
    let q: I<N> = j.cast::<i32>();
    let swap = (q & I::<N>::splat(1)).simd_ne(I::<N>::splat(0));
    let sin_neg = (q & I::<N>::splat(2)).simd_ne(I::<N>::splat(0));
    let cos_neg = ((q + I::<N>::splat(1)) & I::<N>::splat(2)).simd_ne(I::<N>::splat(0));
    let (sv, cv) = (swap.select(c, s), swap.select(s, c));
    (sin_neg.select(-sv, sv), cos_neg.select(-cv, cv))
}

#[inline(always)]
fn sin<const N: usize>(x: Simd<f32, N>) -> Simd<f32, N> {
    sin_cos(x).0
}

#[inline(always)]
fn cos<const N: usize>(x: Simd<f32, N>) -> Simd<f32, N> {
    sin_cos(x).1
}

/// Shade N fragments; `fx`, `fy` are the per-lane fragment coordinates (fc.z = 1).
pub fn whirl_shader<const N: usize>(fx: Simd<f32, N>, fy: Simd<f32, N>, r: (f32, f32), t: f32) -> [Simd<f32, N>; 3] {
    let (c11, s11) = (11.0f32.cos(), 11.0f32.sin());
    let (c33, s33) = (33.0f32.cos(), 33.0f32.sin());
    let (c1, s1) = (1.0f32.cos(), 1.0f32.sin());
    let (c2, s2) = (2.0f32.cos(), 2.0f32.sin());

    // dir = normalize(fc*2 - r.xyy), hoisted out of the loop
    let (dx, dy, dz) = (fx * splat(2.0) - splat(r.0), fy * splat(2.0) - splat(r.1), splat(2.0 - r.1));
    let inv_len = splat(1.0) / (dx * dx + dy * dy + dz * dz).sqrt().simd_max(splat(1e-6));
    let (dx, dy, dz) = (dx * inv_len, dy * inv_len, dz * inv_len);

    let (mut ox, mut oy, mut oz) = (splat(0.0), splat(0.0), splat(0.0));
    let mut z = splat(0.0);
    let inv03 = splat(1.0 / 0.3);

    for _ in 1..180 {
        let (px, py, pz) = (dx * z, dy * z, dz * z - splat(t));

        let (sq, cq) = sin_cos(pz * splat(0.1));
        let a = cq;
        let b = cq * splat(c11) - sq * splat(s11);
        let c = cq * splat(c33) - sq * splat(s33);
        let (px, py) = (px * a - py * b, px * c + py * a);

        let vx = cos(px + sin(py * inv03));
        let vy = cos(py + sin(pz * inv03));
        let vz = cos(pz + sin(px * inv03));
        let (vx, vy, vz) = (
            vx.simd_max(vz * splat(0.1)),
            vy.simd_max(vx * splat(0.1)),
            vz.simd_max(vy * splat(0.1)),
        );

        let d = (vx * vx + vy * vy + vz * vz).sqrt() * splat(1.0 / 6.0);
        z += d;

        let (sz, cz) = sin_cos(pz);
        let inv = splat(1.0) / (d + splat(1e-3));
        ox += (cz + splat(1.0)) * inv;
        oy += (cz * splat(c1) - sz * splat(s1) + splat(1.0)) * inv;
        oz += (cz * splat(c2) - sz * splat(s2) + splat(1.0)) * inv;
    }

    let k = splat(1.0 / 5000.0);
    [ox * k, oy * k, oz * k] // tanh is applied per lane by the caller
}
