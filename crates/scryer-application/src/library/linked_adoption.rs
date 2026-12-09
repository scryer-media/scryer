//! Adopting a linked title folder.
//!
//! A title folder that is a link to a folder elsewhere is converted, when a
//! scan matches it to a title, into a real folder of the same name whose
//! subfolders are real folders and whose files are links to the same files.
//! Nothing behind the link is opened for writing, moved or removed: the
//! conversion only creates folders and links beside the folder link, swaps
//! them in by rename and then removes the folder link itself.
//!
//! The conversion works under names Scryer builds from the folder's own name.
//! A conversion cut short is finished or undone by the next scan that lists
//! the folder's parent, by those names alone.

use std::ffi::{OsStr, OsString};
use std::ops::ControlFlow;
use std::path::{Component, Path, PathBuf};

use crate::disk::{
    Disk, DiskError, EntryKind, FolderVisit, Link, LinkOutcome, Offloaded, Parents, Remove, offload,
};
use crate::error_reasons::library as reasons;
use crate::stored_paths::path_to_stored_string;
use crate::{AppError, AppResult, AppUseCase};

/// The folder being filled while a linked folder is converted.
const STAGING_PREFIX: &str = ".scryer-linked-staging-";
/// The folder link, renamed aside while the filled folder takes its name.
const ASIDE_PREFIX: &str = ".scryer-linked-aside-";
/// Every reason a linked folder conversion is refused with.
pub(crate) const REFUSALS: [&str; 5] = [
    reasons::LINKED_FOLDER_TARGET_IN_LIBRARY,
    reasons::LINKED_FOLDER_TARGET_IN_TITLE_FOLDER,
    reasons::LINKED_FOLDER_TARGET_UNAVAILABLE,
    reasons::LINKED_FOLDER_LINKS_NOT_SUPPORTED,
    reasons::LINKED_FOLDER_CONVERSION_FAILED,
];

/// How deep below the linked folder subfolders are reproduced.
const MAX_DEPTH: usize = 32;

/// Folders this process is converting now. A scan that lists their parent
/// meanwhile leaves their conversion names alone.
static CONVERTING: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<PathBuf>>> =
    std::sync::LazyLock::new(Default::default);

/// Holds a folder in [`CONVERTING`] until dropped.
struct Converting(PathBuf);

impl Converting {
    fn claim(folder: &Path) -> Option<Self> {
        let mut converting = CONVERTING
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        converting
            .insert(folder.to_path_buf())
            .then(|| Self(folder.to_path_buf()))
    }
}

impl Drop for Converting {
    fn drop(&mut self) {
        CONVERTING
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .remove(&self.0);
    }
}

fn named(link: &Path, prefix: &str) -> Option<PathBuf> {
    let name = link.file_name()?;
    let mut built = OsString::from(prefix);
    built.push(name);
    Some(link.with_file_name(built))
}

/// The folder name a Scryer-built conversion name belongs to.
pub(crate) fn leftover_base_name(name: &OsStr) -> Option<OsString> {
    let name = name.to_str()?;
    [STAGING_PREFIX, ASIDE_PREFIX]
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .filter(|base| !base.is_empty())
        .map(OsString::from)
}

/// Where a link's own target points, read against the link's folder without
/// touching the disk.
fn lexical_target(link: &Path, raw: &Path) -> PathBuf {
    let joined = if raw.is_absolute() {
        raw.to_path_buf()
    } else {
        link.parent().unwrap_or(Path::new("")).join(raw)
    };
    let mut resolved = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::ParentDir => {
                resolved.pop();
            }
            Component::CurDir => {}
            other => resolved.push(other.as_os_str()),
        }
    }
    resolved
}

fn overlaps(left: &Path, right: &Path) -> bool {
    left.starts_with(right) || right.starts_with(left)
}

fn refused(code: &'static str, folder: &Path, why: impl std::fmt::Display) -> AppError {
    AppError::validation_refused(code, format!("linked folder {}: {why}", folder.display()))
}

