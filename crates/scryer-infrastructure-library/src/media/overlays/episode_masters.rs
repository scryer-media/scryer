//! Episode master files under the overlay data root:
//!
//! ```text
//! overlays/episodes/{title_id}/{episode_id}.master.webp   the master
//! overlays/episodes/{title_id}/{episode_id}.small.webp    in-app copy
//! overlays/episodes/{title_id}/{episode_id}.overlay.webp        overlay
//! overlays/episodes/{title_id}/{episode_id}.overlay-small.webp  in-app copy
//! ```
//!
//! An overlay is drawn onto the decoded master and encoded once, so an
//! episode image goes through at most two lossy encodes; the overlay's
//! in-app copy is shrunk from the drawn pixels, never from encoded bytes.
//! The overlay carries Scryer's marker, so a media server sent it as it is
//! still shows an image Scryer knows as its own; the master carries none.
//!
//! Names are built from ids alone, each checked to be ASCII letters, digits,
//! `-` and `_`; nothing from upstream text reaches a path. Files are only
//! ever replaced by an atomic rename. A write that fails removes its own
//! temporary file. Otherwise a file goes only through
//! [`EpisodeMasterFiles::remove_master_files`], which the master loop calls
//! for files a sweep listed whose episode has no master row, ignoring
//! letter case. The name is built again from the ids. The title directory
//! is opened again without following a link and held while its files go:
//! on Unix each is checked and removed relative to the held directory, on
//! Windows by its path while the held handle keeps the directory from being
//! removed or renamed. Only a regular file is removed, and a title
//! directory left empty is removed by path without recursion, which never
//! follows a link at its name. A link at a title directory's name, whether
//! there at the listing or put there before the removal, is refused and
//! nothing behind it is read or removed. Links in the components above a
//! title directory (the data directory, `overlays`, `episodes`) are
//! followed as any lookup follows them. A sweep lists, inside each title
//! directory, names of the exact master shape; temporary files and other
//! names are counted and left alone. All file work goes through the disk
//! owner.
//!
//! The source still comes through the overlay source fetch, so it keeps the
//! title-image transport policy: public targets only, no redirects, bounded
//! size and retries. Decoding, resizing and encoding run on the artwork pool.

use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use async_trait::async_trait;
use scryer_application::disk::{
    Access, Disk, DiskError, FileInFolderRemoval, FolderFilesRemoval, FolderVisit, Parents,
    Removal, Remove, Replace, reason,
};
use scryer_application::overlays::{
    EPISODE_MASTER_MAX_HEIGHT, EPISODE_MASTER_MAX_WIDTH, EPISODE_MASTER_SMALL_WIDTH,
    EPISODE_MASTER_WEBP_QUALITY, EpisodeMasterFileRef, EpisodeMasterFiles, EpisodeMasterImage,
    EpisodeMasterListing, EpisodeMasterMade, EpisodeMasterRemoval, EpisodeMasterSweep,
    EpisodeMasterVariant, fit_within,
};
use scryer_application::{AppError, AppResult, HashDomain, blake3_identity_hex_of_bytes};

use super::engine::{HttpOverlaySourceFetch, OverlaySourceFetch};
use super::render::{OverlayRenderer, marker_exif};
use super::template::EPISODE_BUILTIN_TEMPLATE;
use crate::media::images::pixels::{artwork_error, load};
use crate::media::images::processor::{HttpTitleImageProcessor, source_pixel_limit};
use scryer_image_processing::artwork::{resize, scaled_height};
use scryer_image_processing::codec::webp::{WebpChroma, encode_webp_lossy};
use scryer_image_processing::{Rgba8, Rgba8View};

const EPISODES_DIR: &str = "episodes";
const MAX_ID_LEN: usize = 128;

/// Episode masters: fetch, encode, store and read back.
pub struct EpisodeMasterEngine {
    root: PathBuf,
    fetcher: Arc<dyn OverlaySourceFetch>,
    processor: HttpTitleImageProcessor,
    renderer: OverlayRenderer,
}

