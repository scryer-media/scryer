//! What kind of picture a title is, for choosing encoder settings.
//!
//! The classification reads only what the title row already holds: its
//! facet, its tags, its external ids and its canonical genres. It makes no
//! query and no remote call, and there is no override.

use scryer_domain::{CanonicalMediaTag, ExternalId, MediaFacet, Title};
use serde::{Deserialize, Serialize};

use crate::reason_codes::StoredReason;

/// The kinds of picture the encoder settings are chosen for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentType {
    /// Japanese-style 2D animation: flat colour, hard line art.
    Anime,
    /// Other animation, mostly 3D rendered.
    Animation,
    /// Live action with fast motion.
    Action,
    /// Everything else.
    #[default]
    Standard,
}

impl ContentType {
    /// Every kind, in a fixed order.
    pub const ALL: [ContentType; 4] = [
        ContentType::Anime,
        ContentType::Animation,
        ContentType::Action,
        ContentType::Standard,
    ];
}

/// Why a title was given its content type.
pub mod evidence {
    crate::reason_codes! {
        /// Why a title was given its content type.
        pub enum ContentEvidence {
            /// The title is in the Anime facet.
            FacetAnime => "TRANSCODE_CONTENT_FACET_ANIME",
            /// The title has an id from an anime-only catalogue (AniDB,
            /// MyAnimeList, AniList or Jikan).
            AnimeExternalId => "TRANSCODE_CONTENT_ANIME_EXTERNAL_ID",
            /// A title tag marks it as anime (`anime` or `anime-*`).
            AnimeTag => "TRANSCODE_CONTENT_ANIME_TAG",
            /// A corroborated canonical genre says anime.
            GenreAnime => "TRANSCODE_CONTENT_GENRE_ANIME",
            /// A corroborated canonical genre says animation.
            GenreAnimation => "TRANSCODE_CONTENT_GENRE_ANIMATION",
            /// A corroborated canonical genre says action.
            GenreAction => "TRANSCODE_CONTENT_GENRE_ACTION",
            /// Nothing on the title points elsewhere, so it is standard.
            NoSignal => "TRANSCODE_CONTENT_NO_SIGNAL",
        }
    }
}

/// A title's content type and the evidence codes that decided it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentClassification {
    pub content_type: ContentType,
    pub evidence: Vec<StoredReason<evidence::ContentEvidence>>,
}

/// The parts of a title the classification reads.
#[derive(Clone, Debug)]
pub struct ContentSignals<'a> {
    pub facet: MediaFacet,
    pub tags: &'a [String],
    pub external_ids: &'a [ExternalId],
    pub canonical_tags: &'a [CanonicalMediaTag],
}

impl<'a> ContentSignals<'a> {
    pub fn of(title: &'a Title) -> Self {
        Self {
            facet: title.facet.clone(),
            tags: &title.tags,
            external_ids: &title.external_ids,
            canonical_tags: &title.canonical_tags,
        }
    }
}

/// The key prefix of a canonical genre tag: `canonical:genre:<genre>`.
/// Lowercase; keys match it without regard to ASCII case.
pub const GENRE_TAG_KEY_PREFIX: &str = "canonical:genre:";

/// Whether the classification can read `tag`: its key is a canonical genre
/// key, whatever its category says. A narrow read keeps exactly these tags.
pub fn is_genre_tag(tag: &CanonicalMediaTag) -> bool {
    tag.key
        .get(..GENRE_TAG_KEY_PREFIX.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(GENRE_TAG_KEY_PREFIX))
}

/// The parts of one title the classification reads, owned, as a narrow
/// read of many titles returns them. Only genre tags are kept: they are the
/// only canonical tags the classification reads.
#[derive(Clone, Debug)]
pub struct TitleContentSignals {
    pub title_id: String,
    pub facet: MediaFacet,
    pub tags: Vec<String>,
    pub external_ids: Vec<ExternalId>,
    /// The title's canonical tags whose key is a genre key ([`is_genre_tag`]).
    pub genre_tags: Vec<CanonicalMediaTag>,
}

impl TitleContentSignals {
    /// The signals of a title already read whole.
    pub fn of(title: &Title) -> Self {
        Self {
            title_id: title.id.clone(),
            facet: title.facet.clone(),
            tags: title.tags.clone(),
            external_ids: title.external_ids.clone(),
            genre_tags: title
                .canonical_tags
                .iter()
                .filter(|tag| is_genre_tag(tag))
                .cloned()
                .collect(),
        }
    }

    pub fn signals(&self) -> ContentSignals<'_> {
        ContentSignals {
            facet: self.facet.clone(),
            tags: &self.tags,
            external_ids: &self.external_ids,
            canonical_tags: &self.genre_tags,
        }
    }
}

const ANIME_ID_SOURCES: [&str; 5] = ["anidb", "mal", "myanimelist", "anilist", "jikan"];

