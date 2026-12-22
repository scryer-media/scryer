use super::*;

#[path = "arr_compat_bridge.rs"]
mod arr_compat_bridge;

/// Rows one page of the external pending-release read takes.
const EXTERNAL_PENDING_PAGE_SIZE: usize = 500;

/// The longest a parked announcement waits to be looked at again. A delay that
/// runs out sooner is looked at when it does; this bounds how long one held by
/// something else (no download client, a full queue, a changed delay profile)
/// goes unnoticed.
pub(crate) const PARKED_ANNOUNCEMENT_RECHECK: std::time::Duration =
    std::time::Duration::from_mins(5);

/// What one pass over the parked announcements did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ParkedAnnouncementRun {
    /// Handed to a download client.
    pub(crate) submitted: usize,
    /// Closed because the same release had already been submitted.
    pub(crate) settled: usize,
}

impl ParkedAnnouncementRun {
    pub(crate) fn did_work(self) -> bool {
        self.submitted > 0 || self.settled > 0
    }
}

/// The explanation a parked release stores: `explanation`, the one the
/// decision row records, with the announcement a parked external release
/// carries.
pub(super) fn pending_explanation_for(
    candidate: &IndexerSearchResult,
    explanation: &crate::ReleaseDecisionExplanation,
) -> Option<String> {
    match candidate.extra.get("external_announcement") {
        Some(announcement) => {
            scryer_codec::json::to_string(&explanation.clone().with_announcement(
                crate::acquisition::decision_explanation::RecordedAnnouncement::from_extra(
                    announcement,
                ),
            ))
            .ok()
        }
        None => scryer_codec::json::to_string(explanation).ok(),
    }
}

/// The announcement a stored scoring log carries, every other key skipped.
#[derive(Default)]
struct AnnouncementOf<'a> {
    /// `Value` on purpose: the announcement goes back into the release's
    /// `extra` map as given. `null` is kept.
    external_announcement: Option<serde_json::Value>,
    log: std::marker::PhantomData<&'a str>,
}

scryer_codec::lenient_record!(AnnouncementOf {
    "external_announcement" => external_announcement via scryer_codec::json::lenient::present_entry,
});

