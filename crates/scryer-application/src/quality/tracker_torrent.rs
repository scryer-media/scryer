//! Reads which torrent on which tracker a listing's details page names.
//!
//! A details link can carry a passkey, so only the tracker and the torrent id
//! leave this module. The link itself is never kept.

use scryer_rules::{TorrentTracker, TrackerTorrent};
use url::Url;

/// The torrent the listing's links name. Links to a page of no known tracker
/// say nothing. Two links that name different torrents contradict each other,
/// so the torrent is unknown.
pub(crate) fn listed_tracker_torrent<'a>(
    links: impl IntoIterator<Item = Option<&'a str>>,
) -> Option<TrackerTorrent> {
    let mut named = links
        .into_iter()
        .flatten()
        .filter_map(tracker_torrent_from_link);
    let first = named.next()?;
    named.all(|other| other == first).then_some(first)
}

/// The torrent one details or download link names, or `None` when the link
/// does not lead to a torrent on a known tracker.
pub(crate) fn tracker_torrent_from_link(link: &str) -> Option<TrackerTorrent> {
    let url = Url::parse(link.trim()).ok()?;
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    let tracker = tracker_of_host(url.host_str()?)?;
    let segments: Vec<&str> = url.path_segments()?.collect();
    let id = match tracker {
        TorrentTracker::AnimeBytes => match segments.as_slice() {
            ["torrent", id, ..] => torrent_id(id),
            ["torrents.php"] => {
                let mut ids = url
                    .query_pairs()
                    .filter(|(name, _)| name == "torrentid")
                    .map(|(_, value)| torrent_id(&value));
                let first = ids.next()??;
                ids.all(|other| other == Some(first)).then_some(first)
            }
            _ => None,
        },
        TorrentTracker::Nyaa => match segments.as_slice() {
            ["view", id] => torrent_id(id),
            ["download", file] => torrent_id(file.strip_suffix(".torrent")?),
            _ => None,
        },
    }?;
    Some(TrackerTorrent { tracker, id })
}

/// Whole hosts only: `sukebei.nyaa.si` numbers its torrents separately.
fn tracker_of_host(host: &str) -> Option<TorrentTracker> {
    match host {
        "animebytes.tv" => Some(TorrentTracker::AnimeBytes),
        "nyaa.si" => Some(TorrentTracker::Nyaa),
        _ => None,
    }
}

fn torrent_id(raw: &str) -> Option<u32> {
    if !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    raw.parse().ok().filter(|id| *id != 0)
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;

    const fn animebytes(id: u32) -> TrackerTorrent {
        TrackerTorrent {
            tracker: TorrentTracker::AnimeBytes,
            id,
        }
    }

    const fn nyaa(id: u32) -> TrackerTorrent {
        TrackerTorrent {
            tracker: TorrentTracker::Nyaa,
            id,
        }
    }

    #[test]
    fn known_tracker_links_name_their_torrent() {
        for (link, expected) in [
            (
                "https://animebytes.tv/torrent/123456/group",
                animebytes(123456),
            ),
            (
                "https://animebytes.tv/torrent/123456/group?nh=0123456789abcdef",
                animebytes(123456),
            ),
            (
                "https://animebytes.tv/torrent/123456/download/synthetic-passkey",
                animebytes(123456),
            ),
            (
                "https://animebytes.tv/torrents.php?id=77&torrentid=123456",
                animebytes(123456),
            ),
            (" HTTPS://AnimeBytes.TV/torrent/123456 ", animebytes(123456)),
            ("https://nyaa.si/view/7654321", nyaa(7654321)),
            ("https://nyaa.si/view/7654321#comments", nyaa(7654321)),
            ("https://nyaa.si/download/7654321.torrent", nyaa(7654321)),
        ] {
            assert_eq!(tracker_torrent_from_link(link), Some(expected), "{link}");
        }
    }

    #[test]
    fn other_links_name_no_torrent() {
        for link in [
            "",
            "123456",
            "synthetic-guid-0001",
            "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567",
            // The show's page, not a torrent.
            "https://animebytes.tv/torrents.php?id=77",
            "https://animebytes.tv/torrents.php?id=77&torrentid=1&torrentid=2",
            "https://animebytes.tv/torrents2.php?id=77&torrentid=123456",
            "https://animebytes.tv/torrent/0/group",
            "https://animebytes.tv/torrent/+5/group",
            "https://animebytes.tv/torrent//group",
            "https://animebytes.tv/torrent/99999999999/group",
            "https://animebytes.tv.example.com/torrent/123456/group",
            "https://example.com/torrent/123456/group",
            "https://example.com/?next=https://animebytes.tv/torrent/123456/group",
            "https://animebytes.tv@example.com/torrent/123456/group",
            // Numbered separately from nyaa.si.
            "https://sukebei.nyaa.si/view/7654321",
            "https://nyaa.si/user/7654321",
            "https://nyaa.si/download/7654321",
            "ftp://nyaa.si/view/7654321",
        ] {
            assert_eq!(tracker_torrent_from_link(link), None, "{link}");
        }
    }

    #[test]
    fn links_must_agree() {
        let page = "https://animebytes.tv/torrent/123456/group";
        let same = "https://animebytes.tv/torrents.php?id=77&torrentid=123456";
        let other = "https://animebytes.tv/torrent/654321/group";
        for (links, expected) in [
            ([Some(page), Some(same)], Some(animebytes(123456))),
            ([None, Some(page)], Some(animebytes(123456))),
            (
                [Some("synthetic-guid"), Some(page)],
                Some(animebytes(123456)),
            ),
            ([Some(page), Some(other)], None),
            ([Some(page), Some("https://nyaa.si/view/123456")], None),
            ([None, None], None),
        ] {
            assert_eq!(listed_tracker_torrent(links), expected, "{links:?}");
        }
    }
}