impl EpisodeMasterEngine {
    /// `data_dir` is Scryer's data directory; masters live under
    /// `data_dir/overlays/episodes`.
    pub fn new(data_dir: &Path, fetcher: Arc<dyn OverlaySourceFetch>) -> Self {
        Self {
            root: data_dir.join("overlays").join(EPISODES_DIR),
            fetcher,
            processor: HttpTitleImageProcessor::shared(),
            renderer: OverlayRenderer::new(),
        }
    }

    pub fn with_http_fetch(data_dir: &Path) -> Self {
        Self::new(data_dir, Arc::new(HttpOverlaySourceFetch::default()))
    }

    fn title_dir(&self, title_id: &str) -> AppResult<PathBuf> {
        Ok(self.root.join(checked_id("title", title_id)?))
    }
}

/// The file name of one image of an episode's master.
pub(crate) fn master_file_name(
    episode_id: &str,
    variant: EpisodeMasterVariant,
) -> AppResult<String> {
    let episode_id = checked_id("episode", episode_id)?;
    Ok(match variant {
        EpisodeMasterVariant::Master => format!("{episode_id}.master.webp"),
        EpisodeMasterVariant::Small => format!("{episode_id}.small.webp"),
        EpisodeMasterVariant::Overlay => format!("{episode_id}.overlay.webp"),
        EpisodeMasterVariant::OverlaySmall => format!("{episode_id}.overlay-small.webp"),
    })
}

/// Whether `id` has the shape every id in a master path has.
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID_LEN
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

/// The episode id and variant of a master file name, when the name is
/// exactly one [`master_file_name`] builds.
fn parse_master_file_name(name: &str) -> Option<(&str, EpisodeMasterVariant)> {
    const SUFFIXES: [(&str, EpisodeMasterVariant); 4] = [
        (".master.webp", EpisodeMasterVariant::Master),
        (".small.webp", EpisodeMasterVariant::Small),
        (".overlay.webp", EpisodeMasterVariant::Overlay),
        (".overlay-small.webp", EpisodeMasterVariant::OverlaySmall),
    ];
    // An id never holds a `.`, so at most one suffix leaves a valid id.
    SUFFIXES.into_iter().find_map(|(suffix, variant)| {
        let episode_id = name.strip_suffix(suffix)?;
        valid_id(episode_id).then_some((episode_id, variant))
    })
}

fn checked_id<'a>(what: &str, id: &'a str) -> AppResult<&'a str> {
    if valid_id(id) {
        Ok(id)
    } else {
        Err(AppError::Validation(format!(
            "{what} id is not usable as an episode master path: {id:?}"
        )))
    }
}

/// The encoded master and small copy of one still.
pub(crate) struct EncodedMaster {
    pub(crate) master: (u32, u32, Vec<u8>),
    pub(crate) small: (u32, u32, Vec<u8>),
}

/// Decode a fetched still, fit it within the master bounds without ever
/// enlarging it, and encode the master and the small copy made from the
/// master's pixels: each is one resize from the decoded still or the master
/// and one lossy encode, so the small copy is never made from encoded
/// bytes. CPU work: run it on the artwork pool.
pub(crate) fn encode_master(bytes: &[u8]) -> AppResult<EncodedMaster> {
    let (_, source) = load(bytes, source_pixel_limit())?;
    let (width, height) = (source.width(), source.height());
    let (master_width, master_height) = fit_within(
        width,
        height,
        (EPISODE_MASTER_MAX_WIDTH, EPISODE_MASTER_MAX_HEIGHT),
    );
    let master = if (master_width, master_height) == (width, height) {
        source
    } else {
        let master = resize(source.view(), master_width, master_height).map_err(artwork_error)?;
        drop(source);
        master
    };
    let small_width = EPISODE_MASTER_SMALL_WIDTH.min(master_width);
    let small_height = scaled_height(master_width, master_height, small_width);
    let small_bytes = if small_width == master_width {
        encode_master_webp(master.view())?
    } else {
        let small: Rgba8 =
            resize(master.view(), small_width, small_height).map_err(artwork_error)?;
        encode_master_webp(small.view())?
    };
    let master_bytes = encode_master_webp(master.view())?;
    Ok(EncodedMaster {
        master: (master_width, master_height, master_bytes),
        small: (small_width, small_height, small_bytes),
    })
}

