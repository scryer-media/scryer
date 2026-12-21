//! Template fields added after the contract's first release: title facts
//! (content ratings, network, studio, language, country, the operator's tags,
//! public lists) and the video facts frame rate, aspect ratio and bit depth.
//!
//! A poster's input hash holds one of these only when it has a value and the
//! poster's template may show it, so adding a field never redraws a poster
//! whose template does not use it. [`LaterGroup`] decides which fields a
//! template may show.

use std::collections::BTreeMap;

use super::fields::genre_token;

/// A country whose content rating a template can show, as
/// `content_rating_<code>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OverlayRatingCountry {
    Us,
    Gb,
    Ca,
    Au,
    Nz,
    De,
    Fr,
    Nl,
    Es,
    It,
    Br,
    Jp,
    Kr,
}

impl OverlayRatingCountry {
    pub const ALL: [Self; 13] = [
        Self::Us,
        Self::Gb,
        Self::Ca,
        Self::Au,
        Self::Nz,
        Self::De,
        Self::Fr,
        Self::Nl,
        Self::Es,
        Self::It,
        Self::Br,
        Self::Jp,
        Self::Kr,
    ];

    /// The ISO 3166-1 code stored ratings carry.
    pub fn code(self) -> &'static str {
        match self {
            Self::Us => "US",
            Self::Gb => "GB",
            Self::Ca => "CA",
            Self::Au => "AU",
            Self::Nz => "NZ",
            Self::De => "DE",
            Self::Fr => "FR",
            Self::Nl => "NL",
            Self::Es => "ES",
            Self::It => "IT",
            Self::Br => "BR",
            Self::Jp => "JP",
            Self::Kr => "KR",
        }
    }

    /// The country a stored rating's code names. `UK` is read as `GB`.
    pub fn from_code(code: &str) -> Option<Self> {
        let code = code.trim();
        if code.eq_ignore_ascii_case("UK") {
            return Some(Self::Gb);
        }
        Self::ALL
            .into_iter()
            .find(|country| country.code().eq_ignore_ascii_case(code))
    }

    /// The template field holding this country's certification.
    pub fn field(self) -> &'static str {
        match self {
            Self::Us => "content_rating_us",
            Self::Gb => "content_rating_gb",
            Self::Ca => "content_rating_ca",
            Self::Au => "content_rating_au",
            Self::Nz => "content_rating_nz",
            Self::De => "content_rating_de",
            Self::Fr => "content_rating_fr",
            Self::Nl => "content_rating_nl",
            Self::Es => "content_rating_es",
            Self::It => "content_rating_it",
            Self::Br => "content_rating_br",
            Self::Jp => "content_rating_jp",
            Self::Kr => "content_rating_kr",
        }
    }
}

/// Longest certification a badge shows; a longer stored value is dropped
/// rather than cut, since a cut rating would misstate it.
pub const MAX_CERTIFICATION_CHARS: usize = 16;

/// A named title fact: the slug conditions match and the name labels show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayName {
    /// `hbo-max` for `HBO Max`.
    pub token: String,
    pub name: String,
}

impl OverlayName {
    /// The fact for a stored name, or `None` when it is blank or has no
    /// letter or digit a slug could keep.
    pub fn from_name(name: &str) -> Option<Self> {
        let name = name.trim();
        let token = genre_token(name);
        (!token.is_empty()).then(|| Self {
            token,
            name: name.to_string(),
        })
    }
}

/// A two- or three-letter code (`en`, `us`, `fra`), lowercased, or `None`
/// for anything else.
pub fn overlay_code(value: &str) -> Option<String> {
    let value = value.trim();
    ((2..=3).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_alphabetic()))
        .then(|| value.to_ascii_lowercase())
}

/// Facts about a title, not its files, that templates can show. Empty on
/// episode images.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OverlayTitleFacts {
    /// The first certification of each country a template can name.
    pub content_ratings: BTreeMap<OverlayRatingCountry, String>,
    pub network: Option<OverlayName>,
    pub studio: Option<OverlayName>,
    /// The original language's code, lowercase.
    pub original_language: Option<String>,
    /// The country of origin's code, lowercase.
    pub country: Option<String>,
    /// Slugs of the operator's tags on the title, in stored order.
    pub user_tags: Vec<String>,
    /// Slugs of the public lists the title is on, by list name.
    pub lists: Vec<String>,
    /// The streaming service that made the title, when it is one's own.
    pub streaming_original: Option<OverlayStreamingOriginal>,
}

