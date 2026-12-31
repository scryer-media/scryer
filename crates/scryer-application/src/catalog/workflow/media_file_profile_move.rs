//! An operator keeps one media file under another quality profile of its
//! title.
//!
//! The file's quality profile and roles change in one store transaction, then
//! the file is renamed on disk to the name it renders under its new profile,
//! through the library renamer. If the rename cannot happen, the rows go back
//! as they were, except that the file comes back additional where the profile
//! it left gained a primary file meanwhile. Nothing is deleted, replaced, promoted or demoted:
//! the file arrives primary only where its new profile has no primary file,
//! and the profile it leaves keeps whatever else it holds.

use super::*;
use crate::library_rename::{ReassignedFileRename, RenameReason};
use crate::media_file_profile_move_refusal as refusal;
use crate::{
    MediaFileProfileMove, MediaFileProfileMoveOutcome, MediaFileProfileMoveRequest,
    MediaFileProfileRestore, MoveMediaFileProfileResult, RefusalFact,
};
use scryer_domain::{EffectiveProfileSlot, ProfileSlot, ProfileSlotPlacement};

impl AppUseCase {
    /// Keep one media file under `profile_slot`, one of its title's quality
    /// profiles, and rename it to match.
    pub async fn move_media_file_to_quality_profile(
        &self,
        actor: &User,
        file_id: &str,
        profile_slot: ProfileSlot,
    ) -> AppResult<MoveMediaFileProfileResult> {
        let media_file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::MediaFileNotFound,
                    format!("media file {file_id}"),
                )
            })?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&media_file.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", media_file.title_id),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        self.ensure_facet_enabled(&title.facet, "Moving a file to another quality profile")
            .await?;
        let file_facts = || {
            vec![
                RefusalFact::new(refusal::MEDIA_FILE_ID_FACT, media_file.id.clone()),
                RefusalFact::new(refusal::PROFILE_SLOT_FACT, profile_slot.as_str()),
            ]
        };
        if media_file.profile_slot == profile_slot {
            return Err(AppError::validation_refused_with_facts(
                refusal::MediaFileProfileMoveRefusal::SameProfile,
                "the file is already kept for this quality profile",
                file_facts(),
            ));
        }

        let title_slots = self
            .services
            .library
            .quality_profile_slots
            .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
            .await?
            .remove(&title.id)
            .unwrap_or_default();
        if !profile_slot.is_main()
            && !title_slots
                .iter()
                .any(|slot| slot.profile_slot() == profile_slot)
        {
            return Err(AppError::validation_refused_with_facts(
                refusal::MediaFileProfileMoveRefusal::ProfileNotOnTitle,
                "the title does not keep files for this quality profile",
                file_facts(),
            ));
        }
        // Both profiles have to keep their files in the title's folder: a
        // second root folder would make this a move between roots.
        if title_slots.iter().any(|slot| {
            matches!(
                slot,
                EffectiveProfileSlot::Added {
                    profile_slot: added,
                    placement: ProfileSlotPlacement::SecondRoot,
                    ..
                } if *added == profile_slot || *added == media_file.profile_slot
            )
        }) {
            return Err(AppError::validation_refused_with_facts(
                refusal::MediaFileProfileMoveRefusal::SecondRootUnsupported,
                "files cannot move to or from a quality profile kept under another root folder yet",
                file_facts(),
            ));
        }
        if crate::import_workflow::film_link::linked_pair_for_file(self, &title, &media_file)
            .await?
            .is_some()
        {
            return Err(AppError::validation_refused_with_facts(
                refusal::MediaFileProfileMoveRefusal::SharedFilmFile,
                "the file is shared with the same film on another title; it stays with its main quality profile",
                file_facts(),
            ));
        }

        // The file's profile, roles and path change together; a location
        // operation or a deletion of the same file must not run underneath.
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::MEDIA_FILE_PROFILE_MOVE_ENTRY,
                &title.id,
            )
            .await?;
        let _file_guard = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire(&format!("media-file:{file_id}"))
            .await
            .ok_or_else(|| {
                AppError::LocationOperationBusy(format!(
                    "another operation is already changing media file {file_id}"
                ))
            })?;
        // Whether a file arrives primary depends on the title's other files
        // of the same profile; two moves into one profile wait their turn.
        let _title_guard = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire(&format!("media-file-profile-move:{}", title.id))
            .await
            .ok_or_else(|| {
                AppError::LocationOperationBusy(format!(
                    "another operation is already moving files of title {} between quality profiles",
                    title.id
                ))
            })?;
        // Read before the rows change: a failed read must leave the file
        // where it was rather than moved with nothing to restore it.
        let rename_enabled = self.resolve_rename_enabled(&title.facet).await?;

        let outcome = self
            .services
            .library
            .media_files
            .move_media_file_profile_slot(&MediaFileProfileMoveRequest {
                file_id: media_file.id.clone(),
                title_id: title.id.clone(),
                from_profile_slot: media_file.profile_slot.clone(),
                to_profile_slot: profile_slot.clone(),
            })
            .await?;
        let moved = match outcome {
            MediaFileProfileMoveOutcome::Moved(moved) => moved,
            MediaFileProfileMoveOutcome::Stale => {
                return Err(AppError::validation_refused_with_facts(
                    refusal::MediaFileProfileMoveRefusal::FileChanged,
                    "the file changed while it was being moved; nothing was moved",
                    file_facts(),
                ));
            }
        };

        // With the renamer off the file keeps its name, as an import would.
        // A file the renamer does not name, such as a film's additional file,
        // keeps it too.
        let rename = if rename_enabled {
            match self
                .rename_file_moved_to_quality_profile(actor, &title, &media_file.id)
                .await
            {
                Ok(ReassignedFileRename::Refused { reason_code, .. })
                    if reason_code.is(RenameReason::NotPlanned) =>
                {
                    ReassignedFileRename::Placed {
                        previous_path: media_file.file_path.clone(),
                        file_path: media_file.file_path.clone(),
                    }
                }
                Ok(rename) => rename,
                Err(error) => ReassignedFileRename::Failed {
                    reason_code: RenameReason::PlanFailed.into(),
                    message: error.to_string(),
                },
            }
        } else {
            ReassignedFileRename::Placed {
                previous_path: media_file.file_path.clone(),
                file_path: media_file.file_path.clone(),
            }
        };
        let (previous_path, file_path) = match rename {
            ReassignedFileRename::Placed {
                previous_path,
                file_path,
            } => (previous_path, file_path),
            refused_or_failed => {
                let restore = self.restore_media_file_profile_move(&moved).await?;
                let mut facts = file_facts();
                if restore.returned_as_additional {
                    facts.push(RefusalFact::new(
                        refusal::RETURNED_AS_ADDITIONAL_FACT,
                        "true",
                    ));
                }
                return Err(profile_move_rename_refusal(refused_or_failed, facts));
            }
        };

        let file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(&media_file.id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::MediaFileNotFound,
                    format!("media file {file_id}"),
                )
            })?;
        self.settle_profile_move_scopes(&title, &moved).await;
        if promotes_an_episode_primary(&moved) {
            // An episode gained its primary file here: its still may need
            // keeping.
            self.request_episode_masters_for_titles(std::slice::from_ref(&title.id));
        }
        self.emit_title_updated_activity(actor, &title).await;
        // The profile the file left may be missing it now; the acquisition
        // loop re-reads availability from the files and links.
        self.sync_title_for_immediate_acquisition(&title).await;
        info!(
            file_id = %file.id,
            title_id = %title.id,
            from_profile_slot = %moved.from_profile_slot,
            to_profile_slot = %moved.to_profile_slot,
            previous_path = %previous_path,
            file_path = %file_path,
            "media file moved to another quality profile"
        );

        Ok(MoveMediaFileProfileResult {
            file,
            previous_path,
            previous_profile_slot: moved.from_profile_slot.clone(),
            arrived_as_primary: moved.is_primary(),
            left_primary: moved.was_primary(),
        })
    }

    /// Put the rows back after the rename could not place the file. A
    /// failure here leaves the file under a profile whose name it does not
    /// carry, so it is logged loudly and surfaced as the request's error.
    async fn restore_media_file_profile_move(
        &self,
        moved: &MediaFileProfileMove,
    ) -> AppResult<MediaFileProfileRestore> {
        match self
            .services
            .library
            .media_files
            .restore_media_file_profile_slot(moved)
            .await
        {
            Ok(restore) => {
                if restore.returned_as_additional {
                    tracing::warn!(
                        file_id = %moved.file_id,
                        profile_slot = %moved.from_profile_slot,
                        "a file whose move rename failed came back additional: its quality profile gained a primary file meanwhile"
                    );
                }
                Ok(restore)
            }
            Err(error) => {
                tracing::error!(
                    file_id = %moved.file_id,
                    error = %error,
                    "could not restore the quality profile of a file whose move rename failed"
                );
                Err(error)
            }
        }
    }

    /// The new profile's scopes the file now serves as primary are covered:
    /// their wanted rows complete without a landed import. The old profile's
    /// scopes it served as primary have no file now. Search coverage of both
    /// describes searches made before the move, so it is forgotten.
    async fn settle_profile_move_scopes(&self, title: &Title, moved: &MediaFileProfileMove) {
        let covered = profile_move_primary_scopes(moved.role, &moved.links, moved);
        let left = profile_move_primary_scopes(moved.previous_role, &moved.previous_links, moved);
        if covered.is_empty() && left.is_empty() {
            return;
        }

        let to = &moved.to_profile_slot;
        let mut covered_episode_ids = Vec::new();
        for scope in &covered {
            match scope {
                SubmissionScope::Episode { episode_id } => {
                    covered_episode_ids.push(episode_id.clone());
                }
                SubmissionScope::SeriesMovie {
                    series_movie_link_id,
                } => {
                    crate::import_workflow::mark_wanted_completed_for_series_movie_link_in_slot(
                        self,
                        &title.id,
                        series_movie_link_id,
                        to,
                        false,
                    )
                    .await;
                }
                _ => {
                    crate::import_workflow::mark_wanted_completed_in_slot(
                        self, &title.id, None, to, false,
                    )
                    .await;
                }
            }
        }
        if !covered_episode_ids.is_empty()
            && let Err(error) = self
                .services
                .workflow
                .acquisition_scope_states
                .complete_acquisition_scopes_for_episodes_in_slot(
                    &title.id,
                    &covered_episode_ids,
                    to,
                    Some(&chrono::Utc::now().to_rfc3339()),
                    false,
                )
                .await
        {
            tracing::warn!(
                title_id = %title.id,
                profile_slot = %to,
                error = %error,
                "failed to complete the wanted episodes a file moved to another quality profile covers"
            );
        }

        let coverage_keys = covered
            .iter()
            .map(|scope| (scope, to))
            .chain(left.iter().map(|scope| (scope, &moved.from_profile_slot)))
            .filter_map(|(scope, profile_slot)| {
                crate::acquisition::convergence::convergence_scope_key(scope, &title.id)
                    .map(|scope_key| profile_slot.scope_key(&scope_key))
            })
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        self.prune_scope_keys_coverage(&coverage_keys).await;
        self.runtime.acquisition.target_cache.mark_title(&title.id);
        self.runtime.acquisition.acquisition_wake.notify_one();
    }
}

