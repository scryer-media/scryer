use std::{alloc::{GlobalAlloc,Layout,System},sync::atomic::{AtomicUsize,Ordering::Relaxed}};
struct Count;
#[global_allocator]
static ALLOC:Count=Count;
static CALLS:AtomicUsize=AtomicUsize::new(0);
static BYTES:AtomicUsize=AtomicUsize::new(0);
static LIVE:AtomicUsize=AtomicUsize::new(0);
static START:AtomicUsize=AtomicUsize::new(0);
static PEAK:AtomicUsize=AtomicUsize::new(0);
fn add(n:usize){
 CALLS.fetch_add(1,Relaxed);BYTES.fetch_add(n,Relaxed);
 PEAK.fetch_max(LIVE.fetch_add(n,Relaxed)+n,Relaxed);
}
// SAFETY: pass the original pointer and layout through to System unchanged.
// Only non-allocating atomic operations touch the counters.
unsafe impl GlobalAlloc for Count{
 unsafe fn alloc(&self,l:Layout)->*mut u8{
 // SAFETY: valid layout supplied by the GlobalAlloc caller.
 let p=unsafe{System.alloc(l)};if !p.is_null(){add(l.size())}p
 }
 unsafe fn alloc_zeroed(&self,l:Layout)->*mut u8{
 // SAFETY: valid layout supplied by the GlobalAlloc caller.
 let p=unsafe{System.alloc_zeroed(l)};if !p.is_null(){add(l.size())}p
 }
 unsafe fn dealloc(&self,p:*mut u8,l:Layout){
 LIVE.fetch_sub(l.size(),Relaxed);
 // SAFETY: p came from System with layout l.
 unsafe{System.dealloc(p,l)}
 }
 unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8{
 // SAFETY: caller upholds the GlobalAlloc realloc contract.
 let q=unsafe{System.realloc(p,l,n)};
 if !q.is_null(){LIVE.fetch_sub(l.size(),Relaxed);add(n)}q
 }
}
pub fn reset(){let v=LIVE.load(Relaxed);START.store(v,Relaxed);PEAK.store(v,Relaxed);CALLS.store(0,Relaxed);BYTES.store(0,Relaxed)}
pub fn metrics()->[usize;4]{let b=START.load(Relaxed);[CALLS.load(Relaxed),BYTES.load(Relaxed),PEAK.load(Relaxed)-b,LIVE.load(Relaxed)-b]}
