use std::path::PathBuf;

use async_trait::async_trait;

#[cfg(feature = "runtime-media-analysis")]
use crate::nice_thread;
use crate::{AppError, AppResult, MediaAnalysisOutcome, MediaAnalyzer};

pub struct NativeMediaAnalyzer;

#[cfg(any(feature = "runtime-media-analysis", test))]
#[derive(Clone, PartialEq, Eq)]
struct AnalysisKey {
    path: PathBuf,
    source: Option<super::discs::MediaSourceVersion>,
    selection: scryer_media_types::DiscSelection,
}

#[cfg(any(feature = "runtime-media-analysis", test))]
struct AnalysisFlight<T> {
    key: AnalysisKey,
    result: tokio::sync::watch::Sender<Option<Result<T, String>>>,
    /// Whether the blocking read has begun, or ended without beginning.
    begun: std::sync::Arc<tokio::sync::watch::Sender<bool>>,
}

#[cfg(any(feature = "runtime-media-analysis", test))]
struct AnalysisFlights<T> {
    active: std::sync::Mutex<Vec<std::sync::Weak<AnalysisFlight<T>>>>,
    slots: std::sync::Arc<tokio::sync::Semaphore>,
    catalog_slots: std::sync::Arc<tokio::sync::Semaphore>,
}

#[cfg(any(feature = "runtime-media-analysis", test))]
impl<T> Default for AnalysisFlights<T> {
    fn default() -> Self {
        Self {
            active: std::sync::Mutex::new(Vec::new()),
            slots: std::sync::Arc::new(tokio::sync::Semaphore::new(4)),
            // Reserve capacity for a foreground import while scans are queued.
            catalog_slots: std::sync::Arc::new(tokio::sync::Semaphore::new(3)),
        }
    }
}

#[cfg(any(feature = "runtime-media-analysis", test))]
impl<T: Clone + Send + Sync + 'static> AnalysisFlights<T> {
    #[cfg(test)]
    fn start(
        &self,
        key: AnalysisKey,
        operation: impl FnOnce() -> AppResult<T> + Send + 'static,
    ) -> std::sync::Arc<AnalysisFlight<T>> {
        self.start_with_priority(key, false, operation)
    }

    fn start_with_priority(
        &self,
        key: AnalysisKey,
        catalog: bool,
        operation: impl FnOnce() -> AppResult<T> + Send + 'static,
    ) -> std::sync::Arc<AnalysisFlight<T>> {
        let mut active = self
            .active
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        active.retain(|entry| entry.strong_count() > 0);
        if let Some(flight) = active
            .iter()
            .filter_map(std::sync::Weak::upgrade)
            .find(|flight| flight.key == key)
        {
            return flight;
        }
        let flight = std::sync::Arc::new(AnalysisFlight {
            key,
            result: tokio::sync::watch::channel(None).0,
            begun: std::sync::Arc::new(tokio::sync::watch::channel(false).0),
        });
        active.push(std::sync::Arc::downgrade(&flight));
        let running = flight.clone();
        let slots = self.slots.clone();
        let catalog_slots = self.catalog_slots.clone();
        // The job owns the flight until the blocking read ends. Dropping the
        // initiating request must not allow a second reader to start its work.
        tokio::spawn(async move {
            let catalog_permit = if catalog {
                Some(
                    catalog_slots
                        .acquire_owned()
                        .await
                        .expect("probe semaphore stays open"),
                )
            } else {
                None
            };
            let permit = slots
                .acquire_owned()
                .await
                .expect("probe semaphore stays open");
            let begun = running.begun.clone();
            let result = tokio::task::spawn_blocking(move || {
                let _permits = (permit, catalog_permit);
                begun.send_replace(true);
                operation()
            })
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result.map_err(|error| error.to_string()));
            running.result.send_replace(Some(result));
            running.begun.send_replace(true);
        });
        flight
    }
}

