use std::collections::HashMap;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use scryer_application::disk::{
    Disk, EntryKind, Parents, PlaceRefusal, ReadBefore, Refused, placement, reason,
};
use scryer_application::stored_paths::stored_path_to_path_buf;
use scryer_application::{
    AppError, AppResult, ImportFilePermissions, LibraryRenamer, RenameApplyItemResult,
    RenameApplyStatus, RenamePlan, RenameReason, RenameWriteAction,
};

pub struct FileSystemLibraryRenamer;

impl Default for FileSystemLibraryRenamer {
    fn default() -> Self {
        Self::new()
    }
}

impl FileSystemLibraryRenamer {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl LibraryRenamer for FileSystemLibraryRenamer {
    /// Reports whether the plan is shaped correctly. Per-file conditions are
    /// deliberately not checked here: they are re-checked immediately before
    /// each move, so one unusable file fails on its own instead of cancelling
    /// every other rename in the plan.
    async fn validate_targets(&self, plan: &RenamePlan) -> AppResult<()> {
        for item in &plan.items {
            if matches!(item.write_action, RenameWriteAction::Move) && item.proposed_path.is_none()
            {
                return Err(AppError::validation_refused(
                    crate::error_reasons::MediaFileReason::RenameTargetPathRequired,
                    "rename target path is required for move actions",
                ));
            }
        }

        Ok(())
    }

    async fn apply_plan(
        &self,
        plan: &RenamePlan,
        permissions: &ImportFilePermissions,
    ) -> AppResult<Vec<RenameApplyItemResult>> {
        // A companion only moves when the media file it belongs to actually
        // moved, so the plan is walked in two passes: primaries first, then
        // companions gated on their primary's outcome. Results are written back
        // into their original plan positions so callers can still pair a result
        // with its item by index (#224).
        let mut slots: Vec<Option<RenameApplyItemResult>> =
            Vec::from_fn(plan.items.len(), |_| None);
        let mut primary_outcomes: HashMap<&str, RenameApplyStatus> = HashMap::new();
        let primary_indexes = plan
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.companion_of.is_none())
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let companion_indexes = plan
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.companion_of.is_some())
            .map(|(index, _)| index)
            .collect::<Vec<_>>();

