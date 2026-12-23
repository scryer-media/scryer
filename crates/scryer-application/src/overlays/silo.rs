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

/// A numeric provider ID as Silo keeps it: trimmed, otherwise unchanged.
fn digits(id: Option<&str>) -> Option<String> {
    let id = id?.trim();
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
}

#[cfg(test)]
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
}
