//! Choosing the film on a Blu-ray disc kept as a folder: the titles an
//! operator picks from in manual import, and the check that a pick names one
//! of the folder's titles.
//!
//! The folder is read once per request, off the async runtime, through the
//! disk service. Selection rules come from `media::disc_selection`, read only.

#[cfg(any(feature = "runtime-media-analysis", test))]
use std::collections::HashMap;
use std::path::Path;
#[cfg(any(feature = "runtime-media-analysis", test))]
use std::path::PathBuf;

#[cfg(any(feature = "runtime-media-analysis", test))]
use scryer_media_types::{DiscMetadata, DiscStreamTable, DiscTitle};

/// The most titles listed for one disc. The automatic selection holds any
/// disc with more film-length candidates than this, so a longer list would
/// show the operator titles nothing else weighs either.
#[cfg(any(feature = "runtime-media-analysis", test))]
pub(crate) const LISTED_TITLE_LIMIT: usize = 20;

/// The most disc folders read for one manual-import preview. A download with
/// more is a collection; its further folders are listed as plain clips.
#[cfg(any(feature = "runtime-media-analysis", test))]
pub(crate) const PREVIEW_FOLDER_LIMIT: usize = 16;

/// One title of a Blu-ray folder, with what the pick dialog shows.
#[derive(Debug, Clone, PartialEq)]
pub struct DiscFolderTitle {
    /// The playlist id, as the disc reader reports title ids.
    pub id: String,
    /// The title's length; `None` when the playlist did not establish one.
    pub duration_seconds: Option<f64>,
    pub chapter_count: usize,
    /// How many clips the title plays, one per play item.
    pub clip_count: usize,
    pub angle_count: u32,
    /// Audio languages of the title's first stream table, in player order,
    /// each once; streams with no stated language are left out.
    pub audio_languages: Vec<String>,
    /// Subtitle languages of the same table, the same way.
    pub subtitle_languages: Vec<String>,
}

/// The titles of a Blu-ray folder an operator picks the film from.
#[derive(Debug, Clone, PartialEq)]
pub struct DiscFolderTitles {
    /// Why automatic import holds the disc, as an `import` reason code;
    /// `None` when the disc names its film on its own.
    pub hold_reason: Option<&'static str>,
    /// The title automatic selection chooses; `None` when it holds.
    pub automatic_title_id: Option<String>,
    /// How many titles the disc has, listed or not.
    pub title_count: usize,
    /// The longest titles first, at most [`LISTED_TITLE_LIMIT`]. The
    /// automatic choice is always among them.
    pub titles: Vec<DiscFolderTitle>,
}

/// The folder holding the disc whose `BDMV/STREAM` directory holds `clip`,
/// whatever the letter case of the two names. Judged from the path alone.
pub(crate) fn blu_ray_folder_root(clip: &Path) -> Option<&Path> {
    let named = |dir: &Path, name: &str| {
        dir.file_name()
            .and_then(|found| found.to_str())
            .is_some_and(|found| found.eq_ignore_ascii_case(name))
    };
    let stream = clip.parent()?;
    let bdmv = stream.parent()?;
    if named(stream, "STREAM") && named(bdmv, "BDMV") {
        bdmv.parent()
    } else {
        None
    }
}

#[cfg(any(feature = "runtime-media-analysis", test))]
/// The disc title `id` names, by its id or one of its aliases.
pub(crate) fn find_title<'a>(disc: &'a DiscMetadata, id: &str) -> Option<&'a DiscTitle> {
    disc.titles
        .iter()
        .find(|title| title.id == id || title.aliases.iter().any(|alias| alias == id))
}

#[cfg(any(feature = "runtime-media-analysis", test))]
/// What the pick dialog lists for `disc`. `runtime_seconds` is the movie's
/// runtime, the evidence automatic selection weighs besides the disc itself.
pub(crate) fn list_titles(disc: &DiscMetadata, runtime_seconds: Option<f64>) -> DiscFolderTitles {
    let evidence = crate::media::disc_selection::DiscEvidence {
        runtime_seconds,
        lookup: None,
    };
    let (automatic_title_id, hold_reason) =
        match crate::media::disc_selection::decide(disc, &evidence) {
            Ok(choice) => (Some(choice.title_id), None),
            Err(hold) => (None, Some(hold.reason)),
        };
    let length = |title: &DiscTitle| {
        title
            .duration_seconds
            .filter(|seconds| seconds.is_finite())
            .unwrap_or(0.0)
    };
    // Longest first; equal lengths keep the disc's order.
    let mut ordered: Vec<&DiscTitle> = disc.titles.iter().collect();
    ordered.sort_by(|a, b| length(b).total_cmp(&length(a)));
    let mut listed: Vec<&DiscTitle> = ordered.iter().copied().take(LISTED_TITLE_LIMIT).collect();
    if let Some(automatic) = automatic_title_id
        .as_deref()
        .and_then(|id| find_title(disc, id))
        && !listed.iter().any(|title| title.id == automatic.id)
        && let Some(last) = listed.last_mut()
    {
        *last = automatic;
    }
    DiscFolderTitles {
        hold_reason,
        automatic_title_id,
        title_count: disc.titles.len(),
        titles: listed.into_iter().map(describe).collect(),
    }
}

