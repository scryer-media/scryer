//! Searching again for subtitles Scryer chose itself below a full match, and
//! replacing one only with a clearly better subtitle.
//!
//! A subtitle is replaced only when Scryer downloaded it in an automatic or
//! batch search, its file still holds the bytes Scryer left there (the BLAKE3
//! hash recorded after the download and its sync), and the new file is
//! written and synced beside it. The old file goes to the recycle bin; with
//! the bin off nothing is replaced. Subtitles an operator picked, imported or
//! supplied never get an upgrade row.

use std::path::Path;

use chrono::{DateTime, Duration, Utc};

use super::scoring::SubtitleScoreKind;
use crate::disk::{Access, Disk, Parents, Replace};
use crate::location::model::VerificationDepth;
use crate::recycle_bin::{RecycleBinConfig, RecycleManifest, RecycleSwapIntent};
use crate::{AppError, AppResult};

/// How long a subtitle waits between two searches for a better one.
pub const SUBTITLE_UPGRADE_INTERVAL_HOURS: i64 = 12;

/// Most upgrade rows one pass works through.
pub(crate) const SUBTITLE_UPGRADE_PASS_LIMIT: usize = 100;

/// The recycle bin reason of a subtitle an upgrade replaced.
pub const SUBTITLE_UPGRADE_RECYCLE_REASON: &str = "subtitle_upgrade_replaced";

/// The recycle bin reason of a subtitle an operator's shift or re-sync
/// replaced.
pub const SUBTITLE_ADJUSTED_RECYCLE_REASON: &str = "subtitle_adjusted_replaced";

/// A subtitle Scryer downloaded below a full match, searched again for a
/// better one until `expires_at`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubtitleUpgradeRow {
    pub subtitle_download_id: String,
    pub media_file_id: String,
    pub title_id: String,
    /// The score the subtitle was chosen with.
    pub score: i32,
    /// The BLAKE3 hash of the file as Scryer left it, in hex.
    pub content_hash: String,
    /// Searches made for a better subtitle so far.
    pub attempts: i32,
    pub due_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

/// The BLAKE3 hash recorded for a subtitle file, in hex.
pub(crate) fn subtitle_content_hash(bytes: &[u8]) -> String {
    blake3::hash(bytes).to_hex().to_string()
}

/// Whether `score` is a full match: what a match on the video's hash scores.
pub(crate) fn is_full_match(kind: SubtitleScoreKind, score: i32) -> bool {
    score >= kind.weights().hash
}

/// The least gain over the current score that makes another subtitle clearly
/// better: the smaller of what a matching release group and a matching
/// source add, either of which says the subtitle was timed for this release.
pub(crate) fn clearly_better_margin(kind: SubtitleScoreKind) -> i32 {
    let weights = kind.weights();
    weights.release_group.min(weights.source)
}

/// Whether `candidate` is clearly better than the `current` score.
pub(crate) fn is_clearly_better(kind: SubtitleScoreKind, current: i32, candidate: i32) -> bool {
    candidate >= current.saturating_add(clearly_better_margin(kind))
}

/// The next time an upgrade row is due, in whole seconds, rounded up.
pub(crate) fn next_upgrade_due(now: DateTime<Utc>) -> DateTime<Utc> {
    whole_seconds_up(now + Duration::hours(SUBTITLE_UPGRADE_INTERVAL_HOURS))
}

/// When a download made at `now` stops being searched again.
pub(crate) fn upgrade_expiry(now: DateTime<Utc>, window_days: i32) -> DateTime<Utc> {
    whole_seconds_up(now + Duration::days(i64::from(window_days.max(1))))
}

fn whole_seconds_up(value: DateTime<Utc>) -> DateTime<Utc> {
    let nanos = value.timestamp_subsec_nanos();
    let floor = value - Duration::nanoseconds(i64::from(nanos));
    if nanos == 0 {
        floor
    } else {
        floor + Duration::seconds(1)
    }
}

