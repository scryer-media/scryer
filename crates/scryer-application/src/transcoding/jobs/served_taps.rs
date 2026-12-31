//! The source bytes served to a run's encoder, kept so the join can check
//! the tracks the run copied.
//!
//! A run whose encoder reads the source through Scryer (the worker link or
//! an SSH forward) is tapped: each range served is handed to the run's
//! [`ServedTap`] on a thread of its own, through a queue the serving side
//! never waits on. The queue is bounded by bytes: [`QUEUE_BYTES`] per tap
//! and [`ALL_QUEUES_BYTES`] for every tap together. A range that would pass
//! either bound, or a tap that stops, ends the tapping of that run: it is
//! logged once and the run's copies are not compared. A run that reads the
//! source directly is never tapped.
//!
//! One tap per job, for its latest run; at most [`MAX_TAPS`] at once, the
//! oldest dropped first. A job's tap ends when its run ends: at the join,
//! or when the job is requeued, paused or ended without one.
//!
//! At most, the taps hold [`ALL_QUEUES_BYTES`] of queued ranges, and each
//! tap its own state ([`ServedOptions`]): 16 MiB held ahead, one element of
//! up to 64 MiB, and up to 262,144 spans of about 100 bytes each.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::JoinHandle;

use scryer_transcode_link::join::{JoinLimits, ServedOptions, ServedPackets, ServedTap};

use super::TranscodeSource;

/// Most runs tapped at once.
pub const MAX_TAPS: usize = 8;
/// Bytes of served ranges waiting for one tap's thread: 32 MiB.
pub const QUEUE_BYTES: u64 = 32 << 20;
/// Bytes of served ranges waiting for every tap's thread: 128 MiB.
pub const ALL_QUEUES_BYTES: u64 = 128 << 20;

/// One served range's bytes, as the serving side holds them.
type Piece = Box<dyn AsRef<[u8]> + Send>;

/// What a tap's feeder and its thread share.
#[derive(Default)]
struct Queue {
    /// Bytes handed over and not yet read.
    bytes: AtomicU64,
    /// Tapping ended early: the thread drops what it is handed.
    abandoned: AtomicBool,
}

struct Tapping {
    run: u32,
    begun: u64,
    tx: Option<Sender<(u64, Piece)>>,
    queue: Arc<Queue>,
    worker: Option<JoinHandle<Option<ServedPackets>>>,
}

impl Tapping {
    fn abandon(&mut self, job_id: &str, why: &str) {
        if !self.queue.abandoned.swap(true, Ordering::Relaxed) {
            tracing::info!(
                job_id,
                run = self.run,
                why,
                "stopped checking the copied tracks"
            );
        }
        self.tx = None;
    }
}

impl Drop for Tapping {
    fn drop(&mut self) {
        // Its thread drops what is still queued, then ends.
        self.queue.abandoned.store(true, Ordering::Relaxed);
    }
}

#[derive(Default)]
struct Inner {
    taps: HashMap<String, Tapping>,
    begun: u64,
}

/// The taps of the runs being served.
#[derive(Default)]
pub struct ServedTaps {
    inner: Mutex<Inner>,
    /// Bytes queued for every tap.
    queued: Arc<AtomicU64>,
}

