use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use scryer_application::disk::{
    Disk, EntryKind, Link, LinkOutcome, Parents, PathReading, PlaceRefusal, ReadBefore, Refused,
    Remove, placement, reason,
};
use scryer_application::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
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

        let planned_moves = plan
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| matches!(item.write_action, RenameWriteAction::Move))
            .map(|(index, item)| (rename_path_key(&item.current_path), index))
            .collect::<HashMap<_, _>>();

        // A companion link to a file of this plan that is yet to move goes to
        // the back, and is written once that file is where it stays. `waits`
        // counts the links put back since an item was last settled.
        let mut queue = primary_indexes
            .into_iter()
            .chain(companion_indexes)
            .collect::<VecDeque<_>>();
        let mut waits = 0;
        while let Some(index) = queue.pop_front() {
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
                    let (read, reading) = match prepared {
                        Ok(prepared) => prepared,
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

                    let moved = if reading.is(EntryKind::Symlink) {
                        let link =
                            link_move(&item.current_path, target, |named| {
                                match planned_moves.get(named).map(|at| &slots[*at]) {
                                    None => NamedFile::Stays,
                                    Some(None) => NamedFile::Unsettled,
                                    Some(Some(done)) => done
                                        .final_path
                                        .as_deref()
                                        .filter(|_| done.status == RenameApplyStatus::Applied)
                                        .map_or(NamedFile::Stays, |path| {
                                            NamedFile::At(stored_path_to_path_buf(path))
                                        }),
                                }
                            })
                            .await;
                        if matches!(link, Ok(LinkMove::Wait))
                            && item.companion_of.is_some()
                            && waits < queue.len()
                        {
                            waits += 1;
                            queue.push_back(index);
                            continue;
                        }
                        move_link(&item.current_path, target, link, Some(&read)).await
                    } else {
                        move_file(&item.current_path, target, Some(&read))
                            .await
                            .map_err(MoveFailure::from)
                    };
                    match moved {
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
                            result.reason_code = err.reason.into();
                            result.error_message = Some(err.message);
                        }
                    }
                }
            }

            if item.companion_of.is_none() {
                primary_outcomes.insert(&item.current_path, result.status.clone());
            }
            slots[index] = Some(result);
            waits = 0;
        }

        Ok(slots.into_iter().flatten().collect())
    }

    async fn rollback(
        &self,
        applied_items: &[RenameApplyItemResult],
    ) -> AppResult<Vec<RenameApplyItemResult>> {
        // Where each file that goes back is now, and where it goes.
        let going_back = applied_items
            .iter()
            .filter(|item| matches!(item.write_action, RenameWriteAction::Move))
            .filter_map(|item| {
                let now = item.final_path.as_deref()?;
                Some((rename_path_key(now), item.current_path.as_str()))
            })
            .collect::<HashMap<_, _>>();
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

            // One read of each file's name, to tell a link from a file.
            let reading = Disk::process()
                .uncached(stored_path_to_path_buf(final_path))
                .await;
            let moved = if reading.is(EntryKind::Symlink) {
                let link = link_move(final_path, &item.current_path, |named| {
                    going_back.get(named).map_or(NamedFile::Stays, |path| {
                        NamedFile::At(stored_path_to_path_buf(path))
                    })
                })
                .await;
                move_link(final_path, &item.current_path, link, None).await
            } else {
                move_file(final_path, &item.current_path, None)
                    .await
                    .map_err(MoveFailure::from)
            };
            moved.map_err(|err| AppError::Repository(err.message))?;
        }

        Ok(applied_items.to_vec())
    }
}

