use super::*;
use crate::weaver_link::WeaverLinkReason;
use std::collections::{HashMap, HashSet};
use tracing::warn;

fn health_library_root_label(root: &crate::catalog_workflow::LibraryRootFolder) -> String {
    let facet = crate::facet_definition(&root.facet).label;
    format!("{} ({facet})", root.library_name)
}

fn path_overlaps(left: &str, right: &str) -> bool {
    crate::catalog_workflow::library_root_paths_overlap(left, right)
}

fn download_client_status_health_results(
    config_name: &str,
    status: &DownloadClientStatus,
    has_remote_path_mappings: bool,
    library_roots: &[String],
) -> Vec<HealthCheckResult> {
    let unresolved_roots = status
        .remote_output_roots
        .iter()
        .map(|path| path.trim())
        .filter(|path| !path.is_empty())
        .filter(|path| {
            crate::disk::Disk::process()
                .follow_blocking(std::path::Path::new(path))
                .exists()
                != Some(true)
        })
        .map(ToString::to_string)
        .collect::<Vec<_>>();

    let overlapping_roots = status
        .remote_output_roots
        .iter()
        .filter_map(|download_root| {
            library_roots
                .iter()
                .find(|library_root| path_overlaps(download_root, library_root))
                .map(|library_root| {
                    format!("{} overlaps {}", download_root.trim(), library_root.trim())
                })
        })
        .collect::<Vec<_>>();

    let mut results = Vec::new();
    if !unresolved_roots.is_empty()
        && (status.is_localhost == Some(false) || has_remote_path_mappings)
    {
        results.push(HealthCheckResult {
            source: HealthCheckSource::DownloadClient,
            status: HealthCheckStatus::Warning,
            message: format!(
                "Download client '{}' reports output paths that Scryer still cannot access after remote path mapping: {}. Check remote path mappings and container volume mounts.",
                config_name,
                unresolved_roots.join(", ")
            ),
            reason: None,
            facts: Vec::new(),
        });
    }

    if !overlapping_roots.is_empty() {
        results.push(HealthCheckResult {
            source: HealthCheckSource::DownloadClient,
            status: HealthCheckStatus::Warning,
            message: format!(
                "Download client '{}' reports output roots that overlap library roots: {}. Separate download and library folders to avoid blocked completed-download imports.",
                config_name,
                overlapping_roots.join(", ")
            ),
            reason: None,
            facts: Vec::new(),
        });
    }

    results
}

fn release_age_unknown_health_results(
    pending_releases: impl IntoIterator<Item = PendingRelease>,
) -> Vec<HealthCheckResult> {
    let mut by_indexer = HashMap::<String, (usize, String)>::new();
    for pending in pending_releases {
        let indexer = pending
            .indexer_id
            .or(pending.indexer_source)
            .unwrap_or_else(|| "unknown indexer".to_string());
        let entry = by_indexer
            .entry(indexer)
            .or_insert((0, pending.last_observed_at.clone()));
        entry.0 += 1;
        if pending.last_observed_at > entry.1 {
            entry.1 = pending.last_observed_at;
        }
    }

    let mut results = by_indexer
        .into_iter()
        .map(|(indexer, (count, last_observed_at))| HealthCheckResult {
            source: HealthCheckSource::ReleaseAgeUnknown,
            status: HealthCheckStatus::Warning,
            message: format!(
                "Indexer '{indexer}' has {count} pending release(s) with an unknown publication time (last observed {last_observed_at}). They will remain pending until a later feed observation supplies a valid publication time or they require review."
            ),
            reason: None,
            facts: Vec::new(),
        })
        .collect::<Vec<_>>();
    results.sort_by(|left, right| left.message.cmp(&right.message));
    results
}

/// Archive workspace scratch, from the extraction records and the last
/// orphan sweep; nothing on disk is read. Scratch in use is reported as
/// `Ok`; blocked extractions and unmarked entries warn.
fn archive_workspace_health_results(
    scratch: crate::ArchiveScratchSummary,
    last_sweep: Option<crate::import::archive_extraction::OrphanSweep>,
) -> Vec<HealthCheckResult> {
    let mut results = Vec::new();
    if scratch.workspaces > 0 {
        results.push(HealthCheckResult {
            source: HealthCheckSource::ArchiveWorkspaces,
            status: HealthCheckStatus::Ok,
            message: format!(
                "{} download workspace(s) hold {} byte(s) of extracted archives",
                scratch.workspaces, scratch.bytes
            ),
            reason: Some(HealthCheckReason::ArchiveScratchInUse),
            facts: vec![("workspaces", scratch.workspaces), ("bytes", scratch.bytes)],
        });
    }
    if scratch.blocked > 0 {
        results.push(HealthCheckResult {
            source: HealthCheckSource::ArchiveWorkspaces,
            status: HealthCheckStatus::Warning,
            message: format!(
                "{} download(s) failed to extract on every attempt; retry their import to try again",
                scratch.blocked
            ),
            reason: Some(HealthCheckReason::ArchiveExtractionsBlocked),
            facts: vec![("blocked", scratch.blocked)],
        });
    }
    if let Some(unmarked) = last_sweep
        .map(|sweep| sweep.unmarked as u64)
        .filter(|unmarked| *unmarked > 0)
    {
        results.push(HealthCheckResult {
            source: HealthCheckSource::ArchiveWorkspaces,
            status: HealthCheckStatus::Warning,
            message: format!(
                "{unmarked} entr(ies) in library roots' .scry-ex folders were not made by Scryer and are left in place"
            ),
            reason: Some(HealthCheckReason::ArchiveUnmarkedEntries),
            facts: vec![("unmarked", unmarked)],
        });
    }
    results
}

