#[derive(Clone, Debug)]
enum PlannedEpisodeMemberDisposition {
    Import {
        episodes: Vec<scryer_domain::Episode>,
    },
    Ignore {
        episodes: Vec<scryer_domain::Episode>,
        reason_code: crate::post_download_gate::EpisodeResolutionReason,
        message: String,
    },
    Hold {
        episodes: Vec<scryer_domain::Episode>,
        reason_code: crate::post_download_gate::EpisodeResolutionReason,
        message: String,
    },
}

#[derive(Default)]
struct EpisodePackImportPlan {
    members: HashMap<PathBuf, PlannedEpisodeMemberDisposition>,
}

impl EpisodePackImportPlan {
    fn disposition_for(&self, source_path: &Path) -> Option<&PlannedEpisodeMemberDisposition> {
        self.members.get(source_path)
    }
}

/// How many regular episodes the catalog lists in each regular season,
/// counted from the episodes pack planning reads once per download. Specials
/// (season 0) are never counted.
#[derive(Default)]
struct RegularSeasonEpisodeCounts {
    by_season: HashMap<u32, usize>,
}

impl RegularSeasonEpisodeCounts {
    fn from_catalog(catalog_episodes: &[scryer_domain::Episode]) -> Self {
        let mut by_season = HashMap::new();
        for episode in catalog_episodes {
            if !episode.episode_type.takes_regular_place() {
                continue;
            }
            if let Some(season) = catalog_episode_season(episode).filter(|season| *season > 0) {
                *by_season.entry(season).or_insert(0) += 1;
            }
        }
        Self { by_season }
    }

    /// Whether the file is a pack member named as exactly one episode of a
    /// regular season that lists more episodes than the pack holds videos.
    /// Unknown counts or a special answer `false`: the wide runtime band
    /// stays in force without the evidence.
    fn short_pack_single_episode(
        &self,
        pack_member: bool,
        target_episodes: &[scryer_domain::Episode],
        pack_video_count: usize,
    ) -> bool {
        let [episode] = target_episodes else {
            return false;
        };
        pack_member
            && catalog_episode_season(episode)
                .filter(|season| *season > 0)
                .and_then(|season| self.by_season.get(&season))
                .is_some_and(|season_episodes| pack_video_count < *season_episodes)
    }
}

struct VerifiedEpisodePack {
    declared_seasons: Option<HashSet<u32>>,
    /// Exact release membership, proven from episode bounds, a single season
    /// acquired for an initiating episode, or a translated community cour.
    /// This is distinct from the wanted scope that initiated acquisition.
    exact_episode_ids: Option<HashSet<String>>,
    is_extras_release: bool,
    /// Stored same-title, single-season evidence corroborated by the grab.
    allows_leading_numbers: bool,
}

enum EpisodePackVerification {
    NotPack,
    Verified(VerifiedEpisodePack),
    Unresolved,
}

fn declares_episode_pack(episode: &crate::ParsedEpisodeMetadata) -> bool {
    episode.full_season
        || episode.is_series_pack
        || episode.is_multi_season
        || episode.release_type == crate::ParsedEpisodeReleaseType::SeasonPack
        || episode.episode_numbers.len() > 1
        || episode.absolute_episode_numbers.len() > 1
}

impl VerifiedEpisodePack {
    /// Whether the pack vouches for this catalog episode: a standard episode
    /// whose season the release name declares (a pack that declares no
    /// seasons — "Complete Series" — vouches for every standard episode).
    /// This is the one rule for which pack members import automatically and
    /// which Manual Import suggestions a multi-season pack keeps alive beyond
    /// the season or set the grab was scoped to.
    fn vouches_for(&self, episode: &scryer_domain::Episode) -> bool {
        episode.episode_type == scryer_domain::EpisodeType::Standard
            && self.exact_episode_ids.as_ref().map_or_else(
                || {
                    self.declared_seasons.as_ref().is_none_or(|declared| {
                        catalog_episode_season(episode)
                            .is_some_and(|season| declared.contains(&season))
                    })
                },
                |episode_ids| episode_ids.contains(&episode.id),
            )
    }
}

#[cfg_attr(test, derive(Debug))]
enum PlannedMemberDraft {
    Resolved(Vec<scryer_domain::Episode>),
    AmbiguousNumbering {
        season: u32,
        season_local: Option<Vec<scryer_domain::Episode>>,
        absolute: Option<Vec<scryer_domain::Episode>>,
    },
    Ignore {
        reason_code: crate::post_download_gate::EpisodeResolutionReason,
        message: String,
    },
    Hold {
        episodes: Vec<scryer_domain::Episode>,
        reason_code: crate::post_download_gate::EpisodeResolutionReason,
        message: String,
    },
}

fn verified_episode_pack(
    release_evidence: &ReleaseEvidence,
    title: &scryer_domain::Title,
    catalog_episodes: &[scryer_domain::Episode],
    anime_numbering_bridge: Option<&scryer_domain::AnimeNumberingBridge>,
    acquired_episode_ids: Option<&HashSet<String>>,
    reference_date: Option<chrono::NaiveDate>,
) -> EpisodePackVerification {
    let ReleaseEvidence::ScryerSubmission {
        title_id,
        source_title,
        scope,
        ..
    } = release_evidence
    else {
        return EpisodePackVerification::NotPack;
    };
    if title_id != &title.id {
        return EpisodePackVerification::Unresolved;
    }
    let initiating_episode_scope = matches!(scope, SubmissionScope::Episode { .. })
        || matches!(scope, SubmissionScope::EpisodeSet { episode_ids } if episode_ids.len() == 1);
    let pack_scope = match scope {
        SubmissionScope::Collection { .. } => true,
        SubmissionScope::Episode { .. } => true,
        SubmissionScope::EpisodeSet { episode_ids } => !episode_ids.is_empty(),
        _ => false,
    };
    if !pack_scope {
        return EpisodePackVerification::NotPack;
    }

    let Some(release_title) = release_evidence.release_title(None) else {
        return EpisodePackVerification::NotPack;
    };
    let mut parsed =
        normalize_release_title_signal(parse_import_release_for_title(&release_title, title));
    if parsed
        .parse_hints
        .iter()
        .any(|hint| hint == "identity:unresolved_pack_scope")
    {
        return EpisodePackVerification::Unresolved;
    }
    let Some(episode) = parsed.episode.as_ref() else {
        return EpisodePackVerification::NotPack;
    };
    let has_episode_bounds =
        episode.episode_numbers.len() > 1 || episode.absolute_episode_numbers.len() > 1;
    if !declares_episode_pack(episode) {
        return EpisodePackVerification::NotPack;
    }
    if initiating_episode_scope
        && (source_title
            .as_deref()
            .is_none_or(|name| name.trim().is_empty())
            || !parsed_title_matches_catalog_title(&parsed, title)
            || episode.is_multi_season
            || episode.is_series_pack
            || (episode.is_partial_season && !has_episode_bounds)
            || episode
                .season_numbers
                .iter()
                .any(|season| Some(*season) != episode.season)
            || episode.season.is_none())
    {
        return EpisodePackVerification::Unresolved;
    }

    let numbering = crate::anime_numbering::translate_release_numbering(
        anime_numbering_bridge,
        title,
        catalog_episodes,
        &mut parsed,
        reference_date,
    );
    let require_scope_agreement = initiating_episode_scope
        || matches!(
            &numbering,
            crate::anime_numbering::NumberingResolution::Unchanged
        );
    let exact_episode_ids = match numbering {
        crate::anime_numbering::NumberingResolution::Resolved(candidate) => {
            let mut episode_ids: HashSet<_> = candidate.episode_ids.into_iter().collect();
            if !initiating_episode_scope {
                episode_ids.retain(|episode_id| match scope {
                    SubmissionScope::EpisodeSet { episode_ids } => episode_ids.contains(episode_id),
                    SubmissionScope::Collection { collection_id } => {
                        catalog_episodes.iter().any(|episode| {
                            episode.id == *episode_id
                                && episode.collection_id.as_deref() == Some(collection_id.as_str())
                        })
                    }
                    _ => false,
                });
                if let Some(acquired) = acquired_episode_ids {
                    episode_ids.retain(|episode_id| acquired.contains(episode_id));
                }
            }
            if episode_ids.is_empty() {
                return EpisodePackVerification::Unresolved;
            }
            Some(episode_ids)
        }
        crate::anime_numbering::NumberingResolution::Ambiguous(_)
        | crate::anime_numbering::NumberingResolution::UnresolvedPack => {
            return EpisodePackVerification::Unresolved;
        }
        crate::anime_numbering::NumberingResolution::Unchanged if has_episode_bounds => {
            let Some(identity) = parsed.episode.as_ref() else {
                return EpisodePackVerification::Unresolved;
            };
            let Some(season) = identity.season else {
                return EpisodePackVerification::Unresolved;
            };
            if identity.is_multi_season
                || identity.is_series_pack
                || identity
                    .season_numbers
                    .iter()
                    .any(|number| *number != season)
                || !identity.absolute_episode_numbers.is_empty()
                || !parsed_title_matches_catalog_title(&parsed, title)
            {
                return EpisodePackVerification::Unresolved;
            }
            let Some(episodes) = catalog_episodes_for_season_numbers(
                catalog_episodes,
                season,
                &identity.episode_numbers,
            ) else {
                return EpisodePackVerification::Unresolved;
            };
            Some(episode_id_set(&episodes))
        }
        crate::anime_numbering::NumberingResolution::Unchanged if initiating_episode_scope => {
            let Some(season) = parsed.episode.as_ref().and_then(|episode| episode.season) else {
                return EpisodePackVerification::Unresolved;
            };
            let episodes: Vec<_> = catalog_episodes
                .iter()
                .filter(|episode| catalog_episode_season(episode) == Some(season))
                .filter(|episode| episode.episode_type.takes_regular_place())
                .cloned()
                .collect();
            let numbers: Option<HashSet<_>> = episodes.iter().map(catalog_episode_number).collect();
            if episodes.is_empty() || numbers.is_none_or(|numbers| numbers.len() != episodes.len())
            {
                return EpisodePackVerification::Unresolved;
            }
            Some(episode_id_set(&episodes))
        }
        crate::anime_numbering::NumberingResolution::Unchanged => None,
    };

    let Some(episode) = parsed.episode.as_ref() else {
        return EpisodePackVerification::Unresolved;
    };
    if let Some(ids) = exact_episode_ids
        .as_ref()
        .filter(|_| require_scope_agreement)
    {
        let scope_agrees = match scope {
            SubmissionScope::Episode { episode_id } => ids.contains(episode_id),
            SubmissionScope::EpisodeSet { episode_ids } => {
                episode_ids.iter().all(|id| ids.contains(id))
            }
            SubmissionScope::Collection { collection_id } => ids.iter().any(|id| {
                catalog_episodes.iter().any(|episode| {
                    episode.id == *id
                        && episode.collection_id.as_deref() == Some(collection_id.as_str())
                })
            }),
            _ => false,
        };
        if !scope_agrees {
            return EpisodePackVerification::Unresolved;
        }
    }

    let declared_seasons: Option<HashSet<u32>> = if !episode.season_numbers.is_empty() {
        Some(episode.season_numbers.iter().copied().collect())
    } else {
        episode.season.map(|season| HashSet::from([season]))
    };

    let allows_leading_numbers = source_title
        .as_deref()
        .is_some_and(|name| !name.trim().is_empty())
        && parsed_title_matches_catalog_title(&parsed, title)
        && declared_seasons.as_ref().is_some_and(|seasons| {
            seasons.len() == 1
                && catalog_episodes.iter().any(|episode| {
                    catalog_episode_season(episode).is_some_and(|season| seasons.contains(&season))
                        && match scope {
                            SubmissionScope::Collection { collection_id } => {
                                episode.collection_id.as_deref() == Some(collection_id.as_str())
                            }
                            SubmissionScope::Episode { episode_id } => &episode.id == episode_id,
                            SubmissionScope::EpisodeSet { episode_ids } => {
                                episode_ids.contains(&episode.id)
                            }
                            _ => false,
                        }
                })
        });
    EpisodePackVerification::Verified(VerifiedEpisodePack {
        declared_seasons,
        exact_episode_ids,
        is_extras_release: episode.is_season_extra,
        allows_leading_numbers,
    })
}

/// Completion verification prefers monitored members of a proven exact pack.
pub(crate) async fn expected_episode_ids_from_verified_pack(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    release_evidence: &ReleaseEvidence,
) -> AppResult<Option<HashSet<String>>> {
    if !matches!(
        release_evidence.scope(),
        Some(
            SubmissionScope::Episode { .. }
                | SubmissionScope::EpisodeSet { .. }
                | SubmissionScope::Collection { .. }
        )
    ) || release_evidence
        .release_title(None)
        .and_then(|name| parse_import_release_for_title(&name, title).episode)
        .is_none_or(|episode| !declares_episode_pack(&episode))
    {
        return Ok(None);
    }
    let catalog = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await?;
    let bridge = app
        .services
        .catalog
        .shows
        .get_anime_numbering_bridge(&title.id)
        .await?;
    let EpisodePackVerification::Verified(pack) = verified_episode_pack(
        release_evidence,
        title,
        &catalog,
        bridge.as_ref(),
        None,
        None,
    ) else {
        return Ok(None);
    };
    if pack.is_extras_release || pack.exact_episode_ids.is_none() {
        return Ok(None);
    }
    let episodes: Vec<_> = catalog
        .iter()
        .filter(|episode| pack.vouches_for(episode))
        .collect();
    let monitored: HashSet<_> = episodes
        .iter()
        .filter(|episode| episode.monitored)
        .map(|episode| episode.id.clone())
        .collect();
    Ok(Some(if monitored.is_empty() {
        episodes.iter().map(|episode| episode.id.clone()).collect()
    } else {
        monitored
    }))
}

async fn build_episode_pack_import_plan(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    release_evidence: &ReleaseEvidence,
    source_root: &Path,
    video_files: &[ImportVideoFile],
    expected_episode_ids: Option<&HashSet<String>>,
    reference_date: Option<chrono::NaiveDate>,
) -> AppResult<(Option<EpisodePackImportPlan>, RegularSeasonEpisodeCounts)> {
    let catalog_episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await?;
    let season_counts = RegularSeasonEpisodeCounts::from_catalog(&catalog_episodes);
    // Members of a pack are frequently named in a numbering the catalog does
    // not follow — the community's per-cour numbering for anime, a TVDB
    // alternate order for an ordinary series. Loaded once for the whole pack;
    // `None` for every title the catalog stores no bridge for, which leaves
    // pack planning byte-for-byte as it was.
    let anime_numbering_bridge = app
        .services
        .catalog
        .shows
        .get_anime_numbering_bridge(&title.id)
        .await?;
    let pack = match verified_episode_pack(
        release_evidence,
        title,
        &catalog_episodes,
        anime_numbering_bridge.as_ref(),
        expected_episode_ids,
        reference_date,
    ) {
        EpisodePackVerification::NotPack => return Ok((None, season_counts)),
        EpisodePackVerification::Verified(pack) => pack,
        EpisodePackVerification::Unresolved => {
            let mut plan = EpisodePackImportPlan::default();
            for video_file in video_files {
                plan.members.insert(
                    video_file.physical.clone(),
                    PlannedEpisodeMemberDisposition::Hold {
                        episodes: Vec::new(),
                        reason_code: crate::post_download_gate::EpisodeResolutionReason::UnresolvedPackScope,
                        message: "Automatic import could not prove this pack's exact catalog scope. Open Manual Import and assign the intended episodes."
                            .to_string(),
                    },
                );
            }
            return Ok((Some(plan), season_counts));
        }
    };
    let expected_episode_ids = pack.exact_episode_ids.as_ref().or(expected_episode_ids);
    let mut drafts = Vec::with_capacity(video_files.len());
    for video_file in video_files {
        // Planning reads the recovered name when srrdb supplied one; the plan
        // is still keyed by the physical path below.
        let source_path = video_file.parse_path();
        let source_path = source_path.as_ref();
        let draft = if pack.is_extras_release {
            PlannedMemberDraft::Hold {
                episodes: Vec::new(),
                reason_code: crate::post_download_gate::EpisodeResolutionReason::SeasonExtrasRelease,
                message: "Automatic import will not treat a season-range extras release as normal episodes. Open Manual Import and assign any wanted content."
                    .to_string(),
            }
        } else {
            plan_episode_pack_member(
                title,
                source_root,
                source_path,
                &catalog_episodes,
                anime_numbering_bridge.as_ref(),
                reference_date,
                Some(&pack),
            )
        };
        let draft = if matches!(
            &draft,
            PlannedMemberDraft::Hold {
                reason_code: crate::post_download_gate::EpisodeResolutionReason::EpisodeNotFoundForTitle,
                ..
            }
        ) {
            match reconcile_unresolved_pack_member_from_expected_scope(
                title,
                &pack,
                source_path,
                &catalog_episodes,
                expected_episode_ids,
            ) {
                ScopedPackMemberReconciliation::Resolved(episode_id) => catalog_episodes
                    .iter()
                    .find(|episode| episode.id == episode_id)
                    .cloned()
                    .map(|episode| PlannedMemberDraft::Resolved(vec![episode]))
                    .unwrap_or(draft),
                ScopedPackMemberReconciliation::Ambiguous => PlannedMemberDraft::Hold {
                    episodes: Vec::new(),
                    reason_code: crate::post_download_gate::EpisodeResolutionReason::AmbiguousPackAlternateNumbering,
                    message: "Automatic import found multiple scoped catalog episodes with this member's alternate episode number. Open Manual Import and assign the correct episode."
                        .to_string(),
                },
                ScopedPackMemberReconciliation::Unresolved => draft,
            }
        } else {
            draft
        };
        drafts.push(draft);
    }

    resolve_ambiguous_pack_numbering(&mut drafts, &catalog_episodes, expected_episode_ids);
    hold_duplicate_pack_episode_mappings(&mut drafts);

    let mut plan = EpisodePackImportPlan::default();
    for (video_file, draft) in video_files.iter().zip(drafts) {
        let disposition = finalize_pack_member_disposition(draft, &pack);
        plan.members
            .insert(video_file.physical.clone(), disposition);
    }
    Ok((Some(plan), season_counts))
}