/// What a swap did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SubtitleSwap {
    /// The old file is in the recycle bin and the new one in place.
    Replaced,
    /// The old file no longer holds what Scryer left there, or could not be
    /// read to tell. It was not touched and is never replaced.
    Edited,
    /// The recycle bin is off or unsafe. Nothing was touched.
    BinUnavailable,
    /// The new subtitle takes another name, and a file Scryer did not write
    /// is already there. Nothing was touched.
    DestinationTaken,
}

/// One subtitle file to replace with another.
pub(crate) struct SubtitleSwapRequest<'a> {
    pub config: &'a RecycleBinConfig,
    pub old_path: &'a Path,
    pub recorded_hash: &'a str,
    pub new_path: &'a Path,
    pub new_content: &'a [u8],
    pub title_id: &'a str,
    pub media_root: Option<String>,
    pub depth: VerificationDepth,
    /// The recycle bin reason the old file is kept under.
    pub reason: &'a str,
    /// The permissions the new file is written with.
    pub access: Access,
}

/// Replace the subtitle at `old_path` with `new_content` at `new_path`.
///
/// In order: the old file must still hold the recorded hash, with the same
/// version before and after it is read; the new file is written and synced
/// under a hidden name beside its destination; the old file is checked for
/// that version once more and moved into a pending recycle entry; the new
/// file is renamed into place without replacing anything; the entry is then
/// committed. When the rename fails the old file is restored from its entry.
/// Nothing is ever deleted: with the bin off or unsafe nothing moves.
///
/// The entry records the swap before the old file moves. A process that stops
/// in between leaves that record behind, and the next start finishes the swap
/// or puts the old file back; until then the entry stays pending, which no
/// retention sweep touches.
///
/// Probes: when the new name differs from the old one, one look at the new
/// name before anything else, so a taken name never moves the old file out
/// and back; then two version reads and one read of the old file, one
/// version read before the move, the recycle move's own, and the staged
/// write's. The rename still refuses to replace anything.
pub(crate) async fn swap_subtitle_file(
    request: SubtitleSwapRequest<'_>,
) -> AppResult<SubtitleSwap> {
    let config = request.config;
    if !config.enabled || !config.cleanup_enabled {
        return Ok(SubtitleSwap::BinUnavailable);
    }
    if request.new_path != request.old_path
        && Disk::process().fingerprint(request.new_path).await.is_ok()
    {
        return Ok(SubtitleSwap::DestinationTaken);
    }
    swap_checked_subtitle_file(request).await
}

