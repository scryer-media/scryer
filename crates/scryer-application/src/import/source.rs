//! What an import may read of a completed download.
//!
//! A download client can write several downloads into one folder. The files an
//! import takes are then the ones the client names, never the folder's other
//! content, and a folder whose files nobody can tell apart is refused.

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use scryer_domain::{CompletedDownload, DownloadContent, ImportSourceFault};

use crate::import::source_fault::import_source_fault_sentence;
use crate::{AppError, AppResult};

/// A download's place on disk and which of the files there are its own.
#[derive(Clone, Debug)]
pub(crate) struct ImportSource {
    root: PathBuf,
    scope: Scope,
}

#[derive(Clone, Debug)]
enum Scope {
    /// Everything at `root`, a file or a folder.
    All,
    /// Only the files the client listed.
    Listed(Arc<ListedFiles>),
    /// Nothing may be read, for this reason.
    Refused(ImportSourceFault),
}

#[derive(Debug)]
struct ListedFiles {
    /// The distinct entries directly inside `root` that hold the listed
    /// paths, in name order. A scan starts at these, so it never lists the
    /// shared folder itself.
    tops: Vec<PathBuf>,
    /// The listed paths under `root`, files or whole folders.
    paths: HashSet<PathBuf>,
}

impl ListedFiles {
    /// `None` when the list is empty or a path would leave `root`.
    fn under(root: &Path, listed: &[String]) -> Option<Self> {
        let mut tops = std::collections::BTreeSet::new();
        let mut paths = HashSet::with_capacity(listed.len());
        for path in listed {
            let mut relative = PathBuf::new();
            for component in Path::new(path).components() {
                match component {
                    Component::Normal(name) => relative.push(name),
                    Component::CurDir => {}
                    Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                        return None;
                    }
                }
            }
            tops.insert(root.join(relative.components().next()?));
            paths.insert(root.join(relative));
        }
        (!paths.is_empty()).then(|| Self {
            tops: tops.into_iter().collect(),
            paths,
        })
    }
}

impl ImportSource {
    /// What may be read of `completed`, at its place on this host.
    pub(crate) fn of(completed: &CompletedDownload) -> Self {
        let root = PathBuf::from(&completed.dest_dir);
        let scope = match &completed.content {
            DownloadContent::Own | DownloadContent::OwnUnconfirmed => Scope::All,
            DownloadContent::Files { paths } => ListedFiles::under(&root, paths)
                .map_or(Scope::Refused(ImportSourceFault::FolderShared), |listed| {
                    Scope::Listed(Arc::new(listed))
                }),
            DownloadContent::Shared => Scope::Refused(ImportSourceFault::FolderShared),
            DownloadContent::Unsettled => Scope::Refused(ImportSourceFault::FilesNotReported),
        };
        Self { root, scope }
    }

    /// What a person may pick from in `completed`: what an import may read, or
    /// the whole folder where nobody can say which files are the download's.
    /// Nothing there may be taken, or offered as a match, but what the person
    /// picks.
    pub(crate) fn for_hand_pick(completed: &CompletedDownload) -> Self {
        let source = Self::of(completed);
        match source.scope {
            Scope::Refused(_) => Self {
                scope: Scope::All,
                ..source
            },
            Scope::All | Scope::Listed(_) => source,
        }
    }

    /// The download's file or folder. It may hold other downloads' files.
    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    /// Why nothing of this download may be read.
    pub(crate) fn refusal(&self) -> Option<ImportSourceFault> {
        match self.scope {
            Scope::Refused(fault) => Some(fault),
            Scope::All | Scope::Listed(_) => None,
        }
    }

    /// Whether the source is the files the client listed, not a whole folder.
    pub(crate) fn lists_files(&self) -> bool {
        matches!(self.scope, Scope::Listed(_))
    }

    pub(crate) fn ensure_readable(&self) -> AppResult<()> {
        self.scan_roots().map(|_| ())
    }