enum ScopedPackMemberReconciliation {
    Resolved(String),
    Ambiguous,
    Unresolved,
}

/// Reconcile a pack member whose own numbering found nothing in the catalog,
/// corroborated in every lane by the pack's verified submission scope.
fn reconcile_unresolved_pack_member_from_expected_scope(
    title: &scryer_domain::Title,
    pack: &VerifiedEpisodePack,
    source_path: &Path,
    catalog: &[scryer_domain::Episode],
    expected_episode_ids: Option<&HashSet<String>>,
) -> ScopedPackMemberReconciliation {
    match reconcile_pack_member_from_scene_numbering(
        title,
        pack,
        source_path,
        catalog,
        expected_episode_ids,
    ) {
        ScopedPackMemberReconciliation::Unresolved => {
            reconcile_pack_member_from_absolute_numbering(
                title,
                pack,
                source_path,
                catalog,
                expected_episode_ids,
            )
        }
        reconciled => reconciled,
    }
}

/// Map a pack member that numbers itself absolutely onto the one catalog
/// episode carrying that absolute number.
///
/// Two shapes arrive here. A true absolute token (`- 231`) parses with no
/// season at all. A bare `E###` token parses as an inferred season 1, which is
/// a misparse — so that lane is taken only when the catalog holds no such
/// season-1 episode and the pack declares the season the absolute lands in.
/// Without that cross-check the remap would be a guess.
fn reconcile_pack_member_from_absolute_numbering(
    title: &scryer_domain::Title,
    pack: &VerifiedEpisodePack,
    source_path: &Path,
    catalog: &[scryer_domain::Episode],
    expected_episode_ids: Option<&HashSet<String>>,
) -> ScopedPackMemberReconciliation {
    if pack.is_extras_release {
        return ScopedPackMemberReconciliation::Unresolved;
    }
    let parsed = parsed_pack_member_identity_for_catalog(title, source_path, catalog);
    let Some(identity) = parsed.episode.as_ref() else {
        return ScopedPackMemberReconciliation::Unresolved;
    };
    if identity.air_date.is_some()
        || identity.special_kind.is_some()
        || !identity.special_absolute_episode_numbers.is_empty()
        || identity.full_season
        || identity.is_series_pack
        || identity.is_multi_season
        || identity.is_season_extra
        || identity.release_type == crate::ParsedEpisodeReleaseType::SeasonPack
    {
        return ScopedPackMemberReconciliation::Unresolved;
    }
    let declared_seasons = pack
        .declared_seasons
        .as_ref()
        .filter(|seasons| !seasons.is_empty());

    let absolute_number = match identity.season {
        None => match parsed_absolute_numbers(identity).as_slice() {
            [number] => *number,
            _ => return ScopedPackMemberReconciliation::Unresolved,
        },
        Some(season) => {
            // An explicit absolute companion means the member is not a bare
            // `E###` misparse, and a declared season is the only thing that can
            // corroborate reading its episode number as an absolute.
            if identity.absolute_episode.is_some()
                || !identity.absolute_episode_numbers.is_empty()
                || declared_seasons.is_none()
            {
                return ScopedPackMemberReconciliation::Unresolved;
            }
            let [episode_number] = identity.episode_numbers.as_slice() else {
                return ScopedPackMemberReconciliation::Unresolved;
            };
            // A catalog episode at the parsed numbering means the parse was
            // right: an explicit S01E05 is never reread as absolute 5.
            if catalog.iter().any(|episode| {
                catalog_episode_season(episode) == Some(season)
                    && catalog_episode_number(episode) == Some(*episode_number)
            }) {
                return ScopedPackMemberReconciliation::Unresolved;
            }
            *episode_number
        }
    };

    let scale = scryer_domain::AbsoluteScale::for_catalog(catalog);
    let mut absolute_matches = catalog
        .iter()
        .filter(|episode| scale.episode_absolute(episode) == Some(absolute_number));
    let Some(episode) = absolute_matches.next() else {
        return ScopedPackMemberReconciliation::Unresolved;
    };
    if absolute_matches.next().is_some() {
        return ScopedPackMemberReconciliation::Unresolved;
    }
    if episode.episode_type != scryer_domain::EpisodeType::Standard {
        return ScopedPackMemberReconciliation::Unresolved;
    }
    if declared_seasons.is_some_and(|seasons| {
        !catalog_episode_season(episode).is_some_and(|season| seasons.contains(&season))
    }) {
        return ScopedPackMemberReconciliation::Unresolved;
    }
    if expected_episode_ids.is_some_and(|expected| !expected.contains(&episode.id)) {
        return ScopedPackMemberReconciliation::Unresolved;
    }
    ScopedPackMemberReconciliation::Resolved(episode.id.clone())
}

/// Reconcile a pack member only when its local scene numbering is corroborated
/// by one catalog episode in the verified submission scope.
fn reconcile_pack_member_from_scene_numbering(
    title: &scryer_domain::Title,
    pack: &VerifiedEpisodePack,
    source_path: &Path,
    catalog: &[scryer_domain::Episode],
    expected_episode_ids: Option<&HashSet<String>>,
) -> ScopedPackMemberReconciliation {
    let Some(declared_seasons) = pack
        .declared_seasons
        .as_ref()
        .filter(|seasons| !seasons.is_empty())
    else {
        return ScopedPackMemberReconciliation::Unresolved;
    };
    let Some(expected_episode_ids) = expected_episode_ids else {
        return ScopedPackMemberReconciliation::Unresolved;
    };
    if pack.is_extras_release {
        return ScopedPackMemberReconciliation::Unresolved;
    }

    let parsed = parsed_pack_member_identity_for_catalog(title, source_path, catalog);
    let Some(identity) = parsed.episode.as_ref() else {
        return ScopedPackMemberReconciliation::Unresolved;
    };
    let [episode_number] = identity.episode_numbers.as_slice() else {
        return ScopedPackMemberReconciliation::Unresolved;
    };
    if identity.air_date.is_some()
        || identity.absolute_episode.is_some()
        || !identity.absolute_episode_numbers.is_empty()
        || !identity.special_absolute_episode_numbers.is_empty()
        || identity.special_kind.is_some()
        || identity.full_season
        || identity.is_series_pack
        || identity.is_multi_season
        || identity.is_season_extra
        || identity.release_type == crate::ParsedEpisodeReleaseType::SeasonPack
        || !has_usable_release_title_signal(&parsed)
        || !parsed_title_matches_catalog_title(&parsed, title)
    {
        return ScopedPackMemberReconciliation::Unresolved;
    }

    let candidates: Vec<_> = catalog
        .iter()
        .filter(|episode| {
            expected_episode_ids.contains(&episode.id)
                && episode.episode_type.takes_regular_place()
                && catalog_episode_number(episode) == Some(*episode_number)
                && catalog_episode_season(episode)
                    .is_some_and(|season| declared_seasons.contains(&season))
                && source_fuzzily_matches_catalog_episode_title(title, source_path, episode)
        })
        .cloned()
        .collect();
    match candidates.as_slice() {
        [episode] if episode.episode_type.is_known() => {
            ScopedPackMemberReconciliation::Resolved(episode.id.clone())
        }
        [] | [_] => ScopedPackMemberReconciliation::Unresolved,
        _ => ScopedPackMemberReconciliation::Ambiguous,
    }
}

fn plan_episode_pack_member(
    title: &scryer_domain::Title,
    source_root: &Path,
    source_path: &Path,
    catalog: &[scryer_domain::Episode],
    anime_numbering_bridge: Option<&scryer_domain::AnimeNumberingBridge>,
    reference_date: Option<chrono::NaiveDate>,
    pack: Option<&VerifiedEpisodePack>,
) -> PlannedMemberDraft {
    let parsed_stem = parsed_pack_member_for_catalog(title, source_path, catalog);
    if has_disc_layout_ancestor(source_root, source_path) {
        return PlannedMemberDraft::Hold {
            episodes: Vec::new(),
            reason_code: crate::post_download_gate::EpisodeResolutionReason::DiscLayoutMember,
            message: "Automatic import found a disc-layout pack member. Open Manual Import and assign the correct episode."
                .to_string(),
        };
    }

    if member_names_different_title(title, source_root, source_path, &parsed_stem) {
        return PlannedMemberDraft::Hold {
            episodes: Vec::new(),
            reason_code: crate::post_download_gate::EpisodeResolutionReason::MemberTitleMismatch,
            message: "Automatic import found a pack member that names a different title. Open Manual Import and assign or discard it."
                .to_string(),
        };
    }

    if parsed_stem.episode.as_ref().is_some_and(|episode| {
        matches!(
            episode.special_kind,
            Some(
                crate::ParsedSpecialKind::Ncop
                    | crate::ParsedSpecialKind::Nced
                    | crate::ParsedSpecialKind::Extra
            )
        )
    }) {
        return PlannedMemberDraft::Ignore {
            reason_code: crate::post_download_gate::EpisodeResolutionReason::AuxiliaryVideo,
            message: "Recognized auxiliary pack video was intentionally ignored.".to_string(),
        };
    }

    let folder_season = match nearest_explicit_season_ancestor(source_root, source_path) {
        Ok(season) => season,
        Err(()) => {
            return PlannedMemberDraft::Hold {
                episodes: Vec::new(),
                reason_code: crate::post_download_gate::EpisodeResolutionReason::ConflictingSeasonFolders,
                message: "Automatic import found conflicting season folders for this pack member. Open Manual Import and assign the correct episode."
                    .to_string(),
            };
        }
    };

    let Some(identity) = pack_member_episode_identity(title, source_path, &parsed_stem, pack)
    else {
        if let Some(episode) = pack
            .and_then(|pack| {
                leading_numbered_pack_episode(title, pack, source_root, source_path, catalog)
            })
            .filter(|episode| {
                folder_season.is_none_or(|season| catalog_episode_season(episode) == Some(season))
            })
        {
            return PlannedMemberDraft::Resolved(vec![episode]);
        }
        return PlannedMemberDraft::Hold {
            episodes: Vec::new(),
            reason_code: crate::post_download_gate::EpisodeResolutionReason::UnparseablePackMember,
            message: "Automatic import could not identify this pack member. Open Manual Import and assign the correct episode."
                .to_string(),
        };
    };

    // Translate community (per-cour) anime numbering into the catalog's own
    // before the member is resolved. This happens after the season-folder
    // conflict check on purpose: the folder and the file name are both in
    // community numbering, so they agree with each other, and it is the pair of
    // them that has to be translated. Once translated, the season the member
    // lands in is the one the translation validated against the catalog, so the
    // original folder season is no longer the thing to compare against.
    let (identity, folder_season, absolute_source) = match translate_pack_member_numbering(
        title,
        catalog,
        anime_numbering_bridge,
        &parsed_stem,
        &identity,
        reference_date,
    ) {
        Ok(Some(translated)) => {
            let season = translated.season;
            (translated, season, MemberAbsoluteSource::Stamped)
        }
        Ok(None) => (identity, folder_season, MemberAbsoluteSource::Literal),
        Err(resolution) => {
            let ambiguous = resolution.is_ambiguous();
            let summary = resolution
                .ambiguity_summary()
                .unwrap_or_else(|| "unresolved pack scope".to_string());
            return PlannedMemberDraft::Hold {
                episodes: Vec::new(),
                reason_code: if ambiguous {
                    crate::post_download_gate::EpisodeResolutionReason::AnimeNumberingAmbiguous
                } else {
                    crate::post_download_gate::EpisodeResolutionReason::UnresolvedPackScope
                },
                message: format!(
                    "Automatic import could not safely resolve this pack member's anime numbering ({summary}). Open Manual Import and assign the correct episode."
                ),
            };
        }
    };

    plan_parsed_pack_identity(
        crate::facet_definition(&title.facet).uses_absolute_numbering,
        &identity,
        absolute_source,
        folder_season,
        catalog,
    )
}

fn pack_member_episode_identity(
    title: &scryer_domain::Title,
    source_path: &Path,
    parsed: &crate::ParsedReleaseMetadata,
    pack: Option<&VerifiedEpisodePack>,
) -> Option<crate::ParsedEpisodeMetadata> {
    let identity = parsed
        .episode
        .clone()
        .or_else(|| parsed_release_from_file_stem(source_path).episode)?;
    // `01. Words - 04`, `01_04. Words`: a leading ordinal and a different bare
    // number later in the name. Neither reading is safe to pick.
    if let Some((number, _)) = leading_numbered_pack_body(source_path)
        && bare_absolute_number(&identity).is_some_and(|parsed| parsed != number)
    {
        return None;
    }
    if let Some((number, _)) = leading_numbered_pack_body(source_path)
        && identity.season.is_none()
        && identity.season_numbers.is_empty()
        && identity.episode_numbers.is_empty()
        && identity.absolute_episode == Some(number)
        && identity.absolute_episode_numbers == [number]
        && identity.special_kind.is_none()
        && identity.special_absolute_episode_numbers.is_empty()
        && identity.air_date.is_none()
    {
        // Catalog hints can promote the prefix over an explicit marker.
        // Re-read the whole stem without those hints, preserving genuine
        // absolute identities and ranges before trying the ordinal lane.
        let normal_identity = source_video_stem(Some(source_path))
            .and_then(|stem| parse_import_release_for_title(&stem, title).episode);
        if normal_identity.is_some() || pack.is_some_and(|pack| pack.allows_leading_numbers) {
            return normal_identity;
        }
    }
    Some(identity)
}

/// The single bare absolute number a member's identity carries, if that is
/// all it carries.
fn bare_absolute_number(identity: &crate::ParsedEpisodeMetadata) -> Option<u32> {
    (identity.season.is_none()
        && identity.season_numbers.is_empty()
        && identity.episode_numbers.is_empty()
        && identity.special_kind.is_none()
        && identity.special_absolute_episode_numbers.is_empty()
        && identity.air_date.is_none())
    .then_some(identity.absolute_episode_numbers.as_slice())
    .and_then(|numbers| match numbers {
        [number] if identity.absolute_episode == Some(*number) => Some(*number),
        _ => None,
    })
}

/// `04. Words - 04`: a leading ordinal that the body's own absolute number
/// restates. The words between the two are the episode's label, not the name
/// of a title.
fn restated_ordinal_member(
    title: &scryer_domain::Title,
    source_path: &Path,
    parsed_stem: &crate::ParsedReleaseMetadata,
) -> bool {
    let Some((number, body)) = leading_numbered_pack_body(source_path) else {
        return false;
    };
    parsed_stem
        .episode
        .as_ref()
        .and_then(bare_absolute_number)
        .is_some_and(|parsed| parsed == number)
        && parse_import_release_for_title(body, title)
            .episode
            .as_ref()
            .and_then(bare_absolute_number)
            .is_some_and(|parsed| parsed == number)
}

