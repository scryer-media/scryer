//! HDMV presentation graphics (PGS) as Matroska carries it: one display
//! set per block, a run of segments that starts with a presentation
//! composition segment (PCS) and ends with an end segment. FFmpeg's
//! Matroska muxer merges a display set's segments into one block
//! (`pgs_frame_merge`); this module reads only the PCS of a block.
//!
//! A segment is a type byte, a 16-bit big-endian length and that many
//! payload bytes. A PCS payload is: video width (2), video height (2),
//! frame rate (1), composition number (2), composition state (1, its top
//! two bits: 0 normal, 1 acquisition point, 2 epoch start), palette update
//! flag (1), palette id (1), object count (1), then per object: object id
//! (2), window id (1), flags (1: 0x80 cropped, 0x40 forced on), x (2),
//! y (2) and, when cropped, four more 16-bit values.

/// Segment type of a presentation composition segment.
const PCS: u8 = 0x16;
/// Segment type of an end-of-display-set segment.
const END: u8 = 0x80;
/// Bytes of a PCS payload before its objects.
const PCS_HEAD: usize = 11;
/// Object flag: the object carries a cropping rectangle.
const OBJECT_CROPPED: u8 = 0x80;
/// Object flag: the object is shown even with subtitles off.
const OBJECT_FORCED: u8 = 0x40;

/// A PGS block that cannot be read: `at` is the byte offset in the block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PgsMalformed {
    /// A segment header or payload runs past the end of the block.
    TruncatedSegment { at: usize },
    /// A composition segment is too short for its header or its objects.
    ShortComposition { at: usize },
}

/// The facts of one presentation composition segment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Composition {
    pub width: u16,
    pub height: u16,
    pub frame_rate: u8,
    pub number: u16,
    /// The composition state, 0 to 3 (the top two bits of its byte).
    pub state: u8,
    pub objects: u8,
    /// Objects with the forced-on flag.
    pub forced_objects: u8,
}

impl Composition {
    /// An epoch start or acquisition point: the display set carries
    /// everything it shows and does not depend on an earlier one.
    pub(crate) fn self_contained(&self) -> bool {
        self.state != 0
    }
}

/// Calls `f` with every composition segment of a block, in order.
fn compositions(data: &[u8], mut f: impl FnMut(Composition)) -> Result<(), PgsMalformed> {
    let mut at = 0usize;
    while at < data.len() {
        let Some(head) = data.get(at..at + 3) else {
            return Err(PgsMalformed::TruncatedSegment { at });
        };
        let kind = head[0];
        let len = usize::from(u16::from_be_bytes([head[1], head[2]]));
        let Some(payload) = data.get(at + 3..at + 3 + len) else {
            return Err(PgsMalformed::TruncatedSegment { at });
        };
        if kind == PCS {
            f(parse_composition(payload, at)?);
        }
        at += 3 + len;
    }
    Ok(())
}

fn parse_composition(p: &[u8], at: usize) -> Result<Composition, PgsMalformed> {
    let short = PgsMalformed::ShortComposition { at };
    if p.len() < PCS_HEAD {
        return Err(short);
    }
    let objects = p[10];
    let mut forced_objects = 0u8;
    let mut o = PCS_HEAD;
    for _ in 0..objects {
        let Some(obj) = p.get(o..o + 8) else {
            return Err(short);
        };
        let flags = obj[3];
        if flags & OBJECT_FORCED != 0 {
            forced_objects += 1;
        }
        o += if flags & OBJECT_CROPPED != 0 { 16 } else { 8 };
        if o > p.len() {
            return Err(short);
        }
    }
    Ok(Composition {
        width: u16::from_be_bytes([p[0], p[1]]),
        height: u16::from_be_bytes([p[2], p[3]]),
        frame_rate: p[4],
        number: u16::from_be_bytes([p[5], p[6]]),
        state: p[7] >> 6,
        objects,
        forced_objects,
    })
}

/// The last composition of a block, or `None` when it has none or cannot
/// be read. Used to follow what is on screen; a block that cannot be read
/// changes nothing.
pub(crate) fn last_composition(data: &[u8]) -> Option<Composition> {
    let mut last = None;
    compositions(data, |c| last = Some(c)).ok()?;
    last
}

