//! The one way a media file is probed, wherever it lies.
//!
//! A local file is probed by its path. A file on a network share has no path
//! the operating system can open, so the disk service opens it and the probe
//! reads it from there.

use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use mediaprobe::{ProbeError, ProbeOptions};
use scryer_media_types::{AnalysisDetails, DiscSelection};

use crate::AppResult;
use crate::disk::network_shares::{NetworkShareRefusal, refuse};
use crate::disk::{Disk, DiskFile, Open};

/// Who holds a file on a network share to one version while it is probed. A
/// local probe by path always checks for itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChangeCheck {
    /// The caller reads the version before and after.
    ByCaller,
    /// The probe does, for one more round trip: what opening the file read
    /// is the version before.
    Here,
}

/// Refuses a file on a network share for an inspection that needs a path the
/// operating system can open. No I/O.
pub(crate) fn require_local_file(path: &Path) -> AppResult<()> {
    if Disk::process().is_on_network_share(path) {
        return Err(refuse(NetworkShareRefusal::MediaInspectionUnsupported));
    }
    Ok(())
}

/// Probes the media file at `path`: the title `disc` names when it is a disc
/// image, the file itself otherwise. The outer error is a refusal to try, as
/// for a disc image on a network share; the inner one is the probe's own.
///
/// Blocking. `options` bounds what is read, and a file on a share is read
/// through a [`Windowed`] of fixed size over a bounded read-ahead, so no part
/// of this grows with the file.
pub(crate) fn probe_blocking(
    path: &Path,
    disc: Option<DiscSelection>,
    options: &ProbeOptions,
    check: ChangeCheck,
) -> AppResult<Result<AnalysisDetails, ProbeError>> {
    let disk = Disk::process();
    if !disk.is_on_network_share(path) {
        return Ok(match disc {
            Some(selection) => mediaprobe::probe_disc(path, selection, options),
            None => mediaprobe::probe_path(path, options),
        });
    }
    if disc.is_some() || scryer_domain::is_disc_image(path) {
        require_local_file(path)?;
    }
    Ok(match disk.open_blocking(path, Open::read()) {
        Ok(file) => probe_share_file(&disk, path, file, options, check),
        Err(error) => Err(std::io::Error::from(error).into()),
    })
}

/// Probes `file`, open on a network share under `path`.
fn probe_share_file(
    disk: &Disk,
    path: &Path,
    mut file: DiskFile,
    options: &ProbeOptions,
    check: ChangeCheck,
) -> Result<AnalysisDetails, ProbeError> {
    let result = Windowed::new(&mut file)
        .map_err(ProbeError::from)
        .and_then(|source| mediaprobe::probe_source(source, &extension_hint(path), options));
    match check {
        ChangeCheck::ByCaller => result,
        ChangeCheck::Here => {
            let before = file.mark()?;
            let after = disk.fingerprint_followed_blocking(path).map_err(|_| {
                ProbeError::from(std::io::Error::other(
                    "the file could not be read again after the probe",
                ))
            })?;
            if disk.held_between_reads(&before, &after) {
                result
            } else {
                Err(ProbeError::SourceChanged)
            }
        }
    }
}

/// The most a [`Windowed`] asks for around a short read: what one request to a
/// share carries at no more cost than a shorter one.
const WINDOW_BYTES: usize = 64 * 1024;

/// A file on a network share as a probe reads it: many short reads that jump
/// back and forth within a few places. Each place is asked for once and the
/// reads near it are answered from memory, since the share client reads ahead
/// only of reads that follow one another and every jump is a round trip.
///
/// A read is short only at the end of the file, as a local file's is, so a
/// probe spends its budget alike on both.
struct Windowed<R> {
    file: R,
    /// The file's length when it was opened. Nothing past it is asked for.
    len: u64,
    /// Where the next read starts.
    at: u64,
    /// Bytes of the file from `from`: at most [`WINDOW_BYTES`].
    window: Vec<u8>,
    from: u64,
}

impl<R: Read + Seek> Windowed<R> {
    fn new(mut file: R) -> io::Result<Self> {
        let len = file.seek(SeekFrom::End(0))?;
        Ok(Self {
            file,
            len,
            at: 0,
            window: Vec::new(),
            from: 0,
        })
    }

    /// What the window holds from where the next read starts.
    fn held(&self) -> &[u8] {
        self.at
            .checked_sub(self.from)
            .and_then(|skip| usize::try_from(skip).ok())
            .and_then(|skip| self.window.get(skip..))
            .unwrap_or_default()
    }