/// Draw `template_svg` onto a stored master and encode the overlay and its
/// in-app copy. The master is decoded straight into the canvas the template
/// is drawn on and that canvas is encoded as it is: the master's size is
/// kept, so there is no resize and no copy at full size. The in-app copy is
/// one resize from the drawn pixels. Each is the second and last lossy
/// encode of the image. The overlay carries Scryer's marker with
/// `input_hash`, since it is sent to media servers as it is; the in-app copy
/// never leaves Scryer. CPU work: run it on the artwork pool.
pub(crate) fn encode_overlay(
    renderer: &OverlayRenderer,
    master: &[u8],
    template_svg: &str,
    values: &BTreeMap<&'static str, String>,
    input_hash: &str,
) -> AppResult<EncodedMaster> {
    let composed = renderer.compose(master, template_svg, values)?;
    let (width, height) = (composed.width(), composed.height());
    let small_width = EPISODE_MASTER_SMALL_WIDTH.min(width);
    let small_height = scaled_height(width, height, small_width);
    let small_bytes = if small_width == width {
        encode_master_webp(composed.view())?
    } else {
        let small: Rgba8 =
            resize(composed.view(), small_width, small_height).map_err(artwork_error)?;
        encode_master_webp(small.view())?
    };
    let overlay_bytes = encode_episode_webp(composed.view(), Some(&marker_exif(input_hash)))?;
    Ok(EncodedMaster {
        master: (width, height, overlay_bytes),
        small: (small_width, small_height, small_bytes),
    })
}

/// Encode master pixels as lossy WebP at [`EPISODE_MASTER_WEBP_QUALITY`]:
/// the first of the two lossy generations an episode image goes through.
pub(crate) fn encode_master_webp(image: Rgba8View<'_>) -> AppResult<Vec<u8>> {
    encode_episode_webp(image, None)
}

/// Episode image pixels as lossy WebP at [`EPISODE_MASTER_WEBP_QUALITY`],
/// with `exif` attached when given.
fn encode_episode_webp(image: Rgba8View<'_>, exif: Option<&[u8]>) -> AppResult<Vec<u8>> {
    let packed;
    let data = match image.as_packed() {
        Some(data) => data,
        None => {
            packed = image.to_owned();
            packed.as_bytes()
        }
    };
    encode_webp_lossy(
        data,
        image.width(),
        image.height(),
        EPISODE_MASTER_WEBP_QUALITY,
        WebpChroma::Standard,
        exif,
    )
    .map_err(artwork_error)
}

fn stored_image(width: u32, height: u32, bytes: &[u8]) -> EpisodeMasterImage {
    EpisodeMasterImage {
        width,
        height,
        digest: blake3_identity_hex_of_bytes(HashDomain::EpisodeMasterBytes, bytes),
    }
}

#[async_trait]
impl EpisodeMasterFiles for EpisodeMasterEngine {
    async fn make_master(
        &self,
        title_id: &str,
        episode_id: &str,
        source_url: &str,
    ) -> AppResult<EpisodeMasterMade> {
        let dir = self.title_dir(title_id)?;
        let master_name = master_file_name(episode_id, EpisodeMasterVariant::Master)?;
        let small_name = master_file_name(episode_id, EpisodeMasterVariant::Small)?;
        let bytes = self.fetcher.fetch(source_url).await?;
        let encoded = self
            .processor
            .run_on_artwork_pool("episode master", move || encode_master(&bytes))
            .await?;
        let (master_width, master_height, master_bytes) = encoded.master;
        let (small_width, small_height, small_bytes) = encoded.small;
        let made = EpisodeMasterMade {
            master: stored_image(master_width, master_height, &master_bytes),
            small: stored_image(small_width, small_height, &small_bytes),
        };
        // The small copy first: a ready row needs both, and the row is only
        // written once both are in place.
        write_atomic(&dir, &small_name, small_bytes).await?;
        write_atomic(&dir, &master_name, master_bytes).await?;
        Ok(made)
    }

    fn overlay_template(&self) -> Option<&str> {
        Some(EPISODE_BUILTIN_TEMPLATE)
    }