        for index in primary_indexes.into_iter().chain(companion_indexes) {
            let item = &plan.items[index];
            let mut result = RenameApplyItemResult {
                collection_id: item.collection_id.clone(),
                media_file_id: item.media_file_id.clone(),
                series_movie_link_ids: item.series_movie_link_ids.clone(),
                current_path: item.current_path.clone(),
                proposed_path: item.proposed_path.clone(),
                final_path: None,
                write_action: item.write_action.clone(),
                status: RenameApplyStatus::Skipped,
                reason_code: item.reason_code.clone(),
                error_message: None,
            };

            // The primary's outcome is resolved from the recorded pass-one
            // results, so this holds whichever order the two appear in.
            if let Some(primary) = item.companion_of.as_deref()
                && primary_outcomes.get(primary) != Some(&RenameApplyStatus::Applied)
            {
                result.status = RenameApplyStatus::Skipped;
                result.reason_code = RenameReason::CompanionPrimaryNotApplied.into();
                result.error_message =
                    Some("companion left in place because its media file did not move".to_string());
                slots[index] = Some(result);
                continue;
            }

            match item.write_action {
                RenameWriteAction::Noop => {
                    result.status = RenameApplyStatus::Skipped;
                    result.final_path = item.proposed_path.clone();
                }
                RenameWriteAction::Skip => {
                    result.status = RenameApplyStatus::Skipped;
                }
                RenameWriteAction::Error => {
                    result.status = RenameApplyStatus::Failed;
                }
                RenameWriteAction::Replace => {
                    result.status = RenameApplyStatus::Failed;
                    result.reason_code = RenameReason::ReplaceNotSupported.into();
                    result.error_message = Some("rename replace action is not supported".into());
                }
                RenameWriteAction::Move => {
                    let Some(target) = item.proposed_path.as_deref() else {
                        result.status = RenameApplyStatus::Failed;
                        result.reason_code = RenameReason::MissingTarget.into();
                        result.error_message =
                            Some("rename target path missing for move action".into());
                        if item.companion_of.is_none() {
                            primary_outcomes.insert(&item.current_path, result.status.clone());
                        }
                        slots[index] = Some(result);
                        continue;
                    };

                    // A move whose destination is where another file of the
                    // plan sat runs only once that file has moved away; the
                    // plan lists the occupant first.
                    if let Some(occupant) = item.moves_after.as_deref()
                        && primary_outcomes.get(occupant) != Some(&RenameApplyStatus::Applied)
                    {
                        result.status = RenameApplyStatus::Skipped;
                        result.reason_code = RenameReason::CollisionWithOtherEpisode.into();
                        result.error_message = Some(
                            "left in place because the file at its destination did not move"
                                .to_string(),
                        );
                        if item.companion_of.is_none() {
                            primary_outcomes.insert(&item.current_path, result.status.clone());
                        }
                        slots[index] = Some(result);
                        continue;
                    }

                    // Checked here rather than up front so the window between
                    // the check and the write stays as small as the filesystem
                    // allows, and so a file that cannot move does not cancel
                    // the rest of the plan.
                    let prepared =
                        prepare_move_target(&item.current_path, target, permissions).await;
                    let read = match prepared {
                        Ok(read) => read,
                        Err((reason, message)) => {
                            result.status = RenameApplyStatus::Failed;
                            result.reason_code = reason.into();
                            result.error_message = Some(message);
                            if item.companion_of.is_none() {
                                primary_outcomes.insert(&item.current_path, result.status.clone());
                            }
                            slots[index] = Some(result);
                            continue;
                        }
                    };

                    match move_file(&item.current_path, target, Some(&read)).await {
                        Ok(()) => {
                            // Configured permissions take precedence over
                            // whatever the file carried at its old path.
                            crate::workflow::file_importer::apply_file_permissions_best_effort(
                                &stored_path_to_path_buf(target),
                                permissions,
                            );
                            result.status = RenameApplyStatus::Applied;
                            result.final_path = Some(target.to_string());
                        }
                        Err(err) => {
                            result.status = RenameApplyStatus::Failed;
                            result.reason_code = match err.refused {
                                Refused::LinkNotFollowed => RenameReason::LinkNotFollowed,
                                _ => RenameReason::IoFailed,
                            }
                            .into();
                            result.error_message = Some(err.to_string());
                        }
                    }
                }
            }

            if item.companion_of.is_none() {
                primary_outcomes.insert(&item.current_path, result.status.clone());
            }
            slots[index] = Some(result);
        }

        Ok(slots.into_iter().flatten().collect())
    }

    async fn rollback(
        &self,
        applied_items: &[RenameApplyItemResult],
    ) -> AppResult<Vec<RenameApplyItemResult>> {
        for item in applied_items.iter().rev() {
            if !matches!(item.write_action, RenameWriteAction::Move) {
                continue;
            }

            let Some(final_path) = item.final_path.as_deref() else {
                continue;
            };

            if final_path == item.current_path {
                continue;
            }

            move_file(final_path, &item.current_path, None)
                .await
                .map_err(|err| AppError::Repository(err.to_string()))?;
        }

        Ok(applied_items.to_vec())
    }
}