/// A display set that clears the screen: a composition with no objects in
/// normal state, numbered after `after`, then an end segment.
pub(crate) fn clear_display_set(after: &Composition) -> Vec<u8> {
    let mut out = vec![PCS, 0, PCS_HEAD as u8];
    out.extend_from_slice(&after.width.to_be_bytes());
    out.extend_from_slice(&after.height.to_be_bytes());
    out.push(after.frame_rate);
    out.extend_from_slice(&after.number.wrapping_add(1).to_be_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]); // normal state, no palette update, palette 0, no objects
    out.extend_from_slice(&[END, 0, 0]);
    out
}

/// Whether a PGS track's compositions are all forced, accumulated packet
/// by packet. A composition counts when it shows at least one object; it
/// is forced when every object it shows carries the forced-on flag.
/// Compositions that show nothing (they clear the screen) are not counted.
///
/// Scans of separate pieces of one track combine with [`Self::merge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PgsForcedScan {
    shown: u64,
    forced: u64,
}

impl PgsForcedScan {
    /// Takes one block's data (one display set, or any run of whole segments).
    pub fn add_packet(&mut self, data: &[u8]) -> Result<(), PgsMalformed> {
        let (mut shown, mut forced) = (0u64, 0u64);
        compositions(data, |c| {
            if c.objects > 0 {
                shown += 1;
                if c.forced_objects == c.objects {
                    forced += 1;
                }
            }
        })?;
        self.shown += shown;
        self.forced += forced;
        Ok(())
    }

    pub fn merge(&mut self, other: &Self) {
        self.shown += other.shown;
        self.forced += other.forced;
    }

    /// Compositions that show at least one object.
    pub fn compositions_shown(&self) -> u64 {
        self.shown
    }

    /// Of those, the ones whose every object is forced.
    pub fn compositions_forced(&self) -> u64 {
        self.forced
    }

    /// At least one composition shows something, and every one that does
    /// is forced. An empty track is not forced.
    pub fn all_forced(&self) -> bool {
        self.shown > 0 && self.forced == self.shown
    }

    pub(crate) fn from_counts(shown: u64, forced: u64) -> Self {
        Self { shown, forced }
    }
}

/// Whether every composition in a PGS track's packets carries the
/// forced-on flag (see [`PgsForcedScan`]).
pub fn pgs_all_forced<'a>(
    packets: impl IntoIterator<Item = &'a [u8]>,
) -> Result<bool, PgsMalformed> {
    let mut scan = PgsForcedScan::default();
    for p in packets {
        scan.add_packet(p)?;
    }
    Ok(scan.all_forced())
}

/// Test builders for display sets.
#[cfg(any(test, feature = "test-support"))]
pub mod build {
    use super::{END, OBJECT_CROPPED, OBJECT_FORCED, PCS};

    /// One object of a composition: forced, cropped.
    #[derive(Debug, Clone, Copy)]
    pub struct Object {
        pub forced: bool,
        pub cropped: bool,
    }