    /// The places a scan starts at.
    pub(crate) fn scan_roots(&self) -> AppResult<Vec<&Path>> {
        match &self.scope {
            Scope::All => Ok(vec![&self.root]),
            Scope::Listed(listed) => Ok(listed.tops.iter().map(PathBuf::as_path).collect()),
            Scope::Refused(fault) => Err(AppError::ImportSourceInspection {
                path: self.root.display().to_string(),
                message: import_source_fault_sentence(*fault).to_string(),
                fault: Some(*fault),
            }),
        }
    }

    /// Whether a file a scan met under [`Self::root`] is this download's.
    pub(crate) fn owns(&self, path: &Path) -> bool {
        match &self.scope {
            Scope::All => true,
            Scope::Listed(listed) => path
                .ancestors()
                .take_while(|ancestor| *ancestor != self.root)
                .any(|ancestor| listed.paths.contains(ancestor)),
            Scope::Refused(_) => false,
        }
    }

    /// The same source read through `root`, another spelling of its path.
    pub(crate) fn at(&self, root: &Path) -> Self {
        let scope = match &self.scope {
            Scope::Listed(listed) => {
                let moved = |path: &PathBuf| {
                    path.strip_prefix(&self.root)
                        .map_or_else(|_| path.clone(), |relative| root.join(relative))
                };
                Scope::Listed(Arc::new(ListedFiles {
                    tops: listed.tops.iter().map(moved).collect(),
                    paths: listed.paths.iter().map(moved).collect(),
                }))
            }
            other => other.clone(),
        };
        Self {
            root: root.to_path_buf(),
            scope,
        }
    }

    /// What `read` finds at each scan root. A listed file that is gone is left
    /// out while another is there: an earlier pass may have moved it into the
    /// library.
    pub(crate) fn read_each<T>(
        &self,
        read: impl Fn(&Path) -> AppResult<Vec<T>>,
    ) -> AppResult<Vec<T>> {
        let mut found = Vec::new();
        let mut any_read = false;
        let mut missing = None;
        for root in self.scan_roots()? {
            match read(root) {
                Ok(mut here) => {
                    any_read = true;
                    found.append(&mut here);
                }
                Err(error) if error.import_source_fault() == Some(ImportSourceFault::Missing) => {
                    missing.get_or_insert(error);
                }
                Err(error) => return Err(error),
            }
        }
        match missing {
            Some(error) if !any_read => Err(error),
            _ => Ok(found),
        }
    }
}

impl From<&Path> for ImportSource {
    /// A path that is the download's alone.
    fn from(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            scope: Scope::All,
        }
    }
}

impl From<&PathBuf> for ImportSource {
    fn from(root: &PathBuf) -> Self {
        Self::from(root.as_path())
    }
}

