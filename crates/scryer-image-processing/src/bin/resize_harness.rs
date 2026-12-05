//! Checks and times the Lanczos3 resize on this host.
//!
//! Build and run it alone, with no codec and no third-party dependency:
//!
//! ```text
//! cargo run --locked --profile release-thin -p scryer-image-processing \
//!     --no-default-features --features harness --bin resize_harness
//! ```
//!
//! With no arguments it prints the CPU's features and the kernel the
//! library dispatches to, checks every kernel this host can run against the
//! scalar one byte for byte (exit status 1 on any mismatch), then times the
//! standard opaque cases with their peak heap, with source rows pushed as
//! RGBA and as RGB, and a translucent logo through the premultiplied
//! resize (`lanes=alpha`). On NEON, AVX2 and AVX-VNNI it also checks and
//! times RGB rows each spread to RGBA before the across reads them
//! (`lanes=rgb-widened`), beside the direct RGB read (`lanes=rgb`).
//! Nothing is read from the network or written to disk.
//!
//! `--kernel NAME` (or `SCRYER_RESIZE_KERNEL=NAME`) times that kernel
//! instead of the dispatched one; a known kernel this CPU lacks prints a
//! `SKIP` line and exits 0. Every kernel the CPU lacks gets a `SKIP` line. A path argument adds that JPEG or PNG,
//! when it is opaque, as one more case at widths 1280, 500, 250 and 70; that
//! needs the `codecs` feature as well.
//!
//! Every result is one line of `KEY=value` fields after a tag (`CPU`,
//! `KERNEL`, `CHECK`, `RESULT`, `SKIP`), for scripts to collect.

use std::process::ExitCode;
use std::time::Instant;

use scryer_image_processing::{Kernel, Lanes, OpaqueResize, Rgba8, TranslucentResize};

#[path = "../counting.rs"]
mod counting;

#[global_allocator]
static ALLOCATOR: counting::Counting = counting::Counting;

const WARMUP: usize = 3;
const ITERATIONS: usize = 21;