fn leading_numbered_pack_body(source_path: &Path) -> Option<(u32, &str)> {
    static PREFIX: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(
            r"(?i)^(?<number>[0-9]{1,3})[.\-_\s]+(?:(?:\[[a-z]\]|v[0-9]+)[.\-_\s]+)?(?<body>\S.*)$",
        )
        .expect("valid leading ordinal prefix")
    });
    let captures = PREFIX.captures(source_path.file_stem()?.to_str()?)?;
    Some((
        captures.name("number")?.as_str().parse().ok()?,
        captures.name("body")?.as_str(),
    ))
}

fn leading_numbered_pack_episode(
    title: &scryer_domain::Title,
    pack: &VerifiedEpisodePack,
    source_root: &Path,
    source_path: &Path,
    catalog: &[scryer_domain::Episode],
) -> Option<scryer_domain::Episode> {
    if pack.is_extras_release || !pack.allows_leading_numbers {
        return None;
    }
    let seasons = pack.declared_seasons.as_ref()?;
    if seasons.len() != 1 {
        return None;
    }
    let relative_path = source_path.strip_prefix(source_root).ok()?;
    if relative_path.parent()?.components().any(|component| {
        component.as_os_str().to_str().is_some_and(|name| {
            matches!(
                name.trim().to_ascii_uppercase().as_str(),
                "NCED"
                    | "NCOP"
                    | "OP"
                    | "ED"
                    | "EXTRAS"
                    | "SPECIALS"
                    | "BONUS"
                    | "MENU"
                    | "PV"
                    | "CM"
            )
        })
    }) {
        return None;
    }
    let season = *seasons.iter().next()?;
    let (number, body) = leading_numbered_pack_body(source_path)?;
    let parsed = parse_import_release_for_title(body, title);
    if parsed.episode.is_some()
        || !exact_catalog_title_name_matches(&parsed.normalized_title, title)
    {
        return None;
    }
    // A context match can project the canonical title despite leftover words.
    // Only the parser may classify the remaining tokens as release metadata.
    let evidence = crate::acquisition_release_search::canonical_title_evidence(title);
    let analysis = crate::analyze_release_for_target(body, &evidence.parse_context);
    let candidate = analysis.best_candidate()?;
    if analysis.tokens.iter().enumerate().any(|(index, token)| {
        candidate.unconsumed_tokens.contains(&token.span)
            && token.raw.chars().any(char::is_alphanumeric)
            && !candidate
                .zones
                .release_group_span
                .is_some_and(|group| (group.start_token..group.end_token).contains(&index))
    }) {
        return None;
    }
    let mut episodes = catalog_episodes_for_season_numbers(catalog, season, &[number])?;
    let episode = episodes.pop()?;
    (episode.title_id == title.id && pack.vouches_for(&episode)).then_some(episode)
}

/// Rewrite one pack member's parsed identity into the catalog's numbering.
///
/// `Ok(None)` means nothing changed — a non-anime title, a title with no
/// bridge, or a member whose literal numbering was right all along — and the
/// caller keeps today's behaviour exactly. Unresolved or ambiguous numbering
/// becomes a hold.
fn translate_pack_member_numbering(
    title: &scryer_domain::Title,
    catalog: &[scryer_domain::Episode],
    anime_numbering_bridge: Option<&scryer_domain::AnimeNumberingBridge>,
    parsed_stem: &crate::ParsedReleaseMetadata,
    identity: &crate::ParsedEpisodeMetadata,
    reference_date: Option<chrono::NaiveDate>,
) -> Result<Option<crate::ParsedEpisodeMetadata>, crate::anime_numbering::NumberingResolution> {
    let Some(bridge) = anime_numbering_bridge else {
        return Ok(None);
    };
    let variants = if parsed_stem.normalized_title_variants.is_empty() {
        vec![parsed_stem.normalized_title.clone()]
    } else {
        parsed_stem.normalized_title_variants.clone()
    };
    let mut translated = identity.clone();
    let resolution = crate::anime_numbering::translate_parsed_episode_numbering(
        bridge,
        title,
        catalog,
        &mut translated,
        &variants,
        reference_date,
    );
    match resolution {
        crate::anime_numbering::NumberingResolution::Resolved(_) => Ok(Some(translated)),
        crate::anime_numbering::NumberingResolution::Unchanged => Ok(None),
        crate::anime_numbering::NumberingResolution::Ambiguous(_)
        | crate::anime_numbering::NumberingResolution::UnresolvedPack => Err(resolution),
    }
}

/// Where a pack member's absolute numbers came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MemberAbsoluteSource {
    /// Stamped by a resolved numbering translation: the catalog episode's raw
    /// `absolute_number`.
    Stamped,
    /// The parser's literal numbers, read on the title's absolute scale like
    /// every other literal absolute.
    Literal,
}

fn plan_parsed_pack_identity(
    is_anime: bool,
    identity: &crate::ParsedEpisodeMetadata,
    absolute_source: MemberAbsoluteSource,
    folder_season: Option<u32>,
    catalog: &[scryer_domain::Episode],
) -> PlannedMemberDraft {
    if let Some(air_date) = identity.air_date {
        let matches = catalog_episodes_for_air_date(catalog, air_date, identity.daily_part);
        return resolved_or_missing(matches, "daily episode");
    }

    if let Some(season) = identity.season {
        if folder_season.is_some_and(|folder| folder != season) {
            return PlannedMemberDraft::Hold {
                episodes: Vec::new(),
                reason_code: crate::post_download_gate::EpisodeResolutionReason::MemberSeasonConflict,
                message: "Automatic import found a filename season that conflicts with its season folder. Open Manual Import and assign the correct episode."
                    .to_string(),
            };
        }
        let standard =
            catalog_episodes_for_season_numbers(catalog, season, &identity.episode_numbers);
        let Some(standard) = standard else {
            return missing_catalog_member("season and episode");
        };
        let absolute_numbers = parsed_absolute_numbers(identity);
        if !absolute_numbers.is_empty() {
            let absolute = match absolute_source {
                MemberAbsoluteSource::Stamped => {
                    catalog_episodes_for_raw_absolute_numbers(catalog, &absolute_numbers)
                }
                MemberAbsoluteSource::Literal => {
                    catalog_episodes_for_absolute_numbers(catalog, &absolute_numbers)
                }
            };
            // The member's season/episode already identified it; the literal
            // absolute is only a consistency check on that identity, so it may
            // agree on either scale. Release groups stamp TVDB raw absolutes as
            // often as contiguous ones. This never identifies an episode by
            // absolute number alone, so it is not the per-episode scale
            // fallback `AbsoluteScale` rules out.
            if absolute_source == MemberAbsoluteSource::Literal
                && literal_companion_agrees_on_either_scale(catalog, &absolute_numbers, &standard)
            {
                return PlannedMemberDraft::Resolved(standard);
            }
            let Some(absolute) = absolute else {
                return missing_catalog_member("absolute episode companion");
            };
            if episode_id_set(&standard) != episode_id_set(&absolute) {
                return PlannedMemberDraft::Hold {
                    episodes: standard,
                    reason_code: crate::post_download_gate::EpisodeResolutionReason::MemberIdentityConflict,
                    message: "Automatic import found season/episode and absolute-number identities that resolve to different catalog episodes. Open Manual Import and choose the correct episode."
                        .to_string(),
                };
            }
        }
        return PlannedMemberDraft::Resolved(standard);
    }

    if !identity.special_absolute_episode_numbers.is_empty() {
        let matches = catalog_episodes_for_season_numbers(
            catalog,
            0,
            &identity.special_absolute_episode_numbers,
        );
        return matches
            .map(PlannedMemberDraft::Resolved)
            .unwrap_or_else(|| missing_catalog_member("special episode"));
    }

    let numbers = parsed_absolute_numbers(identity);
    if numbers.is_empty() {
        return PlannedMemberDraft::Hold {
            episodes: Vec::new(),
            reason_code: crate::post_download_gate::EpisodeResolutionReason::UnparseablePackMember,
            message: "Automatic import could not identify this pack member. Open Manual Import and assign the correct episode."
                .to_string(),
        };
    }

    if let Some(season) = folder_season {
        let season_local = catalog_episodes_for_season_numbers(catalog, season, &numbers);
        let absolute = catalog_episodes_for_absolute_numbers(catalog, &numbers).and_then(|items| {
            items
                .iter()
                .all(|episode| catalog_episode_season(episode) == Some(season))
                .then_some(items)
        });
        if let (Some(local), Some(absolute)) = (&season_local, &absolute)
            && episode_id_set(local) == episode_id_set(absolute)
        {
            return PlannedMemberDraft::Resolved(local.clone());
        }
        return PlannedMemberDraft::AmbiguousNumbering {
            season,
            season_local,
            absolute,
        };
    }

    if is_anime {
        return catalog_episodes_for_absolute_numbers(catalog, &numbers)
            .map(PlannedMemberDraft::Resolved)
            .unwrap_or_else(|| missing_catalog_member("absolute episode"));
    }

    PlannedMemberDraft::Hold {
        episodes: Vec::new(),
        reason_code: crate::post_download_gate::EpisodeResolutionReason::AmbiguousPackNumbering,
        message: "Automatic import found a bare episode number without a usable season folder. Open Manual Import and assign the correct episode."
            .to_string(),
    }
}

/// A pack member's own parse for reconciliation: the title's canonical context
/// first — so a member named in a shape only a series/anime target can read
/// resolves the same way here as it does in the manual preview — then today's
/// context-free stem parse, so nothing that reconciles now stops reconciling.
fn parsed_pack_member_identity_for_catalog(
    title: &scryer_domain::Title,
    source_path: &Path,
    catalog: &[scryer_domain::Episode],
) -> crate::ParsedReleaseMetadata {
    let parsed = parsed_pack_member_for_catalog(title, source_path, catalog);
    if parsed.episode.is_some() {
        return parsed;
    }
    parsed_release_from_file_stem(source_path)
}

fn parsed_pack_member_for_catalog(
    title: &scryer_domain::Title,
    source_path: &Path,
    catalog: &[scryer_domain::Episode],
) -> crate::ParsedReleaseMetadata {
    let Some(stem) = source_video_stem(Some(source_path)) else {
        return parsed_release_from_file_stem(source_path);
    };
    let context = crate::build_release_parse_context_for_title(title, catalog, None);
    crate::parse_release_metadata_for_target(&stem, &context)
}

fn resolved_or_missing(
    episodes: Option<Vec<scryer_domain::Episode>>,
    label: &str,
) -> PlannedMemberDraft {
    episodes
        .map(PlannedMemberDraft::Resolved)
        .unwrap_or_else(|| missing_catalog_member(label))
}

fn missing_catalog_member(label: &str) -> PlannedMemberDraft {
    PlannedMemberDraft::Hold {
        episodes: Vec::new(),
        reason_code: crate::post_download_gate::EpisodeResolutionReason::EpisodeNotFoundForTitle,
        message: format!(
            "Automatic import could not map the member's {label} identity to this title's catalog. Open Manual Import and assign the correct episode."
        ),
    }
}

fn parsed_absolute_numbers(identity: &crate::ParsedEpisodeMetadata) -> Vec<u32> {
    if !identity.absolute_episode_numbers.is_empty() {
        identity.absolute_episode_numbers.clone()
    } else if let Some(number) = identity.absolute_episode {
        vec![number]
    } else if identity.season.is_none() {
        identity.episode_numbers.clone()
    } else {
        Vec::new()
    }
}

fn catalog_episode_season(episode: &scryer_domain::Episode) -> Option<u32> {
    episode
        .season_number
        .as_deref()
        .map(str::trim)
        .and_then(|value| value.parse::<u32>().ok())
}

fn catalog_episode_number(episode: &scryer_domain::Episode) -> Option<u32> {
    episode
        .episode_number
        .as_deref()
        .map(str::trim)
        .and_then(|value| value.parse::<u32>().ok())
}

fn catalog_episodes_for_season_numbers(
    catalog: &[scryer_domain::Episode],
    season: u32,
    numbers: &[u32],
) -> Option<Vec<scryer_domain::Episode>> {
    resolve_unique_catalog_numbers(numbers, |number| {
        catalog
            .iter()
            .filter(|episode| {
                catalog_episode_season(episode) == Some(season)
                    && catalog_episode_number(episode) == Some(number)
            })
            .cloned()
            .collect()
    })
}

fn catalog_episodes_for_absolute_numbers(
    catalog: &[scryer_domain::Episode],
    numbers: &[u32],
) -> Option<Vec<scryer_domain::Episode>> {
    // Matched on the title's one absolute scale; see `AbsoluteScale`.
    let scale = scryer_domain::AbsoluteScale::for_catalog(catalog);
    catalog_episodes_for_absolute_numbers_on_scale(catalog, numbers, scale)
}

/// Catalog episodes for stamped absolutes, read on the raw scale whatever
/// scale the title matches on. A resolved numbering translation stamps the
/// catalog episode's raw `absolute_number`, so a stamped companion is only
/// comparable on that scale; a literal parsed absolute is not read here.
fn catalog_episodes_for_raw_absolute_numbers(
    catalog: &[scryer_domain::Episode],
    numbers: &[u32],
) -> Option<Vec<scryer_domain::Episode>> {
    catalog_episodes_for_absolute_numbers_on_scale(
        catalog,
        numbers,
        scryer_domain::AbsoluteScale::Raw,
    )
}

/// Whether a literal companion absolute names exactly the episodes the
/// member's season/episode already resolved to, on the raw or the contiguous
/// scale.
fn literal_companion_agrees_on_either_scale(
    catalog: &[scryer_domain::Episode],
    numbers: &[u32],
    standard: &[scryer_domain::Episode],
) -> bool {
    let expected = episode_id_set(standard);
    [
        scryer_domain::AbsoluteScale::Raw,
        scryer_domain::AbsoluteScale::Contiguous,
    ]
    .into_iter()
    .filter_map(|scale| catalog_episodes_for_absolute_numbers_on_scale(catalog, numbers, scale))
    .any(|episodes| episode_id_set(&episodes) == expected)
}

fn catalog_episodes_for_absolute_numbers_on_scale(
    catalog: &[scryer_domain::Episode],
    numbers: &[u32],
    scale: scryer_domain::AbsoluteScale,
) -> Option<Vec<scryer_domain::Episode>> {
    resolve_unique_catalog_numbers(numbers, |number| {
        catalog
            .iter()
            .filter(|episode| scale.episode_absolute(episode) == Some(number))
            .cloned()
            .collect()
    })
}

fn resolve_unique_catalog_numbers(
    numbers: &[u32],
    mut matches: impl FnMut(u32) -> Vec<scryer_domain::Episode>,
) -> Option<Vec<scryer_domain::Episode>> {
    if numbers.is_empty() {
        return None;
    }
    let mut resolved = Vec::with_capacity(numbers.len());
    let mut seen = HashSet::new();
    for number in numbers {
        let mut candidates = matches(*number);
        if candidates.len() != 1 {
            return None;
        }
        let episode = candidates.pop()?;
        if !seen.insert(episode.id.clone()) {
            return None;
        }
        resolved.push(episode);
    }
    Some(resolved)
}

fn catalog_episodes_for_air_date(
    catalog: &[scryer_domain::Episode],
    air_date: chrono::NaiveDate,
    daily_part: Option<u32>,
) -> Option<Vec<scryer_domain::Episode>> {
    let air_date = air_date.format("%Y-%m-%d").to_string();
    let mut matches: Vec<_> = catalog
        .iter()
        .filter(|episode| episode.air_date.as_deref() == Some(air_date.as_str()))
        .cloned()
        .collect();
    matches.sort_by_key(catalog_episode_number);
    if let Some(part) = daily_part {
        matches
            .into_iter()
            .nth(part.saturating_sub(1) as usize)
            .map(|episode| vec![episode])
    } else {
        (matches.len() == 1).then_some(matches)
    }
}

fn episode_id_set(episodes: &[scryer_domain::Episode]) -> HashSet<String> {
    episodes.iter().map(|episode| episode.id.clone()).collect()
}