/// The health check a result comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HealthCheckSource {
    /// Scratch held by archive extractions.
    ArchiveWorkspaces,
    /// Free space under the library roots.
    DiskSpace,
    /// Configured download clients and the paths they report.
    DownloadClient,
    /// Configured indexers.
    Indexer,
    /// The recycle bin's location.
    RecycleBin,
    /// Pending releases whose publication time is not known.
    ReleaseAgeUnknown,
    /// The library root folders.
    RootFolder,
    /// Stored titles and libraries whose facet cannot be read.
    UnreadableFacets,
}

impl HealthCheckSource {
    /// Every source. A healthy one produces no result at all, so the gauges
    /// walk this list: without it, "everything is fine" and "the check never
    /// ran" would look the same on the scrape.
    pub const ALL: &'static [Self] = &[
        Self::ArchiveWorkspaces,
        Self::DiskSpace,
        Self::DownloadClient,
        Self::Indexer,
        Self::RecycleBin,
        Self::ReleaseAgeUnknown,
        Self::RootFolder,
        Self::UnreadableFacets,
    ];

    /// The stable name sent for this source.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ArchiveWorkspaces => "ArchiveWorkspaces",
            Self::DiskSpace => "DiskSpace",
            Self::DownloadClient => "DownloadClient",
            Self::Indexer => "Indexer",
            Self::RecycleBin => "RecycleBin",
            Self::ReleaseAgeUnknown => "ReleaseAgeUnknown",
            Self::RootFolder => "RootFolder",
            Self::UnreadableFacets => "UnreadableFacets",
        }
    }

    /// The source a name stands for; `None` for a name this enum does not own.
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|source| source.as_str() == name)
    }
}

/// The condition a health check reports, for the checks that name one. Each
/// result carries its counts as facts beside the sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HealthCheckReason {
    /// Downloads' extraction workspaces hold scratch on disk; facts
    /// `workspaces` and `bytes`.
    ArchiveScratchInUse,
    /// Downloads whose extraction failed on every attempt and waits for an
    /// operator retry; fact `blocked`.
    ArchiveExtractionsBlocked,
    /// Entries in a library root's extraction folder that Scryer cannot
    /// prove it made, found by the last sweep and left in place; fact
    /// `unmarked`.
    ArchiveUnmarkedEntries,
    /// Stored titles or libraries whose facet this version cannot read, so
    /// nothing is done for them; facts `titles` and `libraries`.
    FacetUnreadable,
    /// Weaver download clients whose link cannot be used, sent under the
    /// link's own code; fact `clients`.
    WeaverLink(WeaverLinkReason),
    /// A library root on a network share that gave no usable answer, sent
    /// under the share's own code.
    NetworkShare(FsSafetyReason),
}

impl HealthCheckReason {
    pub const ALL: &'static [Self] = &[
        Self::ArchiveScratchInUse,
        Self::ArchiveExtractionsBlocked,
        Self::ArchiveUnmarkedEntries,
        Self::FacetUnreadable,
        // The reasons that stop a saved link.
        Self::WeaverLink(WeaverLinkReason::Ended),
        Self::WeaverLink(WeaverLinkReason::ClientRejected),
        Self::WeaverLink(WeaverLinkReason::AddressChanged),
        // The reasons a share's fault is given.
        Self::NetworkShare(FsSafetyReason::NetworkShareNotConnected),
        Self::NetworkShare(FsSafetyReason::NetworkShareAccessDenied),
        Self::NetworkShare(FsSafetyReason::NetworkShareUnreachable),
        Self::NetworkShare(FsSafetyReason::NetworkShareUnreadable),
    ];

    /// The stable code sent for this reason.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ArchiveScratchInUse => "ARCHIVE_WORKSPACE_SCRATCH_IN_USE",
            Self::ArchiveExtractionsBlocked => "ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED",
            Self::ArchiveUnmarkedEntries => "ARCHIVE_WORKSPACE_UNMARKED_ENTRIES",
            Self::FacetUnreadable => "CATALOG_FACET_UNREADABLE",
            Self::WeaverLink(reason) => reason.code(),
            Self::NetworkShare(reason) => reason.code(),
        }
    }

    /// The reason a code names; `None` for a code this enum does not own.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|reason| reason.as_str() == code)
    }
}

/// A warning when stored titles or libraries were left out of every workflow
/// because their facet cannot be read.
fn unreadable_facet_health_result(titles: u64, libraries: u64) -> Option<HealthCheckResult> {
    (titles > 0 || libraries > 0).then(|| HealthCheckResult {
        source: HealthCheckSource::UnreadableFacets,
        status: HealthCheckStatus::Warning,
        message: format!(
            "{titles} title(s) and {libraries} librar(ies) have a media type this version of Scryer cannot read; nothing is done for them and their files are left in place"
        ),
        reason: Some(HealthCheckReason::FacetUnreadable),
        facts: vec![("titles", titles), ("libraries", libraries)],
    })
}