fn main() -> ExitCode {
    let mut kernel_name = std::env::var("SCRYER_RESIZE_KERNEL").ok();
    let mut path = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--kernel" => kernel_name = args.next(),
            _ if arg.starts_with("--kernel=") => {
                kernel_name = Some(arg["--kernel=".len()..].to_string());
            }
            _ => path = Some(arg),
        }
    }

    println!(
        "CPU arch={} features={}",
        std::env::consts::ARCH,
        cpu_features().join(",")
    );
    let available = Kernel::available();
    let dispatched = Kernel::dispatched();
    let selected = match kernel_name.as_deref() {
        None => dispatched,
        Some(name) => match Kernel::named(name) {
            Some(kernel) if kernel.is_available() => kernel,
            Some(kernel) => {
                println!("SKIP kernel={} reason=cpu-lacks-it", kernel.name());
                return ExitCode::SUCCESS;
            }
            None => {
                let names: Vec<_> = Kernel::ALL.iter().map(|k| k.name()).collect();
                eprintln!("unknown kernel {name:?}; known: {}", names.join(", "));
                return ExitCode::from(2);
            }
        },
    };
    for kernel in Kernel::ALL.into_iter().filter(|k| !k.is_available()) {
        println!("SKIP kernel={} reason=cpu-lacks-it", kernel.name());
    }
    println!(
        "KERNEL dispatched={} available={} selected={}",
        dispatched.name(),
        available
            .iter()
            .map(|k| k.name())
            .collect::<Vec<_>>()
            .join(","),
        selected.name()
    );

    let mut cases = vec![
        Case::new("poster", photo(2000, 3000, 1), &[250, 70]),
        Case::new("still", photo(3840, 2160, 2), &[1280]),
    ];
    if let Some(path) = path {
        match load(&path) {
            Ok(picture) if picture.is_opaque() => {
                cases.push(Case::new("file", picture, &[1280, 500, 250, 70]));
            }
            Ok(_) => println!("SKIP case=file reason=translucent"),
            Err(reason) => println!("SKIP case=file reason={reason}"),
        }
    }

    let logo = Case::new("logo", translucent(1600, 640, 4), &[800, 400]);

    // Every kernel and row layout against scalar RGBA, on the cases and on
    // small and odd sizes where the edge handling differs.
    let odd = Case::new("odd", photo(203, 7, 3), &[406, 101, 9, 1]);
    let mut mismatches = 0;
    let odd_logo = Case::new("odd-logo", translucent(203, 7, 5), &[406, 101, 9, 1]);
    for &kernel in available.iter().filter(|&&k| k != Kernel::Scalar) {
        for case in [&logo, &odd_logo] {
            for &size in &case.sizes {
                let same = case.resize_alpha(Kernel::Scalar, size).as_bytes()
                    == case.resize_alpha(kernel, size).as_bytes();
                mismatches += usize::from(!same);
                println!(
                    "CHECK kernel={} lanes=alpha case={} size={}x{}->{}x{} result={}",
                    kernel.name(),
                    case.name,
                    case.picture.width(),
                    case.picture.height(),
                    size.0,
                    size.1,
                    if same { "match" } else { "MISMATCH" }
                );
            }
        }
    }
    for &kernel in &available {
        for lanes in [Lanes::Rgba, Lanes::Rgb] {
            if (kernel, lanes) == (Kernel::Scalar, Lanes::Rgba) {
                continue;
            }
            for case in cases.iter().chain([&odd]) {
                for &size in &case.sizes {
                    let want = case.resize(Kernel::Scalar, Lanes::Rgba, size);
                    let got = case.resize(kernel, lanes, size);
                    let same = want.as_bytes() == got.as_bytes();
                    mismatches += usize::from(!same);
                    println!(
                        "CHECK kernel={} lanes={} case={} size={}x{}->{}x{} result={}",
                        kernel.name(),
                        lanes_name(lanes),
                        case.name,
                        case.picture.width(),
                        case.picture.height(),
                        size.0,
                        size.1,
                        if same { "match" } else { "MISMATCH" }
                    );
                }
            }
        }
    }
    if available.contains(&Kernel::Neon) {
        for case in cases.iter().chain([&odd]) {
            for &size in &case.sizes {
                let same = case.resize(Kernel::Scalar, Lanes::Rgba, size).as_bytes()
                    == case.resize_widened(Kernel::Neon, size).as_bytes();
                mismatches += usize::from(!same);
                println!(
                    "CHECK kernel=neon lanes=rgb-widened case={} size={}x{}->{}x{} result={}",
                    case.name,
                    case.picture.width(),
                    case.picture.height(),
                    size.0,
                    size.1,
                    if same { "match" } else { "MISMATCH" }
                );
            }
        }
    }
    for &kernel in available
        .iter()
        .filter(|&&k| matches!(k, Kernel::Avx2 | Kernel::AvxVnni))
    {
        for case in cases.iter().chain([&odd]) {
            for &size in &case.sizes {
                let same = case.resize(Kernel::Scalar, Lanes::Rgba, size).as_bytes()
                    == case.resize_widened(kernel, size).as_bytes();
                mismatches += usize::from(!same);
                println!(
                    "CHECK kernel={} lanes=rgb-widened case={} size={}x{}->{}x{} result={}",
                    kernel.name(),
                    case.name,
                    case.picture.width(),
                    case.picture.height(),
                    size.0,
                    size.1,
                    if same { "match" } else { "MISMATCH" }
                );
            }
        }
    }

    for case in &cases {
        for &size in &case.sizes {
            for lanes in ["rgba", "rgb", "rgb-widened"] {
                let run = || match lanes {
                    "rgba" => case.resize(selected, Lanes::Rgba, size),
                    "rgb" => case.resize(selected, Lanes::Rgb, size),
                    _ => case.resize_widened(selected, size),
                };
                if lanes == "rgb-widened"
                    && !matches!(selected, Kernel::Neon | Kernel::Avx2 | Kernel::AvxVnni)
                {
                    continue;
                }
                let (median, min) = time(run);
                let (_, peak) = counting::peak(run);
                println!(
                    "RESULT kernel={} lanes={lanes} case={} size={}x{}->{}x{} median_ms={median:.3} min_ms={min:.3} peak_bytes={peak} per_200k_minutes={:.1}",
                    selected.name(),
                    case.name,
                    case.picture.width(),
                    case.picture.height(),
                    size.0,
                    size.1,
                    median * 200_000.0 / 60_000.0
                );
            }
        }
    }

    for &size in &logo.sizes {
        let (median, min) = time(|| logo.resize_alpha(selected, size));
        let (_, peak) = counting::peak(|| logo.resize_alpha(selected, size));
        println!(
            "RESULT kernel={} lanes=alpha case={} size={}x{}->{}x{} median_ms={median:.3} min_ms={min:.3} peak_bytes={peak} per_200k_minutes={:.1}",
            selected.name(),
            logo.name,
            logo.picture.width(),
            logo.picture.height(),
            size.0,
            size.1,
            median * 200_000.0 / 60_000.0
        );
    }

    if mismatches > 0 {
        eprintln!("{mismatches} kernel output(s) differ from scalar");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn lanes_name(lanes: Lanes) -> &'static str {
    match lanes {
        Lanes::Rgb => "rgb",
        Lanes::Rgba => "rgba",
    }
}