    /// Up to `buf.len()` bytes, from the window or in one read of the file.
    fn read_some(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.held().is_empty() {
            self.file.seek(SeekFrom::Start(self.at))?;
            if buf.len() >= WINDOW_BYTES {
                return self.file.read(buf);
            }
            let left = usize::try_from(self.len.saturating_sub(self.at)).unwrap_or(usize::MAX);
            let mut window = std::mem::take(&mut self.window);
            window.resize(left.min(WINDOW_BYTES), 0);
            let read = self.file.read(&mut window)?;
            window.truncate(read);
            self.window = window;
            self.from = self.at;
        }
        let held = self.held();
        let taken = held.len().min(buf.len());
        buf[..taken].copy_from_slice(&held[..taken]);
        Ok(taken)
    }
}

impl<R: Read + Seek> Read for Windowed<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let mut taken = 0;
        while taken < buf.len() && self.at < self.len {
            match self.read_some(&mut buf[taken..]) {
                Ok(0) => break,
                Ok(read) => {
                    taken += read;
                    self.at = self.at.saturating_add(read as u64);
                }
                // The next read starts at the failure and answers it.
                Err(_) if taken > 0 => break,
                Err(error) => return Err(error),
            }
        }
        Ok(taken)
    }
}

impl<R> Seek for Windowed<R> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let to = match to {
            SeekFrom::Start(to) => Some(to),
            SeekFrom::Current(by) => self.at.checked_add_signed(by),
            SeekFrom::End(by) => self.len.checked_add_signed(by),
        };
        self.at = to.ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.at)
    }
}

