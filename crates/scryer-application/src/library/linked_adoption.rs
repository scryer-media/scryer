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
//! [`adopting`]. The scan's boundary verification accepts those folders. The
//! claim or creation of the title checks and plans their conversion with
//! [`adopt_pending`] after every other check has passed, and converts them
//! with [`convert_adopted`] only once the catalog records the folder for the
//! title, so a folder is never converted for a title that did not get it.

use std::ffi::{OsStr, OsString};
use std::future::Future;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::disk::{
    Disk, DiskError, EntryKind, LinkFolderPlan, LinkRead, LinkResolution, LinkSwap, LinkSwapNames,
    LinkSwapSettle, Offloaded, offload,
};
use crate::error_reasons::folder_ownership::FolderOwnershipReason;
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::{AppError, AppResult, AppUseCase};

/// The folder being filled while a linked folder is converted.
const STAGING_PREFIX: &str = ".scryer-linked-staging-";
/// The folder link, renamed aside while the filled folder takes its name.
const ASIDE_PREFIX: &str = ".scryer-linked-aside-";
/// The longest file name the common filesystems hold, in bytes.
const MAX_NAME_BYTES: usize = 255;

crate::reason_codes! {
    /// Why a linked folder is not converted.
    pub enum LinkedFolderReason {
        /// It points at a library root, at a folder that holds one, or at a
        /// folder inside one.
        TargetInLibrary => "LIBRARY_LINKED_FOLDER_TARGET_IN_LIBRARY",
        /// It points at a title's recorded folder, at a folder inside one, or
        /// at a folder that holds one.
        TargetInTitleFolder => "LIBRARY_LINKED_FOLDER_TARGET_IN_TITLE_FOLDER",
        /// The folder it points at cannot be read.
        TargetUnavailable => "LIBRARY_LINKED_FOLDER_TARGET_UNAVAILABLE",
        /// The library's filesystem cannot hold the links it is converted
        /// into.
        LinksNotSupported => "LIBRARY_LINKED_FOLDER_LINKS_NOT_SUPPORTED",
        /// The conversion failed and was undone.
        ConversionFailed => "LIBRARY_LINKED_FOLDER_CONVERSION_FAILED",
    }
}

impl LinkedFolderReason {
    /// Whether the refusal stays true until the link is pointed somewhere
    /// else: a background refresh does not try these again while the link
    /// reads as it did. Any other refusal may pass on the next try.
    pub(crate) const fn is_lasting(self) -> bool {
        match self {
            Self::TargetInLibrary | Self::TargetInTitleFolder | Self::LinksNotSupported => true,
            Self::TargetUnavailable | Self::ConversionFailed => false,
        }
    }
}

/// The linked folder refusal `error` is, if it is one.
pub(crate) fn refusal_reason(error: &AppError) -> Option<LinkedFolderReason> {
    error
        .validation_reason()
        .and_then(LinkedFolderReason::parse)
}

/// Whether `error` is a linked folder refusal.
pub(crate) fn is_refusal(error: &AppError) -> bool {
    refusal_reason(error).is_some()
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
    #[cfg(all(test, unix))]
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
                    .all_library_root_paths()
                    .await?
                    .iter()
                    .map(|root| stored_path_to_path_buf(root))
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
    /// Found by the scan, not yet checked.
    pending: Mutex<Vec<LinkedFolder>>,
    /// Checked and planned, waiting for the catalog to record their folder.
    prepared: Mutex<Vec<Prepared>>,
    /// Whether a folder of this candidate was converted.
    converted: std::sync::atomic::AtomicBool,
    /// The first refusal of a conversion after its folder was recorded.
    refused: Mutex<Option<AppError>>,
    roots: ResolvedRoots,
}

/// What became of a scan candidate's linked folders.
#[derive(Debug, Default)]
pub(crate) struct Adopted {
    /// A folder was converted.
    pub(crate) converted: bool,
    /// A folder recorded for a title could not be converted and stays a
    /// link: the first such refusal. A refusal before the folder was
    /// recorded fails the candidate's work instead.
    pub(crate) refused: Option<AppError>,
}

tokio::task_local! {
    static ADOPTION: Arc<Adoption>;
}

fn locked<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poison| poison.into_inner())
}