/// Statuses in increasing severity, so "worst wins" is a max over this order.
const HEALTH_CHECK_STATUSES: [HealthCheckStatus; 3] = [
    HealthCheckStatus::Ok,
    HealthCheckStatus::Warning,
    HealthCheckStatus::Error,
];

fn health_status_severity(status: &HealthCheckStatus) -> u8 {
    match status {
        HealthCheckStatus::Ok => 0,
        HealthCheckStatus::Warning => 1,
        HealthCheckStatus::Error => 2,
    }
}

/// The `(source, status, value)` triples describing the current health state.
///
/// Each source contributes one row per status: `1` for the worst status any of
/// its results reported (`Ok` when it reported nothing, which is how a passing
/// check looks) and `0` for the others. Emitting the zeros keeps every series
/// present, so an alert can be written as `== 1` without absent-handling, and
/// a source that recovers visibly drops back to `Ok` instead of leaving a stale
/// `Error` series behind.
///
/// Results are aggregated per source on purpose: the per-client and per-indexer
/// detail lives in the message text, and turning client or indexer names into
/// label values would make the series count grow with the operator's config.
fn health_status_gauge_values(
    results: &[HealthCheckResult],
) -> Vec<(&'static str, &'static str, f64)> {
    HealthCheckSource::ALL
        .iter()
        .flat_map(|source| {
            // A source that reported nothing is healthy, so start at `Ok` and
            // let the worst result it did report win.
            let mut worst = health_status_severity(&HealthCheckStatus::Ok);
            for result in results.iter().filter(|result| result.source == *source) {
                worst = worst.max(health_status_severity(&result.status));
            }
            HEALTH_CHECK_STATUSES.into_iter().map(move |status| {
                let value = if health_status_severity(&status) == worst {
                    1.0
                } else {
                    0.0
                };
                (source.as_str(), status.as_str(), value)
            })
        })
        .collect()
}

fn record_health_check_gauges(results: &[HealthCheckResult]) {
    for (source, status, value) in health_status_gauge_values(results) {
        metrics::gauge!(
            crate::metrics_support::HEALTH_CHECK_STATUS,
            "source" => source,
            "status" => status
        )
        .set(value);
    }
}

impl AppUseCase {
    /// Run all health checks and return results.
    pub async fn run_health_checks(&self) -> Vec<HealthCheckResult> {
        let mut results = Vec::new();
        results.extend(self.check_download_clients().await);
        results.extend(self.check_indexers().await);
        results.extend(self.check_root_folders().await);
        results.extend(self.check_recycle_bin_config().await);
        results.extend(self.check_disk_space_health().await);
        results.extend(self.check_release_age_unknown_pending().await);
        results.extend(self.check_archive_workspaces().await);
        results.extend(self.check_unreadable_facets().await);
        record_health_check_gauges(&results);
        results
    }

    /// One grouped count of the titles and a read of the few libraries.
    async fn check_unreadable_facets(&self) -> Option<HealthCheckResult> {
        let catalog = &self.services.catalog;
        match tokio::try_join!(
            catalog.titles.title_counts(),
            catalog.libraries.list_unreadable()
        ) {
            Ok((titles, libraries)) => {
                unreadable_facet_health_result(titles.unreadable as u64, libraries.len() as u64)
            }
            Err(error) => {
                warn!(error = %error, "health check: failed to count unreadable media types");
                None
            }
        }
    }

    async fn check_archive_workspaces(&self) -> Vec<HealthCheckResult> {
        match self
            .services
            .workflow
            .archive_extractions
            .scratch_summary()
            .await
        {
            Ok(scratch) => archive_workspace_health_results(
                scratch,
                self.runtime
                    .imports
                    .archive_workspace_upkeep
                    .last_orphan_sweep(),
            ),
            Err(error) => {
                warn!(error = %error, "health check: failed to summarize archive workspaces");
                Vec::new()
            }
        }
    }

    async fn check_release_age_unknown_pending(&self) -> Vec<HealthCheckResult> {
        match self
            .services
            .workflow
            .pending_releases
            .list_active_release_age_unknown_pending_releases()
            .await
        {
            Ok(pending) => release_age_unknown_health_results(pending),
            Err(error) => {
                warn!(error = %error, "health check: failed to list unknown-age pending releases");
                Vec::new()
            }
        }
    }

    async fn health_library_roots(
        &self,
    ) -> AppResult<Vec<crate::catalog_workflow::LibraryRootFolder>> {
        let mut roots = Vec::new();
        for definition in crate::facet_definitions() {
            roots.extend(
                self.all_library_root_folders_for_facet(&definition.facet)
                    .await?,
            );
        }
        Ok(roots)
    }

