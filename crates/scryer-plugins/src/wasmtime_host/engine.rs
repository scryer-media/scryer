//! Process-wide wasmtime engine for the archive host.
//!
//! One lazily-initialised `Engine` is shared for the whole process. Its `Config`
//! turns on epoch interruption (for wall-clock cancellation) and pins the
//! safety-relevant knobs (wasm stack bound, linear-memory guard page, native
//! unwind info) so a future wasmtime bump cannot silently weaken them. Only the
//! default-on SIMD / relaxed-SIMD proposals are exposed to guests; threads and
//! exceptions are deliberately left off (see `archive_engine_config`). A single
//! background thread increments the engine epoch on a fixed tick so
//! per-invocation deadlines actually fire without a timer thread per call.

use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use scryer_application::disk::{
    Disk, DiskFile, EntryKind, Open, OwnerOnly, Parents, PathReading, Remove,
};
use wasmtime::{Cache, CacheConfig, Config, Engine};

/// Epoch tick interval. Per-invocation deadlines are expressed as a whole
/// number of ticks, so this bounds the timeout granularity (~100 ms).
pub(crate) const EPOCH_TICK: Duration = Duration::from_millis(100);

struct WasmRuntimeConfig {
    cache_dir: PathBuf,
    cache: Cache,
}

/// Configured exactly once by Scryer before any plugin engine is created. The
/// cache is per-instance and local to the machine, so portable database
/// backups never carry native code generated for another host.
static WASM_RUNTIME_CONFIG: OnceLock<WasmRuntimeConfig> = OnceLock::new();

/// The shared engine. Constructed only after the persistent cache has been
/// configured; the ticker thread then lives for the remainder of the process.
static SHARED_ENGINE: OnceLock<Engine> = OnceLock::new();

/// Async command-model engine. WASI `poll_oneoff` and friends yield through
/// Wasmtime async support, so adapter-level timeouts can cancel sleeps without
/// parking Tokio blocking threads.
static SHARED_ASYNC_ENGINE: OnceLock<Engine> = OnceLock::new();

/// Prepare Scryer's private persistent Wasmtime cache. This is deliberately a
/// startup prerequisite: silently falling back to an unconfigured engine would
/// reintroduce recompilation after every restart.
pub fn initialize_wasm_runtime(data_dir: impl AsRef<Path>) -> Result<(), String> {
    initialize_wasm_runtime_at(data_dir.as_ref().join("cache").join("wasmtime"))
}

/// Prepare Scryer's private persistent Wasmtime cache at an explicit,
/// platform-resolved directory. The caller must choose an instance-local path;
/// this function never falls back to Wasmtime's user-global cache.
pub fn initialize_wasm_runtime_at(cache_dir: impl AsRef<Path>) -> Result<(), String> {
    let cache_dir = cache_dir.as_ref().to_path_buf();
    let disk = Disk::process();
    disk.create_dir_blocking(&cache_dir, Parents::Create)
        .map_err(|error| format!("failed to create Wasmtime cache directory: {error}"))?;
    let cache_dir = disk
        .canonicalize_blocking(&cache_dir)
        .map_err(|error| format!("failed to resolve Wasmtime cache directory: {error}"))?;
    restrict_cache_directory(&cache_dir)?;
    probe_cache_directory(&cache_dir)?;

    if let Some(configured) = WASM_RUNTIME_CONFIG.get() {
        return if configured.cache_dir == cache_dir {
            Ok(())
        } else {
            Err(format!(
                "WASM runtime cache is already configured for {}; cannot reconfigure it for {}",
                configured.cache_dir.display(),
                cache_dir.display()
            ))
        };
    }

    if SHARED_ENGINE.get().is_some() || SHARED_ASYNC_ENGINE.get().is_some() {
        return Err(
            "WASM runtime was initialized before its cache directory was configured".into(),
        );
    }

    let mut cache_config = CacheConfig::new();
    cache_config.with_directory(cache_dir.clone());
    let cache = Cache::new(cache_config).map_err(|error| {
        format!(
            "failed to initialize Wasmtime cache at {}: {error:#}",
            cache_dir.display()
        )
    })?;
    let config = WasmRuntimeConfig { cache_dir, cache };

    match WASM_RUNTIME_CONFIG.set(config) {
        Ok(()) => Ok(()),
        Err(config) if config.cache_dir == configured_cache_dir() => Ok(()),
        Err(config) => Err(format!(
            "WASM runtime cache is already configured for {}; cannot reconfigure it for {}",
            configured_cache_dir().display(),
            config.cache_dir.display()
        )),
    }
}

