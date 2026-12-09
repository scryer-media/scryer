//! Adopting a linked title folder.
//!
//! A title folder that is a link to a folder elsewhere is converted, when a
//! scan creates a title for it or a title claims it, into a real folder of the
//! same name whose subfolders are real folders and whose files are links to
//! the same files. Nothing behind the link is opened for writing, moved or
//! removed: the conversion only creates folders and links beside the folder
//! link, swaps them in by rename and then removes the folder link itself.
//!
//! The conversion works under names Scryer builds from the folder's own name.
//! A conversion cut short is finished or undone by the next scan that lists
//! the folder's parent, by those names alone.
//!
//! A scan hands the linked folders of the candidate it is matching to
//! [`adopting`]. The scan's boundary verification accepts those folders, and
//! the claim or creation of the title converts them with [`adopt_pending`]
//! after every other check has passed.

use std::ffi::{OsStr, OsString};
use std::future::Future;
use std::ops::ControlFlow;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::disk::{
    Disk, DiskError, EntryKind, FolderVisit, Link, LinkOutcome, Offloaded, Parents, Removal,
    Remove, offload,
};
use crate::error_reasons::library as reasons;
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::{AppError, AppResult, AppUseCase};

/// The folder being filled while a linked folder is converted.
const STAGING_PREFIX: &str = ".scryer-linked-staging-";
/// The folder link, renamed aside while the filled folder takes its name.
const ASIDE_PREFIX: &str = ".scryer-linked-aside-";
/// The longest file name the common filesystems hold, in bytes.
const MAX_NAME_BYTES: usize = 255;
/// Every reason a linked folder conversion is refused with.
pub(crate) const REFUSALS: [&str; 5] = [
    reasons::LINKED_FOLDER_TARGET_IN_LIBRARY,
    reasons::LINKED_FOLDER_TARGET_IN_TITLE_FOLDER,
    reasons::LINKED_FOLDER_TARGET_UNAVAILABLE,
    reasons::LINKED_FOLDER_LINKS_NOT_SUPPORTED,
    reasons::LINKED_FOLDER_CONVERSION_FAILED,
];

/// Whether `error` is a linked folder refusal.
pub(crate) fn is_refusal(error: &AppError) -> bool {
    error
        .validation_reason()
        .is_some_and(|reason| REFUSALS.contains(&reason))
}

/// How deep below the linked folder subfolders are reproduced.
const MAX_DEPTH: usize = 32;

/// A linked folder a scan found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LinkedFolder {
    pub(crate) path: PathBuf,
    /// The folder the link resolved to when the walk read it.
    pub(crate) resolved: Option<PathBuf>,
}

impl LinkedFolder {
    #[cfg(test)]
    pub(crate) fn unresolved(path: PathBuf) -> Self {
        Self {
            path,
            resolved: None,
        }
    }
}

/// The library roots, as stored and as resolved, read once per scan pass.
#[derive(Clone, Default)]
pub(crate) struct ResolvedRoots(Arc<tokio::sync::OnceCell<Vec<PathBuf>>>);

impl ResolvedRoots {
    async fn get(&self, app: &AppUseCase) -> AppResult<Vec<PathBuf>> {
        self.0
            .get_or_try_init(|| async {
                let stored = app
                    .all_library_root_folders()
                    .await?
                    .into_iter()
                    .map(|root| stored_path_to_path_buf(&root.path))
                    .collect();
                Ok::<_, AppError>(resolve_roots(stored).await)
            })
            .await
            .cloned()
    }
}

/// Each root as given and, where it resolves elsewhere, as resolved: one
/// resolve per root.
pub(crate) async fn resolve_roots(stored: Vec<PathBuf>) -> Vec<PathBuf> {
    let fallback = stored.clone();
    match offload(None, move || {
        let disk = Disk::process();
        let mut roots = Vec::with_capacity(stored.len() * 2);
        for root in stored {
            if let Ok(resolved) = disk.canonicalize_blocking(&root)
                && resolved != root
            {
                roots.push(resolved);
            }
            roots.push(root);
        }
        roots
    })
    .await
    {
        Offloaded::Done(roots) => roots,
        Offloaded::TimedOut | Offloaded::Failed(_) => fallback,
    }
}

