//! A disc stored as a folder (`BDMV`, `VIDEO_TS`), read through the disk
//! service for the native disc reader.

use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use scryer_disk::{Disk, EntryKind, Open, PathReading};

/// The folder that holds a disc's `BDMV` or `VIDEO_TS` directory.
///
/// Every listing and read goes through the disk service. A file's length is
/// taken from the directory listing where the listing carries it; otherwise
/// the file is probed once, when its directory is listed. The file last read
/// stays open, so reading one clip in pieces opens it once.
pub(crate) struct DiscFolderOnDisk {
    disk: Disk,
    root: PathBuf,
    open: Option<(String, std::fs::File)>,
    probes: usize,
    /// Past this, every listing and read fails, so a reader that has gone
    /// on too long stops at its next one.
    deadline: Option<std::time::Instant>,
}

impl DiscFolderOnDisk {
    pub(crate) fn new(disk: Disk, root: PathBuf) -> Self {
        Self {
            disk,
            root,
            open: None,
            probes: 0,
            deadline: None,
        }
    }

    /// Fail every listing and read from `deadline` on.
    pub(crate) fn until(mut self, deadline: std::time::Instant) -> Self {
        self.deadline = Some(deadline);
        self
    }

    /// Whether the deadline has passed.
    pub(crate) fn lapsed(&self) -> bool {
        self.deadline
            .is_some_and(|deadline| std::time::Instant::now() >= deadline)
    }

    fn check_deadline(&self) -> io::Result<()> {
        if self.lapsed() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the disc folder's read is past its deadline",
            ));
        }
        Ok(())
    }

    /// Paths probed for a length their listing did not carry.
    #[cfg(test)]
    pub(crate) fn probes(&self) -> usize {
        self.probes
    }

    /// `relative` under the root. Only plain names are joined, so a path can
    /// never leave the root.
    fn resolve(&self, relative: &str) -> io::Result<PathBuf> {
        let mut path = self.root.clone();
        for name in relative.split('/').filter(|name| !name.is_empty()) {
            if name == "."
                || name == ".."
                || name.contains(['\\', '\0'])
                || Path::new(name).is_absolute()
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "disc folder path leaves its root",
                ));
            }
            path.push(name);
        }
        Ok(path)
    }
}

fn unreadable(reading: &PathReading) -> io::Error {
    io::Error::other(
        reading
            .unknown_reason()
            .unwrap_or(scryer_disk::reason::DISK_PATH_UNREACHABLE),
    )
}

impl mediaprobe::DiscFolder for DiscFolderOnDisk {
    fn list(&mut self, dir: &str) -> io::Result<Vec<mediaprobe::DiscFolderEntry>> {
        self.check_deadline()?;
        let path = self.resolve(dir)?;
        let mut entries = Vec::new();
        for listed in self.disk.list_blocking(&path)? {
            let Some(name) = listed.path.file_name().and_then(|name| name.to_str()) else {
                // A name that is not text is no disc file.
                continue;
            };
            let reading = match listed.reading {
                PathReading::Known {
                    kind: EntryKind::Directory,
                    ..
                }
                | PathReading::Known {
                    kind: EntryKind::File,
                    len: Some(_),
                    ..
                } => listed.reading,
                // The listing did not say what this is or how long it is.
                _ => {
                    self.probes += 1;
                    self.disk.follow_blocking(&listed.path)
                }
            };
            let len = match reading {
                PathReading::Known {
                    kind: EntryKind::Directory,
                    ..
                } => None,
                PathReading::Known {
                    kind: EntryKind::File,
                    len: Some(len),
                    ..
                } => Some(len),
                // Neither a file nor a directory, or gone since the listing.
                PathReading::Known { .. } | PathReading::Missing { .. } => continue,
                reading => return Err(unreadable(&reading)),
            };
            entries.push(mediaprobe::DiscFolderEntry {
                name: name.to_owned(),
                len,
            });
        }
        Ok(entries)
    }

    fn read_at(&mut self, file: &str, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        self.check_deadline()?;
        if self.open.as_ref().is_none_or(|(open, _)| open != file) {
            let path = self.resolve(file)?;
            let handle = self.disk.open_blocking(&path, Open::read())?;
            self.open = Some((file.to_owned(), handle));
        }
        let (_, handle) = self.open.as_mut().expect("the file was just opened");
        handle.seek(SeekFrom::Start(offset))?;
        handle.read(buf)
    }
}

/// Reads the disc in the folder `root` with the native disc reader. Blocking.
pub(crate) fn probe_blocking(
    root: &Path,
    selection: scryer_media_types::DiscSelection,
) -> scryer_media_types::AnalysisDetails {
    let mut folder = DiscFolderOnDisk::new(Disk::process(), root.to_path_buf());
    mediaprobe::probe_disc_folder(&mut folder, selection, &mediaprobe::ProbeOptions::new())
}

/// A disc's `BDMV/STREAM` folder as it is spelled on disk, and its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StreamFolder {
    /// The folder, relative to the disc folder, with the names' own case
    /// (`BDMV/STREAM`).
    pub(crate) dir: String,
    /// The name and size of every file directly in it.
    pub(crate) files: Vec<(String, u64)>,
}