    async fn render_overlay(
        &self,
        title_id: &str,
        episode_id: &str,
        template_svg: &str,
        values: BTreeMap<&'static str, String>,
        input_hash: &str,
    ) -> AppResult<EpisodeMasterImage> {
        let dir = self.title_dir(title_id)?;
        let overlay_name = master_file_name(episode_id, EpisodeMasterVariant::Overlay)?;
        let small_name = master_file_name(episode_id, EpisodeMasterVariant::OverlaySmall)?;
        let master = self
            .read_master(title_id, episode_id, EpisodeMasterVariant::Master)
            .await?
            .ok_or_else(|| AppError::Repository("episode master file is missing".into()))?;
        let renderer = self.renderer.clone();
        let template_svg = template_svg.to_string();
        let input_hash = input_hash.to_string();
        let encoded = self
            .processor
            .run_on_artwork_pool("episode overlay", move || {
                encode_overlay(&renderer, &master, &template_svg, &values, &input_hash)
            })
            .await?;
        let (width, height, overlay_bytes) = encoded.master;
        let (_, _, small_bytes) = encoded.small;
        let rendered = stored_image(width, height, &overlay_bytes);
        // The small copy first, as for the master: the row names the overlay
        // only once both are in place.
        write_atomic(&dir, &small_name, small_bytes).await?;
        write_atomic(&dir, &overlay_name, overlay_bytes).await?;
        Ok(rendered)
    }

    async fn read_master(
        &self,
        title_id: &str,
        episode_id: &str,
        variant: EpisodeMasterVariant,
    ) -> AppResult<Option<Vec<u8>>> {
        let path = self
            .title_dir(title_id)?
            .join(master_file_name(episode_id, variant)?);
        match Disk::process().read(path).await {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.reason() == reason::DISK_PATH_MISSING => Ok(None),
            Err(error) => Err(disk_error(error)),
        }
    }

    fn sweep(&self, title_ids: Option<Vec<String>>) -> Box<dyn EpisodeMasterSweep> {
        Box::new(DirectorySweep {
            root: self.root.clone(),
            wanted: title_ids.map(|ids| ids.into_iter().filter(|id| valid_id(id)).collect()),
            state: Some(SweepState::Unopened),
        })
    }

    async fn remove_master_files(&self, files: Vec<EpisodeMasterFileRef>) -> EpisodeMasterRemoval {
        let root = self.root.clone();
        let count = files.len();
        tokio::task::spawn_blocking(move || remove_files(&Disk::process(), &root, files))
            .await
            .unwrap_or_else(|error| {
                tracing::debug!(%error, "episode master removal did not run");
                EpisodeMasterRemoval {
                    failed: count,
                    ..EpisodeMasterRemoval::default()
                }
            })
    }
}

/// Where a sweep has got to.
enum SweepState {
    Unopened,
    /// The title names the root listing found, not yet listed.
    Listing(std::vec::IntoIter<String>),
    Done,
}

/// A sweep of `overlays/episodes`. The root is listed once, on the first
/// batch, keeping the names shaped like a title id; each batch then lists
/// at most `max_directories` of them, each once, opened without following a
/// link: a link or anything but a folder at such a name is refused by that
/// open and counted as foreign, so a symlinked title directory is never
/// listed and no probe is made per title. Inside a title directory only
/// names are read; the type of a file is read only if it comes up for
/// removal, relative to that directory opened again.
/// Named titles are found through the same root listing, never by opening a
/// path built from a name, so the same rules hold for them.
struct DirectorySweep {
    root: PathBuf,
    /// Only these title directories, when given.
    wanted: Option<std::collections::HashSet<String>>,
    /// `None` while a batch is being listed; a batch that never returns
    /// ends the sweep.
    state: Option<SweepState>,
}

#[async_trait]
impl EpisodeMasterSweep for DirectorySweep {
    async fn next_batch(
        &mut self,
        max_directories: usize,
    ) -> AppResult<Option<EpisodeMasterListing>> {
        let Some(state) = self.state.take() else {
            return Ok(None);
        };
        let root = self.root.clone();
        let mut wanted = self.wanted.take();
        let (state, wanted, listing) = tokio::task::spawn_blocking(move || {
            let disk = Disk::process();
            let (state, listing) =
                list_batch(&disk, &root, state, wanted.as_mut(), max_directories);
            (state, wanted, listing)
        })
        .await
        .map_err(|error| AppError::Repository(format!("episode master sweep stopped: {error}")))?;
        self.state = Some(state);
        self.wanted = wanted;
        listing
    }
}