/// Whether `folder` is a library root, lies inside one or holds one.
pub(crate) fn overlaps_a_root(folder: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| overlaps(folder, root))
}

/// The linked folders a scan is about to adopt for the candidate it matches.
struct Adoption {
    pending: Mutex<Vec<LinkedFolder>>,
    roots: ResolvedRoots,
}

tokio::task_local! {
    static ADOPTION: Arc<Adoption>;
}

fn pending(adoption: &Adoption) -> std::sync::MutexGuard<'_, Vec<LinkedFolder>> {
    adoption
        .pending
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
}

/// Run `work`, the matching of one scan candidate, with its linked folders
/// waiting to be converted when a title is created for them or claims them.
pub(crate) async fn adopting<F: Future>(
    linked: Vec<LinkedFolder>,
    roots: &ResolvedRoots,
    work: F,
) -> F::Output {
    if linked.is_empty() {
        return work.await;
    }
    let adoption = Arc::new(Adoption {
        pending: Mutex::new(linked),
        roots: roots.clone(),
    });
    ADOPTION.scope(adoption, work).await
}

/// Whether the linked folder `child` is one the scan converts before a title
/// claims it, or lies inside one.
pub(crate) fn linked_child_accepted(child: &Path) -> bool {
    ADOPTION
        .try_with(|adoption| {
            pending(adoption)
                .iter()
                .any(|linked| child.starts_with(&linked.path))
        })
        .unwrap_or(false)
}

/// Convert the linked folders waiting in this scan candidate, those at or
/// inside `within` or all of them, just before a title is created for them or
/// records them. Outside a scan, or with nothing waiting, nothing happens.
pub(crate) async fn adopt_pending(app: &AppUseCase, within: Option<&Path>) -> AppResult<()> {
    let Ok(adoption) = ADOPTION.try_with(Arc::clone) else {
        return Ok(());
    };
    let taken: Vec<LinkedFolder> = {
        let mut pending = pending(&adoption);
        let (taken, kept) = std::mem::take(&mut *pending)
            .into_iter()
            .partition(|linked| within.is_none_or(|within| linked.path.starts_with(within)));
        *pending = kept;
        taken
    };
    if taken.is_empty() {
        return Ok(());
    }
    let roots = adoption.roots.get(app).await?;
    for linked in &taken {
        adopt_linked_folder(app, linked, &roots).await?;
    }
    Ok(())
}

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

/// The name Scryer builds beside `link` with `prefix`. `None` when the link
/// has no name, or when the built name would be too long to create.
fn named(link: &Path, prefix: &str) -> Option<PathBuf> {
    let name = link.file_name()?;
    if prefix.len() + name.as_encoded_bytes().len() > MAX_NAME_BYTES {
        return None;
    }
    let mut built = OsString::from(prefix);
    built.push(name);
    Some(link.with_file_name(built))
}

/// The two names a conversion of `folder` works under.
struct Names {
    staging: PathBuf,
    aside: PathBuf,
}

impl Names {
    fn of(folder: &Path) -> Option<Self> {
        Some(Self {
            staging: named(folder, STAGING_PREFIX)?,
            aside: named(folder, ASIDE_PREFIX)?,
        })
    }
}

/// Whether `name` is one a conversion builds. Compared by bytes, so a name
/// that is not valid Unicode is recognised too.
pub(crate) fn is_leftover_name(name: &OsStr) -> bool {
    let bytes = name.as_encoded_bytes();
    [STAGING_PREFIX, ASIDE_PREFIX]
        .iter()
        .any(|prefix| bytes.len() > prefix.len() && bytes.starts_with(prefix.as_bytes()))
}