impl From<&ImportSource> for ImportSource {
    fn from(source: &ImportSource) -> Self {
        source.clone()
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod tests {
    use super::*;

    fn download(dest_dir: &Path, content: DownloadContent) -> CompletedDownload {
        scryer_codec::json::from_str::<CompletedDownload>(
            &scryer_codec::json::to_string(&serde_json::json!({
                "client_type": "weaver",
                "client_id": "client-1",
                "download_client_item_id": "7",
                "name": "Synthetic.Show.S01E01-GRP",
                "dest_dir": dest_dir,
                "category": "series",
                "size_bytes": null,
                "completed_at": null,
                "parameters": [],
                "content": content,
            }))
            .expect("row"),
        )
        .expect("completed download")
    }

    fn files(paths: &[&str]) -> DownloadContent {
        DownloadContent::Files {
            paths: paths.iter().map(|path| (*path).to_string()).collect(),
        }
    }

    #[test]
    fn a_list_owns_its_files_and_nothing_beside_them() {
        let root = Path::new("/downloads/series");
        let source = ImportSource::of(&download(root, files(&["one.mkv", "Pack/S01/two.mkv"])));

        assert!(source.owns(&root.join("one.mkv")));
        assert!(source.owns(&root.join("Pack/S01/two.mkv")));
        assert!(!source.owns(&root.join("Pack/S01/other.mkv")));
        assert!(!source.owns(&root.join("neighbour.mkv")));
        assert_eq!(
            source.scan_roots().expect("a readable list"),
            vec![root.join("Pack"), root.join("one.mkv")]
        );

        let real = Path::new("/mnt/downloads/series");
        let moved = source.at(real);
        assert!(moved.owns(&real.join("one.mkv")));
        assert!(!moved.owns(&real.join("neighbour.mkv")));
    }

    #[test]
    fn a_list_that_is_empty_or_leaves_its_folder_is_refused() {
        let root = Path::new("/downloads/series");
        for listed in [
            files(&[]),
            files(&[""]),
            files(&["../movies/other.mkv"]),
            files(&["/downloads/series/one.mkv"]),
        ] {
            let source = ImportSource::of(&download(root, listed));
            assert_eq!(source.refusal(), Some(ImportSourceFault::FolderShared));
            assert!(!source.owns(&root.join("one.mkv")));
        }
    }

    #[test]
    fn a_folder_nobody_can_tell_apart_is_refused_with_its_cause() {
        let root = Path::new("/downloads/series");
        for (content, fault) in [
            (DownloadContent::Shared, ImportSourceFault::FolderShared),
            (
                DownloadContent::Unsettled,
                ImportSourceFault::FilesNotReported,
            ),
        ] {
            let source = ImportSource::of(&download(root, content));
            let error = source.ensure_readable().expect_err("refused");
            assert_eq!(error.import_source_fault(), Some(fault));
        }
    }

    #[test]
    fn a_person_picks_from_a_folder_nobody_can_tell_apart() {
        let root = Path::new("/downloads/series");
        for content in [DownloadContent::Shared, DownloadContent::Unsettled] {
            let source = ImportSource::for_hand_pick(&download(root, content));
            source.ensure_readable().expect("readable");
            assert!(source.owns(&root.join("any.mkv")));
        }
        let listed = ImportSource::for_hand_pick(&download(root, files(&["one.mkv"])));
        assert!(listed.owns(&root.join("one.mkv")));
        assert!(!listed.owns(&root.join("any.mkv")));
    }

    #[test]
    fn a_row_saved_without_its_content_reads_as_the_folder_it_names() {
        let root = Path::new("/downloads/series/Synthetic.Show.S01E01-GRP");
        let mut row = serde_json::to_value(download(root, DownloadContent::Own)).expect("row");
        row.as_object_mut().expect("object").remove("content");
        let saved: CompletedDownload =
            scryer_codec::json::from_str(&row.to_string()).expect("a saved row");
        assert_eq!(saved.content, DownloadContent::Own);

        row["content"] = serde_json::json!({"kind": "a_later_kind"});
        let later: CompletedDownload =
            scryer_codec::json::from_str(&row.to_string()).expect("a later row");
        assert_eq!(later.content, DownloadContent::Unsettled);
    }

    #[test]
    fn a_listed_file_that_is_gone_leaves_the_others() {
        let folder = tempfile::tempdir().expect("folder");
        for name in ["one.mkv", "neighbour.mkv"] {
            std::fs::write(folder.path().join(name), b"synthetic").expect("file");
        }
        let read = |source: &ImportSource| crate::import_workflow::find_video_files(source, false);

        let some = ImportSource::of(&download(folder.path(), files(&["moved.mkv", "one.mkv"])));
        assert_eq!(
            read(&some).expect("the file that is there"),
            vec![folder.path().join("one.mkv")]
        );

        let none = ImportSource::of(&download(folder.path(), files(&["moved.mkv"])));
        assert_eq!(
            read(&none)
                .expect_err("nothing is there")
                .import_source_fault(),
            Some(ImportSourceFault::Missing)
        );
    }
}