impl ServedTaps {
    /// The process's taps.
    pub fn process() -> &'static ServedTaps {
        static TAPS: OnceLock<ServedTaps> = OnceLock::new();
        TAPS.get_or_init(ServedTaps::default)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    /// Start tapping `run` of `job_id`, whose source is served from
    /// `source`; any earlier run's tap of the job is dropped. A source of
    /// extents (a disc title) is not tapped.
    pub fn begin(&self, job_id: &str, run: u32, source: &TranscodeSource) {
        let TranscodeSource::File { size, .. } = source else {
            self.drop_job(job_id);
            return;
        };
        let size = *size;
        let (tx, rx) = mpsc::channel::<(u64, Piece)>();
        let queue = Arc::new(Queue::default());
        let shared = Arc::clone(&queue);
        let all = Arc::clone(&self.queued);
        let job = job_id.to_string();
        let worker = std::thread::Builder::new()
            .name("served-tap".to_string())
            .spawn(move || {
                let mut tap =
                    ServedTap::matroska(size, &JoinLimits::default(), &ServedOptions::default());
                let mut stopped = None;
                for (offset, data) in rx {
                    let bytes = (*data).as_ref();
                    let len = bytes.len() as u64;
                    if stopped.is_none()
                        && !shared.abandoned.load(Ordering::Relaxed)
                        && let Err(why) = tap.feed(offset, bytes)
                    {
                        stopped = Some(why);
                    }
                    drop(data);
                    shared.bytes.fetch_sub(len, Ordering::Relaxed);
                    all.fetch_sub(len, Ordering::Relaxed);
                }
                if shared.abandoned.load(Ordering::Relaxed) {
                    return None;
                }
                match tap.finish() {
                    Ok(served) => Some(served),
                    Err(why) => {
                        tracing::info!(
                            job_id = job,
                            run,
                            why = ?why,
                            "stopped checking the copied tracks"
                        );
                        None
                    }
                }
            });
        let Ok(worker) = worker else {
            self.drop_job(job_id);
            return;
        };
        let old = {
            let mut inner = self.lock();
            inner.begun += 1;
            let begun = inner.begun;
            let old = inner.taps.insert(
                job_id.to_string(),
                Tapping {
                    run,
                    begun,
                    tx: Some(tx),
                    queue,
                    worker: Some(worker),
                },
            );
            let mut evicted = Vec::new();
            while inner.taps.len() > MAX_TAPS {
                let Some(oldest) = inner
                    .taps
                    .iter()
                    .min_by_key(|(_, tapping)| tapping.begun)
                    .map(|(job, _)| job.clone())
                else {
                    break;
                };
                evicted.extend(inner.taps.remove(&oldest));
            }
            evicted.extend(old);
            evicted
        };
        // Their threads end once their queues close.
        drop(old);
    }

