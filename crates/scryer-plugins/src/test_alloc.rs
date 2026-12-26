//! Test-only global allocator that tracks the bytes held by allocations made
//! on the calling thread, so a test can bound what one call holds at its peak
//! while other tests run on other threads of the same process.
//!
//! The process-wide counters beside them serve the ignored measurement tests,
//! whose work crosses threads and which run alone in their own process.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicIsize, Ordering};

static PROCESS_LIVE: AtomicIsize = AtomicIsize::new(0);
static PROCESS_PEAK: AtomicIsize = AtomicIsize::new(0);

thread_local! {
    static LIVE: Cell<isize> = const { Cell::new(0) };
    static PEAK: Cell<isize> = const { Cell::new(0) };
}

struct TrackingAlloc;

fn grew(bytes: usize) {
    let bytes = isize::try_from(bytes).unwrap_or(isize::MAX);
    let process = PROCESS_LIVE.fetch_add(bytes, Ordering::Relaxed) + bytes;
    PROCESS_PEAK.fetch_max(process, Ordering::Relaxed);
    // `try_with`: the counters may already be gone while the thread exits.
    let _ = LIVE.try_with(|live| {
        let now = live.get().saturating_add(bytes);
        live.set(now);
        let _ = PEAK.try_with(|peak| peak.set(peak.get().max(now)));
    });
}

fn shrank(bytes: usize) {
    let bytes = isize::try_from(bytes).unwrap_or(isize::MAX);
    PROCESS_LIVE.fetch_sub(bytes, Ordering::Relaxed);
    let _ = LIVE.try_with(|live| live.set(live.get().saturating_sub(bytes)));
}

// SAFETY: every call is forwarded unchanged to `System`; only thread-local
// counters that allocate nothing are added.
unsafe impl GlobalAlloc for TrackingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: forwarded with the caller's layout.
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            grew(layout.size());
        }
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: forwarded with the caller's layout.
        let ptr = unsafe { System.alloc_zeroed(layout) };
        if !ptr.is_null() {
            grew(layout.size());
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        shrank(layout.size());
        // SAFETY: forwarded with the caller's pointer and layout.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // Counted as the copy a moving reallocation is: both blocks at once.
        grew(new_size);
        // SAFETY: forwarded with the caller's pointer, layout and size.
        let moved = unsafe { System.realloc(ptr, layout, new_size) };
        if moved.is_null() {
            shrank(new_size);
        } else {
            shrank(layout.size());
        }
        moved
    }
}

#[global_allocator]
static ALLOCATOR: TrackingAlloc = TrackingAlloc;

/// Bytes this thread's allocations hold now; frees of blocks another thread
/// allocated count here too, so only differences are meaningful.
pub(crate) fn live_bytes() -> isize {
    LIVE.with(Cell::get)
}

/// Start a new peak at what this thread holds now.
pub(crate) fn reset_peak() {
    let live = live_bytes();
    PEAK.with(|peak| peak.set(live));
}

/// The most this thread has held since [`reset_peak`].
pub(crate) fn peak_bytes() -> isize {
    PEAK.with(Cell::get)
}

/// Bytes the whole process holds now.
pub(crate) fn process_live_bytes() -> isize {
    PROCESS_LIVE.load(Ordering::Relaxed)
}

/// Start a new process-wide peak at what the process holds now.
pub(crate) fn reset_process_peak() {
    PROCESS_PEAK.store(process_live_bytes(), Ordering::Relaxed);
}

/// The most the process has held since [`reset_process_peak`].
pub(crate) fn process_peak_bytes() -> isize {
    PROCESS_PEAK.load(Ordering::Relaxed)
}
