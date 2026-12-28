use std::path::Path;

use scryer_application::disk::{Disk, EntryKind, PathReading, Remove};

pub(crate) const ID: &str = "0029_plugin_code_cache_clear";
pub(crate) const DESCRIPTION: &str = "clear compiled plugin code that an older runtime left behind";

/// Empties the folder that holds compiled plugin code.
///
/// The plugin runtime files what it compiles under its own version and never
/// reads another version's files. Its own cleanup removes them only once the
/// whole cache passes its size limit, which most installs never reach, so
/// they would stay on disk for good. Everything in the folder is rebuilt from
/// the installed plugins the next time each one loads.
///
/// `cache_dir` is the folder Scryer creates for this one use. Only what is
/// directly in it is removed, a folder with everything below it. The folder
/// itself stays, and so does whatever is beside it. A link is neither followed
/// nor removed, the folder itself included: neither Scryer nor the runtime
/// makes one here.
///
/// It runs before any plugin loads, so nothing is reading the files. A failure
/// is tried again at the next start and does not hold this one up.
pub(crate) async fn migrate(cache_dir: &Path) -> Result<(), String> {
    let disk = Disk::process();
    match disk.uncached(cache_dir).await {
        PathReading::Known {
            kind: EntryKind::Directory,
            ..
        } => {}
        PathReading::Known { .. } => {
            tracing::warn!(
                path = %cache_dir.display(),
                "the compiled plugin code folder is not a plain folder; left as it is"
            );
            return Ok(());
        }
        PathReading::Missing { .. } => return Ok(()),
        PathReading::Unreachable { cause, .. } => {
            return Err(format!(
                "the compiled plugin code folder could not be read: {cause}"
            ));
        }
        PathReading::NotObserved => {
            return Err("the compiled plugin code folder could not be read".into());
        }
    }

    let entries = disk
        .list(cache_dir)
        .await
        .map_err(|error| error.to_string())?;
    let mut removed = 0usize;
    for entry in entries {
        // A listing that cannot say what an entry is leaves it to one probe.
        let reading = match entry.reading {
            PathReading::NotObserved => disk.uncached(entry.path.clone()).await,
            reading => reading,
        };
        let what = match reading {
            PathReading::Known {
                kind: EntryKind::File,
                ..
            } => Remove::File,
            PathReading::Known {
                kind: EntryKind::Directory,
                ..
            } => Remove::Tree,
            PathReading::Known {
                kind: EntryKind::Symlink | EntryKind::Other,
                ..
            }
            | PathReading::Missing { .. } => continue,
            PathReading::Unreachable { .. } | PathReading::NotObserved => {
                return Err("an entry of the compiled plugin code folder could not be read".into());
            }
        };
        disk.remove(entry.path, what)
            .await
            .map_err(|error| error.to_string())?;
        removed += 1;
    }
    tracing::info!(removed, "cleared compiled plugin code");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[tokio::test]
    async fn the_cache_folder_is_emptied_and_its_neighbours_survive() {
        let data = tempfile::tempdir().unwrap();
        let cache = data.path().join("cache").join("wasmtime");
        write(&cache.join("modules/wasmtime-51.0.2/a1b2"), "old code");
        write(&cache.join("modules/wasmtime-51.0.2/a1b2.stats"), "stats");
        write(&cache.join("marker"), "marker");
        let beside = data.path().join("cache/plugin-resources/list.bin");
        write(&beside, "resource");
        let file = data.path().join("cache/wasmtime.txt");
        write(&file, "neighbour");
        let database = data.path().join("scryer.db");
        write(&database, "database");

        migrate(&cache).await.expect("clear");

        assert_eq!(std::fs::read_dir(&cache).unwrap().count(), 0);
        assert_eq!(std::fs::read_to_string(&beside).unwrap(), "resource");
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "neighbour");
        assert_eq!(std::fs::read_to_string(&database).unwrap(), "database");
    }

    #[tokio::test]
    async fn a_missing_cache_folder_is_done_and_not_created() {
        let data = tempfile::tempdir().unwrap();
        let cache = data.path().join("cache").join("wasmtime");
        migrate(&cache).await.expect("nothing to clear");
        assert!(!cache.exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn links_are_neither_followed_nor_removed() {
        use std::os::unix::fs::symlink;

        let data = tempfile::tempdir().unwrap();
        let outside = data.path().join("outside/kept.txt");
        write(&outside, "kept");
        let cache = data.path().join("cache").join("wasmtime");
        write(&cache.join("modules/code"), "code");
        let within = cache.join("linked");
        symlink(outside.parent().unwrap(), &within).unwrap();
        symlink(
            outside.parent().unwrap(),
            cache.join("modules").join("deep"),
        )
        .unwrap();
        migrate(&cache).await.expect("clear");
        assert!(!cache.join("modules").exists());
        assert!(within.is_symlink());
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "kept");

        let link = data.path().join("cache").join("link");
        symlink(outside.parent().unwrap(), &link).unwrap();
        migrate(&link).await.expect("a linked folder is left alone");
        assert_eq!(std::fs::read_to_string(&outside).unwrap(), "kept");
    }
}
