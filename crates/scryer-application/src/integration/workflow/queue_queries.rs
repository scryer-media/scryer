use crate::integration::download_enrichment::{
    CacheKey, CacheValue, DownloadEnrichmentPass, QueueAttribution, SubmissionProjection,
    locator_key,
};
/// Rows of client history read per snapshot cycle.
///
/// One page per tick serves both the queue view and the recent-completed
/// lookup (see [`crate::DOWNLOAD_QUEUE_RECENT_COMPLETED_LIMIT`]), so this is
/// the whole recent window; a download that has sunk below it is recovered by
/// the direct per-item history lookup, not by widening this page. Sonarr's
/// equivalent bound is 60.
const DOWNLOAD_QUEUE_RECENT_ACTIVITY_LIMIT: usize = 100;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TrackedDownloadBackgroundWorkKind {
    Import,
    Failed,
}
impl TrackedDownloadBackgroundWorkKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Import => "import",
            Self::Failed => "failed",
        }
    }
}
#[derive(Debug)]
struct TrackedDownloadBackgroundWorkResult {
    /// The cache key of the row the work was dispatched for.
    download_id: scryer_domain::download_identity::DownloadId,
    id: String,
    kind: TrackedDownloadBackgroundWorkKind,
    outcome: Result<TrackedDownload, String>,
    elapsed: Duration,
}
#[derive(Clone, Debug)]
pub(crate) enum ManualImportSourceResolution {
    Eligible {
        completed: Option<Box<CompletedDownload>>,
    },
    NotEligible {
        message: String,
    },
}
fn is_post_processing_reason(reason: Option<&str>) -> bool {
    let Some(reason) = reason else {
        return false;
    };
    let normalized = reason.trim().to_ascii_uppercase();
    normalized.contains("PP_QUEUED")
        || normalized.contains("POSTPROCESSING")
        || normalized.contains("UNPACKING")
        || normalized.contains("REPAIRING")
        || normalized.contains("VERIFYING")
        || normalized.contains("RENAMING")
        || normalized.contains("MOVING")
        || normalized.contains("EXECUTING_SCRIPT")
}
fn normalize_routing_categories(categories: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut normalized = Vec::new();
    for category in categories {
        let category = category.trim().to_string();
        if category.is_empty() || !seen.insert(category.clone()) {
            continue;
        }
        normalized.push(category);
    }
    normalized
}
fn compare_case_insensitive(left: &str, right: &str) -> std::cmp::Ordering {
    left.to_ascii_lowercase().cmp(&right.to_ascii_lowercase())
}
fn download_history_title(item: &DownloadQueueItem) -> &str {
    let title = item.title_name.trim();
    if title.is_empty() {
        item.download_client_item_id.as_str()
    } else {
        title
    }
}
fn download_history_client_label(item: &DownloadQueueItem) -> &str {
    let client_name = item.client_name.trim();
    if client_name.is_empty() {
        item.client_type.as_str()
    } else {
        client_name
    }
}
fn compare_download_history_items(
    left: &DownloadQueueItem,
    right: &DownloadQueueItem,
    sort: DownloadHistorySort,
) -> std::cmp::Ordering {
    let ordering = match sort.key {
        DownloadHistorySortKey::Title => {
            compare_case_insensitive(download_history_title(left), download_history_title(right))
        }
        DownloadHistorySortKey::Client => compare_case_insensitive(
            download_history_client_label(left),
            download_history_client_label(right),
        )
        .then_with(|| compare_case_insensitive(&left.client_type, &right.client_type)),
        DownloadHistorySortKey::Status => {
            download_history_status_rank(left).cmp(&download_history_status_rank(right))
        }
        DownloadHistorySortKey::Progress => left.progress_percent.cmp(&right.progress_percent),
        DownloadHistorySortKey::Size => left
            .size_bytes
            .unwrap_or(0)
            .cmp(&right.size_bytes.unwrap_or(0)),
    };

    let ordering = match sort.direction {
        SortDirection::Asc => ordering,
        SortDirection::Desc => ordering.reverse(),
    };

    ordering
        .then_with(|| {
            compare_case_insensitive(
                &download_queue_client_filter_key(left),
                &download_queue_client_filter_key(right),
            )
        })
        .then_with(|| {
            compare_case_insensitive(
                &left.download_client_item_id,
                &right.download_client_item_id,
            )
        })
}
fn sort_download_history_items(items: &mut [DownloadQueueItem], sort: DownloadHistorySort) {
    items.sort_by(|left, right| compare_download_history_items(left, right, sort));
}
fn download_queue_client_filter_key(item: &DownloadQueueItem) -> String {
    let client_id = item.client_id.trim();
    if !client_id.is_empty() {
        return client_id.to_string();
    }

    let client_type = item.client_type.trim();
    if !client_type.is_empty() {
        return client_type.to_ascii_lowercase();
    }

    item.id.clone()
}
fn collect_download_client_filter_options(
    items: &[DownloadQueueItem],
) -> Vec<DownloadClientFilterOption> {
    let mut seen = HashSet::new();
    let mut clients = Vec::new();

    for item in items {
        let client_id = download_queue_client_filter_key(item);
        if !seen.insert(client_id.clone()) {
            continue;
        }

        let client_name = item.client_name.trim();
        let client_type = item.client_type.trim();
        clients.push(DownloadClientFilterOption {
            client_id,
            client_name: if client_name.is_empty() {
                client_type.to_string()
            } else {
                client_name.to_string()
            },
            client_type: client_type.to_string(),
        });
    }

    clients.sort_by(|left, right| {
        left.client_name
            .to_ascii_lowercase()
            .cmp(&right.client_name.to_ascii_lowercase())
            .then_with(|| {
                left.client_type
                    .to_ascii_lowercase()
                    .cmp(&right.client_type.to_ascii_lowercase())
            })
            .then_with(|| left.client_id.cmp(&right.client_id))
    });
    clients
}
fn unique_download_client_config_for_type<'a>(
    configs: &'a [DownloadClientConfig],
    client_type: &str,
) -> Option<&'a DownloadClientConfig> {
    let normalized_client_type = client_type.trim().to_ascii_lowercase();
    if normalized_client_type.is_empty() {
        return None;
    }

    let mut matches = configs.iter().filter(|config| {
        config
            .client_type
            .trim()
            .eq_ignore_ascii_case(&normalized_client_type)
    });
    let matched = matches.next()?;
    matches.next().is_none().then_some(matched)
}
fn canonical_download_client_config_for_item<'a>(
    item: &DownloadQueueItem,
    configs: &'a [DownloadClientConfig],
) -> Option<&'a DownloadClientConfig> {
    let client_id = item.client_id.trim();
    if !client_id.is_empty()
        && let Some(config) = configs.iter().find(|config| config.id == client_id)
    {
        return Some(config);
    }

    let client_type = item.client_type.trim();
    if client_type.is_empty() {
        return None;
    }

    let has_type_fallback_id = client_id.is_empty() || client_id.eq_ignore_ascii_case(client_type);
    has_type_fallback_id
        .then(|| unique_download_client_config_for_type(configs, client_type))
        .flatten()
}
fn canonicalize_download_queue_item_client(
    item: &mut DownloadQueueItem,
    configs: &[DownloadClientConfig],
) {
    let Some(config) = canonical_download_client_config_for_item(item, configs) else {
        return;
    };

    item.client_id = config.id.clone();
    item.client_name = config.name.clone();
    item.client_type = config.client_type.clone();
}
fn canonicalize_download_queue_item_clients(
    items: &mut [DownloadQueueItem],
    configs: &[DownloadClientConfig],
) {
    for item in items {
        canonicalize_download_queue_item_client(item, configs);
    }
}
fn matches_download_history_client_ids(
    item: &DownloadQueueItem,
    client_ids: Option<&HashSet<String>>,
) -> bool {
    match client_ids {
        None => true,
        Some(ids) if ids.is_empty() => false,
        Some(ids) => ids.contains(&download_queue_client_filter_key(item)),
    }
}
pub(crate) fn extract_url_origin(raw: &str) -> Option<String> {
    let trimmed = raw.trim().trim_prefix("nzb_url|");
    let (_, remainder) = trimmed.split_once("://")?;
    let authority = remainder.split(['/', '?', '#']).next()?.trim();
    let host = authority.rsplit('@').next()?.trim();
    if host.is_empty() {
        return None;
    }

    if let Some(bracketed) = host.strip_prefix('[') {
        return bracketed
            .split_once(']')
            .map(|(address, _)| address.to_string())
            .filter(|address| !address.is_empty());
    }

    host.split(':')
        .next()
        .map(str::trim)
        .filter(|host| !host.is_empty())
        .map(str::to_string)
}

pub(crate) fn source_provider_label(
    provider_name: Option<&str>,
    source_hint: Option<&str>,
) -> Option<String> {
    provider_name
        .and_then(safe_source_provider_name)
        .or_else(|| source_hint.and_then(extract_url_origin))
        .or_else(|| source_hint.and_then(safe_source_provider_name))
}

fn safe_source_provider_name(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    (!trimmed.is_empty() && !trimmed.contains([':', '/', '\\', '?', '#', '@', '|', '=']))
        .then(|| trimmed.to_string())
}
fn apply_import_record_overlay_to_queue_item(item: &mut DownloadQueueItem, record: &ImportRecord) {
    item.import_status = Some(record.status);
    item.import_type = Some(record.import_type);
    item.import_transfer_phase = record.import_transfer_phase;
    item.import_transfer_bytes = record.import_transfer_bytes;
    item.import_transfer_total_bytes = record.import_transfer_total_bytes;
    item.import_transfer_started_at = record.import_transfer_started_at.clone();
    item.import_transfer_updated_at = record.import_transfer_updated_at.clone();
    item.imported_at = record
        .finished_at
        .clone()
        .or(Some(record.updated_at.clone()));
}

