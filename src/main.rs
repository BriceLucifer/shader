use shader::render::{Variant, render_frame};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::time::Instant;

fn write_ppm(path: &str, w: usize, h: usize, data: &[u8]) {
    let file = File::create(path).unwrap();
    let mut f = BufWriter::new(file);
    writeln!(f, "P6").unwrap();
    writeln!(f, "{} {}", w, h).unwrap();
    writeln!(f, "255").unwrap();
    f.write_all(data).unwrap();
}

const W: usize = 1280;
const H: usize = 720;

/// `cargo run --release`                          render 180 frames to frames/ (fastest variant)
/// `cargo run --release -- bench <variant> [n]`   time n frames (no I/O) and diff against reference
///     variants: reference | reference-rows | scalar | scalar-x4 | simd4 | simd | simd16
///     RAYON_NUM_THREADS=1 for single-core numbers
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("bench") {
        let variant = Variant::parse(args.get(2).map(String::as_str).unwrap_or("simd16")).expect("unknown variant");
        let n: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(10);
        bench(variant, n);
        return;
    }

    std::fs::create_dir_all("frames").unwrap();
    for i in 0..180 {
        let t = i as f32 * 0.05;
        let img = render_frame(Variant::Simd16, W, H, t);
        let name = format!("frames/frame_{:03}.ppm", i);
        write_ppm(&name, W, H, &img);
        println!("wrote {}", name);
    }
}

fn bench(variant: Variant, n: usize) {
    render_frame(variant, W, H, 0.0); // warm up threads and caches
    let start = Instant::now();
    let mut sink = 0u64;
    for i in 0..n {
        let img = render_frame(variant, W, H, i as f32 * 0.05);
        sink = sink.wrapping_add(img.iter().map(|&b| b as u64).sum::<u64>());
    }
    let ms = start.elapsed().as_secs_f64() * 1e3 / n as f64;
    let mpix = (W * H) as f64 / (ms * 1e3);

    // Accuracy against the original at one frame (t = 1.0).
    let reference = render_frame(Variant::ReferenceRows, W, H, 1.0);
    let img = render_frame(variant, W, H, 1.0);
    let diffs: Vec<i32> = reference.iter().zip(&img).map(|(a, b)| (*a as i32 - *b as i32).abs()).collect();
    let max = diffs.iter().max().unwrap();
    let mean = diffs.iter().map(|&d| d as f64).sum::<f64>() / diffs.len() as f64;
    let over2 = diffs.iter().filter(|&&d| d > 2).count() as f64 / diffs.len() as f64 * 100.0;
    let threads = rayon::current_num_threads();
    println!(
        "{variant:?}: {ms:8.1} ms/frame  {mpix:7.2} Mpix/s  threads={threads}  |diff| max={max} mean={mean:.4} >2: {over2:.3}%  (sink {sink})"
    );
    if std::env::var("DUMP").is_ok() {
        write_ppm(&format!("bench_{variant:?}.ppm"), W, H, &img);
    }
}
