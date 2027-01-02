use crate::acquisition_search_queries::tvdb_id_from_external_ids;
use crate::{
    AcquisitionThresholds, AppError, AppResult, AppUseCase, QualityProfile, TitleMediaFile,
    app_usecase_discovery::QualityProfileLookup,
};
use scryer_domain::Title;

/// A season pack that failed within this window is not retried as a pack —
/// its episodes search individually instead.
pub(crate) const FAILED_GRAB_RESEARCH_COOLDOWN_MINUTES: i64 = 20;

pub(crate) fn extract_grabbed_release_title(raw: Option<&str>) -> Option<String> {
    raw.and_then(|json| scryer_codec::json::from_str::<serde_json::Value>(json).ok())
        .and_then(|value| {
            value
                .get("title")
                .and_then(|title| title.as_str())
                .map(str::to_string)
        })
}

/// The one retryability decision every acquisition path (pending processing,
/// RSS, both task-runner submissions, catalog queueing) makes about a failed
/// download submission: retry later without burning the release only for the
/// typed `DownloadSubmitUnavailable` / `DownloadSubmitFailoverExhausted`
/// failures, or a title temporarily locked by a location operation. Message text is never inspected — an old
/// "all prioritized download clients failed" repository string, a rendered
/// typed error wrapped in another error, or any near-match is a definitive
/// failure, not failover evidence.
pub(crate) fn is_download_submit_unavailable_error(err: &AppError) -> bool {
    err.is_retryable_download_submit_failure()
        || matches!(err, AppError::LocationOperationBusy(_))
        // A rate limit or a cancelled fetch says when to ask again, nothing about
        // the release. An indexer's own usage limit keeps its separate handling.
        || (matches!(err, AppError::TemporaryUnavailable { .. })
            && !err.is_indexer_monthly_limit_refusal())
}

#[derive(Clone, Debug)]
pub(crate) struct ResolvedUpgradeContext {
    pub(crate) profile: QualityProfile,
    pub(crate) thresholds: AcquisitionThresholds,
    pub(crate) cutoff_reached: bool,
}

pub(crate) fn upgrade_context_category<'a>(
    title: &'a Title,
    category_hint: Option<&'a str>,
) -> &'a str {
    category_hint
        .map(str::trim)
        .filter(|category| !category.is_empty())
        .unwrap_or_else(|| title.facet.as_str())
}

/// What "the quality already on disk" means for one submission scope.
///
/// A pack is the case that forced this to be a type rather than two `Option`s:
/// a `SubmissionScope::Collection` has neither an episode id nor a link id, so
/// passing those two alone matched the *title-scoped* files — of which a series
/// has none. The cutoff check then always said "not reached" and a season
/// entirely at cutoff could be re-fetched as a pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CutoffScope {
    Title,
    Episode(String),
    SeriesMovieLink(String),
    /// Every episode the scope covers — a multi-episode span or a season's
    /// monitored members.
    Episodes(Vec<String>),
}