#[cfg(any(feature = "runtime-media-analysis", test))]
impl<T: Clone> AnalysisFlight<T> {
    /// Wait until the read has begun; a flight joined late may have already.
    async fn begun(&self) {
        // The flight owns the sender, so the wait cannot fail.
        let _ = self.begun.subscribe().wait_for(|begun| *begun).await;
    }

    async fn outcome(&self) -> AppResult<T> {
        let mut result = self.result.subscribe();
        loop {
            if let Some(outcome) = result.borrow_and_update().clone() {
                return outcome.map_err(AppError::Repository);
            }
            result
                .changed()
                .await
                .map_err(|error| AppError::Repository(error.to_string()))?;
        }
    }
}

#[cfg(feature = "runtime-media-analysis")]
static NATIVE_PROBE_FLIGHTS: std::sync::LazyLock<
    AnalysisFlights<Result<scryer_media_types::AnalysisDetails, mediaprobe::ProbeError>>,
> = std::sync::LazyLock::new(AnalysisFlights::default);

#[cfg(feature = "runtime-media-analysis")]
fn permits_unavailable_probe(path: &std::path::Path) -> bool {
    use scryer_media_types::formats::{MediaHandling, media_format_for_path};
    media_format_for_path(path).is_some_and(|entry| {
        matches!(
            entry.handling,
            MediaHandling::Native | MediaHandling::Unsupported
        )
    })
}

#[cfg(feature = "runtime-media-analysis")]
pub(crate) fn unavailable_analysis(path: &std::path::Path) -> scryer_media_types::AnalysisDetails {
    let mut details = scryer_media_types::AnalysisDetails {
        revision: scryer_media_types::ANALYSIS_REVISION,
        container_format: scryer_media_types::formats::canonical_video_extension(path)
            .map(str::to_owned),
        ..Default::default()
    };
    details.report.status = scryer_media_types::ProbeStatus::Unsupported;
    details
}

/// Share the physical probe across catalog scans and final import validation.
#[cfg(feature = "runtime-media-analysis")]
pub(crate) async fn probe_native_catalog(
    path: PathBuf,
    selection: scryer_media_types::DiscSelection,
    operation: crate::media::metrics::ProbeOperation,
    start: Option<&crate::AnalysisStart>,
) -> Result<
    Result<scryer_media_types::AnalysisDetails, mediaprobe::ProbeError>,
    super::unreadable::CatalogProbeError,
> {
    let is_disc_image = scryer_domain::is_disc_image(&path);
    if is_disc_image {
        // Here, not in the shared probe, whose errors lose their reason.
        super::probe::require_local_file(&path)
            .map_err(super::unreadable::CatalogProbeError::Worker)?;
    }
    let source_path = path.clone();
    // A metadata read that fails is an I/O failure for this file, not
    // evidence about the file's identity. Folding it into `None` and
    // comparing made a transient failure read as "the source changed".
    let source_before = super::discs::MediaSourceVersion::read(&path).await?;
    let key = AnalysisKey {
        path: path.clone(),
        source: Some(source_before),
        selection: selection.clone(),
    };
    let flight = NATIVE_PROBE_FLIGHTS.start_with_priority(
        key.clone(),
        matches!(operation, super::metrics::ProbeOperation::Catalog),
        move || {
            nice_thread();
            let started = std::time::Instant::now();
            let result =
                if scryer_media_types::formats::media_format_for_path(&path).is_some_and(|entry| {
                    entry.handling == scryer_media_types::formats::MediaHandling::Playlist
                }) {
                    match crate::media_references::playlist_is_relocatable(&path) {
                        Ok(true) => Ok(unavailable_analysis(&path)),
                        Ok(false) => Err(mediaprobe::ProbeError::Unsupported(
                            "playlist references require review".into(),
                        )),
                        Err(error) => Err(error.into()),
                    }
                } else {
                    super::probe::probe_blocking(
                        &path,
                        is_disc_image.then_some(selection),
                        &mediaprobe::ProbeOptions::new(),
                        super::probe::ChangeCheck::ByCaller,
                    )?
                };
            let result = match result {
                Err(mediaprobe::ProbeError::Unsupported(_)) if permits_unavailable_probe(&path) => {
                    Ok(unavailable_analysis(&path))
                }
                result => result,
            };
            crate::media::metrics::record_probe(
                operation,
                started.elapsed(),
                result.as_ref().ok().map(|details| &details.report),
            );
            Ok(result)
        },
    );
    if let Some(start) = start {
        flight.begun().await;
        start.note();
    }
    let outcome = flight
        .outcome()
        .await
        .map_err(super::unreadable::CatalogProbeError::Worker)?;
    let source_after = super::discs::MediaSourceVersion::read(&source_path).await?;
    if key.source.as_ref() != Some(&source_after) {
        return Err(super::unreadable::MediaSourceUnreadable::changed().into());
    }
    Ok(outcome)
}