/// Verifies one file can move and prepares its destination directory,
/// returning a per-item reason code and message when it cannot. What it read
/// of the source, and the folder it made, are handed to the move, which then
/// reads neither again.
async fn prepare_move_target(
    current_path: &str,
    target_path: &str,
    permissions: &ImportFilePermissions,
) -> Result<ReadBefore, (RenameReason, String)> {
    let source = stored_path_to_path_buf(current_path);
    let reading = Disk::process().uncached(&source).await;
    if reading.exists() != Some(true) {
        let absence = reading.describe_absence();
        return Err((
            RenameReason::SourceMissing,
            format!("rename source is unreadable: {current_path}: {absence}"),
        ));
    }
    if reading.is(EntryKind::Directory) {
        return Err((
            RenameReason::SourceNotFile,
            format!("rename source is not a file: {current_path}"),
        ));
    }

    let target = stored_path_to_path_buf(target_path);
    if let Some(parent) = target.parent() {
        // Season and title folders created by a rename get the configured
        // permissions, the way the importer already treats folders it creates
        // and Sonarr treats every folder it makes during a move.
        // The disk service looks at each ancestor off the runtime. A look
        // that does not answer means no folder gets the permissions.
        let created =
            crate::workflow::file_importer::missing_destination_dirs_off_runtime(parent).await;
        let made = Disk::process().create_dir(parent, Parents::Create).await;
        made.map_err(|err| {
            // A title folder still a link keeps the disk's own reason: the
            // rename waits for a library scan or refresh to convert it.
            let code = match err.reason() {
                reason::DISK_LINK_NOT_FOLLOWED => RenameReason::LinkNotFollowed,
                _ => RenameReason::TargetParentUnwritable,
            };
            (code, format!("could not create {err}"))
        })?;
        for directory in &created {
            crate::workflow::file_importer::apply_directory_permissions_best_effort(
                directory,
                permissions,
            );
        }
    }

    if !rename_paths_equivalent(current_path, target_path)
        && !Disk::process()
            .destination_is_free_for(&source, &target)
            .await
    {
        return Err((
            RenameReason::TargetExists,
            format!("rename target already exists: {target_path}"),
        ));
    }

    Ok(ReadBefore::made_folder(&source, reading, &target))
}

async fn move_file(
    source: &str,
    target: &str,
    read: Option<&ReadBefore>,
) -> Result<(), Box<PlaceRefusal>> {
    let (source, target) = (
        stored_path_to_path_buf(source),
        stored_path_to_path_buf(target),
    );
    let disk = Disk::process();
    let policy = placement::library_rename();
    match read {
        Some(read) => disk.place_after_reading(source, target, policy, read).await,
        None => disk.place(source, target, policy).await,
    }
    .map(|_| ())
    .map_err(Box::new)
}

fn rename_paths_equivalent(source: &str, target: &str) -> bool {
    rename_path_key(source) == rename_path_key(target)
}

#[cfg(windows)]
fn rename_path_key(stored_path: &str) -> String {
    lexically_normalize(&stored_path_to_path_buf(stored_path))
        .to_string_lossy()
        .replace('/', "\\")
        .to_lowercase()
}

#[cfg(not(windows))]
fn rename_path_key(stored_path: &str) -> String {
    lexically_normalize(&stored_path_to_path_buf(stored_path))
        .to_string_lossy()
        .into_owned()
}