impl OverlayTitleFacts {
    /// Add one stored certification for `country`; the first one a country
    /// names is kept.
    pub fn add_certification(&mut self, country: &str, certification: &str) {
        let Some(country) = OverlayRatingCountry::from_code(country) else {
            return;
        };
        let certification = certification.trim();
        if certification.is_empty() || certification.chars().count() > MAX_CERTIFICATION_CHARS {
            return;
        }
        self.content_ratings
            .entry(country)
            .or_insert_with(|| certification.to_string());
    }

    /// Add one of the title's tags. Structured `scryer:` entries are not
    /// tags the operator named and are left out.
    pub fn add_user_tag(&mut self, label: &str) {
        if label.trim_start().starts_with(STRUCTURED_TAG_PREFIX) {
            return;
        }
        push_token(&mut self.user_tags, genre_token(label));
    }

    /// Add a public list the title is on.
    pub fn add_list(&mut self, name: &str) {
        push_token(&mut self.lists, genre_token(name));
    }

    /// Consider one company that made the title: a series' network, a
    /// movie's studio or one of its production companies, most telling
    /// first. The first that is a streaming service decides.
    pub fn add_maker(&mut self, name: &str) {
        if self.streaming_original.is_none() {
            self.streaming_original = OverlayStreamingOriginal::from_company(name);
        }
    }
}

/// A streaming service whose own titles a poster can mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OverlayStreamingOriginal {
    Netflix,
    AppleTv,
    PrimeVideo,
    DisneyPlus,
    Hbo,
    Hulu,
    ParamountPlus,
    Peacock,
}

impl OverlayStreamingOriginal {
    pub const ALL: [Self; 8] = [
        Self::Netflix,
        Self::AppleTv,
        Self::PrimeVideo,
        Self::DisneyPlus,
        Self::Hbo,
        Self::Hulu,
        Self::ParamountPlus,
        Self::Peacock,
    ];

    pub fn token(self) -> &'static str {
        match self {
            Self::Netflix => "netflix",
            Self::AppleTv => "apple-tv",
            Self::PrimeVideo => "prime-video",
            Self::DisneyPlus => "disney-plus",
            Self::Hbo => "hbo",
            Self::Hulu => "hulu",
            Self::ParamountPlus => "paramount-plus",
            Self::Peacock => "peacock",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Netflix => "Netflix",
            Self::AppleTv => "Apple TV",
            Self::PrimeVideo => "Prime Video",
            Self::DisneyPlus => "Disney+",
            Self::Hbo => "HBO",
            Self::Hulu => "Hulu",
            Self::ParamountPlus => "Paramount+",
            Self::Peacock => "Peacock",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|service| service.token() == token)
    }

    /// The service a network or production company name belongs to, or
    /// `None` for any other company. Names are those TVDB and TMDB use for
    /// the services' own channels and studios; `+` reads as `plus`, so
    /// `Disney+` is the service and `Disney` the film studio.
    pub fn from_company(name: &str) -> Option<Self> {
        let slug = genre_token(&name.replace('+', " plus"));
        Some(match slug.as_str() {
            "netflix" | "netflix-studios" | "netflix-animation" | "netflix-animation-studios" => {
                Self::Netflix
            }
            "apple-tv" | "apple-tv-plus" | "apple-original-films" | "apple-studios" => {
                Self::AppleTv
            }
            "prime-video" | "amazon-prime-video" | "amazon" | "amazon-studios"
            | "amazon-mgm-studios" | "amazon-freevee" => Self::PrimeVideo,
            "disney-plus" => Self::DisneyPlus,
            "hbo" | "hbo-max" | "max" | "hbo-films" | "hbo-documentary-films" => Self::Hbo,
            "hulu" | "hulu-originals" => Self::Hulu,
            "paramount-plus" => Self::ParamountPlus,
            "peacock" => Self::Peacock,
            _ => return None,
        })
    }
}

/// The reserved namespace of structured per-title settings in a title's
/// tags.
const STRUCTURED_TAG_PREFIX: &str = "scryer:";

fn push_token(tokens: &mut Vec<String>, token: String) {
    if !token.is_empty() && !tokens.contains(&token) {
        tokens.push(token);
    }
}

/// The video frame rate, to the common broadcast and film rates.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OverlayFrameRate {
    Fps23976,
    Fps24,
    Fps25,
    Fps29970,
    Fps30,
    Fps48,
    Fps50,
    Fps59940,
    Fps60,
    Fps120,
}

impl OverlayFrameRate {
    pub const ALL: [Self; 10] = [
        Self::Fps23976,
        Self::Fps24,
        Self::Fps25,
        Self::Fps29970,
        Self::Fps30,
        Self::Fps48,
        Self::Fps50,
        Self::Fps59940,
        Self::Fps60,
        Self::Fps120,
    ];