/// The disc's `BDMV/STREAM` folder, whatever the letter case of the two
/// folder names. Blocking; three directory listings. `None` when the folder
/// has no such directory.
pub(crate) fn stream_folder_blocking(root: &Path) -> io::Result<Option<StreamFolder>> {
    use mediaprobe::DiscFolder as _;
    let mut folder = DiscFolderOnDisk::new(Disk::process(), root.to_path_buf());
    let mut dir = String::new();
    for wanted in ["BDMV", "STREAM"] {
        let found = folder
            .list(&dir)?
            .into_iter()
            .find(|entry| entry.len.is_none() && entry.name.eq_ignore_ascii_case(wanted));
        let Some(found) = found else {
            return Ok(None);
        };
        if !dir.is_empty() {
            dir.push('/');
        }
        dir.push_str(&found.name);
    }
    let files = folder
        .list(&dir)?
        .into_iter()
        .filter_map(|entry| Some((entry.name, entry.len?)))
        .collect();
    Ok(Some(StreamFolder { dir, files }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mediaprobe::DiscFolder as _;

    fn write(root: &Path, relative: &str, bytes: &[u8]) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("create directories");
        std::fs::write(path, bytes).expect("write fixture");
    }

    #[test]
    fn lists_names_and_lengths_and_reads_by_offset() {
        let temp = tempfile::tempdir().expect("temp dir");
        write(temp.path(), "bdmv/index.bdmv", b"INDX0200");
        write(temp.path(), "bdmv/STREAM/00001.m2ts", b"0123456789");
        write(temp.path(), "notes.txt", b"n");
        let mut folder = DiscFolderOnDisk::new(Disk::process(), temp.path().to_path_buf());

        let mut root = folder.list("").expect("list root");
        root.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(
            root,
            [
                mediaprobe::DiscFolderEntry {
                    name: "bdmv".into(),
                    len: None
                },
                mediaprobe::DiscFolderEntry {
                    name: "notes.txt".into(),
                    len: Some(1)
                },
            ]
        );
        let stream = folder.list("bdmv/STREAM").expect("list streams");
        assert_eq!(
            stream,
            [mediaprobe::DiscFolderEntry {
                name: "00001.m2ts".into(),
                len: Some(10)
            }]
        );
        // At most one probe for each file whose listing carried no length.
        assert!(folder.probes() <= 2, "{} probes", folder.probes());

        let mut buf = [0_u8; 4];
        assert_eq!(
            folder
                .read_at("bdmv/STREAM/00001.m2ts", 3, &mut buf)
                .unwrap(),
            4
        );
        assert_eq!(&buf, b"3456");
        assert_eq!(
            folder
                .read_at("bdmv/STREAM/00001.m2ts", 8, &mut buf)
                .unwrap(),
            2
        );
        assert_eq!(&buf[..2], b"89");
        assert_eq!(
            folder
                .read_at("bdmv/STREAM/00001.m2ts", 10, &mut buf)
                .unwrap(),
            0
        );
        assert_eq!(folder.read_at("bdmv/index.bdmv", 0, &mut buf).unwrap(), 4);
        assert_eq!(&buf, b"INDX");
    }

    #[test]
    fn stream_files_are_listed_whatever_the_folder_case() {
        let temp = tempfile::tempdir().expect("temp dir");
        write(temp.path(), "bdmv/Stream/00002.m2ts", b"12345");
        write(temp.path(), "bdmv/Stream/00001.M2TS", b"123");
        write(temp.path(), "bdmv/Stream/SSIF/00001.ssif", b"1");
        write(temp.path(), "bdmv/index.bdmv", b"INDX0200");
        let folder = stream_folder_blocking(temp.path())
            .expect("list")
            .expect("a stream folder");
        assert_eq!(folder.dir, "bdmv/Stream");
        let mut files = folder.files;
        files.sort();
        assert_eq!(
            files,
            [("00001.M2TS".to_owned(), 3), ("00002.m2ts".to_owned(), 5)]
        );

        let empty = tempfile::tempdir().expect("temp dir");
        write(empty.path(), "movie.mkv", b"x");
        assert_eq!(stream_folder_blocking(empty.path()).expect("list"), None);
    }

    #[test]
    fn a_path_cannot_leave_the_folder() {
        let temp = tempfile::tempdir().expect("temp dir");
        write(temp.path(), "outside.txt", b"secret");
        let disc = temp.path().join("disc");
        std::fs::create_dir_all(&disc).expect("create disc");
        let mut folder = DiscFolderOnDisk::new(Disk::process(), disc);

        let mut buf = [0_u8; 6];
        for path in [
            "../outside.txt",
            "bdmv/../../outside.txt",
            "./../outside.txt",
        ] {
            assert!(folder.read_at(path, 0, &mut buf).is_err(), "{path}");
            assert!(folder.list(path).is_err(), "{path}");
        }
    }

    #[test]
    fn a_folder_with_no_disc_reads_as_no_title() {
        let temp = tempfile::tempdir().expect("temp dir");
        write(temp.path(), "movie.mkv", b"not a disc");
        let details = probe_blocking(temp.path(), Default::default());
        assert_ne!(
            details.report.status,
            scryer_media_types::ProbeStatus::Complete
        );
        assert!(details.streams.is_empty());
    }
}
