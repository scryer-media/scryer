//! Whether a browser can draw an AVIF still a worker made, from the file's
//! box structure alone: nothing is decoded.
//!
//! A browser refuses a picture whose AV1 configuration (`av1C`) is missing
//! or empty, though other decoders draw it. The file is untrusted: every
//! length is checked against what holds it before it is read, and what is
//! read is bounded by [`MAX_META_BYTES`].

/// The most bytes of a file's `meta` box that are read. One still's is a few
/// hundred.
const MAX_META_BYTES: u64 = 1 << 20;
/// The most boxes looked at on the file's top level, each with one read.
const MAX_TOP_BOXES: usize = 1024;
/// What opens an `av1C`: its marker bit and version 1.
const AV1C_MARKER_AND_VERSION: u8 = 0x81;
/// The bytes every `av1C` has.
const AV1C_BYTES: usize = 4;

/// Why a browser cannot draw an AVIF.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AvifFault {
    /// It does not open with an `ftyp` box of the `avif` brand.
    NotAvif,
    /// A box runs past the end of what holds it, or the file ends early.
    CutShort,
    /// It has more boxes, or a larger `meta` box, than is read.
    TooLarge,
    /// It has no `av1C` property.
    NoConfiguration,
    /// An `av1C` property is empty, too short, or not of version 1.
    BadConfiguration,
}

/// Look at an AVIF of `len` bytes. `read` fills its buffer from a byte
/// offset and says whether the file held that many; the outer error is only
/// ever its own.
pub(super) fn check<E>(
    len: u64,
    mut read: impl FnMut(u64, &mut [u8]) -> Result<bool, E>,
) -> Result<Result<(), AvifFault>, E> {
    let mut head = [0_u8; 12];
    if !read(0, &mut head)? {
        return Ok(Err(AvifFault::NotAvif));
    }
    if head.get(4..12) != Some(&b"ftypavif"[..]) {
        return Ok(Err(AvifFault::NotAvif));
    }
    let mut at = 0_u64;
    let mut meta: Option<Vec<u8>> = None;
    for _ in 0..MAX_TOP_BOXES {
        if at == len {
            // The boxes add up to the length given; the file may be shorter.
            if !read(len.saturating_sub(1), &mut [0_u8; 1])? {
                return Ok(Err(AvifFault::CutShort));
            }
            return Ok(match meta {
                Some(meta) => configuration(&meta),
                None => Err(AvifFault::NoConfiguration),
            });
        }
        let mut short = [0_u8; 8];
        if !read(at, &mut short)? {
            return Ok(Err(AvifFault::CutShort));
        }
        let [a, b, c, d, kind @ ..] = short;
        let left = len.saturating_sub(at);
        let (header, size) = match u32::from_be_bytes([a, b, c, d]) {
            // The box runs to the end of the file.
            0 => (8_u64, left),
            // The size follows the type, in eight bytes.
            1 => {
                let mut long = [0_u8; 8];
                if !read(at.saturating_add(8), &mut long)? {
                    return Ok(Err(AvifFault::CutShort));
                }
                (16, u64::from_be_bytes(long))
            }
            size => (8, u64::from(size)),
        };
        let Some(body) = size.checked_sub(header).filter(|_| size <= left) else {
            return Ok(Err(AvifFault::CutShort));
        };
        if &kind == b"meta" && meta.is_none() {
            let Some(body) = usize::try_from(body)
                .ok()
                .filter(|_| body <= MAX_META_BYTES)
            else {
                return Ok(Err(AvifFault::TooLarge));
            };
            let mut bytes = vec![0_u8; body];
            if !read(at.saturating_add(header), &mut bytes)? {
                return Ok(Err(AvifFault::CutShort));
            }
            meta = Some(bytes);
        }
        at = at.saturating_add(size);
    }
    Ok(Err(AvifFault::TooLarge))
}

/// Whether `meta`, a `meta` box's body, holds an `av1C` property and every
/// one it holds is whole.
fn configuration(meta: &[u8]) -> Result<(), AvifFault> {
    // A full box: its version and flags come before its boxes.
    let boxes = meta.get(4..).ok_or(AvifFault::CutShort)?;
    let Some(properties) = child(boxes, b"iprp")? else {
        return Err(AvifFault::NoConfiguration);
    };
    let Some(mut rest) = child(properties, b"ipco")? else {
        return Err(AvifFault::NoConfiguration);
    };
    let mut found = false;
    while let Some((kind, body, after)) = next_box(rest)? {
        if &kind == b"av1C" {
            if body.len() < AV1C_BYTES || body.first() != Some(&AV1C_MARKER_AND_VERSION) {
                return Err(AvifFault::BadConfiguration);
            }
            found = true;
        }
        rest = after;
    }
    if found {
        Ok(())
    } else {
        Err(AvifFault::NoConfiguration)
    }
}

