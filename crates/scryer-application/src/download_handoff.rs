//! Blackhole grabs and the finished downloads they turn into.

use std::collections::HashMap;

use chrono::Utc;

use crate::{AppUseCase, ClientJobLocator, seeding_gate::TORRENT_BLACKHOLE_CLIENT_TYPE};

/// A client that hands each grab to a program Scryer cannot see and finds the
/// finished download in a watch folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum HandedOffClientKind {
    /// Writes an NZB file for a Usenet program.
    UsenetBlackhole,
    /// Writes a torrent or magnet file for a torrent program.
    TorrentBlackhole,
}

impl HandedOffClientKind {
    /// The kind stored as `client_type`, `None` for every other client.
    fn from_client_type(client_type: &str) -> Option<Self> {
        let client_type = client_type.trim();
        [Self::UsenetBlackhole, Self::TorrentBlackhole]
            .into_iter()
            .find(|kind| client_type.eq_ignore_ascii_case(kind.client_type()))
    }

    fn client_type(self) -> &'static str {
        match self {
            Self::UsenetBlackhole => "usenet-blackhole",
            Self::TorrentBlackhole => TORRENT_BLACKHOLE_CLIENT_TYPE,
        }
    }

    /// The extensions the client adds to a release name for the file it
    /// writes. An operator can give magnet files another extension; what part
    /// of such a file name is the release name is not known here.
    fn written_extensions(self) -> &'static [&'static str] {
        match self {
            Self::UsenetBlackhole => &[".nzb"],
            Self::TorrentBlackhole => &[".torrent", ".magnet"],
        }
    }
}

/// Whether `job` is on a client that hands its downloads off.
pub(crate) fn is_handed_off(job: &ClientJobLocator) -> bool {
    HandedOffClientKind::from_client_type(&job.client_type).is_some()
}

/// Whether a client of this stored type hands its downloads off.
pub(crate) fn client_type_is_handed_off(client_type: &str) -> bool {
    HandedOffClientKind::from_client_type(client_type).is_some()
}

/// The last component of a path the client reported. The client may run its
/// paths with either separator, whatever this host uses.
fn reported_file_name(item_id: &str) -> Option<&str> {
    item_id
        .trim()
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .filter(|name| !name.is_empty())
}

/// The release name in the file a client of this kind wrote at `item_id`,
/// `None` when that is not such a file.
fn handed_off_name(kind: HandedOffClientKind, item_id: &str) -> Option<String> {
    let name = reported_file_name(item_id)?.to_lowercase();
    kind.written_extensions()
        .iter()
        .find_map(|extension| name.strip_suffix(extension))
        .filter(|stem| !stem.is_empty())
        .map(str::to_string)
}

/// The names a finished entry of the watch folder answers to: its own, and
/// without the extension when it is a single video.
fn finished_entry_names(item_id: &str) -> Vec<String> {
    let Some(name) = reported_file_name(item_id) else {
        return Vec::new();
    };
    let path = std::path::Path::new(name);
    let stem = scryer_domain::is_video_file(path)
        .then(|| path.file_stem().and_then(|stem| stem.to_str()))
        .flatten();
    std::iter::once(name)
        .chain(stem)
        .map(str::to_lowercase)
        .collect()
}

/// Point each blackhole grab at its finished download.
///
/// The grab is recorded under the file the client wrote, while the client
/// lists finished downloads under their watch folder path, so the two never
/// share an id. They share the release name: a program that takes an NZB names
/// the download after it, and a torrent is usually named after its release. A
/// listed entry with the name of a grab still waiting on the same client
/// becomes that grab's job, before anything else reads the entry as a
/// stranger's.
///
/// A name two grabs wait for, and an entry that already belongs to a download,
/// are left alone.
pub(crate) async fn link_handed_off_submissions(app: &AppUseCase, listed: &[ClientJobLocator]) {
    let entries = listed
        .iter()
        .filter_map(|entry| {
            let kind = HandedOffClientKind::from_client_type(&entry.client_type)?;
            Some((kind, entry))
        })
        .collect::<Vec<_>>();
    if entries.is_empty() {
        return;
    }
    let registry = &app.services.workflow.download_registry;
    let waiting = match registry
        .list_never_observed_submission_bindings(Utc::now())
        .await
    {
        Ok(waiting) => waiting,
        Err(error) => {
            tracing::warn!(error = %error, "failed to list grabs waiting for a finished download");
            return;
        }
    };
    // `None` marks a name more than one grab waits for.
    let mut waiting_by_name = HashMap::<(HandedOffClientKind, String, String), Option<_>>::new();
    for binding in waiting {
        let (Some(client_id), Some(client_type), Some(item_id)) = (
            binding.client_config_id.as_deref(),
            binding.client_type_snapshot.as_deref(),
            binding.native_item_id.as_deref(),
        ) else {
            continue;
        };
        let Some(kind) = HandedOffClientKind::from_client_type(client_type) else {
            continue;
        };
        let Some(name) = handed_off_name(kind, item_id) else {
            continue;
        };
        let submitted = ClientJobLocator::new(Some(client_id), client_type, item_id);
        waiting_by_name
            .entry((kind, client_id.trim().to_string(), name))
            .and_modify(|held| *held = None)
            .or_insert(Some((binding.download_id, submitted)));
    }
    if waiting_by_name.is_empty() {
        return;
    }

    let mut linked = false;
    for (kind, entry) in entries {
        let client_id = entry.client_id.as_deref().unwrap_or("").trim();
        let Some(key) = finished_entry_names(&entry.item_id)
            .into_iter()
            .map(|name| (kind, client_id.to_string(), name))
            .find(|key| matches!(waiting_by_name.get(key), Some(Some(_))))
        else {
            continue;
        };
        let Some((download_id, submitted)) = waiting_by_name.remove(&key).flatten() else {
            continue;
        };
        match registry
            .move_submission_binding(&download_id, &submitted, entry)
            .await
        {
            Ok(true) => {
                linked = true;
                tracing::info!(
                    download_id = %download_id,
                    client_id,
                    "found the finished download of a grab handed to another program"
                );
            }
            Ok(false) => {}
            Err(error) => tracing::warn!(
                error = %error,
                download_id = %download_id,
                "failed to link a finished download to its grab"
            ),
        }
    }
    if linked {
        app.runtime
            .acquisition
            .invalidate_download_registry_observations();
    }
}