/// Everything a finished import record can tell a reader, whichever executor
/// wrote it.
///
/// Automatic imports persist a `scryer_domain::ImportResult`; manual imports
/// persist a `ManualImportExecutionResult`, which is a different shape
/// entirely. Every surface that reads a stored result — queue rows, the import
/// page, import history — goes through this one function so a manual failure
/// can never be legible in one place and blank in another.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportRecordResultOverlay {
    pub error_code: Option<scryer_domain::ImportErrorCode>,
    pub error_message: Option<String>,
    /// The import refusal's reason code an automatic import stored with its
    /// result, when it is one this release knows. A queue rebuilt from the
    /// record carries it as the attention code instead of a generic one.
    pub reason_code: Option<String>,
    /// For a `MEDIA_PROBE_CONTAINER_TRUNCATED` hold, the container's declared
    /// extent against the file's length.
    pub declared_extent: Option<scryer_media_types::DeclaredExtent>,
    /// Why the import could not read its source, when that is what failed.
    pub source_fault: Option<scryer_domain::ImportSourceFault>,
    pub decision: Option<scryer_domain::ImportDecision>,
    pub skip_reason: Option<scryer_domain::ImportSkipReason>,
    pub title_id: Option<String>,
    pub source_path: Option<String>,
    pub dest_path: Option<String>,
    /// An already-imported skip whose note is still news: a disc import's
    /// title that was not imported because this download had already placed
    /// the movie's file.
    pub already_imported_note: bool,
}

impl ImportRecordResultOverlay {
    /// The import skipped its file because the library already holds it. The
    /// download is imported, so the note explaining the skip is not a problem
    /// for a queue row to report.
    pub fn is_already_imported(&self) -> bool {
        self.decision == Some(scryer_domain::ImportDecision::Skipped)
            && self.skip_reason == Some(scryer_domain::ImportSkipReason::AlreadyImported)
    }