pub(super) fn restore_announcement(
    pending: &PendingRelease,
    extra: &mut HashMap<String, serde_json::Value>,
) -> IndexerResponseAttributes {
    let announcement = pending
        .scoring_log_json
        .as_deref()
        .and_then(|value| {
            scryer_codec::json::from_str::<
                scryer_codec::json::lenient::OptionalObject<AnnouncementOf<'_>>,
            >(value)
            .ok()
        })
        .and_then(|stored| stored.into_inner()?.external_announcement);
    let Some(announcement) = announcement else {
        return IndexerResponseAttributes::default();
    };
    if let Some(flags) = announcement
        .get("flags")
        .and_then(serde_json::Value::as_array)
    {
        for flag in flags.iter().filter_map(serde_json::Value::as_str) {
            extra.insert(flag.to_owned(), serde_json::Value::Bool(true));
        }
    }
    let id = |key| {
        announcement
            .get(key)
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
    };
    let attributes = IndexerResponseAttributes {
        tvdb_id: id("tvdb_id"),
        tmdb_id: id("tmdb_id"),
        imdb_id: id("imdb_id"),
        categories: vec![],
        ..Default::default()
    };
    extra.insert("external_announcement".into(), announcement);
    attributes
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalReleaseProtocol {
    Usenet,
    Torrent,
}

#[derive(Clone, Debug)]
pub struct ExternalReleaseInput {
    pub name: String,
    pub download_url: String,
    pub protocol: ExternalReleaseProtocol,
    pub source: String,
    pub size_bytes: Option<i64>,
    pub published_at: Option<DateTime<Utc>>,
    pub external_ids: IndexerResponseAttributes,
    pub flags: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalReleaseStatus {
    Queued,
    Held,
    Rejected,
    Duplicate,
}

#[derive(Clone, Debug)]
pub struct ExternalReleaseOutcome {
    pub status: ExternalReleaseStatus,
    pub reasons: Vec<String>,
    pub title_id: Option<String>,
    pub download_id: Option<String>,
    pub pending_id: Option<String>,
}

impl ExternalReleaseOutcome {
    fn rejected(reason: impl Into<String>) -> Self {
        Self {
            status: ExternalReleaseStatus::Rejected,
            reasons: vec![reason.into()],
            title_id: None,
            download_id: None,
            pending_id: None,
        }
    }
}

impl ExternalReleaseInput {
    fn into_candidate(self) -> AppResult<IndexerSearchResult> {
        let name = self.name.trim();
        let source = self.source.trim();
        let download_url = self.download_url.trim();
        if download_url.len() > 16_384 || self.flags.len() > 32 {
            return Err(AppError::validation_refused(
                crate::error_reasons::acquisition::RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT,
                "release URL or flag list exceeds the input limit",
            ));
        }
        if name.is_empty() || name.len() > 2048 || source.is_empty() || source.len() > 256 {
            return Err(AppError::validation_refused(
                crate::error_reasons::acquisition::RELEASE_NAME_SOURCE_REQUIRED_INVALID,
                "release name and source are required and must be bounded",
            ));
        }
        if self.size_bytes.is_some_and(|size| size < 0) {
            return Err(AppError::validation_refused(
                crate::error_reasons::acquisition::RELEASE_SIZE_OUT_OF_RANGE,
                "release size must not be negative",
            ));
        }
        let magnet_hash = crate::extract_magnet_info_hash(download_url);
        let source_kind = if magnet_hash.is_some() {
            if self.protocol != ExternalReleaseProtocol::Torrent {
                return Err(AppError::validation_refused(
                    crate::error_reasons::acquisition::MAGNET_REQUIRES_TORRENT_PROTOCOL,
                    "a magnet requires the torrent protocol",
                ));
            }
            DownloadSourceKind::MagnetUri
        } else {
            let url = url::Url::parse(download_url).map_err(|_| {
                AppError::validation_refused(
                    crate::error_reasons::acquisition::RELEASE_DOWNLOAD_URL_INVALID,
                    "release download URL is invalid",
                )
            })?;
            if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
                return Err(AppError::validation_refused(
                    crate::error_reasons::acquisition::RELEASE_URL_INVALID,
                    "release URL must use HTTP, HTTPS, or a valid magnet",
                ));
            }
            match self.protocol {
                ExternalReleaseProtocol::Usenet => DownloadSourceKind::NzbUrl,
                ExternalReleaseProtocol::Torrent => DownloadSourceKind::TorrentFile,
            }
        };
        let mut extra = HashMap::new();
        extra.insert(
            "external_announcement".into(),
            serde_json::json!({
                "flags": self.flags,
                "tvdb_id": self.external_ids.tvdb_id,
                "tmdb_id": self.external_ids.tmdb_id,
                "imdb_id": self.external_ids.imdb_id,
            }),
        );
        if let Some(hash) = magnet_hash {
            extra.insert("info_hash".into(), serde_json::Value::String(hash));
        }
        for flag in self.flags {
            if !matches!(
                flag.as_str(),
                "freeleech"
                    | "halfleech"
                    | "double_upload"
                    | "internal"
                    | "scene"
                    | "freeleech_75"
                    | "freeleech_25"
                    | "nuked"
                    | "subtitles"
                    | "golden"
                    | "approved"
            ) {
                return Err(AppError::validation_refused(
                    crate::error_reasons::acquisition::RELEASE_FLAG_UNSUPPORTED,
                    format!("unsupported release flag: {flag}"),
                ));
            }
            extra.insert(flag, serde_json::Value::Bool(true));
        }
        Ok(IndexerSearchResult {
            http: None,
            indexer_id: None,
            source: source.to_owned(),
            title: name.to_owned(),
            link: None,
            download_url: Some(download_url.to_owned()),
            source_kind: Some(source_kind),
            size_bytes: self.size_bytes,
            published_at: self.published_at.map(|date| date.to_rfc3339()),
            thumbs_up: None,
            thumbs_down: None,
            indexer_languages: None,
            indexer_subtitles: None,
            indexer_grabs: None,
            password_hint: None,
            parsed_release_metadata: None,
            quality_profile_decision: None,
            extra,
            response_attributes: self.external_ids,
            guid: None,
            info_url: None,
            provenance: None,
            candidate_token: None,
            queue_scope: None,
            coverage_scope: None,
            auto_eligible: None,
            auto_decision_code: None,
            auto_decision_summary: None,
            release_listing_json: None,
        })
    }
}

impl AppUseCase {
    /// Evaluate an announcement against the existing catalog and automatic
    /// acquisition policy. No indexer configuration or search token is created.
    pub async fn submit_external_release(
        &self,
        actor: &User,
        input: ExternalReleaseInput,
        facets: &[MediaFacet],
    ) -> AppResult<ExternalReleaseOutcome> {
        let candidate = input.into_candidate()?;
        let libraries = self
            .authorized_library_ids(actor, None, scryer_domain::LibraryPermission::ManageTitles)
            .await?;
        let facets = facets.to_vec();
        let bank = TitleContextBank::new(
            crate::import_title_resolution::MonitoredTitleMatcher::new(
                self.services.catalog.titles.clone(),
            )
            .with_reference_names(self.services.library.reference_bundle.clone()),
            move |title: &Title| {
                libraries.contains(&title.library_id)
                    && (facets.is_empty() || facets.contains(&title.facet))
            },
        );
        let Some(matched) =
            match_release_to_title_context(&candidate.title, &candidate.response_attributes, &bank)
                .await?
        else {
            return Ok(ExternalReleaseOutcome::rejected(
                "No unambiguous authorized monitored title matches this release",
            ));
        };
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&matched.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::acquisition::MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND,
                    "matched title no longer exists",
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        self.evaluate_external_candidate(&title, candidate, Some(actor))
            .await
    }

    async fn external_submission_duplicate(
        &self,
        title: &Title,
        candidate: &IndexerSearchResult,
    ) -> AppResult<Option<ExternalReleaseOutcome>> {
        let source = candidate
            .canonical_download_source()
            .map(|(source, _)| source);
        let submissions = self
            .services
            .workflow
            .download_submissions
            .list_for_title(&title.id)
            .await?;
        for submission in submissions.into_iter().filter(|submission| {
            submission
                .source_hint
                .as_ref()
                .zip(source.as_ref())
                .is_some_and(|(left, right)| left == right)
                || submission
                    .info_hash
                    .as_deref()
                    .zip(candidate.info_hash())
                    .is_some_and(|(left, right)| left.eq_ignore_ascii_case(right))
        }) {
            let locator = crate::ClientJobLocator::from_submission(&submission);
            let tracked = self
                .services
                .workflow
                .download_submissions
                .get_tracked_state(&locator)
                .await?;
            if matches!(
                tracked.as_deref(),
                Some("failed" | "ignored" | "imported" | "imported_seeding")
            ) {
                continue;
            }
            // A historical source identity is not a permanent acquisition veto.
            // Only positive evidence of the existing job can short-circuit the
            // ordinary policy and canonical retry/recovery checks below.
            let present = self
                .services
                .integrations
                .download_client
                .observe_download(&locator, 0)
                .await;
            if !matches!(present, Ok(crate::DownloadClientObservation::Present(ref item))
                if item.state != DownloadQueueState::Failed)
            {
                continue;
            }
            return Ok(Some(ExternalReleaseOutcome {
                status: ExternalReleaseStatus::Duplicate,
                reasons: vec!["Release already submitted".into()],
                title_id: Some(title.id.clone()),
                download_id: Some(submission.download_id.to_string()),
                pending_id: None,
            }));
        }
        Ok(None)
    }

    async fn evaluate_external_candidate(
        &self,
        title: &Title,
        candidate: IndexerSearchResult,
        actor: Option<&User>,
    ) -> AppResult<ExternalReleaseOutcome> {
        if let Some(duplicate) = self
            .external_submission_duplicate(title, &candidate)
            .await?
        {
            return Ok(duplicate);
        }
        let report = self
            .evaluate_external_title_releases(title, std::slice::from_ref(&candidate), actor)
            .await;
        // Whatever the answer, a row may have been parked: the scheduler looks
        // for the next one that comes due.
        self.runtime
            .acquisition
            .parked_announcement_wake
            .notify_one();
        let outcome = report?
            .external_outcome
            .expect("external acquisition retains its outcome");
        if outcome.status == ExternalReleaseStatus::Rejected
            && let Some(duplicate) = self
                .external_submission_duplicate(title, &candidate)
                .await?
        {
            return Ok(duplicate);
        }
        Ok(outcome)
    }

    async fn evaluate_external_title_releases(
        &self,
        title: &Title,
        releases: &[IndexerSearchResult],
        actor: Option<&User>,
    ) -> AppResult<RssSyncReport> {
        let mut outcome = ExternalReleaseOutcome::rejected(
            "Release does not cover an eligible monitored acquisition target",
        );
        outcome.title_id = Some(title.id.clone());
        if !title.monitored {
            return Ok(RssSyncReport {
                external_outcome: Some(outcome),
                ..Default::default()
            });
        }
        let now = Utc::now();
        let availability_settings = self.movie_availability_policies().await?;
        let has_episodes = self
            .facet_registry
            .get(&title.facet)
            .is_some_and(|handler| handler.has_episodes());
        if !has_episodes
            && crate::acquisition::targets::movie_availability_decision_for_title(
                title,
                &availability_settings,
                &now,
            )
            .status
                != crate::types::MovieAvailabilityStatus::Available
        {
            return Ok(RssSyncReport {
                external_outcome: Some(outcome),
                ..Default::default()
            });
        }
        let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(self).await;
        let queue = self.title_queue_snapshot(&title.id, &snapshot).await;
        let profiles = self.delay_profiles().await?;
        let mut report = RssSyncReport {
            external_outcome: Some(outcome),
            external_actor: actor.cloned(),
            ..Default::default()
        };
        let mut pass = super::rss::RssPassState {
            movie_facet_disabled: self.disabled_facets().await?.contains(&MediaFacet::Movie),
            ..super::rss::RssPassState::default()
        };
        let mut context = super::RssTitleContext::new(&title.id);
        if has_episodes {
            self.process_rss_series_releases(
                title,
                releases,
                &mut context,
                &snapshot,
                queue.as_ref(),
                &profiles,
                &mut pass,
                &mut report,
                &now,
            )
            .await;
            self.process_rss_series_movie_releases(
                title,
                releases,
                &mut context,
                &snapshot,
                queue.as_ref(),
                &profiles,
                &mut pass,
                &mut report,
                &now,
            )
            .await;
        } else {
            self.process_rss_title_releases(
                title,
                releases,
                &mut context,
                &snapshot,
                queue.as_ref(),
                &profiles,
                &mut pass,
                &mut report,
                &now,
            )
            .await;
        }
        Ok(report)
    }

    /// The rows an external announcement parked, earliest delay first, each
    /// with the candidate it was announced as.
    async fn parked_announcements(&self) -> AppResult<Vec<(PendingRelease, IndexerSearchResult)>> {
        // Only rows no indexer observed can carry an announcement; they are
        // read in pages rather than with every active row.
        let mut parked = Vec::new();
        let mut after_id: Option<String> = None;
        loop {
            let page = self
                .services
                .workflow
                .pending_releases
                .list_waiting_indexerless_pending_releases(
                    after_id.as_deref(),
                    EXTERNAL_PENDING_PAGE_SIZE,
                )
                .await?;
            let full = page.len() >= EXTERNAL_PENDING_PAGE_SIZE;
            after_id = page.last().map(|row| row.id.clone());
            parked.extend(page.into_iter().filter_map(|row| {
                let candidate = pending_release_as_rss_result(&row);
                candidate
                    .extra
                    .contains_key("external_announcement")
                    .then_some((row, candidate))
            }));
            if !full || after_id.is_none() {
                break;
            }
        }
        // The order the full read gave: earliest delay first.
        parked.sort_by(|(left, _), (right, _)| left.delay_until.cmp(&right.delay_until));
        Ok(parked)
    }

    /// When the parked announcements next need looking at: when the earliest
    /// delay still running ends, and no later than the recheck bound. `None`
    /// with nothing parked, so an idle instance has no timer at all.
    pub(crate) async fn next_parked_announcement_check(
        &self,
        now: DateTime<Utc>,
    ) -> AppResult<Option<DateTime<Utc>>> {
        let parked = self.parked_announcements().await?;
        if parked.is_empty() {
            return Ok(None);
        }
        let recheck = now + PARKED_ANNOUNCEMENT_RECHECK;
        let next_delay = parked
            .iter()
            .filter_map(|(row, _)| DateTime::parse_from_rfc3339(&row.delay_until).ok())
            .map(|delay_until| delay_until.with_timezone(&Utc))
            .filter(|delay_until| *delay_until > now)
            .min();
        Ok(Some(next_delay.map_or(recheck, |delay| delay.min(recheck))))
    }

    pub(crate) async fn process_external_pending_releases(
        &self,
    ) -> AppResult<ParkedAnnouncementRun> {
        let mut grouped = HashMap::<String, Vec<(PendingRelease, IndexerSearchResult)>>::new();
        for (pending, candidate) in self.parked_announcements().await? {
            grouped
                .entry(pending.title_id.clone())
                .or_default()
                .push((pending, candidate));
        }
        let mut run = ParkedAnnouncementRun::default();
        // A facet turned off for the instance is frozen: its announcements
        // stay waiting until the facet is turned back on.
        let disabled_facets = self.disabled_facets().await?;
        for (title_id, pending) in grouped {
            let Some(title) = self.services.catalog.titles.get_by_id(&title_id).await? else {
                continue;
            };
            if disabled_facets.contains(&title.facet) {
                continue;
            }
            let mut candidates = Vec::new();
            for (pending, candidate) in pending {
                if self
                    .external_submission_duplicate(&title, &candidate)
                    .await?
                    .is_some()
                {
                    let settled = self
                        .services
                        .workflow
                        .pending_releases
                        .compare_and_set_pending_release_status(
                            &pending.id,
                            pending.status,
                            PendingReleaseStatus::Grabbed,
                            Some(&Utc::now().to_rfc3339()),
                        )
                        .await?;
                    run.settled += usize::from(settled);
                } else {
                    candidates.push(candidate);
                }
            }
            if !candidates.is_empty() {
                run.submitted += self
                    .evaluate_external_title_releases(&title, &candidates, None)
                    .await?
                    .releases_grabbed;
            }
        }
        Ok(run)
    }
}

#[cfg(test)]
mod pending_explanation_tests {
    use super::*;

    fn synthetic_candidate(title: &str) -> IndexerSearchResult {
        IndexerSearchResult {
            http: None,
            indexer_id: None,
            source: "synthetic-indexer".to_string(),
            title: title.to_string(),
            link: None,
            download_url: Some("https://synthetic.invalid/get/1".to_string()),
            source_kind: Some(DownloadSourceKind::NzbUrl),
            size_bytes: Some(1_000),
            published_at: None,
            thumbs_up: None,
            thumbs_down: None,
            indexer_languages: None,
            indexer_subtitles: None,
            indexer_grabs: None,
            password_hint: None,
            parsed_release_metadata: None,
            quality_profile_decision: None,
            extra: Default::default(),
            response_attributes: Default::default(),
            guid: Some("synthetic-guid".to_string()),
            info_url: None,
            provenance: None,
            candidate_token: None,
            queue_scope: None,
            coverage_scope: None,
            auto_eligible: Some(true),
            auto_decision_code: Some("synthetic_stale_code".to_string()),
            auto_decision_summary: None,
            release_listing_json: None,
        }
    }

    /// A parked release stores the decision row's explanation, and a parked
    /// external release adds its announcement as the last member.
    #[test]
    fn parked_text_is_the_decision_explanation_with_its_announcement() {
        let code = ReleaseAutoDecisionCode::PendingDelay;
        let mut candidate = synthetic_candidate("Synthetic.Show.S01E02.1080p.WEB-DL-SYNTH");
        let explanation = release_decision_explanation_for(&candidate, code);
        let plain = scryer_codec::json::to_string(&explanation).expect("explanation encodes");
        assert_eq!(
            pending_explanation_for(&candidate, &explanation).as_deref(),
            Some(plain.as_str())
        );
        candidate.extra.insert(
            "external_announcement".into(),
            serde_json::json!({
                "flags": ["freeleech", "internal"],
                "tvdb_id": "101",
                "tmdb_id": null,
                "imdb_id": "tt0000001",
            }),
        );
        let explanation = release_decision_explanation_for(&candidate, code);
        let expected = format!(
            "{},\"external_announcement\":{{\"flags\":[\"freeleech\",\"internal\"],\"tvdb_id\":\"101\",\"tmdb_id\":null,\"imdb_id\":\"tt0000001\"}}}}",
            plain.strip_suffix('}').expect("an object")
        );
        assert_eq!(
            pending_explanation_for(&candidate, &explanation).as_deref(),
            Some(expected.as_str())
        );
    }
}

#[cfg(test)]
mod announcement_read_tests {
    use super::*;

    fn read(raw: &str) -> Option<serde_json::Value> {
        scryer_codec::json::from_str::<
            scryer_codec::json::lenient::OptionalObject<AnnouncementOf<'_>>,
        >(raw)
        .ok()?
        .into_inner()?
        .external_announcement
    }

    #[test]
    fn a_stored_log_yields_its_announcement_as_given() {
        assert_eq!(
            read(r#"{"score":1.5,"external_announcement":{"flags":["internal"]},"rest":[1]}"#),
            Some(serde_json::json!({"flags": ["internal"]}))
        );
        assert_eq!(
            read(r#"{"external_announcement":null}"#),
            Some(serde_json::Value::Null)
        );
        assert_eq!(
            read(r#"{"external_announcement":1,"external_announcement":"last"}"#),
            Some(serde_json::json!("last"))
        );
        assert_eq!(read(r#"{"score":1}"#), None);
        assert_eq!(read(r#"[{"external_announcement":1}]"#), None);
        assert_eq!(read("not json"), None);
    }
}
