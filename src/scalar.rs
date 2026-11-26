//! Same shader, same math, fewer transcendentals per iteration (12 -> 8 calls).
//!
//! 1. The ray direction `normalize(fc*2 - r.xyy)` does not change inside the loop: hoist it.
//! 2. `cos(q)`, `cos(q+11)`, `cos(q+33)` share one angle: compute `sin q, cos q` once and use
//!    cos(q+k) = cos q cos k - sin q sin k with precomputed constants.
//! 3. Same for the colour term `cos(p.z + {0,1,2})`.
//! The remaining 3 sin + 3 cos in `cos(p + sin(p.yzx / 0.3))` act on independent values.
use crate::vec3::Vec3;

pub fn whirl_shader(fc: Vec3, r: Vec3, t: f32) -> Vec3 {
    let (c11, s11) = (11.0f32.cos(), 11.0f32.sin());
    let (c33, s33) = (33.0f32.cos(), 33.0f32.sin());
    let (c1, s1) = (1.0f32.cos(), 1.0f32.sin());
    let (c2, s2) = (2.0f32.cos(), 2.0f32.sin());

    let dir = (fc * 2.0 - Vec3::new(r.x, r.y, r.y)).normalize();
    let (mut ox, mut oy, mut oz) = (0.0f32, 0.0f32, 0.0f32);
    let mut z = 0.0f32;

    for _ in 1..180 {
        let (mut px, mut py, pz) = (dir.x * z, dir.y * z, dir.z * z - t);

        let (sq, cq) = (pz * 0.1).sin_cos();
        let a = cq;
        let b = cq * c11 - sq * s11;
        let c = cq * c33 - sq * s33;
        let x = px * a - py * b;
        let y = px * c + py * a;
        px = x;
        py = y;

        // v = max(cos(p + sin(p.yzx / .3)), v.zxy * .1)
        let vx = (px + (py / 0.3).sin()).cos();
        let vy = (py + (pz / 0.3).sin()).cos();
        let vz = (pz + (px / 0.3).sin()).cos();
        let (vx, vy, vz) = (vx.max(vz * 0.1), vy.max(vx * 0.1), vz.max(vy * 0.1));

        let d = (vx * vx + vy * vy + vz * vz).sqrt() / 6.0;
        z += d;

        let (sz, cz) = pz.sin_cos();
        let inv = 1.0 / (d + 1e-3);
        ox += (cz + 1.0) * inv;
        oy += (cz * c1 - sz * s1 + 1.0) * inv;
        oz += (cz * c2 - sz * s2 + 1.0) * inv;
    }

    Vec3::new((ox / 5000.0).tanh(), (oy / 5000.0).tanh(), (oz / 5000.0).tanh())
}

/// Same scalar math, 4 independent pixels advanced together in one loop.
/// The libm call count is unchanged; this only gives the out-of-order core 4
/// independent dependency chains to overlap (see the blog post for why it matters).
pub fn whirl_shader_x4(fc: [Vec3; 4], r: Vec3, t: f32) -> [Vec3; 4] {
    let (c11, s11) = (11.0f32.cos(), 11.0f32.sin());
    let (c33, s33) = (33.0f32.cos(), 33.0f32.sin());
    let (c1, s1) = (1.0f32.cos(), 1.0f32.sin());
    let (c2, s2) = (2.0f32.cos(), 2.0f32.sin());

    let dir = fc.map(|f| (f * 2.0 - Vec3::new(r.x, r.y, r.y)).normalize());
    let mut o = [[0.0f32; 3]; 4];
    let mut z = [0.0f32; 4];

    for _ in 1..180 {
        for l in 0..4 {
            let (mut px, mut py, pz) = (dir[l].x * z[l], dir[l].y * z[l], dir[l].z * z[l] - t);
            let (sq, cq) = (pz * 0.1).sin_cos();
            let (a, b, c) = (cq, cq * c11 - sq * s11, cq * c33 - sq * s33);
            let x = px * a - py * b;
            let y = px * c + py * a;
            px = x;
            py = y;
            let vx = (px + (py / 0.3).sin()).cos();
            let vy = (py + (pz / 0.3).sin()).cos();
            let vz = (pz + (px / 0.3).sin()).cos();
            let (vx, vy, vz) = (vx.max(vz * 0.1), vy.max(vx * 0.1), vz.max(vy * 0.1));
            let d = (vx * vx + vy * vy + vz * vz).sqrt() / 6.0;
            z[l] += d;
            let (sz, cz) = pz.sin_cos();
            let inv = 1.0 / (d + 1e-3);
            o[l][0] += (cz + 1.0) * inv;
            o[l][1] += (cz * c1 - sz * s1 + 1.0) * inv;
            o[l][2] += (cz * c2 - sz * s2 + 1.0) * inv;
        }
    }
    o.map(|c| Vec3::new((c[0] / 5000.0).tanh(), (c[1] / 5000.0).tanh(), (c[2] / 5000.0).tanh()))
}