/// The swap once the bin and the new name have been checked. A name taken
/// between that check and the rename is still never replaced: the rename
/// refuses and the old file is put back.
async fn swap_checked_subtitle_file(request: SubtitleSwapRequest<'_>) -> AppResult<SubtitleSwap> {
    let config = request.config;
    let Some((version, old_size)) = unedited_version(request.old_path, request.recorded_hash).await
    else {
        return Ok(SubtitleSwap::Edited);
    };

    let content = request.new_content.to_vec();
    let staged = Disk::process()
        .stage(request.new_path, Parents::Create, request.access)
        .await
        .map_err(|error| AppError::Repository(format!("cannot stage the new subtitle: {error}")))?;
    let staged = tokio::task::spawn_blocking(move || {
        use std::io::Write as _;
        let mut staged = staged;
        staged.file().write_all(&content)?;
        staged.file().sync_all()?;
        Ok::<_, std::io::Error>(staged)
    })
    .await
    .map_err(|error| AppError::Repository(format!("subtitle staging task failed: {error}")))?
    .map_err(|error| AppError::Repository(format!("cannot write the new subtitle: {error}")))?;

    // The old file must still be the one that was hashed, right before it
    // moves. The staged file is removed when it is dropped on any return.
    if !crate::recycle_bin::source_version_matches(request.old_path, &version)
        .await
        .unwrap_or(false)
    {
        return Ok(SubtitleSwap::Edited);
    }
    let mut manifest = RecycleManifest::pending_upgrade(
        crate::stored_paths::path_to_stored_string(request.old_path),
        String::new(),
        old_size,
        request.title_id.to_string(),
        request.media_root,
    );
    manifest.original_file_id = None;
    manifest.reason = request.reason.to_string();
    manifest.swap = Some(RecycleSwapIntent::new(
        request.new_path,
        subtitle_content_hash(request.new_content),
    ));
    let recycled =
        crate::recycle_bin::recycle_file_pending(config, request.old_path, manifest, request.depth)
            .await?;
    let Some(recycled) = recycled else {
        // The old file went away before it moved: nothing to replace.
        return Ok(SubtitleSwap::Edited);
    };

    #[cfg(test)]
    run_before_placement_hook();
    if let Err(error) = staged.commit(Replace::Never).await {
        let restored = crate::recycle_bin::restore_recycled_file_exact(
            &recycled.recycled_path,
            request.old_path,
            request.depth,
        )
        .await;
        match restored {
            Ok(()) => {
                if let Err(cleanup) =
                    crate::fs_safety::remove_dir_all_safely_if_exists(&recycled.entry_dir).await
                {
                    tracing::warn!(
                        error = %cleanup,
                        entry_dir = %recycled.entry_dir.display(),
                        "old subtitle restored but its pending recycle entry could not be removed"
                    );
                }
            }
            Err(restore) => {
                tracing::error!(
                    error = %restore,
                    path = %request.old_path.display(),
                    recycled = %recycled.recycled_path.display(),
                    "the old subtitle could not be put back yet; its recycle entry is kept and tried again"
                );
            }
        }
        return Err(AppError::Repository(format!(
            "cannot place the new subtitle at {}: {error}",
            request.new_path.display()
        )));
    }
    if let Err(error) =
        crate::recycle_bin::commit_recycle_entry(&Some(recycled), "", request.new_path).await
    {
        tracing::warn!(
            error = %error,
            path = %request.old_path.display(),
            "the replaced subtitle is in the recycle bin but its entry could not be committed"
        );
    }
    Ok(SubtitleSwap::Replaced)
}

#[cfg(test)]
thread_local! {
    static BEFORE_PLACEMENT: std::cell::RefCell<Option<Box<dyn FnOnce()>>> =
        const { std::cell::RefCell::new(None) };
}

/// Runs `hook` on this thread right before the next swap renames its staged
/// file into place, so a test can make that rename fail.
#[cfg(test)]
pub(crate) fn set_before_placement_hook_for_tests(hook: impl FnOnce() + 'static) {
    BEFORE_PLACEMENT.with(|slot| *slot.borrow_mut() = Some(Box::new(hook)));
}

#[cfg(test)]
fn run_before_placement_hook() {
    if let Some(hook) = BEFORE_PLACEMENT.with(|slot| slot.borrow_mut().take()) {
        hook();
    }
}

/// Removes the staged `.scryer-*.partial` files in `folder`, for a test that
/// makes a placement fail.
#[cfg(test)]
pub(crate) fn remove_staged_partials_for_tests(folder: &Path) {
    for entry in std::fs::read_dir(folder).expect("read folder").flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with(".scryer-") && name.ends_with(".partial") {
            std::fs::remove_file(entry.path()).expect("remove staged file");
        }
    }
}

