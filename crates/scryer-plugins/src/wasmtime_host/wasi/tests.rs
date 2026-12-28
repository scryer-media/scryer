//! What the seam decides without a built guest. `generation_tests` runs real
//! guests of every generation.

use std::path::{Path, PathBuf};

use scryer_application::{RUNNABLE_WASI_TARGETS, WasiTarget};
use scryer_plugin_sdk::ArchiveExtractionLimits;
use wasmtime::component::{Resource, ResourceTable};
use wasmtime_wasi::filesystem::{Descriptor, File, OpenMode};
use wasmtime_wasi::{FsPerms, WasiCtx, WasiCtxView};

use super::*;
use crate::wasmtime_host::archive_filesystem_limits::{FilesystemLimits, Root};
use crate::wasmtime_host::engine;
use wasmtime::component::Component;

fn generations(names: &[&str]) -> Vec<WasiGeneration> {
    WasiGenerations::of_imports(names.iter().copied())
        .expect("supported versions")
        .iter()
        .collect()
}

#[test]
fn imports_name_the_generations_of_a_component() {
    assert_eq!(generations(&[]), []);
    assert_eq!(generations(&["scryer:host/services@1.0.0"]), []);
    assert_eq!(
        generations(&["wasi:cli/environment@0.2.0", "wasi:io/streams@0.2.12"]),
        [WasiGeneration::Preview2]
    );
    assert_eq!(
        generations(&[
            "wasi:clocks/system-clock@0.3.0",
            "scryer:host/services@0.2.0"
        ]),
        [WasiGeneration::Preview3]
    );
    assert_eq!(
        generations(&["wasi:filesystem/types@0.3.1", "wasi:filesystem/types@0.2.6"]),
        [WasiGeneration::Preview2, WasiGeneration::Preview3]
    );
}

#[test]
fn a_wasi_import_of_any_other_version_is_refused() {
    for name in [
        "wasi:cli/environment",
        "wasi:cli/environment@",
        "wasi:cli/environment@0.2",
        "wasi:cli/environment@0.1.0",
        "wasi:cli/environment@0.4.0",
        "wasi:cli/environment@1.0.0",
        "wasi:cli/environment@1.3.0",
        "wasi:cli/environment@0.3.0-rc-2025-09-16",
    ] {
        assert_eq!(
            WasiGenerations::of_imports(["wasi:io/streams@0.2.6", name]),
            Err(UnsupportedWasi::version(name)),
            "{name}"
        );
    }
}

/// Only the filesystem matters, only of a generation whose files need an
/// `async` export, and only for a component whose work export is not one.
#[test]
fn a_plain_work_export_is_refused_for_preview_3_files_alone() {
    let generations = |names: &[&str]| WasiGenerations::of_imports(names.iter().copied()).unwrap();
    let check = |names: &[&str]| generations(names).check_files_of(true);
    assert_eq!(check(&["wasi:filesystem/types@0.2.6"]), Ok(()));
    assert_eq!(
        check(&[
            "wasi:filesystem/types@0.2.6",
            "wasi:clocks/system-clock@0.3.0"
        ]),
        Ok(())
    );
    for name in [
        "wasi:filesystem/types@0.3.0",
        "wasi:filesystem/preopens@0.3.0",
    ] {
        assert_eq!(
            check(&["wasi:filesystem/types@0.2.6", name]),
            Err(UnsupportedWasi::Files)
        );
        assert_eq!(generations(&[name]).check_files_of(false), Ok(()));
    }
}

#[test]
fn a_refusal_names_the_interface_within_a_bound() {
    let long = format!("wasi:cli/{}@9.0.0", "x".repeat(10_000));
    let error = UnsupportedWasi::version(&long);
    assert!(error.to_string().len() < 256);
}

/// Every target the host says it runs has a generation here, and the reverse.
#[test]
fn every_runnable_target_has_its_generation() {
    let served = RUNNABLE_WASI_TARGETS
        .iter()
        .map(|target| match target {
            WasiTarget::Wasip2 => WasiGeneration::Preview2,
            WasiTarget::Wasip3 => WasiGeneration::Preview3,
        })
        .collect::<Vec<_>>();
    assert_eq!(served, WasiGeneration::ALL);
}