/// The folder name a Scryer-built conversion name belongs to. Only a name
/// that is valid Unicode is settled; any other is left as it is.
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
pub(crate) fn lexical_target(link: &Path, raw: &Path) -> PathBuf {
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

/// Whether any of `folders` is a recorded title's folder, lies inside one or
/// holds one: one catalog read for all of them.
async fn overlaps_a_title_folder(app: &AppUseCase, folders: &[&Path]) -> AppResult<bool> {
    if folders.is_empty() {
        return Ok(false);
    }
    let writes = folders
        .iter()
        .map(|folder| {
            crate::TitleFolderWrite::assign(
                scryer_domain::Id::new().0,
                path_to_stored_string(folder),
            )
            .expecting(None)
        })
        .collect::<Vec<_>>();
    match app
        .services
        .catalog
        .titles
        .check_title_folder_writes(&writes)
        .await
    {
        Ok(()) => Ok(false),
        Err(error)
            if matches!(
                error.validation_reason(),
                Some(
                    crate::error_reasons::folder_ownership::FOLDER_ALREADY_OWNED_TITLE
                        | crate::error_reasons::folder_ownership::FOLDER_OVERLAPS_FOLDER_OWNED_TITLE
                )
            ) =>
        {
            Ok(true)
        }
        Err(error) => Err(error),
    }
}

/// Convert the linked folder `linked` into a real folder of links. A folder
/// that is no longer a link is left as it is. A refusal leaves the folder
/// link untouched.
async fn adopt_linked_folder(
    app: &AppUseCase,
    linked: &LinkedFolder,
    roots: &[PathBuf],
) -> AppResult<()> {
    let folder = linked.path.as_path();
    let disk = Disk::process();
    if !disk.uncached(folder).await.is(EntryKind::Symlink) {
        return Ok(());
    }
    let raw = disk
        .read_link(folder)
        .await
        .map_err(|error| unavailable(folder, error.words()))?;
    let target = lexical_target(folder, &raw);
    let (resolved, carried) = match &linked.resolved {
        Some(resolved) => (resolved.clone(), true),
        None => {
            let resolved = disk
                .canonicalize(folder)
                .await
                .map_err(|error| unavailable(folder, error.words()))?;
            if !disk.follow(&resolved).await.is(EntryKind::Directory) {
                return Err(unavailable(folder, "it is not a folder"));
            }
            (resolved, false)
        }
    };

    if overlaps_a_root(&target, roots) || overlaps_a_root(&resolved, roots) {
        return Err(refused(
            reasons::LINKED_FOLDER_TARGET_IN_LIBRARY,
            folder,
            "it points at a library root or a folder inside one",
        ));
    }
    let mut checked = vec![resolved.as_path()];
    if target != resolved {
        checked.push(target.as_path());
    }
    // Two spellings of one folder cannot both be checked in one read: the
    // catalog would read them as two claims of one folder.
    for path in checked {
        if overlaps_a_title_folder(app, &[path]).await? {
            return Err(refused(
                reasons::LINKED_FOLDER_TARGET_IN_TITLE_FOLDER,
                folder,
                "it points at a title's folder or a folder that holds one",
            ));
        }
    }

    let Some(names) = Names::of(folder) else {
        return Err(refused(
            reasons::LINKED_FOLDER_CONVERSION_FAILED,
            folder,
            format_args!(
                "its name is too long to convert; shorten it to at most {} bytes",
                MAX_NAME_BYTES - STAGING_PREFIX.len().max(ASIDE_PREFIX.len())
            ),
        ));
    };
    let Some(converting) = Converting::claim(folder) else {
        return Err(refused(
            reasons::LINKED_FOLDER_CONVERSION_FAILED,
            folder,
            "it is already being converted",
        ));
    };
    let link = folder.to_path_buf();
    let mut plan = offloaded(folder, move || {
        plan_blocking(&Disk::process(), &link, &target, &resolved, carried)
            .map_err(|stop| stop.into_error(&link))
    })
    .await?;
    drop_refused_nested(app, roots, &mut plan).await?;
    let link = folder.to_path_buf();
    offloaded(folder, move || {
        let _converting = converting;
        execute_blocking(&link, &raw, &plan, &names)
    })
    .await?;
    tracing::info!(
        folder = %folder.display(),
        "converted a linked title folder into a folder of links"
    );
    Ok(())
}

/// What a conversion makes in its staging folder, by paths relative to it.
#[derive(Debug, Default)]
struct Plan {
    /// Folders to create, each after the folder that holds it.
    folders: Vec<PathBuf>,
    /// Links to create, each with the file it points at.
    files: Vec<(PathBuf, PathBuf)>,
    /// Linked folders inside the linked folder, each with the folder it
    /// resolves to, reproduced from that folder.
    nested: Vec<(PathBuf, PathBuf)>,
}

impl Plan {
    /// Leave out each folder in `refused` and everything inside it.
    fn drop_under(&mut self, refused: &[PathBuf]) {
        if refused.is_empty() {
            return;
        }
        let kept = |path: &Path| !refused.iter().any(|refused| path.starts_with(refused));
        self.folders.retain(|folder| kept(folder));
        self.files.retain(|(file, _)| kept(file));
        self.nested.retain(|(folder, _)| kept(folder));
    }
}

enum MirrorStop {
    NotPossible,
    /// The link points somewhere else than when the scan read it.
    Changed,
    Failed(DiskError),
}

impl MirrorStop {
    fn into_error(self, folder: &Path) -> AppError {
        match self {
            Self::NotPossible => refused(
                reasons::LINKED_FOLDER_LINKS_NOT_SUPPORTED,
                folder,
                "the library's filesystem cannot hold links",
            ),
            Self::Changed => refused(
                reasons::LINKED_FOLDER_CONVERSION_FAILED,
                folder,
                "the link changed while the scan read it",
            ),
            Self::Failed(error) if error.reason() == crate::disk::reason::DISK_PATH_MISSING => {
                unavailable(folder, error.words())
            }
            Self::Failed(error) => refused(
                reasons::LINKED_FOLDER_CONVERSION_FAILED,
                folder,
                format_args!("the folder it points at could not be read: {error}"),
            ),
        }
    }
}

/// Plan the conversion of `link`, whose target reads `target` lexically and
/// resolves to `resolved`. The files are linked under the target as the link
/// spells it when that spelling resolves to the same folder, and under the
/// resolved folder otherwise, so no link passes through another.
fn plan_blocking(
    disk: &Disk,
    link: &Path,
    target: &Path,
    resolved: &Path,
    carried: bool,
) -> Result<Plan, MirrorStop> {
    let source = if target == resolved
        || disk
            .canonicalize_blocking(target)
            .is_ok_and(|canonical| canonical == resolved)
    {
        target
    } else {
        // A folder resolved earlier in the scan is used only while the link
        // still resolves to it.
        if carried
            && !disk
                .canonicalize_blocking(link)
                .is_ok_and(|now| now == resolved)
        {
            return Err(MirrorStop::Changed);
        }
        resolved
    };
    let mut plan = Plan::default();
    let mut mirrored = vec![resolved.to_path_buf()];
    plan_into(disk, source, Path::new(""), 0, &mut mirrored, &mut plan)?;
    Ok(plan)
}

/// Plan the folder `dir`, placed at `placed` in the staging folder.
/// `mirrored` holds the resolved folders reproduced so far: a linked folder
/// that resolves into one of them, or holds one, is left out, as it would
/// repeat files or lead back up the tree.
fn plan_into(
    disk: &Disk,
    dir: &Path,
    placed: &Path,
    depth: usize,
    mirrored: &mut Vec<PathBuf>,
    plan: &mut Plan,
) -> Result<(), MirrorStop> {
    let mut entries = Vec::new();
    let mut failed = None;
    disk.visit_blocking(dir, |entry| {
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
        let at = placed.join(name);
        let kind = kind.map_err(MirrorStop::Failed)?;
        match kind {
            EntryKind::Directory => {
                if depth >= MAX_DEPTH {
                    continue;
                }
                plan.folders.push(at.clone());
                plan_into(disk, &path, &at, depth + 1, mirrored, plan)?;
            }
            EntryKind::File => plan.files.push((at, path)),
            EntryKind::Symlink => match disk.follow_blocking(&path).kind() {
                Some(EntryKind::Directory) => {
                    if depth >= MAX_DEPTH {
                        continue;
                    }
                    let resolved = disk
                        .canonicalize_blocking(&path)
                        .map_err(MirrorStop::Failed)?;
                    if mirrored.iter().any(|done| overlaps(done, &resolved)) {
                        continue;
                    }
                    mirrored.push(resolved.clone());
                    plan.folders.push(at.clone());
                    plan.nested.push((at.clone(), resolved.clone()));
                    plan_into(disk, &resolved, &at, depth + 1, mirrored, plan)?;
                }
                Some(EntryKind::File) => plan.files.push((at, path)),
                // A dead link inside the folder has no file to point at.
                _ => {}
            },
            EntryKind::Other => {}
        }
    }
    Ok(())
}

/// Leave out of `plan` each linked folder inside the linked folder that
/// points at a library root, a recorded title's folder or a folder holding
/// either, with everything below it.
async fn drop_refused_nested(
    app: &AppUseCase,
    roots: &[PathBuf],
    plan: &mut Plan,
) -> AppResult<()> {
    if plan.nested.is_empty() {
        return Ok(());
    }
    let mut refused = Vec::new();
    let mut remaining = Vec::new();
    for (at, resolved) in &plan.nested {
        if overlaps_a_root(resolved, roots) {
            refused.push(at.clone());
        } else {
            remaining.push((at, resolved.as_path()));
        }
    }
    let all = remaining
        .iter()
        .map(|(_, resolved)| *resolved)
        .collect::<Vec<_>>();
    // One read answers for all of them; only when it finds a title folder is
    // each read again to learn which.
    if overlaps_a_title_folder(app, &all).await? {
        for (at, resolved) in remaining {
            if overlaps_a_title_folder(app, &[resolved]).await? {
                refused.push(at.clone());
            }
        }
    }
    for at in &refused {
        tracing::warn!(
            folder = %at.display(),
            "left out a linked folder inside a linked title folder: it points into the library or a title's folder"
        );
    }
    plan.drop_under(&refused);
    Ok(())
}

/// Remove the link at `path`, whether it links a file or a folder, without
/// following it. Windows removes a folder link or junction as a folder, and
/// only while the path still reads as a link.
fn remove_link_blocking(disk: &Disk, path: &Path) -> Result<Removal, DiskError> {
    match disk.remove_blocking(path, Remove::File) {
        Err(error) if cfg!(windows) && disk.uncached_blocking(path).is(EntryKind::Symlink) => disk
            .remove_blocking(path, Remove::EmptyDir)
            .map_err(|_| error),
        other => other,
    }
}

/// Move the folder `source` to `dest` by rename, never replacing anything at
/// `dest`. Where the filesystem has no exclusive rename, as on many network
/// shares, the disk service reserves `dest` with a file, which a folder cannot
/// be renamed over; the name is then reserved with an empty folder, which a
/// rename replaces whole.
fn move_folder_exclusive_blocking(
    disk: &Disk,
    source: &Path,
    dest: &Path,
) -> Result<(), DiskError> {
    let error = match disk.move_exclusive_blocking(source, dest) {
        Ok(_) => return Ok(()),
        Err(error) => error,
    };
    if !cfg!(unix)
        || error.left().is_some()
        || disk.uncached_blocking(dest).exists() != Some(false)
        || !disk.uncached_blocking(source).is(EntryKind::Directory)
        || disk.create_dir_blocking(dest, Parents::MustExist).is_err()
    {
        return Err(error);
    }
    match disk.move_replacing_blocking(source, dest) {
        Ok(_) => Ok(()),
        Err(_) => {
            // Removed only while it is still the empty folder made above.
            let _ = disk.remove_blocking(dest, Remove::EmptyDir);
            Err(error)
        }
    }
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
            Some(EntryKind::Symlink) => remove_link_blocking(disk, &path).is_ok(),
            Some(EntryKind::Directory) => clear_staging_blocking(disk, &path),
            _ => false,
        };
    }
    cleared && disk.remove_blocking(dir, Remove::EmptyDir).is_ok()
}

