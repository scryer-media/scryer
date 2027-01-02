//! Where a finished download is on a network share Scryer holds.
//!
//! Weaver can send a finished job to a network share, and names the server,
//! the share and the job's folder in it. Scryer reaches that folder when it
//! holds the same share itself, under the folder its files appear in.

use crate::disk::network_shares::NetworkShareRecord;
use crate::{AppError, AppResult, AppUseCase, RemotePathMappingOutcome};
use scryer_domain::{CompletedDownload, DestDirOrigin, DownloadOutputShare};

/// The longest folder path taken from a client.
const MAX_PATH_BYTES: usize = 32 * 1024;
/// The deepest folder path taken from a client.
const MAX_PATH_DEPTH: usize = 1024;

/// A reported folder, on the one held share it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HeldShareFolder {
    pub(crate) share_id: String,
    /// The folder the share's files appear under.
    pub(crate) root: String,
    /// The job's folder, always below `root`.
    pub(crate) path: String,
}

/// Why a reported folder is not used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OutputShareMiss {
    /// It names the share itself, which is never one job's folder.
    ShareRoot,
    /// Its folder is not a plain path below the share.
    PathRefused,
    /// Its folder is longer or deeper than any real one.
    PathTooLong,
    /// Scryer holds no such share.
    NotHeld,
    /// Scryer holds more than one such share, so which is meant is unclear.
    Ambiguous,
    /// The held share's own record cannot be used.
    ShareUnusable,
}

/// What the held shares did to a completed download's path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HeldShareOutcome {
    /// The path is now the job's folder on a held share.
    Applied(HeldShareFolder),
    /// A mapping or an earlier match already settled the path.
    AlreadySettled,
    /// The client names no share.
    NotReported,
    /// The share the client names was not matched; the path is unchanged.
    Missed(OutputShareMiss),
}

/// The folder a client reported, on the one held share of that server and
/// name. The ports are not compared, because the client does not report one:
/// two held shares that differ only by port are ambiguous.
pub(crate) fn resolve_output_share(
    location: &DownloadOutputShare,
    held: &[NetworkShareRecord],
) -> Result<HeldShareFolder, OutputShareMiss> {
    let folder = share_folder(&location.path)?;
    let host = comparable_host(&location.host);
    let share = comparable_share(&location.share);
    let mut matches = held.iter().filter(|record| {
        comparable_host(&record.host) == host && comparable_share(&record.share) == share
    });
    let record = matches.next().ok_or(OutputShareMiss::NotHeld)?;
    if matches.next().is_some() {
        return Err(OutputShareMiss::Ambiguous);
    }
    let root = record.root().map_err(|_| OutputShareMiss::ShareUnusable)?;
    Ok(HeldShareFolder {
        share_id: record.id.clone(),
        path: format!("{}/{folder}", root.trim_end_matches('/')),
        root,
    })
}

fn comparable_host(host: &str) -> String {
    let host = host.trim();
    host.strip_suffix('.').unwrap_or(host).to_ascii_lowercase()
}

fn comparable_share(share: &str) -> String {
    share.trim().to_lowercase()
}

/// The folder below the share, without its outer slashes. The path is
/// another service's text, so anything but plain names is refused.
fn share_folder(path: &str) -> Result<&str, OutputShareMiss> {
    if path.len() > MAX_PATH_BYTES {
        return Err(OutputShareMiss::PathTooLong);
    }
    let folder = path.strip_prefix('/').unwrap_or(path);
    let folder = folder.strip_suffix('/').unwrap_or(folder);
    if folder.is_empty() {
        return Err(OutputShareMiss::ShareRoot);
    }
    if folder.contains(['\\', '\0'])
        || folder
            .split('/')
            .any(|name| matches!(name, "" | "." | ".."))
    {
        return Err(OutputShareMiss::PathRefused);
    }
    if folder.split('/').count() > MAX_PATH_DEPTH {
        return Err(OutputShareMiss::PathTooLong);
    }
    Ok(folder)
}

/// Point a completed download at its folder on a held share. A mapping the
/// operator typed goes first, and a path settled once stays.
pub(crate) fn apply_held_share_to_completed_download(
    completed: &mut CompletedDownload,
    mapping: RemotePathMappingOutcome,
    held: &[NetworkShareRecord],
) -> HeldShareOutcome {
    if let Some(settled) = settled_without_shares(completed, mapping) {
        return settled;
    }
    let Some(location) = completed.output_share.as_ref() else {
        return HeldShareOutcome::NotReported;
    };
    match resolve_output_share(location, held) {
        Ok(folder) => {
            tracing::info!(
                client_id = %completed.client_id,
                download_client_item_id = %completed.download_client_item_id,
                share_id = %folder.share_id,
                share_root = %folder.root,
                "completed download found on a network share"
            );
            completed.dest_dir.clone_from(&folder.path);
            completed.dest_dir_origin = DestDirOrigin::HeldShare;
            HeldShareOutcome::Applied(folder)
        }
        Err(miss) => {
            tracing::debug!(
                client_id = %completed.client_id,
                download_client_item_id = %completed.download_client_item_id,
                reason = ?miss,
                "the network share a completed download names was not matched"
            );
            HeldShareOutcome::Missed(miss)
        }
    }
}