    /// One warning per reason that stops a client's Weaver link from being
    /// used.
    async fn check_weaver_links(
        &self,
        enabled: &[&scryer_domain::DownloadClientConfig],
    ) -> Vec<HealthCheckResult> {
        let mut stopped: Vec<(WeaverLinkReason, Vec<&str>)> = Vec::new();
        for config in enabled {
            let reason = match self.weaver_link_of(config).await {
                Ok(view) => view.and_then(|view| view.problem),
                Err(error) => {
                    warn!(
                        download_client_id = %config.id,
                        error = %error,
                        "health check: failed to read the client's Weaver link"
                    );
                    None
                }
            };
            let Some(reason) = reason else { continue };
            match stopped.iter_mut().find(|(known, _)| *known == reason) {
                Some((_, names)) => names.push(&config.name),
                None => stopped.push((reason, vec![&config.name])),
            }
        }
        stopped
            .into_iter()
            .map(|(reason, names)| HealthCheckResult {
                source: HealthCheckSource::DownloadClient,
                status: HealthCheckStatus::Warning,
                message: format!("{}: {}", names.join(", "), reason.sentence()),
                reason: Some(HealthCheckReason::WeaverLink(reason)),
                facts: vec![("clients", names.len() as u64)],
            })
            .collect()
    }

    async fn check_download_clients(&self) -> Vec<HealthCheckResult> {
        let configs = match self
            .services
            .integrations
            .download_client_configs
            .list(None)
            .await
        {
            Ok(c) => c,
            Err(e) => {
                warn!(error = %e, "health check: failed to list download clients");
                return vec![HealthCheckResult {
                    source: HealthCheckSource::DownloadClient,
                    status: HealthCheckStatus::Error,
                    message: format!("Failed to query download clients: {e}"),
                    reason: None,
                    facts: Vec::new(),
                }];
            }
        };

        if configs.is_empty() {
            return vec![HealthCheckResult {
                source: HealthCheckSource::DownloadClient,
                status: HealthCheckStatus::Error,
                message: "No download client is configured".into(),
                reason: None,
                facts: Vec::new(),
            }];
        }

        let enabled: Vec<_> = configs.iter().filter(|c| c.is_enabled).collect();
        if enabled.is_empty() {
            return vec![HealthCheckResult {
                source: HealthCheckSource::DownloadClient,
                status: HealthCheckStatus::Warning,
                message: "All download clients are disabled".into(),
                reason: None,
                facts: Vec::new(),
            }];
        }

        let mut results = self.check_weaver_links(&enabled).await;

        let errored: Vec<_> = enabled
            .iter()
            .filter(|c| {
                c.status == scryer_domain::DownloadClientStatus::Error
                    || c.status == scryer_domain::DownloadClientStatus::Failed
            })
            .collect();
        if !errored.is_empty() {
            let names: Vec<&str> = errored.iter().map(|c| c.name.as_str()).collect();
            results.push(HealthCheckResult {
                source: HealthCheckSource::DownloadClient,
                status: HealthCheckStatus::Warning,
                message: format!("Download client(s) reporting errors: {}", names.join(", ")),
                reason: None,
                facts: Vec::new(),
            });
            return results;
        }

        let library_roots = match self.health_library_roots().await {
            Ok(roots) => roots.into_iter().map(|root| root.path).collect::<Vec<_>>(),
            Err(error) => {
                warn!(
                    error = %error,
                    "health check: failed to resolve library roots while checking download clients"
                );
                results.push(HealthCheckResult {
                    source: HealthCheckSource::DownloadClient,
                    status: HealthCheckStatus::Error,
                    message: format!("Failed to resolve library roots: {error}"),
                    reason: None,
                    facts: Vec::new(),
                });
                Vec::new()
            }
        };
        for config in enabled {
            let has_remote_path_mappings =
                match crate::has_download_client_remote_path_mappings(&config.config_json) {
                    Ok(value) => value,
                    Err(error) => {
                        results.push(HealthCheckResult {
                            source: HealthCheckSource::DownloadClient,
                            status: HealthCheckStatus::Warning,
                            message: format!(
                                "Download client '{}' has invalid remote path mappings: {error}",
                                config.name
                            ),
                            reason: None,
                            facts: Vec::new(),
                        });
                        continue;
                    }
                };

            let status = match self
                .services
                .integrations
                .download_client
                .get_client_status_for_client_id(&config.id)
                .await
            {
                Ok(status) => status,
                Err(_) => continue,
            };

            results.extend(download_client_status_health_results(
                &config.name,
                &status,
                has_remote_path_mappings,
                &library_roots,
            ));
        }

        results
    }

    async fn check_indexers(&self) -> Vec<HealthCheckResult> {
        let configs = match self.services.integrations.indexer_configs.list(None).await {
            Ok(c) => c,
            Err(e) => {
                warn!(error = %e, "health check: failed to list indexers");
                return vec![HealthCheckResult {
                    source: HealthCheckSource::Indexer,
                    status: HealthCheckStatus::Error,
                    message: format!("Failed to query indexers: {e}"),
                    reason: None,
                    facts: Vec::new(),
                }];
            }
        };

        if configs.is_empty() {
            return vec![HealthCheckResult {
                source: HealthCheckSource::Indexer,
                status: HealthCheckStatus::Warning,
                message: "No indexer is configured".into(),
                reason: None,
                facts: Vec::new(),
            }];
        }

        let enabled: Vec<_> = configs.iter().filter(|c| c.is_enabled).collect();
        if enabled.is_empty() {
            return vec![HealthCheckResult {
                source: HealthCheckSource::Indexer,
                status: HealthCheckStatus::Warning,
                message: "All indexers are disabled".into(),
                reason: None,
                facts: Vec::new(),
            }];
        }

        let stats = self.services.integrations.indexer_stats.all_stats();
        let all_failing = !stats.is_empty()
            && stats
                .iter()
                .all(|s| s.failed_last_24h > 0 && s.successful_last_24h == 0);
        if all_failing {
            return vec![HealthCheckResult {
                source: HealthCheckSource::Indexer,
                status: HealthCheckStatus::Error,
                message: "All indexers are failing".into(),
                reason: None,
                facts: Vec::new(),
            }];
        }

        vec![]
    }