#[cfg(all(test, feature = "runtime-media-analysis"))]
pub(crate) async fn hold_native_probe_for_test(
    path: PathBuf,
) -> (std::sync::mpsc::Sender<()>, impl Fn() -> usize) {
    let key = AnalysisKey {
        source: super::discs::MediaSourceVersion::read(&path).await.ok(),
        path: path.clone(),
        selection: Default::default(),
    };
    let (release, held) = std::sync::mpsc::channel();
    let flight = NATIVE_PROBE_FLIGHTS.start(key, move || {
        // No deadline: the test releases the probe, and a test that fails
        // first drops the sender, which ends the wait too.
        held.recv()
            .map_err(|error| AppError::Repository(error.to_string()))?;
        super::probe::probe_blocking(
            &path,
            None,
            &mediaprobe::ProbeOptions::new(),
            super::probe::ChangeCheck::ByCaller,
        )
    });
    (release, move || std::sync::Arc::strong_count(&flight))
}

impl NativeMediaAnalyzer {
    async fn analyze(
        &self,
        path: PathBuf,
        selection: scryer_media_types::DiscSelection,
        start: Option<&crate::AnalysisStart>,
    ) -> AppResult<MediaAnalysisOutcome> {
        #[cfg(not(feature = "runtime-media-analysis"))]
        let _ = (selection, start);
        if scryer_domain::canonical_video_extension(&path) == Some("strm") {
            return Ok(MediaAnalysisOutcome::Valid(Box::new(
                crate::post_download_gate::build_stream_pointer_media_file_analysis(),
            )));
        }
        #[cfg(feature = "runtime-media-analysis")]
        let result = match probe_native_catalog(
            path,
            selection,
            crate::media::metrics::ProbeOperation::Catalog,
            start,
        )
        .await
        {
            Ok(result) => result,
            Err(super::unreadable::CatalogProbeError::Unreadable(unreadable)) => {
                return Ok(MediaAnalysisOutcome::Unreadable(unreadable));
            }
            Err(super::unreadable::CatalogProbeError::Worker(error)) => return Err(error),
        };
        #[cfg(feature = "runtime-media-analysis")]
        match result {
            Ok(details)
                if details.is_playable_video()
                    && (details.container_format.as_deref() != Some("iso")
                        || details.report.status == scryer_media_types::ProbeStatus::Complete) =>
            {
                Ok(MediaAnalysisOutcome::Valid(Box::new(
                    crate::media::analysis_summary::summarize(details),
                )))
            }
            Ok(details)
                if details.container_format.as_deref() == Some("iso")
                    || details.selected_video_id.is_some()
                    || details.report.budget_exhausted
                    || matches!(
                        details.report.status,
                        scryer_media_types::ProbeStatus::Unsupported
                            | scryer_media_types::ProbeStatus::Encrypted
                    ) =>
            {
                Ok(MediaAnalysisOutcome::Inconclusive(Box::new(
                    crate::media::analysis_summary::summarize(details),
                )))
            }
            Ok(_) => Ok(MediaAnalysisOutcome::NoVideo),
            Err(error) => Ok(match super::unreadable::ProbeFault::of(&error) {
                super::unreadable::ProbeFault::Unreadable(unreadable) => {
                    MediaAnalysisOutcome::Unreadable(unreadable)
                }
                super::unreadable::ProbeFault::EndsEarly
                | super::unreadable::ProbeFault::Malformed
                | super::unreadable::ProbeFault::Unsupported => {
                    MediaAnalysisOutcome::Invalid(error.to_string())
                }
            }),
        }
        #[cfg(not(feature = "runtime-media-analysis"))]
        Ok(MediaAnalysisOutcome::Invalid(
            "native media analysis is not compiled into this target".to_string(),
        ))
    }
}