/// The outcome when it does not depend on which shares are held.
fn settled_without_shares(
    completed: &CompletedDownload,
    mapping: RemotePathMappingOutcome,
) -> Option<HeldShareOutcome> {
    match mapping {
        RemotePathMappingOutcome::Applied | RemotePathMappingOutcome::AlreadyApplied => {
            return Some(HeldShareOutcome::AlreadySettled);
        }
        RemotePathMappingOutcome::NoneApplied => {}
    }
    match completed.dest_dir_origin {
        DestDirOrigin::HeldShare | DestDirOrigin::Unknown => Some(HeldShareOutcome::AlreadySettled),
        DestDirOrigin::Client if completed.output_share.is_none() => {
            Some(HeldShareOutcome::NotReported)
        }
        DestDirOrigin::Client => None,
    }
}

/// [`apply_held_share_to_completed_download`] with the stored shares, which
/// are read only when they can decide something.
pub(crate) async fn settle_from_held_shares(
    app: &AppUseCase,
    completed: &mut CompletedDownload,
    mapping: RemotePathMappingOutcome,
) -> AppResult<HeldShareOutcome> {
    if let Some(settled) = settled_without_shares(completed, mapping) {
        return Ok(settled);
    }
    let held = app.services.catalog.network_shares.list().await?;
    Ok(apply_held_share_to_completed_download(
        completed, mapping, &held,
    ))
}

/// Why a cleanup keeps a download's files: they were found on a held share,
/// and where they are can no longer be told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShareCleanupRefusal {
    /// The share the client names no longer resolves.
    Unresolved(OutputShareMiss),
    /// The share now resolves to another folder than the one saved.
    Moved,
    /// The client no longer names the share.
    NotReported,
    /// How the path was settled is not known to this build.
    OriginUnknown,
}

impl ShareCleanupRefusal {
    pub(crate) fn into_error(self) -> AppError {
        let message = match self {
            ShareCleanupRefusal::Unresolved(OutputShareMiss::Ambiguous) => {
                "the payload is on a network share that more than one added share matches; retaining the files"
            }
            ShareCleanupRefusal::Unresolved(
                OutputShareMiss::ShareRoot
                | OutputShareMiss::PathRefused
                | OutputShareMiss::PathTooLong
                | OutputShareMiss::NotHeld
                | OutputShareMiss::ShareUnusable,
            ) => {
                "the payload is on a network share that is no longer available here; retaining the files"
            }
            ShareCleanupRefusal::Moved => {
                "the payload's network share now resolves to another folder; retaining the files"
            }
            ShareCleanupRefusal::NotReported => {
                "the payload was imported from a network share the client no longer names; retaining the files"
            }
            ShareCleanupRefusal::OriginUnknown => {
                "how the payload's location was found is unknown; retaining the files"
            }
        };
        AppError::validation_refused(crate::ImportReason::PayloadShareLocationUnresolved, message)
    }
}