/// The scopes a file served as primary, given its own role and its episode
/// links on one side of a move.
fn profile_move_primary_scopes(
    role: crate::MediaFileRole,
    links: &[crate::FileEpisodeLinkRecord],
    moved: &MediaFileProfileMove,
) -> Vec<SubmissionScope> {
    if !links.is_empty() {
        return links
            .iter()
            .filter(|link| link.role.is_primary())
            .map(|link| SubmissionScope::Episode {
                episode_id: link.episode_id.clone(),
            })
            .collect();
    }
    if !role.is_primary() {
        return Vec::new();
    }
    if moved.series_movie_link_ids.is_empty() {
        return vec![SubmissionScope::Title];
    }
    moved
        .series_movie_link_ids
        .iter()
        .map(|series_movie_link_id| SubmissionScope::SeriesMovie {
            series_movie_link_id: series_movie_link_id.clone(),
        })
        .collect()
}

/// Whether the move made the file primary for an episode it did not serve
/// as primary before.
fn promotes_an_episode_primary(moved: &MediaFileProfileMove) -> bool {
    moved.links.iter().any(|link| {
        link.role.is_primary()
            && !moved
                .previous_links
                .iter()
                .any(|before| before.episode_id == link.episode_id && before.role.is_primary())
    })
}

fn profile_move_rename_refusal(rename: ReassignedFileRename, facts: Vec<RefusalFact>) -> AppError {
    match rename {
        ReassignedFileRename::Placed { .. } => {
            AppError::Repository("a placed profile move rename is not a refusal".into())
        }
        ReassignedFileRename::Refused { occupied: true, .. } => {
            AppError::validation_refused_with_facts(
                refusal::MediaFileProfileMoveRefusal::DestinationOccupied,
                "another file already has the name this quality profile renders; the file was left as it was",
                facts,
            )
        }
        ReassignedFileRename::Refused { reason_code, .. } => {
            let mut facts = facts;
            facts.push(RefusalFact::new(
                refusal::RENAME_REASON_FACT,
                reason_code.code(),
            ));
            AppError::validation_refused_with_facts(
                refusal::MediaFileProfileMoveRefusal::RenameRefused,
                format!(
                    "the file could not be renamed for its new quality profile ({reason_code}); it was left as it was"
                ),
                facts,
            )
        }
        ReassignedFileRename::Failed {
            reason_code,
            message,
        } => {
            let mut facts = facts;
            facts.push(RefusalFact::new(
                refusal::RENAME_REASON_FACT,
                reason_code.code(),
            ));
            AppError::validation_refused_with_facts(
                refusal::MediaFileProfileMoveRefusal::RenameFailed,
                format!("moving the file to its new name failed: {message}; it was left as it was"),
                facts,
            )
        }
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod master_request_tests {
    use super::*;

    fn link(
        episode_id: &str,
        role: crate::MediaFileRole,
        slot: &ProfileSlot,
    ) -> crate::FileEpisodeLinkRecord {
        crate::FileEpisodeLinkRecord {
            file_id: "file-fixture".into(),
            episode_id: episode_id.into(),
            role,
            profile_slot: slot.clone(),
            is_filler: false,
        }
    }

    fn moved(
        previous: Vec<crate::FileEpisodeLinkRecord>,
        now: Vec<crate::FileEpisodeLinkRecord>,
    ) -> MediaFileProfileMove {
        MediaFileProfileMove {
            file_id: "file-fixture".into(),
            from_profile_slot: ProfileSlot::main(),
            to_profile_slot: ProfileSlot::main(),
            previous_role: crate::MediaFileRole::Primary,
            role: crate::MediaFileRole::Primary,
            previous_links: previous,
            links: now,
            series_movie_link_ids: Vec::new(),
        }
    }

    #[test]
    fn only_a_newly_primary_episode_asks_for_masters() {
        use crate::MediaFileRole::{Additional, Primary};
        let slot = ProfileSlot::main();
        // Additional before, primary now: promoted.
        assert!(promotes_an_episode_primary(&moved(
            vec![link("episode-a", Additional, &slot)],
            vec![link("episode-a", Primary, &slot)],
        )));
        // Primary on both sides: the episode already had its file.
        assert!(!promotes_an_episode_primary(&moved(
            vec![link("episode-a", Primary, &slot)],
            vec![link("episode-a", Primary, &slot)],
        )));
        // Arrived additional: nothing promoted.
        assert!(!promotes_an_episode_primary(&moved(
            vec![link("episode-a", Primary, &slot)],
            vec![link("episode-a", Additional, &slot)],
        )));
        // A film file with no episode links promotes no episode.
        assert!(!promotes_an_episode_primary(&moved(Vec::new(), Vec::new())));
    }
}
