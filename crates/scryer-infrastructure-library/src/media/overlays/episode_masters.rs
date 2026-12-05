//! Episode master files under the overlay data root:
//!
//! ```text
//! overlays/episodes/{title_id}/{episode_id}.master.webp   the master
//! overlays/episodes/{title_id}/{episode_id}.small.webp    in-app copy
//! ```
//!
//! Names are built from ids alone, each checked to be ASCII letters, digits,
//! `-` and `_`; nothing from upstream text reaches a path. Files are only
//! ever replaced by an atomic rename. A write that fails removes its own
//! temporary file. Otherwise a file goes only through
//! [`EpisodeMasterFiles::remove_master_files`], which the master loop calls
//! for files a sweep listed whose episode has no master row: the path is
//! built again from the ids, and a title directory left empty is removed
//! without recursion. A sweep lists only names of the exact master shape;
//! temporary files, other names, subdirectories and symlinks are counted
//! and left alone.
//!
//! The source still comes through the overlay source fetch, so it keeps the
//! title-image transport policy: public targets only, no redirects, bounded
//! size and retries. Decoding, resizing and encoding run on the artwork pool.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use async_trait::async_trait;
use image::RgbaImage;
use scryer_application::overlays::{
    EPISODE_MASTER_MAX_HEIGHT, EPISODE_MASTER_MAX_WIDTH, EPISODE_MASTER_SMALL_WIDTH,
    EpisodeMasterFileRef, EpisodeMasterFiles, EpisodeMasterImage, EpisodeMasterListing,
    EpisodeMasterMade, EpisodeMasterRemoval, EpisodeMasterSweep, EpisodeMasterVariant, fit_within,
};
use scryer_application::{AppError, AppResult, HashDomain, blake3_identity_hex_of_bytes};

use super::engine::{HttpOverlaySourceFetch, OverlaySourceFetch};
use crate::media::images::processor::{
    HttpTitleImageProcessor, decode_artwork, resize_rgba_linear_box, resize_rgba_linear_box_owned,
    scaled_height,
};

const EPISODES_DIR: &str = "episodes";
const MAX_ID_LEN: usize = 128;

/// Episode masters: fetch, encode, store and read back.
pub struct EpisodeMasterEngine {
    root: PathBuf,
    fetcher: Arc<dyn OverlaySourceFetch>,
    processor: HttpTitleImageProcessor,
}

impl EpisodeMasterEngine {
    /// `data_dir` is Scryer's data directory; masters live under
    /// `data_dir/overlays/episodes`.
    pub fn new(data_dir: &Path, fetcher: Arc<dyn OverlaySourceFetch>) -> Self {
        Self {
            root: data_dir.join("overlays").join(EPISODES_DIR),
            fetcher,
            processor: HttpTitleImageProcessor::shared(),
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
    let (episode_id, variant) = if let Some(id) = name.strip_suffix(".master.webp") {
        (id, EpisodeMasterVariant::Master)
    } else {
        (
            name.strip_suffix(".small.webp")?,
            EpisodeMasterVariant::Small,
        )
    };
    valid_id(episode_id).then_some((episode_id, variant))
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
/// master's pixels. CPU work: run it on the artwork pool.
pub(crate) fn encode_master(bytes: &[u8]) -> AppResult<EncodedMaster> {
    let source = decode_artwork(bytes)?;
    let (width, height) = source.dimensions();
    let (master_width, master_height) = fit_within(
        width,
        height,
        (EPISODE_MASTER_MAX_WIDTH, EPISODE_MASTER_MAX_HEIGHT),
    );
    let master = if (master_width, master_height) == (width, height) {
        source
    } else {
        resize_rgba_linear_box_owned(source, master_width, master_height)?
    };
    let small_width = EPISODE_MASTER_SMALL_WIDTH.min(master_width);
    let small_height = scaled_height(master_width, master_height, small_width);
    let small_bytes = if small_width == master_width {
        encode_master_webp(&master)?
    } else {
        encode_master_webp(&resize_rgba_linear_box(&master, small_width, small_height)?)?
    };
    let master_bytes = encode_master_webp(&master)?;
    Ok(EncodedMaster {
        master: (master_width, master_height, master_bytes),
        small: (small_width, small_height, small_bytes),
    })
}

/// Encode master pixels as WebP. The master is meant to be lossy WebP at
/// `EPISODE_MASTER_WEBP_QUALITY`; until the libwebp encoder is in this
/// build it is lossless WebP from the `image` crate, which decodes the same
/// everywhere and only costs disk.
pub(crate) fn encode_master_webp(image: &RgbaImage) -> AppResult<Vec<u8>> {
    use image::ImageEncoder;
    let mut out = Vec::new();
    image::codecs::webp::WebPEncoder::new_lossless(&mut out)
        .write_image(
            image.as_raw(),
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgba8,
        )
        .map_err(|error| {
            AppError::Repository(format!("failed to encode an episode master: {error}"))
        })?;
    Ok(out)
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
        // The small copy first: a ready row needs both, and the row is only
        // written once both are in place.
        write_atomic(&dir, &small_name, &small_bytes).await?;
        write_atomic(&dir, &master_name, &master_bytes).await?;
        Ok(EpisodeMasterMade {
            master: stored_image(master_width, master_height, &master_bytes),
            small: stored_image(small_width, small_height, &small_bytes),
        })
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
        match tokio::fs::read(&path).await {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(io_error("read", &path, error)),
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
        tokio::task::spawn_blocking(move || remove_files(&root, files))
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
    Listing(std::fs::ReadDir),
    Done,
}

/// A sweep of `overlays/episodes`. The root is listed once, a batch of
/// title directories at a time, and each title directory once. Whether an
/// entry is a directory or a regular file comes from the listing itself;
/// symlinks are neither, so a sweep never follows one. Named titles are
/// found through the same listing, never by opening a path built from a
/// name, so the same rules hold for them.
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
            let (state, listing) = list_batch(&root, state, wanted.as_mut(), max_directories);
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
    root: &Path,
    state: SweepState,
    mut wanted: Option<&mut std::collections::HashSet<String>>,
    max_directories: usize,
) -> (SweepState, AppResult<Option<EpisodeMasterListing>>) {
    let mut entries = match state {
        SweepState::Done => return (SweepState::Done, Ok(None)),
        SweepState::Listing(entries) => entries,
        SweepState::Unopened => match std::fs::read_dir(root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return (SweepState::Done, Ok(None));
            }
            Err(error) => return (SweepState::Done, Err(io_error("list", root, error))),
        },
    };
    let mut listing = EpisodeMasterListing::default();
    let mut titles = Vec::new();
    let mut finished = false;
    while titles.len() < max_directories {
        if wanted.as_ref().is_some_and(|wanted| wanted.is_empty()) {
            finished = true;
            break;
        }
        let Some(entry) = entries.next() else {
            finished = true;
            break;
        };
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => return (SweepState::Done, Err(io_error("list", root, error))),
        };
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            if wanted.is_none() {
                listing.foreign += 1;
            }
            continue;
        };
        if let Some(wanted) = wanted.as_mut()
            && !wanted.remove(name)
        {
            // Not a title asked for: another title's, or not a title's.
            continue;
        }
        let is_dir = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if is_dir && valid_id(name) {
            titles.push(name.to_string());
        } else {
            listing.foreign += 1;
        }
    }
    for title_id in titles {
        list_title(root, title_id, &mut listing);
    }
    let state = if finished {
        SweepState::Done
    } else {
        SweepState::Listing(entries)
    };
    (state, Ok(Some(listing)))
}