/// Settle where a cleanup looks for a download, after the operator's
/// mappings. A location saved from a held share must still resolve to the
/// same folder; it is never exchanged for the client's own path.
pub(crate) async fn settle_cleanup_location(
    app: &AppUseCase,
    completed: &mut CompletedDownload,
    mapping: RemotePathMappingOutcome,
) -> AppResult<Result<HeldShareOutcome, ShareCleanupRefusal>> {
    match completed.dest_dir_origin {
        DestDirOrigin::Client => settle_from_held_shares(app, completed, mapping)
            .await
            .map(Ok),
        DestDirOrigin::Unknown => Ok(Err(ShareCleanupRefusal::OriginUnknown)),
        DestDirOrigin::HeldShare => {
            let Some(location) = completed.output_share.as_ref() else {
                return Ok(Err(ShareCleanupRefusal::NotReported));
            };
            let held = app.services.catalog.network_shares.list().await?;
            Ok(match resolve_output_share(location, &held) {
                Ok(folder) if folder.path == completed.dest_dir => {
                    Ok(HeldShareOutcome::AlreadySettled)
                }
                Ok(_) => Err(ShareCleanupRefusal::Moved),
                Err(miss) => Err(ShareCleanupRefusal::Unresolved(miss)),
            })
        }
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;
    use crate::apply_remote_path_mappings_to_completed_download;
    use crate::parse_download_client_remote_path_mappings;

    fn held(id: &str, host: &str, port: u16, share: &str) -> NetworkShareRecord {
        NetworkShareRecord {
            id: id.to_owned(),
            host: host.to_owned(),
            port,
            share: share.to_owned(),
            username: String::new(),
            password: String::new(),
            domain: String::new(),
            require_encryption: false,
            created_at: chrono::DateTime::UNIX_EPOCH,
            updated_at: chrono::DateTime::UNIX_EPOCH,
        }
    }

    fn at(host: &str, share: &str, path: &str) -> DownloadOutputShare {
        DownloadOutputShare {
            share_id: 9,
            host: host.to_owned(),
            share: share.to_owned(),
            path: path.to_owned(),
        }
    }

    fn finished(output_share: Option<DownloadOutputShare>) -> CompletedDownload {
        CompletedDownload {
            output_share,
            dest_dir_origin: DestDirOrigin::Client,
            content: scryer_domain::DownloadContent::Own,
            client_job_protocol: None,
            subtitle_paths: Vec::new(),
            client_type: "weaver".to_owned(),
            client_id: "client-1".to_owned(),
            download_client_item_id: "7".to_owned(),
            download_id: None,
            name: "Job".to_owned(),
            release_name: None,
            dest_dir: "/weaver/complete/Job".to_owned(),
            category: None,
            size_bytes: None,
            completed_at: None,
            parameters: Vec::new(),
            posted_file_names: Vec::new(),
        }
    }

    fn resolved(
        location: &DownloadOutputShare,
        shares: &[NetworkShareRecord],
    ) -> Result<String, OutputShareMiss> {
        resolve_output_share(location, shares).map(|folder| folder.path)
    }

    #[test]
    fn a_location_matches_the_one_held_share_it_names() {
        let nas = held("one", "nas.test", 445, "media");
        let shares = [nas.clone(), held("two", "nas.test", 445, "other")];
        for (host, share) in [
            ("nas.test", "media"),
            ("NAS.Test", "media"),
            ("nas.test.", "media"),
            (" nas.test ", " media "),
            ("nas.test", "Media"),
        ] {
            assert_eq!(
                resolved(&at(host, share, "tv/Job"), &shares).as_deref(),
                Ok("/smb/nas.test/media/tv/Job"),
                "{host} {share}"
            );
        }
        for (host, share) in [
            ("nas", "media"),
            ("192.0.2.7", "media"),
            ("nas.test", "films"),
            ("", "media"),
            ("nas.test", ""),
        ] {
            assert_eq!(
                resolved(&at(host, share, "tv/Job"), &shares),
                Err(OutputShareMiss::NotHeld),
                "{host} {share}"
            );
        }
        assert_eq!(
            resolved(&at("nas.test", "media", "Job"), &[]),
            Err(OutputShareMiss::NotHeld)
        );
    }

    #[test]
    fn the_port_is_the_held_shares_own_and_two_ports_are_ambiguous() {
        let other_port = held("one", "nas.test", 1445, "media");
        let location = at("nas.test", "media", "Job");
        assert_eq!(
            resolved(&location, std::slice::from_ref(&other_port)).as_deref(),
            Ok("/smb/nas.test:1445/media/Job")
        );
        assert_eq!(
            resolved(
                &location,
                &[other_port, held("two", "nas.test", 445, "media")]
            ),
            Err(OutputShareMiss::Ambiguous)
        );
        assert_eq!(
            resolved(&location, &[held("one", "nas.test", 0, "media")]),
            Err(OutputShareMiss::ShareUnusable)
        );
    }

    #[test]
    fn only_a_plain_path_below_the_share_is_taken() {
        let shares = [held("one", "nas.test", 445, "media")];
        let folder = |path: &str| resolved(&at("nas.test", "media", path), &shares);
        for path in ["tv/Job", "/tv/Job", "tv/Job/", "/tv/Job/"] {
            assert_eq!(folder(path).as_deref(), Ok("/smb/nas.test/media/tv/Job"));
        }
        for path in ["", "/", "//"] {
            assert_eq!(folder(path), Err(OutputShareMiss::ShareRoot), "{path:?}");
        }
        for path in [
            ".",
            "..",
            "../Job",
            "tv/../../Job",
            "tv/./Job",
            "tv//Job",
            "//tv/Job",
            "tv\\Job",
            "tv/Job\0",
        ] {
            assert_eq!(folder(path), Err(OutputShareMiss::PathRefused), "{path:?}");
        }
        assert_eq!(
            folder(&"a".repeat(MAX_PATH_BYTES + 1)),
            Err(OutputShareMiss::PathTooLong)
        );
        assert_eq!(
            folder(&vec!["a"; MAX_PATH_DEPTH + 1].join("/")),
            Err(OutputShareMiss::PathTooLong)
        );
        assert!(folder(&vec!["a"; MAX_PATH_DEPTH].join("/")).is_ok());
    }

    #[test]
    fn a_path_found_on_a_share_is_settled_once() {
        let shares = [held("one", "nas.test", 445, "media")];
        let everything =
            parse_download_client_remote_path_mappings(r#"{"remote_path_mappings":"/ => /mnt"}"#)
                .expect("a mapping");
        let mut completed = finished(Some(at("nas.test", "media", "tv/Job")));

        let outcome = apply_held_share_to_completed_download(
            &mut completed,
            RemotePathMappingOutcome::NoneApplied,
            &shares,
        );
        assert!(matches!(outcome, HeldShareOutcome::Applied(_)));
        assert_eq!(completed.dest_dir, "/smb/nas.test/media/tv/Job");
        assert_eq!(completed.dest_dir_origin, DestDirOrigin::HeldShare);

        // A mapping of everything, typed since, and the share gone.
        let mapping = apply_remote_path_mappings_to_completed_download(&mut completed, &everything);
        assert_eq!(mapping, RemotePathMappingOutcome::AlreadyApplied);
        for mapping in [mapping, RemotePathMappingOutcome::NoneApplied] {
            assert_eq!(
                apply_held_share_to_completed_download(&mut completed, mapping, &[]),
                HeldShareOutcome::AlreadySettled
            );
        }
        assert_eq!(completed.dest_dir, "/smb/nas.test/media/tv/Job");
    }

    #[test]
    fn a_typed_mapping_that_matches_goes_first() {
        let shares = [held("one", "nas.test", 445, "media")];
        let mappings = parse_download_client_remote_path_mappings(
            r#"{"remote_path_mappings":"/weaver => /mnt/weaver"}"#,
        )
        .expect("a mapping");
        let mut completed = finished(Some(at("nas.test", "media", "tv/Job")));
        for _ in 0..2 {
            let mapping =
                apply_remote_path_mappings_to_completed_download(&mut completed, &mappings);
            assert_eq!(
                apply_held_share_to_completed_download(&mut completed, mapping, &shares),
                HeldShareOutcome::AlreadySettled
            );
            assert_eq!(completed.dest_dir, "/mnt/weaver/complete/Job");
            assert_eq!(completed.dest_dir_origin, DestDirOrigin::Client);
        }
    }

    #[test]
    fn a_location_that_matches_nothing_leaves_the_reported_path() {
        for (location, expected) in [
            (None, HeldShareOutcome::NotReported),
            (
                Some(at("nas.test", "media", "tv/Job")),
                HeldShareOutcome::Missed(OutputShareMiss::NotHeld),
            ),
        ] {
            let mut completed = finished(location);
            assert_eq!(
                apply_held_share_to_completed_download(
                    &mut completed,
                    RemotePathMappingOutcome::NoneApplied,
                    &[],
                ),
                expected
            );
            assert_eq!(completed.dest_dir, "/weaver/complete/Job");
            assert_eq!(completed.dest_dir_origin, DestDirOrigin::Client);
        }
    }

    // Rows are saved with import requests and cleanup plans: one written
    // before the fields existed, and one of a newer build, still read.
    #[test]
    fn saved_rows_read_with_and_without_the_new_fields() {
        let mut row = finished(Some(at("nas.test", "media", "tv/Job")));
        row.dest_dir_origin = DestDirOrigin::HeldShare;
        let mut saved = serde_json::to_value(&row).expect("a saved row");
        let read = |saved: &serde_json::Value| {
            serde_json::from_value::<CompletedDownload>(saved.clone()).expect("a readable row")
        };
        assert_eq!(read(&saved).output_share, row.output_share);
        assert_eq!(read(&saved).dest_dir_origin, DestDirOrigin::HeldShare);

        saved["dest_dir_origin"] = "somewhere_new".into();
        assert_eq!(read(&saved).dest_dir_origin, DestDirOrigin::Unknown);

        let fields = saved.as_object_mut().expect("an object");
        fields.remove("output_share");
        fields.remove("dest_dir_origin");
        assert_eq!(read(&saved).output_share, None);
        assert_eq!(read(&saved).dest_dir_origin, DestDirOrigin::Client);
    }
}