    /// Hand the tap of `job_id` the bytes served from `offset`. Never
    /// waits: a range that would pass the queue's bounds stops the tap.
    pub fn feed<D: AsRef<[u8]> + Send + 'static>(&self, job_id: &str, offset: u64, data: D) {
        let mut inner = self.lock();
        let Some(tapping) = inner.taps.get_mut(job_id) else {
            return;
        };
        let Some(tx) = tapping.tx.as_ref() else {
            return;
        };
        let len = data.as_ref().len() as u64;
        let queued = tapping.queue.bytes.load(Ordering::Relaxed);
        let all = self.queued.load(Ordering::Relaxed);
        if queued.saturating_add(len) > QUEUE_BYTES || all.saturating_add(len) > ALL_QUEUES_BYTES {
            tapping.abandon(job_id, "the check fell behind");
            return;
        }
        // Counted before it is sent, so the thread never takes off more
        // than was added.
        tapping.queue.bytes.fetch_add(len, Ordering::Relaxed);
        self.queued.fetch_add(len, Ordering::Relaxed);
        if tx.send((offset, Box::new(data))).is_err() {
            tapping.queue.bytes.fetch_sub(len, Ordering::Relaxed);
            self.queued.fetch_sub(len, Ordering::Relaxed);
            tapping.abandon(job_id, "the check stopped");
        }
    }

    /// What was served of `run` of `job_id`, and the end of its tap; `None`
    /// when the run was not tapped or its tapping ended early. Waits for
    /// the tap to read what it was handed: call it off the runtime.
    pub fn finish(&self, job_id: &str, run: u32) -> Option<ServedPackets> {
        let mut tapping = self.lock().taps.remove(job_id)?;
        if tapping.run != run {
            return None;
        }
        tapping.tx = None;
        tapping.worker.take()?.join().ok().flatten()
    }

    /// Stop tapping `job_id`: its run ended without a join.
    pub fn drop_job(&self, job_id: &str) {
        let removed = self.lock().taps.remove(job_id);
        drop(removed);
    }

    /// Bytes queued for every tap.
    #[cfg(test)]
    fn queued(&self) -> u64 {
        self.queued.load(Ordering::Relaxed)
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use std::path::PathBuf;

    use scryer_transcode_link::join::synth::{SynthFile, SynthPacket, SynthTrack, packet_bytes};

    use super::*;

    fn source() -> Vec<u8> {
        let file = SynthFile {
            tracks: vec![SynthTrack::video(1, 11), SynthTrack::opus(2, 12)],
            sized_segment: true,
            ..SynthFile::default()
        };
        let mut packets = Vec::new();
        for i in 0..100i64 {
            packets.push(SynthPacket::simple(
                1,
                i * 40,
                i % 25 == 0,
                packet_bytes(1, i as u64, 64),
            ));
            packets.push(SynthPacket::simple(
                2,
                i * 40,
                true,
                packet_bytes(2, i as u64, 64),
            ));
        }
        file.to_bytes(&packets)
    }

    fn file(bytes: &[u8]) -> TranscodeSource {
        TranscodeSource::File {
            path: PathBuf::from("/synthetic/source.mkv"),
            size: bytes.len() as u64,
        }
    }

    fn serve(taps: &ServedTaps, job: &str, bytes: &[u8]) {
        for (index, chunk) in bytes.chunks(4096).enumerate() {
            taps.feed(job, (index * 4096) as u64, chunk.to_vec());
        }
    }

    #[test]
    fn a_tapped_run_gives_what_was_served_once() {
        let taps = ServedTaps::default();
        let bytes = source();
        taps.begin("job-a", 2, &file(&bytes));
        serve(&taps, "job-a", &bytes);
        let served = taps.finish("job-a", 2).expect("served");
        assert_eq!(served.packets(1), 100);
        assert_eq!(served.packets(2), 100);
        assert!(taps.finish("job-a", 2).is_none());
    }

    #[test]
    fn a_run_that_was_not_tapped_gives_nothing() {
        let taps = ServedTaps::default();
        let bytes = source();
        // Run 1 was served through Scryer; run 2 read the file directly.
        taps.begin("job-b", 1, &file(&bytes));
        serve(&taps, "job-b", &bytes);
        assert!(taps.finish("job-b", 2).is_none());
        assert!(taps.finish("job-b", 1).is_none());
        // Bytes served for a job with no tap are ignored.
        serve(&taps, "job-c", &bytes);
        assert!(taps.finish("job-c", 1).is_none());
    }

    #[test]
    fn a_new_run_replaces_the_jobs_earlier_tap() {
        let taps = ServedTaps::default();
        let bytes = source();
        taps.begin("job-d", 1, &file(&bytes));
        serve(&taps, "job-d", &bytes[..bytes.len() / 2]);
        taps.begin("job-d", 2, &file(&bytes));
        let half = bytes.len() / 2;
        // Run 2 was served from the head, then from the middle on.
        serve(&taps, "job-d", &bytes[..1024]);
        for (index, chunk) in bytes[half..].chunks(4096).enumerate() {
            taps.feed("job-d", (half + index * 4096) as u64, chunk.to_vec());
        }
        let served = taps.finish("job-d", 2).expect("served");
        assert!(served.packets(2) > 0 && served.packets(2) < 100);
    }

    #[test]
    fn a_source_of_extents_is_not_tapped() {
        let taps = ServedTaps::default();
        let bytes = source();
        taps.begin("job-e", 1, &TranscodeSource::Extents(Vec::new()));
        serve(&taps, "job-e", &bytes);
        assert!(taps.finish("job-e", 1).is_none());
    }

    #[test]
    fn a_range_past_the_queues_bound_ends_the_tap() {
        let taps = ServedTaps::default();
        let bytes = source();
        taps.begin("job-f", 1, &file(&bytes));
        serve(&taps, "job-f", &bytes[..4096]);
        taps.feed("job-f", 4096, vec![0u8; QUEUE_BYTES as usize + 1]);
        serve(&taps, "job-f", &bytes);
        assert!(taps.finish("job-f", 1).is_none());
        assert_eq!(taps.queued(), 0, "what was queued is read off");
    }

    #[test]
    fn a_job_that_ends_without_a_join_drops_its_tap() {
        let taps = ServedTaps::default();
        let bytes = source();
        taps.begin("job-g", 1, &file(&bytes));
        serve(&taps, "job-g", &bytes);
        taps.drop_job("job-g");
        assert!(taps.finish("job-g", 1).is_none());
        serve(&taps, "job-g", &bytes);
        assert!(taps.lock().taps.is_empty());
    }
}