fn restrict_cache_directory(cache_dir: &Path) -> Result<(), String> {
    Disk::process()
        .restrict_to_owner_blocking(cache_dir, OwnerOnly::Directory)
        .map_err(|error| format!("failed to restrict Wasmtime cache directory: {error}"))
}

/// Where plugin resources are cached: beside the Wasmtime cache, in the
/// same Scryer-owned cache directory. `None` before the runtime is set up.
pub(crate) fn plugin_resource_root() -> Option<PathBuf> {
    let cache_dir = &WASM_RUNTIME_CONFIG.get()?.cache_dir;
    Some(cache_dir.parent()?.join("plugin-resources"))
}

fn configured_cache_dir() -> &'static Path {
    &WASM_RUNTIME_CONFIG
        .get()
        .expect("WASM runtime cache must be initialized before plugin use")
        .cache_dir
}

fn configured_cache() -> Cache {
    WASM_RUNTIME_CONFIG
        .get()
        .expect("WASM runtime cache must be initialized before plugin use")
        .cache
        .clone()
}

pub(crate) fn cache_statistics() -> (usize, usize) {
    let cache = configured_cache();
    (cache.cache_hits(), cache.cache_misses())
}

/// Wasmtime 48 leaves expired cleanup markers in place before creating its
/// PID-named marker with create_new. PID reuse (notably container PID 1) then
/// prevents cleanup forever. Repair only that collision, on compilation demand.
pub(crate) fn prepare_cache_cleanup() {
    let interval = CacheConfig::new().cleanup_interval();
    if let Err(error) = reclaim_expired_cleanup_marker(
        configured_cache_dir(),
        std::process::id(),
        std::time::SystemTime::now(),
        interval,
    ) {
        tracing::warn!(%error, "could not reclaim expired Wasmtime cleanup marker");
    }
}

fn reclaim_expired_cleanup_marker(
    directory: &Path,
    pid: u32,
    now: std::time::SystemTime,
    interval: Duration,
) -> std::io::Result<()> {
    // Serialize our check/remove pairs: a second compiler must not remove a
    // fresh marker created by Wasmtime after the first compiler reclaimed it.
    static RECLAIM: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = RECLAIM.lock().unwrap_or_else(|error| error.into_inner());
    let marker = directory.join(format!(".cleanup.wip-{pid}"));
    let disk = Disk::process();
    let modified = match disk.uncached_blocking(&marker) {
        PathReading::Known {
            kind: EntryKind::File,
            len: Some(0),
            modified,
            ..
        } => modified.ok_or_else(|| std::io::Error::from(std::io::ErrorKind::Unsupported))?,
        PathReading::Known { .. } | PathReading::Missing { .. } => return Ok(()),
        PathReading::Unreachable { .. } | PathReading::NotObserved => {
            return Err(std::io::Error::other(format!(
                "could not inspect {}",
                marker.display()
            )));
        }
    };
    // Match Wasmtime's expiration interval, but preserve future timestamps.
    // No directory scan, recursion, or compiled-module deletion is involved.
    if now.duration_since(modified).is_ok_and(|age| age > interval) {
        disk.remove_blocking(&marker, Remove::File)?;
    }
    Ok(())
}