/// The version and size of the file at `path` when it holds exactly the
/// bytes whose hash is `recorded_hash` and did not change while it was read.
/// `None` when it does not, or when that cannot be told.
async fn unedited_version(path: &Path, recorded_hash: &str) -> Option<(String, u64)> {
    if recorded_hash.is_empty() {
        return None;
    }
    let (before, _) = crate::location::resolution::regular_file_snapshot(path)
        .await
        .ok()?;
    // A link or an oversized file counts as edited.
    let bytes = crate::subtitles::manual::read_subtitle(path).await.ok()?;
    if subtitle_content_hash(&bytes) != recorded_hash {
        return None;
    }
    let (after, _) = crate::location::resolution::regular_file_snapshot(path)
        .await
        .ok()?;
    crate::location::resolution::version_still_holds(&after, &before)
        .then_some((before, bytes.len() as u64))
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn bin(root: &Path, enabled: bool) -> RecycleBinConfig {
        RecycleBinConfig {
            enabled,
            base_path: root.join(".scryer-recycle"),
            retention_days: 7,
            cleanup_enabled: enabled,
            validation_error: None,
            source_roots: vec![root.to_path_buf()],
        }
    }

    struct Fixture {
        _temp: tempfile::TempDir,
        root: PathBuf,
        old: PathBuf,
        neighbours: Vec<(PathBuf, &'static [u8])>,
    }

    const OLD: &[u8] = b"1\n00:00:01,000 --> 00:00:02,000\nSynthetic old line\n";
    const NEW: &[u8] = b"1\n00:00:01,000 --> 00:00:02,000\nSynthetic new line\n";

    fn fixture() -> Fixture {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path().join("library");
        let folder = root.join("Synthetic Show").join("Season 01");
        std::fs::create_dir_all(&folder).expect("folder");
        let old = folder.join("Synthetic.Show.S01E01.eng.srt");
        std::fs::write(&old, OLD).expect("old subtitle");
        let neighbours: Vec<(PathBuf, &'static [u8])> = vec![
            (folder.join("Synthetic.Show.S01E01.mkv"), b"synthetic video"),
            (
                folder.join("Synthetic.Show.S01E01.fre.srt"),
                b"synthetic french",
            ),
            (
                folder.join("Synthetic.Show.S01E02.eng.srt"),
                b"synthetic next episode",
            ),
        ];
        for (path, bytes) in &neighbours {
            std::fs::write(path, bytes).expect("neighbour");
        }
        Fixture {
            _temp: temp,
            root,
            old,
            neighbours,
        }
    }

    impl Fixture {
        fn assert_neighbours_kept(&self) {
            for (path, bytes) in &self.neighbours {
                assert_eq!(std::fs::read(path).expect("neighbour kept"), *bytes);
            }
        }

        fn recycled_payloads(&self) -> Vec<Vec<u8>> {
            let base = self.root.join(".scryer-recycle");
            let mut found = Vec::new();
            let Ok(entries) = std::fs::read_dir(&base) else {
                return found;
            };
            for entry in entries.flatten() {
                if !entry.path().is_dir() {
                    continue;
                }
                for file in walk(&entry.path()) {
                    if file.extension().is_some_and(|ext| ext == "srt") {
                        found.push(std::fs::read(&file).expect("payload"));
                    }
                }
            }
            found
        }

        fn request<'a>(
            &'a self,
            config: &'a RecycleBinConfig,
            new_path: &'a Path,
            recorded_hash: &'a str,
        ) -> SubtitleSwapRequest<'a> {
            SubtitleSwapRequest {
                config,
                old_path: &self.old,
                recorded_hash,
                new_path,
                new_content: NEW,
                title_id: "synthetic-title",
                media_root: Some(crate::stored_paths::path_to_stored_string(&self.root)),
                depth: VerificationDepth::Full,
                reason: SUBTITLE_UPGRADE_RECYCLE_REASON,
                access: Access::Default,
            }
        }
    }

    fn walk(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir).expect("read dir").flatten() {
            let path = entry.path();
            if path.is_dir() {
                out.extend(walk(&path));
            } else {
                out.push(path);
            }
        }
        out
    }

    #[test]
    fn a_full_match_is_what_a_hash_match_scores_and_better_means_a_release_detail_more() {
        assert!(is_full_match(SubtitleScoreKind::Episode, 359));
        assert!(!is_full_match(SubtitleScoreKind::Episode, 358));
        assert!(is_full_match(SubtitleScoreKind::Movie, 119));
        assert!(is_clearly_better(SubtitleScoreKind::Episode, 300, 320));
        assert!(!is_clearly_better(SubtitleScoreKind::Episode, 300, 319));
        assert!(is_clearly_better(SubtitleScoreKind::Movie, 90, 102));
        assert!(!is_clearly_better(SubtitleScoreKind::Movie, 90, 101));
    }

    #[test]
    fn due_and_expiry_times_are_whole_seconds() {
        let now = DateTime::parse_from_rfc3339("2026-12-17T10:00:00.250Z")
            .expect("time")
            .with_timezone(&Utc);
        assert_eq!(
            next_upgrade_due(now).to_rfc3339(),
            "2026-12-17T22:00:01+00:00"
        );
        assert_eq!(
            upgrade_expiry(now, 7).to_rfc3339(),
            "2026-12-24T10:00:01+00:00"
        );
    }

    /// Runs a swap that stops for good right after the old subtitle moved to
    /// the bin, as a killed process does, and returns its recycle entry.
    async fn swap_killed_before_placement(
        fixture: &Fixture,
        config: &RecycleBinConfig,
        new_path: &Path,
    ) -> PathBuf {
        let hash = subtitle_content_hash(OLD);
        set_before_placement_hook_for_tests(|| panic!("synthetic kill"));
        let swap = std::panic::AssertUnwindSafe(swap_subtitle_file(
            fixture.request(config, new_path, &hash),
        ));
        assert!(futures_util::FutureExt::catch_unwind(swap).await.is_err());
        assert!(!fixture.old.exists());
        std::fs::read_dir(&config.base_path)
            .expect("bin")
            .flatten()
            .map(|entry| entry.path())
            .find(|path| path.is_dir())
            .expect("one recycle entry")
    }

    fn manifest_of(entry: &Path) -> RecycleManifest {
        let bytes = std::fs::read(entry.join("manifest.json")).expect("manifest");
        scryer_codec::json::from_slice(&bytes).expect("manifest reads")
    }

    fn change_manifest(entry: &Path, change: impl FnOnce(&mut RecycleManifest)) {
        let mut manifest = manifest_of(entry);
        change(&mut manifest);
        let text = scryer_codec::json::to_string_pretty(&manifest).expect("manifest writes");
        std::fs::write(entry.join("manifest.json"), text).expect("manifest");
    }

    fn started_by_an_earlier_run(manifest: &mut RecycleManifest) {
        manifest
            .swap
            .as_mut()
            .expect("the swap was recorded")
            .run_id = "earlier-run".to_string();
    }

    fn older_than_the_grace_period(manifest: &mut RecycleManifest) {
        manifest.recycled_at = (Utc::now() - Duration::days(30)).to_rfc3339();
    }

    #[tokio::test]
    async fn a_swap_killed_before_the_new_subtitle_arrives_is_undone_at_the_next_start() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let entry = swap_killed_before_placement(&fixture, &config, &fixture.old).await;

        // A swap of this run may still be under way.
        let settled = crate::recycle_bin::settle_interrupted_swaps(&config).await;
        assert_eq!(settled.expect("settle"), 0);
        assert!(!fixture.old.exists());

        change_manifest(&entry, started_by_an_earlier_run);
        let settled = crate::recycle_bin::settle_interrupted_swaps(&config).await;
        assert_eq!(settled.expect("settle"), 1);
        assert_eq!(std::fs::read(&fixture.old).expect("old restored"), OLD);
        assert!(!entry.exists());
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn housekeeping_puts_the_only_copy_back_instead_of_letting_it_expire() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let entry = swap_killed_before_placement(&fixture, &config, &fixture.old).await;
        change_manifest(&entry, older_than_the_grace_period);

        let settled = crate::recycle_bin::reconcile_stale_pending_entries(&config).await;
        assert_eq!(settled.expect("reconcile"), 1);
        assert_eq!(std::fs::read(&fixture.old).expect("old restored"), OLD);
        let purged = crate::recycle_bin::purge_expired(&config).await;
        assert_eq!(purged.expect("purge"), 0);
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn a_swap_killed_after_the_new_subtitle_arrived_is_finished() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let new_path = fixture.old.with_file_name("Synthetic.Show.S01E01.eng.ass");
        let entry = swap_killed_before_placement(&fixture, &config, &new_path).await;
        std::fs::write(&new_path, NEW).expect("the new subtitle arrived");
        change_manifest(&entry, started_by_an_earlier_run);

        let settled = crate::recycle_bin::settle_interrupted_swaps(&config).await;
        assert_eq!(settled.expect("settle"), 1);
        assert!(!fixture.old.exists());
        assert_eq!(std::fs::read(&new_path).expect("new kept"), NEW);
        assert_eq!(fixture.recycled_payloads(), vec![OLD.to_vec()]);
        let manifest = manifest_of(&entry);
        assert_eq!(
            manifest.status.as_deref(),
            Some(crate::recycle_bin::RECYCLE_STATUS_COMMITTED)
        );
        assert_eq!(manifest.swap, None);
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn another_file_under_the_old_name_is_kept_and_the_old_subtitle_gets_full_retention() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let entry = swap_killed_before_placement(&fixture, &config, &fixture.old).await;
        std::fs::write(&fixture.old, b"operator's own subtitle").expect("operator file");
        change_manifest(&entry, older_than_the_grace_period);

        let settled = crate::recycle_bin::reconcile_stale_pending_entries(&config).await;
        assert_eq!(settled.expect("reconcile"), 1);
        assert_eq!(
            std::fs::read(&fixture.old).expect("operator file kept"),
            b"operator's own subtitle"
        );
        let purged = crate::recycle_bin::purge_expired(&config).await;
        assert_eq!(purged.expect("purge"), 0);
        assert_eq!(fixture.recycled_payloads(), vec![OLD.to_vec()]);
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn a_swap_whose_folder_is_away_stays_pending_until_the_folder_is_back() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let entry = swap_killed_before_placement(&fixture, &config, &fixture.old).await;
        change_manifest(&entry, older_than_the_grace_period);
        let folder = fixture.old.parent().expect("folder");
        let away = fixture.root.join("away");
        std::fs::rename(folder, &away).expect("folder goes away");

        let settled = crate::recycle_bin::reconcile_stale_pending_entries(&config).await;
        assert_eq!(settled.expect("reconcile"), 0);
        assert!(!folder.exists());
        let purged = crate::recycle_bin::purge_expired(&config).await;
        assert_eq!(purged.expect("purge"), 0);
        assert_eq!(fixture.recycled_payloads(), vec![OLD.to_vec()]);
        assert!(manifest_of(&entry).swap.is_some());

        std::fs::rename(&away, folder).expect("folder is back");
        let settled = crate::recycle_bin::reconcile_stale_pending_entries(&config).await;
        assert_eq!(settled.expect("reconcile"), 1);
        assert_eq!(std::fs::read(&fixture.old).expect("old restored"), OLD);
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn an_unedited_subtitle_goes_to_the_bin_and_the_new_one_takes_its_place() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let hash = subtitle_content_hash(OLD);
        let swap = swap_subtitle_file(fixture.request(&config, &fixture.old, &hash))
            .await
            .expect("swap");
        assert_eq!(swap, SubtitleSwap::Replaced);
        assert_eq!(std::fs::read(&fixture.old).expect("new in place"), NEW);
        assert_eq!(fixture.recycled_payloads(), vec![OLD.to_vec()]);
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn a_new_name_keeps_the_old_one_in_the_bin_and_writes_the_new_one_beside_it() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let hash = subtitle_content_hash(OLD);
        let new_path = fixture.old.with_file_name("Synthetic.Show.S01E01.eng.ass");
        let swap = swap_subtitle_file(fixture.request(&config, &new_path, &hash))
            .await
            .expect("swap");
        assert_eq!(swap, SubtitleSwap::Replaced);
        assert!(!fixture.old.exists());
        assert_eq!(std::fs::read(&new_path).expect("new"), NEW);
        assert_eq!(fixture.recycled_payloads(), vec![OLD.to_vec()]);
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn an_edited_subtitle_is_never_touched() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let hash = subtitle_content_hash(b"what Scryer wrote before the operator edited it");
        let swap = swap_subtitle_file(fixture.request(&config, &fixture.old, &hash))
            .await
            .expect("swap");
        assert_eq!(swap, SubtitleSwap::Edited);
        assert_eq!(std::fs::read(&fixture.old).expect("old kept"), OLD);
        assert!(fixture.recycled_payloads().is_empty());
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn an_unknown_hash_counts_as_edited() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let swap = swap_subtitle_file(fixture.request(&config, &fixture.old, ""))
            .await
            .expect("swap");
        assert_eq!(swap, SubtitleSwap::Edited);
        assert_eq!(std::fs::read(&fixture.old).expect("old kept"), OLD);
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn a_missing_subtitle_counts_as_edited_and_nothing_is_written() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        std::fs::remove_file(&fixture.old).expect("remove fixture");
        let hash = subtitle_content_hash(OLD);
        let swap = swap_subtitle_file(fixture.request(&config, &fixture.old, &hash))
            .await
            .expect("swap");
        assert_eq!(swap, SubtitleSwap::Edited);
        assert!(!fixture.old.exists());
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn with_the_bin_off_nothing_is_replaced_or_deleted() {
        let fixture = fixture();
        let config = bin(&fixture.root, false);
        let hash = subtitle_content_hash(OLD);
        let swap = swap_subtitle_file(fixture.request(&config, &fixture.old, &hash))
            .await
            .expect("swap");
        assert_eq!(swap, SubtitleSwap::BinUnavailable);
        assert_eq!(std::fs::read(&fixture.old).expect("old kept"), OLD);
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn a_taken_new_name_is_refused_before_the_old_subtitle_moves() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let hash = subtitle_content_hash(OLD);
        let taken = fixture.old.with_file_name("Synthetic.Show.S01E01.eng.ass");
        std::fs::write(&taken, b"operator's own subtitle").expect("taken");
        let swap = swap_subtitle_file(fixture.request(&config, &taken, &hash))
            .await
            .expect("swap");
        assert_eq!(swap, SubtitleSwap::DestinationTaken);
        assert_eq!(std::fs::read(&fixture.old).expect("old kept"), OLD);
        assert_eq!(
            std::fs::read(&taken).expect("taken kept"),
            b"operator's own subtitle"
        );
        assert!(!fixture.root.join(".scryer-recycle").exists());
        let hidden = walk(fixture.old.parent().expect("folder"))
            .into_iter()
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with('.'))
            })
            .collect::<Vec<_>>();
        assert!(hidden.is_empty(), "{hidden:?}");
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn a_failed_placement_under_the_same_name_puts_the_old_subtitle_back() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let hash = subtitle_content_hash(OLD);
        let folder = fixture.old.parent().expect("folder").to_path_buf();
        set_before_placement_hook_for_tests(move || remove_staged_partials_for_tests(&folder));
        let mut request = fixture.request(&config, &fixture.old, &hash);
        request.reason = SUBTITLE_ADJUSTED_RECYCLE_REASON;
        let error = swap_subtitle_file(request)
            .await
            .expect_err("placement fails");
        assert!(matches!(error, AppError::Repository(_)), "{error:?}");
        assert_eq!(std::fs::read(&fixture.old).expect("old restored"), OLD);
        assert!(fixture.recycled_payloads().is_empty());
        fixture.assert_neighbours_kept();
    }

    #[tokio::test]
    async fn a_failed_placement_puts_the_old_subtitle_back_and_keeps_what_was_there() {
        let fixture = fixture();
        let config = bin(&fixture.root, true);
        let hash = subtitle_content_hash(OLD);
        // The new name is taken after it was checked: it is never replaced,
        // so the swap fails after the old file moved and puts it back.
        let taken = fixture.old.with_file_name("Synthetic.Show.S01E01.eng.ass");
        std::fs::write(&taken, b"operator's own subtitle").expect("taken");
        let error = swap_checked_subtitle_file(fixture.request(&config, &taken, &hash))
            .await
            .expect_err("placement refused");
        assert!(matches!(error, AppError::Repository(_)), "{error:?}");
        assert_eq!(std::fs::read(&fixture.old).expect("old restored"), OLD);
        assert_eq!(
            std::fs::read(&taken).expect("taken kept"),
            b"operator's own subtitle"
        );
        assert!(fixture.recycled_payloads().is_empty());
        let staged_left = walk(fixture.old.parent().expect("folder"))
            .into_iter()
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with('.'))
            })
            .collect::<Vec<_>>();
        assert!(staged_left.is_empty(), "{staged_left:?}");
        fixture.assert_neighbours_kept();
    }
}
