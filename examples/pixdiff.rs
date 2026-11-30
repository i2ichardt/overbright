//! Image parity gate (docs/developing/perf-gates.md): compares two PNGs, or two
//! directories of PNGs by file name, pixel by pixel (decoded RGBA8).
//!
//! `cargo run --release --example pixdiff -- A B [--max-pixels N] [--max-diff D]`
//!
//! Per file: the pixels that differ in any channel, the largest channel
//! difference, the mean absolute difference over all channels, and where:
//! the differing pixels' bounding box and the first few of them with both
//! sides' RGBA (`bbox x A..B y C..D, at x,y R,G,B,A/R,G,B,A`). Exit
//! status 1 when a file is missing on one side, sizes differ, or a file
//! exceeds the thresholds (default 0 and 0: byte-identical pixels, the
//! Original gate). Last line: `pixdiff: N files, M differ, worst …`.
use std::path::{Path, PathBuf};

struct Diff {
    pixels: u64,
    max: u8,
    mean: f64,
    total: u64,
    /// The differing pixels' bounding box (x0, y0, x1, y1), inclusive.
    bbox: Option<(u32, u32, u32, u32)>,
    /// The first differing pixels in row order: (x, y, A's RGBA, B's RGBA).
    first: Vec<(u32, u32, [u8; 4], [u8; 4])>,
}

/// How many differing pixels a file's line lists (the bounding box covers them all).
const LISTED: usize = 4;

fn diff(a: &Path, b: &Path) -> Result<Diff, String> {
    let ia = image::open(a).map_err(|e| format!("{}: {e}", a.display()))?.to_rgba8();
    let ib = image::open(b).map_err(|e| format!("{}: {e}", b.display()))?.to_rgba8();
    if ia.dimensions() != ib.dimensions() {
        return Err(format!("size {:?} vs {:?}", ia.dimensions(), ib.dimensions()));
    }
    let (mut pixels, mut max, mut sum) = (0u64, 0u8, 0u64);
    let (mut bbox, mut first) = (None::<(u32, u32, u32, u32)>, Vec::new());
    let w = ia.width();
    for (i, (pa, pb)) in ia.as_raw().chunks_exact(4).zip(ib.as_raw().chunks_exact(4)).enumerate() {
        let mut any = false;
        for k in 0..4 {
            let d = pa[k].abs_diff(pb[k]);
            if d > 0 {
                any = true;
                max = max.max(d);
                sum += u64::from(d);
            }
        }
        pixels += u64::from(any);
        if any {
            let (x, y) = (i as u32 % w, i as u32 / w);
            bbox = Some(bbox.map_or((x, y, x, y), |(x0, y0, x1, y1)| (x0.min(x), y0.min(y), x1.max(x), y1.max(y))));
            if first.len() < LISTED {
                first.push((x, y, [pa[0], pa[1], pa[2], pa[3]], [pb[0], pb[1], pb[2], pb[3]]));
            }
        }
    }
    let total = u64::from(ia.width()) * u64::from(ia.height());
    Ok(Diff { pixels, max, mean: sum as f64 / (total * 4).max(1) as f64, total, bbox, first })
}

/// Where a file's pixels differ: `, bbox x A..B y C..D, at x,y R,G,B,A/R,G,B,A …` (empty when none differ).
fn place(d: &Diff) -> String {
    let Some((x0, y0, x1, y1)) = d.bbox else { return String::new() };
    let rgba = |c: &[u8; 4]| format!("{},{},{},{}", c[0], c[1], c[2], c[3]);
    let at: Vec<String> = d.first.iter().map(|(x, y, a, b)| format!("{x},{y} {}/{}", rgba(a), rgba(b))).collect();
    format!(", bbox x {x0}..{x1} y {y0}..{y1}, at {}{}", at.join("; "), if d.pixels > d.first.len() as u64 { "; …" } else { "" })
}

fn pngs(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.ends_with(".png")).collect();
    v.sort();
    v
}

/// `--hash PATH…`: the decoded pictures' hashes; exit 1 when one cannot be read.
fn hash(paths: &[String]) -> ! {
    let mut bad = 0;
    for p in paths {
        let p = Path::new(p);
        let files: Vec<PathBuf> = if p.is_dir() { pngs(p).into_iter().map(|n| p.join(n)).collect() } else { vec![p.to_path_buf()] };
        for f in files {
            match image::open(&f) {
                Ok(img) => {
                    let img = img.to_rgba8();
                    let mut h = xxhash_rust::xxh3::Xxh3::new();
                    h.update(&img.width().to_le_bytes());
                    h.update(&img.height().to_le_bytes());
                    h.update(img.as_raw());
                    println!("{:032x}  {}x{}  {}", h.digest128(), img.width(), img.height(), f.display());
                }
                Err(e) => {
                    println!("ERROR  {}: {e}", f.display());
                    bad += 1;
                }
            }
        }
    }
    std::process::exit(i32::from(bad > 0));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--hash") {
        hash(&args[1..]);
    }
    let mut paths: Vec<PathBuf> = Vec::new();
    let (mut max_pixels, mut max_diff) = (0u64, 0u8);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--max-pixels" => {
                i += 1;
                max_pixels = args.get(i).and_then(|v| v.parse().ok()).expect("--max-pixels N");
            }
            "--max-diff" => {
                i += 1;
                max_diff = args.get(i).and_then(|v| v.parse().ok()).expect("--max-diff D");
            }
            p => paths.push(PathBuf::from(p)),
        }
        i += 1;
    }
    let [a, b] = paths.as_slice() else {
        eprintln!("usage: pixdiff A B [--max-pixels N] [--max-diff D]   (files or directories)");
        std::process::exit(2);
    };
    let pairs: Vec<(String, PathBuf, PathBuf)> = if a.is_dir() {
        let (na, nb) = (pngs(a), pngs(b));
        let mut names: Vec<String> = na.iter().chain(nb.iter()).cloned().collect();
        names.sort();
        names.dedup();
        names.into_iter().map(|n| (n.clone(), a.join(&n), b.join(&n))).collect()
    } else {
        vec![(a.display().to_string(), a.clone(), b.clone())]
    };
    let (mut bad, mut differ) = (0, 0);
    let (mut worst_pixels, mut worst_max) = (0u64, 0u8);
    for (name, pa, pb) in &pairs {
        if !pa.exists() || !pb.exists() {
            println!("{name}: MISSING on the {} side", if pa.exists() { "second" } else { "first" });
            bad += 1;
            continue;
        }
        match diff(pa, pb) {
            Ok(d) => {
                worst_pixels = worst_pixels.max(d.pixels);
                worst_max = worst_max.max(d.max);
                let over = d.pixels > max_pixels || d.max > max_diff;
                if d.pixels > 0 {
                    differ += 1;
                    println!("{name}: {} of {} pixels differ ({:.4} %), max channel diff {}, mean abs diff {:.5}{}{}", d.pixels, d.total, 100.0 * d.pixels as f64 / d.total as f64, d.max, d.mean, place(&d), if over { "  OVER" } else { "" });
                }
                bad += usize::from(over);
            }
            Err(e) => {
                println!("{name}: ERROR {e}");
                bad += 1;
            }
        }
    }
    println!("pixdiff: {} files, {differ} differ, {bad} over the limits (pixels {max_pixels}, diff {max_diff}); worst {worst_pixels} pixels, max channel diff {worst_max}", pairs.len());
    std::process::exit(i32::from(bad > 0));
}