/// Run `work`, the matching of one scan candidate, with its linked folders
/// waiting to be converted when a title is created for them or claims them.
/// Also says what became of them. A folder checked but never recorded for a
/// title is left as the link it is.
pub(crate) async fn adopting<F: Future>(
    linked: Vec<LinkedFolder>,
    roots: &ResolvedRoots,
    work: F,
) -> (F::Output, Adopted) {
    if linked.is_empty() {
        return (work.await, Adopted::default());
    }
    let adoption = Arc::new(Adoption {
        pending: Mutex::new(linked),
        prepared: Mutex::new(Vec::new()),
        converted: std::sync::atomic::AtomicBool::new(false),
        refused: Mutex::new(None),
        roots: roots.clone(),
    });
    let output = ADOPTION.scope(adoption.clone(), work).await;
    let left = locked(&adoption.prepared).len();
    if left > 0 {
        tracing::debug!(
            folders = left,
            "left linked title folders as links: no title recorded them"
        );
    }
    let refused = locked(&adoption.refused).take();
    (
        output,
        Adopted {
            converted: adoption
                .converted
                .load(std::sync::atomic::Ordering::Relaxed),
            refused,
        },
    )
}

/// Whether the linked folder `child` is one the scan converts before a title
/// claims it, or lies inside one.
pub(crate) fn linked_child_accepted(child: &Path) -> bool {
    ADOPTION
        .try_with(|adoption| {
            locked(&adoption.pending)
                .iter()
                .map(|linked| &linked.path)
                .chain(locked(&adoption.prepared).iter().map(|ready| &ready.folder))
                .any(|linked| child.starts_with(linked))
        })
        .unwrap_or(false)
}