    /// The problem a queue row reports for this result, if it is one.
    pub fn queue_error_message(&self) -> Option<String> {
        if self.is_already_imported() && !self.already_imported_note {
            return None;
        }
        self.error_message.clone()
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// A stored import reason code, when it is one this release knows.
pub(crate) fn known_import_reason_code(code: Option<&str>) -> Option<String> {
    let code = code?;
    crate::error_reasons::import::ALL
        .iter()
        .chain(crate::error_reasons::archive_extraction::ALL)
        .chain(&[
            crate::error_reasons::media::PROBE_CONTAINER_TRUNCATED,
            // A disc pick that names a title the disc does not have.
            crate::error_reasons::media::REQUESTED_DISC_TITLE_DOES_NOT_EXIST,
        ])
        .copied()
        .find(|known| *known == code)
        .map(str::to_owned)
}

pub fn import_record_result_overlay(record: &ImportRecord) -> ImportRecordResultOverlay {
    let Some(result_json) = record.result_json.as_deref() else {
        return ImportRecordResultOverlay::default();
    };

    // A manual import's disc title is placed, or judged, by the canonical
    // movie import, which records its own result on the manual record.
    if record.import_type == ImportType::ManualImport
        && let Ok(result) = serde_json::from_str::<crate::ManualImportExecutionResult>(result_json)
    {
        // The top-level message is the summary; when the executor recorded the
        // reason only on the mapping that failed, that is still the reason the
        // operator has to see.
        let first_failure = result
            .file_results
            .iter()
            .find(|file| !file.success && !file.skipped);
        let error_message = non_empty(result.error_message)
            .or_else(|| non_empty(first_failure.and_then(|file| file.error_message.clone())));
        let error_code = result
            .error_code
            .or_else(|| first_failure.and_then(|file| file.error_code));
        // A manual import names its own source file and where it was headed;
        // there is no `ImportResult` to carry them.
        let source_path = non_empty(
            first_failure
                .or_else(|| result.file_results.first())
                .map(|file| file.file_path.clone()),
        );
        let dest_path = non_empty(
            result
                .file_results
                .iter()
                .find_map(|file| file.dest_path.clone()),
        );
        let reason_code = known_import_reason_code(
            result
                .reason_code
                .as_deref()
                .or_else(|| first_failure.and_then(|file| file.reason_code.as_deref())),
        );
        let declared_extent = first_failure.and_then(|file| file.declared_extent);
        return ImportRecordResultOverlay {
            error_code,
            error_message,
            reason_code,
            source_fault: first_failure.and_then(|file| file.source_fault),
            declared_extent,
            decision: None,
            skip_reason: None,
            title_id: non_empty(result.title_id),
            source_path,
            dest_path,
            already_imported_note: false,
        };
    }

    let Ok(result) = serde_json::from_str::<scryer_domain::ImportResult>(result_json) else {
        return ImportRecordResultOverlay::default();
    };
    let reason_code = known_import_reason_code(result.reason_code.as_deref());
    let already_imported_note = reason_code.as_deref()
        == Some(crate::error_reasons::import::INCUMBENT_PLACED_BY_THIS_DOWNLOAD)
        && serde_json::from_str::<serde_json::Value>(&record.payload_json)
            .is_ok_and(|payload| payload[crate::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY] == true);
    ImportRecordResultOverlay {
        already_imported_note,
        error_code: None,
        error_message: non_empty(result.error_message),
        reason_code,
        declared_extent: result.declared_extent,
        source_fault: result.source_fault,
        decision: Some(result.decision),
        skip_reason: result.skip_reason,
        title_id: non_empty(result.title_id),
        // Unfiltered on purpose: an automatic import always records a source
        // path, and history has always shown whatever it recorded.
        source_path: Some(result.source_path),
        dest_path: result.dest_path,
    }
}

fn apply_import_record_to_queue_item(item: &mut DownloadQueueItem, record: &ImportRecord) {
    apply_import_record_overlay_to_queue_item(item, record);
    let overlay = import_record_result_overlay(record);
    let error_message = overlay.queue_error_message();
    let error_code = error_message.as_ref().and(overlay.error_code);
    item.import_error_code = error_code;
    item.import_error_message = error_message.clone();
    if let Some(error_message) = error_message {
        item.attention_reason = Some(error_message);
        item.attention_reason_code = overlay.reason_code.or_else(|| {
            error_code.map(|code| format!("IMPORT_{}", code.as_str().to_ascii_uppercase()))
        });
        item.attention_declared_extent = overlay.declared_extent;
        item.attention_source_fault = overlay.source_fault;
    }
}
fn apply_delete_command_to_queue_item(
    item: &mut DownloadQueueItem,
    command: &crate::DownloadQueueCommandRecord,
) {
    item.delete_status = Some(command.status);
    item.delete_error_message = command.error_text.clone();
    if let Some(error_text) = command.error_text.as_ref() {
        item.attention_reason = Some(error_text.clone());
        item.attention_reason_code = None;
        item.attention_declared_extent = None;
        item.attention_source_fault = None;
    }
}
fn queue_item_import_state_eligible(item: &DownloadQueueItem) -> bool {
    matches!(
        item.state,
        DownloadQueueState::Completed | DownloadQueueState::ImportPending
    )
}
fn download_queue_identity_key(
    client_id: Option<&str>,
    client_type: &str,
    download_client_item_id: &str,
) -> (String, String, String) {
    (
        normalized_download_client_id(client_id),
        client_type.to_string(),
        download_client_item_id.to_string(),
    )
}
fn download_queue_item_source_identity(item: &DownloadQueueItem) -> ClientJobLocator {
    ClientJobLocator::new(
        Some(item.client_id.as_str()).filter(|value| !value.trim().is_empty()),
        &item.client_type,
        &item.download_client_item_id,
    )
}
fn push_source_identity_candidate(
    identities: &mut Vec<ClientJobLocator>,
    seen: &mut HashSet<(String, String, String)>,
    identity: ClientJobLocator,
) {
    if identity.client_type.is_empty() || identity.item_id.is_empty() {
        return;
    }

    let key = download_queue_identity_key(
        identity.client_id.as_deref(),
        &identity.client_type,
        &identity.item_id,
    );
    if seen.insert(key) {
        identities.push(identity);
    }
}
fn push_submission_lookup_key(
    keys: &mut Vec<ClientJobLocator>,
    seen: &mut HashSet<ClientJobLocator>,
    identity: &ClientJobLocator,
) {
    if identity.client_type.is_empty() || identity.item_id.is_empty() {
        return;
    }

    let key = locator_key(identity);
    if seen.insert(key.clone()) {
        keys.push(key);
    }
}
#[cfg(test)]
fn apply_submission_to_queue_item(item: &mut DownloadQueueItem, submission: &DownloadSubmission) {
    apply_submission_projection(item, &SubmissionProjection::from(submission));
}
fn apply_submission_projection(item: &mut DownloadQueueItem, submission: &SubmissionProjection) {
    if submission.is_scryer_origin {
        item.is_scryer_origin = true;
    }
    // The submission remembers exactly which configured client the grab was
    // routed to. A client-observed row often carries only a provider-type
    // identity ("qbittorrent" as both id and type), and the unique-type
    // canonicalization above it cannot pick a config when two clients share the
    // type — so the row rendered the provider type where the operator expects
    // the configured name. Restore the real id here and let the canonicalize
    // pass that follows enrichment resolve it to the configured name.
    let item_client_id = item.client_id.trim();
    let item_has_type_fallback_id =
        item_client_id.is_empty() || item_client_id.eq_ignore_ascii_case(item.client_type.trim());
    if item_has_type_fallback_id
        && let Some(submission_client_id) = submission
            .download_client_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
    {
        item.client_id = submission_client_id.to_string();
        if item.client_type.trim().is_empty() {
            item.client_type = submission.download_client_type.clone();
        }
        // The name belongs to the config, not the submission; clear a
        // type-derived stand-in so canonicalization fills the configured name.
        if item
            .client_name
            .trim()
            .eq_ignore_ascii_case(item.client_type.trim())
        {
            item.client_name = String::new();
        }
    }
    if let Some(source_title) = submission
        .source_title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        item.title_name = source_title.to_string();
    }
    if item.source_provider.is_none() {
        item.source_provider = source_provider_label(
            submission.source_provider_name.as_deref(),
            submission.source_hint.as_deref(),
        );
    }
    if item.title_id.is_none() && !submission.title_id.trim().is_empty() {
        item.title_id = Some(submission.title_id.clone());
    }
    if item.episode_id.is_none() {
        item.episode_id.clone_from(&submission.episode_id);
    }
    if item.facet.is_none() && !submission.facet.trim().is_empty() {
        item.facet = Some(submission.facet.clone());
    }
}
pub async fn enrich_download_queue_items_from_submissions(
    app: &AppUseCase,
    items: &mut [DownloadQueueItem],
) {
    enrich_download_queue_items_from_submissions_with_original_identities(
        app,
        items,
        None,
        &mut DownloadEnrichmentPass::default(),
    )
    .await;
}
pub(crate) async fn enrich_download_queue_items_from_submissions_with_original_identities(
    app: &AppUseCase,
    items: &mut [DownloadQueueItem],
    original_source_identities: Option<&[ClientJobLocator]>,
    pass: &mut DownloadEnrichmentPass,
) {
    pass.restore_invalidated(app, items);
    pass.clear_origin_unknown();
    let mut client_items = Vec::new();
    let mut seen_client_items = HashSet::new();
    for (index, item) in items.iter().enumerate() {
        let current = download_queue_item_source_identity(item);
        push_source_identity_candidate(&mut client_items, &mut seen_client_items, current.clone());
        if current.client_id.is_none() {
            push_source_identity_candidate(
                &mut client_items,
                &mut seen_client_items,
                ClientJobLocator::new(None, &current.client_type, &current.item_id),
            );
        }

        if let Some(original) =
            original_source_identities.and_then(|identities| identities.get(index))
        {
            push_source_identity_candidate(
                &mut client_items,
                &mut seen_client_items,
                original.clone(),
            );
            if original.client_id.is_none() {
                push_source_identity_candidate(
                    &mut client_items,
                    &mut seen_client_items,
                    ClientJobLocator::new(None, &original.client_type, &original.item_id),
                );
            }
        }
    }

    let client_items: Vec<_> = client_items.iter().map(locator_key).collect();
    pass.load(app, &client_items).await;
    pass.restore_invalidated(app, items);

    // One read for the whole pass: the by-download-id fallback below is the
    // path that adopts rows Scryer never submitted, and it must not adopt a
    // row from outside the categories its client feeds Scryer.
    let adoption_scope = if items.is_empty() {
        None
    } else {
        app.download_client_category_admission_snapshot().await
    };

    for (index, item) in items.iter_mut().enumerate() {
        let before = QueueAttribution::capture(item);
        let current = download_queue_item_source_identity(item);
        let original = original_source_identities.and_then(|identities| identities.get(index));
        let mut lookup_keys = Vec::new();
        let mut seen_lookup_keys = HashSet::new();
        push_submission_lookup_key(&mut lookup_keys, &mut seen_lookup_keys, &current);
        if let Some(original) = original {
            push_submission_lookup_key(&mut lookup_keys, &mut seen_lookup_keys, original);
        }
        if current.client_id.is_none() {
            push_submission_lookup_key(
                &mut lookup_keys,
                &mut seen_lookup_keys,
                &ClientJobLocator::new(None, &current.client_type, &current.item_id),
            );
        }
        if let Some(original) = original
            && original.client_id.is_none()
        {
            push_submission_lookup_key(
                &mut lookup_keys,
                &mut seen_lookup_keys,
                &ClientJobLocator::new(None, &original.client_type, &original.item_id),
            );
        }

        // Durable identity rows are matched by client triple, which can be
        // shared across grabs (a re-added torrent reuses its hash as the item
        // id). Only the latest row's `ignored` marker may be stamped, and only
        // onto history-state items, so a live re-grab of a previously ignored
        // identity is never hidden and runtime state is otherwise
        // authoritative.
        //
        // A settled outcome (imported or failed) is stamped the same way, but
        // only when the runtime tracker has nothing to say: once the tracker
        // lets go of a finished download, this is the only record that Scryer
        // already decided it, and without it a skipped or failed import record
        // keeps the row in Import as if it still needed a decision.
        if is_history_download_state(&item.state) {
            let durable_state = lookup_keys
                .iter()
                .find_map(|key| pass.states.get(key).and_then(Option::as_ref))
                .and_then(|state| TrackedDownloadState::from_str_opt(state));
            match durable_state {
                Some(TrackedDownloadState::Ignored) => {
                    item.tracked_state = Some(TrackedDownloadState::Ignored);
                }
                Some(state @ (TrackedDownloadState::Imported | TrackedDownloadState::Failed))
                    if item.tracked_state.is_none() =>
                {
                    item.tracked_state = Some(state);
                }
                _ => {}
            }
        }

        if let Some(goals) = lookup_keys
            .iter()
            .find_map(|key| pass.goals.get(key).and_then(Option::as_ref))
        {
            apply_seed_goals_to_queue_item(item, goals);
        }

        if let Some(submission) = lookup_keys
            .iter()
            .find_map(|key| pass.submissions.get(key).and_then(Option::as_ref))
            .cloned()
        {
            apply_submission_projection(item, &submission);
            pass.remember(item, before);
            continue;
        }

        match find_submission_for_queue_item_by_download_id(app, item, original, &adoption_scope)
            .await
        {
            Ok(Some(submission)) => apply_submission_projection(item, &submission),
            Ok(None) => {
                // No submission was found, but a read that failed on the way
                // is not proof that Scryer never submitted this row.
                if !item.is_scryer_origin
                    && lookup_keys
                        .iter()
                        .any(|key| pass.submission_lookup_failed.contains(key))
                {
                    pass.mark_origin_unknown(item);
                }
            }
            Err(()) => {
                if !item.is_scryer_origin {
                    pass.mark_origin_unknown(item);
                }
            }
        }
        pass.remember(item, before);
    }

    // Rows served from the memo still owe their binding a `last_seen_at`
    // refresh once a minute. Everything that came due in this pass is written
    // here, in one transaction, instead of one per row.
    crate::download_identity::flush_shared_observation_touches(app).await;
}
/// Join the goals a torrent was grabbed under onto its queue row.
///
/// These are policy, not client state, so they live beside the observation
/// rather than inside it: the queue shows "ratio 1.4 of 2.0" only because both
/// halves reach the same row. A row with goals but no client observation still
/// gets a snapshot, so a held torrent whose client says nothing still shows
/// what it is waiting for.
fn apply_seed_goals_to_queue_item(item: &mut DownloadQueueItem, goals: &crate::PersistedSeedGoals) {
    let snapshot = item.seeding.get_or_insert_with(Default::default);
    snapshot.seed_goal_ratio = goals.seed_goal_ratio;
    snapshot.seed_goal_seconds = goals.seed_goal_seconds;
    snapshot.never_remove = goals.never_remove;
}
async fn find_submission_for_queue_item_by_download_id(
    app: &AppUseCase,
    item: &DownloadQueueItem,
    original: Option<&ClientJobLocator>,
    adoption_scope: &Option<
        std::sync::Arc<crate::services::DownloadClientCategoryAdmissionSnapshot>,
    >,
) -> Result<Option<std::sync::Arc<SubmissionProjection>>, ()> {
    let Some(download_id) = item.download_id.as_deref().map(str::trim) else {
        return Ok(None);
    };
    if download_id.is_empty() {
        return Ok(None);
    }

    // Resolving is adoption: a row with no submission and no Scryer token
    // leaves this call owning a `downloads` row and an active binding. Rows
    // outside the categories this client feeds Scryer are left alone, and a
    // row that carries a Scryer wire token is Scryer's own whatever its
    // category says.
    if !crate::download_identity::queue_item_is_in_adoption_scope(item, adoption_scope.as_deref()) {
        return Ok(None);
    }

    // Memoized: an unchanged row on an unchanged registry generation costs no
    // registry transaction at all. The poller re-reads the same queue and
    // history rows six times a minute, and this fallback runs for every row the
    // batched submission maps miss — which every row Scryer never submitted
    // always does.
    let observation = crate::download_identity::observed_queue_item_job(item);
    let memoized = crate::download_identity::resolve_observed_client_job_memoized(
        app,
        observation.clone(),
        item.download_id.as_deref(),
    )
    .await;
    let canonical_download_id = match memoized.resolution {
        crate::download_identity::ObservedClientJobResolution::Resolved(download_id) => {
            Some(download_id)
        }
        crate::download_identity::ObservedClientJobResolution::Conflict
        | crate::download_identity::ObservedClientJobResolution::BindingAlreadyEnded => {
            return Ok(None);
        }
        crate::download_identity::ObservedClientJobResolution::Unavailable => None,
    };
    // This row's by-id lookup already came back empty against this registry
    // generation, and it is the same row: nothing to look up again.
    if memoized.submission_lookup_missed {
        return Ok(None);
    }

    let mut candidates = Vec::new();
    let mut seen = HashSet::new();
    let mut push_candidate = |client_id: Option<&str>, client_type: &str| {
        let client_type = client_type.trim();
        if client_type.is_empty() {
            return;
        }
        let key = (
            normalized_download_client_id(client_id),
            client_type.to_string(),
        );
        if seen.insert(key.clone()) {
            candidates.push(key);
        }
    };

    push_candidate(
        Some(item.client_id.as_str()).filter(|value| !value.trim().is_empty()),
        &item.client_type,
    );
    if let Some(original) = original {
        push_candidate(original.client_id.as_deref(), &original.client_type);
        if original.client_id.is_none() {
            push_candidate(None, &original.client_type);
        }
    }
    if item.client_id.trim().is_empty() {
        push_candidate(None, &item.client_type);
    }

    for (client_id, client_type) in candidates {
        // Resolve above even on a hit: observation freshness and conflicts are
        // registry responsibilities, never properties of the enrichment cache.
        let cache = &app.runtime.acquisition.download_enrichment;
        let _fill = cache.fill.lock().await;
        let generation = app.runtime.acquisition.download_registry_generation();
        let cache_key = canonical_download_id.map(|id| {
            CacheKey::Fallback(
                id,
                ClientJobLocator::new(
                    Some(client_id.as_str()).filter(|s| !s.is_empty()),
                    &client_type,
                    download_id,
                ),
            )
        });
        if let Some(key) = &cache_key
            && let Some(CacheValue::Submission(Some(projection))) =
                cache
                    .state
                    .lock()
                    .await
                    .get(generation, key, tokio::time::Instant::now())
            && generation == app.runtime.acquisition.download_registry_generation()
        {
            return Ok(Some(projection));
        }
        match app
            .services
            .workflow
            .download_submissions
            .list_by_download_id_for_download(
                canonical_download_id.as_ref(),
                Some(client_id.as_str()).filter(|value| !value.trim().is_empty()),
                &client_type,
                download_id,
            )
            .await
        {
            Ok(submissions) => {
                if let Some(submission) = submissions
                    .into_iter()
                    .find(|submission| !submission.title_id.trim().is_empty())
                {
                    let projection = std::sync::Arc::new(SubmissionProjection::from(&submission));
                    let mut shared = cache.state.lock().await;
                    if let Some(key) = cache_key
                        && generation == app.runtime.acquisition.download_registry_generation()
                        && Some(projection.download_id) == canonical_download_id
                    {
                        shared.insert(
                            generation,
                            key,
                            CacheValue::Submission(Some(projection.clone())),
                            tokio::time::Instant::now(),
                        );
                    }
                    return Ok(Some(projection));
                }
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    reason_code = crate::error_reasons::download_origin::LOOKUP_FAILED,
                    client_id = %client_id,
                    client_type = %client_type,
                    "failed to load download submission by download id for queue enrichment"
                );
                // A read failure is not proof there is nothing to find, so the
                // miss is not memoized, and the row's origin is unknown.
                return Err(());
            }
        }
    }