    pub fn token(self) -> &'static str {
        match self {
            Self::Fps23976 => "23.976",
            Self::Fps24 => "24",
            Self::Fps25 => "25",
            Self::Fps29970 => "29.97",
            Self::Fps30 => "30",
            Self::Fps48 => "48",
            Self::Fps50 => "50",
            Self::Fps59940 => "59.94",
            Self::Fps60 => "60",
            Self::Fps120 => "120",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|rate| rate.token() == token)
    }

    fn value(self) -> f64 {
        match self {
            Self::Fps23976 => 24_000.0 / 1_001.0,
            Self::Fps24 => 24.0,
            Self::Fps25 => 25.0,
            Self::Fps29970 => 30_000.0 / 1_001.0,
            Self::Fps30 => 30.0,
            Self::Fps48 => 48.0,
            Self::Fps50 => 50.0,
            Self::Fps59940 => 60_000.0 / 1_001.0,
            Self::Fps60 => 60.0,
            Self::Fps120 => 120.0,
        }
    }

    /// The rate a stored frame rate (`23.976`, `25.000`) is, within 0.01
    /// fps; `None` for a rate between them or one that does not parse.
    pub fn from_stored(stored: &str) -> Option<Self> {
        let fps = stored.trim().parse::<f64>().ok()?;
        if !fps.is_finite() {
            return None;
        }
        Self::ALL
            .into_iter()
            .find(|rate| (rate.value() - fps).abs() < 0.01)
    }
}

/// The picture's shape, from the video's dimensions, to the common ratios.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OverlayAspectRatio {
    Ratio133,
    Ratio166,
    Ratio178,
    Ratio185,
    Ratio200,
    Ratio220,
    Ratio239,
}

impl OverlayAspectRatio {
    pub const ALL: [Self; 7] = [
        Self::Ratio133,
        Self::Ratio166,
        Self::Ratio178,
        Self::Ratio185,
        Self::Ratio200,
        Self::Ratio220,
        Self::Ratio239,
    ];

    pub fn token(self) -> &'static str {
        match self {
            Self::Ratio133 => "1.33",
            Self::Ratio166 => "1.66",
            Self::Ratio178 => "1.78",
            Self::Ratio185 => "1.85",
            Self::Ratio200 => "2.00",
            Self::Ratio220 => "2.20",
            Self::Ratio239 => "2.39",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ratio133 => "4:3",
            Self::Ratio166 => "1.66:1",
            Self::Ratio178 => "16:9",
            Self::Ratio185 => "1.85:1",
            Self::Ratio200 => "2:1",
            Self::Ratio220 => "2.20:1",
            Self::Ratio239 => "2.39:1",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|ratio| ratio.token() == token)
    }

    fn value(self) -> f64 {
        match self {
            Self::Ratio133 => 4.0 / 3.0,
            Self::Ratio166 => 1.66,
            Self::Ratio178 => 16.0 / 9.0,
            Self::Ratio185 => 1.85,
            Self::Ratio200 => 2.0,
            Self::Ratio220 => 2.2,
            Self::Ratio239 => 2.39,
        }
    }

    /// The nearest common ratio to `width` by `height`, or `None` when the
    /// picture is further than 0.06 from every one. 2.35 and 2.40 encodes
    /// read as 2.39.
    pub fn from_dimensions(width: i64, height: i64) -> Option<Self> {
        if width <= 0 || height <= 0 {
            return None;
        }
        let ratio = width as f64 / height as f64;
        Self::ALL
            .into_iter()
            .map(|candidate| (candidate, (candidate.value() - ratio).abs()))
            .filter(|(_, distance)| *distance <= 0.06)
            .min_by(|(_, left), (_, right)| left.total_cmp(right))
            .map(|(candidate, _)| candidate)
    }
}

/// A group of fields added after the first release, named in a template by
/// any of its fields. The input hash holds a group's values only for a
/// template that may show them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaterGroup {
    Genre,
    ContentRating,
    Network,
    Studio,
    OriginalLanguage,
    Country,
    UserTag,
    List,
    BitDepth,
    FrameRate,
    AspectRatio,
    StreamingOriginal,
}

impl LaterGroup {
    pub const ALL: [Self; 12] = [
        Self::Genre,
        Self::ContentRating,
        Self::Network,
        Self::Studio,
        Self::OriginalLanguage,
        Self::Country,
        Self::UserTag,
        Self::List,
        Self::BitDepth,
        Self::FrameRate,
        Self::AspectRatio,
        Self::StreamingOriginal,
    ];