/// Check and plan the conversion of the linked folders waiting in this scan
/// candidate, those at or inside `within` or all of them, just before a title
/// is created for them or records them. Nothing on disk changes: a refusal
/// of any one refuses them all, and [`convert_adopted`] converts them once
/// the catalog records their folder. Outside a scan, or with nothing
/// waiting, nothing happens.
pub(crate) async fn adopt_pending(app: &AppUseCase, within: Option<&Path>) -> AppResult<()> {
    let Ok(adoption) = ADOPTION.try_with(Arc::clone) else {
        return Ok(());
    };
    let taken: Vec<LinkedFolder> = {
        let mut pending = locked(&adoption.pending);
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
    let mut prepared = Vec::with_capacity(taken.len());
    for linked in &taken {
        if let Some(ready) = prepare_linked_folder(app, linked, &roots).await? {
            prepared.push(ready);
        }
    }
    locked(&adoption.prepared).extend(prepared);
    Ok(())
}

/// Convert the linked folders [`adopt_pending`] checked, those at or inside
/// `within` or all of them, now that the catalog records their folder for a
/// title. A conversion that fails leaves the folder link as it was and
/// returns the first refusal; the title keeps its folder either way.
pub(crate) async fn convert_adopted(within: Option<&Path>) -> AppResult<()> {
    let Ok(adoption) = ADOPTION.try_with(Arc::clone) else {
        return Ok(());
    };
    let taken: Vec<Prepared> = {
        let mut prepared = locked(&adoption.prepared);
        let (taken, kept) = std::mem::take(&mut *prepared)
            .into_iter()
            .partition(|ready| within.is_none_or(|within| ready.folder.starts_with(within)));
        *prepared = kept;
        taken
    };
    let mut first_refusal = None;
    for ready in taken {
        let folder = ready.folder.clone();
        match convert(ready).await {
            Ok(true) => adoption
                .converted
                .store(true, std::sync::atomic::Ordering::Relaxed),
            Ok(false) => {}
            Err(error) => {
                tracing::warn!(
                    folder = %folder.display(),
                    error = %error,
                    "a linked title folder was not converted; it stays a link"
                );
                first_refusal.get_or_insert(error);
            }
        }
    }
    if let Some(error) = &first_refusal {
        locked(&adoption.refused).get_or_insert_with(|| error.clone());
    }
    first_refusal.map_or(Ok(()), Err)
}

/// Folders this process is converting now, by the folder's real path: its
/// parent resolved, then its own name. A scan that lists their parent
/// meanwhile, by any spelling, leaves their conversion names alone.
static CONVERTING: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<PathBuf>>> =
    std::sync::LazyLock::new(Default::default);

/// Holds a folder in [`CONVERTING`] until dropped.
struct Converting(PathBuf);

impl Converting {
    fn claim(key: &Path) -> Option<Self> {
        locked(&CONVERTING)
            .insert(key.to_path_buf())
            .then(|| Self(key.to_path_buf()))
    }
}

/// Hold `folder` as being converted until the guard drops, as a conversion
/// under way elsewhere in the process does.
#[cfg(all(test, unix))]
pub(crate) fn hold_converting_for_test(folder: &Path) -> impl Drop {
    Converting::claim(&converting_key(&Disk::process(), folder)).expect("folder is free")
}

impl Drop for Converting {
    fn drop(&mut self) {
        locked(&CONVERTING).remove(&self.0);
    }
}

/// The key [`CONVERTING`] holds `folder` under: its parent resolved, then
/// its own name. The folder as given when its parent cannot be resolved.
fn converting_key(disk: &Disk, folder: &Path) -> PathBuf {
    match (folder.parent(), folder.file_name()) {
        (Some(parent), Some(name)) => disk
            .canonicalize_blocking(parent)
            .map(|parent| parent.join(name))
            .unwrap_or_else(|_| folder.to_path_buf()),
        _ => folder.to_path_buf(),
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
fn names_of(folder: &Path) -> Option<LinkSwapNames> {
    Some(LinkSwapNames {
        staging: named(folder, STAGING_PREFIX)?,
        aside: named(folder, ASIDE_PREFIX)?,
    })
}

/// The two names a conversion of `folder` works under, or the refusal of a
/// folder whose name cannot carry them: one that is not valid Unicode, which
/// a conversion cut short could not be settled by, or one too long.
fn conversion_names(folder: &Path) -> AppResult<LinkSwapNames> {
    if folder.file_name().and_then(OsStr::to_str).is_none() {
        return Err(refused(
            LinkedFolderReason::ConversionFailed,
            folder,
            "its name is not valid Unicode; rename it to convert it",
        ));
    }
    names_of(folder).ok_or_else(|| {
        refused(
            LinkedFolderReason::ConversionFailed,
            folder,
            format_args!(
                "its name is too long to convert; shorten it to at most {} bytes",
                MAX_NAME_BYTES - STAGING_PREFIX.len().max(ASIDE_PREFIX.len())
            ),
        )
    })
}

/// Whether `name` is one a conversion builds. Compared by bytes, so a name
/// that is not valid Unicode is recognised too.
pub(crate) fn is_leftover_name(name: &OsStr) -> bool {
    let bytes = name.as_encoded_bytes();
    [STAGING_PREFIX, ASIDE_PREFIX]
        .iter()
        .any(|prefix| bytes.len() > prefix.len() && bytes.starts_with(prefix.as_bytes()))
}

/// The folder name a Scryer-built conversion name belongs to. A folder whose
/// name is not valid Unicode is never converted, so only such a name is
/// settled; any other is left as it is.
pub(crate) fn leftover_base_name(name: &OsStr) -> Option<OsString> {
    let name = name.to_str()?;
    [STAGING_PREFIX, ASIDE_PREFIX]
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .filter(|base| !base.is_empty())
        .map(OsString::from)
}

fn overlaps(left: &Path, right: &Path) -> bool {
    left.starts_with(right) || right.starts_with(left)
}

fn refused(reason: LinkedFolderReason, folder: &Path, why: impl std::fmt::Display) -> AppError {
    AppError::validation_refused(
        reason.code(),
        format!("linked folder {}: {why}", folder.display()),
    )
}

fn unavailable(folder: &Path, error: impl std::fmt::Display) -> AppError {
    refused(
        LinkedFolderReason::TargetUnavailable,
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
            LinkedFolderReason::ConversionFailed,
            folder,
            "the conversion did not finish",
        )),
    }
}

/// Whether any of `folders` is a recorded title's folder, lies inside one or
/// holds one: one catalog check for all of them. The folders must not
/// overlap one another, or the catalog reads them as two claims of one
/// folder.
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
                error
                    .validation_reason()
                    .and_then(FolderOwnershipReason::from_code),
                Some(
                    FolderOwnershipReason::FolderAlreadyOwnedTitle
                        | FolderOwnershipReason::FolderOverlapsFolderOwnedTitle
                )
            ) =>
        {
            Ok(true)
        }
        Err(error) => Err(error),
    }
}

/// A linked folder checked and planned, ready to convert.
struct Prepared {
    folder: PathBuf,
    /// The link's own target when it was checked.
    raw: PathBuf,
    plan: LinkFolderPlan,
    names: LinkSwapNames,
}

