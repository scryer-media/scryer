//! What the test component of every plugin family shares.
//!
//! Each file in `examples/` is one component. They use WASI only through the
//! standard library, so the same source is built for every WASI target and
//! imports the interfaces of that target's generation.

pub mod archive;
pub mod search;

use std::collections::HashMap;
use std::ffi::{CString, c_char, c_int};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use scryer_plugin_sdk::{PluginDescriptor, ProviderDescriptor};

/// The descriptor of the fixture `id`.
pub fn descriptor(id: &str, name: &str, provider: ProviderDescriptor) -> PluginDescriptor {
    PluginDescriptor {
        settings: Vec::new(),
        id: id.to_string(),
        name: name.to_string(),
        version: "1.0.0".to_string(),
        sdk_version: scryer_plugin_sdk::SDK_VERSION.to_string(),
        sdk_constraint: scryer_plugin_sdk::current_sdk_constraint(),
        socket_permissions: Vec::new(),
        provider,
    }
}

/// The reply to `describe`. It also writes to both output streams, from an
/// export that is not `async`.
pub fn describe(descriptor: &PluginDescriptor) -> Vec<u8> {
    println!("describing {}", descriptor.id);
    eprintln!("describing {}", descriptor.id);
    serde_json::to_vec(descriptor).expect("fixture descriptor serializes")
}

/// Use the clocks, the random source, the output streams and a file in the
/// scratch folder. The answer is what the file held at the end.
pub fn probe(family: &str) -> io::Result<String> {
    let started = Instant::now();
    println!("probing {family}");
    eprintln!("probing {family}");
    if SystemTime::now().duration_since(UNIX_EPOCH).is_err() {
        return Err(io::Error::other("the wall clock is before 1970"));
    }
    // The hasher is seeded from the random source.
    let seeded = HashMap::from([(family, 1)]);
    if seeded.get(family) != Some(&1) {
        return Err(io::Error::other("the map lost its entry"));
    }

    let scratch = std::env::var("TMPDIR").map_err(io::Error::other)?;
    let folder = Path::new(&scratch).join("probe");
    fs::create_dir(&folder)?;
    let first = folder.join("first");
    let second = folder.join("second");
    fs::write(&first, format!("{family}:written"))?;
    OpenOptions::new()
        .append(true)
        .open(&first)?
        .write_all(b"+appended")?;
    fs::rename(&first, &second)?;
    let held = fs::read_to_string(&second)?;
    if fs::metadata(&second)?.len() != held.len() as u64 || fs::read_dir(&folder)?.count() != 1 {
        return Err(io::Error::other(
            "the folder does not hold what was written",
        ));
    }
    if started.elapsed().as_secs() > 3600 {
        return Err(io::Error::other("the monotonic clock jumped"));
    }
    Ok(held)
}

/// The word in a request that makes a guest wait on a clock for a day.
pub const WAIT: &str = "wait";

pub fn wait_a_day() {
    std::thread::sleep(Duration::from_secs(86_400));
}

fn fill(file: &mut fs::File, bytes: usize) -> io::Result<()> {
    file.write_all(&vec![b'x'; bytes])
}

/// The standard library has no stable way to make one on WASI.
fn symlink(target: &str, link: &Path) -> io::Result<()> {
    unsafe extern "C" {
        #[link_name = "symlink"]
        fn c_symlink(target: *const c_char, link: *const c_char) -> c_int;
    }
    let target = CString::new(target)?;
    let link = CString::new(link.to_string_lossy().as_bytes())?;
    // SAFETY: both are strings with their terminator that outlive the call.
    if unsafe { c_symlink(target.as_ptr(), link.as_ptr()) } == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

fn run_step(output: &Path, step: &str) -> io::Result<()> {
    let words = step.split_whitespace().collect::<Vec<_>>();
    // An absolute path replaces the folder it is joined to.
    let path = |name: &str| -> PathBuf { output.join(name) };
    let bytes = |count: &str| count.parse::<usize>().map_err(io::Error::other);
    match words.as_slice() {
        ["write", name, count] => fill(&mut fs::File::create(path(name))?, bytes(count)?),
        ["append", name, count] => fill(
            &mut OpenOptions::new().append(true).open(path(name))?,
            bytes(count)?,
        ),
        ["overwrite", name, count] => fill(
            &mut OpenOptions::new().write(true).open(path(name))?,
            bytes(count)?,
        ),
        ["resize", name, count] => OpenOptions::new()
            .write(true)
            .open(path(name))?
            .set_len(bytes(count)? as u64),
        ["folder", name] => fs::create_dir(path(name)),
        ["rename", from, to] => fs::rename(path(from), path(to)),
        ["link", from, to] => fs::hard_link(path(from), path(to)),
        ["symlink", target, name] => symlink(target, &path(name)),
        ["wait", seconds] => {
            std::thread::sleep(Duration::from_secs(bytes(seconds)? as u64));
            Ok(())
        }
        ["spin"] => loop {
            std::hint::black_box(());
        },
        ["hold", count] => {
            std::hint::black_box(vec![1u8; bytes(count)?]);
            Ok(())
        }
        _ => Err(io::ErrorKind::InvalidInput.into()),
    }
}

/// Run `steps`, one per line, on `folder`, or on the scratch folder for a path
/// that starts with `/tmp/`. The first that fails ends the run.
///
/// - `write <path> <bytes>` creates or replaces a file
/// - `append <path> <bytes>` adds to the end of a file
/// - `overwrite <path> <bytes>` writes from the start of an existing file
/// - `resize <path> <bytes>` sets the size of a file
/// - `folder <path>` creates a folder
/// - `rename <path> <path>` and `link <path> <path>`
/// - `symlink <target> <path>`, with the target as it is written
/// - `wait <seconds>` sleeps, and `spin` never ends
/// - `hold <bytes>` fills that much memory
pub fn run_steps(folder: &Path, steps: &str) -> io::Result<()> {
    steps.lines().try_for_each(|step| run_step(folder, step))
}