#[cfg(any(feature = "runtime-media-analysis", test))]
fn describe(title: &DiscTitle) -> DiscFolderTitle {
    let table = first_stream_table(title);
    let languages = |streams: Option<&[scryer_media_types::DiscTableStream]>| {
        let mut found: Vec<String> = Vec::new();
        for language in streams
            .into_iter()
            .flatten()
            .filter_map(|stream| stream.language.as_deref())
        {
            if !found.iter().any(|known| known == language) {
                found.push(language.to_owned());
            }
        }
        found
    };
    DiscFolderTitle {
        id: title.id.clone(),
        duration_seconds: title.duration_seconds.filter(|seconds| seconds.is_finite()),
        chapter_count: title.chapters.len(),
        clip_count: title.segments.len(),
        angle_count: title.angle_count,
        audio_languages: languages(table.map(|table| table.audio.as_slice())),
        subtitle_languages: languages(table.map(|table| table.subtitles.as_slice())),
    }
}

#[cfg(any(feature = "runtime-media-analysis", test))]
/// The stream table of the title's first play item, or its first table when
/// the first item names none.
fn first_stream_table(title: &DiscTitle) -> Option<&DiscStreamTable> {
    title
        .play_items
        .first()
        .and_then(|item| item.stream_table)
        .and_then(|at| title.stream_tables.get(at as usize))
        .or_else(|| title.stream_tables.first())
}

/// For each Blu-ray folder among `clips`, the index of its largest clip,
/// which stands for the disc, and what `read` lists for the folder. `read`
/// is called once per folder, for at most [`PREVIEW_FOLDER_LIMIT`] folders.
/// Ties on size go to the earliest clip.
#[cfg(any(feature = "runtime-media-analysis", test))]
pub(crate) fn titles_for_clips<'a>(
    clips: impl IntoIterator<Item = (&'a Path, i64)>,
    mut read: impl FnMut(&Path) -> Option<DiscFolderTitles>,
) -> HashMap<usize, DiscFolderTitles> {
    let mut folders: Vec<(PathBuf, usize, i64)> = Vec::new();
    let mut by_root: HashMap<PathBuf, usize> = HashMap::new();
    for (index, (clip, size)) in clips.into_iter().enumerate() {
        let Some(root) = blu_ray_folder_root(clip) else {
            continue;
        };
        match by_root.get(root) {
            Some(&at) => {
                let folder = &mut folders[at];
                if size > folder.2 {
                    folder.1 = index;
                    folder.2 = size;
                }
            }
            None => {
                by_root.insert(root.to_path_buf(), folders.len());
                folders.push((root.to_path_buf(), index, size));
            }
        }
    }
    folders
        .into_iter()
        .take(PREVIEW_FOLDER_LIMIT)
        .filter_map(|(root, index, _)| Some((index, read(&root)?)))
        .collect()
}

/// Reads the disc in the folder `root` once and lists its titles. Blocking.
#[cfg(feature = "runtime-media-analysis")]
pub(crate) fn read_titles_blocking(root: &Path, runtime_seconds: Option<f64>) -> DiscFolderTitles {
    match crate::media::disc_folder::probe_blocking(root, Default::default()).disc {
        Some(disc) => list_titles(&disc, runtime_seconds),
        None => DiscFolderTitles {
            hold_reason: Some(crate::error_reasons::import::DISC_NAVIGATION_INCOMPLETE),
            automatic_title_id: None,
            title_count: 0,
            titles: Vec::new(),
        },
    }
}

/// Reads the disc in the folder `root` once, off the async runtime. `None`
/// when the folder holds no disc the reader understands, or the read could
/// not run.
#[cfg(feature = "runtime-media-analysis")]
pub(crate) async fn read_disc(root: &Path) -> Option<DiscMetadata> {
    let root = root.to_path_buf();
    tokio::task::spawn_blocking(move || {
        crate::nice_thread();
        crate::media::disc_folder::probe_blocking(&root, Default::default()).disc
    })
    .await
    .ok()
    .flatten()
}

#[cfg(test)]
#[path = "disc_folder_pick_tests.rs"]
mod tests;