    // disk-guard: whether a root is read-only needs its permission bits, which
    // the owner's readings do not carry; one stat answers both questions.
    #[allow(clippy::disallowed_methods)]
    async fn check_root_folders(&self) -> Vec<HealthCheckResult> {
        let mut results = Vec::new();
        let root_folders = match self.health_library_roots().await {
            Ok(root_folders) => root_folders,
            Err(error) => {
                return vec![HealthCheckResult {
                    source: HealthCheckSource::RootFolder,
                    status: HealthCheckStatus::Error,
                    message: format!("Failed to resolve library roots: {error}"),
                    reason: None,
                    facts: Vec::new(),
                }];
            }
        };
        let mut seen = HashSet::new();

        for root in root_folders {
            if !seen.insert(root.normalized_path.clone()) {
                continue;
            }
            let label = health_library_root_label(&root);
            // Only the disk service reads a network share: one round trip. A
            // share says nothing about whether the root is read-only.
            let path = std::path::Path::new(&root.path);
            if path.starts_with(scryer_disk::NETWORK_ROOT) {
                let (message, reason) = match crate::fs_safety::settled_target(path).await {
                    Ok(reading) if reading.exists() == Some(false) => (
                        format!("{label} root folder does not exist: {}", root.path),
                        None,
                    ),
                    Ok(_) => continue,
                    Err(unread) => {
                        let message = format!("{label} root folder: {unread}");
                        let reason = crate::fs_safety::share_fault_reason(unread.cause());
                        (message, Some(HealthCheckReason::NetworkShare(reason)))
                    }
                };
                results.push(HealthCheckResult {
                    source: HealthCheckSource::RootFolder,
                    status: HealthCheckStatus::Error,
                    message,
                    reason,
                    facts: Vec::new(),
                });
                continue;
            }
            match tokio::fs::metadata(&root.path).await {
                Err(_) => results.push(HealthCheckResult {
                    source: HealthCheckSource::RootFolder,
                    status: HealthCheckStatus::Error,
                    message: format!("{label} root folder does not exist: {}", root.path),
                    reason: None,
                    facts: Vec::new(),
                }),
                Ok(metadata) if metadata.permissions().readonly() => {
                    results.push(HealthCheckResult {
                        source: HealthCheckSource::RootFolder,
                        status: HealthCheckStatus::Warning,
                        message: format!("{label} root folder is read-only: {}", root.path),
                        reason: None,
                        facts: Vec::new(),
                    });
                }
                Ok(_) => {}
            }
        }

        results
    }

    async fn check_recycle_bin_config(&self) -> Vec<HealthCheckResult> {
        let mut seen = HashSet::new();
        let mut results = Vec::new();
        let root_folders = match self.health_library_roots().await {
            Ok(root_folders) => root_folders,
            Err(error) => {
                return vec![HealthCheckResult {
                    source: HealthCheckSource::RecycleBin,
                    status: HealthCheckStatus::Error,
                    message: format!(
                        "Failed to resolve library roots while validating recycle bin config: {error}"
                    ),
                    reason: None,
                    facts: Vec::new(),
                }];
            }
        };

        for root in root_folders {
            if !seen.insert(root.normalized_path.clone()) {
                continue;
            }
            let label = health_library_root_label(&root);

            let config = self
                .recycle_bin_config_for_media_root(Some(&root.path))
                .await;
            if config.enabled && !config.cleanup_enabled {
                results.push(HealthCheckResult {
                    source: HealthCheckSource::RecycleBin,
                    status: HealthCheckStatus::Error,
                    message: format!(
                        "Recycle bin cleanup is disabled for {} root {}: {}",
                        label,
                        root.path,
                        config
                            .validation_error
                            .as_deref()
                            .unwrap_or("invalid recycle bin configuration")
                    ),
                    reason: None,
                    facts: Vec::new(),
                });
            }
        }

        results
    }