fn resolve_ambiguous_pack_numbering(
    drafts: &mut [PlannedMemberDraft],
    catalog: &[scryer_domain::Episode],
    expected_episode_ids: Option<&HashSet<String>>,
) {
    let mut seasons = HashSet::new();
    for draft in drafts.iter() {
        if let PlannedMemberDraft::AmbiguousNumbering { season, .. } = draft {
            seasons.insert(*season);
        }
    }

    for season in seasons {
        let indexes: Vec<_> = drafts
            .iter()
            .enumerate()
            .filter_map(|(index, draft)| match draft {
                PlannedMemberDraft::AmbiguousNumbering {
                    season: member_season,
                    ..
                } if *member_season == season => Some(index),
                _ => None,
            })
            .collect();
        let fixed_ids = resolved_episode_ids_for_season(drafts, season);
        let local = numbering_candidate(drafts, &indexes, true, &fixed_ids);
        let absolute = numbering_candidate(drafts, &indexes, false, &fixed_ids);

        let selected_local = match (&local, &absolute) {
            (Some(_), None) => Some(true),
            (None, Some(_)) => Some(false),
            (Some(local), Some(absolute)) if local == absolute => Some(true),
            (Some(local), Some(absolute)) => {
                let local_proven = numbering_candidate_is_proven(
                    local,
                    &fixed_ids,
                    season,
                    catalog,
                    expected_episode_ids,
                );
                let absolute_proven = numbering_candidate_is_proven(
                    absolute,
                    &fixed_ids,
                    season,
                    catalog,
                    expected_episode_ids,
                );
                match (local_proven, absolute_proven) {
                    (true, false) => Some(true),
                    (false, true) => Some(false),
                    _ => None,
                }
            }
            (None, None) => None,
        };

        for index in indexes {
            let replacement = match (&drafts[index], selected_local) {
                (
                    PlannedMemberDraft::AmbiguousNumbering {
                        season_local,
                        ..
                    },
                    Some(true),
                ) => season_local.clone().map(PlannedMemberDraft::Resolved),
                (
                    PlannedMemberDraft::AmbiguousNumbering {
                        season_local: _,
                        absolute,
                        ..
                    },
                    Some(false),
                ) => absolute.clone().map(PlannedMemberDraft::Resolved),
                _ => None,
            }
            .unwrap_or_else(|| PlannedMemberDraft::Hold {
                episodes: Vec::new(),
                reason_code: crate::post_download_gate::EpisodeResolutionReason::AmbiguousPackNumbering,
                message: "Automatic import could not prove whether this season folder uses absolute or season-local numbering. Open Manual Import and assign the correct episode."
                    .to_string(),
            });
            drafts[index] = replacement;
        }
    }
}

fn resolved_episode_ids_for_season(drafts: &[PlannedMemberDraft], season: u32) -> HashSet<String> {
    drafts
        .iter()
        .filter_map(|draft| match draft {
            PlannedMemberDraft::Resolved(episodes) => Some(episodes),
            _ => None,
        })
        .flat_map(|episodes| episodes.iter())
        .filter(|episode| catalog_episode_season(episode) == Some(season))
        .map(|episode| episode.id.clone())
        .collect()
}

fn numbering_candidate(
    drafts: &[PlannedMemberDraft],
    indexes: &[usize],
    season_local: bool,
    fixed_ids: &HashSet<String>,
) -> Option<HashSet<String>> {
    let mut ids = HashSet::new();
    for index in indexes {
        let PlannedMemberDraft::AmbiguousNumbering {
            season_local: local,
            absolute,
            ..
        } = &drafts[*index]
        else {
            return None;
        };
        let episodes = if season_local { local } else { absolute };
        let episodes = episodes.as_ref()?;
        for episode in episodes {
            if fixed_ids.contains(&episode.id) || !ids.insert(episode.id.clone()) {
                return None;
            }
        }
    }
    Some(ids)
}

fn numbering_candidate_is_proven(
    candidate_ids: &HashSet<String>,
    fixed_ids: &HashSet<String>,
    season: u32,
    catalog: &[scryer_domain::Episode],
    expected_episode_ids: Option<&HashSet<String>>,
) -> bool {
    let mut resolved = fixed_ids.clone();
    resolved.extend(candidate_ids.iter().cloned());

    let catalog_regular: HashSet<_> = catalog
        .iter()
        .filter(|episode| episode.episode_type.takes_regular_place())
        .filter(|episode| catalog_episode_season(episode) == Some(season))
        .map(|episode| episode.id.clone())
        .collect();
    if !catalog_regular.is_empty() && resolved == catalog_regular {
        return true;
    }

    let Some(expected) = expected_episode_ids else {
        return false;
    };
    let catalog_ids_for_season: HashSet<_> = catalog
        .iter()
        .filter(|episode| catalog_episode_season(episode) == Some(season))
        .map(|episode| episode.id.clone())
        .collect();
    let expected_for_season: HashSet<_> = expected
        .intersection(&catalog_ids_for_season)
        .cloned()
        .collect();
    !expected_for_season.is_empty()
        && resolved
            .intersection(expected)
            .cloned()
            .collect::<HashSet<_>>()
            == expected_for_season
}

fn hold_duplicate_pack_episode_mappings(drafts: &mut [PlannedMemberDraft]) {
    let mut owners = HashMap::<String, Vec<usize>>::new();
    for (index, draft) in drafts.iter().enumerate() {
        if let PlannedMemberDraft::Resolved(episodes) = draft {
            for episode in episodes {
                owners.entry(episode.id.clone()).or_default().push(index);
            }
        }
    }
    let collisions: HashSet<_> = owners
        .into_values()
        .filter(|indexes| indexes.len() > 1)
        .flatten()
        .collect();
    for index in collisions {
        let episodes = match &drafts[index] {
            PlannedMemberDraft::Resolved(episodes) => episodes.clone(),
            _ => continue,
        };
        drafts[index] = PlannedMemberDraft::Hold {
            episodes,
            reason_code: crate::post_download_gate::EpisodeResolutionReason::DuplicatePackEpisodeMapping,
            message: "Automatic import found multiple pack files that resolve to the same catalog episode. Open Manual Import and choose the correct file."
                .to_string(),
        };
    }
}

/// Whether an episode of this type imports only when the pack's declared
/// seasons cover it. Extras ride along with any pack; a type this version
/// does not know is not taken for an extra.
fn pack_must_vouch_for(episode_type: scryer_domain::EpisodeType) -> bool {
    use scryer_domain::EpisodeType;
    match episode_type {
        EpisodeType::Standard | EpisodeType::Unknown => true,
        EpisodeType::Special
        | EpisodeType::Official
        | EpisodeType::Ova
        | EpisodeType::Ona
        | EpisodeType::Alternate => false,
    }
}

fn finalize_pack_member_disposition(
    draft: PlannedMemberDraft,
    pack: &VerifiedEpisodePack,
) -> PlannedEpisodeMemberDisposition {
    match draft {
        PlannedMemberDraft::Resolved(episodes) => {
            let outside_declared = episodes.iter().any(|episode| {
                (pack.exact_episode_ids.is_some()
                    || pack_must_vouch_for(episode.episode_type))
                    && !pack.vouches_for(episode)
            });
            if outside_declared {
                return PlannedEpisodeMemberDisposition::Hold {
                    episodes,
                    reason_code: crate::post_download_gate::EpisodeResolutionReason::EpisodeOutsideDeclaredPackSeasons,
                    message: "Automatic import resolved an episode outside the seasons declared by this pack. Open Manual Import and verify the member."
                        .to_string(),
                };
            }
            // Monitoring decides what Scryer goes and gets, never what it
            // keeps: like Sonarr, a resolved pack member imports even when
            // its episodes are unmonitored — the bytes are already here.
            PlannedEpisodeMemberDisposition::Import { episodes }
        }
        PlannedMemberDraft::Ignore {
            reason_code,
            message,
        } => PlannedEpisodeMemberDisposition::Ignore {
            episodes: Vec::new(),
            reason_code,
            message,
        },
        PlannedMemberDraft::Hold {
            episodes,
            reason_code,
            message,
        } => PlannedEpisodeMemberDisposition::Hold {
            episodes,
            reason_code,
            message,
        },
        PlannedMemberDraft::AmbiguousNumbering { .. } => {
            PlannedEpisodeMemberDisposition::Hold {
                episodes: Vec::new(),
                reason_code: crate::post_download_gate::EpisodeResolutionReason::AmbiguousPackNumbering,
                message: "Automatic import could not prove this pack member's numbering convention. Open Manual Import and assign the correct episode."
                    .to_string(),
            }
        }
    }
}

fn nearest_explicit_season_ancestor(
    source_root: &Path,
    source_path: &Path,
) -> Result<Option<u32>, ()> {
    let mut season = None;
    let mut current = source_path.parent();
    while let Some(parent) = current {
        if parent == source_root {
            break;
        }
        if !parent.starts_with(source_root) {
            break;
        }
        if let Some(candidate) = parent.file_name().and_then(|name| name.to_str())
            && let Some(candidate) = single_season_folder_number(candidate)
        {
            if season.is_some_and(|existing| existing != candidate) {
                return Err(());
            }
            season = Some(candidate);
        }
        current = parent.parent();
    }
    Ok(season)
}

fn single_season_folder_number(folder_name: &str) -> Option<u32> {
    let episode = parse_release_metadata(folder_name).episode?;
    let season = episode.season?;
    ((episode.season_numbers.is_empty() || episode.season_numbers == [season])
        && episode.episode_numbers.is_empty()
        && episode.absolute_episode.is_none()
        && episode.absolute_episode_numbers.is_empty()
        && episode.special_absolute_episode_numbers.is_empty()
        && !episode.is_multi_season
        && !episode.is_season_extra
        && episode.special_kind.is_none())
    .then_some(season)
}

fn member_names_different_title(
    title: &scryer_domain::Title,
    source_root: &Path,
    source_path: &Path,
    parsed_stem: &crate::ParsedReleaseMetadata,
) -> bool {
    if parsed_stem.episode.is_some()
        && has_usable_release_title_signal(parsed_stem)
        && !parsed_title_matches_catalog_title(parsed_stem, title)
        && !parsed_title_romanizes_catalog_name(parsed_stem, title)
        && !restated_ordinal_member(title, source_path, parsed_stem)
    {
        return true;
    }

    let mut child = source_path;
    let mut current = source_path.parent();
    while let Some(parent) = current {
        if parent == source_root || !parent.starts_with(source_root) {
            break;
        }
        if let Some(name) = parent.file_name().and_then(|name| name.to_str())
            && folder_is_title_container(parent, child)
        {
            let parsed_parent = normalize_release_title_signal(parse_release_metadata(name));
            let word_count = parsed_parent
                .normalized_title
                .split_whitespace()
                .filter(|word| word.chars().any(|ch| ch.is_alphabetic()))
                .count();
            if word_count >= 2
                && has_usable_release_title_signal(&parsed_parent)
                && !parsed_title_matches_catalog_title(&parsed_parent, title)
                && !parsed_title_romanizes_catalog_name(&parsed_parent, title)
            {
                return true;
            }
        }
        child = parent;
        current = parent.parent();
    }
    false
}

/// Whether the name the member carries is one of the title's own names read
/// through a registered romanization rule set: a variant romaji spelling of a
/// name tagged as Japanese romaji, or the Latin transliteration of a Russian
/// name. Each name is read in its own language: a tagged alias under its tag,
/// the canonical name and plain aliases under the title's metadata language,
/// and a name without one under the language its script alone settles.
///
/// The member's name is its whole observed title as written, the form every
/// other spelling comparison reads, because the numbers guard reads letter
/// case. The submission already identified the series, so no competitor check
/// runs here: this only stops the member being called a different title.
fn parsed_title_romanizes_catalog_name(
    parsed: &crate::ParsedReleaseMetadata,
    title: &scryer_domain::Title,
) -> bool {
    use scryer_domain::title_spelling::{
        SpellingEquivalence, compare_title_spelling, title_numbers, untagged_name_language,
    };
    let (observed_names, _) =
        crate::title_matching::relaxed::neutral_spelling_forms(&parsed.raw_title);
    if observed_names.is_empty() {
        return false;
    }
    let identity = crate::title_matching::relaxed::SpellingIdentity::new(title);
    observed_names.iter().any(|(observed, observed_raw)| {
        identity.names.iter().any(|name| {
            let language = name
                .language
                .as_deref()
                .map(str::trim)
                .filter(|tag| !tag.is_empty() && !tag.eq_ignore_ascii_case("und"))
                .or_else(|| untagged_name_language(&name.raw, None));
            title_numbers(observed_raw) == title_numbers(&name.raw)
                && matches!(
                    compare_title_spelling(observed, &name.text, language),
                    Some(SpellingEquivalence::Locale(tag))
                        if scryer_domain::title_normalization::is_romanization_tag(tag)
                )
        })
    })
}

fn has_disc_layout_ancestor(source_root: &Path, source_path: &Path) -> bool {
    let mut current = source_path.parent();
    while let Some(parent) = current {
        if !parent.starts_with(source_root) {
            break;
        }
        if parent
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(is_disc_layout_directory)
        {
            return true;
        }
        if parent == source_root {
            break;
        }
        current = parent.parent();
    }
    false
}

fn folder_is_title_container(parent: &Path, child: &Path) -> bool {
    child.parent() == Some(parent)
        && child
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(single_season_folder_number)
            .is_some()
}

fn is_disc_layout_directory(name: &str) -> bool {
    matches!(
        name.trim().to_ascii_uppercase().as_str(),
        "BDMV" | "CERTIFICATE" | "HVDVD_TS" | "VIDEO_TS"
    )
}

#[cfg(all(test, unit_test_group = "2"))]
mod series_plan_tests {
    use super::*;
    use chrono::Utc;
    use std::assert_matches;

    #[test]
    fn dotted_season_episode_set_members_resolve_one_to_one() {
        let mut title = scene_pack_title();
        title.name = "Зарвик".into();
        title.year = Some(2026);
        let catalog: Vec<_> = (1..=16)
            .map(|n| catalog_episode(&format!("ep-{n}"), n, n))
            .collect();
        let evidence = ReleaseEvidence::ScryerSubmission {
            title_id: title.id.clone(),
            facet: "series".into(),
            source_title: Some("Зарвик".into()),
            observed_release_name: None,
            release_size_bytes: None,
            release_listing_json: None,
            purpose: crate::DownloadSubmissionPurpose::OperatorQueued,
            scope: SubmissionScope::EpisodeSet {
                episode_ids: catalog.iter().map(|ep| ep.id.clone()).collect(),
            },
            profile_slot: scryer_domain::ProfileSlot::main(),
        };
        // An unnumbered release is not a verified pack. Its durable episode
        // set bounds membership but cannot identify any individual file.
        assert!(matches!(
            verified_episode_pack(&evidence, &title, &catalog, None, None, None),
            EpisodePackVerification::NotPack
        ));
        for n in 1..=16 {
            let member = format!("Zarvik.S01.E{n:02}.2026.WEB-DL.1080p.GRP.mkv");
            let parsed = build_augmented_episode_import_metadata_for_title(
                Path::new(&member),
                &evidence,
                &title,
                true,
            );
            let episode = parsed.episode.expect("file episode identity");
            let resolved = catalog_episodes_for_season_numbers(
                &catalog,
                episode.season.expect("season"),
                &episode.episode_numbers,
            )
            .expect("catalog members");
            assert_eq!(
                resolved.iter().map(|ep| ep.id.as_str()).collect::<Vec<_>>(),
                vec![format!("ep-{n}")],
                "{member}: {episode:?}"
            );
        }
        let parsed = build_augmented_episode_import_metadata_for_title(
            Path::new("Zarvik.S01.E01E02.2026.WEB-DL.1080p.GRP.mkv"),
            &evidence,
            &title,
            true,
        );
        assert_eq!(
            parsed
                .episode
                .expect("real multi-episode file")
                .episode_numbers,
            vec![1, 2]
        );
    }

