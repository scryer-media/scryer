// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::{env, fs, path::PathBuf};

fn main() {
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    for name in ["simd128", "relaxed_simd"] {
        let source = format!("probes/{name}.wat");
        println!("cargo:rerun-if-changed={source}");
        let text = fs::read_to_string(&source)
            .unwrap_or_else(|error| panic!("failed to read {source}: {error}"));
        let wasm = wat::parse_str(&text)
            .unwrap_or_else(|error| panic!("failed to compile {source}: {error}"));
        fs::write(out_dir.join(format!("{name}.wasm")), wasm)
            .unwrap_or_else(|error| panic!("failed to write {name}.wasm: {error}"));
    }
}