/// List the next batch of title directories, at most `max_directories`.
fn list_batch(
    disk: &Disk,
    root: &Path,
    state: SweepState,
    wanted: Option<&mut std::collections::HashSet<String>>,
    max_directories: usize,
) -> (SweepState, AppResult<Option<EpisodeMasterListing>>) {
    let mut listing = EpisodeMasterListing::default();
    let mut titles = match state {
        SweepState::Done => return (SweepState::Done, Ok(None)),
        SweepState::Listing(titles) => titles,
        SweepState::Unopened => match list_root(disk, root, wanted, &mut listing) {
            Ok(Some(titles)) => titles.into_iter(),
            Ok(None) => return (SweepState::Done, Ok(None)),
            Err(error) => return (SweepState::Done, Err(error)),
        },
    };
    for title_id in titles.by_ref().take(max_directories) {
        list_title(disk, root, title_id, &mut listing);
    }
    let state = if titles.as_slice().is_empty() {
        SweepState::Done
    } else {
        SweepState::Listing(titles)
    };
    (state, Ok(Some(listing)))
}

/// The names in `root` shaped like a title id, in listing order, counting
/// into `listing` the entries that are not. `None` when there is no root.
/// No entry's kind is read here.
fn list_root(
    disk: &Disk,
    root: &Path,
    mut wanted: Option<&mut std::collections::HashSet<String>>,
    listing: &mut EpisodeMasterListing,
) -> AppResult<Option<Vec<String>>> {
    let all_found = |wanted: &Option<&mut std::collections::HashSet<String>>| {
        wanted.as_ref().is_some_and(|wanted| wanted.is_empty())
    };
    let mut titles = Vec::new();
    let mut failed = None;
    let visited = disk.visit_blocking(root, |entry| {
        if all_found(&wanted) {
            return ControlFlow::Break(());
        }
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                failed = Some(error);
                return ControlFlow::Break(());
            }
        };
        let Some(name) = entry.name().to_str() else {
            if wanted.is_none() {
                listing.foreign += 1;
            }
            return ControlFlow::Continue(());
        };
        if let Some(wanted) = wanted.as_mut()
            && !wanted.remove(name)
        {
            // Not a title asked for: another title's, or not a title's.
            return ControlFlow::Continue(());
        }
        // Whether it is a folder is learnt when it is opened, never
        // through a link; here only the name is read.
        if valid_id(name) {
            titles.push(name.to_string());
        } else {
            listing.foreign += 1;
        }
        if all_found(&wanted) {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    });
    match visited {
        Ok(()) => {}
        Err(error) if error.reason() == reason::DISK_PATH_MISSING => return Ok(None),
        Err(error) => return Err(disk_error(error)),
    }
    match failed {
        Some(error) => Err(disk_error(error)),
        None => Ok(Some(titles)),
    }
}

/// List one title directory into `listing`, by name alone: no entry's kind
/// is read here, so an idle sweep probes no file. The directory is opened
/// without following a link, so a link or anything but a folder at a title
/// directory's name is counted as foreign and nothing behind it is read.
fn list_title(disk: &Disk, root: &Path, title_id: String, listing: &mut EpisodeMasterListing) {
    let dir = root.join(&title_id);
    let mut broken = false;
    let mut found = EpisodeMasterListing::default();
    let visited = disk.visit_folder_unfollowed_blocking(&dir, |entry| {
        let Ok(entry) = entry else {
            broken = true;
            return ControlFlow::Break(());
        };
        match entry.name().to_str() {
            Some(name) if name.starts_with('.') && name.ends_with(".tmp") => {
                found.temporary += 1;
            }
            Some(name) => match parse_master_file_name(name) {
                Some((episode_id, variant)) => found.files.push(EpisodeMasterFileRef {
                    title_id: title_id.clone(),
                    episode_id: episode_id.to_string(),
                    variant,
                }),
                None => found.foreign += 1,
            },
            None => found.foreign += 1,
        }
        ControlFlow::Continue(())
    });
    match visited {
        FolderVisit::Listed => {
            listing.directories += 1;
            listing.unreadable += usize::from(broken);
            listing.files.append(&mut found.files);
            listing.temporary += found.temporary;
            listing.foreign += found.foreign;
        }
        FolderVisit::Link | FolderVisit::NotAFolder => listing.foreign += 1,
        // Gone since the root was listed.
        FolderVisit::NotFound => {}
        FolderVisit::Failed { .. } => listing.unreadable += 1,
    }
}

