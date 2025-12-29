// use std::fs::File;
// use std::io::{BufWriter, Write};

// fn main() -> std::io::Result<()> {
//     let mut names: Vec<String> = Vec::new();
//     for i in 0..60 {
//         let w = 16 * 60;
//         let h = 9 * 60;

//         let name = format!("output_{}.ppm", i);
//         let file = File::create(&name)?;
//         names.push(name);
//         let mut f = BufWriter::new(file);

//         // PPM header
//         writeln!(f, "P6")?;
//         writeln!(f, "{} {}", w, h)?;
//         writeln!(f, "255")?;

//         // Pixel data: red
//         for y in 0..h {
//             for x in 0..w {
//                 if ((x + i) / 60 + (y + i) / 60) % 2 == 0 {
//                     f.write_all(&[0xFF, 0x00, 0x00])?;
//                 } else {
//                     f.write_all(&[0x00, 0x00, 0x00])?;
//                 }
//             }
//         }
//     }
//     Ok(())
// }

use shader::vec3::Vec3;
fn atan2(y: f32, x: f32) -> f32 {
    y.atan2(x)
}

fn length_xy(v: Vec3) -> f32 {
    (v.x * v.x + v.y * v.y).sqrt()
}

fn whirl_shader(fc: Vec3, r: Vec3, t: f32) -> Vec3 {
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

use std::fs::File;
use std::io::{BufWriter, Write};

fn write_ppm(path: &str, w: usize, h: usize, data: &[u8]) {
    let file = File::create(path).unwrap();
    let mut f = BufWriter::new(file);

    writeln!(f, "P6").unwrap();
    writeln!(f, "{} {}", w, h).unwrap();
    writeln!(f, "255").unwrap();
    f.write_all(data).unwrap();
}

fn to_u8(x: f32) -> u8 {
    let x = x.clamp(0.0, 1.0).powf(1.0 / 2.0); // gamma
    (x * 255.0) as u8
}

use rayon::prelude::*;

fn render_frame(w: usize, h: usize, t: f32) -> Vec<u8> {
    let mut buf = vec![0u8; w * h * 3];

    let aspect = w as f32 / h as f32;
    let r = Vec3::new(0.5, 0.5, 0.0);

    buf.par_chunks_mut(3).enumerate().for_each(|(idx, pix)| {
        let x = idx % w;
        let y = idx / w;

        // 中心化坐标（和你原来完全一致）
        let fx = (x as f32 / w as f32) * 2.0 - 1.0;
        let fy = (y as f32 / h as f32) * 2.0 - 1.0;
        let fc = Vec3::new(fx * aspect, fy, 1.0);

        let col = whirl_shader(fc, r, t);

        pix[0] = to_u8(col.x);
        pix[1] = to_u8(col.y);
        pix[2] = to_u8(col.z);
    });

    buf
}

fn main() {
    let w = 1280;
    let h = 720;
    let frames = 180;

    std::fs::create_dir_all("frames").unwrap();

    for i in 0..frames {
        let t = i as f32 * 0.05; // 时间推进
        let img = render_frame(w, h, t);

        let name = format!("frames/frame_{:03}.ppm", i);
        write_ppm(&name, w, h, &img);

        println!("wrote {}", name);
    }
}
