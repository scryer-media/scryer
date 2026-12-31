//! Silo content ids. Silo keys titles by deterministic content ids built
//! from provider ids (`movie-tmdb-1001`, `series-tvdb-4004`), and its
//! Jellyfin-compatible item ids are one-way hashes of those, so a title is
//! found in Silo by building the ids from its own TMDB, TVDB and IMDb ids in
//! Silo's order and asking which of them Silo has.

use super::ports::PosterOverlayInputs;

/// Silo content IDs the title can have, most likely first: TMDB, IMDb, TVDB
/// for a movie; TVDB, TMDB, IMDb for a series. This mirrors Silo's own anchor
/// order, and the rest cover a title Silo matched through another provider.
pub fn silo_content_ids(inputs: &PosterOverlayInputs) -> Vec<String> {
    // A title whose facet is not known is looked for as a series.
    let movie = inputs.facet.as_ref().is_some_and(|facet| {
        crate::facet_definition(facet).metadata_entity == crate::MetadataEntity::Movie
    });
    let tmdb = digits(inputs.tmdb_id.as_deref()).map(|id| ("tmdb", id));
    let tvdb = digits(inputs.tvdb_id.as_deref()).map(|id| ("tvdb", id));
    let imdb = inputs
        .imdb_id
        .as_deref()
        .map(|id| id.trim().to_ascii_lowercase())
        .filter(|id| {
            id.len() > 2 && id.starts_with("tt") && id[2..].bytes().all(|b| b.is_ascii_digit())
        })
        .map(|id| ("imdb", id));
    let (kind, order) = if movie {
        ("movie", [tmdb, imdb, tvdb])
    } else {
        ("series", [tvdb, tmdb, imdb])
    };
    order
        .into_iter()
        .flatten()
        .map(|(provider, id)| format!("{kind}-{provider}-{id}"))
        .collect()
}

/// The content id Silo gives a season of the series `series_content_id`:
/// `season-<provider>-<id>-<number>`, built the way Silo builds it from a
/// provider-anchored series id such as `series-tvdb-296762`. `None` for any
/// other series id, whose seasons Silo keys by ids that cannot be built.
pub fn silo_season_content_id(series_content_id: &str, season_number: u32) -> Option<String> {
    let body = series_content_id.trim().strip_prefix("series-")?;
    let (provider, id) = body.split_once('-')?;
    let canonical = match provider {
        "tmdb" | "tvdb" => !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()),
        "imdb" => id
            .strip_prefix("tt")
            .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())),
        _ => false,
    };
    canonical.then(|| format!("season-{provider}-{id}-{season_number}"))
}

/// The content id Silo packed into a Jellyfin item id it serves. Silo's
/// Jellyfin API hands out item ids that are its own content id in a
/// reversible binary form: one kind byte, then a tag, a provider code, the
/// provider id's digit count and value, and a season and episode number where
/// the tag has them. `None` for an id in any other form, which Silo serves
/// for items it keyed before content ids.
pub fn silo_content_id_from_item_id(item_id: &str) -> Option<String> {
    const MOVIE: u8 = 0xC0;
    const SERIES: u8 = 0xC1;
    const SEASON: u8 = 0xC2;
    const EPISODE: u8 = 0xC3;
    const LOCAL: u8 = 0xC4;

    let bytes = *uuid::Uuid::parse_str(item_id.trim()).ok()?.as_bytes();
    let (&tag, mut body) = bytes[1..].split_first()?;
    if tag == LOCAL {
        // An unmatched item: the rest of the id is its path hash.
        let mut id = String::from("local-");
        for byte in body {
            id.push_str(&format!("{byte:02x}"));
        }
        return Some(id);
    }
    let (kind, numbers) = match tag {
        MOVIE => ("movie", 0),
        SERIES => ("series", 0),
        SEASON => ("season", 1),
        EPISODE => ("episode", 2),
        _ => return None,
    };
    let (&provider_code, rest) = body.split_first()?;
    body = rest;
    let (provider, prefix) = match provider_code {
        1 => ("tmdb", ""),
        2 => ("imdb", "tt"),
        3 => ("tvdb", ""),
        _ => return None,
    };
    let width = usize::try_from(read_uvarint(&mut body)?).ok()?;
    // A u64 has at most 20 digits; Silo never writes a wider count.
    if width == 0 || width > 20 {
        return None;
    }
    let value = read_uvarint(&mut body)?;
    let mut id = format!("{kind}-{provider}-{prefix}{value:0width$}");
    for _ in 0..numbers {
        id.push_str(&format!("-{}", read_uvarint(&mut body)?));
    }
    Some(id)
}

