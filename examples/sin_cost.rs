//! Why the algebraic rewrite didn't help: is libm sinf/cosf cost dependent on |x|?
//! 1) ns per call for arguments in [-R, R]; 2) where this shader's sin arguments actually fall.
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let n = 20_000_000;
    for r in [1.0f32, 10.0, 100.0, 1_000.0, 10_000.0, 100_000.0] {
        let xs: Vec<f32> = (0..4096).map(|i| ((i as f32 * 0.618_034).fract() * 2.0 - 1.0) * r).collect();
        for (name, f) in [("sinf", f32::sin as fn(f32) -> f32), ("cosf", f32::cos)] {
            let t = Instant::now();
            let mut acc = 0.0f32;
            for i in 0..n {
                acc += f(black_box(xs[i & 4095]));
            }
            black_box(acc);
            print!("{name} |x|<{r:<7} {:5.2} ns   ", t.elapsed().as_secs_f64() * 1e9 / n as f64);
        }
        println!();
    }

    // Argument magnitudes of sin(p.yzx / .3) in the shader, over a 1280x720 frame at t = 1.
    let (w, h, t) = (1280usize, 720usize, 1.0f32);
    let mut hist = [0u64; 6]; // <1, <10, <100, <1e3, <1e4, >=1e4
    for y in (0..h).step_by(4) {
        for x in (0..w).step_by(4) {
            let fx = ((x as f32 / w as f32) * 2.0 - 1.0) * (w as f32 / h as f32);
            let fy = (y as f32 / h as f32) * 2.0 - 1.0;
            let (dx, dy, dz) = (fx * 2.0 - 0.5, fy * 2.0 - 0.5, 2.0 - 0.5f32);
            let l = (dx * dx + dy * dy + dz * dz).sqrt();
            let (dx, dy, dz) = (dx / l, dy / l, dz / l);
            let mut z = 0.0f32;
            for _ in 1..180 {
                let (px, py, pz) = (dx * z, dy * z, dz * z - t);
                let q = pz * 0.1;
                let (a, b, c) = (q.cos(), (q + 11.0).cos(), (q + 33.0).cos());
                let (px, py) = (px * a - py * b, px * c + py * a);
                for arg in [py / 0.3, pz / 0.3, px / 0.3] {
                    let m = arg.abs();
                    let k = if m < 1.0 { 0 } else { (m.log10().floor() as usize + 1).min(5) };
                    hist[k] += 1;
                }
                let vx = (px + (py / 0.3).sin()).cos();
                let vy = (py + (pz / 0.3).sin()).cos();
                let vz = (pz + (px / 0.3).sin()).cos();
                let (vx, vy, vz) = (vx.max(vz * 0.1), vy.max(vx * 0.1), vz.max(vy * 0.1));
                z += (vx * vx + vy * vy + vz * vz).sqrt() / 6.0;
            }
        }
    }
    let total: u64 = hist.iter().sum();
    let labels = ["<1", "1-10", "10-100", "100-1e3", "1e3-1e4", ">=1e4"];
    for (l, c) in labels.iter().zip(hist) {
        println!("sin arg |x| {l:>8}: {:5.1}%", c as f64 / total as f64 * 100.0);
    }
}