    crate::download_identity::record_memoized_submission_lookup_miss(
        app,
        &observation,
        item.download_id.as_deref(),
    )
    .await;
    Ok(None)
}
fn config_value_is_empty(value: Option<&serde_json::Value>) -> bool {
    match value {
        None | Some(serde_json::Value::Null) => true,
        Some(serde_json::Value::String(value)) => value.trim().is_empty(),
        _ => false,
    }
}
fn config_value_to_string(value: &serde_json::Value) -> Option<String> {
    match value {
        serde_json::Value::String(value) => Some(value.trim().to_string()),
        serde_json::Value::Number(value) => Some(value.to_string()),
        serde_json::Value::Bool(value) => Some(value.to_string()),
        _ => None,
    }
    .filter(|value| !value.is_empty())
}
fn synthetic_tracked_snapshot_queue_item(
    tracked: &TrackedDownloadQueueMetadata,
    primary_client: Option<&DownloadClientConfig>,
) -> Option<DownloadQueueItem> {
    // Visibility allowlist for tracked rows that have no live client row of
    // their own. `ImportedSeeding` MUST be here: a state that is held back for
    // seeding but hidden from the queue is a download that silently
    // disappeared as far as the operator is concerned.
    match tracked.state {
        TrackedDownloadState::Imported
        | TrackedDownloadState::ImportedSeeding
        | TrackedDownloadState::Failed
        | TrackedDownloadState::ImportPending
        | TrackedDownloadState::Importing
        | TrackedDownloadState::ImportBlocked => {}
        _ => return None,
    }

    let mut item = tracked.client_item.clone();
    apply_tracked_download_activity_projection(&mut item, tracked);

    if item.client_id.trim().is_empty() && !tracked.client_id.trim().is_empty() {
        item.client_id = tracked.client_id.clone();
    }
    if item.client_type.trim().is_empty() && !tracked.client_type.trim().is_empty() {
        item.client_type = tracked.client_type.clone();
    }

    if let Some(primary_client) = primary_client {
        if item.client_id.trim().is_empty() {
            item.client_id = primary_client.id.clone();
        }
        if item.client_name.trim().is_empty() {
            item.client_name = primary_client.name.clone();
        }
        if item.client_type.trim().is_empty() {
            item.client_type = primary_client.client_type.clone();
        }
    }

    Some(item)
}
impl AppUseCase {
    async fn enrich_download_queue_items(
        &self,
        enabled_clients: &[DownloadClientConfig],
        mut items: Vec<DownloadQueueItem>,
        use_tracked_runtime_snapshot: bool,
        pass: &mut DownloadEnrichmentPass,
    ) -> Vec<DownloadQueueItem> {
        let original_source_identities = items
            .iter()
            .map(download_queue_item_source_identity)
            .collect::<Vec<_>>();
        canonicalize_download_queue_item_clients(&mut items, enabled_clients);
        enrich_download_queue_items_from_submissions_with_original_identities(
            self,
            &mut items,
            Some(&original_source_identities),
            pass,
        )
        .await;
        let primary_client = enabled_clients.first();

        if use_tracked_runtime_snapshot {
            match tokio::time::timeout(
                TRACKED_DOWNLOAD_SNAPSHOT_READ_BUDGET,
                self.runtime.acquisition.tracked_download_snapshot.read(),
            )
            .await
            {
                Ok(snapshot) => {
                    let existing_ids = items
                        .iter()
                        .map(tracked_download_id_for_item)
                        .collect::<HashSet<_>>();
                    for item in &mut items {
                        let tracked_id = tracked_download_id_for_item(item);
                        if let Some(metadata) = snapshot.get(&tracked_id) {
                            apply_tracked_download_queue_metadata(item, metadata);
                        }
                    }
                    items.extend(snapshot.iter().filter_map(|(tracked_id, metadata)| {
                        if existing_ids.contains(tracked_id) {
                            return None;
                        }
                        synthetic_tracked_snapshot_queue_item(metadata, primary_client).map(
                            |mut item| {
                                if item.download_client_item_id.trim().is_empty() {
                                    item.download_client_item_id = tracked_id.to_string();
                                }
                                apply_tracked_download_queue_metadata(&mut item, metadata);
                                item
                            },
                        )
                    }));
                }
                Err(_) => {
                    tracing::warn!(
                        budget_ms = TRACKED_DOWNLOAD_SNAPSHOT_READ_BUDGET.as_millis() as u64,
                        item_count = items.len(),
                        "download queue enrichment timed out reading tracked snapshot; returning degraded client/persisted state"
                    );
                }
            }
        }

        canonicalize_download_queue_item_clients(&mut items, enabled_clients);
        enrich_download_queue_items_from_submissions_with_original_identities(
            self, &mut items, None, pass,
        )
        .await;
        // Submission enrichment can have just restored a row's real configured
        // client id (a client-observed row only knows its provider type, and
        // with two same-type clients the unique-type pass above cannot pick
        // one). Canonicalize once more so that id resolves to the configured
        // name before anything renders it.
        canonicalize_download_queue_item_clients(&mut items, enabled_clients);

        let mut items = dedupe_download_queue_items(items)
            .into_iter()
            .map(|item| {
                let mut mapped = item;
                if let Some(primary_client) = primary_client {
                    if mapped.client_id.is_empty() {
                        mapped.client_id = primary_client.id.clone();
                    }
                    if mapped.client_name.is_empty() {
                        mapped.client_name = primary_client.name.clone();
                    }
                    if mapped.client_type.is_empty() {
                        mapped.client_type = primary_client.client_type.clone();
                    }
                }
                mapped
            })
            .collect::<Vec<_>>();

        enrich_queue_item_import_states(self, &mut items).await;

        items
            .into_iter()
            .map(|item| annotate_download_queue_item(item, primary_client))
            .collect()
    }
}
impl AppUseCase {
    async fn filter_ineligible_download_queue_items(
        &self,
        items: Vec<DownloadQueueItem>,
    ) -> Vec<DownloadQueueItem> {
        let classifications = match tokio::time::timeout(
            TRACKED_DOWNLOAD_SNAPSHOT_READ_BUDGET,
            self.runtime.acquisition.tracked_download_snapshot.read(),
        )
        .await
        {
            Ok(snapshot) => snapshot
                .iter()
                .filter_map(|(tracked_id, metadata)| {
                    metadata.import_hold.map(|hold| (tracked_id.clone(), hold))
                })
                .collect::<HashMap<_, _>>(),
            Err(_) => HashMap::new(),
        };

        let category_admission = self.download_client_category_admission_snapshot().await;
        items
            .into_iter()
            .filter(|item| {
                let tracked_id = tracked_download_id_for_item(item);
                if matches!(
                    classifications.get(&tracked_id),
                    Some(
                        crate::tracked_downloads::ImportHold::NoImportableVideo
                            | crate::tracked_downloads::ImportHold::ExternalManager
                    )
                ) {
                    return false;
                }
                crate::services::download_observation_is_admitted(
                    item.is_scryer_origin,
                    item.category.as_deref(),
                    category_admission.as_deref(),
                )
            })
            .collect()
    }
}
impl AppUseCase {
    #[cfg(test)]
    pub(crate) async fn collect_download_snapshot_items_excluding_client_types(
        &self,
        include_queue: bool,
        include_recent_history: bool,
        use_tracked_runtime_snapshot: bool,
        excluded_client_types: &[&str],
    ) -> AppResult<crate::ports::DownloadClientSnapshotOutcome> {
        self.collect_download_snapshot_with_enrichment(
            include_queue,
            include_recent_history,
            use_tracked_runtime_snapshot,
            excluded_client_types,
            &mut DownloadEnrichmentPass::default(),
        )
        .await
    }