fn lexically_normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            std::path::Component::RootDir => normalized.push(component.as_os_str()),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            std::path::Component::Normal(segment) => normalized.push(segment),
        }
    }
    normalized
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `rename(2)` replaces the destination silently, so this is the guarantee
    /// that stops a rename from destroying a file that appeared after planning.
    #[tokio::test]
    async fn move_file_refuses_to_replace_an_existing_destination() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let target = dir.path().join("target.mkv");
        std::fs::write(&source, b"source-payload").expect("write source");
        std::fs::write(&target, b"target-payload").expect("write target");

        let error = move_file(&source.to_string_lossy(), &target.to_string_lossy(), None)
            .await
            .expect_err("an occupied destination must not be replaced");
        assert_eq!(
            error.refused,
            scryer_application::disk::Refused::DestinationExists
        );

        assert_eq!(
            std::fs::read(&target).expect("target still present"),
            b"target-payload",
            "the destination must keep its bytes"
        );
        assert_eq!(
            std::fs::read(&source).expect("source still present"),
            b"source-payload",
            "the source must stay put when the move is refused"
        );
    }

    /// On a case-insensitive volume the destination name resolves to the source
    /// file, which is a rename to perform rather than a collision to reject.
    #[tokio::test]
    async fn move_file_performs_a_case_only_rename() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("one piece.mkv");
        let target = dir.path().join("ONE PIECE.mkv");
        std::fs::write(&source, b"payload").expect("write source");

        move_file(&source.to_string_lossy(), &target.to_string_lossy(), None)
            .await
            .expect("case-only rename should succeed");

        assert_eq!(
            std::fs::read(&target).expect("renamed file present"),
            b"payload"
        );
        let names = std::fs::read_dir(dir.path())
            .expect("list dir")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect::<Vec<_>>();
        assert_eq!(names, vec!["ONE PIECE.mkv".to_string()]);
    }

    /// One unusable file used to abort the whole plan, so a single squatting
    /// destination cancelled every other rename in a bulk operation.
    #[tokio::test]
    async fn apply_plan_fails_only_the_item_it_cannot_move() {
        let dir = tempfile::tempdir().expect("tempdir");
        let blocked_source = dir.path().join("blocked.mkv");
        let blocked_target = dir.path().join("blocked-target.mkv");
        let movable_source = dir.path().join("movable.mkv");
        let movable_target = dir.path().join("movable-target.mkv");
        std::fs::write(&blocked_source, b"blocked").expect("write");
        std::fs::write(&blocked_target, b"occupied").expect("write");
        std::fs::write(&movable_source, b"movable").expect("write");

        let item = |current: &std::path::Path, proposed: &std::path::Path| {
            scryer_application::RenamePlanItem {
                collection_id: None,
                media_file_id: None,
                series_movie_link_ids: Vec::new(),
                current_path: current.to_string_lossy().into_owned(),
                proposed_path: Some(proposed.to_string_lossy().into_owned()),
                normalized_filename: None,
                collision: false,
                reason_code: RenameReason::Move.into(),
                write_action: RenameWriteAction::Move,
                source_size_bytes: None,
                source_mtime_unix_ms: None,
                companion_of: None,
                episode_collision: None,
                moves_after: None,
            }
        };
        let plan = RenamePlan {
            facet: scryer_domain::MediaFacet::Movie,
            title_id: None,
            template: String::new(),
            collision_policy: scryer_application::RenameCollisionPolicy::Skip,
            missing_metadata_policy: scryer_application::RenameMissingMetadataPolicy::FallbackTitle,
            fingerprint: String::new(),
            total: 2,
            renamable: 2,
            noop: 0,
            conflicts: 0,
            errors: 0,
            items: vec![
                item(&blocked_source, &blocked_target),
                item(&movable_source, &movable_target),
            ],
            title_folders: Vec::new(),
            folder_repairs: Vec::new(),
            naming_context: Vec::new(),
            layout_checks: Vec::new(),
        };

        let results = FileSystemLibraryRenamer::new()
            .apply_plan(&plan, &ImportFilePermissions::default())
            .await
            .expect("apply should report per-item outcomes");

        assert_eq!(results[0].status, RenameApplyStatus::Failed);
        assert_eq!(results[0].reason_code, RenameReason::TargetExists.into());
        assert_eq!(results[1].status, RenameApplyStatus::Applied);
        assert_eq!(
            std::fs::read(&blocked_target).expect("occupied target intact"),
            b"occupied"
        );
        assert_eq!(
            std::fs::read(&movable_target).expect("the movable file still moved"),
            b"movable"
        );
    }

    fn chained_plan(
        links: &[(&std::path::Path, &std::path::Path, Option<&std::path::Path>)],
    ) -> RenamePlan {
        let items = links
            .iter()
            .map(
                |(current, proposed, moves_after)| scryer_application::RenamePlanItem {
                    collection_id: None,
                    media_file_id: None,
                    series_movie_link_ids: Vec::new(),
                    current_path: current.to_string_lossy().into_owned(),
                    proposed_path: Some(proposed.to_string_lossy().into_owned()),
                    normalized_filename: None,
                    collision: false,
                    reason_code: RenameReason::Move.into(),
                    write_action: RenameWriteAction::Move,
                    source_size_bytes: None,
                    source_mtime_unix_ms: None,
                    companion_of: None,
                    episode_collision: None,
                    moves_after: moves_after.map(|path| path.to_string_lossy().into_owned()),
                },
            )
            .collect::<Vec<_>>();
        RenamePlan {
            facet: scryer_domain::MediaFacet::Anime,
            title_id: None,
            template: String::new(),
            collision_policy: scryer_application::RenameCollisionPolicy::Skip,
            missing_metadata_policy: scryer_application::RenameMissingMetadataPolicy::FallbackTitle,
            fingerprint: String::new(),
            total: items.len(),
            renamable: items.len(),
            noop: 0,
            conflicts: 0,
            errors: 0,
            items,
            title_folders: Vec::new(),
            folder_repairs: Vec::new(),
            naming_context: Vec::new(),
            layout_checks: Vec::new(),
        }
    }

    /// Every entry under `dir`, never followed, with each file's bytes.
    #[cfg(unix)]
    fn tree_of(dir: &std::path::Path) -> Vec<(std::path::PathBuf, Option<Vec<u8>>)> {
        let mut tree = Vec::new();
        let mut pending = vec![dir.to_path_buf()];
        while let Some(folder) = pending.pop() {
            for entry in std::fs::read_dir(&folder).expect("list") {
                let path = entry.expect("entry").path();
                if std::fs::symlink_metadata(&path).expect("kind").is_dir() {
                    pending.push(path.clone());
                    tree.push((path, None));
                } else {
                    tree.push((path.clone(), Some(std::fs::read(&path).expect("bytes"))));
                }
            }
        }
        tree.sort();
        tree
    }

    /// A rename inside a title folder that is still a link below the library
    /// root fails with the link reason and moves nothing through the link;
    /// once the folder is converted the same plan applies.
    #[cfg(unix)]
    #[tokio::test]
    async fn apply_plan_refuses_a_linked_title_folder_until_it_is_converted() {
        let dirs = [(); 2].map(|()| tempfile::tempdir().expect("tempdir"));
        let [root, outside] =
            [0, 1].map(|at| std::fs::canonicalize(dirs[at].path()).expect("resolve"));
        let target = outside.join("store").join("Fixture Film (2026)");
        std::fs::create_dir_all(&target).expect("target");
        std::fs::write(target.join("fixture.film.mkv"), b"fixture film").expect("film");
        let folder = root.join("Fixture Film (2026)");
        std::os::unix::fs::symlink(&target, &folder).expect("link");
        Disk::process().set_volumes([(
            root.clone(),
            scryer_application::disk::VolumeClass::LibraryRoot,
        )]);
        let before = tree_of(&target);
        let current = folder.join("fixture.film.mkv");
        let in_place = folder.join("Fixture Film (2026).mkv");
        let in_season = folder.join("Extras").join("Fixture Film (2026).mkv");

        for proposed in [&in_place, &in_season] {
            let plan = chained_plan(&[(&current, proposed, None)]);
            let results = FileSystemLibraryRenamer::new()
                .apply_plan(&plan, &ImportFilePermissions::default())
                .await
                .expect("per-item outcomes");
            assert_eq!(results[0].status, RenameApplyStatus::Failed);
            assert_eq!(
                results[0].reason_code.code(),
                reason::DISK_LINK_NOT_FOLLOWED
            );
            let message = results[0].error_message.as_deref().unwrap_or_default();
            assert!(message.contains("library scan or refresh"), "{message}");
        }
        assert_eq!(tree_of(&target), before);

        // Converted as a scan does: a real folder holding a link.
        std::fs::remove_file(&folder).expect("unlink");
        std::fs::create_dir(&folder).expect("folder");
        std::os::unix::fs::symlink(target.join("fixture.film.mkv"), &current).expect("file link");
        let plan = chained_plan(&[(&current, &in_place, None)]);
        let results = FileSystemLibraryRenamer::new()
            .apply_plan(&plan, &ImportFilePermissions::default())
            .await
            .expect("per-item outcomes");
        assert_eq!(results[0].status, RenameApplyStatus::Applied);
        assert_eq!(std::fs::read(&in_place).expect("renamed"), b"fixture film");
        assert_eq!(tree_of(&target), before);
    }

    /// Each file moves onto the path the previous link just left, in plan
    /// order, so the whole chain lands in one apply.
    #[tokio::test]
    async fn apply_plan_moves_a_chain_once_each_occupant_has_left() {
        let dir = tempfile::tempdir().expect("tempdir");
        let season = |number: u32| dir.path().join(format!("Season {number}"));
        for number in 1..=3 {
            std::fs::create_dir_all(season(number)).expect("season folder");
        }
        let first = season(1).join("Lantern Harbor - S01E13.mkv");
        let second = season(2).join("Lantern Harbor - S02E01.mkv");
        let third = season(3).join("Lantern Harbor - S03E01.mkv");
        let free = season(4).join("Lantern Harbor - S04E01.mkv");
        std::fs::write(&first, b"first").expect("write");
        std::fs::write(&second, b"second").expect("write");
        std::fs::write(&third, b"third").expect("write");

        let plan = chained_plan(&[
            (&third, &free, None),
            (&second, &third, Some(&third)),
            (&first, &second, Some(&second)),
        ]);
        let results = FileSystemLibraryRenamer::new()
            .apply_plan(&plan, &ImportFilePermissions::default())
            .await
            .expect("apply reports per-item outcomes");

        assert!(
            results
                .iter()
                .all(|result| result.status == RenameApplyStatus::Applied),
            "{results:?}"
        );
        assert_eq!(std::fs::read(&free).expect("third moved"), b"third");
        assert_eq!(std::fs::read(&third).expect("second moved"), b"second");
        assert_eq!(std::fs::read(&second).expect("first moved"), b"first");
        assert!(!first.exists());
    }

    /// When the head of a chain cannot move, nothing behind it runs: every
    /// file stays where it was and nothing is overwritten.
    #[tokio::test]
    async fn apply_plan_leaves_a_chain_in_place_when_its_head_fails() {
        let dir = tempfile::tempdir().expect("tempdir");
        let first = dir.path().join("Lantern Harbor - S01E13.mkv");
        let second = dir.path().join("Lantern Harbor - S02E01.mkv");
        let third = dir.path().join("Lantern Harbor - S03E01.mkv");
        let taken = dir.path().join("Lantern Harbor - S04E01.mkv");
        std::fs::write(&first, b"first").expect("write");
        std::fs::write(&second, b"second").expect("write");
        std::fs::write(&third, b"third").expect("write");
        std::fs::write(&taken, b"untracked").expect("write");

        let plan = chained_plan(&[
            (&third, &taken, None),
            (&second, &third, Some(&third)),
            (&first, &second, Some(&second)),
        ]);
        let results = FileSystemLibraryRenamer::new()
            .apply_plan(&plan, &ImportFilePermissions::default())
            .await
            .expect("apply reports per-item outcomes");

        assert_eq!(results[0].status, RenameApplyStatus::Failed);
        assert_eq!(results[0].reason_code, RenameReason::TargetExists.into());
        for result in &results[1..] {
            assert_eq!(result.status, RenameApplyStatus::Skipped);
            assert_eq!(
                result.reason_code,
                RenameReason::CollisionWithOtherEpisode.into()
            );
        }
        assert_eq!(std::fs::read(&taken).expect("intact"), b"untracked");
        assert_eq!(std::fs::read(&third).expect("intact"), b"third");
        assert_eq!(std::fs::read(&second).expect("intact"), b"second");
        assert_eq!(std::fs::read(&first).expect("intact"), b"first");
    }

    #[cfg(not(windows))]
    #[test]
    fn rename_path_key_preserves_case_on_non_windows() {
        assert_ne!(
            rename_path_key("/media/Movie.mkv"),
            rename_path_key("/media/movie.mkv")
        );
    }

    #[cfg(windows)]
    #[test]
    fn rename_path_key_folds_case_and_separators_on_windows() {
        assert_eq!(
            rename_path_key(r"C:\Media\Movie.mkv"),
            rename_path_key("C:/media/movie.mkv")
        );
    }
}