/// The suffix a probe by path would go by: the registered spelling of a known
/// one, else the file's own.
fn extension_hint(path: &Path) -> String {
    scryer_domain::canonical_video_extension(path).map_or_else(
        || {
            path.extension()
                .and_then(|extension| extension.to_str())
                .map(str::to_ascii_lowercase)
                .unwrap_or_default()
        },
        str::to_owned,
    )
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use scryer_disk::test_support::{CallRefusal, ShareCall, TestShare};
    use scryer_media_types::AnalysisDetails;

    use super::*;
    use crate::disk::{Access, Replace};
    use crate::media::analyzer::{NativeMediaAnalyzer, hold_native_probe_for_test};
    use crate::test_wait::{wait_until, within_deadline};
    use crate::{MediaAnalysisOutcome, MediaAnalyzer, MediaSourceUnreadableCause};

    const FIXTURE: &[u8] = include_bytes!("../../test-fixtures/media/h264_aac.mkv");
    const VIDEO: &str = "Example Show/Example.S01E01.mkv";
    const UNSUPPORTED: &str = "NETWORK_SHARE_MEDIA_INSPECTION_UNSUPPORTED";

    fn share_with(below: &str, bytes: &[u8]) -> TestShare {
        let share = TestShare::mount();
        share.put_file(below, bytes);
        share.reset_calls();
        share
    }

    fn longer_fixture() -> Vec<u8> {
        let mut bytes = FIXTURE.to_vec();
        bytes.extend_from_slice(&[0; 16]);
        bytes
    }

    fn assert_is_the_fixture(details: &AnalysisDetails) {
        assert!(details.is_playable_video());
        assert_eq!(details.container_format.as_deref(), Some("matroska"));
        let video = details.selected_video().expect("a video stream");
        assert_eq!(
            video.codec.as_ref().map(|codec| codec.as_str()),
            Some("h264")
        );
        assert_eq!(video.picture_size(), (Some(128), Some(72)));
        let audio = details.primary_audio().expect("an audio stream");
        assert_eq!(
            audio.codec.as_ref().map(|codec| codec.as_str()),
            Some("aac")
        );
    }

    /// The reads one probe of the fixture made of the share. Each brings at
    /// most the whole fixture, which is far smaller than one read-ahead.
    fn assert_reads_are_few(share: &TestShare) -> u64 {
        let reads = share.calls(ShareCall::ReadBytes);
        println!("one probe of the fixture made {reads} reads of the share");
        assert!((1..=8).contains(&reads), "{reads} reads of the share");
        reads
    }

    fn assert_unsupported<T: std::fmt::Debug>(result: AppResult<T>) {
        let error = result.expect_err("a share cannot serve this inspection");
        assert_eq!(error.validation_reason(), Some(UNSUPPORTED));
    }

    fn probe(share: &TestShare, check: ChangeCheck) -> Result<AnalysisDetails, ProbeError> {
        probe_blocking(&share.path(VIDEO), None, &ProbeOptions::new(), check)
            .expect("a video file is not refused")
    }

    #[test]
    fn a_file_probes_to_the_same_facts_locally_and_on_a_share() {
        let directory = tempfile::tempdir().expect("tempdir");
        let local = directory.path().join("Example.S01E01.mkv");
        std::fs::write(&local, FIXTURE).expect("write fixture");
        let by_path = probe_blocking(&local, None, &ProbeOptions::new(), ChangeCheck::Here)
            .expect("not refused")
            .expect("probes");
        assert_is_the_fixture(&by_path);

        let share = share_with(VIDEO, FIXTURE);
        let shared = probe(&share, ChangeCheck::ByCaller).expect("probes");
        assert_is_the_fixture(&shared);
        // The probe's budget is spent alike, wherever the bytes come from.
        assert_eq!(shared.report.bytes_read, by_path.report.bytes_read);
        assert_eq!(shared.report.seeks, by_path.report.seeks);
        assert_eq!(
            shared.report.budget_exhausted,
            by_path.report.budget_exhausted
        );
        println!(
            "budget: {} bytes, {} seeks, exhausted {}",
            shared.report.bytes_read, shared.report.seeks, shared.report.budget_exhausted
        );
        // Opening reads the file's entry once.
        assert_eq!(share.calls(ShareCall::Stat), 1);
        assert_eq!(share.calls(ShareCall::OpenToRead), 1);
        let reads = assert_reads_are_few(&share);
        assert_eq!(share.total_calls(), 2 + reads);

        share.reset_calls();
        assert_is_the_fixture(&probe(&share, ChangeCheck::Here).expect("probes"));
        assert_eq!(share.calls(ShareCall::Stat), 2);
        assert_eq!(share.calls(ShareCall::ReadBytes), reads);
        assert_eq!(share.total_calls(), 3 + reads);
    }

    #[test]
    fn a_share_file_much_larger_than_one_read_is_not_read_whole() {
        const LENGTH: usize = 32 * 1024 * 1024;
        let mut bytes = FIXTURE.to_vec();
        bytes.resize(LENGTH, 0);
        let share = share_with(VIDEO, &bytes);
        let options = ProbeOptions::new().with_depth(mediaprobe::ProbeDepth::Identify);
        let details = probe_blocking(&share.path(VIDEO), None, &options, ChangeCheck::Here)
            .expect("not refused")
            .expect("probes");
        assert_eq!(details.container_format.as_deref(), Some("matroska"));
        assert!(details.is_playable_video());
        // One read is at most 1 MiB; reading it whole would take 32.
        let reads = share.calls(ShareCall::ReadBytes);
        assert!(reads <= 8, "{reads} reads of the share");
    }

    #[test]
    fn jumping_reads_of_a_share_file_cost_one_request_a_place() {
        const FAR: usize = 10 * WINDOW_BYTES;
        let bytes: Vec<u8> = (0..20 * WINDOW_BYTES + 100)
            .map(|at| (at % 251) as u8)
            .collect();
        let share = share_with(VIDEO, &bytes);
        let mut file = Disk::process()
            .open_blocking(&share.path(VIDEO), Open::read())
            .expect("opens");
        let mut source = Windowed::new(&mut file).expect("a length");
        let mut read_at = |from: usize, len: usize| {
            let before = share.calls(ShareCall::ReadBytes);
            source.seek(SeekFrom::Start(from as u64)).expect("seeks");
            let mut buf = vec![0; len];
            let read = source.read(&mut buf).expect("reads");
            let end = bytes.len().min(from + len);
            assert_eq!(&buf[..read], bytes.get(from..end).unwrap_or_default());
            share.calls(ShareCall::ReadBytes) - before
        };
        // A place, and then short reads back and forth in it.
        assert_eq!(read_at(FAR, 100), 1);
        assert_eq!(read_at(FAR + 40_000, 100), 0);
        assert_eq!(read_at(FAR + 8, 8), 0);
        // Another place, before the first.
        assert_eq!(read_at(0, 100), 1);
        // Over the window's edge: whole, for one more.
        assert_eq!(read_at(WINDOW_BYTES - 50, 100), 1);
        // A long read is not gathered.
        assert_eq!(read_at(5 * WINDOW_BYTES, 3 * WINDOW_BYTES), 1);
        // The end is short, and past it nothing is asked for.
        assert_eq!(read_at(bytes.len() - 10, 100), 1);
        assert_eq!(read_at(bytes.len(), 100), 0);
        assert_eq!(read_at(bytes.len() + 5, 100), 0);
    }

    #[test]
    fn a_share_file_replaced_after_it_was_opened_is_a_changed_source() {
        let share = share_with(VIDEO, FIXTURE);
        let path = share.path(VIDEO);
        let disk = Disk::process();
        let file = disk.open_blocking(&path, Open::read()).expect("opens");
        disk.write_blocking(&path, &longer_fixture(), Replace::Allowed, Access::Default)
            .expect("replaces");
        let result = probe_share_file(&disk, &path, file, &ProbeOptions::new(), ChangeCheck::Here);
        assert!(
            matches!(result, Err(ProbeError::SourceChanged)),
            "{result:?}"
        );
    }

    #[test]
    fn a_share_that_does_not_give_the_bytes_is_an_io_failure() {
        let share = share_with(VIDEO, FIXTURE);
        share.refuse(ShareCall::OpenToRead, Some(CallRefusal::AccessDenied));
        let result = probe(&share, ChangeCheck::Here);
        assert!(
            matches!(
                result,
                Err(ProbeError::Io {
                    kind: std::io::ErrorKind::PermissionDenied,
                    ..
                })
            ),
            "{result:?}"
        );
    }

    #[test]
    fn a_disc_image_on_a_share_is_refused_without_asking_the_share() {
        let share = share_with("Example Movie/Example Movie.iso", &[0; 64]);
        let path = share.path("Example Movie/Example Movie.iso");
        for disc in [None, Some(DiscSelection::default())] {
            assert_unsupported(probe_blocking(
                &path,
                disc,
                &ProbeOptions::new(),
                ChangeCheck::Here,
            ));
        }
        assert_eq!(share.total_calls(), 0);
    }

    #[tokio::test]
    async fn the_analyzer_reads_a_share_file_in_a_bounded_number_of_calls() {
        let share = share_with(VIDEO, FIXTURE);
        let outcome = within_deadline(
            "the analysis",
            NativeMediaAnalyzer.analyze_file(share.path(VIDEO)),
        )
        .await
        .expect("analyzes");
        let MediaAnalysisOutcome::Valid(analysis) = outcome else {
            panic!("the fixture is a valid video: {outcome:?}");
        };
        assert_is_the_fixture(&analysis.details);
        // The version before, the open's own, and the version after.
        assert_eq!(share.calls(ShareCall::Stat), 3);
        assert_eq!(share.calls(ShareCall::OpenToRead), 1);
        let reads = assert_reads_are_few(&share);
        assert_eq!(share.total_calls(), 4 + reads);
    }

    #[tokio::test]
    async fn the_analyzer_refuses_a_share_file_that_changed_during_the_probe() {
        let share = share_with(VIDEO, FIXTURE);
        let path = share.path(VIDEO);
        let (release, references) = hold_native_probe_for_test(path.clone()).await;
        let (outcome, ()) = within_deadline("the analysis", async {
            tokio::join!(NativeMediaAnalyzer.analyze_file(path.clone()), async {
                // The test, the running probe and the analysis that joined it.
                wait_until("the analysis joins the held probe", || async {
                    references() >= 3
                })
                .await;
                Disk::process()
                    .write_blocking(&path, &longer_fixture(), Replace::Allowed, Access::Default)
                    .expect("replaces");
                release.send(()).expect("the probe waits");
            })
        })
        .await;
        let MediaAnalysisOutcome::Unreadable(unreadable) = outcome.expect("answers") else {
            panic!("a changed source says nothing about the file");
        };
        assert_eq!(unreadable.cause, MediaSourceUnreadableCause::Changed);
        assert_eq!(
            unreadable.cause.code(),
            crate::MediaReason::SourceChangedDuringInspection.code()
        );
    }

    #[tokio::test]
    async fn the_analyzer_refuses_what_needs_a_local_path() {
        let share = share_with(VIDEO, FIXTURE);
        share.put_file("Example Movie.iso", &[0; 64]);
        assert_unsupported(
            NativeMediaAnalyzer
                .diagnose_file(share.path(VIDEO), DiscSelection::default())
                .await,
        );
        assert_unsupported(
            NativeMediaAnalyzer
                .analyze_file(share.path("Example Movie.iso"))
                .await,
        );
        assert_eq!(share.total_calls(), 0);
    }
}