    /// Text every field of the group contains.
    fn stem(self) -> &'static str {
        match self {
            Self::Genre => "genre",
            Self::ContentRating => "content_rating",
            Self::Network => "network",
            Self::Studio => "studio",
            Self::OriginalLanguage => "original_language",
            Self::Country => "country",
            Self::UserTag => "user_tag",
            Self::List => "list",
            Self::BitDepth => "bit_depth",
            Self::FrameRate => "frame_rate",
            Self::AspectRatio => "aspect_ratio",
            Self::StreamingOriginal => "streaming_original",
        }
    }

    /// Whether `svg` may name one of the group's fields. Over-approximates:
    /// any mention, comments included, counts. A false yes costs a redraw
    /// when the value changes and nothing else.
    pub fn named_in(self, svg: &str) -> bool {
        svg.contains(self.stem())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_rates_snap_to_common_rates() {
        assert_eq!(
            OverlayFrameRate::from_stored("23.976"),
            Some(OverlayFrameRate::Fps23976)
        );
        assert_eq!(
            OverlayFrameRate::from_stored("25.000"),
            Some(OverlayFrameRate::Fps25)
        );
        assert_eq!(
            OverlayFrameRate::from_stored("59.940"),
            Some(OverlayFrameRate::Fps59940)
        );
        assert_eq!(OverlayFrameRate::from_stored("27.5"), None);
        assert_eq!(OverlayFrameRate::from_stored("NaN"), None);
        assert_eq!(OverlayFrameRate::from_stored(""), None);
    }

    #[test]
    fn aspect_ratios_snap_to_the_nearest_common_ratio() {
        let ratio = |w, h| OverlayAspectRatio::from_dimensions(w, h).map(|r| r.token());
        assert_eq!(ratio(1920, 1080), Some("1.78"));
        assert_eq!(ratio(1920, 800), Some("2.39"));
        assert_eq!(ratio(1920, 816), Some("2.39"));
        assert_eq!(ratio(1998, 1080), Some("1.85"));
        assert_eq!(ratio(1440, 1080), Some("1.33"));
        assert_eq!(ratio(3840, 1600), Some("2.39"));
        assert_eq!(ratio(1080, 1920), None);
        assert_eq!(ratio(0, 1080), None);
    }

    #[test]
    fn title_facts_keep_slugs_and_the_first_certification() {
        let mut facts = OverlayTitleFacts::default();
        facts.add_certification("us", "R");
        facts.add_certification("US", "NC-17");
        facts.add_certification("UK", "15");
        facts.add_certification("ZZ", "X");
        facts.add_certification("DE", " ");
        facts.add_user_tag("4k remaster");
        facts.add_user_tag("scryer:release-numbering:absolute");
        facts.add_user_tag("4K Remaster");
        facts.add_list("IMDb Top 250");
        assert_eq!(
            facts.content_ratings,
            BTreeMap::from([
                (OverlayRatingCountry::Us, "R".to_string()),
                (OverlayRatingCountry::Gb, "15".to_string()),
            ])
        );
        assert_eq!(facts.user_tags, ["4k-remaster"]);
        assert_eq!(facts.lists, ["imdb-top-250"]);
        assert_eq!(overlay_code(" EN "), Some("en".to_string()));
        assert_eq!(overlay_code("english"), None);
        assert_eq!(OverlayName::from_name("  "), None);
    }

    #[test]
    fn streaming_originals_come_from_the_first_service_maker() {
        let original = OverlayStreamingOriginal::from_company;
        assert_eq!(original("Netflix"), Some(OverlayStreamingOriginal::Netflix));
        assert_eq!(
            original("Apple TV+"),
            Some(OverlayStreamingOriginal::AppleTv)
        );
        assert_eq!(
            original("Apple Original Films"),
            Some(OverlayStreamingOriginal::AppleTv)
        );
        assert_eq!(
            original("Amazon MGM Studios"),
            Some(OverlayStreamingOriginal::PrimeVideo)
        );
        assert_eq!(
            original("Disney+"),
            Some(OverlayStreamingOriginal::DisneyPlus)
        );
        assert_eq!(original("Disney"), None);
        assert_eq!(original("Walt Disney Pictures"), None);
        assert_eq!(original("HBO Max"), Some(OverlayStreamingOriginal::Hbo));
        assert_eq!(
            original("Paramount+"),
            Some(OverlayStreamingOriginal::ParamountPlus)
        );
        assert_eq!(original("Paramount Pictures"), None);
        assert_eq!(original(" "), None);

        let mut facts = OverlayTitleFacts::default();
        facts.add_maker("A24");
        facts.add_maker("Apple Studios");
        facts.add_maker("Netflix");
        assert_eq!(
            facts.streaming_original,
            Some(OverlayStreamingOriginal::AppleTv)
        );
        for service in OverlayStreamingOriginal::ALL {
            assert_eq!(
                OverlayStreamingOriginal::from_token(service.token()),
                Some(service)
            );
            assert_eq!(
                original(service.label()),
                Some(service),
                "{}",
                service.label()
            );
        }
    }
}