    /// A display set: a PCS with `state` (0 normal, 1 acquisition point, 2
    /// epoch start), composition `number` and `objects`, a stand-in object
    /// definition segment carrying `filler`, and an end segment.
    pub fn display_set(state: u8, number: u16, objects: &[Object], filler: &[u8]) -> Vec<u8> {
        let mut p = vec![];
        p.extend_from_slice(&1920u16.to_be_bytes());
        p.extend_from_slice(&1080u16.to_be_bytes());
        p.push(0x10);
        p.extend_from_slice(&number.to_be_bytes());
        p.push(state << 6);
        p.push(0);
        p.push(0);
        p.push(objects.len() as u8);
        for (i, o) in objects.iter().enumerate() {
            p.extend_from_slice(&(i as u16).to_be_bytes());
            p.push(0);
            let mut flags = 0;
            if o.forced {
                flags |= OBJECT_FORCED;
            }
            if o.cropped {
                flags |= OBJECT_CROPPED;
            }
            p.push(flags);
            p.extend_from_slice(&[0, 100, 0, 200]);
            if o.cropped {
                p.extend_from_slice(&[0; 8]);
            }
        }
        let mut out = vec![PCS];
        out.extend_from_slice(&(p.len() as u16).to_be_bytes());
        out.extend_from_slice(&p);
        if !filler.is_empty() {
            out.push(0x15);
            out.extend_from_slice(&(filler.len() as u16).to_be_bytes());
            out.extend_from_slice(filler);
        }
        out.extend_from_slice(&[END, 0, 0]);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::build::{Object, display_set};
    use super::*;

    const F: Object = Object {
        forced: true,
        cropped: false,
    };
    const N: Object = Object {
        forced: false,
        cropped: false,
    };
    const FC: Object = Object {
        forced: true,
        cropped: true,
    };

    #[test]
    fn all_forced_compositions_make_a_forced_track() {
        let sets = [
            display_set(2, 0, &[F], b"a"),
            display_set(0, 1, &[], b""), // clears; not counted
            display_set(1, 2, &[F, FC], b"bb"),
        ];
        assert_eq!(pgs_all_forced(sets.iter().map(Vec::as_slice)), Ok(true));
    }

    #[test]
    fn no_forced_composition_is_not_forced() {
        let sets = [
            display_set(2, 0, &[N], b"a"),
            display_set(2, 1, &[N, N], b""),
        ];
        assert_eq!(pgs_all_forced(sets.iter().map(Vec::as_slice)), Ok(false));
    }

    #[test]
    fn a_mixed_track_or_composition_is_not_forced() {
        let mixed_track = [display_set(2, 0, &[F], b""), display_set(2, 1, &[N], b"")];
        assert_eq!(
            pgs_all_forced(mixed_track.iter().map(Vec::as_slice)),
            Ok(false)
        );
        let mixed_composition = [display_set(2, 0, &[F, N], b"")];
        assert_eq!(
            pgs_all_forced(mixed_composition.iter().map(Vec::as_slice)),
            Ok(false)
        );
        let mut scan = PgsForcedScan::default();
        scan.add_packet(&mixed_track[0]).unwrap();
        scan.add_packet(&mixed_track[1]).unwrap();
        assert_eq!(
            (scan.compositions_shown(), scan.compositions_forced()),
            (2, 1)
        );
    }

    #[test]
    fn an_empty_track_or_one_that_only_clears_is_not_forced() {
        assert_eq!(pgs_all_forced(std::iter::empty()), Ok(false));
        let clears = [display_set(0, 0, &[], b"")];
        assert_eq!(pgs_all_forced(clears.iter().map(Vec::as_slice)), Ok(false));
    }

    #[test]
    fn truncated_segments_are_refused_at_every_cut() {
        let set = display_set(2, 7, &[F, FC], b"payload");
        for cut in 1..set.len() {
            let r = pgs_all_forced([&set[..cut]]);
            // A cut right after a whole segment leaves whole segments.
            let whole = [0usize]
                .into_iter()
                .chain(segment_ends(&set))
                .any(|e| e == cut);
            assert_eq!(r.is_err(), !whole, "cut at {cut}");
        }
        // A composition whose declared objects run past its payload.
        let mut short = display_set(2, 0, &[F], b"");
        short[3 + 10] = 3; // three objects declared, one present
        assert_eq!(
            pgs_all_forced([short.as_slice()]),
            Err(PgsMalformed::ShortComposition { at: 0 })
        );
    }

    fn segment_ends(b: &[u8]) -> Vec<usize> {
        let mut ends = vec![];
        let mut at = 0;
        while at + 3 <= b.len() {
            at += 3 + usize::from(u16::from_be_bytes([b[at + 1], b[at + 2]]));
            ends.push(at);
        }
        ends
    }

    #[test]
    fn a_clear_display_set_follows_the_last_composition() {
        let set = display_set(2, 0xFFFF, &[F], b"x");
        let c = last_composition(&set).unwrap();
        assert!(c.self_contained());
        let clear = clear_display_set(&c);
        let cc = last_composition(&clear).unwrap();
        assert_eq!(
            (
                cc.width,
                cc.height,
                cc.frame_rate,
                cc.number,
                cc.state,
                cc.objects
            ),
            (1920, 1080, 0x10, 0, 0, 0)
        );
        assert_eq!(&clear[clear.len() - 3..], &[END, 0, 0]);
    }
}