/// The body of the first box of `kind` in `boxes`.
fn child<'a>(mut boxes: &'a [u8], kind: &[u8; 4]) -> Result<Option<&'a [u8]>, AvifFault> {
    while let Some((found, body, after)) = next_box(boxes)? {
        if &found == kind {
            return Ok(Some(body));
        }
        boxes = after;
    }
    Ok(None)
}

/// A box's type, its body, and what follows it.
type SplitBox<'a> = ([u8; 4], &'a [u8], &'a [u8]);

/// The box `bytes` opens with; `None` when there are no bytes.
fn next_box(bytes: &[u8]) -> Result<Option<SplitBox<'_>>, AvifFault> {
    if bytes.is_empty() {
        return Ok(None);
    }
    let Some((&[a, b, c, d, w, x, y, z], _)) = bytes.split_first_chunk::<8>() else {
        return Err(AvifFault::CutShort);
    };
    let size =
        usize::try_from(u32::from_be_bytes([a, b, c, d])).map_err(|_| AvifFault::CutShort)?;
    // Sizes 0 and 1, to the end and 64-bit, are the file's top level's.
    let (whole, after) = bytes.split_at_checked(size).ok_or(AvifFault::CutShort)?;
    let body = whole.get(8..).ok_or(AvifFault::CutShort)?;
    Ok(Some(([w, x, y, z], body, after)))
}

/// Tiny AVIF files of made-up bytes.
#[cfg(test)]
pub(crate) mod fixture {
    pub(crate) fn boxed(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let size = u32::try_from(body.len() + 8).unwrap();
        [&size.to_be_bytes()[..], kind, body].concat()
    }

    /// A file whose item properties are `properties`.
    pub(crate) fn with_properties(properties: &[u8]) -> Vec<u8> {
        let iprp = boxed(b"iprp", &boxed(b"ipco", properties));
        let meta = [&[0_u8; 4][..], &boxed(b"pitm", &[0; 6]), &iprp].concat();
        [
            boxed(b"ftyp", b"avif\0\0\0\0avifmif1"),
            boxed(b"meta", &meta),
            boxed(b"mdat", b"synthetic"),
        ]
        .concat()
    }

    /// A file with a whole `av1C`.
    pub(crate) fn drawable() -> Vec<u8> {
        let ispe = boxed(b"ispe", &[0; 12]);
        with_properties(&[ispe, boxed(b"av1C", &[0x81, 0, 0x0c, 0])].concat())
    }

