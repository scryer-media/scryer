//! Probe the verified navigation frame without extracting files or opening a drive.

use std::collections::BTreeMap;
use std::io;

use mediaprobe::{DiscFolder, DiscFolderEntry, ProbeOptions};
use scryer_domain::OpticalDiscType;
use scryer_media_types::{AnalysisDetails, DiscSelection};
use scryer_transcode_link::messages::PassEnd;
use scryer_transcode_link::navigation::{Navigation, decode};

/// Disc facts available before a reader has copied the streams.
pub struct NavigationProbe {
    pub fingerprint: [u8; 32],
    pub disc_type: Option<OpticalDiscType>,
    pub details: AnalysisDetails,
    /// The disc's listed files, including the navigation files.
    pub total_bytes: u64,
    /// Stream paths and lengths in manifest order, for indexed read targets.
    pub streams: Vec<(String, u64)>,
}

/// Verify the frame and run the same probe used on the completed folder.
/// Hashing and parsing are blocking work. A title with unavailable stream
/// bytes keeps its navigation facts and incomplete probe status.
pub fn probe_navigation_blocking(
    frame: &[u8],
    selection: DiscSelection,
) -> Result<NavigationProbe, PassEnd> {
    let navigation = decode(frame)?;
    let mut total_bytes = 0_u64;
    let mut streams = Vec::new();
    for entry in &navigation.entries {
        total_bytes = total_bytes
            .checked_add(entry.length)
            .ok_or(PassEnd::PassDiscTooLarge)?;
        if entry.blake3.is_none() {
            let path = entry.path.to_ascii_uppercase();
            if path.starts_with("BDMV/STREAM/")
                || (path.starts_with("VIDEO_TS/") && path.ends_with(".VOB"))
            {
                streams.push((entry.path.clone(), entry.length));
            }
        }
    }
    let mut folder = NavigationFolder(&navigation);
    let details = mediaprobe::probe_disc_folder(&mut folder, selection, &ProbeOptions::new());
    let disc_type = match details.disc.as_ref().map(|disc| disc.disc_type.as_str()) {
        Some("bluray") => Some(OpticalDiscType::BluRay),
        Some("uhd_bluray") => Some(OpticalDiscType::Uhd),
        Some("dvd") => Some(OpticalDiscType::Dvd),
        _ => None,
    };
    Ok(NavigationProbe {
        fingerprint: navigation.fingerprint,
        disc_type,
        details,
        total_bytes,
        streams,
    })
}

/// The link decoder guarantees sorted unique paths and authenticated slices.
/// Keep the slices in place, including for large menu and metadata files.
struct NavigationFolder<'a>(&'a Navigation<'a>);

impl DiscFolder for NavigationFolder<'_> {
    fn list(&mut self, dir: &str) -> io::Result<Vec<DiscFolderEntry>> {
        let prefix = if dir.is_empty() {
            String::new()
        } else {
            format!("{dir}/")
        };
        let entries = &self.0.entries;
        let first = entries.partition_point(|entry| entry.path.as_str() < prefix.as_str());
        let mut children = BTreeMap::new();
        for entry in &entries[first..] {
            let Some(rest) = entry.path.strip_prefix(&prefix) else {
                break;
            };
            let (name, len) = match rest.split_once('/') {
                Some((name, _)) => (name, None),
                None => (rest, Some(entry.length)),
            };
            if children.insert(name, len).is_some_and(|old| old != len) {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
        if children.is_empty() {
            return Err(io::ErrorKind::NotFound.into());
        }
        Ok(children
            .into_iter()
            .map(|(name, len)| DiscFolderEntry {
                name: name.to_owned(),
                len,
            })
            .collect())
    }

    fn read_at(&mut self, file: &str, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        let index = self
            .0
            .entries
            .binary_search_by(|entry| entry.path.as_str().cmp(file))
            .map_err(|_| io::ErrorKind::NotFound)?;
        // An absent stream must fail even at offset zero. A zero-filled
        // buffer or false EOF would look like media we actually inspected.
        let data = self.0.contents(index).ok_or(io::ErrorKind::Unsupported)?;
        let Some(rest) = usize::try_from(offset).ok().and_then(|at| data.get(at..)) else {
            return Ok(0);
        };
        let count = buf.len().min(rest.len());
        buf[..count].copy_from_slice(&rest[..count]);
        Ok(count)
    }
}

#[cfg(test)]
#[path = "navigation_tests.rs"]
mod tests;