fn is_anime_id_source(source: &str) -> bool {
    let source = source.trim().to_ascii_lowercase().replace('-', "_");
    let source = source.strip_suffix("_id").unwrap_or(&source);
    ANIME_ID_SOURCES.contains(&source)
}

fn corroborated_genre(tags: &[CanonicalMediaTag], genre: &str) -> bool {
    let key = format!("{GENRE_TAG_KEY_PREFIX}{genre}");
    tags.iter().any(|tag| {
        tag.key.eq_ignore_ascii_case(&key)
            && crate::discovery::canonical_genre_tag_is_corroborated(tag)
    })
}

/// Classify a title. Anime is decided first, from any local anime hint, so
/// an anime film in the Movies facet is anime; an animation genre alone, as a
/// western 3D film has, is animation.
pub fn classify(signals: ContentSignals<'_>) -> ContentClassification {
    let mut anime = Vec::new();
    if signals.facet == MediaFacet::Anime {
        anime.push(evidence::ContentEvidence::FacetAnime.into());
    }
    if signals
        .external_ids
        .iter()
        .any(|id| !id.value.trim().is_empty() && is_anime_id_source(&id.source))
    {
        anime.push(evidence::ContentEvidence::AnimeExternalId.into());
    }
    if signals
        .tags
        .iter()
        .any(|tag| crate::audio_requirements::tag_marks_anime(tag))
    {
        anime.push(evidence::ContentEvidence::AnimeTag.into());
    }
    if corroborated_genre(signals.canonical_tags, "anime") {
        anime.push(evidence::ContentEvidence::GenreAnime.into());
    }
    let (content_type, evidence) = if !anime.is_empty() {
        (ContentType::Anime, anime)
    } else if corroborated_genre(signals.canonical_tags, "animation") {
        (
            ContentType::Animation,
            vec![evidence::ContentEvidence::GenreAnimation.into()],
        )
    } else if corroborated_genre(signals.canonical_tags, "action") {
        (
            ContentType::Action,
            vec![evidence::ContentEvidence::GenreAction.into()],
        )
    } else {
        (
            ContentType::Standard,
            vec![evidence::ContentEvidence::NoSignal.into()],
        )
    };
    ContentClassification {
        content_type,
        evidence,
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn genre(name: &str) -> CanonicalMediaTag {
        CanonicalMediaTag {
            affinity_signals: Vec::new(),
            key: format!("canonical:genre:{name}"),
            category: "genre".to_string(),
            name: name.to_string(),
            confidence: Some(0.95),
            sources: vec!["tmdb".to_string(), "tvdb".to_string()],
            source_tag_keys: Vec::new(),
            is_adult: false,
            is_spoiler: false,
        }
    }

    fn id(source: &str, value: &str) -> ExternalId {
        ExternalId {
            source: source.to_string(),
            kind: None,
            value: value.to_string(),
        }
    }

    fn classify_with(
        facet: MediaFacet,
        tags: &[String],
        ids: &[ExternalId],
        genres: &[CanonicalMediaTag],
    ) -> ContentClassification {
        classify(ContentSignals {
            facet,
            tags,
            external_ids: ids,
            canonical_tags: genres,
        })
    }

    #[test]
    fn evidence_codes_are_distinct_and_prefixed() {
        let set: HashSet<_> = evidence::ContentEvidence::CODES.iter().collect();
        assert_eq!(set.len(), evidence::ContentEvidence::CODES.len());
        for code in evidence::ContentEvidence::CODES {
            assert!(code.starts_with("TRANSCODE_CONTENT_"), "{code}");
            assert_eq!(code.to_ascii_uppercase(), *code);
        }
    }

    #[test]
    fn a_title_in_the_anime_facet_is_anime() {
        let got = classify_with(MediaFacet::Anime, &[], &[], &[]);
        assert_eq!(got.content_type, ContentType::Anime);
        assert_eq!(
            got.evidence,
            vec![evidence::ContentEvidence::FacetAnime.into()]
        );
    }

    #[test]
    fn an_anime_film_in_the_movies_facet_with_an_anime_id_is_anime() {
        // An animation genre is there too, as such films carry; the anime id
        // decides first.
        let got = classify_with(
            MediaFacet::Movie,
            &[],
            &[id("tmdb", "129"), id("myanimelist", "199")],
            &[genre("animation"), genre("fantasy")],
        );
        assert_eq!(got.content_type, ContentType::Anime);
        assert_eq!(
            got.evidence,
            vec![evidence::ContentEvidence::AnimeExternalId.into()]
        );
    }

    #[test]
    fn an_anime_film_known_only_by_a_tag_is_anime() {
        let got = classify_with(
            MediaFacet::Movie,
            &["anime-film".to_string()],
            &[id("tmdb", "129")],
            &[genre("animation")],
        );
        assert_eq!(got.content_type, ContentType::Anime);
        assert_eq!(
            got.evidence,
            vec![evidence::ContentEvidence::AnimeTag.into()]
        );
    }

    #[test]
    fn an_anime_film_known_only_by_a_corroborated_genre_is_anime() {
        let got = classify_with(
            MediaFacet::Movie,
            &[],
            &[],
            &[genre("animation"), genre("anime")],
        );
        assert_eq!(got.content_type, ContentType::Anime);
        assert_eq!(
            got.evidence,
            vec![evidence::ContentEvidence::GenreAnime.into()]
        );
    }

    #[test]
    fn a_western_3d_animated_film_stays_animation() {
        let got = classify_with(
            MediaFacet::Movie,
            &["family".to_string(), "animated".to_string()],
            &[id("tmdb", "862"), id("imdb", "tt0114709")],
            &[genre("animation"), genre("family"), genre("action")],
        );
        assert_eq!(got.content_type, ContentType::Animation);
        assert_eq!(
            got.evidence,
            vec![evidence::ContentEvidence::GenreAnimation.into()]
        );
    }

    #[test]
    fn an_uncorroborated_genre_does_not_decide() {
        let mut lone = genre("action");
        lone.sources = vec!["trakt".to_string()];
        lone.confidence = Some(0.85);
        let got = classify_with(MediaFacet::Movie, &[], &[], &[lone]);
        assert_eq!(got.content_type, ContentType::Standard);
        assert_eq!(
            got.evidence,
            vec![evidence::ContentEvidence::NoSignal.into()]
        );
    }

    #[test]
    fn action_and_standard_live_action() {
        let action = classify_with(MediaFacet::Movie, &[], &[], &[genre("action")]);
        assert_eq!(action.content_type, ContentType::Action);
        let drama = classify_with(MediaFacet::Series, &[], &[], &[genre("drama")]);
        assert_eq!(drama.content_type, ContentType::Standard);
    }

    /// Keeping only genre tags never changes a title's classification.
    #[test]
    fn owned_signals_classify_as_the_whole_title_does() {
        let mut keyword = genre("anime");
        keyword.key = "canonical:keyword:anime".to_string();
        keyword.category = "keyword".to_string();
        let mut title = crate::lifecycle_rules::facts::tests::title(None);
        title.tags = vec!["family".to_string()];
        title.external_ids = vec![id("tmdb", "862")];
        title.canonical_tags = vec![keyword, genre("animation")];
        let owned = TitleContentSignals::of(&title);
        assert_eq!(owned.genre_tags.len(), 1);
        assert_eq!(
            classify(owned.signals()),
            classify(ContentSignals::of(&title))
        );
    }

    /// The narrow read keeps a tag by its key, which is what the
    /// classification reads, not by its category.
    #[test]
    fn a_genre_key_in_another_category_is_kept_and_decides() {
        let mut filed_elsewhere = genre("anime");
        filed_elsewhere.category = "keyword".to_string();
        let mut genre_category_other_key = genre("action");
        genre_category_other_key.key = "canonical:keyword:action".to_string();
        let mut shouting = genre("animation");
        shouting.key = "CANONICAL:GENRE:ANIMATION".to_string();
        let mut title = crate::lifecycle_rules::facts::tests::title(None);
        title.facet = MediaFacet::Movie;
        title.tags = Vec::new();
        title.external_ids = Vec::new();
        title.canonical_tags = vec![
            filed_elsewhere.clone(),
            genre_category_other_key.clone(),
            shouting.clone(),
        ];

        let owned = TitleContentSignals::of(&title);
        let keys = owned
            .genre_tags
            .iter()
            .map(|tag| tag.key.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            keys,
            vec!["canonical:genre:anime", "CANONICAL:GENRE:ANIMATION"]
        );
        assert!(is_genre_tag(&filed_elsewhere));
        assert!(!is_genre_tag(&genre_category_other_key));
        assert!(is_genre_tag(&shouting));

        let narrow = classify(owned.signals());
        assert_eq!(narrow.content_type, ContentType::Anime);
        assert_eq!(
            narrow.evidence,
            vec![evidence::ContentEvidence::GenreAnime.into()]
        );
        assert_eq!(narrow, classify(ContentSignals::of(&title)));
    }

    #[test]
    fn a_short_or_unrelated_key_is_not_a_genre_key() {
        let mut tag = genre("x");
        for key in ["", "canonical:genre", "canonical:genr:x", "genre:anime"] {
            tag.key = key.to_string();
            assert!(!is_genre_tag(&tag), "{key}");
        }
        tag.key = "canonical:genre:".to_string();
        assert!(is_genre_tag(&tag));
    }

    #[test]
    fn an_empty_anime_id_is_no_evidence() {
        let got = classify_with(MediaFacet::Movie, &[], &[id("anidb", " ")], &[]);
        assert_eq!(got.content_type, ContentType::Standard);
    }
}
