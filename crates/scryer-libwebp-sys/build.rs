//! Compiles libwebp's encoder and decoder from `libwebp/` into a static
//! archive linked into this crate. Never a system or shared libwebp.
//!
//! SIMD follows libwebp's own CMake build: every file is built for the
//! target's baseline (SSE2 on x86-64, NEON on ARM64), and only the dsp
//! units named `*_sse41.c` and `*_avx2.c` are built for those instruction
//! sets. `WEBP_HAVE_SSE41` and `WEBP_HAVE_AVX2` let libwebp's dispatchers
//! call those units, which they do only after `VP8GetCPUInfo` finds the
//! instructions on the running CPU.

// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const ARCHIVE: &str = "scryer_webp";

/// The libwebp directories compiled: no mux or demux.
const SOURCE_DIRS: [&str; 5] = ["src/dec", "src/enc", "src/dsp", "src/utils", "sharpyuv"];

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let libwebp = root.join("libwebp");
    // `libwebp/` is a git submodule pinned to an upstream release; a clone
    // made without `--recurse-submodules` leaves it empty.
    if !libwebp.join("src/webp/encode.h").is_file() {
        panic!(
            "libwebp sources are missing from {}: run `git submodule update --init` in the repository",
            libwebp.display()
        );
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=libwebp/src");
    println!("cargo:rerun-if-changed=libwebp/sharpyuv");
    println!("cargo:rerun-if-changed=csrc");

    let arch = env::var("CARGO_CFG_TARGET_ARCH").expect("CARGO_CFG_TARGET_ARCH");
    let x86 = matches!(arch.as_str(), "x86_64" | "x86");

    let mut base = cc::Build::new();
    base.include(&libwebp)
        .define("NDEBUG", None)
        .define("WEBP_USE_THREAD", None)
        .warnings(false);
    let compiler = base.get_compiler();
    if compiler.is_like_msvc() {
        base.define("_CRT_SECURE_NO_WARNINGS", None);
    } else {
        base.flag("-fvisibility=hidden");
    }
    if x86 {
        base.define("WEBP_HAVE_SSE2", None)
            .define("WEBP_HAVE_SSE41", None)
            .define("WEBP_HAVE_AVX2", None);
    }

    let mut plain = Vec::new();
    let mut sse41 = Vec::new();
    let mut avx2 = Vec::new();
    for dir in SOURCE_DIRS {
        for file in c_files(&libwebp.join(dir)) {
            let name = file
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            if x86 && name.ends_with("_sse41.c") {
                sse41.push(file);
            } else if x86 && name.ends_with("_avx2.c") {
                avx2.push(file);
            } else {
                plain.push(file);
            }
        }
    }
    // Reports the size of the structs the bindings declare, for a test.
    plain.push(root.join("csrc/layout.c"));

    let mut objects = Vec::new();
    if !sse41.is_empty() {
        let mut build = base.clone();
        // MSVC compiles SSE4.1 intrinsics without a flag; clang-cl does not.
        if compiler.is_like_clang_cl() {
            build.flag("/clang:-msse4.1");
        } else if !compiler.is_like_msvc() {
            build.flag("-msse4.1");
        }
        objects.extend(build.files(&sse41).compile_intermediates());
    }
    if !avx2.is_empty() {
        let mut build = base.clone();
        build.flag(if compiler.is_like_msvc() {
            "/arch:AVX2"
        } else {
            "-mavx2"
        });
        objects.extend(build.files(&avx2).compile_intermediates());
    }
    base.files(&plain).objects(&objects).compile(ARCHIVE);
}

/// The `.c` files directly in `dir`, sorted so the archive is reproducible.
fn c_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
        .map(|entry| entry.expect("libwebp source entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "c"))
        .collect();
    files.sort();
    files
}
