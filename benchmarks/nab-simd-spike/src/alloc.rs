//! Counting global allocator (enabled with `--features count`).
//! Ported from the earlier experiment's `src/alloc.rs`.
use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

#[allow(dead_code)]
struct Count;

#[cfg(feature = "count")]
#[global_allocator]
static ALLOC: Count = Count;

static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
static LIVE: AtomicUsize = AtomicUsize::new(0);
static START: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

#[allow(dead_code)]
fn add(n: usize) {
    CALLS.fetch_add(1, Relaxed);
    BYTES.fetch_add(n, Relaxed);
    PEAK.fetch_max(LIVE.fetch_add(n, Relaxed) + n, Relaxed);
}

// SAFETY: every call passes the caller's pointer and layout through to
// `System` unchanged; the counters are touched only with atomics, which do
// not allocate.
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: valid layout supplied by the GlobalAlloc caller.
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            add(l.size())
        }
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        // SAFETY: valid layout supplied by the GlobalAlloc caller.
        let p = unsafe { System.alloc_zeroed(l) };
        if !p.is_null() {
            add(l.size())
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size(), Relaxed);
        // SAFETY: p came from System with layout l.
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        // SAFETY: caller upholds the GlobalAlloc realloc contract.
        let q = unsafe { System.realloc(p, l, n) };
        if !q.is_null() {
            LIVE.fetch_sub(l.size(), Relaxed);
            add(n)
        }
        q
    }
}

pub fn enabled() -> bool {
    cfg!(feature = "count")
}

pub fn reset() {
    let v = LIVE.load(Relaxed);
    START.store(v, Relaxed);
    PEAK.store(v, Relaxed);
    CALLS.store(0, Relaxed);
    BYTES.store(0, Relaxed);
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Metrics {
    pub calls: usize,
    pub bytes: usize,
    pub peak: usize,
    pub live: isize,
}

pub fn metrics() -> Metrics {
    let b = START.load(Relaxed);
    Metrics {
        calls: CALLS.load(Relaxed),
        bytes: BYTES.load(Relaxed),
        peak: PEAK.load(Relaxed).saturating_sub(b),
        live: LIVE.load(Relaxed) as isize - b as isize,
    }
}