struct Case {
    name: &'static str,
    picture: Rgba8,
    /// The same pixels packed as RGB, as a decoder of an opaque format
    /// would hand them over.
    rgb: Vec<u8>,
    sizes: Vec<(u32, u32)>,
}

impl Case {
    fn new(name: &'static str, picture: Rgba8, widths: &[u32]) -> Self {
        let sizes = widths
            .iter()
            .map(|&w| {
                let h = scryer_image_processing::artwork::scaled_height(
                    picture.width(),
                    picture.height(),
                    w,
                );
                (w, h)
            })
            .collect();
        let rgb = picture
            .as_bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
        Self {
            name,
            picture,
            rgb,
            sizes,
        }
    }

    /// The case resized to `size`, its rows pushed as `lanes`.
    fn resize(&self, kernel: Kernel, lanes: Lanes, size: (u32, u32)) -> Rgba8 {
        let (width, height) = (self.picture.width(), self.picture.height());
        let source = match lanes {
            Lanes::Rgba => self.picture.as_bytes(),
            Lanes::Rgb => &self.rgb,
        };
        let mut resize = OpaqueResize::new(kernel, lanes, (width, height), &[size]).expect("sizes");
        for row in source.chunks_exact(width as usize * lanes.bytes()) {
            resize.push(row).expect("row");
        }
        resize.finish().expect("rows").remove(0)
    }

    /// The case's RGB rows resized to `size` with each row spread to RGBA
    /// before the across reads it (`lanes=rgb-widened`), for timing against
    /// the direct RGB read (`lanes=rgb`).
    fn resize_widened(&self, kernel: Kernel, size: (u32, u32)) -> Rgba8 {
        let (width, height) = (self.picture.width(), self.picture.height());
        let mut resize =
            OpaqueResize::new_rgb_widened(kernel, (width, height), &[size]).expect("sizes");
        for row in self.rgb.chunks_exact(width as usize * 3) {
            resize.push(row).expect("row");
        }
        resize.finish().expect("rows").remove(0)
    }