    async fn check_disk_space_health(&self) -> Vec<HealthCheckResult> {
        let root_folders = match self.health_library_roots().await {
            Ok(root_folders) => root_folders,
            Err(error) => {
                return vec![HealthCheckResult {
                    source: HealthCheckSource::DiskSpace,
                    status: HealthCheckStatus::Error,
                    message: format!("Failed to resolve library roots: {error}"),
                    reason: None,
                    facts: Vec::new(),
                }];
            }
        };

        {
            let mut seen = HashSet::new();
            let mut results = Vec::new();

            for root in root_folders {
                if !seen.insert(root.normalized_path.clone()) {
                    continue;
                }
                let label = health_library_root_label(&root);

                // The sampler keeps every root current; this takes a figure
                // only before its first pass or after it has fallen behind.
                let space = self
                    .runtime
                    .health
                    .storage_capacity
                    .current_or_refresh(
                        &root.path,
                        crate::disk::capacity::STORAGE_CAPACITY_SAMPLE_TIMEOUT,
                    )
                    .await;
                if let Some(space) = space {
                    // `root` is the configured root-folder path: a handful of
                    // operator-chosen values, and the only identity under which
                    // a capacity figure means anything. Media paths, titles and
                    // ids never become labels.
                    metrics::gauge!(
                        crate::metrics_support::ROOT_FOLDER_FREE_BYTES,
                        "root" => root.path.clone()
                    )
                    .set(space.available_bytes as f64);
                    metrics::gauge!(
                        crate::metrics_support::ROOT_FOLDER_TOTAL_BYTES,
                        "root" => root.path.clone()
                    )
                    .set(space.total_bytes as f64);

                    let free = space.available_bytes;
                    let mb_100 = 100 * 1024 * 1024;
                    let mb_500 = 500 * 1024 * 1024;

                    if free < mb_100 {
                        results.push(HealthCheckResult {
                            source: HealthCheckSource::DiskSpace,
                            status: HealthCheckStatus::Error,
                            message: format!(
                                "{} disk space critically low: {} MB free at {}",
                                label,
                                free / (1024 * 1024),
                                root.path
                            ),
                            reason: None,
                            facts: Vec::new(),
                        });
                    } else if free < mb_500 {
                        results.push(HealthCheckResult {
                            source: HealthCheckSource::DiskSpace,
                            status: HealthCheckStatus::Warning,
                            message: format!(
                                "{} disk space low: {} MB free at {}",
                                label,
                                free / (1024 * 1024),
                                root.path
                            ),
                            reason: None,
                            facts: Vec::new(),
                        });
                    }
                }
            }

            results
        }
    }
}

#[cfg(all(test, unit_test_group = "1"))]
mod tests {
    use metrics::with_local_recorder;
    use metrics_util::debugging::{DebugValue, DebuggingRecorder};

    use super::*;

    fn test_library(
        id: &str,
        name: &str,
        facet: MediaFacet,
        paths: &[&str],
    ) -> scryer_domain::Library {
        let now = chrono::Utc::now();
        scryer_domain::Library {
            id: id.to_string(),
            facet,
            name: name.to_string(),
            slug: id.to_string(),
            is_default: false,
            roots: paths
                .iter()
                .enumerate()
                .map(|(index, path)| scryer_domain::LibraryRoot {
                    id: format!("{id}-root-{index}"),
                    library_id: id.to_string(),
                    path: (*path).to_string(),
                    is_default: index == 0,
                    created_at: now,
                    updated_at: now,
                })
                .collect(),
            created_at: now,
            updated_at: now,
        }
    }