    fn episode_scoped_pack_evidence(release_name: &str) -> ReleaseEvidence {
        ReleaseEvidence::ScryerSubmission {
            title_id: "title-1".into(),
            facet: "series".into(),
            source_title: Some(release_name.into()),
            observed_release_name: None,
            release_size_bytes: None,
            release_listing_json: None,
            purpose: crate::DownloadSubmissionPurpose::Standard,
            scope: SubmissionScope::Episode {
                episode_id: "ep-1".into(),
            },
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    #[test]
    fn issue_430_pack_members_accept_explicit_search_aliases_only() {
        let mut title = scene_pack_title();
        title.name = "Show C -Foo Bar Baz-".into();
        title.facet = scryer_domain::MediaFacet::Anime;
        title.assign_from_tag_bag(&["scryer:search-aliases:Show C".into()]);
        let catalog: Vec<_> = (1..=13)
            .map(|n| catalog_episode(&format!("ep-{n}"), n, n))
            .collect();
        let mut evidence = episode_scoped_pack_evidence(
            "[Judas] Show C -Foo Bar Baz- (S01) [1080p][HEVC x265 10bit][Multi-Subs]v2 (Batch)",
        );
        if let ReleaseEvidence::ScryerSubmission { facet, .. } = &mut evidence {
            *facet = "anime".into();
        }
        let EpisodePackVerification::Verified(pack) =
            verified_episode_pack(&evidence, &title, &catalog, None, None, None)
        else {
            panic!("the submitted pack should verify");
        };
        for n in 1..=13 {
            let filename = format!("[Judas] Show C - S01E{n:02}v2.mkv");
            let path = Path::new(&filename);
            let plan = |title: &scryer_domain::Title| {
                plan_episode_pack_member(
                    title,
                    Path::new(""),
                    path,
                    &catalog,
                    None,
                    None,
                    Some(&pack),
                )
            };
            let PlannedMemberDraft::Resolved(episodes) = plan(&title) else {
                panic!("explicit search alias should resolve {filename}");
            };
            assert_eq!(
                episodes
                    .iter()
                    .map(|episode| &episode.id)
                    .collect::<Vec<_>>(),
                vec![&format!("ep-{n}")],
                "{filename}"
            );
            let mut without_alias = title.clone();
            without_alias.options.search_aliases.clear();
            assert_matches!(
                plan(&without_alias),
                PlannedMemberDraft::Hold {
                    reason_code: crate::post_download_gate::EpisodeResolutionReason::MemberTitleMismatch,
                    ..
                }
            );
        }
        for filename in [
            "[Judas] Show C Other - S01E01v2.mkv",
            "[Judas] Other Show C - S01E01v2.mkv",
            "[Judas] Show C 2 - S01E01v2.mkv",
            "[Judas] Other Show - S01E01v2.mkv",
        ] {
            let draft = plan_episode_pack_member(
                &title,
                Path::new(""),
                Path::new(filename),
                &catalog,
                None,
                None,
                Some(&pack),
            );
            assert_matches!(
                draft,
                PlannedMemberDraft::Hold {
                    reason_code: crate::post_download_gate::EpisodeResolutionReason::MemberTitleMismatch,
                    ..
                },
                "{filename}: {draft:?}"
            );
        }
    }

    fn cyrillic_title(name: &str, language: Option<&str>) -> scryer_domain::Title {
        let mut title = scene_pack_title();
        title.name = name.into();
        title.year = Some(2026);
        title.metadata_language = language.map(str::to_string);
        title
    }

    fn member_draft(title: &scryer_domain::Title, file_name: &str) -> PlannedMemberDraft {
        let catalog: Vec<_> = (1..=12)
            .map(|n| catalog_episode(&format!("ep-{n}"), n, n))
            .collect();
        let path = Path::new("/downloads/pack").join(file_name);
        plan_episode_pack_member(
            title,
            Path::new("/downloads/pack"),
            &path,
            &catalog,
            None,
            None,
            None,
        )
    }

    fn resolved_ids(draft: &PlannedMemberDraft) -> Option<Vec<String>> {
        match draft {
            PlannedMemberDraft::Resolved(episodes) => {
                Some(episodes.iter().map(|episode| episode.id.clone()).collect())
            }
            _ => None,
        }
    }

    fn is_title_mismatch(draft: &PlannedMemberDraft) -> bool {
        matches!(
            draft,
            PlannedMemberDraft::Hold {
                reason_code: crate::post_download_gate::EpisodeResolutionReason::MemberTitleMismatch,
                ..
            }
        )
    }

    #[test]
    fn issue_624_pack_members_may_drop_the_apostrophe_of_the_title() {
        for (name, aliases) in [
            ("Lantern's Keeper", vec![]),
            ("Lantern\u{2019}s Keeper", vec![]),
            ("Lantern\u{02bc}s Keeper", vec![]),
            // An unrelated search alias does not take the match away.
            ("Lantern's Keeper", vec!["Harbor Watch".to_string()]),
        ] {
            let mut title = scene_pack_title();
            title.name = name.into();
            title.options.search_aliases = aliases;
            for member in [
                "Lanterns.Keeper.S01E03.1080p.WEB-DL-GRP.mkv",
                "Lantern's.Keeper.S01E03.1080p.WEB-DL-GRP.mkv",
                "Lanterns Keeper S01/Lanterns.Keeper.S01E03.1080p.WEB-DL-GRP.mkv",
                "Lanterns Keeper/Season 01/S01E03.mkv",
            ] {
                let draft = member_draft(&title, member);
                assert_eq!(
                    resolved_ids(&draft),
                    Some(vec!["ep-3".to_string()]),
                    "{name}: {member}: {draft:?}"
                );
            }
        }
    }

    #[test]
    fn pack_members_may_write_the_ampersand_of_the_title_as_a_word() {
        for (name, language, members) in [
            (
                "Lantern's Copper & Slate",
                None,
                vec![
                    "Lanterns.Copper.and.Slate.S01E03.1080p.WEB-DL-GRP.mkv",
                    "Lantern's.Copper.and.Slate.S01E03.1080p.WEB-DL-GRP.mkv",
                    "Lanterns Copper and Slate/Season 01/S01E03.mkv",
                ],
            ),
            (
                "Copper & Slate",
                Some("de"),
                vec![
                    "Copper.und.Slate.S01E03.1080p.WEB-DL-GRP.mkv",
                    "Copper.and.Slate.S01E03.1080p.WEB-DL-GRP.mkv",
                ],
            ),
        ] {
            let mut title = scene_pack_title();
            title.name = name.into();
            title.metadata_language = language.map(str::to_string);
            for member in members {
                let draft = member_draft(&title, member);
                assert_eq!(
                    resolved_ids(&draft),
                    Some(vec!["ep-3".to_string()]),
                    "{name}: {member}: {draft:?}"
                );
            }
        }
    }

    #[test]
    fn an_ampersand_is_only_the_conjunction_of_the_names_own_language() {
        let mut title = scene_pack_title();
        title.name = "Copper & Slate".into();
        for member in [
            // German `und` is not a spelling of an untagged name's `&`.
            "Copper.und.Slate.S01E03.1080p.WEB-DL-GRP.mkv",
            "Copper.and.Slate.Harbor.S01E03.1080p.WEB-DL-GRP.mkv",
            "Other.Copper.and.Slate.S01E03.1080p.WEB-DL-GRP.mkv",
            "Copper.or.Slate.S01E03.1080p.WEB-DL-GRP.mkv",
        ] {
            let draft = member_draft(&title, member);
            assert!(is_title_mismatch(&draft), "{member}: {draft:?}");
        }
    }

    #[test]
    fn issue_624_only_the_whole_name_without_its_apostrophe_matches() {
        let mut title = scene_pack_title();
        title.name = "Lantern's Keeper".into();
        // An unrelated search alias changes none of them.
        for aliases in [vec![], vec!["Harbor Watch".to_string()]] {
            title.options.search_aliases = aliases;
            for member in [
                "Lanterns.Keeper.2.S01E03.1080p.WEB-DL-GRP.mkv",
                "Lanterns.Keepers.S01E03.1080p.WEB-DL-GRP.mkv",
                "Lantern.Keeper.S01E03.1080p.WEB-DL-GRP.mkv",
                "Copper.Lanterns.Keeper.S01E03.1080p.WEB-DL-GRP.mkv",
                "Lanterns.Keeper.Harbor.S01E03.1080p.WEB-DL-GRP.mkv",
                "Copper Lanterns Keeper/Season 01/S01E03.mkv",
                // A number in front of the name belongs to another title.
                "7.Lanterns.Keeper.S01E03.1080p.WEB-DL-GRP.mkv",
                "7 Lanterns Keeper S01E03.mkv",
                "7 Lanterns Keeper/Season 01/S01E03.mkv",
            ] {
                let draft = member_draft(&title, member);
                assert!(is_title_mismatch(&draft), "{member}: {draft:?}");
            }
        }
        // A name whose apostrophe is a quote around a word has no other
        // spelling.
        title.name = "Lantern 'Keeper".into();
        let draft = member_draft(&title, "LanternKeeper.S01E03.1080p.WEB-DL-GRP.mkv");
        assert!(is_title_mismatch(&draft), "{draft:?}");
    }

    #[test]
    fn latin_members_of_a_russian_title_resolve_to_their_own_episodes() {
        for (name, written) in [
            ("ИИскра", "IIskra"),
            ("Жухарь в Ночи", "Zhukhar.v.Nochi"),
            ("Тихий Чащук", "Tikhiy.Chashchuk"),
        ] {
            for language in ["ru", "rus", "ru-RU"] {
                let title = cyrillic_title(name, Some(language));
                for n in [1, 9, 12] {
                    let file = format!("{written}.S01E{n:02}.2026.WEB-DL.1080p-GRP.mkv");
                    let draft = member_draft(&title, &file);
                    assert_eq!(
                        resolved_ids(&draft),
                        Some(vec![format!("ep-{n}")]),
                        "{file} under {language}: {draft:?}"
                    );
                }
            }
        }
        // A Russian tagged alias of a title named in another language.
        let mut title = scene_pack_title();
        title.tagged_aliases = vec![scryer_domain::TaggedAlias {
            name: "ИИскра".into(),
            language: "ru".into(),
            country: None,
        }];
        let draft = member_draft(&title, "IIskra.S01E03.2026.WEB-DL.1080p-GRP.mkv");
        assert_eq!(
            resolved_ids(&draft),
            Some(vec!["ep-3".to_string()]),
            "{draft:?}"
        );
        // And a pack folder named the same way is not a different title.
        let title = cyrillic_title("Жухарь в Ночи", Some("ru"));
        let draft = member_draft(
            &title,
            "Zhukhar.v.Nochi.S01.2026.WEB-DL.1080p-GRP/Zhukhar.v.Nochi.S01E04.2026.WEB-DL.1080p-GRP.mkv",
        );
        assert_eq!(
            resolved_ids(&draft),
            Some(vec!["ep-4".to_string()]),
            "{draft:?}"
        );
    }

    #[test]
    fn a_member_that_is_not_the_russian_name_is_still_a_different_title() {
        let title = cyrillic_title("ИИскра", Some("ru"));
        for file in [
            // An extra title word, before or after.
            "IIskra.Nochi.S01E09.WEB-DL.1080p-GRP.mkv",
            "Novaya.IIskra.S01E09.WEB-DL.1080p-GRP.mkv",
            // A different name, and a name one letter away.
            "Zhukhar.S01E09.2026.WEB-DL.1080p-GRP.mkv",
            "Iskra.S01E09.2026.WEB-DL.1080p-GRP.mkv",
            // A sequel number the catalog name does not carry.
            "IIskra.2.S01E09.WEB-DL.1080p-GRP.mkv",
        ] {
            let draft = member_draft(&title, file);
            assert!(is_title_mismatch(&draft), "{file}: {draft:?}");
        }
        // Another transliteration of the same letters is not folded.
        let title = cyrillic_title("Жухарь", Some("ru"));
        for file in [
            "Zhuhar.S01E09.2026.WEB-DL.1080p-GRP.mkv",
            "Zhuxar.S01E09.2026.WEB-DL.1080p-GRP.mkv",
        ] {
            let draft = member_draft(&title, file);
            assert!(is_title_mismatch(&draft), "{file}: {draft:?}");
        }
        assert_eq!(
            resolved_ids(&member_draft(
                &title,
                "Zhukhar.S01E09.2026.WEB-DL.1080p-GRP.mkv"
            )),
            Some(vec!["ep-9".to_string()])
        );
        // A catalog name mixing scripts, or holding a letter outside the
        // Russian alphabet, has no transliteration to agree with.
        for (name, file) in [
            ("ИИскра Show", "IIskra.Show.S01E09.WEB-DL.1080p-GRP.mkv"),
            ("Їскра", "Iskra.S01E09.2026.WEB-DL.1080p-GRP.mkv"),
            ("Іскра", "Iskra.S01E09.2026.WEB-DL.1080p-GRP.mkv"),
        ] {
            let draft = member_draft(&cyrillic_title(name, Some("ru")), file);
            assert!(is_title_mismatch(&draft), "{name} / {file}: {draft:?}");
        }
        // Only a name the catalog marks as Russian is read this way.
        for language in [None, Some("uk"), Some("bg"), Some("en")] {
            let draft = member_draft(
                &cyrillic_title("ИИскра", language),
                "IIskra.S01E09.2026.WEB-DL.1080p-GRP.mkv",
            );
            assert!(is_title_mismatch(&draft), "{language:?}: {draft:?}");
        }
    }

    #[test]
    fn a_variant_romaji_member_of_a_japanese_romaji_name_is_not_a_different_title() {
        let mut title = scene_pack_title();
        title.tagged_aliases = vec![scryer_domain::TaggedAlias {
            name: "Yusha no Shinbun".into(),
            language: "x-jat".into(),
            country: None,
        }];
        let draft = member_draft(&title, "Yuusha.no.Shimbun.S01E05.1080p.WEB-DL-GRP.mkv");
        assert_eq!(
            resolved_ids(&draft),
            Some(vec!["ep-5".to_string()]),
            "{draft:?}"
        );
        // The same spelling under a tag no rule set reads, and a different
        // romaji name, are still held.
        title.tagged_aliases[0].language = "en".into();
        let draft = member_draft(&title, "Yuusha.no.Shimbun.S01E05.1080p.WEB-DL-GRP.mkv");
        assert!(is_title_mismatch(&draft), "{draft:?}");
        title.tagged_aliases[0].language = "x-jat".into();
        let draft = member_draft(&title, "Kage.no.Shimbun.S01E05.1080p.WEB-DL-GRP.mkv");
        assert!(is_title_mismatch(&draft), "{draft:?}");
    }

    /// A name the catalog itself carries keeps matching beside a second name
    /// it does not know; only a match resting on a custom search alias must
    /// cover the whole title zone.
    #[test]
    fn issue_430_catalog_names_beside_unknown_names_keep_matching() {
        let catalog: Vec<_> = (1..=13)
            .map(|n| catalog_episode(&format!("ep-{n}"), n, n))
            .collect();
        let names = [
            ("Known Name - S01E02", true),
            ("[Grp] Known Name - Other Name - 01 [1080p]", true),
            ("[Grp] Known Name - Other Name - S01E02 [1080p]", true),
            ("Known Name / Other Name - S01E02", true),
            ("Known Name AKA Other Name S01E02", true),
            ("Known.Name.AKA.Other.Name.S01E02.1080p.WEB-DL-Grp", true),
            ("Known Name (Other Name) - S01E02", true),
            ("Known Name: Subtitle - S01E02", true),
            ("Known Name (2024) - S01E02", true),
            ("Known.Name.2024.S01E02.1080p.WEB-DL-Grp", true),
            ("Known Name US - S01E02", true),
            ("Known Name (US) - S01E02", true),
            ("Known.Name.US.S01E02.1080p.WEB-DL-Grp", true),
            ("Other Name - S01E02", false),
        ];
        for facet in [
            scryer_domain::MediaFacet::Series,
            scryer_domain::MediaFacet::Anime,
        ] {
            let mut title = scene_pack_title();
            title.name = "Known Name".into();
            title.facet = facet.clone();
            let context = crate::build_release_parse_context_for_title(&title, &catalog, None);
            for (name, expected) in names {
                let parsed = crate::parse_release_metadata_for_target(name, &context);
                assert_eq!(
                    parsed_title_matches_catalog_title(&parsed, &title),
                    expected,
                    "{facet:?} {name}"
                );
            }
            // A custom alias does not take away a match on the catalog name.
            let mut with_alias = title.clone();
            with_alias.assign_from_tag_bag(&["scryer:search-aliases:Alias Name".into()]);
            let context = crate::build_release_parse_context_for_title(&with_alias, &catalog, None);
            for (name, expected) in names {
                let parsed = crate::parse_release_metadata_for_target(name, &context);
                assert_eq!(
                    parsed_title_matches_catalog_title(&parsed, &with_alias),
                    expected,
                    "{facet:?} with alias: {name}"
                );
            }
        }

        let title = {
            let mut title = scene_pack_title();
            title.name = "Known Name".into();
            title
        };
        let EpisodePackVerification::Verified(pack) = verified_episode_pack(
            &episode_scoped_pack_evidence("Known.Name.S01.1080p.WEB-DL-Grp"),
            &title,
            &catalog,
            None,
            None,
            None,
        ) else {
            panic!("the submitted pack should verify");
        };
        for filename in [
            "Known Name AKA Other Name S01E02.mkv",
            "Known Name (Other Name) - S01E02.mkv",
            "Known Name: Subtitle - S01E02.mkv",
            "Known Name US - S01E02.mkv",
            "[Grp] Known Name - Other Name - S01E02 [1080p].mkv",
        ] {
            let draft = plan_episode_pack_member(
                &title,
                Path::new(""),
                Path::new(filename),
                &catalog,
                None,
                None,
                Some(&pack),
            );
            let PlannedMemberDraft::Resolved(episodes) = draft else {
                panic!("{filename}: {draft:?}");
            };
            assert_eq!(
                episodes
                    .iter()
                    .map(|episode| episode.id.as_str())
                    .collect::<Vec<_>>(),
                vec!["ep-2"],
                "{filename}"
            );
        }
    }

    #[test]
    fn tracker_episode_range_pack_preserves_declared_membership() {
        let mut title = scene_pack_title();
        title.name = "Пример шоу".into();
        title.aliases.clear();
        title.tagged_aliases.clear();
        let catalog: Vec<_> = (1..=13)
            .map(|n| catalog_episode(&format!("ep-{n}"), n, n))
            .collect();
        let release = "Пример шоу  - S1E1-13 - 2026  Sub 4K, HEVC, SDR WEBDL 2160p";
        let parsed = parse_import_release_for_title(release, &title);
        let evidence = episode_scoped_pack_evidence(release);
        let verification = verified_episode_pack(
            &evidence,
            &title,
            &catalog,
            None,
            Some(&HashSet::from(["ep-1".into()])),
            None,
        );
        let EpisodePackVerification::Verified(pack) = verification else {
            panic!("declared episode range should verify; parsed={parsed:?}");
        };
        assert_eq!(
            catalog
                .iter()
                .filter(|episode| pack.vouches_for(episode))
                .count(),
            13
        );
        assert!(!pack.vouches_for(&catalog_episode("outside-pack", 14, 14)));
        for n in 1..=13 {
            let member = format!("/downloads/Пример шоу.S01E{n:02}.mkv");
            let draft = plan_episode_pack_member(
                &title,
                Path::new("/downloads"),
                Path::new(&member),
                &catalog,
                None,
                None,
                Some(&pack),
            );
            let PlannedEpisodeMemberDisposition::Import { episodes } =
                finalize_pack_member_disposition(draft, &pack)
            else {
                panic!("declared member should import: {member}");
            };
            assert_eq!(episodes.len(), 1);
            assert_eq!(episodes[0].id, format!("ep-{n}"));
        }
    }

    #[test]
    fn issue_393_verified_pack_scope_is_bounded_by_release_not_initiating_episode() {
        let title = scene_pack_title();
        let catalog: Vec<_> = (1..=4)
            .map(|n| catalog_episode(&format!("ep-{n}"), n, n))
            .collect();
        for (release, expected) in [
            (
                "Quiet.Meridian.S01.1080p.WEB-DL",
                vec!["ep-1", "ep-2", "ep-3", "ep-4"],
            ),
            (
                "Quiet.Meridian.S01E01-E02.1080p.WEB-DL",
                vec!["ep-1", "ep-2"],
            ),
        ] {
            let evidence = episode_scoped_pack_evidence(release);
            let EpisodePackVerification::Verified(pack) = verified_episode_pack(
                &evidence,
                &title,
                &catalog,
                None,
                Some(&HashSet::from(["ep-1".into()])),
                None,
            ) else {
                panic!("pack should verify: {release}");
            };
            assert_eq!(
                catalog
                    .iter()
                    .filter(|episode| pack.vouches_for(episode))
                    .map(|episode| episode.id.as_str())
                    .collect::<Vec<_>>(),
                expected,
                "{release}",
            );
        }
        for release in [
            "Quiet.Meridian.Extra.S01.1080p.WEB-DL",
            "Quiet.Meridian.S02.1080p.WEB-DL",
            "Quiet.Meridian.S01E02-E04.1080p.WEB-DL",
            "Quiet.Meridian.S01-S02.1080p.WEB-DL",
            "Quiet.Meridian.Complete.Series.1080p.WEB-DL",
            "Quiet Meridian (Season 1 | Part 02) 1080p WEB-DL",
        ] {
            assert!(
                !matches!(
                    verified_episode_pack(
                        &episode_scoped_pack_evidence(release),
                        &title,
                        &catalog,
                        None,
                        None,
                        None
                    ),
                    EpisodePackVerification::Verified(_)
                ),
                "{release}"
            );
        }
        assert!(matches!(
            verified_episode_pack(
                &episode_scoped_pack_evidence("Quiet.Meridian.S01E01.1080p.WEB-DL"),
                &title,
                &catalog,
                None,
                None,
                None
            ),
            EpisodePackVerification::NotPack
        ));
    }

    #[test]
    fn issue_394_leading_numbers_require_exact_identity_and_single_catalog_scope() {
        let mut title = scene_pack_title();
        title.aliases.push("Second Horizon".into());
        let catalog = vec![
            catalog_episode("ep-1", 1, 1),
            catalog_episode("ep-4", 4, 4),
            catalog_episode("ep-40", 40, 40),
        ];
        let pack = declared_season_pack(Some(1));
        let root = Path::new("");
        for (filename, id) in [
            ("01. Quiet Meridian.2026.WEB-DL 1080p.Files-x.mkv", "ep-1"),
            ("04. Quiet.Meridian.2026.WEB-DL.1080p.mkv", "ep-4"),
            ("04. Second Horizon.2026.WEB-DL.1080p.mkv", "ep-4"),
            ("01 - Quiet Meridian.mkv", "ep-1"),
            ("01 [A] - Quiet Meridian.mkv", "ep-1"),
            ("04 v2 - Second Horizon.mkv", "ep-4"),
            ("04_Quiet Meridian.mkv", "ep-4"),
            ("04   Quiet Meridian.mkv", "ep-4"),
            ("01.Quiet Meridian.mkv", "ep-1"),
            ("01. Quiet Meridian.2026.WEB-DL.1080p.HDR.mkv", "ep-1"),
            ("01. Quiet Meridian (2026) WEB-DL 1080p.mkv", "ep-1"),
        ] {
            assert_eq!(
                leading_numbered_pack_episode(&title, &pack, root, Path::new(filename), &catalog)
                    .map(|episode| episode.id),
                Some(id.into()),
                "{filename}"
            );
        }
        for filename in [
            "01. Quiet Meridian Extra.2026.WEB-DL 1080p.Files-x.mkv",
            "01. Other Title.2026.WEB-DL 1080p.Files-x.mkv",
            "2026. Quiet Meridian.2026.WEB-DL 1080p.Files-x.mkv",
            "720. Quiet Meridian.2026.WEB-DL 1080p.Files-x.mkv",
            "02. Quiet Meridian.2026.WEB-DL 1080p.Files-x.mkv",
            "01-04. Quiet Meridian.2026.WEB-DL 1080p.Files-x.mkv",
            "01. Quiet Meridian.2026.WEB-DL 1080p.02.mkv",
            "01. Quiet Meridian.2026.WEB-DL 1080p.Ep02.mkv",
            "01. Quiet Meridian.S01E02.2026.WEB-DL 1080p.mkv",
            "01 - Song Title.mkv",
            "40 [B] - Song Title.mkv",
            "01. Quiet Meridian \u{043f}\u{0435}\u{0441}\u{043d}\u{044f}.mkv",
            "01. Quiet Meridian.2026.WEB-DL.1080p \u{043f}\u{0435}\u{0441}\u{043d}\u{044f}.mkv",
            "01 - Quiet Meridian Returns.mkv",
            "01 - Quiet Meridian.S01.mkv",
            "01 - Quiet Meridian.2026.01.02.mkv",
            "01 - Quiet Meridian.NCOP.mkv",
            "01 [Episode 2] - Quiet Meridian.mkv",
        ] {
            assert!(
                leading_numbered_pack_episode(&title, &pack, root, Path::new(filename), &catalog)
                    .is_none(),
                "{filename}"
            );
        }
        for markers in [
            "S01E01E02",
            "S01E01.E02",
            "S01E01_02",
            "S01E01,02",
            "S01E01\u{2013}02",
            "S01E01.Ep02",
            "S01E01_0002",
        ] {
            let filename = format!("01. Quiet Meridian.{markers}.2026.WEB-DL 1080p.mkv");
            assert!(
                leading_numbered_pack_episode(&title, &pack, root, Path::new(&filename), &catalog)
                    .is_none(),
                "{filename}"
            );
        }
        let filename = Path::new("04. Quiet Meridian.2026.WEB-DL 1080p.Files-x.mkv");
        for invalid_pack in [
            declared_season_pack(None),
            VerifiedEpisodePack {
                allows_leading_numbers: false,
                ..declared_season_pack(Some(1))
            },
            VerifiedEpisodePack {
                declared_seasons: Some(HashSet::from([1, 2])),
                exact_episode_ids: None,
                is_extras_release: false,
                allows_leading_numbers: true,
            },
            VerifiedEpisodePack {
                declared_seasons: Some(HashSet::from([1])),
                exact_episode_ids: Some(HashSet::from(["ep-1".into()])),
                is_extras_release: false,
                allows_leading_numbers: true,
            },
        ] {
            assert!(
                leading_numbered_pack_episode(&title, &invalid_pack, root, filename, &catalog)
                    .is_none()
            );
        }
        let duplicate_catalog = vec![
            catalog_episode("ep-4", 4, 4),
            catalog_episode("duplicate-4", 4, 4),
        ];
        assert!(
            leading_numbered_pack_episode(&title, &pack, root, filename, &duplicate_catalog)
                .is_none()
        );
        let mut second_season_episode = catalog[1].clone();
        second_season_episode.season_number = Some("2".into());
        assert_eq!(
            leading_numbered_pack_episode(
                &title,
                &declared_season_pack(Some(2)),
                root,
                filename,
                &[second_season_episode],
            )
            .and_then(|episode| catalog_episode_season(&episode)),
            Some(2)
        );
        let mut drafts = vec![
            PlannedMemberDraft::Resolved(vec![catalog[1].clone()]),
            PlannedMemberDraft::Resolved(vec![catalog[1].clone()]),
        ];
        hold_duplicate_pack_episode_mappings(&mut drafts);
        assert!(
            drafts
                .iter()
                .all(|draft| matches!(draft, PlannedMemberDraft::Hold { .. }))
        );
    }

    #[test]
    fn issue_394_explicit_episode_identity_precedes_leading_ordinal() {
        let title = scene_pack_title();
        let catalog = vec![
            catalog_episode("ep-1", 1, 1),
            catalog_episode("ep-2", 2, 2),
            catalog_episode("ep-4", 4, 4),
        ];
        let pack = declared_season_pack(Some(1));
        for pack in [None, Some(&pack)] {
            for (file, expected) in [
                ("01. Quiet Meridian.S01E01.1080p.mkv", vec!["ep-1"]),
                ("01. Quiet Meridian.S01E04.1080p.mkv", vec!["ep-4"]),
                (
                    "01. Quiet Meridian.S01E01E02.1080p.mkv",
                    vec!["ep-1", "ep-2"],
                ),
            ] {
                let draft = plan_episode_pack_member(
                    &title,
                    Path::new(""),
                    Path::new(file),
                    &catalog,
                    None,
                    None,
                    pack,
                );
                let PlannedMemberDraft::Resolved(episodes) = &draft else {
                    panic!("explicit identity should resolve: {file}: {draft:?}");
                };
                assert_eq!(
                    episodes
                        .iter()
                        .map(|episode| episode.id.as_str())
                        .collect::<Vec<_>>(),
                    expected,
                    "{file}",
                );
            }
        }
        let draft = plan_episode_pack_member(
            &title,
            Path::new(""),
            Path::new("01 - Quiet Meridian.mkv"),
            &catalog,
            None,
            None,
            Some(&pack),
        );
        assert_matches!(
            &draft, PlannedMemberDraft::Resolved(episodes) if episodes[0].id == "ep-1",
            "{draft:?}"
        );
        for file in [
            "01-04. Quiet Meridian.mkv",
            "Season 1/01-04. Quiet Meridian.mkv",
            "Season 1/01_04. Quiet Meridian.mkv",
            "Season 1/01. Quiet Meridian - 04.mkv",
        ] {
            let mut draft = plan_episode_pack_member(
                &title,
                Path::new(""),
                Path::new(file),
                &catalog,
                None,
                None,
                Some(&pack),
            );
            resolve_ambiguous_pack_numbering(std::slice::from_mut(&mut draft), &catalog, None);
            assert_matches!(
                draft, PlannedMemberDraft::Hold { .. },
                "{file}: {draft:?}"
            );
        }
        let mut complete_catalog = catalog;
        complete_catalog.push(catalog_episode("ep-3", 3, 3));
        let draft = plan_episode_pack_member(
            &title,
            Path::new(""),
            Path::new("Season 1/01-04. Quiet Meridian.mkv"),
            &complete_catalog,
            None,
            None,
            Some(&pack),
        );
        let PlannedMemberDraft::Resolved(episodes) = &draft else {
            panic!("the complete normal range should resolve: {draft:?}");
        };
        assert_eq!(
            episodes
                .iter()
                .map(|episode| episode.id.as_str())
                .collect::<Vec<_>>(),
            ["ep-1", "ep-2", "ep-3", "ep-4"]
        );
    }

    #[test]
    fn issue_394_genuine_anime_absolute_identity_precedes_leading_ordinal() {
        let title = anime_pack_title();
        let catalog = vec![
            catalog_episode("ep-1", 1, 4),
            catalog_episode("ep-4", 4, 40),
        ];
        let pack = declared_season_pack(Some(1));
        let draft = plan_episode_pack_member(
            &title,
            Path::new(""),
            Path::new("04. Quiet Meridian - 04 [1080p].mkv"),
            &catalog,
            None,
            None,
            Some(&pack),
        );
        assert_matches!(
            &draft, PlannedMemberDraft::Resolved(episodes) if episodes.len() == 1 && episodes[0].id == "ep-1",
            "{draft:?}"
        );
    }

    #[test]
    fn issue_567_a_pack_under_an_alias_ending_in_a_number_resolves_every_member() {
        let mut title = anime_pack_title();
        title.aliases = vec!["Harbor Watch 1978".to_string()];
        let catalog: Vec<_> = (1..=26)
            .map(|number| catalog_episode(&format!("ep-{number}"), number, number))
            .collect();
        let pack = declared_season_pack(Some(1));
        for number in 1..=26 {
            let member = format!(
                "/downloads/pack/[Grp] Harbor Watch 1978 - {number:02} [BD 1080p FLAC] [A1B2C3D4].mkv"
            );
            let draft = plan_episode_pack_member(
                &title,
                Path::new("/downloads/pack"),
                Path::new(&member),
                &catalog,
                None,
                None,
                Some(&pack),
            );
            assert_eq!(
                resolved_ids(&draft),
                Some(vec![format!("ep-{number}")]),
                "{member}: {draft:?}"
            );
        }
    }

    #[test]
    fn issue_394_leading_numbers_refuse_auxiliary_ancestors_within_pack_root() {
        let title = scene_pack_title();
        let catalog = vec![catalog_episode("ep-1", 1, 1)];
        let pack = declared_season_pack(Some(1));
        let root = Path::new("/downloads/Extras/pack");
        for folder in [
            "NCED", "ncop", "OP", "ed", "Extras", "Specials", "Bonus", "Menu", "PV", "CM",
        ] {
            for filename in [
                "01 - Quiet Meridian.mkv",
                "01 - Song Title.mkv",
                "40 [B] - Song Title.mkv",
            ] {
                let path = root
                    .join("Season 1")
                    .join(folder)
                    .join("nested")
                    .join(filename);
                assert_matches!(
                    plan_episode_pack_member(
                        &title,
                        root,
                        &path,
                        &catalog,
                        None,
                        None,
                        Some(&pack)
                    ),
                    PlannedMemberDraft::Hold { .. },
                    "{}",
                    path.display()
                );
            }
        }
        let path = root.join("Season 1/01 - Quiet Meridian.mkv");
        assert_matches!(
            plan_episode_pack_member(&title, root, &path, &catalog, None, None, Some(&pack)),
            PlannedMemberDraft::Resolved(_)
        );
        let conflicting = root.join("Season 2/01 - Quiet Meridian.mkv");
        assert_matches!(
            plan_episode_pack_member(
                &title,
                root,
                &conflicting,
                &catalog,
                None,
                None,
                Some(&pack)
            ),
            PlannedMemberDraft::Hold { .. }
        );
        assert!(
            leading_numbered_pack_episode(
                &title,
                &pack,
                root,
                Path::new("/other/01 - Quiet Meridian.mkv"),
                &catalog
            )
            .is_none()
        );
    }

    #[test]
    fn issue_393_pack_verification_rejects_another_title_for_every_submission_scope() {
        let title = scene_pack_title();
        let episode = catalog_episode("ep-1", 1, 1);
        for scope in [
            SubmissionScope::Episode {
                episode_id: episode.id.clone(),
            },
            SubmissionScope::EpisodeSet {
                episode_ids: vec![episode.id.clone()],
            },
            SubmissionScope::Collection {
                collection_id: episode.collection_id.clone().unwrap(),
            },
            SubmissionScope::Title,
            SubmissionScope::SeriesMovie {
                series_movie_link_id: "movie-link".into(),
            },
            SubmissionScope::Orphan,
        ] {
            let mut evidence = episode_scoped_pack_evidence("Quiet.Meridian.S01.1080p.WEB-DL");
            if let ReleaseEvidence::ScryerSubmission {
                title_id,
                scope: saved_scope,
                ..
            } = &mut evidence
            {
                *title_id = "another-title".into();
                *saved_scope = scope;
            }
            assert!(matches!(
                verified_episode_pack(
                    &evidence,
                    &title,
                    std::slice::from_ref(&episode),
                    None,
                    None,
                    None
                ),
                EpisodePackVerification::Unresolved
            ));
        }
    }

    fn catalog_episode(id: &str, episode: u32, absolute: u32) -> scryer_domain::Episode {
        scryer_domain::Episode {
            layout: None,
            id: id.to_string(),
            title_id: "title-1".to_string(),
            collection_id: Some("season-1".to_string()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some(episode.to_string()),
            season_number: Some("1".to_string()),
            episode_label: Some(format!("S01E{episode:02}")),
            title: Some(format!("Episode {episode}")),
            air_date: None,
            duration_seconds: None,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: Some(absolute.to_string()),
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: Utc::now(),
        }
    }

    fn hybrid_identity(absolute: u32) -> crate::ParsedEpisodeMetadata {
        crate::ParsedEpisodeMetadata {
            season: Some(1),
            season_numbers: vec![1],
            episode_numbers: vec![1],
            absolute_episode: Some(absolute),
            absolute_episode_numbers: vec![absolute],
            ..Default::default()
        }
    }

    #[test]
    fn agreeing_hybrid_identity_resolves_one_catalog_episode() {
        let catalog = vec![catalog_episode("ep-1", 1, 1), catalog_episode("ep-2", 2, 2)];
        assert_matches!(
            plan_parsed_pack_identity(false, &hybrid_identity(1), MemberAbsoluteSource::Literal, None, &catalog),
            PlannedMemberDraft::Resolved(ref episodes) if episodes.len() == 1 && episodes[0].id == "ep-1"
        );
    }

    #[test]
    fn conflicting_hybrid_identity_is_held() {
        let catalog = vec![catalog_episode("ep-1", 1, 1), catalog_episode("ep-2", 2, 2)];
        assert_matches!(
            plan_parsed_pack_identity(
                false,
                &hybrid_identity(2),
                MemberAbsoluteSource::Literal,
                None,
                &catalog
            ),
            PlannedMemberDraft::Hold {
                reason_code: crate::post_download_gate::EpisodeResolutionReason::MemberIdentityConflict,
                ..
            }
        );
    }

    /// Six standard episodes in season 1, plus a special and an OVA filed in
    /// season 1 that do not count as episodes of the season.
    fn six_episode_season() -> Vec<scryer_domain::Episode> {
        let mut catalog: Vec<_> = (1..=6)
            .map(|episode| catalog_episode(&format!("ep-{episode}"), episode, episode))
            .collect();
        catalog.push(scryer_domain::Episode {
            season_number: Some("0".to_string()),
            ..catalog_episode("special-1", 1, 0)
        });
        catalog.push(scryer_domain::Episode {
            episode_type: scryer_domain::EpisodeType::Ova,
            ..catalog_episode("ova-1", 7, 7)
        });
        catalog
    }

    #[test]
    fn a_single_named_member_of_a_short_pack_gets_the_tight_runtime_limit() {
        let catalog = six_episode_season();
        let counts = RegularSeasonEpisodeCounts::from_catalog(&catalog);
        let first = std::slice::from_ref(&catalog[0]);
        assert!(counts.short_pack_single_episode(true, first, 3));
        assert!(counts.short_pack_single_episode(true, first, 5));
    }

    #[test]
    fn the_wide_runtime_band_stays_outside_a_short_pack_single_named_member() {
        let catalog = six_episode_season();
        let counts = RegularSeasonEpisodeCounts::from_catalog(&catalog);
        let first = std::slice::from_ref(&catalog[0]);
        // Not a pack member.
        assert!(!counts.short_pack_single_episode(false, first, 3));
        // As many videos as the season has standard episodes, or more.
        assert!(!counts.short_pack_single_episode(true, first, 6));
        assert!(!counts.short_pack_single_episode(true, first, 7));
        // Named as two episodes.
        assert!(!counts.short_pack_single_episode(true, &catalog[0..2], 3));
        // A special.
        assert!(!counts.short_pack_single_episode(true, &catalog[6..7], 3));
        // Season counts unknown.
        let unknown = RegularSeasonEpisodeCounts::default();
        assert!(!unknown.short_pack_single_episode(true, first, 3));
    }

    /// A catalog episode whose contiguous absolute differs from its raw one,
    /// which puts the whole catalog on the contiguous scale.
    fn contiguous_catalog_episode(
        id: &str,
        episode: u32,
        raw_absolute: u32,
        contiguous_absolute: i32,
    ) -> scryer_domain::Episode {
        scryer_domain::Episode {
            contiguous_absolute_number: Some(contiguous_absolute),
            ..catalog_episode(id, episode, raw_absolute)
        }
    }

    /// Two episodes the raw scale skips past, so raw runs two ahead of
    /// contiguous from S01E50 on.
    fn contiguous_scaled_catalog() -> Vec<scryer_domain::Episode> {
        (50..=54)
            .map(|episode| {
                contiguous_catalog_episode(
                    &format!("ep-{episode}"),
                    episode,
                    episode + 2,
                    episode as i32,
                )
            })
            .collect()
    }

    fn stamped_identity(episodes: &[u32], absolutes: &[u32]) -> crate::ParsedEpisodeMetadata {
        crate::ParsedEpisodeMetadata {
            season: Some(1),
            season_numbers: vec![1],
            episode_numbers: episodes.to_vec(),
            absolute_episode: absolutes.first().copied(),
            absolute_episode_numbers: absolutes.to_vec(),
            ..Default::default()
        }
    }

    #[test]
    fn a_raw_stamped_member_resolves_on_a_contiguous_scaled_catalog() {
        let catalog = contiguous_scaled_catalog();
        assert_eq!(
            scryer_domain::AbsoluteScale::for_catalog(&catalog),
            scryer_domain::AbsoluteScale::Contiguous
        );

        assert_matches!(
            plan_parsed_pack_identity(true, &stamped_identity(&[51], &[53]), MemberAbsoluteSource::Stamped, None, &catalog),
            PlannedMemberDraft::Resolved(ref episodes)
                if episodes.len() == 1 && episodes[0].id == "ep-51"
        );
        assert_matches!(
            plan_parsed_pack_identity(true, &stamped_identity(&[51, 52], &[53, 54]), MemberAbsoluteSource::Stamped, None, &catalog),
            PlannedMemberDraft::Resolved(ref episodes)
                if episodes.iter().map(|episode| episode.id.as_str()).collect::<Vec<_>>()
                    == ["ep-51", "ep-52"]
        );
    }

    #[test]
    fn a_wrong_stamped_absolute_is_still_held_on_a_contiguous_scaled_catalog() {
        let catalog = contiguous_scaled_catalog();

        // 55 is S01E53's raw absolute, not S01E51's.
        assert_matches!(
            plan_parsed_pack_identity(
                true,
                &stamped_identity(&[51], &[55]),
                MemberAbsoluteSource::Stamped,
                None,
                &catalog
            ),
            PlannedMemberDraft::Hold {
                reason_code: crate::post_download_gate::EpisodeResolutionReason::MemberIdentityConflict,
                ..
            }
        );
    }

    #[test]
    fn a_literal_companion_absolute_agreeing_on_the_contiguous_scale_resolves() {
        let catalog = contiguous_scaled_catalog();

        // 51 is S01E51's contiguous absolute; its raw one is 53.
        assert_matches!(
            plan_parsed_pack_identity(
                true,
                &stamped_identity(&[51], &[51]),
                MemberAbsoluteSource::Literal,
                None,
                &catalog
            ),
            PlannedMemberDraft::Resolved(ref episodes)
                if episodes.len() == 1 && episodes[0].id == "ep-51"
        );
    }

    #[test]
    fn a_literal_companion_absolute_agreeing_on_the_raw_scale_resolves() {
        let catalog = contiguous_scaled_catalog();

        // 53 is S01E51's raw absolute; on the contiguous scale it is S01E53.
        assert_matches!(
            plan_parsed_pack_identity(
                true,
                &stamped_identity(&[51], &[53]),
                MemberAbsoluteSource::Literal,
                None,
                &catalog
            ),
            PlannedMemberDraft::Resolved(ref episodes)
                if episodes.len() == 1 && episodes[0].id == "ep-51"
        );
        assert_matches!(
            plan_parsed_pack_identity(
                true,
                &stamped_identity(&[51, 52], &[53, 54]),
                MemberAbsoluteSource::Literal,
                None,
                &catalog
            ),
            PlannedMemberDraft::Resolved(ref episodes)
                if episodes.iter().map(|episode| episode.id.as_str()).collect::<Vec<_>>()
                    == ["ep-51", "ep-52"]
        );
    }

    #[test]
    fn a_literal_companion_absolute_agreeing_on_neither_scale_is_held() {
        let catalog = contiguous_scaled_catalog();

        // 52 is S01E50 raw and S01E52 contiguous; neither is S01E51.
        assert_matches!(
            plan_parsed_pack_identity(
                true,
                &stamped_identity(&[51], &[52]),
                MemberAbsoluteSource::Literal,
                None,
                &catalog
            ),
            PlannedMemberDraft::Hold {
                reason_code: crate::post_download_gate::EpisodeResolutionReason::MemberIdentityConflict,
                ..
            }
        );
    }

    #[test]
    fn nearest_season_ancestor_accepts_decorated_single_season_folder() {
        let root = Path::new("/census");
        for (folder, expected) in [
            ("Season 03 Archive", 3),
            ("S02 (BD)", 2),
            ("Season 4 - WEB", 4),
        ] {
            let member = root.join("Synthetic Title").join(folder).join("member.mkv");
            assert_eq!(
                nearest_explicit_season_ancestor(root, &member),
                Ok(Some(expected)),
                "{folder}"
            );
        }
    }

    #[test]
    fn season_folder_parser_rejects_episode_multi_season_and_extras_shapes() {
        for folder in ["S01E02", "S01-S02", "Season 01 Extras"] {
            assert_eq!(single_season_folder_number(folder), None, "{folder}");
        }
    }

    #[test]
    fn only_a_season_child_makes_a_folder_title_bearing() {
        let title_folder = Path::new("/census/Census Title");
        let season_folder = title_folder.join("Season 01 Archive");
        let commentary_folder = season_folder.join("Commentary Notes");

        assert!(folder_is_title_container(title_folder, &season_folder));
        assert!(!folder_is_title_container(
            &season_folder,
            &commentary_folder
        ));
    }

    #[test]
    fn date_only_pack_identity_requires_one_catalog_match_or_explicit_part() {
        let mut first = catalog_episode("ep-1", 1, 1);
        first.air_date = Some("2040-01-02".to_string());
        let mut second = catalog_episode("ep-2", 2, 2);
        second.air_date = Some("2040-01-02".to_string());
        let catalog = vec![first, second];
        let date = chrono::NaiveDate::from_ymd_opt(2040, 1, 2).expect("valid census date");
        let date_only = crate::ParsedEpisodeMetadata {
            air_date: Some(date),
            ..Default::default()
        };
        let part_two = crate::ParsedEpisodeMetadata {
            air_date: Some(date),
            daily_part: Some(2),
            ..Default::default()
        };

        assert_matches!(
            plan_parsed_pack_identity(
                false,
                &date_only,
                MemberAbsoluteSource::Literal,
                None,
                &catalog
            ),
            PlannedMemberDraft::Hold {
                reason_code: crate::post_download_gate::EpisodeResolutionReason::EpisodeNotFoundForTitle,
                ..
            }
        );
        assert_matches!(
            plan_parsed_pack_identity(false, &part_two, MemberAbsoluteSource::Literal, None, &catalog),
            PlannedMemberDraft::Resolved(ref episodes) if episodes[0].id == "ep-2"
        );
    }

    // ── community-numbered anime pack members ─────────────────────────────
    //
    // Synthetic four-cour layout: TVDB carries one official season of 60
    // episodes, the community four seasons of 14 / 12 / 10 / 24. Every name is
    // invented.

    fn anime_pack_title() -> scryer_domain::Title {
        scryer_domain::Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-1".to_string(),
            name: "Lantern Verge".to_string(),
            facet: scryer_domain::MediaFacet::Anime,
            library_id: scryer_domain::default_library_id_for_facet(
                &scryer_domain::MediaFacet::Anime,
            ),
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
            monitored: true,
            tags: Vec::new(),
            canonical_tags: Vec::new(),
            external_ids: Vec::new(),
            created_by: None,
            created_at: Utc::now(),
            year: Some(2025),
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
            aliases: Vec::new(),
            tagged_aliases: Vec::new(),
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    fn anime_pack_bridge() -> scryer_domain::AnimeNumberingBridge {
        let mut seasons = Vec::new();
        let mut tvdb_start = 1;
        for (offset, length) in [14, 12, 10, 24].iter().enumerate() {
            let index = i32::try_from(offset).expect("small index") + 1;
            seasons.push(scryer_domain::AnimeCommunitySeason {
                season_number: None,
                display_title: None,
                index,
                anidb_id: None,
                anilist_id: None,
                mal_id: None,
                titles: vec![format!("Lantern Verge Cour {index}")],
                ranges: vec![scryer_domain::AnimeCommunitySeasonRange {
                    community_episode_start: 1,
                    community_episode_end: Some(*length),
                    tvdb_season: 1,
                    tvdb_episode_start: tvdb_start,
                    tvdb_episode_end: Some(tvdb_start + length - 1),
                }],
                absolute_start: Some(tvdb_start),
                contiguous_absolute_start: None,
                episode_count: Some(*length),
            });
            tvdb_start += length;
        }
        scryer_domain::AnimeNumberingBridge {
            source: Default::default(),
            generated_on: "2026-08-30".to_string(),
            corroborating_order: None,
            seasons,
        }
    }

    /// A pack of a later cour arrives named and foldered in community
    /// numbering. Both the file name and its season folder say season 4, so
    /// they agree with each other and disagree with the catalog; the member has
    /// to land on the official episode the bridge points at, not be held.
    #[test]
    fn a_community_numbered_anime_pack_member_lands_on_the_official_episode() {
        let title = anime_pack_title();
        let catalog: Vec<_> = (1..=60u32)
            .map(|number| catalog_episode(&format!("ep-{number}"), number, number))
            .collect();
        let bridge = anime_pack_bridge();
        let root = Path::new("/downloads/Lantern Verge S04 1080p WEB-DL-FIXTUREGRP");
        let member = root
            .join("Season 04")
            .join("Lantern Verge - S04E20 - 1080p WEB-DL-FIXTUREGRP.mkv");

        // Community S04E20 is official S01E56 (cour 4 starts at official 37).
        assert_matches!(
            plan_episode_pack_member(&title, root, &member, &catalog, Some(&bridge), None, None),
            PlannedMemberDraft::Resolved(ref episodes)
                if episodes.len() == 1 && episodes[0].id == "ep-56"
        );

        // Without a bridge the member is unresolvable, exactly as today.
        assert!(!matches!(
            plan_episode_pack_member(&title, root, &member, &catalog, None, None, None),
            PlannedMemberDraft::Resolved(_)
        ));
    }

    /// An ordinary series whose TVDB alternate order runs one ahead of the
    /// official order the catalog follows, and which the operator has NOT
    /// pinned to that order.
    fn unpinned_alternate_order_bridge() -> scryer_domain::AnimeNumberingBridge {
        scryer_domain::AnimeNumberingBridge {
            source: scryer_domain::NumberingBridgeSource::TvdbAlternate,
            generated_on: "alternate".to_string(),
            corroborating_order: Some("alternate".to_string()),
            seasons: vec![scryer_domain::AnimeCommunitySeason {
                season_number: None,
                display_title: None,
                index: 1,
                anidb_id: None,
                anilist_id: None,
                mal_id: None,
                titles: Vec::new(),
                ranges: vec![scryer_domain::AnimeCommunitySeasonRange {
                    community_episode_start: 2,
                    community_episode_end: Some(60),
                    tvdb_season: 1,
                    tvdb_episode_start: 1,
                    tvdb_episode_end: Some(59),
                }],
                absolute_start: None,
                contiguous_absolute_start: None,
                episode_count: None,
            }],
        }
    }

    /// The regression guard for the veto. Most series have a TVDB dvd or
    /// alternate order that differs from the official one, and most of their
    /// releases are plainly official-numbered with no episode title to tell the
    /// two readings apart. Such a member must import on its literal numbering —
    /// never be held as ambiguous, which is what an uncorroborated alternate
    /// reading would have caused.
    #[test]
    fn a_plain_official_member_of_an_alternate_bridged_series_is_not_held() {
        let mut title = anime_pack_title();
        title.facet = scryer_domain::MediaFacet::Series;
        let catalog: Vec<_> = (1..=60u32)
            .map(|number| catalog_episode(&format!("ep-{number}"), number, number))
            .collect();
        let bridge = unpinned_alternate_order_bridge();
        let root = Path::new("/downloads/Lantern Verge S01 1080p WEB-DL-FIXTUREGRP");
        let member = root
            .join("Season 01")
            .join("Lantern Verge - S01E05 - 1080p WEB-DL-FIXTUREGRP.mkv");

        let planned =
            plan_episode_pack_member(&title, root, &member, &catalog, Some(&bridge), None, None);
        match planned {
            PlannedMemberDraft::Resolved(ref episodes) => {
                assert_eq!(episodes.len(), 1);
                assert_eq!(episodes[0].id, "ep-5", "the literal reading must stand");
            }
            _ => panic!("an official-numbered member must not be held or skipped"),
        }
        // And the bridge changed nothing: the answer matches the no-bridge one.
        assert_matches!(
            plan_episode_pack_member(&title, root, &member, &catalog, None, None, None),
            PlannedMemberDraft::Resolved(ref episodes)
                if episodes.len() == 1 && episodes[0].id == "ep-5"
        );
    }

    fn catalog_episode_in_season(
        id: &str,
        season: u32,
        episode: u32,
        absolute: u32,
    ) -> scryer_domain::Episode {
        let mut catalog = catalog_episode(id, episode, absolute);
        catalog.collection_id = Some(format!("season-{season}"));
        catalog.season_number = Some(season.to_string());
        catalog.episode_label = Some(format!("S{season:02}E{episode:02}"));
        catalog
    }

    /// TVDB seasons 2 and 3 of twelve, weekly from 2019-01-06 and 2023-04-02,
    /// with community cour 3 mapping onto TVDB season 2: `S03E05` is both the
    /// literal S3E5 and community cour 3 episode 5 (TVDB S2E5, aired
    /// 2019-02-03).
    fn contested_pack_catalog_and_bridge() -> (
        Vec<scryer_domain::Episode>,
        scryer_domain::AnimeNumberingBridge,
    ) {
        let mut catalog = Vec::new();
        for (season, first_aired) in [
            (
                2u32,
                chrono::NaiveDate::from_ymd_opt(2019, 1, 6).expect("date"),
            ),
            (
                3u32,
                chrono::NaiveDate::from_ymd_opt(2023, 4, 2).expect("date"),
            ),
        ] {
            for number in 1..=12u32 {
                let mut row = catalog_episode_in_season(
                    &format!("s{season}-e{number}"),
                    season,
                    number,
                    (season - 2) * 12 + number,
                );
                row.air_date = Some(
                    (first_aired + chrono::Duration::days(i64::from(number - 1) * 7))
                        .format("%Y-%m-%d")
                        .to_string(),
                );
                catalog.push(row);
            }
        }
        let bridge = scryer_domain::AnimeNumberingBridge {
            source: Default::default(),
            generated_on: "2026-10-23".to_string(),
            corroborating_order: None,
            seasons: vec![scryer_domain::AnimeCommunitySeason {
                season_number: None,
                display_title: None,
                index: 3,
                anidb_id: None,
                anilist_id: None,
                mal_id: None,
                titles: vec!["Lantern Verge Cour 3".to_string()],
                ranges: vec![scryer_domain::AnimeCommunitySeasonRange {
                    community_episode_start: 1,
                    community_episode_end: Some(12),
                    tvdb_season: 2,
                    tvdb_episode_start: 1,
                    tvdb_episode_end: Some(12),
                }],
                absolute_start: None,
                contiguous_absolute_start: None,
                episode_count: Some(12),
            }],
        };
        (catalog, bridge)
    }

    /// The pack lane hands its reference date to the numbering resolver: with
    /// no date the contested member keeps its literal episode and is not held,
    /// and with a completion date near the community target's air date the
    /// community reading is corroborated.
    #[test]
    fn a_pack_members_reference_date_reaches_the_numbering_resolver() {
        let title = anime_pack_title();
        let (catalog, bridge) = contested_pack_catalog_and_bridge();
        let root = Path::new("/downloads/Lantern Verge Batch 1080p WEB-DL-FIXTUREGRP");
        let member = root.join("Lantern Verge - S03E05 - 1080p WEB-DL-FIXTUREGRP.mkv");

        assert_matches!(
            plan_episode_pack_member(&title, root, &member, &catalog, Some(&bridge), None, None),
            PlannedMemberDraft::Resolved(ref episodes)
                if episodes.len() == 1 && episodes[0].id == "s3-e5"
        );
        assert_matches!(
            plan_episode_pack_member(
                &title,
                root,
                &member,
                &catalog,
                Some(&bridge),
                chrono::NaiveDate::from_ymd_opt(2019, 2, 5),
                None,
            ),
            PlannedMemberDraft::Resolved(ref episodes)
                if episodes.len() == 1 && episodes[0].id == "s2-e5"
        );
    }

    fn declared_season_pack(season: Option<u32>) -> VerifiedEpisodePack {
        VerifiedEpisodePack {
            declared_seasons: season.map(|season| HashSet::from([season])),
            exact_episode_ids: None,
            is_extras_release: false,
            allows_leading_numbers: true,
        }
    }

    #[test]
    fn translated_cour_pack_verification_intersects_the_acquired_scope() {
        let title = anime_pack_title();
        let bridge = anime_pack_bridge();
        let catalog: Vec<_> = (1..=60)
            .map(|number| catalog_episode(&format!("ep-{number}"), number, number))
            .collect();
        let evidence = ReleaseEvidence::ScryerSubmission {
            title_id: title.id.clone(),
            facet: "anime".to_string(),
            source_title: Some("Lantern Verge S03 Complete 1080p WEB-DL-FIXTUREGRP".to_string()),
            observed_release_name: None,
            release_size_bytes: None,
            release_listing_json: None,
            purpose: crate::DownloadSubmissionPurpose::Standard,
            scope: SubmissionScope::EpisodeSet {
                episode_ids: (28..=35).map(|number| format!("ep-{number}")).collect(),
            },
            profile_slot: scryer_domain::ProfileSlot::main(),
        };
        let EpisodePackVerification::Verified(pack) =
            verified_episode_pack(&evidence, &title, &catalog, Some(&bridge), None, None)
        else {
            panic!("closed cour should verify");
        };
        for episode in &catalog {
            let number: u32 = episode.episode_number.as_ref().unwrap().parse().unwrap();
            assert_eq!(pack.vouches_for(episode), (28..=35).contains(&number));
        }
        assert!(matches!(
            verified_episode_pack(
                &evidence,
                &title,
                &catalog,
                Some(&bridge),
                Some(&HashSet::new()),
                None,
            ),
            EpisodePackVerification::Unresolved
        ));
        let mut special = catalog_episode("special-1", 1, 1);
        special.episode_type = scryer_domain::EpisodeType::Special;
        assert_matches!(
            finalize_pack_member_disposition(PlannedMemberDraft::Resolved(vec![special]), &pack,),
            PlannedEpisodeMemberDisposition::Hold { .. }
        );
    }

    /// A season with an episode of an unknown type is as long as it is with a
    /// standard one there, so its other members are judged alike.
    #[test]
    fn an_unknown_episode_type_leaves_the_season_its_length() {
        let standard: Vec<_> = (1..=3)
            .map(|number| catalog_episode(&format!("ep-{number}"), number, number))
            .collect();
        let mut untyped = standard.clone();
        untyped[2].episode_type = scryer_domain::EpisodeType::Unknown;
        let season = catalog_episode_season(&standard[0]).expect("a numbered season");
        let resolved: HashSet<_> = standard.iter().map(|episode| episode.id.clone()).collect();
        for catalog in [&standard, &untyped] {
            assert_eq!(
                RegularSeasonEpisodeCounts::from_catalog(catalog).by_season,
                HashMap::from([(season, 3)])
            );
            assert!(numbering_candidate_is_proven(
                &resolved,
                &HashSet::new(),
                season,
                catalog,
                None
            ));
        }
    }

    #[test]
    fn a_pack_member_of_an_unknown_episode_type_is_held() {
        let pack = VerifiedEpisodePack {
            declared_seasons: Some(HashSet::from([3])),
            exact_episode_ids: None,
            is_extras_release: false,
            allows_leading_numbers: true,
        };
        let member = |episode_type| {
            let mut episode = catalog_episode_in_season("ep-extra", 3, 27, 27);
            episode.episode_type = episode_type;
            finalize_pack_member_disposition(PlannedMemberDraft::Resolved(vec![episode]), &pack)
        };
        assert_matches!(
            member(scryer_domain::EpisodeType::Special),
            PlannedEpisodeMemberDisposition::Import { .. }
        );
        assert_matches!(
            member(scryer_domain::EpisodeType::Unknown),
            PlannedEpisodeMemberDisposition::Hold {
                reason_code: crate::post_download_gate::EpisodeResolutionReason::EpisodeOutsideDeclaredPackSeasons,
                ..
            }
        );
    }

    #[test]
    fn translated_pack_vouches_only_for_its_exact_catalog_members() {
        let in_scope = catalog_episode_in_season("ep-27", 3, 27, 27);
        let adjacent = catalog_episode_in_season("ep-26", 3, 26, 26);
        let pack = VerifiedEpisodePack {
            declared_seasons: Some(HashSet::from([3])),
            exact_episode_ids: Some(HashSet::from([in_scope.id.clone()])),
            is_extras_release: false,
            allows_leading_numbers: true,
        };

        assert!(pack.vouches_for(&in_scope));
        assert!(!pack.vouches_for(&adjacent));
        assert_matches!(
            finalize_pack_member_disposition(PlannedMemberDraft::Resolved(vec![adjacent]), &pack,),
            PlannedEpisodeMemberDisposition::Hold {
                reason_code: crate::post_download_gate::EpisodeResolutionReason::EpisodeOutsideDeclaredPackSeasons,
                ..
            }
        );
    }

    fn pack_member(file_name: &str) -> PathBuf {
        Path::new("/downloads/Quiet Meridian Season 13").join(file_name)
    }

    /// The series these absolute-lane fixtures belong to. Members are read
    /// with its context first, so the lane needs it.
    fn scene_pack_title() -> scryer_domain::Title {
        scryer_domain::Title {
            name: "Quiet Meridian".to_string(),
            facet: scryer_domain::MediaFacet::Series,
            library_id: scryer_domain::default_library_id_for_facet(
                &scryer_domain::MediaFacet::Series,
            ),
            ..anime_pack_title()
        }
    }

    fn reconciled_absolute_member(
        pack: &VerifiedEpisodePack,
        file_name: &str,
        catalog: &[scryer_domain::Episode],
        expected_episode_ids: Option<&HashSet<String>>,
    ) -> ScopedPackMemberReconciliation {
        reconcile_pack_member_from_absolute_numbering(
            &scene_pack_title(),
            pack,
            &pack_member(file_name),
            catalog,
            expected_episode_ids,
        )
    }

    /// `[GroupTag] Quiet Meridian - 231 ...` parses as a bare absolute with no
    /// season of its own; the declared season is what corroborates the map.
    #[test]
    fn absolute_numbered_pack_member_maps_through_the_catalog_absolute_number() {
        let catalog = vec![
            catalog_episode_in_season("ep-s13e01", 13, 1, 230),
            catalog_episode_in_season("ep-s13e02", 13, 2, 231),
        ];
        let expected = episode_id_set(&catalog);

        assert!(matches!(
            reconciled_absolute_member(
                &declared_season_pack(Some(13)),
                "[GroupTag] Quiet Meridian - 231 [BD][h.264][1080p][FLAC] [ABB6F939].mkv",
                &catalog,
                Some(&expected),
            ),
            ScopedPackMemberReconciliation::Resolved(ref episode_id) if episode_id == "ep-s13e02"
        ));
    }

    /// A bare `E###` token is only readable as an inferred season 1, which the
    /// catalog contradicts; the declared season resolves the misparse.
    #[test]
    fn bare_episode_token_pack_member_remaps_onto_the_declared_season() {
        let catalog = vec![
            catalog_episode_in_season("ep-s13e01", 13, 1, 230),
            catalog_episode_in_season("ep-s13e02", 13, 2, 231),
        ];
        let expected = episode_id_set(&catalog);

        assert!(matches!(
            reconciled_absolute_member(
                &declared_season_pack(Some(13)),
                "E230.mkv",
                &catalog,
                Some(&expected),
            ),
            ScopedPackMemberReconciliation::Resolved(ref episode_id) if episode_id == "ep-s13e01"
        ));
    }

    #[test]
    fn a_catalogued_season_episode_is_never_reread_as_an_absolute() {
        let catalog = vec![
            catalog_episode_in_season("ep-s01e05", 1, 5, 5),
            catalog_episode_in_season("ep-s13e01", 13, 1, 230),
        ];
        let expected = episode_id_set(&catalog);

        assert!(matches!(
            reconciled_absolute_member(
                &declared_season_pack(Some(1)),
                "Quiet.Meridian.S01E05.1080p.WEB-DL.x264-GroupTag.mkv",
                &catalog,
                Some(&expected),
            ),
            ScopedPackMemberReconciliation::Unresolved
        ));
    }

    #[test]
    fn an_absolute_outside_the_declared_season_is_left_unresolved() {
        let catalog = vec![catalog_episode_in_season("ep-s12e24", 12, 24, 231)];
        let expected = episode_id_set(&catalog);

        assert!(matches!(
            reconciled_absolute_member(
                &declared_season_pack(Some(13)),
                "[GroupTag] Quiet Meridian - 231 [BD][h.264][1080p][FLAC] [ABB6F939].mkv",
                &catalog,
                Some(&expected),
            ),
            ScopedPackMemberReconciliation::Unresolved
        ));
    }

    #[test]
    fn a_shared_absolute_number_is_left_unresolved() {
        let catalog = vec![
            catalog_episode_in_season("ep-s13e01", 13, 1, 230),
            catalog_episode_in_season("ep-s13e02", 13, 2, 230),
        ];
        let expected = episode_id_set(&catalog);

        assert!(matches!(
            reconciled_absolute_member(
                &declared_season_pack(Some(13)),
                "E230.mkv",
                &catalog,
                Some(&expected),
            ),
            ScopedPackMemberReconciliation::Unresolved
        ));
    }

    /// Without a declared season nothing corroborates rereading `E230` as an
    /// absolute, so the misparse lane stays shut.
    #[test]
    fn a_bare_episode_token_needs_a_declared_season() {
        let catalog = vec![catalog_episode_in_season("ep-s13e01", 13, 1, 230)];

        assert!(matches!(
            reconciled_absolute_member(&declared_season_pack(None), "E230.mkv", &catalog, None),
            ScopedPackMemberReconciliation::Unresolved
        ));
        assert!(matches!(
            reconciled_absolute_member(
                &declared_season_pack(None),
                "[GroupTag] Quiet Meridian - 230 [BD][h.264][1080p][FLAC] [ABB6F939].mkv",
                &catalog,
                None,
            ),
            ScopedPackMemberReconciliation::Resolved(ref episode_id) if episode_id == "ep-s13e01"
        ));
    }
}