    /// The case resized to `size` through the premultiplied resize.
    fn resize_alpha(&self, kernel: Kernel, size: (u32, u32)) -> Rgba8 {
        let (width, height) = (self.picture.width(), self.picture.height());
        let mut resize = TranslucentResize::new(kernel, (width, height), &[size]).expect("sizes");
        for row in self.picture.as_bytes().chunks_exact(width as usize * 4) {
            resize.push(row).expect("row");
        }
        resize.finish().expect("rows").remove(0)
    }
}

/// Median and fastest milliseconds of `run`, after a warm-up.
fn time<T>(mut run: impl FnMut() -> T) -> (f64, f64) {
    for _ in 0..WARMUP {
        std::hint::black_box(run());
    }
    let mut samples: Vec<f64> = (0..ITERATIONS)
        .map(|_| {
            let start = Instant::now();
            std::hint::black_box(run());
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    samples.sort_by(f64::total_cmp);
    (samples[ITERATIONS / 2], samples[0])
}

/// A deterministic opaque photo-like picture: smooth gradients, a few hard
/// edges and fine noise, so every tap does real work.
fn photo(width: u32, height: u32, seed: u32) -> Rgba8 {
    let mut state = seed.wrapping_mul(0x9E37_79B9) | 1;
    let mut data = Vec::with_capacity(width as usize * height as usize * 4);
    for y in 0..height {
        for x in 0..width {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let noise = (state & 0x0f) as i32 - 8;
            let edge = if (x / 97 + y / 131) % 2 == 0 { 40 } else { -40 };
            let r = (x * 200 / width) as i32 + edge + noise;
            let g = (y * 200 / height) as i32 - edge + noise;
            let b = ((x + y) * 160 / (width + height)) as i32 + noise;
            data.extend([r, g, b].map(|c| c.clamp(0, 255) as u8));
            data.push(255);
        }
    }
    Rgba8::from_vec(width, height, data).expect("synthetic picture")
}

/// [`photo`] as a logo: bands of full and zero alpha with soft ramps
/// between them, so every alpha level and fully clear pixels occur.
fn translucent(width: u32, height: u32, seed: u32) -> Rgba8 {
    let mut data = photo(width, height, seed).as_bytes().to_vec();
    for (i, pixel) in data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (x, y) = ((i % width as usize) as u32, (i / width as usize) as u32);
        let band = (x + y / 2) % 96;
        pixel[3] = match band {
            0..32 => 255,
            32..48 => (255 - (band - 32) * 16) as u8,
            48..80 => 0,
            _ => ((band - 80) * 16) as u8,
        };
    }
    Rgba8::from_vec(width, height, data).expect("synthetic picture")
}

#[cfg(not(feature = "codecs"))]
fn load(_: &str) -> Result<Rgba8, String> {
    Err("needs-codecs-feature".into())
}

#[cfg(feature = "codecs")]
fn load(path: &str) -> Result<Rgba8, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("unreadable:{}", e.kind()))?;
    let max = 100_000_000;
    let decoded = if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        scryer_image_processing::jpeg::decode_jpeg(&bytes, max)
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        scryer_image_processing::png::decode_png(&bytes, max)
    } else {
        return Err("not-jpeg-or-png".into());
    };
    decoded.map_err(|e| format!("{e:?}").replace(' ', "_"))
}

fn cpu_features() -> Vec<&'static str> {
    #[allow(unused_mut)]
    let mut found = Vec::new();
    #[cfg(target_arch = "aarch64")]
    {
        use std::arch::is_aarch64_feature_detected as has;
        if has!("neon") {
            found.push("neon");
        }
        if has!("dotprod") {
            found.push("dotprod");
        }
        if has!("i8mm") {
            found.push("i8mm");
        }
        if has!("sve2") {
            found.push("sve2");
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        macro_rules! detect {
            ($($feature:tt),*) => {
                $(if std::arch::is_x86_feature_detected!($feature) {
                    found.push($feature);
                })*
            };
        }
        detect!(
            "ssse3", "sse4.1", "avx2", "fma", "avxvnni", "avx512f", "avx512bw", "avx512vl"
        );
    }
    found
}
