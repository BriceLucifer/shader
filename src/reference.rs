//! The original shader, kept verbatim as the correctness and speed baseline.
use crate::vec3::Vec3;

#[allow(dead_code)]
fn atan2(y: f32, x: f32) -> f32 {
    y.atan2(x)
}

fn length_xy(v: Vec3) -> f32 {
    (v.x * v.x + v.y * v.y).sqrt()
}

pub fn whirl_shader(fc: Vec3, r: Vec3, t: f32) -> Vec3 {
    let mut o = Vec3::new(0.0, 0.0, 0.0);
    let mut z = 0.0f32;
    let mut d = 0.0f32;

    let mut p;
    let mut v;

    let mut i = 0.0f32;
    while {
        i += 1.0;
        i < 180.0
    } {
        // p = z * normalize(FC.rgb*2 - r.xyy)
        p = (fc * 2.0 - Vec3::new(r.x, r.y, r.y)).normalize() * z;

        // time
        p.z -= t;

        // swirl rotation on XY
        let a = (p.z * 0.1).cos();
        let b = (p.z * 0.1 + 11.0).cos();
        let c = (p.z * 0.1 + 33.0).cos();

        let x = p.x * a - p.y * b;
        let y = p.x * c + p.y * a;
        p.x = x;
        p.y = y;

        // v = max(cos(p + sin(p.yzx/.3)), v.zxy*.1)
        v = (p + (p.yzx() / 0.3).sin()).cos();
        v = v.max(v.zxy() * 0.1);

        // distance step
        d = v.length() / 6.0;
        z += d;

        // accumulate
        let add = Vec3::new((p.z + 0.0).cos(), (p.z + 1.0).cos(), (p.z + 2.0).cos())
            + Vec3::new(1.0, 1.0, 1.0);

        o = o + add / (d + 1e-3);
    }

    // tone mapping
    Vec3::new(
        (o.x / 5000.0).tanh(),
        (o.y / 5000.0).tanh(),
        (o.z / 5000.0).tanh(),
    )
}