/// Check the linked folder `linked` and plan its conversion into a real
/// folder of links. `None` for a folder that is no longer a link. Nothing on
/// disk changes.
async fn prepare_linked_folder(
    app: &AppUseCase,
    linked: &LinkedFolder,
    roots: &[PathBuf],
) -> AppResult<Option<Prepared>> {
    let folder = linked.path.as_path();
    let disk = Disk::process();
    let link = match disk.resolve_link(folder).await {
        LinkResolution::Resolved(link) => link,
        LinkResolution::NotALink | LinkResolution::Missing => return Ok(None),
        LinkResolution::LeadsNowhere { .. } => {
            return Err(unavailable(folder, "nothing is there"));
        }
        LinkResolution::Unreachable(error) => return Err(unavailable(folder, error.words())),
    };
    if link.kind != EntryKind::Directory {
        return Err(unavailable(folder, "it is not a folder"));
    }
    // A folder resolved earlier in the scan is converted only while the link
    // still resolves to it.
    if linked
        .resolved
        .as_ref()
        .is_some_and(|resolved| *resolved != link.resolved)
    {
        return Err(refused(
            LinkedFolderReason::ConversionFailed,
            folder,
            "the link changed while the scan read it",
        ));
    }
    if overlaps_a_root(&link.spelled, roots) || overlaps_a_root(&link.resolved, roots) {
        return Err(refused(
            LinkedFolderReason::TargetInLibrary,
            folder,
            "it points at a library root or a folder inside one",
        ));
    }
    let in_title_folder = || {
        refused(
            LinkedFolderReason::TargetInTitleFolder,
            folder,
            "it points at a title's folder or a folder that holds one",
        )
    };
    // Two spellings of one folder are checked apart: the catalog would read
    // them as two claims of one folder.
    if overlaps_a_title_folder(app, &[link.resolved.as_path()]).await?
        || (link.spelled != link.resolved
            && overlaps_a_title_folder(app, &[link.spelled.as_path()]).await?)
    {
        return Err(in_title_folder());
    }
    let names = conversion_names(folder)?;
    // The files are linked under the target as the link spells it when that
    // spelling resolves to the same folder, and under the resolved folder
    // otherwise, so no link passes through another.
    let source = if link.spelling_resolves_alike {
        link.spelled.clone()
    } else {
        link.resolved.clone()
    };
    let (plan, nested) = plan(&disk, &source, &link.resolved)
        .await
        .map_err(|stop| stop.into_error(folder))?;
    if nested
        .iter()
        .any(|resolved| overlaps_a_root(resolved, roots))
    {
        return Err(refused(
            LinkedFolderReason::TargetInLibrary,
            folder,
            "a linked folder inside it points at a library root or a folder inside one",
        ));
    }
    // The nested folders never overlap one another, or each other's place in
    // the plan: one check answers for all of them.
    let nested = nested.iter().map(PathBuf::as_path).collect::<Vec<_>>();
    if overlaps_a_title_folder(app, &nested).await? {
        return Err(refused(
            LinkedFolderReason::TargetInTitleFolder,
            folder,
            "a linked folder inside it points at a title's folder or a folder that holds one",
        ));
    }
    Ok(Some(Prepared {
        folder: folder.to_path_buf(),
        raw: link.raw,
        plan,
        names,
    }))
}

/// Swap the folder of links `ready` plans in for its folder link. `false`
/// when another conversion of the same folder is under way, which this one
/// leaves to finish, or when another one finished it since it was checked.
async fn convert(ready: Prepared) -> AppResult<bool> {
    let folder = ready.folder.clone();
    let converted = offloaded(&folder, move || {
        let disk = Disk::process();
        let Some(_converting) = Converting::claim(&converting_key(&disk, &ready.folder)) else {
            return Ok(false);
        };
        // A scan that checked the link before another converted it finds a
        // real folder now: one read without following.
        if disk
            .uncached_blocking(&ready.folder)
            .is(EntryKind::Directory)
        {
            return Ok(false);
        }
        let failed = |why: &dyn std::fmt::Display| {
            refused(
                LinkedFolderReason::ConversionFailed,
                &ready.folder,
                format_args!("the conversion failed and was undone: {why}"),
            )
        };
        match disk.replace_link_with_folder_blocking(
            &ready.folder,
            &ready.raw,
            &ready.plan,
            &ready.names,
        ) {
            LinkSwap::Replaced => Ok(true),
            LinkSwap::LinkChanged => Err(refused(
                LinkedFolderReason::ConversionFailed,
                &ready.folder,
                "the folder changed while it was converted",
            )),
            LinkSwap::LinksNotPossible => Err(MirrorStop::NotPossible.into_error(&ready.folder)),
            LinkSwap::Failed { error, left } => {
                if !left.is_empty() {
                    tracing::warn!(
                        folder = %ready.folder.display(),
                        left = ?left,
                        "a linked folder conversion left names for the next scan to settle"
                    );
                }
                Err(failed(&error))
            }
        }
    })
    .await?;
    if converted {
        tracing::info!(
            folder = %folder.display(),
            "converted a linked title folder into a folder of links"
        );
    }
    Ok(converted)
}

