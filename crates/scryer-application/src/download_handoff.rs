//! Usenet Blackhole grabs and the finished downloads they turn into.

use std::collections::HashMap;

use chrono::Utc;

use crate::{AppUseCase, ClientJobLocator};

/// The client that hands each NZB to a program Scryer cannot see and finds
/// the finished download in a watch folder.
const USENET_BLACKHOLE_CLIENT_TYPE: &str = "usenet-blackhole";

/// Whether `job` is on a client that hands its downloads off.
pub(crate) fn is_handed_off(job: &ClientJobLocator) -> bool {
    job.client_type
        .trim()
        .eq_ignore_ascii_case(USENET_BLACKHOLE_CLIENT_TYPE)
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

/// The name a program gives the download of the NZB written at `item_id`,
/// `None` when that is not an NZB file.
fn handed_off_nzb_name(item_id: &str) -> Option<String> {
    let name = reported_file_name(item_id)?.to_lowercase();
    name.strip_suffix(".nzb")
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

/// Point each Usenet Blackhole grab at its finished download.
///
/// The grab is recorded under the `.nzb` file the client wrote, while the
/// client lists finished downloads under their watch folder path, so the two
/// never share an id. They share the release name: the program that takes the
/// NZB names the download after it. A listed entry with the name of a grab
/// still waiting on the same client becomes that grab's job, before anything
/// else reads the entry as a stranger's.
///
/// A name two grabs wait for, and an entry that already belongs to a download,
/// are left alone.
pub(crate) async fn link_handed_off_submissions(app: &AppUseCase, listed: &[ClientJobLocator]) {
    let entries = listed
        .iter()
        .filter(|entry| is_handed_off(entry))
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
    let mut waiting_by_name = HashMap::<(String, String), Option<_>>::new();
    for binding in waiting {
        let (Some(client_id), Some(client_type), Some(item_id)) = (
            binding.client_config_id.as_deref(),
            binding.client_type_snapshot.as_deref(),
            binding.native_item_id.as_deref(),
        ) else {
            continue;
        };
        let submitted = ClientJobLocator::new(Some(client_id), client_type, item_id);
        if !is_handed_off(&submitted) {
            continue;
        }
        let Some(name) = handed_off_nzb_name(item_id) else {
            continue;
        };
        waiting_by_name
            .entry((client_id.trim().to_string(), name))
            .and_modify(|held| *held = None)
            .or_insert(Some((binding.download_id, submitted)));
    }
    if waiting_by_name.is_empty() {
        return;
    }

    let mut linked = false;
    for entry in entries {
        let client_id = entry.client_id.as_deref().unwrap_or("").trim();
        let Some(key) = finished_entry_names(&entry.item_id)
            .into_iter()
            .map(|name| (client_id.to_string(), name))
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