/// The quality a scope has already reached, or `None` when it has not reached
/// one.
///
/// **Chosen by quality, not by the stored `acquisition_score`.** A persisted
/// score is only valid while the profile, persona, rule packs and algorithm that
/// wrote it are unchanged, so electing the cutoff-defining file with it let an
/// old-scale row (or a −10 000 one written before vetoes became verdicts) decide
/// whether a scope had reached cutoff. Quality is the thing the cutoff is about;
/// recency breaks ties.
///
/// For a **multi-member** scope the answer is the **weakest** member's quality,
/// and `None` if any member is empty: a season has reached cutoff only when all
/// of it has. Taking the best member would call a season satisfied on the
/// strength of one good episode.
///
/// Ordering is the profile's own tier order, [`quality_tier_index`], which is
/// also what the cutoff is measured in: a profile that ranks 720p above 1080p
/// finds a season holding both only as good as its 1080p member. A quality
/// the profile does not list ranks below every listed one.
///
/// [`quality_tier_index`]: crate::quality_profile::quality_tier_index
pub(crate) fn analyzed_cutoff_quality_for_scope<'a, F: CutoffFile>(
    existing_files: &'a [F],
    scope: &CutoffScope,
    criteria: &crate::QualityProfileCriteria,
) -> Option<&'a str> {
    let rank = |quality: &str| {
        crate::admission::tier_sort_key(crate::quality_profile::quality_tier_index(
            criteria,
            Some(quality),
        ))
    };
    match scope {
        CutoffScope::Episodes(episode_ids) => {
            if episode_ids.is_empty() {
                return None;
            }
            let mut weakest: Option<&'a str> = None;
            for episode_id in episode_ids {
                let member = best_cutoff_quality_for(existing_files, &rank, |file| {
                    file.episode_id == Some(episode_id.as_str())
                })?;
                // The rank is lower-is-better, so the weakest member is the one
                // with the highest rank.
                weakest = Some(match weakest {
                    Some(current) if rank(current) >= rank(member) => current,
                    _ => member,
                });
            }
            weakest
        }
        CutoffScope::Episode(episode_id) => {
            best_cutoff_quality_for(existing_files, &rank, |file| {
                file.episode_id == Some(episode_id.as_str())
            })
        }
        CutoffScope::SeriesMovieLink(link_id) => {
            best_cutoff_quality_for(existing_files, &rank, |file| {
                file.series_movie_link_ids
                    .iter()
                    .any(|candidate| candidate == link_id)
            })
        }
        CutoffScope::Title => best_cutoff_quality_for(existing_files, &rank, |file| {
            file.episode_id.is_none() && file.series_movie_link_ids.is_empty()
        }),
    }
}

/// The best quality among the primary files a predicate selects, by `rank`
/// (lower is better), the most recent file breaking a tie.
fn best_cutoff_quality_for<'a, F: CutoffFile>(
    existing_files: &'a [F],
    rank: &impl Fn(&str) -> usize,
    matches: impl Fn(&CutoffFileFacts<'a>) -> bool,
) -> Option<&'a str> {
    existing_files
        .iter()
        .map(CutoffFile::cutoff_facts)
        .filter(|file| file.primary)
        .filter(|file| matches(file))
        .filter_map(|file| {
            let quality =
                crate::types::stored_quality_label(file.quality_label, None).or_else(|| {
                    // A scanned resolution stands in for a missing label only
                    // when the profile ranks it; an unranked one (`1080i`, `576p`
                    // on most profiles) leaves the file with no quality, as before.
                    crate::types::stored_quality_label(None, file.resolution).filter(|resolution| {
                        rank(resolution) != crate::admission::tier_sort_key(None)
                    })
                })?;
            Some((file, quality))
        })
        .min_by(|(left_file, left), (right_file, right)| {
            rank(left)
                .cmp(&rank(right))
                .then_with(|| right_file.created_at.cmp(left_file.created_at))
        })
        .map(|(_, quality)| quality)
}

pub(crate) struct CutoffFileFacts<'a> {
    episode_id: Option<&'a str>,
    series_movie_link_ids: &'a [String],
    quality_label: Option<&'a str>,
    resolution: Option<&'a str>,
    created_at: &'a str,
    primary: bool,
    profile_slot: &'a scryer_domain::ProfileSlot,
}

/// The cutoff gate reads the same facts from full records and compact rows.
pub(crate) trait CutoffFile {
    fn cutoff_facts(&self) -> CutoffFileFacts<'_>;
}

impl<T: CutoffFile> CutoffFile for &T {
    fn cutoff_facts(&self) -> CutoffFileFacts<'_> {
        (*self).cutoff_facts()
    }
}

impl CutoffFile for TitleMediaFile {
    fn cutoff_facts(&self) -> CutoffFileFacts<'_> {
        // A file produced from another meets or misses its cutoff by its source.
        let (quality_label, resolution) = match self.source.as_deref() {
            Some(source) => (&source.quality_label, &source.resolution),
            None => (&self.quality_label, &self.resolution),
        };
        CutoffFileFacts {
            episode_id: self.episode_id.as_deref(),
            series_movie_link_ids: &self.series_movie_link_ids,
            quality_label: quality_label.as_deref(),
            resolution: resolution.as_deref(),
            created_at: &self.created_at,
            primary: self.role.is_primary(),
            profile_slot: &self.profile_slot,
        }
    }
}