#[async_trait]
impl MediaAnalyzer for NativeMediaAnalyzer {
    async fn diagnose_file(
        &self,
        path: PathBuf,
        selection: scryer_media_types::DiscSelection,
    ) -> AppResult<scryer_media_types::StructuralDiagnostics> {
        #[cfg(feature = "runtime-media-analysis")]
        {
            super::probe::require_local_file(&path)?;
            tokio::task::spawn_blocking(move || {
                nice_thread();
                let started = std::time::Instant::now();
                let result = mediaprobe::diagnostics::diagnose_file(
                    &path,
                    mediaprobe::diagnostics::DiagnosticsOptions {
                        disc_selection: selection,
                        ..Default::default()
                    },
                );
                crate::media::metrics::record_probe(
                    crate::media::metrics::ProbeOperation::Diagnostics,
                    started.elapsed(),
                    result.as_ref().ok().map(|diagnostics| &diagnostics.report),
                );
                result.map_err(|error| AppError::Validation(error.to_string()))
            })
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?
        }
        #[cfg(not(feature = "runtime-media-analysis"))]
        {
            let _ = (path, selection);
            Err(AppError::validation_refused(
                crate::MediaReason::NativeDiagnosticsNotCompiledIntoTarget,
                "native diagnostics are not compiled into this target",
            ))
        }
    }

    async fn analyze_file(&self, path: PathBuf) -> AppResult<MediaAnalysisOutcome> {
        self.analyze(path, Default::default(), None).await
    }

    async fn analyze_file_noting_start(
        &self,
        path: PathBuf,
        start: &crate::AnalysisStart,
    ) -> AppResult<MediaAnalysisOutcome> {
        self.analyze(path, Default::default(), Some(start)).await
    }