    async fn collect_download_snapshot_with_enrichment(
        &self,
        include_queue: bool,
        include_recent_history: bool,
        use_tracked_runtime_snapshot: bool,
        excluded_client_types: &[&str],
        pass: &mut DownloadEnrichmentPass,
    ) -> AppResult<crate::ports::DownloadClientSnapshotOutcome> {
        let enabled_clients = self.enabled_download_clients_by_priority().await?;
        if enabled_clients.is_empty() {
            return Ok(crate::ports::DownloadClientSnapshotOutcome {
                any_client_read_succeeded: true,
                ..Default::default()
            });
        }

        let snapshot = if include_queue && include_recent_history {
            self.services
                .integrations
                .download_client
                .list_snapshot_outcome_excluding_client_types(
                    DOWNLOAD_QUEUE_RECENT_ACTIVITY_LIMIT,
                    excluded_client_types,
                )
                .await?
        } else {
            let queue_items = if include_queue {
                self.services
                    .integrations
                    .download_client
                    .list_queue_excluding_client_types(excluded_client_types)
                    .await?
            } else {
                Vec::new()
            };
            let history_items = if include_recent_history {
                self.services
                    .integrations
                    .download_client
                    .list_recent_activity_excluding_client_types(
                        DOWNLOAD_QUEUE_RECENT_ACTIVITY_LIMIT,
                        excluded_client_types,
                    )
                    .await?
            } else {
                Vec::new()
            };
            let mut items = queue_items;
            items.extend(history_items);
            crate::ports::DownloadClientSnapshotOutcome {
                items,
                any_client_read_succeeded: true,
                ..Default::default()
            }
        };

        let items = self
            .enrich_download_queue_items(
                &enabled_clients,
                snapshot.items,
                use_tracked_runtime_snapshot,
                pass,
            )
            .await;
        Ok(crate::ports::DownloadClientSnapshotOutcome {
            items: self.filter_ineligible_download_queue_items(items).await,
            completed_downloads: snapshot.completed_downloads,
            authoritative_client_ids: snapshot.authoritative_client_ids,
            failed_client_ids: snapshot.failed_client_ids,
            saturated_activity_windows: snapshot.saturated_activity_windows,
            any_client_read_succeeded: snapshot.any_client_read_succeeded,
        })
    }
}
fn password_retry_recovery_queue_item(submission: DownloadSubmission) -> DownloadQueueItem {
    DownloadQueueItem { client_job_protocol: None, downloaded_bytes: None,
        supports_pause: true,
        supports_resume: true,
        id: submission.download_id.to_string(),
        title_id: Some(submission.title_id.clone()),
        episode_id: None,
        title_name: submission.source_title.unwrap_or(submission.title_id),
        facet: Some(submission.facet),
        category: None,
        client_id: submission.download_client_id.unwrap_or_default(),
        client_name: String::new(),
        client_type: submission.download_client_type,
        state: DownloadQueueState::Completed,
        progress_percent: 0,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: submission.release_size_bytes,
        remaining_seconds: None,
        queued_at: None,
        last_updated_at: None,
        attention_required: true,
        attention_reason_code: Some(crate::DOWNLOAD_PASSWORD_RETRY_REASON.into()),
        attention_reason: Some(
            "A download password retry is awaiting reconciliation. Remove this download if the client no longer has the job."
                .into(),
        ),
        download_client_item_id: submission.download_client_item_id,
        download_id: Some(submission.download_id.to_wire()),
        import_status: None,
        import_type: None,
        import_error_code: None,
        import_error_message: None,
        imported_at: None,
        delete_status: None,
        delete_error_message: None,
        is_scryer_origin: true,
        source_provider: None,
        tracked_state: Some(TrackedDownloadState::ImportBlocked),
        tracked_status: Some(TrackedDownloadStatus::Warning),
        tracked_status_messages: Vec::new(),
        tracked_match_type: Some(scryer_domain::TitleMatchType::Submission),
        tracked_import_retry_at: None,
        seeding: None,
        attention_declared_extent: None,
        attention_source_fault: None,
    }
}

impl AppUseCase {
    pub(crate) async fn invalidate_download_queue_read_model(&self) {
        // Wait for any pre-mutation build before discarding its derived rows.
        let cache = &self.runtime.acquisition.download_queue_read_model;
        let _guard = cache.build_lock.lock().await;
        cache.current.write().await.take();
        cache
            .password_retry_recovery_known_empty
            .store(false, std::sync::atomic::Ordering::SeqCst);
    }

    async fn current_download_queue_read_model(
        &self,
    ) -> AppResult<(
        crate::services::DownloadQueueSnapshot,
        std::sync::Arc<crate::services::DownloadQueueReadModel>,
    )> {
        let cache = &self.runtime.acquisition.download_queue_read_model;
        let mut snapshot = self
            .runtime
            .acquisition
            .download_queue_snapshot
            .snapshot()
            .await;
        if let Some(model) = cache
            .current
            .read()
            .await
            .as_ref()
            .filter(|model| model.revision == snapshot.revision)
            .cloned()
        {
            metrics::counter!(crate::services::DOWNLOAD_QUEUE_READ_MODEL_TOTAL, "result" => "hit")
                .increment(1);
            snapshot.items = std::sync::Arc::clone(&model.items);
            return Ok((snapshot, model));
        }

        let _build_guard = cache.build_lock.lock().await;
        snapshot = self
            .runtime
            .acquisition
            .download_queue_snapshot
            .snapshot()
            .await;
        if let Some(model) = cache
            .current
            .read()
            .await
            .as_ref()
            .filter(|model| model.revision == snapshot.revision)
            .cloned()
        {
            metrics::counter!(crate::services::DOWNLOAD_QUEUE_READ_MODEL_TOTAL, "result" => "hit")
                .increment(1);
            snapshot.items = std::sync::Arc::clone(&model.items);
            return Ok((snapshot, model));
        }

        metrics::counter!(crate::services::DOWNLOAD_QUEUE_READ_MODEL_TOTAL, "result" => "miss")
            .increment(1);
        // Activity reads recover durable retry holds after a restart even if
        // the client has already removed the job. Navigation badge refreshes
        // rebuild this read model on every native snapshot revision, so an
        // empty result is remembered (under the build lock) until an explicit
        // invalidation; only a retry claim, which invalidates, adds a fence.
        let known_empty = &cache.password_retry_recovery_known_empty;
        let recovery = if known_empty.load(std::sync::atomic::Ordering::SeqCst) {
            Vec::new()
        } else {
            let recovery = self
                .services
                .workflow
                .download_submissions
                .list_password_retry_recovery_submissions()
                .await?;
            known_empty.store(recovery.is_empty(), std::sync::atomic::Ordering::SeqCst);
            recovery
        };
        if !recovery.is_empty() {
            let mut items = snapshot.items.to_vec();
            for submission in recovery {
                let locator = ClientJobLocator::from_submission(&submission);
                if items.iter().any(|item| {
                    item.download_id.as_deref() == Some(submission.download_id.to_wire().as_str())
                        || download_queue_item_source_identity(item) == locator
                }) {
                    continue;
                }
                items.push(password_retry_recovery_queue_item(submission));
            }
            snapshot.items = items.into();
        }
        let title_ids = snapshot
            .items
            .iter()
            .filter_map(|item| item.title_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let title_library_ids = self
            .services
            .catalog
            .titles
            .list_library_ids_for_titles(&title_ids)
            .await?
            .into_iter()
            .collect::<HashMap<_, _>>();
        let model = std::sync::Arc::new(crate::services::DownloadQueueReadModel::new(
            snapshot.revision,
            std::sync::Arc::clone(&snapshot.items),
            title_library_ids,
        ));
        cache.current.write().await.replace(model.clone());
        Ok((snapshot, model))
    }

    async fn download_queue_ordering(
        model: &std::sync::Arc<crate::services::DownloadQueueReadModel>,
        sort: DownloadHistorySort,
    ) -> std::sync::Arc<[usize]> {
        if let Some(ordering) = model.orderings.read().await.get(&sort).cloned() {
            return ordering;
        }
        let mut orderings = model.orderings.write().await;
        if let Some(ordering) = orderings.get(&sort).cloned() {
            return ordering;
        }
        let mut ordering = (0..model.items.len()).collect::<Vec<_>>();
        ordering.sort_by(|left, right| {
            compare_download_history_items(&model.items[*left], &model.items[*right], sort)
        });
        let ordering = std::sync::Arc::from(ordering);
        orderings.insert(sort, std::sync::Arc::clone(&ordering));
        ordering
    }

    async fn legacy_download_queue_ordering(
        model: &std::sync::Arc<crate::services::DownloadQueueReadModel>,
    ) -> std::sync::Arc<[usize]> {
        std::sync::Arc::clone(
            model
                .legacy_ordering
                .get_or_init(|| async {
                    let mut ordering = (0..model.items.len()).collect::<Vec<_>>();
                    ordering.sort_by(|left, right| {
                        compare_download_queue_items(&model.items[*left], &model.items[*right])
                    });
                    std::sync::Arc::from(ordering)
                })
                .await,
        )
    }

    pub async fn list_download_queue(
        &self,
        actor: &User,
        include_all_activity: bool,
        include_history_only: bool,
        include_import_activity: bool,
        activity_filter: DownloadActivityFilter,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        let allowed_library_ids = self.require_privileged_queue_library_ids(actor).await?;
        let can_view_operational_history = self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let (_, model) = self.current_download_queue_read_model().await?;
        let ordering = Self::legacy_download_queue_ordering(&model).await;
        Ok(ordering
            .iter()
            .map(|index| &model.items[*index])
            .filter(|item| {
                item.title_id
                    .as_deref()
                    .map_or(can_view_operational_history, |title_id| {
                        model
                            .title_library_ids
                            .get(title_id)
                            .map_or(can_view_operational_history, |library_id| {
                                allowed_library_ids.contains(library_id)
                            })
                    })
            })
            .filter(|item| include_all_activity || item.is_scryer_origin)
            .filter(|item| {
                matches_download_queue_filter(
                    item,
                    include_history_only,
                    include_import_activity,
                    activity_filter,
                )
            })
            .take(if include_history_only { 50 } else { usize::MAX })
            .cloned()
            .collect())
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "paged queue API keeps its filter and sort contract explicit"
    )]
    pub async fn list_download_queue_page(
        &self,
        actor: &User,
        limit: usize,
        offset: usize,
        filters: Option<Vec<DownloadActivityFilter>>,
        client_ids: Option<Vec<String>>,
        scryer_submitted_only: bool,
        title_id: Option<&str>,
        sort: DownloadHistorySort,
    ) -> AppResult<DownloadQueuePage> {
        let started_at = Instant::now();
        let allowed_library_ids = self.require_privileged_queue_library_ids(actor).await?;
        let can_view_operational_history = self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;

        let limit = limit.clamp(1, 200);
        let (snapshot, model) = self.current_download_queue_read_model().await?;
        let stale = snapshot.stale_at(Utc::now());
        // Not a cache hit/miss — `ready` only says whether a snapshot has ever
        // been committed. The real read-model cache metric is
        // `scryer_download_queue_read_model_total`.
        metrics::counter!(
            crate::services::DOWNLOAD_QUEUE_SNAPSHOT_READY_TOTAL,
            "ready" => if snapshot.ready { "true" } else { "false" }
        )
        .increment(1);
        let normalized_client_ids = client_ids.map(|ids| {
            ids.into_iter()
                .map(|id| id.trim().to_string())
                .filter(|id| !id.is_empty())
                .collect::<HashSet<_>>()
        });
        let ordering = Self::download_queue_ordering(&model, sort).await;
        let mut available_clients_by_id = HashMap::new();
        let mut page_items = Vec::with_capacity(limit);
        let mut total_count = 0usize;
        for index in ordering.iter().copied() {
            let item = &model.items[index];
            let authorized =
                item.title_id
                    .as_deref()
                    .map_or(can_view_operational_history, |title_id| {
                        model
                            .title_library_ids
                            .get(title_id)
                            .map_or(can_view_operational_history, |library_id| {
                                allowed_library_ids.contains(library_id)
                            })
                    });
            if !authorized
                || !matches_download_activity_filter(item, DownloadActivityFilter::All)
                || title_id.is_some_and(|title_id| item.title_id.as_deref() != Some(title_id))
                || (scryer_submitted_only && !item.is_scryer_origin)
                || filters.as_ref().is_some_and(|filters| {
                    !filters
                        .iter()
                        .any(|filter| matches_download_activity_filter(item, *filter))
                })
            {
                continue;
            }

            let client_id = download_queue_client_filter_key(item);
            available_clients_by_id
                .entry(client_id.clone())
                .or_insert_with(|| DownloadClientFilterOption {
                    client_id,
                    client_name: if item.client_name.trim().is_empty() {
                        item.client_type.trim().to_string()
                    } else {
                        item.client_name.trim().to_string()
                    },
                    client_type: item.client_type.trim().to_string(),
                });
            if !matches_download_history_client_ids(item, normalized_client_ids.as_ref()) {
                continue;
            }
            if total_count >= offset && page_items.len() < limit {
                page_items.push(item.clone());
            }
            total_count = total_count.saturating_add(1);
        }
        let mut available_clients = available_clients_by_id.into_values().collect::<Vec<_>>();
        available_clients.sort_by(|left, right| {
            compare_case_insensitive(&left.client_name, &right.client_name)
                .then_with(|| compare_case_insensitive(&left.client_type, &right.client_type))
                .then_with(|| left.client_id.cmp(&right.client_id))
        });
        let has_more = offset.saturating_add(page_items.len()) < total_count;
        metrics::histogram!(crate::services::DOWNLOAD_QUEUE_PAGE_DURATION_SECONDS)
            .record(started_at.elapsed().as_secs_f64());
        // `scryer_download_queue_snapshot_age_seconds` is no longer set here:
        // the poller tick owns it, so it keeps moving with no viewer.

        Ok(DownloadQueuePage {
            items: page_items,
            has_more,
            total_count,
            available_clients,
            revision: snapshot.revision,
            updated_at: snapshot.updated_at,
            ready: snapshot.ready,
            stale,
        })
    }