fn unavailable(folder: &Path, error: impl std::fmt::Display) -> AppError {
    refused(
        reasons::LINKED_FOLDER_TARGET_UNAVAILABLE,
        folder,
        format_args!("the folder it points at cannot be read: {error}"),
    )
}

async fn offloaded<T: Send + 'static>(
    folder: &Path,
    job: impl FnOnce() -> AppResult<T> + Send + 'static,
) -> AppResult<T> {
    match offload(None, job).await {
        Offloaded::Done(result) => result,
        Offloaded::TimedOut | Offloaded::Failed(_) => Err(refused(
            reasons::LINKED_FOLDER_CONVERSION_FAILED,
            folder,
            "the conversion did not finish",
        )),
    }
}

/// Convert the linked folder `folder` into a real folder of links before a
/// title is created for it or claims it. A folder that is no longer a link
/// is left as it is. A refusal leaves the folder link untouched.
pub(crate) async fn adopt_linked_folder(app: &AppUseCase, folder: &Path) -> AppResult<()> {
    let disk = Disk::process();
    if !disk.uncached(folder).await.is(EntryKind::Symlink) {
        return Ok(());
    }
    let raw = disk
        .read_link(folder)
        .await
        .map_err(|error| unavailable(folder, error.words()))?;
    let target = lexical_target(folder, &raw);
    let resolved = disk
        .canonicalize(folder)
        .await
        .map_err(|error| unavailable(folder, error.words()))?;
    if !disk.follow(&resolved).await.is(EntryKind::Directory) {
        return Err(unavailable(folder, "it is not a folder"));
    }

    let roots = match crate::folder_ownership::ScanFolderRoots::current_all() {
        Some(roots) => roots,
        None => app
            .all_library_root_folders()
            .await?
            .into_iter()
            .map(|root| root.path)
            .collect(),
    };
    let roots = roots
        .iter()
        .map(|root| crate::stored_paths::stored_path_to_path_buf(root))
        .collect::<Vec<_>>();
    let compared = (target.clone(), resolved.clone());
    let in_library = offloaded(folder, move || {
        let disk = Disk::process();
        let (target, resolved) = compared;
        Ok(roots.iter().any(|root| {
            overlaps(&target, root)
                || overlaps(&resolved, root)
                || disk
                    .canonicalize_blocking(root)
                    .is_ok_and(|root| overlaps(&resolved, &root) || overlaps(&target, &root))
        }))
    })
    .await?;
    if in_library {
        return Err(refused(
            reasons::LINKED_FOLDER_TARGET_IN_LIBRARY,
            folder,
            "it points at a library root or a folder inside one",
        ));
    }

    let mut writes = vec![path_to_stored_string(&resolved)];
    if target != resolved {
        writes.push(path_to_stored_string(&target));
    }
    for candidate in writes {
        let checked = app
            .services
            .catalog
            .titles
            .check_title_folder_writes(&[crate::TitleFolderWrite::assign(
                scryer_domain::Id::new().0,
                candidate,
            )
            .expecting(None)])
            .await;
        match checked {
            Ok(()) => {}
            Err(error)
                if matches!(
                    error.validation_reason(),
                    Some(
                        crate::error_reasons::folder_ownership::FOLDER_ALREADY_OWNED_TITLE
                            | crate::error_reasons::folder_ownership::FOLDER_OVERLAPS_FOLDER_OWNED_TITLE
                    )
                ) =>
            {
                return Err(refused(
                    reasons::LINKED_FOLDER_TARGET_IN_TITLE_FOLDER,
                    folder,
                    "it points at a title's folder or a folder that holds one",
                ));
            }
            Err(error) => return Err(error),
        }
    }

    let Some(converting) = Converting::claim(folder) else {
        return Err(refused(
            reasons::LINKED_FOLDER_CONVERSION_FAILED,
            folder,
            "it is already being converted",
        ));
    };
    let link = folder.to_path_buf();
    offloaded(folder, move || {
        let _converting = converting;
        convert_blocking(&link, &target, &resolved)
    })
    .await?;
    tracing::info!(
        folder = %folder.display(),
        "converted a linked title folder into a folder of links"
    );
    Ok(())
}

