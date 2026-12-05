//! Tags for the joined file: the inputs' tags with track targets moved to
//! the output's track uids, per-run statistics dropped, and one DURATION
//! tag per track measured from the joined packets.

use std::collections::HashMap;

use crate::ebml::{self, id};

/// Tag names that describe one input's packets rather than the joined
/// file. They are dropped from track-targeted tags.
const RUN_STATISTICS: &[&[u8]] = &[
    b"DURATION",
    b"BPS",
    b"NUMBER_OF_FRAMES",
    b"NUMBER_OF_BYTES",
    b"_STATISTICS_TAGS",
    b"_STATISTICS_WRITING_APP",
    b"_STATISTICS_WRITING_DATE_UTC",
];

/// The tags of one input.
pub(crate) struct TagSource<'a> {
    /// The Tags payload.
    pub tags: &'a [u8],
    /// Input track uid to output track uid; targets not in it are dropped.
    pub uids: &'a HashMap<u64, u64>,
    /// Whether tags without a track target (global, chapter, attachment
    /// targets) are taken from this input.
    pub keep_untargeted: bool,
}

/// The Tags payload for the output, or `Err(())` when an input's tags are
/// malformed. `durations` is (output track uid, end of the track in ns).
pub(crate) fn rebuild(sources: &[TagSource<'_>], durations: &[(u64, u64)]) -> Result<Vec<u8>, ()> {
    let mut out = vec![];
    for s in sources {
        for c in ebml::children(s.tags) {
            let (eid, tag) = c?;
            if eid != id::TAG {
                continue;
            }
            if let Some(t) = remap_tag(tag, s)? {
                ebml::put_elem(&mut out, id::TAG, &t);
            }
        }
    }
    for (uid, ns) in durations {
        let mut targets = vec![];
        ebml::put_uint(&mut targets, id::TAG_TRACK_UID, *uid);
        let mut simple = vec![];
        ebml::put_elem(&mut simple, id::TAG_NAME, b"DURATION");
        ebml::put_elem(&mut simple, id::TAG_STRING, duration_string(*ns).as_bytes());
        let mut tag = vec![];
        ebml::put_elem(&mut tag, id::TARGETS, &targets);
        ebml::put_elem(&mut tag, id::SIMPLE_TAG, &simple);
        ebml::put_elem(&mut out, id::TAG, &tag);
    }
    Ok(out)
}

fn remap_tag(tag: &[u8], s: &TagSource<'_>) -> Result<Option<Vec<u8>>, ()> {
    // Targets first: a tag with track uids keeps the ones that map.
    let mut track_targeted = false;
    let mut mapped_any = false;
    if let Some(targets) = ebml::child(tag, id::TARGETS)? {
        for c in ebml::children(targets) {
            let (gid, g) = c?;
            if gid == id::TAG_TRACK_UID {
                track_targeted = true;
                let uid = ebml::parse_uint(g).ok_or(())?;
                mapped_any |= s.uids.contains_key(&uid);
            }
        }
    }
    if track_targeted && !mapped_any {
        return Ok(None);
    }
    if !track_targeted && !s.keep_untargeted {
        return Ok(None);
    }
    let mut out = vec![];
    let mut simple_kept = 0usize;
    for c in ebml::children(tag) {
        let (cid, p) = c?;
        match cid {
            id::TARGETS => {
                let mut tg = vec![];
                for g in ebml::children(p) {
                    let (gid, gp) = g?;
                    if gid == id::TAG_TRACK_UID {
                        if let Some(n) = ebml::parse_uint(gp).and_then(|u| s.uids.get(&u)) {
                            ebml::put_uint(&mut tg, gid, *n);
                        }
                    } else if gid != id::VOID && gid != id::CRC32 {
                        ebml::put_elem(&mut tg, gid, gp);
                    }
                }
                ebml::put_elem(&mut out, cid, &tg);
            }
            id::SIMPLE_TAG => {
                let name = ebml::child(p, id::TAG_NAME)?.unwrap_or(&[]);
                let statistic = RUN_STATISTICS.iter().any(|n| name.eq_ignore_ascii_case(n));
                if !(track_targeted && statistic) {
                    ebml::put_elem(&mut out, cid, p);
                    simple_kept += 1;
                }
            }
            id::VOID | id::CRC32 => {}
            _ => ebml::put_elem(&mut out, cid, p),
        }
    }
    Ok((simple_kept > 0).then_some(out))
}

/// `HH:MM:SS.nnnnnnnnn`, the form Matroska muxers write for DURATION.
pub(crate) fn duration_string(ns: u64) -> String {
    let s = ns / 1_000_000_000;
    format!(
        "{:02}:{:02}:{:02}.{:09}",
        s / 3600,
        (s / 60) % 60,
        s % 60,
        ns % 1_000_000_000
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag(uids: &[u64], names: &[&[u8]]) -> Vec<u8> {
        let mut targets = vec![];
        for u in uids {
            ebml::put_uint(&mut targets, id::TAG_TRACK_UID, *u);
        }
        let mut t = vec![];
        ebml::put_elem(&mut t, id::TARGETS, &targets);
        for n in names {
            let mut s = vec![];
            ebml::put_elem(&mut s, id::TAG_NAME, n);
            ebml::put_elem(&mut s, id::TAG_STRING, b"x");
            ebml::put_elem(&mut t, id::SIMPLE_TAG, &s);
        }
        let mut out = vec![];
        ebml::put_elem(&mut out, id::TAG, &t);
        out
    }

    #[test]
    fn track_tags_move_to_output_uids_and_lose_run_statistics() {
        let mut tags = tag(&[77], &[b"DURATION", b"ENCODER"]);
        tags.extend(tag(&[99], &[b"ENCODER"])); // track not in the output
        tags.extend(tag(&[], &[b"COMMENT"])); // global
        let uids = HashMap::from([(77u64, 5u64)]);
        let out = rebuild(
            &[TagSource {
                tags: &tags,
                uids: &uids,
                keep_untargeted: true,
            }],
            &[(5, 3_723_000_000_001)],
        )
        .unwrap();
        let tags_out: Vec<_> = ebml::children(&out)
            .map(|c| c.unwrap().1.to_vec())
            .collect();
        assert_eq!(tags_out.len(), 3);
        assert_eq!(tags_out[0], tag(&[5], &[b"ENCODER"])[3..].to_vec());
        assert_eq!(tags_out[1], tag(&[], &[b"COMMENT"])[3..].to_vec());
        let dur = ebml::child(&tags_out[2], id::SIMPLE_TAG).unwrap().unwrap();
        assert_eq!(
            ebml::child(dur, id::TAG_STRING).unwrap().unwrap(),
            b"01:02:03.000000001"
        );
    }

    #[test]
    fn malformed_tags_are_refused() {
        let uids = HashMap::new();
        let bad = [0x73, 0x73, 0x85, 0x01];
        assert!(
            rebuild(
                &[TagSource {
                    tags: &bad,
                    uids: &uids,
                    keep_untargeted: true
                }],
                &[]
            )
            .is_err()
        );
    }
}