    /// The queued items (see [`download_queue_item_is_queued`]) of titles in
    /// `library_ids` that `actor` may read the queue of, in queue order. The
    /// read is the in-memory queue; it refuses as the queue page does when
    /// `actor` holds the queue permission in no library. Items without a
    /// title are left out: no library can be said to hold them.
    pub(crate) async fn arr_compat_queued_items(
        &self,
        actor: &User,
        library_ids: &HashSet<String>,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        let allowed_library_ids = self.require_privileged_queue_library_ids(actor).await?;
        let (_, model) = self.current_download_queue_read_model().await?;
        let ordering = Self::legacy_download_queue_ordering(&model).await;
        Ok(ordering
            .iter()
            .map(|index| &model.items[*index])
            .filter(|item| {
                item.title_id
                    .as_deref()
                    .and_then(|title_id| model.title_library_ids.get(title_id))
                    .is_some_and(|library_id| {
                        allowed_library_ids.contains(library_id) && library_ids.contains(library_id)
                    })
            })
            .filter(|item| download_queue_item_is_queued(item))
            .cloned()
            .collect())
    }

    /// The [`arr_compat_queue_key`] of every item in the queue, or `None`
    /// while the queue is not known to be complete: before its first read,
    /// after a client read failed, or once it has gone stale.
    pub(crate) async fn arr_compat_live_queue_keys(&self) -> AppResult<Option<HashSet<String>>> {
        let (snapshot, model) = self.current_download_queue_read_model().await?;
        if snapshot.stale_at(Utc::now()) {
            return Ok(None);
        }
        Ok(Some(model.items.iter().map(arr_compat_queue_key).collect()))
    }
}

/// The stable key of a queue item for the Sonarr/Radarr compatibility API:
/// its download client and the client's own id for the job.
pub(crate) fn arr_compat_queue_key(item: &DownloadQueueItem) -> String {
    download_queue_item_key(item)
}