enum MirrorStop {
    NotPossible,
    Failed(DiskError),
}

/// Reproduce the folder `source` in the empty folder `dest`: each subfolder
/// as a real folder, each file as a link to the file's path under `source`.
/// `ancestors` holds the resolved folders being reproduced, so a link that
/// leads back up the tree is not followed into a loop.
fn mirror_blocking(
    disk: &Disk,
    source: &Path,
    dest: &Path,
    depth: usize,
    ancestors: &mut Vec<PathBuf>,
) -> Result<(), MirrorStop> {
    let mut entries = Vec::new();
    let mut failed = None;
    disk.visit_blocking(source, |entry| {
        match entry {
            Ok(visited) => {
                let kind = visited.kind();
                entries.push((visited.into_path(), kind));
            }
            Err(error) => failed = Some(error),
        }
        ControlFlow::Continue(())
    })
    .map_err(MirrorStop::Failed)?;
    if let Some(error) = failed {
        return Err(MirrorStop::Failed(error));
    }
    for (path, kind) in entries {
        let Some(name) = path.file_name() else {
            continue;
        };
        let placed = dest.join(name);
        let kind = kind.map_err(MirrorStop::Failed)?;
        let linked = kind == EntryKind::Symlink;
        let kind = if linked {
            match disk.follow_blocking(&path).kind() {
                Some(kind) => kind,
                // A dead link inside the folder has no file to point at.
                None => continue,
            }
        } else {
            kind
        };
        match kind {
            EntryKind::Directory => {
                if depth >= MAX_DEPTH {
                    continue;
                }
                let resolved = if linked {
                    let resolved = disk
                        .canonicalize_blocking(&path)
                        .map_err(MirrorStop::Failed)?;
                    if ancestors
                        .iter()
                        .any(|ancestor| ancestor.starts_with(&resolved))
                    {
                        continue;
                    }
                    resolved
                } else {
                    ancestors
                        .last()
                        .map_or_else(|| path.clone(), |parent| parent.join(name))
                };
                disk.create_dir_blocking(&placed, Parents::MustExist)
                    .map_err(MirrorStop::Failed)?;
                ancestors.push(resolved);
                let result = mirror_blocking(disk, &path, &placed, depth + 1, ancestors);
                ancestors.pop();
                result?;
            }
            EntryKind::File => match disk
                .link_blocking(&path, &placed, Link::Symbolic)
                .map_err(MirrorStop::Failed)?
            {
                LinkOutcome::Linked => {}
                LinkOutcome::NotPossible => return Err(MirrorStop::NotPossible),
            },
            _ => {}
        }
    }
    Ok(())
}

/// Remove a staging folder Scryer filled, by its links and folders only. An
/// entry of any other kind is kept, and so is every folder that holds one.
/// `true` when nothing is left.
fn clear_staging_blocking(disk: &Disk, dir: &Path) -> bool {
    let mut entries = Vec::new();
    let mut unreadable = false;
    let visit = disk.visit_folder_unfollowed_blocking(dir, |entry| {
        match entry {
            Ok(visited) => {
                let kind = visited.kind().ok();
                entries.push((visited.into_path(), kind));
            }
            Err(_) => unreadable = true,
        }
        ControlFlow::Continue(())
    });
    match visit {
        FolderVisit::Listed => {}
        FolderVisit::NotFound => return true,
        _ => return false,
    }
    let mut cleared = !unreadable;
    for (path, kind) in entries {
        cleared &= match kind {
            Some(EntryKind::Symlink) => disk.remove_blocking(&path, Remove::File).is_ok(),
            Some(EntryKind::Directory) => clear_staging_blocking(disk, &path),
            _ => false,
        };
    }
    cleared && disk.remove_blocking(dir, Remove::EmptyDir).is_ok()
}