/// List one title directory into `listing`.
fn list_title(root: &Path, title_id: String, listing: &mut EpisodeMasterListing) {
    let dir = root.join(&title_id);
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        // Gone since the root was listed.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(_) => {
            listing.unreadable += 1;
            return;
        }
    };
    listing.directories += 1;
    for entry in entries {
        let Ok(entry) = entry else {
            listing.unreadable += 1;
            return;
        };
        let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
        let name = entry.file_name();
        let name = name.to_str().filter(|_| is_file);
        match name {
            Some(name) if name.starts_with('.') && name.ends_with(".tmp") => {
                listing.temporary += 1;
            }
            Some(name) => match parse_master_file_name(name) {
                Some((episode_id, variant)) => listing.files.push(EpisodeMasterFileRef {
                    title_id: title_id.clone(),
                    episode_id: episode_id.to_string(),
                    variant,
                }),
                None => listing.foreign += 1,
            },
            None => listing.foreign += 1,
        }
    }
}

/// Remove master files by paths built from their ids, then each title
/// directory left empty. `remove_dir` removes only an empty directory, so
/// one holding anything else stays.
fn remove_files(root: &Path, files: Vec<EpisodeMasterFileRef>) -> EpisodeMasterRemoval {
    let mut removal = EpisodeMasterRemoval::default();
    let mut first_error: Option<AppError> = None;
    let mut titles = std::collections::BTreeSet::new();
    for file in files {
        let path = checked_id("title", &file.title_id).and_then(|title_id| {
            Ok(root
                .join(title_id)
                .join(master_file_name(&file.episode_id, file.variant)?))
        });
        let path = match path {
            Ok(path) => path,
            Err(error) => {
                removal.failed += 1;
                first_error.get_or_insert(error);
                continue;
            }
        };
        match std::fs::remove_file(&path) {
            Ok(()) => removal.removed += 1,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => removal.removed += 1,
            Err(error) => {
                removal.failed += 1;
                first_error.get_or_insert(io_error("remove", &path, error));
            }
        }
        titles.insert(file.title_id);
    }
    for title_id in titles {
        if std::fs::remove_dir(root.join(&title_id)).is_ok() {
            removal.directories += 1;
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

fn io_error(action: &str, path: &Path, error: std::io::Error) -> AppError {
    AppError::Repository(format!("failed to {action} {}: {error}", path.display()))
}

/// Distinguishes the temporary files of writes made by this process.
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Write `bytes` beside the target and rename over it, so readers never see
/// a partial file. Each write has its own temporary name, so two writes of
/// one target never share one. A write or rename that fails takes the
/// temporary file it created with it; nothing else is removed.
async fn write_atomic(dir: &Path, name: &str, bytes: &[u8]) -> AppResult<()> {
    tokio::fs::create_dir_all(dir)
        .await
        .map_err(|error| io_error("create", dir, error))?;
    let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temp = dir.join(format!(".{name}.{}.{sequence}.tmp", std::process::id()));
    let target = dir.join(name);
    let written = match tokio::fs::write(&temp, bytes).await {
        Ok(()) => tokio::fs::rename(&temp, &target)
            .await
            .map_err(|error| io_error("replace", &target, error)),
        Err(error) => Err(io_error("write", &temp, error)),
    };
    if written.is_err() {
        // Only the temporary file this call just created.
        let _ = tokio::fs::remove_file(&temp).await;
    }
    written
}