/// Fill a staging folder by `plan` and swap it in for the folder link
/// `folder`, which read `raw` when the conversion began.
fn execute_blocking(folder: &Path, raw: &Path, plan: &Plan, names: &Names) -> AppResult<()> {
    let disk = Disk::process();
    let failed = |error: &dyn std::fmt::Display| {
        refused(
            reasons::LINKED_FOLDER_CONVERSION_FAILED,
            folder,
            format_args!("the conversion failed and was undone: {error}"),
        )
    };
    let Names { staging, aside } = names;
    // An existing staging folder is left for the next scan to settle.
    disk.create_dir_blocking(staging, Parents::MustExist)
        .map_err(|error| failed(&error))?;
    let undo = |error: AppError| {
        clear_staging_blocking(&disk, staging);
        Err(error)
    };
    for at in &plan.folders {
        if let Err(error) = disk.create_dir_blocking(&staging.join(at), Parents::MustExist) {
            return undo(failed(&error));
        }
    }
    for (at, file) in &plan.files {
        match disk.link_blocking(file, &staging.join(at), Link::Symbolic) {
            Ok(LinkOutcome::Linked) => {}
            Ok(LinkOutcome::NotPossible) => {
                return undo(MirrorStop::NotPossible.into_error(folder));
            }
            Err(error) => return undo(failed(&error)),
        }
    }
    // The folder is set aside only while it is still the link that was read.
    let unchanged = disk.uncached_blocking(folder).is(EntryKind::Symlink)
        && disk
            .read_link_blocking(folder)
            .is_ok_and(|now| now.as_path() == raw);
    if !unchanged {
        return undo(refused(
            reasons::LINKED_FOLDER_CONVERSION_FAILED,
            folder,
            "the folder changed while it was converted",
        ));
    }
    if let Err(error) = disk.move_exclusive_blocking(folder, aside) {
        return undo(failed(&error));
    }
    if let Err(error) = move_folder_exclusive_blocking(&disk, staging, folder) {
        if let Err(restore) = disk.move_exclusive_blocking(aside, folder) {
            tracing::warn!(
                folder = %folder.display(),
                error = %restore,
                "could not put a linked folder back; the next scan restores it"
            );
            return Err(failed(&error));
        }
        return undo(failed(&error));
    }
    if let Err(error) = remove_link_blocking(&disk, aside) {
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
    let Some(Names { staging, aside }) = Names::of(&folder) else {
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
                move_folder_exclusive_blocking(disk, &staging, &folder).is_ok()
                    && remove_link_blocking(disk, &aside).is_ok()
            }
            // Cut short after the link was set aside: put it back.
            (Some(false), Some(false)) => disk.move_exclusive_blocking(&aside, &folder).is_ok(),
            // Cut short before the set-aside link was removed: finish.
            (Some(true), Some(false)) if folder_kind == Some(EntryKind::Directory) => {
                remove_link_blocking(disk, &aside).is_ok()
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

    #[cfg(unix)]
    #[test]
    fn leftover_names_are_recognised_by_bytes_and_settled_only_as_unicode() {
        use std::os::unix::ffi::OsStrExt;
        let name = OsStr::from_bytes(b".scryer-linked-staging-Fixture \xff Show");
        assert!(is_leftover_name(name));
        assert_eq!(leftover_base_name(name), None);
        assert!(is_leftover_name(OsStr::new(
            ".scryer-linked-aside-Fixture Show"
        )));
        assert!(!is_leftover_name(OsStr::new(".scryer-linked-aside-")));
        assert!(!is_leftover_name(OsStr::new("Fixture Show")));
    }

    #[test]
    fn a_name_too_long_for_the_conversion_names_is_refused() {
        let fits = "a".repeat(MAX_NAME_BYTES - ASIDE_PREFIX.len().max(STAGING_PREFIX.len()));
        let too_long = format!("{fits}a");
        assert!(Names::of(&Path::new("/lib").join(&fits)).is_some());
        assert!(Names::of(&Path::new("/lib").join(&too_long)).is_none());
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
        convert_with(link, &raw, &target, &resolved)
    }

    fn convert_with(link: &Path, raw: &Path, target: &Path, resolved: &Path) -> AppResult<()> {
        let plan = plan_blocking(&Disk::process(), link, target, resolved, false)
            .map_err(|stop| stop.into_error(link))?;
        execute_blocking(link, raw, &plan, &Names::of(link).unwrap())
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
                        // A folder linked inside the linked folder is linked
                        // from where it resolves, never through its link.
                        outside.join("extras/Fixture.Show.S00E01.mkv").display()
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
        let before = tree(outside.path());
        // The folder went away between the checks and the conversion.
        let missing = outside.path().join("store/Missing Show");
        let error = convert_with(&link, &raw, &missing, &missing).unwrap_err();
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

    /// The link spells its target through another link and `..`: the files
    /// are linked under the folder the link resolves to, not the folder its
    /// spelling names.
    #[test]
    fn a_link_spelled_through_another_link_is_mirrored_from_where_it_resolves() {
        let library = tempfile::tempdir().unwrap();
        let library = std::fs::canonicalize(library.path()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        let outside = std::fs::canonicalize(outside.path()).unwrap();
        write(&outside.join("store/Fixture Show/decoy.mkv"), "decoy");
        write(
            &outside.join("real/Fixture Show/Fixture.Show.S01E01.mkv"),
            "episode one",
        );
        std::fs::create_dir_all(outside.join("real/deep")).unwrap();
        std::os::unix::fs::symlink(outside.join("real/deep"), outside.join("store/hop")).unwrap();
        let link = library.join("Fixture Show");
        std::os::unix::fs::symlink(outside.join("store/hop/../Fixture Show"), &link).unwrap();

        convert(&link).unwrap();

        assert_eq!(
            tree(&link),
            vec![(
                PathBuf::from("Fixture.Show.S01E01.mkv"),
                format!(
                    "link {}",
                    outside
                        .join("real/Fixture Show/Fixture.Show.S01E01.mkv")
                        .display()
                )
            )]
        );
    }

    /// A linked folder inside the linked folder that leads into a folder
    /// already reproduced, or up to one that holds it, is left out.
    #[test]
    fn a_nested_link_into_a_folder_already_mirrored_is_left_out() {
        let library = tempfile::tempdir().unwrap();
        let library = std::fs::canonicalize(library.path()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        let outside = std::fs::canonicalize(outside.path()).unwrap();
        let show = outside.join("store/Fixture Show");
        write(
            &show.join("Season 01/Fixture.Show.S01E01.mkv"),
            "episode one",
        );
        std::os::unix::fs::symlink(show.join("Season 01"), show.join("Again")).unwrap();
        std::os::unix::fs::symlink(outside.join("store"), show.join("Up")).unwrap();
        let link = library.join("Fixture Show");
        std::os::unix::fs::symlink(&show, &link).unwrap();

        convert(&link).unwrap();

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
            ]
        );
    }

    /// The folder is pointed elsewhere after it was read: the conversion
    /// stops before setting it aside and leaves it as it now is.
    #[test]
    fn a_link_changed_before_it_is_set_aside_is_left_as_it_is() {
        let library = tempfile::tempdir().unwrap();
        let library = std::fs::canonicalize(library.path()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        let outside = std::fs::canonicalize(outside.path()).unwrap();
        let show = outside_show(&outside);
        write(&outside.join("other/Other.S01E01.mkv"), "other");
        let link = library.join("Fixture Show");
        std::os::unix::fs::symlink(&show, &link).unwrap();
        let raw = std::fs::read_link(&link).unwrap();
        let plan = plan_blocking(&Disk::process(), &link, &show, &show, false)
            .map_err(|stop| stop.into_error(&link))
            .unwrap();
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(outside.join("other"), &link).unwrap();
        let before = tree(&outside);

        let error = execute_blocking(&link, &raw, &plan, &Names::of(&link).unwrap()).unwrap_err();

        assert_eq!(
            error.validation_reason(),
            Some(reasons::LINKED_FOLDER_CONVERSION_FAILED)
        );
        assert_eq!(
            tree(&library),
            vec![(
                PathBuf::from("Fixture Show"),
                format!("link {}", outside.join("other").display())
            )]
        );
        assert_eq!(tree(&outside), before);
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