    /// A file as the earlier worker made it, with an empty `av1C`.
    pub(crate) fn undrawable() -> Vec<u8> {
        with_properties(&[boxed(b"ispe", &[0; 12]), boxed(b"av1C", &[])].concat())
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::fixture::{boxed, drawable, undrawable, with_properties};
    use super::*;

    fn checked(bytes: &[u8]) -> Result<(), AvifFault> {
        checked_as(bytes, bytes.len() as u64)
    }

    fn checked_as(bytes: &[u8], len: u64) -> Result<(), AvifFault> {
        check(len, |at, buffer| {
            let from = usize::try_from(at).unwrap();
            let held = from
                .checked_add(buffer.len())
                .and_then(|to| bytes.get(from..to));
            if let Some(held) = held {
                buffer.copy_from_slice(held);
            }
            Ok::<_, std::convert::Infallible>(held.is_some())
        })
        .unwrap()
    }

    #[test]
    fn a_whole_configuration_is_drawable() {
        assert_eq!(checked(&drawable()), Ok(()));
    }

    #[test]
    fn an_empty_short_or_other_configuration_is_not_drawable() {
        assert_eq!(checked(&undrawable()), Err(AvifFault::BadConfiguration));
        for body in [&[0x81, 0, 0][..], &[0x01, 0, 0, 0], &[0x82, 0, 0, 0]] {
            assert_eq!(
                checked(&with_properties(&boxed(b"av1C", body))),
                Err(AvifFault::BadConfiguration),
                "{body:?}"
            );
        }
        // One whole configuration does not make up for an empty one.
        let both = [boxed(b"av1C", &[0x81, 0, 0, 0]), boxed(b"av1C", &[])].concat();
        assert_eq!(
            checked(&with_properties(&both)),
            Err(AvifFault::BadConfiguration)
        );
    }

    #[test]
    fn a_missing_configuration_is_not_drawable() {
        assert_eq!(
            checked(&with_properties(&boxed(b"ispe", &[0; 12]))),
            Err(AvifFault::NoConfiguration)
        );
        assert_eq!(
            checked(&boxed(b"ftyp", b"avif\0\0\0\0")),
            Err(AvifFault::NoConfiguration)
        );
    }

    #[test]
    fn another_kind_of_file_is_not_an_avif() {
        for other in [
            &b""[..],
            b"avif",
            b"\xff\xd8\xff\xe0 synthetic",
            &boxed(b"ftyp", b"isom\0\0\0\0"),
        ] {
            assert_eq!(checked(other), Err(AvifFault::NotAvif));
        }
    }

    #[test]
    fn a_file_cut_short_anywhere_is_not_drawable() {
        let whole = drawable();
        for len in 0..whole.len() {
            let cut = whole.get(..len).unwrap();
            // Before its last box it is still a run of whole boxes: only the
            // recorded length tells.
            if len != whole.len() - boxed(b"mdat", b"synthetic").len() {
                assert!(checked(cut).is_err(), "cut to {len}");
            }
            // Shorter than its recorded length.
            assert!(
                checked_as(cut, whole.len() as u64).is_err(),
                "cut to {len}, recorded whole"
            );
        }
    }

    #[test]
    fn sizes_past_what_holds_them_are_refused() {
        // Each box in turn claims the most a size can say, or less than its
        // own header.
        let whole = drawable();
        for kind in [b"meta", b"iprp", b"ipco", b"av1C", b"mdat"] {
            let at = whole.windows(4).position(|w| w == kind).unwrap() - 4;
            for size in [u32::MAX, 7, 2] {
                let mut bytes = whole.clone();
                bytes[at..at + 4].copy_from_slice(&size.to_be_bytes());
                assert_eq!(
                    checked(&bytes),
                    Err(AvifFault::CutShort),
                    "{} of {size}",
                    kind.escape_ascii()
                );
            }
        }
        // A 64-bit size past the end of any file.
        let mut long = boxed(b"ftyp", b"avif\0\0\0\0");
        long.extend([&[0, 0, 0, 1][..], b"meta", &[0xff; 8]].concat());
        assert_eq!(checked(&long), Err(AvifFault::CutShort));
    }

    #[test]
    fn a_meta_box_past_the_bound_is_not_read() {
        let head = boxed(b"ftyp", b"avif\0\0\0\0");
        let body = MAX_META_BYTES + 1;
        let size = u32::try_from(body + 8).unwrap();
        let bytes = [&head[..], &size.to_be_bytes(), b"meta"].concat();
        let len = head.len() as u64 + u64::from(size);
        assert_eq!(checked_as(&bytes, len), Err(AvifFault::TooLarge));
    }

    #[test]
    fn more_top_level_boxes_than_the_bound_are_refused() {
        let mut bytes = boxed(b"ftyp", b"avif\0\0\0\0");
        for _ in 0..MAX_TOP_BOXES {
            bytes.extend(boxed(b"free", &[]));
        }
        assert_eq!(checked(&bytes), Err(AvifFault::TooLarge));
    }

    #[test]
    fn long_and_open_ended_top_level_sizes_are_read() {
        let whole = drawable();
        let at = whole.windows(4).position(|w| w == b"mdat").unwrap() - 4;
        let mut open = whole.clone();
        open[at..at + 4].copy_from_slice(&0_u32.to_be_bytes());
        assert_eq!(checked(&open), Ok(()));

        let mut long = whole[..at].to_vec();
        long.extend([&[0, 0, 0, 1][..], b"mdat", &20_u64.to_be_bytes(), &[0; 4]].concat());
        assert_eq!(checked(&long), Ok(()));
    }

    #[test]
    fn a_failed_read_is_the_callers_error() {
        assert_eq!(check(100, |_, _| Err::<bool, _>("read")), Err("read"));
    }
}