/// What stopped a plan.
enum MirrorStop {
    NotPossible,
    /// An entry inside the folder leads nowhere.
    Dead(PathBuf),
    /// What a link inside the folder leads to cannot be read.
    Unreadable(PathBuf),
    /// The folder nests deeper than a conversion reproduces.
    TooDeep(PathBuf),
    Failed(DiskError),
}

impl MirrorStop {
    fn into_error(self, folder: &Path) -> AppError {
        match self {
            Self::NotPossible => refused(
                LinkedFolderReason::LinksNotSupported,
                folder,
                "the library's filesystem cannot hold links",
            ),
            Self::Dead(entry) => refused(
                LinkedFolderReason::TargetUnavailable,
                folder,
                format_args!("{} inside it leads nowhere", entry.display()),
            ),
            Self::Unreadable(entry) => unavailable(
                folder,
                format_args!("what {} inside it leads to cannot be read", entry.display()),
            ),
            Self::TooDeep(entry) => refused(
                LinkedFolderReason::ConversionFailed,
                folder,
                format_args!(
                    "{} lies more than {MAX_DEPTH} folders deep inside it",
                    entry.display()
                ),
            ),
            Self::Failed(error) if error.reason() == crate::disk::reason::DISK_PATH_MISSING => {
                unavailable(folder, error.words())
            }
            Self::Failed(error) => refused(
                LinkedFolderReason::ConversionFailed,
                folder,
                format_args!("the folder it points at could not be read: {error}"),
            ),
        }
    }
}

/// Plan the conversion of a linked folder from `source`, the folder it
/// resolves to as `resolved`. Also returns the folders linked folders inside
/// it resolve to. Every entry must be reproduced: one that leads nowhere,
/// cannot be read or lies too deep stops the plan. Each listing and each
/// read through a link is bounded by the disk service, so a target that
/// stops answering stops the plan instead of holding it.
///
/// A linked folder that resolves into a folder already reproduced, or holds
/// one, is left out, as it would repeat files or lead back up the tree.
async fn plan(
    disk: &Disk,
    source: &Path,
    resolved: &Path,
) -> Result<(LinkFolderPlan, Vec<PathBuf>), MirrorStop> {
    let mut plan = LinkFolderPlan::default();
    let mut mirrored = vec![resolved.to_path_buf()];
    let mut pending = vec![(source.to_path_buf(), PathBuf::new(), 0usize)];
    while let Some((dir, placed, depth)) = pending.pop() {
        let entries = disk
            .visit(dir, Vec::new(), |entries, entry| {
                entries.push(entry.map(|visited| {
                    let kind = visited.kind();
                    (visited.into_path(), kind)
                }));
                ControlFlow::Continue(())
            })
            .await
            .map_err(MirrorStop::Failed)?;
        for entry in entries {
            let (path, kind) = entry.map_err(MirrorStop::Failed)?;
            let Some(name) = path.file_name() else {
                continue;
            };
            let at = placed.join(name);
            let kind = kind.map_err(MirrorStop::Failed)?;
            let folder_at = |plan: &mut LinkFolderPlan| {
                if depth >= MAX_DEPTH {
                    return Err(MirrorStop::TooDeep(at.clone()));
                }
                plan.folders.push(at.clone());
                Ok(())
            };
            match kind {
                EntryKind::Directory => {
                    folder_at(&mut plan)?;
                    pending.push((path, at, depth + 1));
                }
                EntryKind::Symlink => {
                    let reading = disk.follow(&path).await;
                    if reading.is(EntryKind::Directory) {
                        let resolved =
                            disk.canonicalize(&path).await.map_err(MirrorStop::Failed)?;
                        if mirrored.iter().any(|done| overlaps(done, &resolved)) {
                            continue;
                        }
                        folder_at(&mut plan)?;
                        mirrored.push(resolved.clone());
                        pending.push((resolved, at, depth + 1));
                    } else {
                        match reading.exists() {
                            Some(true) => plan.links.push((at, path)),
                            Some(false) => return Err(MirrorStop::Dead(at)),
                            None => return Err(MirrorStop::Unreadable(at)),
                        }
                    }
                }
                // A file, or anything else a link can point at, is linked.
                EntryKind::File | EntryKind::Other => plan.links.push((at, path)),
            }
        }
    }
    mirrored.remove(0);
    Ok((plan, mirrored))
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
    let Some(_converting) = Converting::claim(&converting_key(disk, &folder)) else {
        return false;
    };
    let Some(names) = names_of(&folder) else {
        return false;
    };
    disk.settle_link_swap_blocking(&folder, &names) != LinkSwapSettle::LeftAsIs
}