impl CutoffFile for crate::MediaFileCutoffSummary {
    fn cutoff_facts(&self) -> CutoffFileFacts<'_> {
        CutoffFileFacts {
            episode_id: self.episode_id.as_deref(),
            series_movie_link_ids: &self.series_movie_link_ids,
            quality_label: self.quality_label.as_deref(),
            resolution: self.resolution.as_deref(),
            created_at: &self.created_at,
            primary: true,
            profile_slot: &self.profile_slot,
        }
    }
}

impl AppUseCase {
    /// The [`CutoffScope`] a submission scope stands for.
    ///
    /// Resolves a season's member episodes, which is the one case that needs a
    /// catalog read; every other scope is a field rename.
    pub(crate) async fn cutoff_scope_for(&self, scope: &crate::SubmissionScope) -> CutoffScope {
        use crate::SubmissionScope;
        match scope {
            SubmissionScope::Episode { episode_id } => CutoffScope::Episode(episode_id.clone()),
            SubmissionScope::EpisodeSet { episode_ids } => {
                CutoffScope::Episodes(episode_ids.clone())
            }
            SubmissionScope::SeriesMovie {
                series_movie_link_id,
            } => CutoffScope::SeriesMovieLink(series_movie_link_id.clone()),
            SubmissionScope::Collection { collection_id } => CutoffScope::Episodes(
                self.services
                    .catalog
                    .shows
                    .list_episodes_for_collection(collection_id)
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|episode| episode.monitored)
                    .map(|episode| episode.id)
                    .collect(),
            ),
            SubmissionScope::Title | SubmissionScope::Orphan => CutoffScope::Title,
        }
    }

    /// The quality profile that governs a title, and nothing else.
    ///
    /// [`Self::resolve_upgrade_context_for_title_with_category_and_quality`] also
    /// resolves the persona thresholds and the cutoff verdict, which a read-only
    /// caller — re-deriving an incumbent's bar for display — does not need and
    /// should not pay for.
    pub(crate) async fn resolve_quality_profile_for_title(
        &self,
        title: &Title,
    ) -> AppResult<QualityProfile> {
        self.resolve_quality_profile_for_title_with_category(title, None)
            .await
    }

    /// The profile half of
    /// [`Self::resolve_upgrade_context_for_title_with_category_and_quality`]:
    /// the same lookup (title tag, category override, library, global) under
    /// the same category, without the persona and acquisition thresholds.
    ///
    /// The full upgrade context resolves its profile through this helper, so a
    /// caller that needs only the profile — the convergence fingerprint — can
    /// never resolve a different one than the grab path would.
    pub(crate) async fn resolve_quality_profile_for_title_with_category(
        &self,
        title: &Title,
        category_hint: Option<&str>,
    ) -> AppResult<QualityProfile> {
        self.resolve_quality_profile(QualityProfileLookup {
            title_quality_profile_id: title.options.quality_profile_id.as_deref(),
            library_id: Some(title.library_id.as_str()),
            imdb_id: title.imdb_id.as_deref(),
            tvdb_id: tvdb_id_from_external_ids(&title.external_ids).as_deref(),
            category_hint: Some(upgrade_context_category(title, category_hint)),
        })
        .await
    }

    /// The quality profile of one of the title's keys: main resolves as
    /// [`Self::resolve_quality_profile_for_title_with_category`] always has,
    /// an added key to the profile the title's library or its own choice
    /// fills it with. A key the title no longer has is refused, so nothing is
    /// judged against a profile it does not keep files under.
    pub(crate) async fn resolve_quality_profile_for_title_in_slot(
        &self,
        title: &Title,
        category_hint: Option<&str>,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<QualityProfile> {
        self.resolve_quality_profile_for_title_in_slot_with_reads(
            title,
            category_hint,
            profile_slot,
            None,
        )
        .await
    }

    /// The quality profile a kept file is scored under: the one of the key it
    /// is kept for, as [`Self::resolve_quality_profile_for_title_in_slot`]
    /// resolves it. A file kept after its title switched that added quality
    /// profile off stays scorable: like a library scan's role election, it
    /// is judged under the built-in default instead of being refused.
    pub(crate) async fn resolve_quality_profile_for_kept_file(
        &self,
        title: &Title,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<QualityProfile> {
        if profile_slot.is_main() {
            return self.resolve_quality_profile_for_title(title).await;
        }
        let category = crate::post_download_gate::facet_to_category_hint(&title.facet);
        match self
            .resolve_quality_profile_for_title_in_slot(title, Some(category), profile_slot)
            .await
        {
            Err(error)
                if error.validation_reason()
                    == Some(
                        crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey.code(),
                    ) =>
            {
                Ok(crate::builtin_default_quality_profile())
            }
            result => result,
        }
    }

    /// [`Self::resolve_quality_profile_for_title_in_slot`] reading the title's
    /// quality profiles through `reads` when it covers the title, so a walk or
    /// an RSS visit reads them once per title.
    pub(crate) async fn resolve_quality_profile_for_title_in_slot_with_reads(
        &self,
        title: &Title,
        category_hint: Option<&str>,
        profile_slot: &scryer_domain::ProfileSlot,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> AppResult<QualityProfile> {
        if profile_slot.is_main() {
            return self
                .resolve_quality_profile_for_title_with_category(title, category_hint)
                .await;
        }
        let slots = match reads.filter(|reads| reads.covers(&title.id)) {
            Some(reads) => reads.effective_profile_slots(self).await?,
            None => std::sync::Arc::new(
                self.services
                    .library
                    .quality_profile_slots
                    .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
                    .await?
                    .remove(&title.id)
                    .unwrap_or_default(),
            ),
        };
        self.added_quality_profile_from_slots(&slots, profile_slot)
            .await
    }

    /// The quality profile that fills `profile_slot` among a title's
    /// effective quality profiles. A key the title no longer has is refused,
    /// so nothing is judged against a profile it does not keep files under.
    pub(crate) async fn added_quality_profile_from_slots(
        &self,
        slots: &[scryer_domain::EffectiveProfileSlot],
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<QualityProfile> {
        let profile_id = added_quality_profile_id(slots, profile_slot)?;
        self.quality_profile_by_catalog_id(&profile_id).await
    }

    /// Refuse an added key the title does not have (any more), so an
    /// operator grab is never filed under a profile the title dropped. The
    /// main key always exists and costs no read.
    pub(crate) async fn ensure_title_profile_slot_exists(
        &self,
        title: &Title,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> AppResult<()> {
        if profile_slot.is_main() {
            return Ok(());
        }
        let mut by_title = self
            .services
            .library
            .quality_profile_slots
            .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
            .await?;
        let slots = by_title.remove(&title.id).unwrap_or_default();
        let known = slots.iter().any(|slot| {
            matches!(
                slot,
                scryer_domain::EffectiveProfileSlot::Added { profile_slot: key, .. }
                    if key == profile_slot
            )
        });
        if known {
            Ok(())
        } else {
            Err(crate::AppError::validation_refused(
                crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey,
                "This title no longer has that added quality profile.",
            ))
        }
    }

    /// One quality profile of the catalog by id, refused with the same code
    /// as a configured profile that went missing.
    pub(crate) async fn quality_profile_by_catalog_id(
        &self,
        profile_id: &str,
    ) -> AppResult<QualityProfile> {
        let catalog = self.load_quality_profiles().await?;
        quality_profile_in_catalog(&catalog, profile_id)
    }

    /// [`Self::resolve_upgrade_context_for_scope`] under one of the title's
    /// keys. `existing_files` are the title's files under every key; only
    /// those under `profile_slot` decide the cutoff.
    pub(crate) async fn resolve_upgrade_context_for_scope_in_slot<F: CutoffFile>(
        &self,
        title: &Title,
        category_hint: Option<&str>,
        existing_files: &[F],
        scope: &CutoffScope,
        profile_slot: &scryer_domain::ProfileSlot,
        reads: Option<&crate::acquisition::title_reads::TitleCatalogReads>,
    ) -> AppResult<ResolvedUpgradeContext> {
        let profile = self
            .resolve_quality_profile_for_title_in_slot_with_reads(
                title,
                category_hint,
                profile_slot,
                reads,
            )
            .await?;
        // A file under another quality profile never decides this one's cutoff.
        let own = existing_files
            .iter()
            .filter(|file| file.cutoff_facts().profile_slot == profile_slot)
            .collect::<Vec<_>>();
        let analyzed_quality = analyzed_cutoff_quality_for_scope(&own, scope, &profile.criteria);
        Ok(upgrade_context_for_profile(profile, analyzed_quality))
    }

    /// [`Self::resolve_upgrade_context_for_title_with_category_and_quality`]
    /// under one of the title's keys, with no analyzed quality.
    pub(crate) async fn resolve_upgrade_context_for_title_in_slot(
        &self,
        title: &Title,
        category_hint: Option<&str>,
        profile_slot: &scryer_domain::ProfileSlot,
        reads: &crate::acquisition::title_reads::TitleCatalogReads,
    ) -> AppResult<ResolvedUpgradeContext> {
        if profile_slot.is_main() {
            return self
                .resolve_upgrade_context_for_title_with_category_and_quality(
                    title,
                    category_hint,
                    None,
                )
                .await;
        }
        let profile = self
            .resolve_quality_profile_for_title_in_slot_with_reads(
                title,
                category_hint,
                profile_slot,
                Some(reads),
            )
            .await?;
        Ok(upgrade_context_for_profile(profile, None))
    }

    pub(crate) async fn resolve_upgrade_context_for_title_with_category_and_quality(
        &self,
        title: &Title,
        category_hint: Option<&str>,
        analyzed_quality: Option<&str>,
    ) -> AppResult<ResolvedUpgradeContext> {
        // Resolution failures propagate: scoring against a substitute profile
        // silently makes the wrong upgrade decision, which is exactly the
        // failure mode the strict resolver exists to prevent.
        let profile = self
            .resolve_quality_profile_for_title_with_category(title, category_hint)
            .await?;
        Ok(upgrade_context_for_profile(profile, analyzed_quality))
    }
}

fn upgrade_context_for_profile(
    profile: QualityProfile,
    analyzed_quality: Option<&str>,
) -> ResolvedUpgradeContext {
    // **The cutoff is a fact about files.** It used to fall back to parsing
    // the anchor state row's `grabbed_release` when no file supplied a
    // quality, which is wrong twice over: a grab that has not landed says
    // nothing about what the scope holds, and for a multi-member scope
    // `analyzed_cutoff_quality_for_scope` returns `None` the moment *one*
    // member is empty — so a season with eleven 1080p episodes and a missing
    // twelfth read the first episode's grabbed release, reported "cutoff
    // reached", and the pack that would have filled E12 was never evaluated.
    //
    // "A release for this scope is already in flight" is a real question, and
    // it now has a real answer: D18's queued pseudo-incumbents, which compare
    // the in-flight release on the full tier → revision → score ladder
    // instead of asking whether it happened to clear the cutoff.
    //
    // A profile without a quality-tier step has no quality half: its cutoff
    // is `cutoff_score` alone, and without one the first file satisfies the
    // scope.
    let cutoff_reached = profile.criteria.quality_cutoff_met(analyzed_quality);

    // The same-tier delta belongs to the profile that judges the title.
    let thresholds = AcquisitionThresholds::for_profile(&profile.criteria);

    ResolvedUpgradeContext {
        profile,
        thresholds,
        cutoff_reached,
    }
}

/// The id of the quality profile that fills `profile_slot` among a title's
/// effective quality profiles. A key the title no longer has is refused.
fn added_quality_profile_id(
    slots: &[scryer_domain::EffectiveProfileSlot],
    profile_slot: &scryer_domain::ProfileSlot,
) -> AppResult<String> {
    slots
        .iter()
        .find_map(|slot| match slot {
            scryer_domain::EffectiveProfileSlot::Added {
                profile_slot: key,
                quality_profile_id,
                ..
            } if key == profile_slot => Some(quality_profile_id.clone()),
            _ => None,
        })
        .ok_or_else(|| {
            crate::AppError::validation_refused(
                crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey,
                "This title no longer has that added quality profile.",
            )
        })
}

/// One quality profile of a catalog already read, refused with the same code
/// as a configured profile that went missing.
fn quality_profile_in_catalog(
    catalog: &[QualityProfile],
    profile_id: &str,
) -> AppResult<QualityProfile> {
    crate::settings::runtime::quality_profile_by_id(catalog, profile_id)?
        .cloned()
        .ok_or_else(|| {
            crate::AppError::validation_refused(
                crate::CatalogReason::ConfiguredQualityProfileMissingCatalog,
                format!(
                    "quality profile '{profile_id}' of an added quality profile is missing from the catalog"
                ),
            )
        })
}

/// [`AppUseCase::added_quality_profile_from_slots`] against a catalog the
/// caller already read, for a pass that resolves many titles' added quality
/// profiles at once.
pub(crate) fn added_quality_profile_in_catalog(
    slots: &[scryer_domain::EffectiveProfileSlot],
    profile_slot: &scryer_domain::ProfileSlot,
    catalog: &[QualityProfile],
) -> AppResult<QualityProfile> {
    quality_profile_in_catalog(catalog, &added_quality_profile_id(slots, profile_slot)?)
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;
    use chrono::Utc;
    use scryer_domain::{MediaFacet, Title};

    fn make_title(facet: MediaFacet) -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-1".to_string(),
            name: "Example".to_string(),
            library_id: scryer_domain::default_library_id_for_facet(&facet),
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
            facet,
            monitored: true,
            tags: vec![],
            canonical_tags: vec![],
            external_ids: vec![],
            created_by: None,
            created_at: Utc::now(),
            year: None,
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: String::new(),
            slug: None,
            imdb_id: None,
            runtime_minutes: None,
            popularity: None,
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: vec![],
            tagged_aliases: vec![],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    #[test]
    fn a_file_with_a_source_meets_its_cutoff_by_the_source() {
        use crate::{MediaFileSourceFacts, MediaFileSourceKind, TitleMediaFile};

        let plain = TitleMediaFile {
            id: "file-1".into(),
            quality_label: Some("720p".into()),
            resolution: Some("720p".into()),
            ..TitleMediaFile::default()
        };
        let facts = plain.cutoff_facts();
        assert_eq!(
            (facts.quality_label, facts.resolution),
            (Some("720p"), Some("720p"))
        );

        let original = TitleMediaFile {
            quality_label: Some("2160p".into()),
            resolution: Some("2160p".into()),
            ..TitleMediaFile::default()
        };
        let encode = TitleMediaFile {
            source: Some(Box::new(MediaFileSourceFacts::of(
                &original,
                MediaFileSourceKind::Transcode,
            ))),
            ..plain
        };
        let facts = encode.cutoff_facts();
        assert_eq!(
            (facts.quality_label, facts.resolution),
            (Some("2160p"), Some("2160p"))
        );
        // The compact row the store reads judges it the same way.
        let summary = crate::MediaFileCutoffSummary::from(&encode);
        let row = summary.cutoff_facts();
        assert_eq!(
            (row.quality_label, row.resolution),
            (Some("2160p"), Some("2160p"))
        );
    }

    #[test]
    fn upgrade_context_category_prefers_explicit_hint() {
        let title = make_title(MediaFacet::Movie);
        assert_eq!(upgrade_context_category(&title, Some("anime")), "anime");
    }

    #[test]
    fn upgrade_context_category_falls_back_to_facet_for_blank_hint() {
        let title = make_title(MediaFacet::Series);
        assert_eq!(upgrade_context_category(&title, Some("  ")), "series");
    }
}
