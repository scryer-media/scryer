//! Peak heap while streaming an array does not grow with its length.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use scryer_codec::json::{Limits, array_items, array_items_at};
use serde::Deserialize;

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

#[derive(Deserialize)]
struct Row<'a> {
    id: u64,
    name: &'a str,
    #[allow(dead_code)]
    tags: Vec<&'a str>,
}

fn body(rows: usize, wrapped: bool) -> String {
    let mut text = String::from(if wrapped {
        r#"{"ok":true,"result":["#
    } else {
        "["
    });
    for index in 0..rows {
        if index > 0 {
            text.push(',');
        }
        text.push_str(&format!(
            r#"{{"id":{index},"name":"row {index}","tags":["a","b"],"skip":{{"x":[1,2,3]}}}}"#
        ));
    }
    text.push(']');
    if wrapped {
        text.push_str(r#","after":null}"#);
    }
    text
}

/// Bytes allocated at the peak of streaming `text`, above what was live
/// before, and the sum of the ids read.
fn peak_while_streaming(text: &str, wrapped: bool) -> (usize, u64) {
    let before = CURRENT.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    let mut sum = 0;
    let mut names = 0;
    if wrapped {
        for row in array_items_at::<Row<'_>>(text.as_bytes(), &["result"], Limits::DEFAULT).unwrap()
        {
            let row = row.unwrap();
            sum += row.id;
            names += row.name.len();
        }
    } else {
        for row in array_items::<Row<'_>>(text.as_bytes(), Limits::DEFAULT).unwrap() {
            let row = row.unwrap();
            sum += row.id;
            names += row.name.len();
        }
    }
    assert!(names > 0);
    (PEAK.load(Ordering::SeqCst) - before, sum)
}

#[test]
fn peak_heap_stays_flat_as_the_array_grows() {
    for wrapped in [false, true] {
        let small_body = body(1_000, wrapped);
        let large_body = body(100_000, wrapped);
        let (small, small_sum) = peak_while_streaming(&small_body, wrapped);
        let (large, large_sum) = peak_while_streaming(&large_body, wrapped);
        assert_eq!(small_sum, 999 * 1_000 / 2);
        assert_eq!(large_sum, 99_999 * 100_000 / 2);
        // The large body is 100 times the small one. Its peak may differ only
        // by allocator noise, far below even one per-element allocation for
        // every hundredth element.
        assert!(
            large <= small + 1_024,
            "wrapped={wrapped}: peak {small} bytes for 1,000 rows, {large} for 100,000"
        );
        eprintln!("wrapped={wrapped}: peak {small} bytes for 1,000 rows, {large} for 100,000");
    }
}