fn convert_blocking(folder: &Path, target: &Path, resolved: &Path) -> AppResult<()> {
    let disk = Disk::process();
    let failed = |error: &dyn std::fmt::Display| {
        refused(
            reasons::LINKED_FOLDER_CONVERSION_FAILED,
            folder,
            format_args!("the conversion failed and was undone: {error}"),
        )
    };
    let (Some(staging), Some(aside)) = (named(folder, STAGING_PREFIX), named(folder, ASIDE_PREFIX))
    else {
        return Err(failed(&"the folder has no name"));
    };
    // An existing staging folder is left for the next scan to settle.
    disk.create_dir_blocking(&staging, Parents::MustExist)
        .map_err(|error| failed(&error))?;
    let mut ancestors = vec![resolved.to_path_buf()];
    if let Err(stop) = mirror_blocking(&disk, target, &staging, 0, &mut ancestors) {
        clear_staging_blocking(&disk, &staging);
        return Err(match stop {
            MirrorStop::NotPossible => refused(
                reasons::LINKED_FOLDER_LINKS_NOT_SUPPORTED,
                folder,
                "the library's filesystem cannot hold links",
            ),
            MirrorStop::Failed(error)
                if error.reason() == crate::disk::reason::DISK_PATH_MISSING =>
            {
                unavailable(folder, error.words())
            }
            MirrorStop::Failed(error) => failed(&error),
        });
    }
    if let Err(error) = disk.move_exclusive_blocking(folder, &aside) {
        clear_staging_blocking(&disk, &staging);
        return Err(failed(&error));
    }
    if let Err(error) = disk.move_exclusive_blocking(&staging, folder) {
        if let Err(restore) = disk.move_exclusive_blocking(&aside, folder) {
            tracing::warn!(
                folder = %folder.display(),
                error = %restore,
                "could not put a linked folder back; the next scan restores it"
            );
            return Err(failed(&error));
        }
        clear_staging_blocking(&disk, &staging);
        return Err(failed(&error));
    }
    if let Err(error) = disk.remove_blocking(&aside, Remove::File) {
        tracing::warn!(
            folder = %folder.display(),
            error = %error,
            "could not remove a converted folder link; the next scan removes it"
        );
    }
    Ok(())
}

/// Finish or undo the conversions of `bases` in `parent` that were cut
/// short, by the names Scryer built for them. Returns the bases whose folder
/// may have changed.
pub(crate) async fn settle_interrupted(parent: &Path, bases: Vec<OsString>) -> Vec<OsString> {
    let parent = parent.to_path_buf();
    match offload(None, move || {
        let disk = Disk::process();
        bases
            .into_iter()
            .filter(|base| settle_blocking(&disk, &parent, base))
            .collect()
    })
    .await
    {
        Offloaded::Done(settled) => settled,
        Offloaded::TimedOut | Offloaded::Failed(_) => Vec::new(),
    }
}