fn probe_cache_directory(cache_dir: &Path) -> Result<(), String> {
    let probe = cache_dir.join(format!(
        ".scry-wt-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut file = Disk::process()
        .open_blocking(&probe, Open::create_new().with_read_back())
        .map_err(|error| format!("Wasmtime cache directory is not writable: {error}"))?;
    file.write_all(b"scryer-wasmtime-cache-probe")
        .and_then(|_| file.sync_all())
        .map_err(|error| {
            format!(
                "failed to write Wasmtime cache probe {}: {error}",
                probe.display()
            )
        })?;
    finish_cache_probe(file, &probe)
}

fn finish_cache_probe(mut file: DiskFile, probe: &Path) -> Result<(), String> {
    // Another process's Wasmtime cleanup can unlink this unrecognized file.
    // Read through the original handle rather than reopening its path.
    let mut contents = Vec::new();
    file.rewind()
        .and_then(|_| file.read_to_end(&mut contents))
        .map_err(|error| {
            format!(
                "failed to read Wasmtime cache probe {}: {error}",
                probe.display()
            )
        })?;
    drop(file);
    Disk::process()
        .remove_blocking(probe, Remove::File)
        .map(drop)
        .map_err(|error| format!("failed to remove Wasmtime cache probe: {error}"))
}

/// Borrow the process-wide archive engine, initialising it (and its epoch
/// ticker) on first call.
pub(crate) fn shared_engine() -> &'static Engine {
    #[cfg(test)]
    initialize_wasm_runtime_for_tests();
    SHARED_ENGINE.get_or_init(|| new_engine("archive host"))
}

/// Borrow the async command-model engine, initialising it (and its epoch ticker)
/// on first use.
pub(crate) fn shared_async_engine() -> &'static Engine {
    #[cfg(test)]
    initialize_wasm_runtime_for_tests();
    SHARED_ASYNC_ENGINE.get_or_init(|| new_engine("async command host"))
}

fn new_engine(kind: &str) -> Engine {
    let engine = Engine::new(&archive_engine_config())
        .unwrap_or_else(|error| panic!("wasmtime engine config for {kind} must be valid: {error}"));
    spawn_epoch_ticker(engine.clone());
    engine
}

/// Build the archive host `Config`.
///
/// This engine is process-wide and shared by every untrusted plugin module, so
/// its feature surface is kept to the minimum today's guests actually consume.
/// SIMD / relaxed SIMD are on by default in wasmtime and set explicitly for
/// intent.
///
/// `wasm_threads` and `wasm_exceptions` are deliberately NOT enabled. No
/// shipping guest (the archive + subtitle-command artifacts, or the legacy
/// Extism-compat reactors) uses either, and turning them on process-wide only
/// adds attack surface: threads bring a `memory.atomic.wait` blocking primitive
/// that epoch interruption cannot preempt (a worker-thread DoS), and exceptions
/// bring needless Cranelift EH codegen. They are dropped pending a real
/// consumer. When one lands, re-enable them behind a PER-ARTIFACT declared
/// feature gate on a purpose-built engine — never by flipping them back on for
/// this shared, untrusted engine.
fn archive_engine_config() -> Config {
    let mut config = Config::new();
    config.epoch_interruption(true);
    config.wasm_simd(true);
    config.wasm_relaxed_simd(true);
    // Wasmtime 49 enabled this proposal by default. Preserve the Wasmtime 48
    // guest feature surface until plugins explicitly require it.
    config.wasm_wide_arithmetic(false);
    // Components use Wasmtime's cooperative async path for guest-directed
    // outbound HTTP fanout. This does not enable Wasm threads.
    config.wasm_component_model(true);
    config.wasm_component_model_async(true);
    // Pin the safety-relevant posture to Wasmtime's current defaults so a
    // future bump cannot silently weaken it. Component guest async work uses
    // Wasmtime's cooperative scheduler; it does not enable guest threads.
    config.max_wasm_stack(512 * 1024); // 512 KiB wasm stack bound (wasmtime default).
    config.guard_before_linear_memory(true); // OOB guard page before linear memory.
    config.native_unwind_info(true); // Keep native unwind info for trap/backtrace fidelity.
    config.cache(Some(configured_cache()));
    config
}

#[cfg(test)]
fn initialize_wasm_runtime_for_tests() {
    if WASM_RUNTIME_CONFIG.get().is_some() {
        return;
    }
    // Unit tests also run in independent test processes under Nextest. The
    // shared cache lives under the build directory, not the system temp dir,
    // which macOS clears on reboot; CI points the root at a restored cache.
    let root = match std::env::var_os("SCRYER_WASMTIME_TEST_CACHE_ROOT") {
        Some(root) if !root.is_empty() => PathBuf::from(root),
        _ => PathBuf::from(env!("OUT_DIR")),
    };
    let cache_dir = root.join("scryer-wasmtime-test-cache");
    initialize_wasm_runtime_at(&cache_dir).expect("test Wasmtime cache must initialize");
}