/// The targets the links among `linked` read now, as one text to keep with
/// a refusal and compare later: each link's path and its own target. `None`
/// when any of them cannot be read as a link.
pub(crate) async fn link_targets(linked: &[LinkedFolder]) -> Option<String> {
    if linked.is_empty() {
        return None;
    }
    let disk = Disk::process();
    let mut targets = Vec::with_capacity(linked.len());
    for folder in linked {
        let LinkRead::Link(raw) = disk.read_link_at(&folder.path).await else {
            return None;
        };
        targets.push(format!(
            "{}\u{0}{}",
            path_to_stored_string(&folder.path),
            path_to_stored_string(&raw)
        ));
    }
    targets.sort();
    Some(targets.join("\n"))
}
#[cfg(all(test, unix))]
mod tests {
    use super::*;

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
        assert!(conversion_names(&Path::new("/lib").join(&fits)).is_ok());
        assert_eq!(
            conversion_names(&Path::new("/lib").join(&too_long))
                .unwrap_err()
                .validation_reason(),
            Some(LinkedFolderReason::ConversionFailed.code())
        );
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

    /// A show kept outside the library: a season, a sidecar and a subfolder
    /// reached through its own link.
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
        show
    }

    fn convert(link: &Path) -> AppResult<()> {
        let LinkResolution::Resolved(resolved) = Disk::process().resolve_link_blocking(link) else {
            panic!("not a link to a folder");
        };
        let source = if resolved.spelling_resolves_alike {
            resolved.spelled.clone()
        } else {
            resolved.resolved.clone()
        };
        convert_with(link, &resolved.raw, &source, &resolved.resolved)
    }

    fn convert_with(link: &Path, raw: &Path, source: &Path, resolved: &Path) -> AppResult<()> {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let (plan, _) = runtime
            .block_on(plan(&Disk::process(), source, resolved))
            .map_err(|stop| stop.into_error(link))?;
        drop(runtime);
        swap(link, raw, plan).map(drop)
    }

    fn swap(link: &Path, raw: &Path, plan: LinkFolderPlan) -> AppResult<bool> {
        let ready = Prepared {
            folder: link.to_path_buf(),
            raw: raw.to_path_buf(),
            plan,
            names: conversion_names(link).unwrap(),
        };
        tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(super::convert(ready))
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
            Some(LinkedFolderReason::TargetUnavailable.code())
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
        let (plan, _) = tokio::runtime::Runtime::new()
            .unwrap()
            .block_on(plan(&Disk::process(), &show, &show))
            .map_err(|stop| stop.into_error(&link))
            .unwrap();
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(outside.join("other"), &link).unwrap();
        let before = tree(&outside);

        let error = swap(&link, &raw, plan).unwrap_err();

        assert_eq!(
            error.validation_reason(),
            Some(LinkedFolderReason::ConversionFailed.code())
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
        /// The rename fallback reserved the folder's name with an empty
        /// folder and stopped before the filled folder replaced it.
        InsideTheRenameFallback,
        BeforeRemovingTheLink,
    }

    #[test]
    fn a_conversion_cut_short_is_finished_or_undone_by_name() {
        for cut in [
            CutShort::WhileFilling,
            CutShort::AfterSettingTheLinkAside,
            CutShort::BetweenTheRenames,
            CutShort::InsideTheRenameFallback,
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
                CutShort::InsideTheRenameFallback => {
                    fill(&staging);
                    std::fs::rename(&link, &aside).unwrap();
                    std::fs::create_dir(&link).unwrap();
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
                CutShort::BetweenTheRenames
                | CutShort::InsideTheRenameFallback
                | CutShort::BeforeRemovingTheLink => {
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
        // Not the shape a fill leaves: the links in it are kept too.
        assert_eq!(
            std::fs::read_link(staging.join("tvshow.nfo")).unwrap(),
            show.join("tvshow.nfo")
        );
        assert_eq!(std::fs::read_link(&link).unwrap(), show);
        // A staging folder already there is left for the next scan, and the
        // conversion does not start over it.
        assert_eq!(
            convert(&link).unwrap_err().validation_reason(),
            Some(LinkedFolderReason::ConversionFailed.code())
        );
        assert_eq!(std::fs::read_link(&link).unwrap(), show);
        assert_eq!(
            std::fs::read_to_string(staging.join("Season 01/notes.txt")).unwrap(),
            "operator notes"
        );
    }

    /// A link inside the folder that leads nowhere refuses the whole
    /// conversion: the folder link stays as it is and nothing is built.
    #[test]
    fn a_dead_entry_inside_the_target_refuses_the_conversion() {
        let library = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let show = outside_show(outside.path());
        std::os::unix::fs::symlink(outside.path().join("gone.mkv"), show.join("dead.mkv")).unwrap();
        let link = library.path().join("Fixture Show");
        std::os::unix::fs::symlink(&show, &link).unwrap();
        let before = tree(outside.path());

        let error = convert(&link).unwrap_err();

        assert_eq!(
            error.validation_reason(),
            Some(LinkedFolderReason::TargetUnavailable.code())
        );
        assert_eq!(
            tree(library.path()),
            vec![(
                PathBuf::from("Fixture Show"),
                format!("link {}", show.display())
            )]
        );
        assert_eq!(tree(outside.path()), before);
    }

    /// A folder nested deeper than a conversion reproduces refuses the
    /// whole conversion rather than leaving its contents out.
    #[test]
    fn a_folder_nested_beyond_the_depth_cap_refuses_the_conversion() {
        let library = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let show = outside.path().join("store/Fixture Show");
        let mut deep = show.clone();
        for level in 0..=MAX_DEPTH {
            deep = deep.join(format!("d{level}"));
        }
        write(&deep.join("Fixture.Show.S01E01.mkv"), "episode one");
        let link = library.path().join("Fixture Show");
        std::os::unix::fs::symlink(&show, &link).unwrap();

        let error = convert(&link).unwrap_err();

        assert_eq!(
            error.validation_reason(),
            Some(LinkedFolderReason::ConversionFailed.code())
        );
        assert!(
            std::fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            std::fs::symlink_metadata(library.path().join(".scryer-linked-staging-Fixture Show"))
                .is_err()
        );
    }

    /// A folder whose name is not valid Unicode is refused before anything
    /// is built, since a conversion cut short could not be settled by name.
    #[test]
    fn a_folder_name_that_is_not_unicode_is_refused() {
        use std::os::unix::ffi::OsStrExt;
        let folder = Path::new("/lib").join(OsStr::from_bytes(b"Fixture \xff Show"));
        assert_eq!(
            conversion_names(&folder).unwrap_err().validation_reason(),
            Some(LinkedFolderReason::ConversionFailed.code())
        );
    }

    /// Two spellings of one folder take the same conversion key, so a
    /// conversion by one leaves the other's names alone.
    #[test]
    fn converting_is_keyed_by_the_folder_s_real_path() {
        let library = tempfile::tempdir().unwrap();
        let library = std::fs::canonicalize(library.path()).unwrap();
        let via = library.with_file_name(format!(
            "{}-via",
            library.file_name().unwrap().to_string_lossy()
        ));
        std::os::unix::fs::symlink(&library, &via).unwrap();
        let disk = Disk::process();
        let real = converting_key(&disk, &library.join("Fixture Show"));
        let spelled = converting_key(&disk, &via.join("Fixture Show"));
        std::fs::remove_file(&via).unwrap();
        assert_eq!(real, spelled);
        let claim = Converting::claim(&real).unwrap();
        assert!(Converting::claim(&spelled).is_none());
        drop(claim);
        assert!(Converting::claim(&spelled).is_some());
    }
}
