//! Peak heap while encoding a request with one 40 MB string.
// The plain `sonic-rs` encoder is measured beside the codec's own.
#![allow(clippy::disallowed_methods)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use scryer_codec::json;
use serde::Serialize;

struct Counting;

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: forwards every call to the system allocator unchanged and only
// updates two counters on the side.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: same contract as the caller's.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            let now = CURRENT.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
            PEAK.fetch_max(now, Ordering::SeqCst);
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: same contract as the caller's.
        unsafe { System.dealloc(pointer, layout) };
        CURRENT.fetch_sub(layout.size(), Ordering::SeqCst);
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[derive(Serialize)]
struct Request<'a> {
    name: &'a str,
    payload: &'a str,
}

/// Bytes allocated at the peak of `encode`, above what was live before.
fn peak_of<T>(encode: impl FnOnce() -> T) -> (usize, T) {
    let before = CURRENT.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let output = encode();
    (PEAK.load(Ordering::SeqCst) - before, output)
}

#[test]
#[ignore = "measurement: reports peak heap, gates on nothing"]
fn report_peak_for_a_40_mb_string() {
    let payload = "QUJD".repeat(10_000_000);
    let request = Request {
        name: "fixture.nzb",
        payload: &payload,
    };
    let (plain, expected) = peak_of(|| sonic_rs::to_vec(&request).unwrap());
    let (vec, encoded) = peak_of(|| json::to_vec(&request).unwrap());
    assert!(encoded == expected);
    let (plain_writer, ()) = peak_of(|| {
        sonic_rs::to_writer(
            sonic_rs::writer::BufferedWriter::new(std::io::sink()),
            &request,
        )
        .unwrap()
    });
    let (writer, ()) = peak_of(|| json::to_writer(std::io::sink(), &request).unwrap());
    eprintln!("payload {} bytes", payload.len());
    eprintln!("to_vec: before {plain} bytes, after {vec} bytes");
    eprintln!("to_writer: before {plain_writer} bytes, after {writer} bytes");
}