    fn unknown_age_pending(
        indexer_id: Option<&str>,
        source: Option<&str>,
        added_at: &str,
        last_observed_at: &str,
    ) -> PendingRelease {
        PendingRelease {
            http_release: None,
            id: format!("pending-{added_at}"),
            wanted_item_id: "wanted-1".to_string(),
            title_id: "title-1".to_string(),
            release_title: "Example.Release.1080p".to_string(),
            release_url: None,
            source_kind: None,
            release_size_bytes: None,
            release_score: 0,
            scoring_log_json: None,
            indexer_source: source.map(str::to_string),
            indexer_id: indexer_id.map(str::to_string),
            release_guid: None,
            added_at: added_at.to_string(),
            last_observed_at: last_observed_at.to_string(),
            delay_until: added_at.to_string(),
            status: PendingReleaseStatus::Waiting,
            grabbed_at: None,
            source_password: None,
            published_at: None,
            info_hash: None,
            seed_minimums: crate::ReleaseSeedMinimums::default(),
            seeders: None,
            release_identity: format!("release-{added_at}"),
            coverage_identity: "scope:wanted-1".to_string(),
            role: PendingReleaseRole::Primary,
            last_decision_code: Some("release_age_unknown".to_string()),
            release_age_unknown: true,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    #[test]
    fn unknown_release_age_health_groups_by_indexer_and_keeps_last_observation() {
        let results = release_age_unknown_health_results(vec![
            unknown_age_pending(
                Some("indexer-a"),
                Some("A"),
                "2026-08-01T00:00:00Z",
                "2026-08-04T00:00:00Z",
            ),
            unknown_age_pending(
                Some("indexer-a"),
                Some("A"),
                "2026-08-02T00:00:00Z",
                "2026-08-05T00:00:00Z",
            ),
            unknown_age_pending(
                None,
                Some("Indexer B"),
                "2026-08-03T00:00:00Z",
                "2026-08-03T12:00:00Z",
            ),
        ]);

        assert_eq!(results.len(), 2);
        assert!(results.iter().any(|result| {
            result.source == HealthCheckSource::ReleaseAgeUnknown
                && result.message.contains("indexer-a")
                && result.message.contains("2 pending release(s)")
                && result.message.contains("2026-08-05T00:00:00Z")
        }));
        assert!(
            results
                .iter()
                .any(|result| result.message.contains("Indexer B"))
        );
        assert!(release_age_unknown_health_results(Vec::new()).is_empty());
    }

    #[test]
    fn health_library_roots_include_multiple_libraries_per_facet() {
        let libraries = [
            test_library("movies", "Movies", MediaFacet::Movie, &["/media/movies"]),
            test_library(
                "movies-4k",
                "Movies 4K",
                MediaFacet::Movie,
                &["/media/movies-4k"],
            ),
            test_library("series", "Series", MediaFacet::Series, &["/media/series"]),
        ];
        let roots = crate::catalog_workflow::library_root_folders_from_libraries(&libraries, None);

        let paths = roots
            .iter()
            .map(|root| root.path.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            paths,
            vec!["/media/movies", "/media/movies-4k", "/media/series"]
        );
        assert!(
            roots
                .iter()
                .any(|root| health_library_root_label(root) == "Movies 4K (Movies)")
        );

        let movie_roots = crate::catalog_workflow::library_root_folders_from_libraries(
            &libraries,
            Some(&MediaFacet::Movie),
        );
        let movie_paths = movie_roots
            .iter()
            .map(|root| root.path.as_str())
            .collect::<Vec<_>>();
        assert_eq!(movie_paths, vec!["/media/movies", "/media/movies-4k"]);
    }

    #[test]
    fn download_client_health_warns_for_inaccessible_mapped_roots() {
        let missing_root = std::env::temp_dir().join(format!(
            "scryer-health-missing-{}",
            scryer_domain::Id::new().0
        ));
        let status = DownloadClientStatus {
            is_localhost: Some(true),
            remote_output_roots: vec![missing_root.display().to_string()],
            ..DownloadClientStatus::default()
        };

        let results = download_client_status_health_results("Decypharr SAB", &status, true, &[]);

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source, HealthCheckSource::DownloadClient);
        assert_eq!(results[0].status, HealthCheckStatus::Warning);
        assert!(results[0].message.contains("Decypharr SAB"));
        assert!(
            results[0]
                .message
                .contains("still cannot access after remote path mapping")
        );
        assert!(
            results[0]
                .message
                .contains(missing_root.display().to_string().as_str())
        );
    }

    #[test]
    fn download_client_health_warns_for_overlapping_library_roots() {
        let status = DownloadClientStatus {
            is_localhost: Some(true),
            remote_output_roots: vec!["/srv/downloads/complete/series".to_string()],
            ..DownloadClientStatus::default()
        };

        let results = download_client_status_health_results(
            "Decypharr qBittorrent",
            &status,
            false,
            &["/srv/downloads/complete/series".to_string()],
        );

        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source, HealthCheckSource::DownloadClient);
        assert_eq!(results[0].status, HealthCheckStatus::Warning);
        assert!(results[0].message.contains("Decypharr qBittorrent"));
        assert!(results[0].message.contains("overlap library roots"));
        assert!(
            results[0]
                .message
                .contains("/srv/downloads/complete/series overlaps /srv/downloads/complete/series")
        );
    }

    fn health_result(source: HealthCheckSource, status: HealthCheckStatus) -> HealthCheckResult {
        HealthCheckResult {
            source,
            status,
            message: String::new(),
            reason: None,
            facts: Vec::new(),
        }
    }

    fn gauge_value(
        values: &[(&'static str, &'static str, f64)],
        source: &str,
        status: &str,
    ) -> Option<f64> {
        values
            .iter()
            .find(|(series_source, series_status, _)| {
                *series_source == source && *series_status == status
            })
            .map(|(_, _, value)| *value)
    }

    #[test]
    fn archive_workspace_health_reports_scratch_blocked_and_unmarked_with_their_counts() {
        assert!(
            archive_workspace_health_results(crate::ArchiveScratchSummary::default(), None)
                .is_empty()
        );
        let results = archive_workspace_health_results(
            crate::ArchiveScratchSummary {
                workspaces: 3,
                bytes: 4_096,
                blocked: 1,
            },
            Some(crate::import::archive_extraction::OrphanSweep {
                removed: 2,
                waiting: 0,
                unmarked: 5,
            }),
        );
        let summary: Vec<_> = results
            .iter()
            .map(|result| {
                (
                    result.source.as_str(),
                    result.status.as_str(),
                    result.reason.map(HealthCheckReason::as_str),
                    result.facts.clone(),
                )
            })
            .collect();
        assert_eq!(
            summary,
            [
                (
                    "ArchiveWorkspaces",
                    "ok",
                    Some("ARCHIVE_WORKSPACE_SCRATCH_IN_USE"),
                    vec![("workspaces", 3), ("bytes", 4_096)]
                ),
                (
                    "ArchiveWorkspaces",
                    "warning",
                    Some("ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED"),
                    vec![("blocked", 1)]
                ),
                (
                    "ArchiveWorkspaces",
                    "warning",
                    Some("ARCHIVE_WORKSPACE_UNMARKED_ENTRIES"),
                    vec![("unmarked", 5)]
                ),
            ]
        );
        assert!(
            archive_workspace_health_results(
                crate::ArchiveScratchSummary::default(),
                Some(crate::import::archive_extraction::OrphanSweep::default()),
            )
            .is_empty()
        );
    }

