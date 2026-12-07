//! A global allocator that counts the heap one thread holds live, or every
//! thread of the process, for the peak-heap figures of the measurement
//! tests and the resize harness. Not part of the library: it is the
//! harness binary's module, and the test build includes it by path.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

pub(super) struct Counting;

thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
}

static CURRENT: AtomicIsize = AtomicIsize::new(0);
static PEAK: AtomicIsize = AtomicIsize::new(0);
static EVERY_THREAD: AtomicBool = AtomicBool::new(false);

fn tracking() -> bool {
    EVERY_THREAD.load(Ordering::Relaxed) || TRACKING.try_with(Cell::get).unwrap_or(false)
}

fn add(delta: isize) {
    if tracking() {
        let now = CURRENT.fetch_add(delta, Ordering::Relaxed) + delta;
        PEAK.fetch_max(now, Ordering::Relaxed);
    }
}

// SAFETY: every call is forwarded to `System` unchanged; the counters
// only observe sizes.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            add(layout.size() as isize);
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            add(layout.size() as isize);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        add(-(layout.size() as isize));
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new = unsafe { System.realloc(ptr, layout, new_size) };
        if !new.is_null() {
            add(new_size as isize - layout.size() as isize);
        }
        new
    }
}

/// `run`'s result and the most heap it held live at once on this
/// thread, counted from zero at the start (memory freed that was
/// allocated before the start counts negative).
pub(super) fn peak<T>(run: impl FnOnce() -> T) -> (T, usize) {
    CURRENT.store(0, Ordering::Relaxed);
    PEAK.store(0, Ordering::Relaxed);
    TRACKING.with(|t| t.set(true));
    let out = run();
    TRACKING.with(|t| t.set(false));
    (out, PEAK.load(Ordering::Relaxed).max(0) as usize)
}

/// `run`'s result and the most heap every thread of the process held live
/// at once while it ran, counted from zero at the start. For work that
/// runs on a pool; meaningful only when nothing else in the process
/// allocates meanwhile, so run such a bench alone.
#[allow(dead_code, reason = "only the multi-threaded benches use it")]
pub(super) fn peak_every_thread<T>(run: impl FnOnce() -> T) -> (T, usize) {
    CURRENT.store(0, Ordering::Relaxed);
    PEAK.store(0, Ordering::Relaxed);
    EVERY_THREAD.store(true, Ordering::Relaxed);
    let out = run();
    EVERY_THREAD.store(false, Ordering::Relaxed);
    (out, PEAK.load(Ordering::Relaxed).max(0) as usize)
}