impl AppUseCase {
    async fn find_download_queue_item_raw(
        &self,
        client_id: Option<&str>,
        client_type: Option<&str>,
        download_client_item_id: &str,
    ) -> AppResult<Option<DownloadQueueItem>> {
        let target_download_client_item_id = download_client_item_id.trim();
        if target_download_client_item_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::integration::DOWNLOAD_CLIENT_ITEM_ID_REQUIRED,
                "download client item id is required".to_string(),
            ));
        }

        let normalized_client_type = client_type
            .map(|value| value.trim().to_lowercase())
            .filter(|value| !value.is_empty());
        let normalized_client_id = client_id
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);

        let snapshot = self
            .runtime
            .acquisition
            .download_queue_snapshot
            .snapshot()
            .await;
        Ok(snapshot
            .items
            .iter()
            .find(|item| {
                item.download_client_item_id == target_download_client_item_id
                    && normalized_client_id
                        .as_ref()
                        .is_none_or(|client_id| item.client_id == *client_id)
                    && normalized_client_type.as_ref().is_none_or(|client_type| {
                        item.client_type.eq_ignore_ascii_case(client_type)
                    })
            })
            .cloned())
    }
}
impl AppUseCase {
    pub async fn list_download_queue_for_title(
        &self,
        actor: &User,
        title_id: &str,
        include_all_activity: bool,
        include_history_only: bool,
        include_import_activity: bool,
        activity_filter: DownloadActivityFilter,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        self.require_privileged_library_access(actor, &title.library_id)
            .await?;
        let (_, model) = self.current_download_queue_read_model().await?;
        let ordering = Self::legacy_download_queue_ordering(&model).await;
        Ok(ordering
            .iter()
            .map(|index| &model.items[*index])
            .filter(|item| item.title_id.as_deref() == Some(title_id))
            .filter(|item| include_all_activity || item.is_scryer_origin)
            .filter(|item| {
                matches_download_queue_filter(
                    item,
                    include_history_only,
                    include_import_activity,
                    activity_filter,
                )
            })
            .take(if include_history_only { 50 } else { usize::MAX })
            .cloned()
            .collect())
    }
}
impl AppUseCase {
    /// Refuse a manual import against a download the queue says is not in a
    /// state to take one, using the same rule that decides the button.
    ///
    /// A download the queue does not know about is allowed through: hand-added
    /// and orphaned sources are resolved from the client directly and have
    /// never had a queue row to gate on.
    pub(crate) async fn require_manual_import_eligible_source(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<()> {
        let Ok((_, model)) = self.current_download_queue_read_model().await else {
            return Ok(());
        };
        let Some(item) = model
            .items
            .iter()
            .find(|item| download_queue_item_source_identity(item) == *identity)
        else {
            return Ok(());
        };
        if download_queue_item_allows_manual_import(item) {
            return Ok(());
        }

        Err(AppError::validation_refused(
            crate::error_reasons::integration::DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW,
            "this download is not in a state that can be imported by hand right now".to_string(),
        ))
    }

    /// Refuse a manual pick of a download one of whose imports is a disc
    /// import that placed its file, or that waits for its disc copy; see
    /// [`crate::disc_pick_refusal`]. The imports are read by the download's
    /// client entry, and by its canonical id when it is known.
    pub(crate) async fn require_disc_pick_allowed(
        &self,
        identity: &ClientJobLocator,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        pick_is_disc: bool,
    ) -> AppResult<()> {
        let imports = &self.services.workflow.imports;
        let mut records = imports
            .list_imports_for_identities(std::slice::from_ref(identity))
            .await?;
        if let Some(download_id) = canonical_download_id {
            records.extend(
                imports
                    .list_imports_for_canonical_download(download_id)
                    .await?,
            );
        }
        match records.iter().find_map(|record| {
            crate::disc_pick_refusal(
                record.status,
                Some(&record.payload_json),
                record.result_json.as_deref(),
                pick_is_disc,
            )
        }) {
            Some(refusal) => Err(refusal),
            None => Ok(()),
        }
    }

    /// Refuse to ignore a download the queue says is not in a state to be
    /// ignored, using the same rule that decides the button.
    ///
    /// A download the queue does not know about is allowed through to the
    /// durable ignore, which keeps its own refusal for a download that already
    /// reached a terminal outcome.
    pub(crate) async fn require_ignorable_source(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<()> {
        let Ok((_, model)) = self.current_download_queue_read_model().await else {
            return Ok(());
        };
        let Some(item) = model
            .items
            .iter()
            .find(|item| download_queue_item_source_identity(item) == *identity)
        else {
            return Ok(());
        };
        if download_queue_item_allows_ignore(item) {
            return Ok(());
        }

        Err(AppError::validation_refused(
            crate::error_reasons::integration::TRACKED_DOWNLOAD_NOT_IGNORABLE,
            "only a download whose import is blocked or failed can be ignored".to_string(),
        ))
    }

    /// Refuse to run a download's automatic import now unless the queue says
    /// it is waiting out its retry backoff, using the same rule that decides
    /// the button. A download the queue does not know about has no waiting
    /// attempt, so it is refused too.
    pub(crate) async fn require_import_retry_waiting_source(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<()> {
        let (_, model) = self.current_download_queue_read_model().await?;
        if model.items.iter().any(|item| {
            download_queue_item_source_identity(item) == *identity
                && download_queue_item_allows_retry_import_now(item)
        }) {
            return Ok(());
        }

        Err(AppError::validation_refused(
            crate::error_reasons::integration::TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY,
            "this download's import is not waiting to be retried".to_string(),
        ))
    }

    /// Resolve a local password retry only when the latest attempt still belongs
    /// to the same canonical download. The retry mutation rechecks eligibility.
    pub async fn password_retry_import_id_for_download(
        &self,
        actor: &User,
        download_id: &str,
        source: &ClientJobLocator,
    ) -> AppResult<Option<String>> {
        match self
            .require_any_library_permission(actor, scryer_domain::LibraryPermission::ResolveImports)
            .await
        {
            Ok(()) => {}
            Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {
                return Ok(None);
            }
            Err(error) => return Err(error),
        }
        let Some(download_id) =
            scryer_domain::download_identity::DownloadId::from_wire(download_id)
        else {
            return Ok(None);
        };
        let Some(submission) = self
            .services
            .workflow
            .download_submissions
            .find_by_canonical_download_id(&download_id)
            .await?
        else {
            return Ok(None);
        };
        if !submission.title_id.is_empty() {
            match self
                .require_title_library_permission(
                    actor,
                    &submission.title_id,
                    scryer_domain::LibraryPermission::ResolveImports,
                )
                .await
            {
                Ok(_) => {}
                Err(
                    AppError::Unauthorized(_)
                    | AppError::UnauthorizedReason { .. }
                    | AppError::NotFound(_)
                    | AppError::NotFoundReason { .. },
                ) => return Ok(None),
                Err(error) => return Err(error),
            }
        }
        let records = self
            .services
            .workflow
            .imports
            .list_imports_for_identities(std::slice::from_ref(source))
            .await?;
        let Some(record) = records
            .into_iter()
            .max_by(|left, right| left.updated_at.cmp(&right.updated_at))
        else {
            return Ok(None);
        };
        if !matches!(
            record.status,
            scryer_domain::ImportStatus::Failed | scryer_domain::ImportStatus::Skipped
        ) || self
            .services
            .workflow
            .imports
            .canonical_download_id_for_import(&record.id)
            .await?
            != Some(download_id)
        {
            return Ok(None);
        }
        let password_failed = record
            .result_json
            .as_deref()
            .and_then(|json| serde_json::from_str::<scryer_domain::ImportResult>(json).ok())
            .is_some_and(|result| {
                result.skip_reason == Some(scryer_domain::ImportSkipReason::PasswordRequired)
            });
        Ok(password_failed.then_some(record.id))
    }

    pub async fn list_download_import_page(
        &self,
        actor: &User,
        limit: usize,
        offset: usize,
        filter: DownloadImportFilter,
    ) -> AppResult<DownloadImportPage> {
        self.require_any_library_permission(
            actor,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;

        let limit = limit.clamp(1, 100);
        let items = self
            .collect_download_history_items_for_actor(
                actor,
                &self
                    .authorized_library_ids(
                        actor,
                        None,
                        scryer_domain::LibraryPermission::ResolveImports,
                    )
                    .await?
                    .into_iter()
                    .collect(),
                DurableHistoryRows::Skip,
            )
            .await?
            .into_iter()
            // `is_scryer_origin` is not an ownership filter: hand-added
            // downloads remain eligible for manual assignment. The shared
            // collector has already excluded only runtime-classified or
            // non-owned-category sources.
            .filter(|item| matches_download_import_filter(item, filter))
            .collect::<Vec<_>>();

        let mut items = items;
        items.sort_by(|left, right| {
            let left_rank = match classify_download_queue_item(left).import_filter {
                Some(DownloadImportFilter::Importing) => 0,
                Some(DownloadImportFilter::Pending) => 1,
                Some(DownloadImportFilter::Blocked) => 2,
                Some(DownloadImportFilter::Failed) => 3,
                _ => 4,
            };
            let right_rank = match classify_download_queue_item(right).import_filter {
                Some(DownloadImportFilter::Importing) => 0,
                Some(DownloadImportFilter::Pending) => 1,
                Some(DownloadImportFilter::Blocked) => 2,
                Some(DownloadImportFilter::Failed) => 3,
                _ => 4,
            };
            left_rank.cmp(&right_rank).then_with(|| {
                parse_sort_value(
                    right.last_updated_at.as_deref(),
                    left.last_updated_at.as_deref(),
                )
            })
        });

        let total_count = items.len();
        let page_items = items
            .into_iter()
            .skip(offset)
            .take(limit)
            .collect::<Vec<_>>();
        let has_more = offset.saturating_add(page_items.len()) < total_count;

        Ok(DownloadImportPage {
            items: page_items,
            has_more,
            total_count,
        })
    }
}
impl AppUseCase {
    pub async fn count_download_import_items(
        &self,
        actor: &User,
        filter: DownloadImportFilter,
    ) -> AppResult<i64> {
        self.require_any_library_permission(
            actor,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;

        let count = self
            .collect_download_history_items_for_actor(
                actor,
                &self
                    .authorized_library_ids(
                        actor,
                        None,
                        scryer_domain::LibraryPermission::ResolveImports,
                    )
                    .await?
                    .into_iter()
                    .collect(),
                DurableHistoryRows::Skip,
            )
            .await?
            .into_iter()
            // Must mirror list_download_import_page exactly (see the note
            // there); if these two disagree the import badge count drifts from
            // the rows the tab actually shows.
            .filter(|item| matches_download_import_filter(item, filter))
            .count();

        Ok(count as i64)
    }
}
impl AppUseCase {
    #[expect(
        clippy::too_many_arguments,
        reason = "download-history queries mirror the user-visible filter surface explicitly"
    )]
    pub async fn list_download_history_page(
        &self,
        actor: &User,
        limit: usize,
        offset: usize,
        filters: Option<Vec<DownloadHistoryFilter>>,
        client_ids: Option<Vec<String>>,
        scryer_submitted_only: bool,
        sort: Option<DownloadHistorySort>,
    ) -> AppResult<DownloadHistoryPage> {
        let allowed_library_ids = self.require_privileged_queue_library_ids(actor).await?;

        let limit = limit.clamp(1, 50);
        let normalized_client_ids = client_ids.map(|ids| {
            ids.into_iter()
                .map(|id| id.trim().to_string())
                .filter(|id| !id.is_empty())
                .collect::<HashSet<_>>()
        });
        let mut items = self
            .collect_download_history_items_for_actor(
                actor,
                &allowed_library_ids,
                DurableHistoryRows::Include,
            )
            .await?
            .into_iter()
            .filter(|item| {
                matches!(
                    classify_download_queue_item(item).bucket,
                    DownloadQueueBucket::HistorySuccess | DownloadQueueBucket::HistoryFailed
                )
            })
            .collect::<Vec<_>>();
        items.retain(|item| matches_download_history_filters(item, filters.as_deref()));
        if scryer_submitted_only {
            items.retain(|item| item.is_scryer_origin);
        }
        let available_clients = collect_download_client_filter_options(&items);
        items.retain(|item| {
            matches_download_history_client_ids(item, normalized_client_ids.as_ref())
        });
        if let Some(sort) = sort {
            sort_download_history_items(&mut items, sort);
        } else {
            items.sort_by(|left, right| {
                parse_sort_value(
                    right.last_updated_at.as_deref(),
                    left.last_updated_at.as_deref(),
                )
            });
        }

        let total_count = items.len();
        let page_items = items
            .into_iter()
            .skip(offset)
            .take(limit)
            .collect::<Vec<_>>();
        let has_more = offset.saturating_add(page_items.len()) < total_count;

        Ok(DownloadHistoryPage {
            items: page_items,
            has_more,
            total_count,
            available_clients,
        })
    }
}
impl AppUseCase {
    pub async fn list_download_queue_snapshot(
        &self,
        actor: &User,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        let allowed_library_ids = self.require_privileged_queue_library_ids(actor).await?;
        let can_view_operational_history = self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        let (_, model) = self.current_download_queue_read_model().await?;
        let ordering = Self::legacy_download_queue_ordering(&model).await;
        Ok(ordering
            .iter()
            .map(|index| &model.items[*index])
            .filter(|item| {
                item.title_id
                    .as_deref()
                    .map_or(can_view_operational_history, |title_id| {
                        model
                            .title_library_ids
                            .get(title_id)
                            .map_or(can_view_operational_history, |library_id| {
                                allowed_library_ids.contains(library_id)
                            })
                    })
            })
            .cloned()
            .collect())
    }
}
impl AppUseCase {
    pub async fn find_download_queue_item(
        &self,
        actor: &User,
        client_id: Option<&str>,
        client_type: Option<&str>,
        download_client_item_id: &str,
    ) -> AppResult<Option<DownloadQueueItem>> {
        let allowed_library_ids = self.require_privileged_queue_library_ids(actor).await?;
        let item = self
            .find_download_queue_item_raw(client_id, client_type, download_client_item_id)
            .await?;
        let Some(item) = item else {
            return Ok(None);
        };
        let visible = self
            .filter_download_queue_items_for_libraries(actor, vec![item], &allowed_library_ids)
            .await?;
        Ok(visible.into_iter().next())
    }

    pub async fn update_import_transfer_progress_and_notify(
        &self,
        import_id: &str,
        phase: scryer_domain::ImportTransferPhase,
        bytes: u64,
        total_bytes: u64,
    ) -> AppResult<()> {
        let bytes = i64::try_from(bytes).unwrap_or(i64::MAX);
        let total_bytes = i64::try_from(total_bytes).unwrap_or(i64::MAX);
        self.services
            .workflow
            .imports
            .update_import_transfer_progress(import_id, phase, bytes, total_bytes)
            .await?;
        self.refresh_import_record_queue_snapshot(import_id).await;
        Ok(())
    }
}
/// The grab recorded for the download that owns a client job, or, when no grab
/// is recorded under that download, the one the job's grabs agree on as the
/// import reads them.
async fn submission_owning_client_job(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    locator: &ClientJobLocator,
) -> AppResult<Option<DownloadSubmission>> {
    let submissions = &app.services.workflow.download_submissions;
    match submissions
        .find_by_client_item_id_for_download(canonical_download_id, locator)
        .await?
    {
        Some(submission) => Ok(Some(submission)),
        None => Ok(match crate::download_identity::ClientJobGrab::by_client_job(app, locator).await? {
            crate::download_identity::ClientJobGrab::Grab(submission) => Some(*submission),
            crate::download_identity::ClientJobGrab::Unrecorded | crate::download_identity::ClientJobGrab::Ambiguous(_) => None,
        }),
    }
}

impl AppUseCase {
    pub async fn find_download_queue_scope(
        &self,
        actor: &User,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<Option<SubmissionScope>> {
        self.require_privileged_queue_library_ids(actor).await?;

        let submission = submission_owning_client_job(
            self,
            None,
            &ClientJobLocator::new(client_id, client_type, download_client_item_id),
        )
        .await?;
        if let Some(submission) = submission.as_ref() {
            if matches!(submission.scope, SubmissionScope::Orphan) {
                return Ok(Some(SubmissionScope::Orphan));
            }
            let Some(title) = self
                .services
                .catalog
                .titles
                .get_by_id(&submission.title_id)
                .await?
            else {
                tracing::warn!(
                    title_id = %submission.title_id,
                    client_type,
                    download_client_item_id,
                    "download submission scope refers to a missing title; ignoring stale scope"
                );
                return Ok(None);
            };
            self.require_privileged_library_access(actor, &title.library_id)
                .await?;
        }
        Ok(submission.map(|submission| submission.scope))
    }
}
fn parse_sort_value(left: Option<&str>, right: Option<&str>) -> std::cmp::Ordering {
    fn parse(value: Option<&str>) -> i64 {
        value
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(0)
    }

    parse(left).cmp(&parse(right))
}
fn dedupe_download_queue_items(items: Vec<DownloadQueueItem>) -> Vec<DownloadQueueItem> {
    let mut deduped: Vec<DownloadQueueItem> = Vec::with_capacity(items.len());
    let mut key_to_index: HashMap<String, usize> = HashMap::with_capacity(items.len());

    for item in items {
        let key = download_queue_item_key(&item);
        if let Some(index) = key_to_index.get(&key).copied() {
            merge_download_queue_item(&mut deduped[index], item);
            continue;
        }

        key_to_index.insert(key, deduped.len());
        deduped.push(item);
    }

    deduped
}
fn download_queue_item_key(item: &DownloadQueueItem) -> String {
    if item.client_type.is_empty() && item.download_client_item_id.is_empty() {
        return item.id.clone();
    }

    if !item.client_id.trim().is_empty() {
        return format!("{}:{}", item.client_id, item.download_client_item_id);
    }

    format!("{}:{}", item.client_type, item.download_client_item_id)
}
fn merge_download_queue_item(existing: &mut DownloadQueueItem, incoming: DownloadQueueItem) {
    if existing.title_id.is_none() {
        existing.title_id = incoming.title_id.clone();
    }
    if existing.episode_id.is_none() {
        existing.episode_id = incoming.episode_id.clone();
    }
    if existing.title_name.trim().is_empty() || existing.title_name == "Unnamed download" {
        existing.title_name = incoming.title_name.clone();
    }
    if existing.facet.is_none() {
        existing.facet = incoming.facet.clone();
    }
    if existing.client_id.is_empty() {
        existing.client_id = incoming.client_id.clone();
    }
    if existing.client_name.is_empty() {
        existing.client_name = incoming.client_name.clone();
    }
    if existing.client_type.is_empty() {
        existing.client_type = incoming.client_type.clone();
    }

    if let Some(size_bytes) = incoming.size_bytes {
        existing.size_bytes = Some(existing.size_bytes.unwrap_or(size_bytes).max(size_bytes));
    }
    if existing.remaining_seconds.is_none() {
        existing.remaining_seconds = incoming.remaining_seconds;
    }
    if existing.queued_at.is_none() {
        existing.queued_at = incoming.queued_at.clone();
    }
    if existing.last_updated_at.is_none() {
        existing.last_updated_at = incoming.last_updated_at.clone();
    }

    if queue_state_merge_rank(&incoming.state) > queue_state_merge_rank(&existing.state)
        || (incoming.progress_percent > existing.progress_percent
            && queue_state_merge_rank(&incoming.state) == queue_state_merge_rank(&existing.state))
    {
        existing.state = incoming.state;
        existing.progress_percent = incoming.progress_percent;
    } else {
        existing.progress_percent = existing.progress_percent.max(incoming.progress_percent);
    }

    existing.attention_required |= incoming.attention_required;
    if existing.attention_reason.is_none() {
        existing.attention_reason = incoming.attention_reason.clone();
        existing.attention_reason_code = incoming.attention_reason_code.clone();
        existing.attention_declared_extent = incoming.attention_declared_extent;
        existing.attention_source_fault = incoming.attention_source_fault;
    }
    if incoming.import_status.is_some() {
        existing.import_status = incoming.import_status;
        existing.import_transfer_phase = incoming.import_transfer_phase;
        existing.import_transfer_bytes = incoming.import_transfer_bytes;
        existing.import_transfer_total_bytes = incoming.import_transfer_total_bytes;
        existing.import_transfer_started_at = incoming.import_transfer_started_at.clone();
        existing.import_transfer_updated_at = incoming.import_transfer_updated_at.clone();
    }
    if incoming.import_error_message.is_some() {
        existing.import_error_message = incoming.import_error_message.clone();
    }
    if incoming.imported_at.is_some() {
        existing.imported_at = incoming.imported_at.clone();
    }
    existing.is_scryer_origin |= incoming.is_scryer_origin;
}
fn queue_state_merge_rank(state: &DownloadQueueState) -> u8 {
    match state {
        DownloadQueueState::Paused => 0,
        DownloadQueueState::Queued => 1,
        DownloadQueueState::Downloading => 2,
        DownloadQueueState::Verifying
        | DownloadQueueState::Repairing
        | DownloadQueueState::Extracting => 3,
        DownloadQueueState::Completed => 4,
        DownloadQueueState::ImportPending => 5,
        DownloadQueueState::Warning => 6,
        // A terminal failure outranks a recoverable warning: if two
        // observations of the same item disagree, the one that ends the grab is
        // the one to keep.
        DownloadQueueState::Failed => 7,
    }
}
/// `Warning` is deliberately absent: the download is still live in the client,
/// so the row is activity that needs a look, not a finished grab.
fn is_history_download_state(state: &DownloadQueueState) -> bool {
    matches!(
        state,
        DownloadQueueState::Completed
            | DownloadQueueState::ImportPending
            | DownloadQueueState::Failed
    )
}

#[cfg(test)]
mod queue_query_unit_tests {
    use super::*;
    use crate::{DownloadSubmission, DownloadSubmissionPurpose, SubmissionScope};

    fn queue_item() -> DownloadQueueItem {
        DownloadQueueItem { client_job_protocol: None, downloaded_bytes: None,
            supports_pause: true,
            supports_resume: true,
            id: "item-1".to_string(),
            title_id: None,
            episode_id: None,
            title_name: "Observed.Release.2026".to_string(),
            facet: None,
            category: None,
            client_id: "client-1".to_string(),
            client_name: "Client".to_string(),
            client_type: "weaver".to_string(),
            state: DownloadQueueState::Completed,
            progress_percent: 100,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            size_bytes: None,
            remaining_seconds: None,
            queued_at: None,
            last_updated_at: None,
            attention_required: false,
            attention_reason_code: None,
            attention_reason: None,
            download_client_item_id: "item-1".to_string(),
            download_id: None,
            import_status: None,
            import_type: None,
            import_error_code: None,
            import_error_message: None,
            imported_at: None,
            delete_status: None,
            delete_error_message: None,
            is_scryer_origin: false,
            source_provider: None,
            tracked_state: None,
            tracked_status: None,
            tracked_status_messages: Vec::new(),
            tracked_match_type: None,
            tracked_import_retry_at: None,
            seeding: None,
            attention_declared_extent: None,
            attention_source_fault: None,
        }
    }

    fn submission(scope: SubmissionScope) -> DownloadSubmission {
        DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: "title-1".to_string(),
            purpose: DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("client-1".to_string()),
            download_client_type: "weaver".to_string(),
            download_client_item_id: "item-1".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: None,
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    #[test]
    fn password_retry_recovery_exposes_a_localizable_reason_code() {
        let item = password_retry_recovery_queue_item(submission(SubmissionScope::Title));

        assert!(item.attention_required);
        assert_eq!(
            item.attention_reason_code.as_deref(),
            Some(crate::DOWNLOAD_PASSWORD_RETRY_REASON),
        );
        assert!(item.attention_reason.as_deref().is_some_and(|reason| {
            !reason.is_empty() && reason != crate::DOWNLOAD_PASSWORD_RETRY_REASON
        }));
        assert_eq!(
            item.tracked_state,
            Some(TrackedDownloadState::ImportBlocked)
        );
    }

    #[test]
    fn orphan_submission_enriches_metadata_without_claiming_scryer_origin() {
        let mut item = queue_item();
        apply_submission_to_queue_item(&mut item, &submission(SubmissionScope::Orphan));

        assert_eq!(item.title_id.as_deref(), Some("title-1"));
        assert_eq!(item.facet.as_deref(), Some("movie"));
        assert!(!item.is_scryer_origin);

        apply_submission_to_queue_item(&mut item, &submission(SubmissionScope::Title));
        assert!(item.is_scryer_origin);
    }

    #[test]
    fn submission_enrichment_prefers_raw_release_title() {
        let mut item = queue_item();
        let mut submitted = submission(SubmissionScope::Title);
        submitted.source_title = Some("GroupTag.Quiet.Meridian.252-279.BD-GROUP".to_string());

        apply_submission_to_queue_item(&mut item, &submitted);

        assert_eq!(item.title_name, "GroupTag.Quiet.Meridian.252-279.BD-GROUP");

        item.title_name = "Client Display Name".to_string();
        submitted.source_title = Some("  ".to_string());
        apply_submission_to_queue_item(&mut item, &submitted);
        assert_eq!(item.title_name, "Client Display Name");
    }
}