    #[test]
    fn unreadable_facets_warn_with_their_counts_and_a_stable_code() {
        assert!(unreadable_facet_health_result(0, 0).is_none());
        let result = unreadable_facet_health_result(2, 1).expect("a warning");
        assert_eq!(result.status.as_str(), "warning");
        assert_eq!(
            result.reason.map(HealthCheckReason::as_str),
            Some("CATALOG_FACET_UNREADABLE")
        );
        assert_eq!(result.source.as_str(), "UnreadableFacets");
        assert_eq!(result.facts, vec![("titles", 2), ("libraries", 1)]);
    }

    #[test]
    fn sources_and_reasons_keep_their_names_and_convert_back() {
        let sources = HealthCheckSource::ALL
            .iter()
            .map(|source| source.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            sources,
            [
                "ArchiveWorkspaces",
                "DiskSpace",
                "DownloadClient",
                "Indexer",
                "RecycleBin",
                "ReleaseAgeUnknown",
                "RootFolder",
                "UnreadableFacets",
            ]
        );
        for source in HealthCheckSource::ALL {
            assert_eq!(HealthCheckSource::parse(source.as_str()), Some(*source));
        }
        assert_eq!(HealthCheckSource::parse("SomethingNew"), None);

        let mut seen = std::collections::HashSet::new();
        for reason in HealthCheckReason::ALL {
            let code = reason.as_str();
            assert!(
                [
                    "ARCHIVE_WORKSPACE_",
                    "CATALOG_",
                    "WEAVER_LINK_",
                    "FS_SAFETY_"
                ]
                .iter()
                .any(|area| code.starts_with(area)),
                "{code}"
            );
            assert!(!crate::error_reasons::catalog::ALL.contains(&code));
            assert!(seen.insert(code), "{code}");
            assert_eq!(HealthCheckReason::parse(code), Some(*reason));
        }
        assert_eq!(HealthCheckReason::parse("CATALOG_SOMETHING_NEW"), None);
    }

    #[test]
    fn health_gauges_report_every_source_and_status_with_exactly_one_hot() {
        let values = health_status_gauge_values(&[]);

        assert_eq!(
            values.len(),
            HealthCheckSource::ALL.len() * HEALTH_CHECK_STATUSES.len()
        );
        for source in HealthCheckSource::ALL.iter().map(|source| source.as_str()) {
            let hot = HEALTH_CHECK_STATUSES
                .iter()
                .filter(|status| gauge_value(&values, source, status.as_str()) == Some(1.0))
                .count();
            assert_eq!(hot, 1, "{source} should have exactly one status set to 1");
            assert_eq!(
                gauge_value(&values, source, "ok"),
                Some(1.0),
                "{source} with no results is healthy"
            );
        }
    }

    #[test]
    fn health_gauges_take_the_worst_status_per_source() {
        let values = health_status_gauge_values(&[
            health_result(HealthCheckSource::Indexer, HealthCheckStatus::Warning),
            health_result(HealthCheckSource::Indexer, HealthCheckStatus::Error),
            health_result(HealthCheckSource::Indexer, HealthCheckStatus::Warning),
            health_result(HealthCheckSource::RootFolder, HealthCheckStatus::Warning),
        ]);

        assert_eq!(gauge_value(&values, "Indexer", "error"), Some(1.0));
        assert_eq!(gauge_value(&values, "Indexer", "warning"), Some(0.0));
        assert_eq!(gauge_value(&values, "Indexer", "ok"), Some(0.0));

        assert_eq!(gauge_value(&values, "RootFolder", "warning"), Some(1.0));
        assert_eq!(gauge_value(&values, "RootFolder", "error"), Some(0.0));

        // Untouched sources stay reported, and stay healthy.
        assert_eq!(gauge_value(&values, "DiskSpace", "ok"), Some(1.0));
    }

    #[test]
    fn health_gauges_emit_the_recorded_series() {
        let recorder = DebuggingRecorder::new();
        let snapshotter = recorder.snapshotter();
        with_local_recorder(&recorder, || {
            record_health_check_gauges(&[health_result(
                HealthCheckSource::DiskSpace,
                HealthCheckStatus::Error,
            )]);
        });

        let recorded = snapshotter
            .snapshot()
            .into_vec()
            .into_iter()
            .filter_map(|(key, _unit, _description, value)| match value {
                DebugValue::Gauge(gauge) => {
                    let key = key.key();
                    let labels = key
                        .labels()
                        .map(|label| (label.key().to_string(), label.value().to_string()))
                        .collect::<Vec<_>>();
                    Some((key.name().to_string(), labels, gauge.into_inner()))
                }
                _ => None,
            })
            .collect::<Vec<_>>();

        assert_eq!(
            recorded.len(),
            HealthCheckSource::ALL.len() * HEALTH_CHECK_STATUSES.len()
        );
        assert!(
            recorded
                .iter()
                .all(|(name, _, _)| name == crate::metrics_support::HEALTH_CHECK_STATUS)
        );
        let disk_space_error = recorded
            .iter()
            .find(|(_, labels, _)| {
                labels.contains(&("source".to_string(), "DiskSpace".to_string()))
                    && labels.contains(&("status".to_string(), "error".to_string()))
            })
            .map(|(_, _, value)| *value);
        assert_eq!(disk_space_error, Some(1.0));
    }
}
