//! What an import may do with the files a download client reports.
//!
//! A client or plugin names a path, and Scryer takes the files found there for
//! the download's own. They may not be: the path can hold a library, or lead
//! into one through a link. Each source is judged by where it really lies, so
//! that an import never takes away a file the library or the recycle bin has.
//!
//! Only reported paths come here. A file an operator picks in a manual import
//! is the operator's to place.

use super::{is_where_shares_appear, payload_overlaps_root};
use crate::disk::Disk;
use crate::library::recycle_bin::RECYCLE_DIR_NAME;
use crate::stored_paths::path_to_stored_string;
use crate::{AppError, AppResult, AppUseCase, ImportReason};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// What becomes of an import by where its reported sources lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ReportedSources {
    /// Every source is the download's own, and the import mode decides.
    Download,
    /// A source lies in a library: it is linked or copied, and stays.
    KeepInPlace,
    /// A source is a file the operator already has, so nothing is imported.
    Hold(ImportReason),
}

/// A configured folder, as stored and as it lies on disk.
struct ProtectedFolder {
    stored: PathBuf,
    real: PathBuf,
}

/// What the paths alone say of the sources.
#[derive(Debug, Default, PartialEq, Eq)]
struct SourceLocations {
    in_recycle_folder: bool,
    keep_in_place: bool,
    /// Every spelling the catalog may know a source by.
    catalog_spellings: Vec<String>,
}

/// Judges the reported `sources` of an import of `title_id`.
///
/// Reads: one settings read, one batched catalog lookup, and one resolve for
/// each distinct source folder and each configured root on this machine. None
/// per file, and none on a network share added in Scryer, where no path leads
/// anywhere but to itself.
pub(super) async fn judge_reported_sources(
    app: &AppUseCase,
    title_id: &str,
    sources: Vec<PathBuf>,
) -> AppResult<ReportedSources> {
    if sources.is_empty() {
        return Ok(ReportedSources::Download);
    }
    let library_roots = app.all_library_root_paths().await?;
    // A setting that cannot be read fails the import, which is retried: the
    // recycle folder is not known, so no source can be told apart from it.
    let custom_recycle = app
        .read_setting_string_value_for_scope(
            crate::settings::keys::SETTINGS_SCOPE_MEDIA,
            crate::settings::keys::RECYCLE_BIN_PATH_KEY,
            None,
        )
        .await?
        .map(|path| path.trim().to_string())
        .filter(|path| !path.is_empty());
    let locations = tokio::task::spawn_blocking(move || {
        locate_sources(&sources, &library_roots, custom_recycle.as_deref())
    })
    .await
    .map_err(|error| AppError::Repository(format!("import source check failed: {error}")))?;
    if locations.in_recycle_folder {
        return Ok(ReportedSources::Hold(
            ImportReason::ReportedSourceInRecycleFolder,
        ));
    }
    let cataloged = app
        .services
        .library
        .media_files
        .list_media_file_summaries_by_paths(&locations.catalog_spellings)
        .await?;
    if cataloged.iter().any(|(_, file)| file.title_id != title_id) {
        return Ok(ReportedSources::Hold(
            ImportReason::ReportedSourceIsLibraryFile,
        ));
    }
    // A file the catalog already has for this very title is what a client
    // that downloads straight into the library reports. The import settles on
    // it, and it stays where it is.
    Ok(if locations.keep_in_place || !cataloged.is_empty() {
        ReportedSources::KeepInPlace
    } else {
        ReportedSources::Download
    })
}

fn locate_sources(
    sources: &[PathBuf],
    library_roots: &[String],
    custom_recycle: Option<&str>,
) -> SourceLocations {
    let libraries = library_roots
        .iter()
        .map(|root| protected_folder(Path::new(root)))
        .collect::<Vec<_>>();
    let mut recycle_folders = libraries
        .iter()
        .flat_map(|root| [&root.stored, &root.real])
        .map(|root| root.join(RECYCLE_DIR_NAME))
        .collect::<BTreeSet<_>>();
    if let Some(custom) = custom_recycle {
        let custom = protected_folder(Path::new(custom));
        recycle_folders.extend([custom.stored, custom.real]);
    }
    if libraries.is_empty() {
        recycle_folders.insert(Path::new("/tmp").join(RECYCLE_DIR_NAME));
    }

    let mut locations = SourceLocations::default();
    let mut spellings = BTreeSet::new();
    let mut real_folders: HashMap<&Path, Option<PathBuf>> = HashMap::new();
    for source in sources {
        spellings.insert(path_to_stored_string(source));
        let real = source.parent().and_then(|folder| {
            real_folders
                .entry(folder)
                .or_insert_with(|| real_path(folder))
                .as_ref()
                .zip(source.file_name())
                .map(|(folder, name)| folder.join(name))
        });
        let Some(real) = real else {
            // Where it lies is not known, so it is not taken away.
            locations.keep_in_place = true;
            continue;
        };
        for path in [source.as_path(), real.as_path()] {
            locations.in_recycle_folder |=
                recycle_folders.iter().any(|folder| overlaps(path, folder));
            locations.keep_in_place |= libraries
                .iter()
                .any(|root| overlaps(path, &root.stored) || overlaps(path, &root.real));
        }
        // The catalog keeps a file under its root as the root is stored.
        for root in &libraries {
            if let Ok(relative) = real.strip_prefix(&root.real) {
                spellings.insert(path_to_stored_string(root.stored.join(relative)));
            }
        }
        spellings.insert(path_to_stored_string(&real));
    }
    locations.catalog_spellings = spellings.into_iter().collect();
    locations
}