fn rust_sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).expect("source folder") {
        let path = entry.expect("source entry").path();
        if path.is_dir() {
            rust_sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

/// A generation's API is named by that generation's file alone. A test module
/// at the end of a file, and a file of tests, may name it.
#[test]
fn only_the_generation_files_name_a_generation_of_the_wasi_crate() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_sources(&source, &mut files);

    let mut naming = Vec::new();
    for file in files {
        if file.to_string_lossy().ends_with("tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(&file).expect("source file");
        let code = text
            .split_once("#[cfg(test)]\nmod tests {")
            .map_or(text.as_str(), |(code, _)| code);
        for generation in ["p2", "p3"] {
            // `use wasmtime_wasi::{p2, ..}` would hide the path.
            let direct = code.contains(&format!("wasmtime_wasi::{generation}"));
            let grouped = code.split("wasmtime_wasi::{").skip(1).any(|rest| {
                rest.split(';').next().is_some_and(|group| {
                    group
                        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                        .any(|word| word == generation)
                })
            });
            if direct || grouped {
                let name = file.strip_prefix(&source).expect("under src");
                naming.push((name.to_path_buf(), generation));
            }
        }
    }
    naming.sort();
    let seam = Path::new("wasmtime_host").join("wasi");
    assert_eq!(
        naming,
        [
            (seam.join("preview2.rs"), "p2"),
            (seam.join("preview3.rs"), "p3"),
        ]
    );
}

/// Store data of a guest whose files are limited.
pub(super) struct Guest {
    pub(super) table: ResourceTable,
    pub(super) wasi: WasiCtx,
    pub(super) filesystem_limits: FilesystemLimits,
}

impl WasiView for Guest {
    fn ctx(&mut self) -> WasiCtxView<'_> {
        WasiCtxView {
            ctx: &mut self.wasi,
            table: &mut self.table,
        }
    }
}

impl LimitsFilesystem for Guest {
    fn filesystem_limits(&mut self) -> &mut FilesystemLimits {
        &mut self.filesystem_limits
    }
}

/// One component that writes through the 0.2 filesystem and sets a size
/// through the 0.3 filesystem.
const BOTH_GENERATIONS: &str = r#"(component
  (import "wasi:filesystem/types@0.2.0" (instance $two
    (export "descriptor" (type $fd (sub resource)))
    (type $err (enum "access" "would-block" "already" "bad-descriptor" "busy" "deadlock" "quota" "exist" "file-too-large" "illegal-byte-sequence" "in-progress" "interrupted" "invalid" "io" "is-directory" "loop" "too-many-links" "message-size" "name-too-long" "no-device" "no-entry" "no-lock" "insufficient-memory" "insufficient-space" "not-directory" "not-empty" "not-recoverable" "unsupported" "no-tty" "no-such-device" "overflow" "not-permitted" "pipe" "read-only" "invalid-seek" "text-file-busy" "cross-device"))
    (export "error-code" (type $errX (eq $err)))
    (export "[method]descriptor.write" (func (param "self" (borrow $fd)) (param "buffer" (list u8)) (param "offset" u64) (result (result u64 (error $errX)))))))
  (import "wasi:filesystem/types@0.3.0" (instance $three
    (export "descriptor" (type $fd (sub resource)))
    (type $err (variant (case "access") (case "already") (case "bad-descriptor") (case "busy") (case "deadlock") (case "quota") (case "exist") (case "file-too-large") (case "illegal-byte-sequence") (case "in-progress") (case "interrupted") (case "invalid") (case "io") (case "is-directory") (case "loop") (case "too-many-links") (case "message-size") (case "name-too-long") (case "no-device") (case "no-entry") (case "no-lock") (case "insufficient-memory") (case "insufficient-space") (case "not-directory") (case "not-empty") (case "not-recoverable") (case "unsupported") (case "no-tty") (case "no-such-device") (case "overflow") (case "not-permitted") (case "pipe") (case "read-only") (case "invalid-seek") (case "text-file-busy") (case "cross-device") (case "other" (option string))))
    (export "error-code" (type $errX (eq $err)))
    (export "[method]descriptor.set-size" (func async (param "self" (borrow $fd)) (param "size" u64) (result (result (error $errX)))))))
  (alias export $two "descriptor" (type $fd2))
  (alias export $three "descriptor" (type $fd3))
  (alias export $two "[method]descriptor.write" (func $write))
  (alias export $three "[method]descriptor.set-size" (func $size))
  (core module $memory
    (memory (export "memory") 1)
    (global $bump (mut i32) (i32.const 1024))
    (func (export "realloc") (param i32 i32 i32 i32) (result i32)
      (local $ptr i32)
      (local.set $ptr (global.get $bump))
      (global.set $bump (i32.add (global.get $bump) (local.get 3)))
      (local.get $ptr)))
  (core instance $mem (instantiate $memory))
  (alias core export $mem "memory" (core memory $memory))
  (alias core export $mem "realloc" (core func $realloc))
  (core func $write-low (canon lower (func $write) (memory $memory) (realloc $realloc)))
  (core func $size-low (canon lower (func $size) (memory $memory) (realloc $realloc)))
  (core func $drop2 (canon resource.drop $fd2))
  (core func $drop3 (canon resource.drop $fd3))
  (core module $bridge
    (import "mem" "memory" (memory 1))
    (import "fs" "write" (func $write (param i32 i32 i32 i64 i32)))
    (import "fs" "size" (func $size (param i32 i64 i32)))
    (import "fs" "drop2" (func $drop2 (param i32)))
    (import "fs" "drop3" (func $drop3 (param i32)))
    ;; Both answer whether the host call returned ok.
    (func (export "write") (param i32 i32 i32 i64) (result i32)
      (call $write (local.get 0) (local.get 1) (local.get 2) (local.get 3) (i32.const 0))
      (call $drop2 (local.get 0))
      (i32.eqz (i32.load8_u (i32.const 0))))
    (func (export "size") (param i32 i64) (result i32)
      (call $size (local.get 0) (local.get 1) (i32.const 64))
      (call $drop3 (local.get 0))
      (i32.eqz (i32.load8_u (i32.const 64)))))
  (core instance $bridge (instantiate $bridge
    (with "mem" (instance $mem))
    (with "fs" (instance
      (export "write" (func $write-low)) (export "size" (func $size-low))
      (export "drop2" (func $drop2)) (export "drop3" (func $drop3))))))
  (func (export "write") (param "self" (borrow $fd2)) (param "buffer" (list u8)) (param "offset" u64) (result bool)
    (canon lift (core func $bridge "write") (memory $memory) (realloc $realloc)))
  (func (export "size") (param "self" (borrow $fd3)) (param "size" u64) (result bool)
    (canon lift (core func $bridge "size")))
)"#;