/// Translate a wall-clock timeout into an epoch-tick deadline for
/// `Store::set_epoch_deadline`. Always at least one tick so a zero/short budget
/// still terminates a wedged guest.
pub(crate) fn deadline_ticks(timeout: Duration) -> u64 {
    let tick = EPOCH_TICK.as_millis().max(1);
    let budget = timeout.as_millis();
    budget.div_ceil(tick).max(1) as u64
}

/// Spawn the single background epoch ticker for `engine`. Detached daemon
/// thread: it holds only a cheap `Engine` clone (an `Arc`) and loops for the
/// life of the process.
fn spawn_epoch_ticker(engine: Engine) {
    std::thread::Builder::new()
        .name("scryer-archive-epoch".to_string())
        .spawn(move || {
            loop {
                std::thread::sleep(EPOCH_TICK);
                engine.increment_epoch();
            }
        })
        .expect("spawn archive epoch ticker thread");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, OpenOptions};

    fn cache_for(directory: &Path) -> Cache {
        let mut config = CacheConfig::new();
        config.with_directory(directory.to_path_buf());
        Cache::new(config).expect("test Wasmtime cache must initialize")
    }

    fn is_stats_file(path: &Path) -> bool {
        path.extension()
            .is_some_and(|extension| extension == "stats")
    }

    /// Every regular file under a Wasmtime cache directory that `keep` accepts.
    fn cache_files(directory: &Path, keep: fn(&Path) -> bool) -> Vec<std::path::PathBuf> {
        let mut found = Vec::new();
        let mut pending = vec![directory.to_path_buf()];
        while let Some(next) = pending.pop() {
            for entry in fs::read_dir(&next).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path);
                } else if keep(&path) {
                    found.push(path);
                }
            }
        }
        found
    }

    fn engine_with_cache(cache: Cache) -> Engine {
        let mut config = Config::new();
        config.cache(Some(cache));
        Engine::new(&config).expect("test engine must initialize")
    }

    #[test]
    fn engine_rejects_undeclared_wide_arithmetic() {
        initialize_wasm_runtime_for_tests();
        let wasm = wat::parse_str(
            "(module (func (param i64 i64) (result i64 i64)
                local.get 0 local.get 1 i64.mul_wide_u))",
        )
        .expect("wide arithmetic probe must assemble");
        let mut config = archive_engine_config();
        let engine = Engine::new(&config).expect("plugin engine must build");
        assert!(wasmtime::Module::from_binary(&engine, &wasm).is_err());

        config.wasm_wide_arithmetic(true);
        let enabled = Engine::new(&config).expect("probe engine must build");
        wasmtime::Module::from_binary(&enabled, &wasm)
            .expect("probe must be valid when wide arithmetic is enabled");
    }

    #[test]
    fn engine_config_is_accepted_by_wasmtime() {
        // Proves the pinned, minimized feature surface still yields a valid
        // Engine on the resolved Wasmtime version.
        initialize_wasm_runtime_for_tests();
        Engine::new(&archive_engine_config()).expect("archive engine config must build");
    }

    #[test]
    fn cache_directory_probe_requires_read_write_access() {
        let temp = tempfile::tempdir().expect("temporary directory");
        let unrelated = temp.path().join("unrelated");
        fs::write(&unrelated, b"keep").unwrap();
        probe_cache_directory(temp.path()).expect("writable directory must pass probe");
        assert_eq!(fs::read(&unrelated).unwrap(), b"keep");
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);

        let file = temp.path().join("not-a-directory");
        fs::write(&file, b"file").expect("test file");
        assert!(probe_cache_directory(&file).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn cache_probe_survives_cleanup_unlink_before_readback() {
        let temp = tempfile::tempdir().unwrap();
        let probe = temp.path().join("probe");
        let unrelated = temp.path().join("unrelated");
        fs::write(&unrelated, b"keep").unwrap();
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&probe)
            .unwrap();
        file.write_all(b"scryer-wasmtime-cache-probe").unwrap();
        file.sync_all().unwrap();
        // Deterministically reproduce another process's cache cleanup.
        fs::remove_file(&probe).unwrap();
        finish_cache_probe(file.into(), &probe).expect("unlinked open probe remains readable");
        assert_eq!(fs::read(&unrelated).unwrap(), b"keep");
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    }

    #[test]
    fn cache_probe_does_not_hide_read_errors() {
        let temp = tempfile::tempdir().unwrap();
        let probe = temp.path().join("probe");
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&probe)
            .unwrap();
        file.write_all(b"keep").unwrap();
        let error = finish_cache_probe(file.into(), &probe).unwrap_err();
        assert!(error.contains("failed to read Wasmtime cache probe"));
        assert_eq!(fs::read(&probe).unwrap(), b"keep");
    }

    #[test]
    fn cache_probe_does_not_hide_cleanup_errors_or_remove_directories() {
        let temp = tempfile::tempdir().unwrap();
        let unrelated = temp.path().join("unrelated");
        fs::write(&unrelated, b"keep").unwrap();
        let file = tempfile::tempfile().unwrap();
        let error = finish_cache_probe(file.into(), temp.path()).unwrap_err();
        assert!(error.contains("failed to remove Wasmtime cache probe"));
        assert_eq!(fs::read(&unrelated).unwrap(), b"keep");
    }

    #[test]
    fn wasmtime_cache_reuses_compiled_module_with_a_new_engine() {
        let temp = tempfile::tempdir().expect("temporary directory");
        let wasm = wat::parse_str("(module (func (export \"entry\")))").expect("WAT must parse");

        let writer_cache = cache_for(temp.path());
        let writer_engine = engine_with_cache(writer_cache.clone());
        wasmtime::Module::from_binary(&writer_engine, &wasm).expect("first module must compile");
        assert!(writer_cache.cache_misses() >= 1);

        let reader_cache = cache_for(temp.path());
        let reader_engine = engine_with_cache(reader_cache.clone());
        wasmtime::Module::from_binary(&reader_engine, &wasm).expect("cached module must load");
        assert_eq!(reader_cache.cache_hits(), 1);
        assert_eq!(reader_cache.cache_misses(), 0);
    }

    #[test]
    fn deadline_ticks_rounds_up_and_has_floor() {
        assert_eq!(deadline_ticks(Duration::from_millis(0)), 1);
        assert_eq!(deadline_ticks(Duration::from_millis(1)), 1);
        assert_eq!(deadline_ticks(EPOCH_TICK), 1);
        assert_eq!(deadline_ticks(EPOCH_TICK * 2), 2);
        // 1-hour archive budget at a 100ms tick.
        assert_eq!(deadline_ticks(Duration::from_hours(1)), 36_000);
    }

    #[test]
    fn expired_same_pid_cleanup_lock_does_not_prevent_cache_reuse() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().to_path_buf();
        let lock_path = directory.join(format!(".cleanup.wip-{}", std::process::id()));
        let lock = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock_path)
            .unwrap();
        let old_time = std::time::SystemTime::UNIX_EPOCH + Duration::from_hours(1);
        lock.set_times(std::fs::FileTimes::new().set_modified(old_time))
            .unwrap();
        drop(lock);
        reclaim_expired_cleanup_marker(
            &directory,
            std::process::id(),
            std::time::SystemTime::now(),
            CacheConfig::new().cleanup_interval(),
        )
        .unwrap();
        assert!(!lock_path.exists());
        let wasm = wat::parse_str("(module (func (export \"entry\")))").unwrap();
        let writer_cache = cache_for(&directory);
        let writer_engine = engine_with_cache(writer_cache.clone());
        wasmtime::Module::from_binary(&writer_engine, &wasm).unwrap();
        assert!(writer_cache.cache_misses() >= 1);
        let reader_cache = cache_for(&directory);
        let reader_engine = engine_with_cache(reader_cache.clone());
        wasmtime::Module::from_binary(&reader_engine, &wasm).unwrap();
        assert_eq!(reader_cache.cache_hits(), 1);
        assert_eq!(reader_cache.cache_misses(), 0);
        // The writer's cache worker handles its events one at a time, in order.
        // Queue a second update behind the first by compiling a module the cache
        // has not seen; once that module's `.stats` file exists, the worker has
        // finished the first update, including its cleanup-lock attempt.
        let known_entries = cache_files(&directory, |path| !is_stats_file(path));
        let sentinel = wat::parse_str("(module (func (export \"sentinel\")))").unwrap();
        wasmtime::Module::from_binary(&writer_engine, &sentinel).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while !cache_files(&directory, is_stats_file).iter().any(|stats| {
            !known_entries.contains(
                &stats.with_file_name(stats.file_stem().expect("a stats file has a stem")),
            )
        }) {
            assert!(
                std::time::Instant::now() < deadline,
                "the writer's cache worker never recorded the sentinel module"
            );
            std::thread::yield_now();
        }
        assert!(fs::metadata(&lock_path).unwrap().modified().unwrap() > old_time);
    }

    #[test]
    fn cleanup_marker_recovery_preserves_unrelated_and_unexpired_entries() {
        let temp = tempfile::tempdir().unwrap();
        let now = std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(10_000);
        let interval = Duration::from_secs(100);
        let marker = temp.path().join(".cleanup.wip-1");
        let other_pid = temp.path().join(".cleanup.wip-2");
        let module = temp.path().join("module");
        fs::write(&other_pid, b"").unwrap();
        fs::write(&module, b"compiled module").unwrap();
        for (contents, age, expected_removed) in [
            (b"".as_slice(), 101, true),
            (b"".as_slice(), 100, false),
            (b"".as_slice(), 0, false),
            (b"".as_slice(), -100, false),
            (b"not a marker".as_slice(), 101, false),
        ] {
            fs::write(&marker, contents).unwrap();
            let modified = if age < 0 {
                now + Duration::from_secs((-age) as u64)
            } else {
                now - Duration::from_secs(age as u64)
            };
            OpenOptions::new()
                .write(true)
                .open(&marker)
                .unwrap()
                .set_times(fs::FileTimes::new().set_modified(modified))
                .unwrap();
            reclaim_expired_cleanup_marker(temp.path(), 1, now, interval).unwrap();
            assert_eq!(!marker.exists(), expected_removed);
            assert!(other_pid.exists());
            assert_eq!(fs::read(&module).unwrap(), b"compiled module");
        }
        fs::remove_file(&marker).unwrap();
        fs::create_dir(&marker).unwrap();
        reclaim_expired_cleanup_marker(temp.path(), 1, now, interval).unwrap();
        assert!(marker.is_dir());
        assert!(reclaim_expired_cleanup_marker(&module, 1, now, interval).is_err());
    }

    #[test]
    fn cleanup_marker_recovery_handles_concurrent_calls_and_repeated_expiry() {
        let temp = tempfile::tempdir().unwrap();
        let marker = temp.path().join(".cleanup.wip-1");
        let interval = Duration::from_secs(100);
        let now = std::time::SystemTime::UNIX_EPOCH + Duration::from_secs(10_000);
        for _ in 0..2 {
            fs::write(&marker, b"").unwrap();
            OpenOptions::new()
                .write(true)
                .open(&marker)
                .unwrap()
                .set_times(fs::FileTimes::new().set_modified(now))
                .unwrap();
            for (check_at, should_exist) in [(now, true), (now + interval * 2, false)] {
                std::thread::scope(|scope| {
                    let mut calls = Vec::new();
                    for _ in 0..8 {
                        let directory = temp.path();
                        calls.push(scope.spawn(move || {
                            reclaim_expired_cleanup_marker(directory, 1, check_at, interval)
                        }));
                    }
                    for call in calls {
                        call.join().unwrap().unwrap();
                    }
                });
                assert_eq!(marker.exists(), should_exist);
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn cleanup_marker_recovery_preserves_symlinks() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("keep");
        fs::write(&target, b"").unwrap();
        let marker = temp.path().join(".cleanup.wip-1");
        std::os::unix::fs::symlink(&target, &marker).unwrap();
        reclaim_expired_cleanup_marker(
            temp.path(),
            1,
            std::time::SystemTime::now() + Duration::from_secs(100),
            Duration::ZERO,
        )
        .unwrap();
        assert!(
            fs::symlink_metadata(marker)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(target.exists());
    }

    #[test]
    fn shared_engine_is_stable() {
        let a = shared_engine();
        let b = shared_engine();
        assert!(std::ptr::eq(a, b));

        let async_a = shared_async_engine();
        let async_b = shared_async_engine();
        assert!(std::ptr::eq(async_a, async_b));
        assert!(!std::ptr::eq(a, async_a));
    }
}