/// Remove master files, a title directory at a time, then each title
/// directory left empty. Names are built again from the ids. Each title
/// directory is opened without following a link and held while its files
/// are removed relative to it, so a link put at its name after the sweep
/// listed it is refused and nothing behind it is touched. Each name is read
/// once, without following a link, and only a regular file is removed: a
/// symlink, directory or anything else with a master's name is kept and
/// counted as foreign. That is one open per title directory, then one
/// lookup per name and one removal per regular file. [`Remove::EmptyDir`]
/// removes only an empty directory, so one holding anything else stays.
fn remove_files(
    disk: &Disk,
    root: &Path,
    files: Vec<EpisodeMasterFileRef>,
) -> EpisodeMasterRemoval {
    let mut removal = EpisodeMasterRemoval::default();
    let mut first_error: Option<AppError> = None;
    let mut titles: std::collections::BTreeMap<String, Vec<std::ffi::OsString>> =
        std::collections::BTreeMap::new();
    for file in files {
        let name = checked_id("title", &file.title_id)
            .and_then(|_| master_file_name(&file.episode_id, file.variant));
        match name {
            Ok(name) => titles.entry(file.title_id).or_default().push(name.into()),
            Err(error) => {
                removal.failed += 1;
                first_error.get_or_insert(error);
            }
        }
    }
    for (title_id, names) in titles {
        let dir = root.join(&title_id);
        match disk.remove_files_in_folder_unfollowed_blocking(&dir, &names) {
            FolderFilesRemoval::Held(outcomes) => {
                for outcome in outcomes {
                    match outcome {
                        FileInFolderRemoval::Removed | FileInFolderRemoval::AlreadyAbsent => {
                            removal.removed += 1;
                        }
                        FileInFolderRemoval::Kept(_) => removal.foreign += 1,
                        FileInFolderRemoval::Failed(error) => {
                            removal.failed += 1;
                            first_error.get_or_insert(disk_error(error));
                        }
                    }
                }
                if let Ok(Removal::Removed) = disk.remove_blocking(&dir, Remove::EmptyDir) {
                    removal.directories += 1;
                }
            }
            // A link or anything but a folder at the title's name: refused,
            // and nothing behind it is touched.
            FolderFilesRemoval::Link | FolderFilesRemoval::NotAFolder => {
                removal.foreign += names.len();
            }
            // Gone since the sweep listed it: nothing left to remove.
            FolderFilesRemoval::NotFound => removal.removed += names.len(),
            FolderFilesRemoval::Failed { error, .. } => {
                removal.failed += names.len();
                first_error.get_or_insert(disk_error(error));
            }
        }
    }
    if let Some(error) = first_error {
        tracing::debug!(
            failed = removal.failed,
            %error,
            "episode master files left for a later sweep"
        );
    }
    removal
}

fn disk_error(error: DiskError) -> AppError {
    AppError::Repository(format!("episode master files: {error}"))
}

/// Distinguishes the temporary files of writes made by this process.
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Write `bytes` beside the target and rename over it, so readers never see
/// a partial file. Each write has its own temporary name, so two writes of
/// one target never share one. A write or rename that fails takes the
/// temporary file it created with it; nothing else is removed.
async fn write_atomic(dir: &Path, name: &str, bytes: Vec<u8>) -> AppResult<()> {
    let disk = Disk::process();
    disk.create_dir(dir, Parents::Create)
        .await
        .map_err(disk_error)?;
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temp = dir.join(format!(".{name}.{}.{sequence}.tmp", std::process::id()));
    let target = dir.join(name);
    let written = match disk
        .write(&temp, bytes, Replace::Allowed, Access::Default)
        .await
    {
        Ok(()) => disk
            .move_replacing(&temp, &target)
            .await
            .map(drop)
            .map_err(disk_error),
        Err(error) => Err(disk_error(error)),
    };
    if written.is_err() {
        // Only the temporary file this call just created.
        let _ = disk.remove(&temp, Remove::File).await;
    }
    written
}