    async fn analyze_file_with_selection(
        &self,
        path: PathBuf,
        selection: scryer_media_types::DiscSelection,
    ) -> AppResult<MediaAnalysisOutcome> {
        self.analyze(path, selection, None).await
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;
    use std::assert_matches;

    #[tokio::test]
    async fn catalog_readers_are_globally_limited_with_foreground_capacity() {
        let flights = AnalysisFlights::default();
        let (entered, mut entries) = tokio::sync::mpsc::unbounded_channel();
        let (release, _) = tokio::sync::watch::channel(false);
        let mut jobs = Vec::new();
        for id in 0..24 {
            let entered = entered.clone();
            let mut released = release.subscribe();
            jobs.push(flights.start_with_priority(
                AnalysisKey {
                    path: PathBuf::from(format!("catalog-{id}.mkv")),
                    source: None,
                    selection: Default::default(),
                },
                true,
                move || {
                    entered.send(id).unwrap();
                    // Sender drop also releases workers if an assertion fails.
                    let _ = tokio::runtime::Handle::current()
                        .block_on(released.wait_for(|released| *released));
                    Ok(id)
                },
            ));
        }
        for _ in 0..3 {
            tokio::time::timeout(crate::test_wait::TEST_WAIT_DEADLINE, entries.recv())
                .await
                .unwrap()
                .unwrap();
        }
        assert_eq!(flights.catalog_slots.available_permits(), 0);
        assert_eq!(flights.slots.available_permits(), 1);
        assert!(entries.try_recv().is_err());
        let foreground = flights.start(
            AnalysisKey {
                path: PathBuf::from("foreground.mkv"),
                source: None,
                selection: Default::default(),
            },
            || Ok(99),
        );
        assert_eq!(
            tokio::time::timeout(crate::test_wait::TEST_WAIT_DEADLINE, foreground.outcome())
                .await
                .unwrap()
                .unwrap(),
            99
        );
        release.send(true).unwrap();
        for job in jobs {
            job.outcome().await.unwrap();
        }
        assert_eq!(flights.slots.available_permits(), 4);
    }

    #[tokio::test]
    async fn matching_analysis_waiters_share_work_after_initiator_cancellation() {
        let flights = AnalysisFlights::default();
        let key = AnalysisKey {
            path: PathBuf::from("same-media.iso"),
            source: None,
            selection: Default::default(),
        };
        let (started, ready) = tokio::sync::oneshot::channel();
        let (resume, blocked) = std::sync::mpsc::channel();
        let first = flights.start(key.clone(), move || {
            let _ = started.send(());
            // Released by the test; a failed test drops the sender instead.
            blocked.recv().unwrap();
            Ok(MediaAnalysisOutcome::Invalid("shared result".into()))
        });
        let request = tokio::spawn(async move { first.outcome().await });
        ready.await.unwrap();
        request.abort();
        assert!(request.await.unwrap_err().is_cancelled());
        let second = flights.start(key, || panic!("duplicate native reader"));
        resume.send(()).unwrap();
        assert_matches!(
            second.outcome().await.unwrap(), MediaAnalysisOutcome::Invalid(message) if message == "shared result"
        );
        drop(second);
        assert!(
            flights
                .active
                .lock()
                .unwrap()
                .iter()
                .all(|entry| entry.upgrade().is_none())
        );
    }

    #[tokio::test]
    async fn analysis_flights_separate_source_versions_and_disc_choices() {
        let flights = AnalysisFlights::default();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("disc.iso");
        std::fs::write(&path, b"original").unwrap();
        let key = AnalysisKey {
            path: path.clone(),
            source: Some(
                super::super::discs::MediaSourceVersion::read(&path)
                    .await
                    .unwrap(),
            ),
            selection: Default::default(),
        };
        let (resume, blocked) = std::sync::mpsc::channel();
        let original = flights.start(key.clone(), move || {
            // Released by the test; a failed test drops the sender instead.
            blocked.recv().unwrap();
            Ok(MediaAnalysisOutcome::Invalid("original".into()))
        });
        let mut selected_key = key.clone();
        selected_key.selection.title_id = Some("00002".into());
        let selected = flights.start(selected_key, || {
            Ok(MediaAnalysisOutcome::Invalid("different cut".into()))
        });
        assert_matches!(
            selected.outcome().await.unwrap(), MediaAnalysisOutcome::Invalid(message) if message == "different cut"
        );
        std::fs::write(&path, b"replacement source").unwrap();
        let replaced_key = AnalysisKey {
            source: Some(
                super::super::discs::MediaSourceVersion::read(&path)
                    .await
                    .unwrap(),
            ),
            ..key
        };
        let replaced = flights.start(replaced_key, || {
            Ok(MediaAnalysisOutcome::Invalid("new source".into()))
        });
        assert_matches!(
            replaced.outcome().await.unwrap(), MediaAnalysisOutcome::Invalid(message) if message == "new source"
        );
        resume.send(()).unwrap();
        assert_matches!(
            original.outcome().await.unwrap(), MediaAnalysisOutcome::Invalid(message) if message == "original"
        );
    }

    #[tokio::test]
    async fn analysis_worker_panics_wake_waiters_and_allow_retry() {
        let flights = AnalysisFlights::default();
        let key = AnalysisKey {
            path: PathBuf::from("broken-media.iso"),
            source: None,
            selection: Default::default(),
        };
        let failed = flights.start(key.clone(), || panic!("fixture reader failure"));
        let follower = flights.start(key.clone(), || panic!("duplicate reader"));
        assert!(failed.outcome().await.is_err());
        assert!(follower.outcome().await.is_err());
        drop((failed, follower));
        let retry = flights.start(key, || Ok(MediaAnalysisOutcome::Invalid("retry".into())));
        assert_matches!(
            retry.outcome().await.unwrap(), MediaAnalysisOutcome::Invalid(message) if message == "retry"
        );
    }

    /// Only an analysis whose blocking read runs says it has begun; one
    /// waiting for its turn does not.
    #[tokio::test]
    async fn an_analysis_begins_with_its_read() {
        let flights = AnalysisFlights::default();
        let key = AnalysisKey {
            path: PathBuf::from("slow-media.iso"),
            source: None,
            selection: Default::default(),
        };
        let (finish, finished) = std::sync::mpsc::channel::<()>();
        let flight = flights.start(key, move || {
            let _ = finished.recv();
            Ok(MediaAnalysisOutcome::NoVideo)
        });
        assert!(!*flight.begun.borrow(), "its task has not run yet");
        tokio::time::timeout(crate::test_wait::TEST_WAIT_DEADLINE, flight.begun())
            .await
            .expect("begun");
        assert!(flight.result.borrow().is_none(), "still reading");
        drop(finish);
        assert_matches!(
            flight.outcome().await.unwrap(),
            MediaAnalysisOutcome::NoVideo
        );
    }

    #[tokio::test]
    async fn analyze_file_returns_minimal_valid_analysis_for_strm() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("Example.Movie.2024.strm");
        std::fs::write(&path, b"https://nzbdav.example/stream/Example.Movie.2024")
            .expect("write strm");

        let analyzer = NativeMediaAnalyzer;
        let outcome = analyzer.analyze_file(path).await.expect("analyze strm");

        match outcome {
            MediaAnalysisOutcome::Valid(analysis) => {
                assert_eq!(analysis.container_format.as_deref(), Some("strm"));
                assert!(analysis.audio_streams.is_empty());
                assert!(analysis.subtitle_streams.is_empty());
            }
            MediaAnalysisOutcome::Invalid(error) => {
                panic!("expected valid strm analysis, got invalid: {error}");
            }
            MediaAnalysisOutcome::Inconclusive(_) => panic!("unexpected incomplete stream pointer"),
            MediaAnalysisOutcome::NoVideo => panic!("expected valid strm analysis, got no video"),
            MediaAnalysisOutcome::Unreadable(unreadable) => {
                panic!("expected valid strm analysis, got: {unreadable:?}")
            }
        }
    }

    // Exercises the native probe, which only the runtime build compiles in.
    #[cfg(feature = "runtime-media-analysis")]
    #[tokio::test]
    async fn unsupported_self_contained_and_remote_playlist_scans_are_inconclusive() {
        for (extension, contents) in [
            ("wtv", "unsupported recorder container"),
            ("m3u", "#EXTM3U\nhttps://unreachable.invalid/video.mkv\n"),
        ] {
            let directory = tempfile::tempdir().unwrap();
            let path = directory.path().join(format!("Movie.{extension}"));
            std::fs::write(&path, contents).unwrap();
            let outcome = tokio::time::timeout(
                crate::test_wait::TEST_WAIT_DEADLINE,
                NativeMediaAnalyzer.analyze_file(path.clone()),
            )
            .await
            .unwrap()
            .unwrap();
            let MediaAnalysisOutcome::Inconclusive(analysis) = outcome else {
                panic!("unavailable {extension} scan must be inconclusive");
            };
            assert_eq!(
                analysis.details.report.status,
                scryer_media_types::ProbeStatus::Unsupported
            );
            assert_eq!(analysis.duration_seconds, None);
            assert_eq!(std::fs::read_to_string(path).unwrap(), contents);
        }
    }
}