fn protected_folder(stored: &Path) -> ProtectedFolder {
    ProtectedFolder {
        stored: stored.to_path_buf(),
        real: real_path(stored).unwrap_or_else(|| stored.to_path_buf()),
    }
}

/// The folder with every link resolved, or `None` when it cannot be read. A
/// share follows no links, so a path there is its own once it climbs nowhere.
fn real_path(folder: &Path) -> Option<PathBuf> {
    if is_where_shares_appear(folder) {
        let climbs = folder
            .components()
            .any(|component| component == std::path::Component::ParentDir);
        return (!climbs).then(|| folder.to_path_buf());
    }
    Disk::process().canonicalize_blocking(folder).ok()
}

fn overlaps(path: &Path, folder: &Path) -> bool {
    payload_overlaps_root(&path.to_string_lossy(), &folder.to_string_lossy())
}

#[cfg(all(test, unit_test_group = "2"))]
mod tests {
    use super::*;

    fn put(root: &Path, relative: &str) -> PathBuf {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"video").unwrap();
        path
    }

    fn locate(sources: &[PathBuf], root: &Path, recycle: Option<&Path>) -> SourceLocations {
        locate_sources(
            sources,
            &[root.to_string_lossy().into_owned()],
            recycle.map(|path| path.to_string_lossy()).as_deref(),
        )
    }

    #[test]
    fn a_source_outside_every_library_is_the_downloads_own() {
        let fixture = tempfile::tempdir().unwrap();
        let library = fixture.path().join("library");
        put(&library, "Fixture Movie/Fixture Movie.mkv");
        let source = put(fixture.path(), "downloads/job/Fixture.Movie.mkv");
        let found = locate(std::slice::from_ref(&source), &library, None);
        assert!(!found.in_recycle_folder);
        assert!(!found.keep_in_place);
        assert!(
            found
                .catalog_spellings
                .contains(&path_to_stored_string(&source))
        );
    }

    #[test]
    fn a_library_inside_the_reported_folder_is_seen_file_by_file() {
        let fixture = tempfile::tempdir().unwrap();
        let library = fixture.path().join("data/library");
        let own = put(fixture.path(), "data/job/Fixture.Movie.mkv");
        let held = put(&library, "Fixture Movie/Fixture Movie.mkv");
        assert!(!locate(std::slice::from_ref(&own), &library, None).keep_in_place);
        assert!(locate(&[own, held], &library, None).keep_in_place);
    }

    #[test]
    fn a_file_in_either_recycle_folder_is_seen() {
        let fixture = tempfile::tempdir().unwrap();
        let library = fixture.path().join("library");
        let custom = fixture.path().join("recycled");
        let in_library = put(&library, ".scryer-recycle/entry/Fixture Movie.mkv");
        let in_custom = put(&custom, "entry/Fixture Movie.mkv");
        assert!(locate(&[in_library], &library, None).in_recycle_folder);
        assert!(
            locate(
                std::slice::from_ref(&in_custom),
                &library,
                Some(custom.as_path())
            )
            .in_recycle_folder
        );
        assert!(!locate(&[in_custom], &library, None).in_recycle_folder);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_into_a_library_is_judged_by_where_it_leads() {
        let fixture = tempfile::tempdir().unwrap();
        let library = fixture.path().join("library");
        let held = put(&library, "Fixture Movie/Fixture Movie.mkv");
        std::fs::create_dir_all(fixture.path().join("downloads")).unwrap();
        let job = fixture.path().join("downloads/job");
        std::os::unix::fs::symlink(held.parent().unwrap(), &job).unwrap();
        let found = locate(&[job.join("Fixture Movie.mkv")], &library, None);
        assert!(found.keep_in_place);
        // The catalog's own spelling of the file is among those looked up.
        assert!(
            found
                .catalog_spellings
                .contains(&path_to_stored_string(&held))
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_library_root_that_is_a_link_is_the_folder_it_leads_to() {
        let fixture = tempfile::tempdir().unwrap();
        let held = put(fixture.path(), "disk/Fixture Movie/Fixture Movie.mkv");
        let library = fixture.path().join("library");
        std::os::unix::fs::symlink(fixture.path().join("disk"), &library).unwrap();
        let found = locate(&[held], &library, None);
        assert!(found.keep_in_place);
        assert!(found.catalog_spellings.contains(&path_to_stored_string(
            library.join("Fixture Movie/Fixture Movie.mkv")
        )));
    }

    #[test]
    fn a_source_whose_folder_cannot_be_read_is_kept() {
        let fixture = tempfile::tempdir().unwrap();
        let library = fixture.path().join("library");
        let gone = fixture.path().join("downloads/gone/Fixture.Movie.mkv");
        assert!(locate(&[gone], &library, None).keep_in_place);
    }

    #[test]
    fn sources_on_a_share_are_judged_without_a_round_trip() {
        use crate::disk::test_support::TestShare;
        let share = TestShare::mount();
        share.put_file("library/Fixture Movie/Fixture Movie.mkv", b"video");
        share.put_file("job/Fixture.Movie.mkv", b"video");
        share.reset_calls();
        let library = share.path("library");
        assert!(!locate(&[share.path("job/Fixture.Movie.mkv")], &library, None).keep_in_place);
        assert!(
            locate(
                &[share.path("LIBRARY/Fixture Movie/Fixture Movie.mkv")],
                &library,
                None
            )
            .keep_in_place,
            "a share keeps names without regard to case"
        );
        assert_eq!(share.total_calls(), 0);
    }
}