fn settle_blocking(disk: &Disk, parent: &Path, base: &OsStr) -> bool {
    let folder = parent.join(base);
    let Some(_converting) = Converting::claim(&folder) else {
        return false;
    };
    let (Some(staging), Some(aside)) =
        (named(&folder, STAGING_PREFIX), named(&folder, ASIDE_PREFIX))
    else {
        return false;
    };
    let kind = |path: &Path| {
        let reading = disk.uncached_blocking(path);
        (reading.exists(), reading.kind())
    };
    let (staging_exists, staging_kind) = kind(&staging);
    let (aside_exists, aside_kind) = kind(&aside);
    let (folder_exists, folder_kind) = kind(&folder);
    let staging_is_dir = staging_kind == Some(EntryKind::Directory);
    let settled = match (aside_exists, aside_kind) {
        (Some(true), Some(EntryKind::Symlink)) => match (folder_exists, staging_exists) {
            // Cut short between the two renames: finish.
            (Some(false), Some(true)) if staging_is_dir => {
                disk.move_exclusive_blocking(&staging, &folder).is_ok()
                    && disk.remove_blocking(&aside, Remove::File).is_ok()
            }
            // Cut short after the link was set aside: put it back.
            (Some(false), Some(false)) => disk.move_exclusive_blocking(&aside, &folder).is_ok(),
            // Cut short before the set-aside link was removed: finish.
            (Some(true), Some(false)) if folder_kind == Some(EntryKind::Directory) => {
                disk.remove_blocking(&aside, Remove::File).is_ok()
            }
            _ => false,
        },
        // Cut short while the folder was being filled: undo.
        (Some(false), _) if staging_is_dir => clear_staging_blocking(disk, &staging),
        _ => false,
    };
    if !settled {
        tracing::warn!(
            folder = %folder.display(),
            "left an interrupted linked folder conversion as it is"
        );
    }
    settled
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn lexical_target_resolves_relative_links_against_the_link_folder() {
        assert_eq!(
            lexical_target(
                Path::new("/lib/Shows/Fixture Show"),
                Path::new("../../store/Show")
            ),
            PathBuf::from("/store/Show")
        );
        assert_eq!(
            lexical_target(Path::new("/lib/Fixture Show"), Path::new("/abs/./Show")),
            PathBuf::from("/abs/Show")
        );
    }

    #[test]
    fn leftover_names_map_back_to_their_folder() {
        assert_eq!(
            leftover_base_name(OsStr::new(".scryer-linked-staging-Fixture Show")),
            Some(OsString::from("Fixture Show"))
        );
        assert_eq!(
            leftover_base_name(OsStr::new(".scryer-linked-aside-Fixture Show")),
            Some(OsString::from("Fixture Show"))
        );
        assert_eq!(
            leftover_base_name(OsStr::new(".scryer-linked-staging-")),
            None
        );
        assert_eq!(leftover_base_name(OsStr::new("Fixture Show")), None);
    }

    /// Every entry under `dir`, never followed: files with their bytes,
    /// links with their targets, folders by name.
    fn tree(dir: &Path) -> Vec<(PathBuf, String)> {
        let mut entries = Vec::new();
        let mut pending = vec![dir.to_path_buf()];
        while let Some(folder) = pending.pop() {
            for entry in std::fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                let relative = path.strip_prefix(dir).unwrap().to_path_buf();
                let kind = std::fs::symlink_metadata(&path).unwrap().file_type();
                let described = if kind.is_symlink() {
                    format!("link {}", std::fs::read_link(&path).unwrap().display())
                } else if kind.is_dir() {
                    pending.push(path.clone());
                    "folder".to_owned()
                } else {
                    format!(
                        "file {}",
                        String::from_utf8_lossy(&std::fs::read(&path).unwrap())
                    )
                };
                entries.push((relative, described));
            }
        }
        entries.sort();
        entries
    }

    fn write(path: &Path, content: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    /// A show kept outside the library: two seasons, a sidecar, a subfolder
    /// reached through its own link and a dead link.
    fn outside_show(outside: &Path) -> PathBuf {
        let show = outside.join("store/Fixture Show");
        write(&show.join("tvshow.nfo"), "<tvshow/>");
        write(
            &show.join("Season 01/Fixture.Show.S01E01.mkv"),
            "episode one",
        );
        write(
            &show.join("Season 01/Fixture.Show.S01E02.mkv"),
            "episode two",
        );
        write(&outside.join("extras/Fixture.Show.S00E01.mkv"), "special");
        std::os::unix::fs::symlink(outside.join("extras"), show.join("Specials")).unwrap();
        std::os::unix::fs::symlink(outside.join("gone.mkv"), show.join("dead.mkv")).unwrap();
        show
    }

    fn convert(link: &Path) -> AppResult<()> {
        let raw = std::fs::read_link(link).unwrap();
        let target = lexical_target(link, &raw);
        let resolved = std::fs::canonicalize(link).unwrap();
        convert_blocking(link, &target, &resolved)
    }

    #[test]
    fn a_linked_folder_becomes_a_real_folder_of_links_to_the_same_files() {
        let library = tempfile::tempdir().unwrap();
        let library = std::fs::canonicalize(library).unwrap();
        let outside = tempfile::tempdir().unwrap();
        let outside = std::fs::canonicalize(outside.path()).unwrap();
        let show = outside_show(&outside);
        let before = tree(&outside);
        write(
            &library.join("Neighbour Show/Neighbour.S01E01.mkv"),
            "neighbour",
        );
        let link = library.join("Fixture Show");
        // A relative link is read against the folder that holds it.
        let up = library
            .components()
            .skip(1)
            .map(|_| "..")
            .collect::<PathBuf>();
        std::os::unix::fs::symlink(up.join(show.strip_prefix("/").unwrap()), &link).unwrap();
        assert_eq!(std::fs::canonicalize(&link).unwrap(), show);

        convert(&link).unwrap();

        assert!(std::fs::symlink_metadata(&link).unwrap().is_dir());
        assert_eq!(
            tree(&link),
            vec![
                (PathBuf::from("Season 01"), "folder".to_owned()),
                (
                    PathBuf::from("Season 01/Fixture.Show.S01E01.mkv"),
                    format!(
                        "link {}",
                        show.join("Season 01/Fixture.Show.S01E01.mkv").display()
                    )
                ),
                (
                    PathBuf::from("Season 01/Fixture.Show.S01E02.mkv"),
                    format!(
                        "link {}",
                        show.join("Season 01/Fixture.Show.S01E02.mkv").display()
                    )
                ),
                (PathBuf::from("Specials"), "folder".to_owned()),
                (
                    PathBuf::from("Specials/Fixture.Show.S00E01.mkv"),
                    format!(
                        "link {}",
                        show.join("Specials/Fixture.Show.S00E01.mkv").display()
                    )
                ),
                (
                    PathBuf::from("tvshow.nfo"),
                    format!("link {}", show.join("tvshow.nfo").display())
                ),
            ]
        );
        assert_eq!(
            std::fs::read_to_string(link.join("Season 01/Fixture.Show.S01E01.mkv")).unwrap(),
            "episode one"
        );
        // Nothing behind the link changed, and nothing else in the library.
        assert_eq!(tree(&outside), before);
        assert_eq!(
            tree(&library)
                .into_iter()
                .filter(|(path, _)| path.starts_with("Neighbour Show"))
                .collect::<Vec<_>>(),
            vec![
                (PathBuf::from("Neighbour Show"), "folder".to_owned()),
                (
                    PathBuf::from("Neighbour Show/Neighbour.S01E01.mkv"),
                    "file neighbour".to_owned()
                ),
            ]
        );
        assert!(!library.join(".scryer-linked-staging-Fixture Show").exists());
        assert!(
            std::fs::symlink_metadata(library.join(".scryer-linked-aside-Fixture Show")).is_err()
        );
    }

    #[test]
    fn a_target_that_cannot_be_read_leaves_the_folder_link_and_no_staging() {
        let library = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let show = outside_show(outside.path());
        let link = library.path().join("Fixture Show");
        std::os::unix::fs::symlink(&show, &link).unwrap();
        let raw = std::fs::read_link(&link).unwrap();
        let resolved = std::fs::canonicalize(&link).unwrap();
        let before = tree(outside.path());
        // The folder went away between the checks and the conversion.
        let error = convert_blocking(&link, &outside.path().join("store/Missing Show"), &resolved)
            .unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(reasons::LINKED_FOLDER_TARGET_UNAVAILABLE)
        );
        assert_eq!(std::fs::read_link(&link).unwrap(), raw);
        assert_eq!(
            tree(library.path()),
            vec![(
                PathBuf::from("Fixture Show"),
                format!("link {}", show.display())
            )]
        );
        assert_eq!(tree(outside.path()), before);
    }

    /// The library's state at each point a conversion can be cut short.
    #[derive(Clone, Copy, Debug)]
    enum CutShort {
        WhileFilling,
        AfterSettingTheLinkAside,
        BetweenTheRenames,
        BeforeRemovingTheLink,
    }

    #[test]
    fn a_conversion_cut_short_is_finished_or_undone_by_name() {
        for cut in [
            CutShort::WhileFilling,
            CutShort::AfterSettingTheLinkAside,
            CutShort::BetweenTheRenames,
            CutShort::BeforeRemovingTheLink,
        ] {
            let library = tempfile::tempdir().unwrap();
            let outside = tempfile::tempdir().unwrap();
            let show = outside_show(outside.path());
            let before = tree(outside.path());
            write(
                &library.path().join("Neighbour Show/Neighbour.S01E01.mkv"),
                "neighbour",
            );
            let link = library.path().join("Fixture Show");
            let staging = library.path().join(".scryer-linked-staging-Fixture Show");
            let aside = library.path().join(".scryer-linked-aside-Fixture Show");
            std::os::unix::fs::symlink(&show, &link).unwrap();
            let fill = |dest: &Path| {
                std::fs::create_dir(dest).unwrap();
                std::fs::create_dir(dest.join("Season 01")).unwrap();
                std::os::unix::fs::symlink(
                    show.join("Season 01/Fixture.Show.S01E01.mkv"),
                    dest.join("Season 01/Fixture.Show.S01E01.mkv"),
                )
                .unwrap();
            };
            match cut {
                CutShort::WhileFilling => fill(&staging),
                CutShort::AfterSettingTheLinkAside => std::fs::rename(&link, &aside).unwrap(),
                CutShort::BetweenTheRenames => {
                    fill(&staging);
                    std::fs::rename(&link, &aside).unwrap();
                }
                CutShort::BeforeRemovingTheLink => {
                    fill(&staging);
                    std::fs::rename(&link, &aside).unwrap();
                    std::fs::rename(&staging, &link).unwrap();
                }
            }

            let disk = Disk::process();
            assert!(
                settle_blocking(&disk, library.path(), OsStr::new("Fixture Show")),
                "{cut:?}"
            );

            let kind = std::fs::symlink_metadata(&link).unwrap().file_type();
            match cut {
                CutShort::WhileFilling | CutShort::AfterSettingTheLinkAside => {
                    assert!(kind.is_symlink(), "{cut:?}");
                    assert_eq!(std::fs::read_link(&link).unwrap(), show, "{cut:?}");
                }
                CutShort::BetweenTheRenames | CutShort::BeforeRemovingTheLink => {
                    assert!(kind.is_dir(), "{cut:?}");
                    assert_eq!(
                        std::fs::read_to_string(link.join("Season 01/Fixture.Show.S01E01.mkv"))
                            .unwrap(),
                        "episode one",
                        "{cut:?}"
                    );
                }
            }
            assert!(std::fs::symlink_metadata(&staging).is_err(), "{cut:?}");
            assert!(std::fs::symlink_metadata(&aside).is_err(), "{cut:?}");
            assert_eq!(tree(outside.path()), before, "{cut:?}");
            assert_eq!(
                std::fs::read_to_string(library.path().join("Neighbour Show/Neighbour.S01E01.mkv"))
                    .unwrap(),
                "neighbour",
                "{cut:?}"
            );
        }
    }

    #[test]
    fn a_staging_folder_holding_anything_but_links_and_folders_is_kept() {
        let library = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let show = outside_show(outside.path());
        let link = library.path().join("Fixture Show");
        std::os::unix::fs::symlink(&show, &link).unwrap();
        let staging = library.path().join(".scryer-linked-staging-Fixture Show");
        write(&staging.join("Season 01/notes.txt"), "operator notes");
        std::os::unix::fs::symlink(show.join("tvshow.nfo"), staging.join("tvshow.nfo")).unwrap();

        let disk = Disk::process();
        assert!(!settle_blocking(
            &disk,
            library.path(),
            OsStr::new("Fixture Show")
        ));

        assert_eq!(
            std::fs::read_to_string(staging.join("Season 01/notes.txt")).unwrap(),
            "operator notes"
        );
        assert!(std::fs::symlink_metadata(staging.join("tvshow.nfo")).is_err());
        assert_eq!(std::fs::read_link(&link).unwrap(), show);
        // A staging folder already there is left for the next scan, and the
        // conversion does not start over it.
        assert_eq!(
            convert(&link).unwrap_err().validation_reason(),
            Some(reasons::LINKED_FOLDER_CONVERSION_FAILED)
        );
        assert_eq!(std::fs::read_link(&link).unwrap(), show);
        assert_eq!(
            std::fs::read_to_string(staging.join("Season 01/notes.txt")).unwrap(),
            "operator notes"
        );
    }
}