/// Reads one unsigned LEB128 number from the front of `bytes` and moves past
/// it. `None` when the bytes end mid-number or the number overflows a `u64`.
fn read_uvarint(bytes: &mut &[u8]) -> Option<u64> {
    let mut value = 0u64;
    for (index, &byte) in bytes.iter().enumerate().take(10) {
        let part = u64::from(byte & 0x7f);
        let shift = u32::try_from(index).ok()? * 7;
        if shift == 63 && part > 1 {
            return None;
        }
        value |= part << shift;
        if byte & 0x80 == 0 {
            *bytes = &bytes[index + 1..];
            return Some(value);
        }
    }
    None
}

/// A numeric provider ID as Silo keeps it: trimmed, otherwise unchanged.
fn digits(id: Option<&str>) -> Option<String> {
    let id = id?.trim();
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;
    use scryer_domain::MediaFacet;

    fn inputs(
        facet: MediaFacet,
        tmdb: Option<&str>,
        tvdb: Option<&str>,
        imdb: Option<&str>,
    ) -> PosterOverlayInputs {
        PosterOverlayInputs {
            facet: Some(facet),
            tmdb_id: tmdb.map(str::to_string),
            tvdb_id: tvdb.map(str::to_string),
            imdb_id: imdb.map(str::to_string),
            ..PosterOverlayInputs::default()
        }
    }

    #[test]
    fn content_ids_follow_silos_anchor_order() {
        assert_eq!(
            silo_content_ids(&inputs(
                MediaFacet::Movie,
                Some("1001"),
                Some("2002"),
                Some("tt1000001")
            )),
            ["movie-tmdb-1001", "movie-imdb-tt1000001", "movie-tvdb-2002"]
        );
        assert_eq!(
            silo_content_ids(&inputs(
                MediaFacet::Series,
                Some("3003"),
                Some("4004"),
                None
            )),
            ["series-tvdb-4004", "series-tmdb-3003"]
        );
        // Anime is a series to Silo.
        assert_eq!(
            silo_content_ids(&inputs(MediaFacet::Anime, None, Some("5005"), None)),
            ["series-tvdb-5005"]
        );
        // So is a title whose facet is not known.
        let unknown = PosterOverlayInputs {
            facet: None,
            ..inputs(MediaFacet::Movie, Some("6006"), Some("7007"), None)
        };
        assert_eq!(
            silo_content_ids(&unknown),
            ["series-tvdb-7007", "series-tmdb-6006"]
        );
    }

    #[test]
    fn malformed_ids_are_skipped() {
        assert!(
            silo_content_ids(&inputs(
                MediaFacet::Movie,
                Some("abc"),
                Some(" "),
                Some("nm123")
            ))
            .is_empty()
        );
        assert_eq!(
            silo_content_ids(&inputs(MediaFacet::Movie, None, None, Some(" TT2000002 "))),
            ["movie-imdb-tt2000002"]
        );
    }

    #[test]
    fn item_ids_unpack_to_silo_content_ids() {
        assert_eq!(
            silo_content_id_from_item_id("02c10306-e8b7-1900-0000-000000000000").as_deref(),
            Some("series-tvdb-416744")
        );
        assert_eq!(
            silo_content_id_from_item_id("04c20306-e8b7-1902-0000-000000000000").as_deref(),
            Some("season-tvdb-416744-2")
        );
        assert_eq!(
            silo_content_id_from_item_id("02c30306e8b719020800000000000000").as_deref(),
            Some("episode-tvdb-416744-2-8")
        );
        // An IMDb id keeps its prefix and leading zeros: tt0000123.
        assert_eq!(
            silo_content_id_from_item_id("01c00207-7b00-0000-0000-000000000000").as_deref(),
            Some("movie-imdb-tt0000123")
        );
        assert_eq!(
            silo_content_id_from_item_id("01c40102-0304-0506-0708-090a0b0c0d0e").as_deref(),
            Some("local-0102030405060708090a0b0c0d0e")
        );
    }

    #[test]
    fn other_item_ids_do_not_unpack() {
        for id in [
            "",
            "item-1",
            // Silo's older numeric form: the tag byte is zero.
            "01000000-0000-0000-0000-00000000002a",
            // An unknown provider code.
            "02c10906-e8b7-1900-0000-000000000000",
            // A digit count no number can have.
            "02c10340-e8b7-1900-0000-000000000000",
            // A number that never ends.
            "02c10306-ffff-ffff-ffff-ffffffffffff",
        ] {
            assert_eq!(silo_content_id_from_item_id(id), None, "{id}");
        }
    }
}