/// Verifies one file can move and prepares its destination directory,
/// returning a per-item reason code and message when it cannot. What it read
/// of the source, and the folder it made, are handed to the move, which then
/// reads neither again. The reading says whether the source is a link.
async fn prepare_move_target(
    current_path: &str,
    target_path: &str,
    permissions: &ImportFilePermissions,
) -> Result<(ReadBefore, PathReading), (RenameReason, String)> {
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

    Ok((ReadBefore::made_folder(&source, reading, &target), reading))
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

/// Why one file did not move.
struct MoveFailure {
    reason: RenameReason,
    message: String,
}

impl MoveFailure {
    fn io(message: impl std::fmt::Display) -> Self {
        Self {
            reason: RenameReason::IoFailed,
            message: message.to_string(),
        }
    }
}

impl From<Box<PlaceRefusal>> for MoveFailure {
    fn from(refusal: Box<PlaceRefusal>) -> Self {
        Self {
            reason: match refusal.refused {
                Refused::LinkNotFollowed => RenameReason::LinkNotFollowed,
                _ => RenameReason::IoFailed,
            },
            message: refusal.to_string(),
        }
    }
}

/// Where the file a link names is once the plan has run.
enum NamedFile {
    /// Where it was: the plan does not move it, or did not get to.
    Stays,
    At(PathBuf),
    /// The plan has yet to move it.
    Unsettled,
}

/// How a link moves.
enum LinkMove {
    /// Its text names the same file from the new place.
    AsIs,
    /// It is written again with the text `to`; it holds `from` now.
    Rewritten { from: PathBuf, to: PathBuf },
    /// The file it names has yet to move.
    Wait,
}

/// How the link at `source` moves to `target` and still names the same file.
/// A relative text is read from the link's folder, so it changes when the
/// folder does; an absolute one stays. Either changes when `after` says the
/// named file itself has moved. Reads the link once.
async fn link_move(
    source: &str,
    target: &str,
    after: impl Fn(&str) -> NamedFile,
) -> Result<LinkMove, MoveFailure> {
    let source = stored_path_to_path_buf(source);
    let target = stored_path_to_path_buf(target);
    let from = Disk::process()
        .read_link(source.as_path())
        .await
        .map_err(MoveFailure::io)?;
    let (Some(old_folder), Some(new_folder)) = (source.parent(), target.parent()) else {
        return Ok(LinkMove::AsIs);
    };
    let named = path_to_stored_string(lexically_normalize(&old_folder.join(&from)));
    let to = match after(&rename_path_key(&named)) {
        NamedFile::Unsettled => return Ok(LinkMove::Wait),
        NamedFile::At(path) if from.is_absolute() => path,
        NamedFile::At(path) => match (path.parent(), path.file_name()) {
            (Some(folder), Some(name)) => link_text_from(Path::new(name), folder, new_folder),
            _ => path,
        },
        NamedFile::Stays if from.is_absolute() || old_folder == new_folder => from.clone(),
        NamedFile::Stays => link_text_from(&from, old_folder, new_folder),
    };
    Ok(if to == from {
        LinkMove::AsIs
    } else {
        LinkMove::Rewritten { from, to }
    })
}

/// The text a link in `new_folder` needs to name what the relative `text`
/// names from `old_folder`. The steps between the two folders are put in
/// front, and only steps out of and back into the two folders are left out, so
/// a `..` after another folder, which may be a link, keeps its meaning.
fn link_text_from(text: &Path, old_folder: &Path, new_folder: &Path) -> PathBuf {
    use std::path::Component;

    let old = old_folder.components().collect::<Vec<_>>();
    let new = new_folder.components().collect::<Vec<_>>();
    let shared = old
        .iter()
        .zip(&new)
        .take_while(|(left, right)| left == right)
        .count();
    if shared == 0 {
        return old_folder.join(text);
    }
    let mut ups = new.len() - shared;
    let mut into = old[shared..].to_vec();
    let mut rest = text.components().peekable();
    while let Some(step) =
        rest.next_if(|step| matches!(step, Component::ParentDir | Component::CurDir))
    {
        if step == Component::ParentDir && into.pop().is_none() {
            ups += 1;
        }
    }
    // A text that leads into `new_folder` itself needs no way out of it.
    while ups > 0 && into.is_empty() && rest.next_if_eq(&new[new.len() - ups]).is_some() {
        ups -= 1;
    }
    std::iter::repeat_n(Component::ParentDir, ups)
        .chain(into)
        .chain(rest)
        .collect()
}

/// Moves the link at `source` to `target` as `link` says. A rewritten link is
/// made at `target` first, which fails when anything is there, and only then
/// is the old one removed, if it still holds the text it was read with.
/// Neither the file the link names nor any other file is touched.
async fn move_link(
    source: &str,
    target: &str,
    link: Result<LinkMove, MoveFailure>,
    read: Option<&ReadBefore>,
) -> Result<(), MoveFailure> {
    let (from, to) = match link? {
        LinkMove::AsIs => {
            return move_file(source, target, read)
                .await
                .map_err(MoveFailure::from);
        }
        LinkMove::Wait => {
            return Err(MoveFailure::io(format!(
                "left in place because the file this link names is yet to move: {source}"
            )));
        }
        LinkMove::Rewritten { from, to } => (from, to),
    };
    let disk = Disk::process();
    let source = stored_path_to_path_buf(source);
    let target = stored_path_to_path_buf(target);
    match disk.link(&to, &target, Link::Symbolic).await {
        Ok(LinkOutcome::Linked) => {}
        Ok(LinkOutcome::NotPossible) => {
            return Err(MoveFailure::io(format!(
                "{} cannot hold a symbolic link",
                target.display()
            )));
        }
        Err(error) => {
            return Err(MoveFailure {
                reason: match error.reason() {
                    reason::DISK_DESTINATION_EXISTS => RenameReason::TargetExists,
                    reason::DISK_LINK_NOT_FOLLOWED => RenameReason::LinkNotFollowed,
                    _ => RenameReason::IoFailed,
                },
                message: error.to_string(),
            });
        }
    }
    let failure = match remove_link_holding(&source, &from).await {
        Ok(()) => return Ok(()),
        Err(failure) => failure,
    };
    // The old link stays, so the one just made goes.
    match remove_link_holding(&target, &to).await {
        Ok(()) => Err(failure),
        Err(left) => Err(MoveFailure::io(format!(
            "{}; the link made at {} is still there: {}",
            failure.message,
            target.display(),
            left.message
        ))),
    }
}

/// Removes the link at `path` when it holds `text`; the file it names is not
/// touched. Reads the link once, because another writer may have replaced it.
async fn remove_link_holding(path: &Path, text: &Path) -> Result<(), MoveFailure> {
    let disk = Disk::process();
    if disk.read_link(path).await.map_err(MoveFailure::io)? != text {
        return Err(MoveFailure::io(format!(
            "the link changed while it was being moved: {}",
            path.display()
        )));
    }
    disk.remove(path, Remove::File)
        .await
        .map(|_| ())
        .map_err(MoveFailure::io)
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

    /// A film and its subtitle links change folders. Each link still names
    /// the file it named: a relative text is written for the new folder, an
    /// absolute one is kept, and one whose file moves in the same rename
    /// follows it, whichever of the two is listed first. Every file the links
    /// name is untouched, and a rollback puts the first texts back.
    #[cfg(unix)]
    #[tokio::test]
    async fn moved_links_still_name_their_files_and_roll_back() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().expect("tempdir");
        let root = std::fs::canonicalize(dir.path()).expect("resolve");
        let old = root.join("Old");
        let new = root.join("New").join("Deeper");
        std::fs::create_dir_all(old.join("subtitles")).expect("folders");
        std::fs::create_dir_all(root.join("store")).expect("store");
        for (path, bytes) in [
            (root.join("store/film.mkv"), "film"),
            (root.join("store/French.srt"), "french"),
            (old.join("subtitles/English.srt"), "english"),
            (old.join("subtitles/Film.spa.srt"), "spanish"),
        ] {
            std::fs::write(path, bytes).expect("write");
        }
        let links = [
            ("Film.mkv", PathBuf::from("../store/film.mkv")),
            ("Film.eng.srt", PathBuf::from("subtitles/English.srt")),
            ("Film.fra.srt", root.join("store/French.srt")),
            ("Film.spa.srt", PathBuf::from("subtitles/Film.spa.srt")),
        ];
        for (name, text) in &links {
            symlink(text, old.join(name)).expect("link");
        }

        let moves = ["Film.mkv", "Film.eng.srt", "Film.fra.srt", "Film.spa.srt"]
            .map(|name| (old.join(name), new.join(name)))
            .into_iter()
            .chain([(
                old.join("subtitles/Film.spa.srt"),
                new.join("subtitles/Film.spa.srt"),
            )])
            .collect::<Vec<_>>();
        let mut plan = chained_plan(
            &moves
                .iter()
                .map(|(from, to)| (from.as_path(), to.as_path(), None))
                .collect::<Vec<_>>(),
        );
        for item in &mut plan.items[1..] {
            item.companion_of = Some(old.join("Film.mkv").to_string_lossy().into_owned());
        }
        let renamer = FileSystemLibraryRenamer::new();
        let results = renamer
            .apply_plan(&plan, &ImportFilePermissions::default())
            .await
            .expect("per-item outcomes");

        assert!(
            results
                .iter()
                .all(|result| result.status == RenameApplyStatus::Applied),
            "{results:?}"
        );
        for (name, text, bytes) in [
            ("Film.mkv", PathBuf::from("../../store/film.mkv"), "film"),
            (
                "Film.eng.srt",
                PathBuf::from("../../Old/subtitles/English.srt"),
                "english",
            ),
            ("Film.fra.srt", root.join("store/French.srt"), "french"),
            (
                "Film.spa.srt",
                PathBuf::from("subtitles/Film.spa.srt"),
                "spanish",
            ),
        ] {
            assert_eq!(std::fs::read_link(new.join(name)).expect("link"), text);
            assert_eq!(
                std::fs::read_to_string(new.join(name)).expect("resolves"),
                bytes
            );
            assert!(std::fs::symlink_metadata(old.join(name)).is_err());
        }
        assert_eq!(
            std::fs::read_to_string(old.join("subtitles/English.srt")).expect("untouched"),
            "english"
        );

        renamer.rollback(&results).await.expect("rollback");
        for (name, text) in &links {
            assert_eq!(&std::fs::read_link(old.join(name)).expect("link"), text);
            assert!(std::fs::read(old.join(name)).is_ok(), "{name} resolves");
            assert!(std::fs::symlink_metadata(new.join(name)).is_err());
        }
    }

    /// A relative link is not written over a file already at its new place,
    /// and stays where it was.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_moved_link_never_replaces_a_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let old = dir.path().join("Old/Film.eng.srt");
        let new = dir.path().join("New/Film.eng.srt");
        for path in [&old, &new] {
            std::fs::create_dir_all(path.parent().expect("folder")).expect("folders");
        }
        std::os::unix::fs::symlink("English.srt", &old).expect("link");
        std::fs::write(&new, b"the operator's").expect("write");
        let (source, target) = (old.to_string_lossy(), new.to_string_lossy());

        let link = link_move(&source, &target, |_| NamedFile::Stays).await;
        let failure = move_link(&source, &target, link, None)
            .await
            .expect_err("the name is taken");

        assert_eq!(failure.reason, RenameReason::TargetExists);
        assert_eq!(std::fs::read(&new).expect("kept"), b"the operator's");
        assert_eq!(
            std::fs::read_link(&old).expect("kept"),
            PathBuf::from("English.srt")
        );
    }

    #[test]
    fn a_link_text_is_carried_from_one_folder_to_another() {
        for (text, old, new, expected) in [
            ("a.srt", "/m/Old", "/m/New", "../Old/a.srt"),
            ("../s/a.mkv", "/m/Old", "/m/New", "../s/a.mkv"),
            ("../s/a.mkv", "/m/Old", "/m/New/1", "../../s/a.mkv"),
            ("../Old/a.srt", "/m/New", "/m/Old", "a.srt"),
            ("./../a.mkv", "/m/Show/1", "/m/Show", "a.mkv"),
            ("jump/../a.mkv", "/m/Old", "/m/New", "../Old/jump/../a.mkv"),
        ] {
            assert_eq!(
                link_text_from(Path::new(text), Path::new(old), Path::new(new)),
                PathBuf::from(expected),
                "{text}"
            );
        }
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