/// The bytes a component writes through one generation's filesystem count
/// against what it may still write through the other's.
#[tokio::test(flavor = "multi_thread")]
async fn both_generations_charge_one_filesystem_budget() {
    const FD: Root = Root::Output;
    let engine = engine::shared_async_engine();
    let component = Component::new(engine, wat::parse_str(BOTH_GENERATIONS).unwrap()).unwrap();
    let generations = WasiGenerations::detect(&component).unwrap();
    assert_eq!(
        generations.iter().collect::<Vec<_>>(),
        [WasiGeneration::Preview2, WasiGeneration::Preview3]
    );

    let mut linker = Linker::new(engine);
    add_to_linker(generations, &mut linker).unwrap();
    add_filesystem_limits_to_linker(generations, &mut linker).unwrap();

    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("fixture.bin");
    let output = CapturedOutput::new(1024);
    let mut guest = Guest {
        table: ResourceTable::new(),
        wasi: context_builder(generations, &output, &output).build(),
        filesystem_limits: FilesystemLimits::new(ArchiveExtractionLimits {
            max_output_bytes: 8,
            ..Default::default()
        }),
    };
    let fd = guest
        .table
        .push(Descriptor::File(File::new(
            std::fs::File::options()
                .create_new(true)
                .read(true)
                .write(true)
                .open(&path)
                .unwrap(),
            FsPerms::ReadWrite,
            OpenMode::READ | OpenMode::WRITE,
            true,
        )))
        .unwrap()
        .rep();
    guest.filesystem_limits.admit_descriptor(fd, FD);
    guest
        .filesystem_limits
        .admit_file(fd, (FD, 1, 0), 0)
        .unwrap();

    let mut store = wasmtime::Store::new(engine, guest);
    store.set_epoch_deadline(engine::deadline_ticks(std::time::Duration::from_secs(60)));
    let instance = linker
        .instantiate_async(&mut store, &component)
        .await
        .unwrap();
    let write = instance
        .get_typed_func::<(Resource<Descriptor>, Vec<u8>, u64), (bool,)>(&mut store, "write")
        .unwrap();
    let size = instance
        .get_typed_func::<(Resource<Descriptor>, u64), (bool,)>(&mut store, "size")
        .unwrap();
    let own = || Resource::<Descriptor>::new_borrow(fd);

    let (written,) = write
        .call_async(&mut store, (own(), vec![1; 6], 0))
        .await
        .unwrap();
    assert!(written);
    assert_eq!(store.data().filesystem_limits.bytes[0], 6);

    let (resized,) = size.call_async(&mut store, (own(), 8)).await.unwrap();
    assert!(resized);
    assert_eq!(store.data().filesystem_limits.bytes[0], 8);
    assert!(!store.data().filesystem_limits.denied);

    assert!(size.call_async(&mut store, (own(), 9)).await.is_err());
    assert!(store.data().filesystem_limits.denied);
    assert_eq!(std::fs::metadata(&path).unwrap().len(), 8);
}
