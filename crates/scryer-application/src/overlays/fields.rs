//! Badge fields: normalisation of probe data into the closed vocabulary the
//! template contract exposes, aggregation across a title's files, and the
//! hashes that decide whether a poster needs rebuilding.
//!
//! Everything here is pure policy. The vocabulary is part of the public
//! template contract: a token may be added, but an
//! existing token must never change meaning.

use std::collections::BTreeMap;

use chrono::{DateTime, Days, Local, NaiveDate, TimeZone, Utc};

use scryer_domain::MediaFacet;

use super::facts::{
    LaterGroup, OverlayAspectRatio, OverlayFrameRate, OverlayRatingCountry,
    OverlayStreamingOriginal, OverlayTitleFacts, overlay_code,
};
use super::reasons;
use crate::helpers::{
    HashDomain, blake3_identity_hex, blake3_identity_hex_of_bytes, blake3_identity_hex_of_parts,
};
use crate::lifecycle_rules::poster_badges::lifecycle_badge_days_left_in;
use crate::{AppError, AppResult, RefusalFact, TitleExternalRating};

/// Probe and parse facts for one media file, as stored on `media_files`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OverlayMediaFacts {
    pub video_width: Option<i64>,
    pub video_height: Option<i64>,
    /// Release-name resolution (`2160p`, `1080p`, ...), used when the file has
    /// not been probed.
    pub parsed_resolution: Option<String>,
    /// `Dolby Vision`, `HDR10+`, `HDR10`, `HLG`, or absent.
    pub video_hdr_format: Option<String>,
    pub audio_codec: Option<String>,
    pub audio_profile: Option<String>,
    pub audio_channels: Option<i64>,
    pub edition: Option<String>,
    /// Probed codec name (`hevc`, `h264`, ...).
    pub video_codec: Option<String>,
    /// Release-name codec (`H.265`, `x264`, ...), used when not probed.
    pub video_codec_parsed: Option<String>,
    /// Release source from the file's release name (`BluRay`, `WEB-DL`,
    /// `Remux`, ...).
    pub source_type: Option<String>,
    /// The file's path; its `{edition-...}` tag names the edition when the
    /// parsed `edition` is empty.
    pub file_path: Option<String>,
    /// Probed bits per video sample.
    pub video_bit_depth: Option<i64>,
    /// Probed frame rate, as stored (`23.976`).
    pub video_frame_rate: Option<String>,
}

impl OverlayMediaFacts {
    /// This file's edition: the parsed value, else the Plex/Radarr-style
    /// `{edition-Name}` tag in the file name.
    pub fn edition_name(&self) -> Option<String> {
        self.edition
            .as_deref()
            .map(str::trim)
            .filter(|edition| !edition.is_empty())
            .map(str::to_string)
            .or_else(|| self.file_path.as_deref().and_then(edition_from_file_name))
    }

    fn is_probed(&self) -> bool {
        self.video_width.is_some() || self.video_height.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OverlayResolution {
    Sd,
    Hd720,
    Hd1080,
    Uhd2160,
}

impl OverlayResolution {
    /// Every value, best first: the options a template preview offers.
    pub const ALL: [Self; 4] = [Self::Uhd2160, Self::Hd1080, Self::Hd720, Self::Sd];

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.token() == token)
    }

    pub fn token(self) -> &'static str {
        match self {
            Self::Uhd2160 => "2160p",
            Self::Hd1080 => "1080p",
            Self::Hd720 => "720p",
            Self::Sd => "sd",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Uhd2160 => "4K",
            Self::Hd1080 => "1080P",
            Self::Hd720 => "720P",
            Self::Sd => "SD",
        }
    }

    fn from_dimensions(width: i64, height: i64) -> Option<Self> {
        if width <= 0 && height <= 0 {
            return None;
        }
        // Width carries the class for scope and letterboxed encodes, height
        // for pillarboxed ones; either reaching a threshold is enough.
        Some(if width >= 3200 || height >= 1800 {
            Self::Uhd2160
        } else if width >= 1800 || height >= 900 {
            Self::Hd1080
        } else if width >= 1200 || height >= 600 {
            Self::Hd720
        } else {
            Self::Sd
        })
    }

    fn from_parsed(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "2160p" | "4k" | "uhd" | "4320p" => Some(Self::Uhd2160),
            "1080p" | "1080i" => Some(Self::Hd1080),
            "720p" => Some(Self::Hd720),
            "576p" | "576i" | "540p" | "480p" | "480i" | "360p" | "sd" => Some(Self::Sd),
            _ => None,
        }
    }

    fn resolve(facts: &OverlayMediaFacts) -> Option<Self> {
        match (facts.video_width, facts.video_height) {
            (None, None) => facts
                .parsed_resolution
                .as_deref()
                .and_then(Self::from_parsed),
            (width, height) => Self::from_dimensions(width.unwrap_or(0), height.unwrap_or(0))
                .or_else(|| {
                    facts
                        .parsed_resolution
                        .as_deref()
                        .and_then(Self::from_parsed)
                }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OverlayHdr {
    Sdr,
    Hlg,
    Hdr10,
    Hdr10Plus,
    DolbyVision,
}

impl OverlayHdr {
    pub const ALL: [Self; 5] = [
        Self::DolbyVision,
        Self::Hdr10Plus,
        Self::Hdr10,
        Self::Hlg,
        Self::Sdr,
    ];

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.token() == token)
    }

    pub fn token(self) -> &'static str {
        match self {
            Self::DolbyVision => "dv",
            Self::Hdr10Plus => "hdr10plus",
            Self::Hdr10 => "hdr10",
            Self::Hlg => "hlg",
            Self::Sdr => "sdr",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::DolbyVision => "DOLBY VISION",
            Self::Hdr10Plus => "HDR10+",
            Self::Hdr10 => "HDR10",
            Self::Hlg => "HLG",
            Self::Sdr => "SDR",
        }
    }

    fn resolve(facts: &OverlayMediaFacts) -> Option<Self> {
        match facts.video_hdr_format.as_deref().map(str::trim) {
            Some(value) if value.eq_ignore_ascii_case("dolby vision") => Some(Self::DolbyVision),
            Some(value) if value.eq_ignore_ascii_case("hdr10+") => Some(Self::Hdr10Plus),
            Some(value) if value.eq_ignore_ascii_case("hdr10") => Some(Self::Hdr10),
            Some(value) if value.eq_ignore_ascii_case("hlg") => Some(Self::Hlg),
            Some(value) if !value.is_empty() => None,
            // The probe writes no HDR format for SDR video. Without a probe we
            // cannot tell SDR from unknown.
            _ if facts.is_probed() => Some(Self::Sdr),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlayAudio {
    DtsX,
    TrueHdAtmos,
    DdPlusAtmos,
    DtsHdMa,
    TrueHd,
    Pcm,
    Flac,
    DtsHdHra,
    Dts,
    DdPlus,
    Dd,
    Opus,
    Aac,
    Mp3,
    Other,
}

impl OverlayAudio {
    pub const ALL: [Self; 15] = [
        Self::DtsX,
        Self::TrueHdAtmos,
        Self::DdPlusAtmos,
        Self::DtsHdMa,
        Self::TrueHd,
        Self::Pcm,
        Self::Flac,
        Self::DtsHdHra,
        Self::Dts,
        Self::DdPlus,
        Self::Dd,
        Self::Opus,
        Self::Aac,
        Self::Mp3,
        Self::Other,
    ];

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.token() == token)
    }

    pub fn token(self) -> &'static str {
        match self {
            Self::DtsX => "dtsx",
            Self::TrueHdAtmos => "truehd_atmos",
            Self::DdPlusAtmos => "ddp_atmos",
            Self::DtsHdMa => "dtshd_ma",
            Self::TrueHd => "truehd",
            Self::Pcm => "pcm",
            Self::Flac => "flac",
            Self::DtsHdHra => "dtshd_hra",
            Self::Dts => "dts",
            Self::DdPlus => "ddp",
            Self::Dd => "dd",
            Self::Opus => "opus",
            Self::Aac => "aac",
            Self::Mp3 => "mp3",
            Self::Other => "other",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::DtsX => "DTS:X",
            Self::TrueHdAtmos => "TRUEHD ATMOS",
            Self::DdPlusAtmos => "DD+ ATMOS",
            Self::DtsHdMa => "DTS-HD MA",
            Self::TrueHd => "TRUEHD",
            Self::Pcm => "PCM",
            Self::Flac => "FLAC",
            Self::DtsHdHra => "DTS-HD HRA",
            Self::Dts => "DTS",
            Self::DdPlus => "DD+",
            Self::Dd => "DD",
            Self::Opus => "OPUS",
            Self::Aac => "AAC",
            Self::Mp3 => "MP3",
            Self::Other => "AUDIO",
        }
    }

    fn rank(self) -> u8 {
        match self {
            Self::DtsX => 100,
            Self::TrueHdAtmos => 95,
            Self::DdPlusAtmos => 85,
            Self::DtsHdMa => 80,
            Self::TrueHd => 78,
            Self::Pcm => 75,
            Self::Flac => 74,
            Self::DtsHdHra => 60,
            Self::Dts => 50,
            Self::DdPlus => 45,
            Self::Dd => 40,
            Self::Opus => 30,
            Self::Aac => 25,
            Self::Mp3 => 10,
            Self::Other => 1,
        }
    }

    fn resolve(facts: &OverlayMediaFacts) -> Option<Self> {
        let codec = facts
            .audio_codec
            .as_deref()
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty());
        let profile = facts.audio_profile.as_deref().unwrap_or("").trim();
        let atmos = profile.contains("Atmos");
        if profile.contains("DTS:X") {
            return Some(Self::DtsX);
        }
        if profile.starts_with("DTS-HD MA") {
            return Some(Self::DtsHdMa);
        }
        if profile.starts_with("DTS-HD HRA") {
            return Some(Self::DtsHdHra);
        }
        let codec = codec?;
        Some(match codec.as_str() {
            "truehd" if atmos => Self::TrueHdAtmos,
            "truehd" | "mlp" => Self::TrueHd,
            "eac3" if atmos => Self::DdPlusAtmos,
            "eac3" => Self::DdPlus,
            "ac3" => Self::Dd,
            "dts" => Self::Dts,
            "flac" => Self::Flac,
            "opus" => Self::Opus,
            "aac" => Self::Aac,
            "mp3" => Self::Mp3,
            other if other.starts_with("pcm") || other == "lpcm" => Self::Pcm,
            _ => Self::Other,
        })
    }
}

/// Video codec. Ordered oldest to newest, so `max` picks the most modern.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OverlayVideoCodec {
    Mpeg2,
    Divx,
    Xvid,
    Mpeg4,
    Vc1,
    H264,
    Vp9,
    H265,
    Av1,
    Vvc,
}

impl OverlayVideoCodec {
    /// Newest first: the options a template preview offers.
    pub const ALL: [Self; 10] = [
        Self::Vvc,
        Self::Av1,
        Self::H265,
        Self::Vp9,
        Self::H264,
        Self::Vc1,
        Self::Mpeg4,
        Self::Xvid,
        Self::Divx,
        Self::Mpeg2,
    ];

    pub fn token(self) -> &'static str {
        match self {
            Self::Vvc => "h266",
            Self::Av1 => "av1",
            Self::H265 => "h265",
            Self::Vp9 => "vp9",
            Self::H264 => "h264",
            Self::Vc1 => "vc1",
            Self::Mpeg4 => "mpeg4",
            Self::Xvid => "xvid",
            Self::Divx => "divx",
            Self::Mpeg2 => "mpeg2",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Vvc => "H.266",
            Self::Av1 => "AV1",
            Self::H265 => "H.265",
            Self::Vp9 => "VP9",
            Self::H264 => "H.264",
            Self::Vc1 => "VC-1",
            Self::Mpeg4 => "MPEG-4",
            Self::Xvid => "XVID",
            Self::Divx => "DIVX",
            Self::Mpeg2 => "MPEG-2",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.token() == token)
    }

    /// A probe or release-name codec name, through the release parser's
    /// vocabulary (`hevc`, `x265` and `H.265` are all H.265). ffprobe's
    /// `mpeg2video` style names lose their `video` suffix first.
    fn parse(raw: &str) -> Option<Self> {
        use crate::VideoCodec;
        let raw = raw.trim();
        let parsed = VideoCodec::parse(raw).or_else(|| {
            raw.to_ascii_lowercase()
                .strip_suffix("video")
                .and_then(VideoCodec::parse)
        })?;
        Some(match parsed {
            VideoCodec::H264 => Self::H264,
            VideoCodec::H265 => Self::H265,
            VideoCodec::Av1 => Self::Av1,
            VideoCodec::Vp9 => Self::Vp9,
            VideoCodec::Vc1 => Self::Vc1,
            VideoCodec::Mpeg2 => Self::Mpeg2,
            VideoCodec::Mpeg4 => Self::Mpeg4,
            VideoCodec::Xvid => Self::Xvid,
            VideoCodec::Divx => Self::Divx,
            VideoCodec::Vvc => Self::Vvc,
        })
    }

    fn resolve(facts: &OverlayMediaFacts) -> Option<Self> {
        facts
            .video_codec
            .as_deref()
            .and_then(Self::parse)
            .or_else(|| facts.video_codec_parsed.as_deref().and_then(Self::parse))
    }
}

/// Release source. Ordered worst to best, so `max` picks the best copy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OverlaySource {
    Workprint,
    Cam,
    Telesync,
    Telecine,
    DvdScr,
    Dvd,
    Hdtv,
    WebRip,
    WebDl,
    BluRay,
    BrDisk,
    Remux,
}

impl OverlaySource {
    /// Best first: the options a template preview offers.
    pub const ALL: [Self; 12] = [
        Self::Remux,
        Self::BrDisk,
        Self::BluRay,
        Self::WebDl,
        Self::WebRip,
        Self::Hdtv,
        Self::Dvd,
        Self::DvdScr,
        Self::Telecine,
        Self::Telesync,
        Self::Cam,
        Self::Workprint,
    ];

    pub fn token(self) -> &'static str {
        match self {
            Self::Remux => "remux",
            Self::BrDisk => "brdisk",
            Self::BluRay => "bluray",
            Self::WebDl => "webdl",
            Self::WebRip => "webrip",
            Self::Hdtv => "hdtv",
            Self::Dvd => "dvd",
            Self::DvdScr => "dvdscr",
            Self::Telecine => "telecine",
            Self::Telesync => "telesync",
            Self::Cam => "cam",
            Self::Workprint => "workprint",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Remux => "REMUX",
            Self::BrDisk => "BR-DISK",
            Self::BluRay => "BLURAY",
            Self::WebDl => "WEB-DL",
            Self::WebRip => "WEBRIP",
            Self::Hdtv => "HDTV",
            Self::Dvd => "DVD",
            Self::DvdScr => "DVDSCR",
            Self::Telecine => "TELECINE",
            Self::Telesync => "TELESYNC",
            Self::Cam => "CAM",
            Self::Workprint => "WORKPRINT",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.token() == token)
    }

    /// A stored `source_type`: `Remux`, or a release parser source name.
    fn parse(raw: &str) -> Option<Self> {
        use crate::ReleaseSource;
        let raw = raw.trim();
        if raw.eq_ignore_ascii_case("remux") {
            return Some(Self::Remux);
        }
        Some(match ReleaseSource::parse(raw)? {
            ReleaseSource::WebDl => Self::WebDl,
            ReleaseSource::WebRip => Self::WebRip,
            ReleaseSource::BluRay => Self::BluRay,
            ReleaseSource::BrDisk => Self::BrDisk,
            ReleaseSource::Dvd => Self::Dvd,
            ReleaseSource::Hdtv => Self::Hdtv,
            ReleaseSource::Cam => Self::Cam,
            ReleaseSource::Telesync => Self::Telesync,
            ReleaseSource::Telecine => Self::Telecine,
            ReleaseSource::DvdScr => Self::DvdScr,
            ReleaseSource::Workprint => Self::Workprint,
        })
    }

    fn resolve(facts: &OverlayMediaFacts) -> Option<Self> {
        facts.source_type.as_deref().and_then(Self::parse)
    }
}

/// A series' airing status. Metadata arrives TVDB-style (`Continuing`,
/// `Ended`, `Upcoming`); TMDB's statuses are folded onto the same four so a
/// template keeps working whichever source the metadata gateway uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlaySeriesStatus {
    Continuing,
    Upcoming,
    Ended,
    Canceled,
}

impl OverlaySeriesStatus {
    pub const ALL: [Self; 4] = [
        Self::Continuing,
        Self::Upcoming,
        Self::Ended,
        Self::Canceled,
    ];

    pub fn token(self) -> &'static str {
        match self {
            Self::Continuing => "continuing",
            Self::Upcoming => "upcoming",
            Self::Ended => "ended",
            Self::Canceled => "canceled",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Continuing => "CONTINUING",
            Self::Upcoming => "UPCOMING",
            Self::Ended => "ENDED",
            Self::Canceled => "CANCELED",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.token() == token)
    }

    /// The status for a title's stored `content_status`. Only series and
    /// anime have one: movies use some of the same words (`Planned`,
    /// `Canceled`) for their release state, which is not this field.
    pub fn resolve(facet: Option<&MediaFacet>, content_status: Option<&str>) -> Option<Self> {
        match facet {
            Some(MediaFacet::Series | MediaFacet::Anime) => {}
            Some(MediaFacet::Movie) | None => return None,
        }
        match content_status?.trim().to_ascii_lowercase().as_str() {
            "continuing" | "returning" | "returning series" | "airing" => Some(Self::Continuing),
            "upcoming" | "planned" | "pilot" | "in production" | "in development" => {
                Some(Self::Upcoming)
            }
            "ended" | "finished" => Some(Self::Ended),
            "canceled" | "cancelled" => Some(Self::Canceled),
            _ => None,
        }
    }
}

/// A rating source a badge can show, as metadata stores it on the title.
/// The order is the display order the web UI uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OverlayRatingSource {
    Imdb,
    RottenTomatoes,
    Popcornmeter,
    Metacritic,
    MetacriticUser,
    Letterboxd,
    Tmdb,
    Trakt,
    Mdblist,
}

/// How a rating source's score is written, matching the web UI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RatingFormat {
    /// The source's own value, such as IMDb's `7.8`.
    Value,
    /// A percentage, such as Rotten Tomatoes' `74%`.
    Percent,
    /// A score out of 100, such as Metacritic's `81`.
    Hundred,
}

impl OverlayRatingSource {
    pub const ALL: [Self; 9] = [
        Self::Imdb,
        Self::RottenTomatoes,
        Self::Popcornmeter,
        Self::Metacritic,
        Self::MetacriticUser,
        Self::Letterboxd,
        Self::Tmdb,
        Self::Trakt,
        Self::Mdblist,
    ];

    pub fn token(self) -> &'static str {
        match self {
            Self::Imdb => "imdb",
            Self::RottenTomatoes => "rottentomatoes",
            Self::Popcornmeter => "popcornmeter",
            Self::Metacritic => "metacritic",
            Self::MetacriticUser => "metacritic_user",
            Self::Letterboxd => "letterboxd",
            Self::Tmdb => "tmdb",
            Self::Trakt => "trakt",
            Self::Mdblist => "mdblist",
        }
    }

    pub fn from_token(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|source| source.token() == token)
    }

    /// The template field holding this source's displayed score.
    pub fn field(self) -> &'static str {
        match self {
            Self::Imdb => "rating_imdb",
            Self::RottenTomatoes => "rating_rottentomatoes",
            Self::Popcornmeter => "rating_popcornmeter",
            Self::Metacritic => "rating_metacritic",
            Self::MetacriticUser => "rating_metacritic_user",
            Self::Letterboxd => "rating_letterboxd",
            Self::Tmdb => "rating_tmdb",
            Self::Trakt => "rating_trakt",
            Self::Mdblist => "rating_mdblist",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Imdb => "IMDb",
            Self::RottenTomatoes => "Rotten Tomatoes",
            Self::Popcornmeter => "Popcornmeter",
            Self::Metacritic => "Metacritic",
            Self::MetacriticUser => "Metacritic User",
            Self::Letterboxd => "Letterboxd",
            Self::Tmdb => "TMDB",
            Self::Trakt => "Trakt",
            Self::Mdblist => "MDBList",
        }
    }

    /// The bundled logo drawn for this source. Metacritic's user score
    /// shares the Metacritic logo, as it does in the web UI.
    pub fn logo(self) -> &'static str {
        match self {
            Self::MetacriticUser => "metacritic",
            other => other.token(),
        }
    }

    /// Stored source names for this rating, most preferred first, after
    /// the normalisation `normalized_rating_source` applies.
    fn aliases(self) -> &'static [&'static str] {
        match self {
            Self::Imdb => &["imdb"],
            Self::RottenTomatoes => &["rottentomatoes", "tomatoes"],
            Self::Popcornmeter => &["popcornmeter", "popcorn", "audience"],
            Self::Metacritic => &["metacritic"],
            Self::MetacriticUser => &["metacriticuser", "mcuser"],
            Self::Letterboxd => &["letterboxd"],
            Self::Tmdb => &["tmdb"],
            Self::Trakt => &["trakt"],
            Self::Mdblist => &["mdblist"],
        }
    }

    fn format(self) -> RatingFormat {
        match self {
            Self::RottenTomatoes | Self::Popcornmeter => RatingFormat::Percent,
            Self::Metacritic | Self::MetacriticUser => RatingFormat::Hundred,
            _ => RatingFormat::Value,
        }
    }

    /// The displayed score for this source from a title's stored ratings,
    /// or `None` when the title has none from it.
    fn display(self, ratings: &[TitleExternalRating]) -> Option<String> {
        let rating = self.aliases().iter().find_map(|alias| {
            ratings
                .iter()
                .find(|rating| normalized_rating_source(&rating.source) == *alias)
        })?;
        let text = match self.format() {
            RatingFormat::Percent => format!("{}%", score_out_of_hundred(rating).round()),
            RatingFormat::Hundred => compact_rating(score_out_of_hundred(rating)),
            RatingFormat::Value => compact_rating(rating.value.unwrap_or(rating.normalized)),
        };
        Some(text)
    }
}

/// Lowercase with spaces, `_`, `.` and `-` removed: `Rotten Tomatoes` and
/// `rotten_tomatoes` are both `rottentomatoes`.
fn normalized_rating_source(source: &str) -> String {
    source
        .trim()
        .chars()
        .filter(|ch| !ch.is_whitespace() && !matches!(ch, '_' | '.' | '-'))
        .flat_map(char::to_lowercase)
        .collect()
}

fn score_out_of_hundred(rating: &TitleExternalRating) -> f64 {
    match rating.score.or(rating.value) {
        Some(score) if score <= 1.0 => score * 100.0,
        Some(score) if score <= 10.0 => score * 10.0,
        Some(score) => score,
        None => rating.normalized * 10.0,
    }
}

/// One decimal place at most, without a trailing `.0`: `7.8`, `8`, `74`.
fn compact_rating(value: f64) -> String {
    // Half away from zero, as the web UI's `toFixed` does for these values.
    let rounded = format!("{:.1}", (value * 10.0).round() / 10.0);
    rounded
        .strip_suffix(".0")
        .map(str::to_string)
        .unwrap_or(rounded)
}

/// The resolved badge fields for one title.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OverlayFields {
    pub resolution: Option<OverlayResolution>,
    pub hdr: Option<OverlayHdr>,
    pub audio: Option<OverlayAudio>,
    pub audio_channels: Option<String>,
    /// Every distinct edition present, in file order.
    pub editions: Vec<String>,
    pub series_status: Option<OverlaySeriesStatus>,
    pub video_codec: Option<OverlayVideoCodec>,
    pub source: Option<OverlaySource>,
    /// Displayed score per rating source the title has.
    pub ratings: BTreeMap<OverlayRatingSource, String>,
    /// The countdown to the date a lifecycle rule will delete the title.
    pub countdown: Option<OverlayCountdown>,
    /// The title's genres, primary first. Empty on episode images.
    pub genres: Vec<OverlayGenre>,
    /// Facts about the title, not its files. Empty on episode images.
    pub title: OverlayTitleFacts,
    /// The deepest video bit depth present.
    pub bit_depth: Option<u32>,
    /// The frame rate of the file with the best resolution.
    pub frame_rate: Option<OverlayFrameRate>,
    /// The picture shape of the file with the best resolution.
    pub aspect_ratio: Option<OverlayAspectRatio>,
}

/// One of a title's genres: the slug conditions match and the name labels
/// show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayGenre {
    /// `science-fiction` for `canonical:genre:science-fiction`.
    pub token: String,
    pub name: String,
}

/// The key prefix of a canonical genre tag.
const GENRE_KEY_PREFIX: &str = "canonical:genre:";

impl OverlayGenre {
    /// The genre a canonical genre tag (`canonical:genre:<slug>`) names, or
    /// `None` for any other key or a slug a condition could not name.
    pub fn from_tag(key: &str, name: &str) -> Option<Self> {
        let token = key
            .get(..GENRE_KEY_PREFIX.len())
            .filter(|prefix| prefix.eq_ignore_ascii_case(GENRE_KEY_PREFIX))
            .and_then(|_| key.get(GENRE_KEY_PREFIX.len()..))?
            .trim()
            .to_ascii_lowercase();
        if !is_genre_token(&token) {
            return None;
        }
        let name = name.trim();
        Some(Self {
            name: if name.is_empty() {
                token.clone()
            } else {
                name.to_string()
            },
            token,
        })
    }
}

/// `genre` holds every genre's token, comma separated; a condition matches
/// when any of them equals a listed value.
pub const GENRE_TOKEN_SEPARATOR: &str = ",";
/// `genres_label` joins the names of the first [`MAX_GENRES_LABEL`] genres.
pub const GENRES_LABEL_SEPARATOR: &str = " / ";
/// Most genres `genres_label` names, so a long list cannot overrun a badge.
pub const MAX_GENRES_LABEL: usize = 3;

/// The fields of the contract's first release. Any other field enters a
/// poster's input hash only with a value, and only when the template may
/// show it ([`OverlayFields::for_template`]), so adding a field redraws no
/// poster that does not show it.
pub const FIRST_RELEASE_FIELDS: &[&str] = &[
    "audio_channels",
    "audio_codec",
    "audio_label",
    "edition",
    "edition_label",
    "hdr",
    "hdr_label",
    "lifecycle_date",
    "lifecycle_days_left",
    "lifecycle_days_text",
    "rating_imdb",
    "rating_letterboxd",
    "rating_mdblist",
    "rating_metacritic",
    "rating_metacritic_user",
    "rating_popcornmeter",
    "rating_rottentomatoes",
    "rating_tmdb",
    "rating_trakt",
    "resolution",
    "resolution_label",
    "series_status",
    "series_status_label",
    "source",
    "source_label",
    "video_codec",
    "video_codec_label",
];

/// Most bits per sample a bit depth reads as; a larger stored value is not
/// a real depth.
const MAX_BIT_DEPTH: i64 = 16;

/// Whether `value` is a genre slug: lowercase ASCII letters and digits in
/// words joined by single hyphens.
fn is_genre_token(value: &str) -> bool {
    !value.is_empty()
        && value.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// The genre slug for a genre name, as a preview sample or a condition
/// typed by name uses it: `Science Fiction` becomes `science-fiction`.
pub fn genre_token(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    let mut pending_separator = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_separator && !out.is_empty() {
                out.push('-');
            }
            pending_separator = false;
            out.push(ch.to_ascii_lowercase());
        } else if ch == '\'' || ch == '\u{2019}' {
            continue;
        } else {
            pending_separator = true;
        }
    }
    out
}

/// Most days a countdown counts. A date further out shows this many, so a
/// stray far-future date cannot make a badge unreadably long.
pub const MAX_COUNTDOWN_DAYS: u32 = 9_999;

/// Whole local calendar days until the earliest date a lifecycle rule will
/// delete a title, and that date in the host's local time zone, which is
/// where lifecycle badges count days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlayCountdown {
    pub date: NaiveDate,
    /// 0 on the day itself, and for a date already past.
    pub days_left: u32,
}

impl OverlayCountdown {
    /// The countdown to `due_at` as of `now`, counted in local time.
    pub fn until(due_at: DateTime<Utc>, now: DateTime<Utc>) -> Self {
        Self::until_in(&Local, due_at, now)
    }

    /// [`Self::until`] in `tz`.
    pub fn until_in<Tz: TimeZone>(tz: &Tz, due_at: DateTime<Utc>, now: DateTime<Utc>) -> Self {
        Self {
            date: due_at.with_timezone(tz).date_naive(),
            days_left: lifecycle_badge_days_left_in(tz, due_at, now).min(MAX_COUNTDOWN_DAYS),
        }
    }

    /// `Leaving today`, `Leaving tomorrow` or `Leaving in 3 days`.
    pub fn text(self) -> String {
        match self.days_left {
            0 => "Leaving today".to_string(),
            1 => "Leaving tomorrow".to_string(),
            days => format!("Leaving in {days} days"),
        }
    }
}

impl OverlayFields {
    /// Best available value per field across the title's files, whatever
    /// their role or quality profile. For a series this is the best quality
    /// present in any episode.
    ///
    /// Editions come from every file, so a folder holding a theatrical cut
    /// and a director's cut lists both.
    pub fn aggregate(files: &[OverlayMediaFacts]) -> Self {
        let quality = files.iter().collect::<Vec<_>>();
        let resolution = quality
            .iter()
            .copied()
            .filter_map(OverlayResolution::resolve)
            .max();
        let hdr = quality
            .iter()
            .copied()
            .filter_map(OverlayHdr::resolve)
            .max();
        let video_codec = quality
            .iter()
            .copied()
            .filter_map(OverlayVideoCodec::resolve)
            .max();
        let source = quality
            .iter()
            .copied()
            .filter_map(OverlaySource::resolve)
            .max();
        let best_audio = quality
            .iter()
            .copied()
            .filter_map(|facts| OverlayAudio::resolve(facts).map(|audio| (audio, facts)))
            .max_by(|(left, left_facts), (right, right_facts)| {
                left.rank()
                    .cmp(&right.rank())
                    .then(left_facts.audio_channels.cmp(&right_facts.audio_channels))
            });
        let audio = best_audio.map(|(audio, _)| audio);
        let audio_channels = best_audio
            .and_then(|(_, facts)| facts.audio_channels)
            .and_then(channel_layout);
        // In file order; one entry per distinct edition.
        let mut editions: Vec<String> = Vec::new();
        for facts in files {
            if let Some(name) = facts.edition_name()
                && !edition_token(&name).is_empty()
                && !editions
                    .iter()
                    .any(|known| edition_token(known) == edition_token(&name))
            {
                editions.push(name);
            }
        }
        let bit_depth = files
            .iter()
            .filter_map(|facts| facts.video_bit_depth)
            .filter(|depth| (1..=MAX_BIT_DEPTH).contains(depth))
            .max()
            .and_then(|depth| u32::try_from(depth).ok());
        // The first file of the best resolution; a title without one has no
        // frame rate or shape.
        let mut best: Option<(OverlayResolution, &OverlayMediaFacts)> = None;
        for facts in files {
            if let Some(resolution) = OverlayResolution::resolve(facts)
                && best.is_none_or(|(known, _)| resolution > known)
            {
                best = Some((resolution, facts));
            }
        }
        let best = best.map(|(_, facts)| facts);
        let frame_rate = best
            .and_then(|facts| facts.video_frame_rate.as_deref())
            .and_then(OverlayFrameRate::from_stored);
        let aspect_ratio = best.and_then(|facts| {
            OverlayAspectRatio::from_dimensions(facts.video_width?, facts.video_height?)
        });
        Self {
            resolution,
            hdr,
            audio,
            audio_channels,
            editions,
            series_status: None,
            video_codec,
            source,
            ratings: BTreeMap::new(),
            countdown: None,
            genres: Vec::new(),
            title: OverlayTitleFacts::default(),
            bit_depth,
            frame_rate,
            aspect_ratio,
        }
    }

    /// Add the title's genres, primary first.
    pub fn with_genres(mut self, genres: &[OverlayGenre]) -> Self {
        self.genres = genres.to_vec();
        self
    }

    /// Add the facts about the title that do not come from its files.
    pub fn with_title_facts(mut self, facts: &OverlayTitleFacts) -> Self {
        self.title = facts.clone();
        self
    }

    /// These fields as `template_svg` can show them: without each group of
    /// later fields it names none of, so a change to one leaves its posters
    /// alone.
    pub fn for_template(mut self, template_svg: &str) -> Self {
        for group in LaterGroup::ALL {
            if group.named_in(template_svg) {
                continue;
            }
            match group {
                LaterGroup::Genre => self.genres.clear(),
                LaterGroup::ContentRating => self.title.content_ratings.clear(),
                LaterGroup::Network => self.title.network = None,
                LaterGroup::Studio => self.title.studio = None,
                LaterGroup::OriginalLanguage => self.title.original_language = None,
                LaterGroup::Country => self.title.country = None,
                LaterGroup::UserTag => self.title.user_tags.clear(),
                LaterGroup::List => self.title.lists.clear(),
                LaterGroup::BitDepth => self.bit_depth = None,
                LaterGroup::FrameRate => self.frame_rate = None,
                LaterGroup::AspectRatio => self.aspect_ratio = None,
                LaterGroup::StreamingOriginal => self.title.streaming_original = None,
            }
        }
        self
    }

    /// Add the lifecycle deletion countdown, when the title has one.
    pub fn with_countdown(mut self, countdown: Option<OverlayCountdown>) -> Self {
        self.countdown = countdown;
        self
    }

    /// The same fields without the countdown: the part of a copy's key that
    /// a new day leaves alone. [`push_change_key`] adds the countdown.
    pub fn without_countdown(&self) -> Self {
        Self {
            countdown: None,
            ..self.clone()
        }
    }

    /// Add the title-level fields that do not come from its files.
    pub fn with_title(mut self, facet: Option<&MediaFacet>, content_status: Option<&str>) -> Self {
        self.series_status = OverlaySeriesStatus::resolve(facet, content_status);
        self
    }

    /// Add the title's ratings, formatted as the web UI shows them.
    pub fn with_ratings(mut self, ratings: &[TitleExternalRating]) -> Self {
        self.ratings = OverlayRatingSource::ALL
            .into_iter()
            .filter_map(|source| source.display(ratings).map(|text| (source, text)))
            .collect();
        self
    }

    /// Placeholder values in a stable order. Absent fields map to the empty
    /// string so a template can test for presence.
    pub fn template_values(&self) -> BTreeMap<&'static str, String> {
        let mut values = BTreeMap::new();
        let token = |value: Option<&'static str>| value.unwrap_or("").to_string();
        values.insert("resolution", token(self.resolution.map(|v| v.token())));
        values.insert(
            "resolution_label",
            token(self.resolution.map(|v| v.label())),
        );
        values.insert("hdr", token(self.hdr.map(|v| v.token())));
        values.insert("hdr_label", token(self.hdr.map(|v| v.label())));
        values.insert("audio_codec", token(self.audio.map(|v| v.token())));
        values.insert("audio_label", token(self.audio.map(|v| v.label())));
        values.insert(
            "audio_channels",
            self.audio_channels.clone().unwrap_or_default(),
        );
        values.insert(
            "edition",
            self.editions
                .iter()
                .map(|edition| edition_token(edition))
                .collect::<Vec<_>>()
                .join(EDITION_TOKEN_SEPARATOR),
        );
        values.insert(
            "edition_label",
            self.editions
                .iter()
                .map(|edition| edition.to_uppercase())
                .collect::<Vec<_>>()
                .join(EDITION_LABEL_SEPARATOR),
        );
        values.insert(
            "genre",
            self.genres
                .iter()
                .map(|genre| genre.token.as_str())
                .collect::<Vec<_>>()
                .join(GENRE_TOKEN_SEPARATOR),
        );
        values.insert(
            "genre_label",
            self.genres
                .first()
                .map(|genre| genre.name.clone())
                .unwrap_or_default(),
        );
        values.insert(
            "genres_label",
            self.genres
                .iter()
                .take(MAX_GENRES_LABEL)
                .map(|genre| genre.name.as_str())
                .collect::<Vec<_>>()
                .join(GENRES_LABEL_SEPARATOR),
        );
        values.insert(
            "series_status",
            token(self.series_status.map(|v| v.token())),
        );
        values.insert(
            "series_status_label",
            token(self.series_status.map(|v| v.label())),
        );
        values.insert("source", token(self.source.map(|v| v.token())));
        values.insert("source_label", token(self.source.map(|v| v.label())));
        values.insert("video_codec", token(self.video_codec.map(|v| v.token())));
        values.insert(
            "video_codec_label",
            token(self.video_codec.map(|v| v.label())),
        );
        for source in OverlayRatingSource::ALL {
            values.insert(
                source.field(),
                self.ratings.get(&source).cloned().unwrap_or_default(),
            );
        }
        let title = &self.title;
        for country in OverlayRatingCountry::ALL {
            values.insert(
                country.field(),
                title
                    .content_ratings
                    .get(&country)
                    .cloned()
                    .unwrap_or_default(),
            );
        }
        let token_of = |name: &Option<super::OverlayName>| {
            name.as_ref()
                .map(|name| name.token.clone())
                .unwrap_or_default()
        };
        let name_of = |name: &Option<super::OverlayName>| {
            name.as_ref()
                .map(|name| name.name.clone())
                .unwrap_or_default()
        };
        values.insert("network", token_of(&title.network));
        values.insert("network_label", name_of(&title.network));
        values.insert("studio", token_of(&title.studio));
        values.insert("studio_label", name_of(&title.studio));
        values.insert(
            "streaming_original",
            token(title.streaming_original.map(|v| v.token())),
        );
        values.insert(
            "streaming_original_label",
            token(title.streaming_original.map(|v| v.label())),
        );
        values.insert(
            "original_language",
            title.original_language.clone().unwrap_or_default(),
        );
        values.insert("country", title.country.clone().unwrap_or_default());
        values.insert("user_tag", title.user_tags.join(LIST_TOKEN_SEPARATOR));
        values.insert("list", title.lists.join(LIST_TOKEN_SEPARATOR));
        values.insert(
            "bit_depth",
            self.bit_depth
                .map(|depth| depth.to_string())
                .unwrap_or_default(),
        );
        values.insert("frame_rate", token(self.frame_rate.map(|v| v.token())));
        values.insert("aspect_ratio", token(self.aspect_ratio.map(|v| v.token())));
        values.insert(
            "aspect_ratio_label",
            token(self.aspect_ratio.map(|v| v.label())),
        );
        let countdown = self.countdown;
        values.insert(
            "lifecycle_days_left",
            countdown.map_or_else(String::new, |c| c.days_left.to_string()),
        );
        values.insert(
            "lifecycle_days_text",
            countdown.map_or_else(String::new, OverlayCountdown::text),
        );
        values.insert(
            "lifecycle_date",
            countdown.map_or_else(String::new, |c| c.date.format("%Y-%m-%d").to_string()),
        );
        values
    }

    /// Canonical `key=value` lines, the field component of `input_hash`.
    /// A field added after the first release is left out while empty, so
    /// the lines of a poster that does not show it are as they were.
    pub fn canonical(&self) -> String {
        let mut out = String::new();
        for (key, value) in self.template_values() {
            if value.is_empty() && !FIRST_RELEASE_FIELDS.contains(&key) {
                continue;
            }
            out.push_str(key);
            out.push('=');
            out.push_str(&value);
            out.push('\n');
        }
        out
    }

    pub fn is_empty(&self) -> bool {
        self.resolution.is_none()
            && self.hdr.is_none()
            && self.audio.is_none()
            && self.editions.is_empty()
            && self.series_status.is_none()
            && self.video_codec.is_none()
            && self.source.is_none()
            && self.ratings.is_empty()
            && self.countdown.is_none()
            && self.genres.is_empty()
            && self.title == OverlayTitleFacts::default()
            && self.bit_depth.is_none()
            && self.frame_rate.is_none()
            && self.aspect_ratio.is_none()
    }
}

/// Channel layouts `audio_channels` takes for common channel counts.
pub const CHANNEL_LAYOUTS: [&str; 6] = ["7.1", "6.1", "5.1", "2.1", "2.0", "1.0"];

/// Values a template condition may compare a field against, or `None` when
/// the field takes free-form values. A condition naming any other value can
/// never hold, so validation rejects it instead of saving a dead badge.
pub fn condition_values(field: &str) -> Option<Vec<&'static str>> {
    Some(match field {
        "resolution" => OverlayResolution::ALL
            .iter()
            .map(|value| value.token())
            .collect(),
        "resolution_label" => OverlayResolution::ALL
            .iter()
            .map(|value| value.label())
            .collect(),
        "hdr" => OverlayHdr::ALL.iter().map(|value| value.token()).collect(),
        "hdr_label" => OverlayHdr::ALL.iter().map(|value| value.label()).collect(),
        "audio_codec" => OverlayAudio::ALL
            .iter()
            .map(|value| value.token())
            .collect(),
        "audio_label" => OverlayAudio::ALL
            .iter()
            .map(|value| value.label())
            .collect(),
        "series_status" => OverlaySeriesStatus::ALL
            .iter()
            .map(|value| value.token())
            .collect(),
        "source" => OverlaySource::ALL
            .iter()
            .map(|value| value.token())
            .collect(),
        "source_label" => OverlaySource::ALL
            .iter()
            .map(|value| value.label())
            .collect(),
        "video_codec" => OverlayVideoCodec::ALL
            .iter()
            .map(|value| value.token())
            .collect(),
        "video_codec_label" => OverlayVideoCodec::ALL
            .iter()
            .map(|value| value.label())
            .collect(),
        "series_status_label" => OverlaySeriesStatus::ALL
            .iter()
            .map(|value| value.label())
            .collect(),
        "frame_rate" => OverlayFrameRate::ALL
            .iter()
            .map(|value| value.token())
            .collect(),
        "aspect_ratio" => OverlayAspectRatio::ALL
            .iter()
            .map(|value| value.token())
            .collect(),
        "aspect_ratio_label" => OverlayAspectRatio::ALL
            .iter()
            .map(|value| value.label())
            .collect(),
        "streaming_original" => OverlayStreamingOriginal::ALL
            .iter()
            .map(|value| value.token())
            .collect(),
        "streaming_original_label" => OverlayStreamingOriginal::ALL
            .iter()
            .map(|value| value.label())
            .collect(),
        _ => return None,
    })
}

/// Whether `value` is something `field` can ever resolve to. Closed fields
/// use `condition_values`; `audio_channels` also allows `Nch` for layouts
/// beyond 7.1, and `edition` is a lowercase slug as `edition_token` makes.
pub fn is_possible_condition_value(field: &str, value: &str) -> bool {
    if let Some(values) = condition_values(field) {
        return values.contains(&value);
    }
    match field {
        "audio_channels" => {
            CHANNEL_LAYOUTS.contains(&value)
                || value.strip_suffix("ch").is_some_and(|count| {
                    !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit())
                })
        }
        "edition" => !value.is_empty() && edition_token(value) == value,
        "genre" | "network" | "studio" | "user_tag" | "list" => is_genre_token(value),
        "original_language" | "country" => overlay_code(value).as_deref() == Some(value),
        "bit_depth" => value
            .parse::<i64>()
            .is_ok_and(|depth| (1..=MAX_BIT_DEPTH).contains(&depth) && depth.to_string() == value),
        "lifecycle_days_left" => value
            .parse::<u32>()
            .is_ok_and(|days| days <= MAX_COUNTDOWN_DAYS && days.to_string() == value),
        "lifecycle_date" => NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok(),
        _ => true,
    }
}

/// Longest edition a template preview accepts as a sample value.
pub const MAX_SAMPLE_EDITION_CHARS: usize = 80;
/// Longest genre list a template preview accepts as a sample value.
pub const MAX_SAMPLE_GENRE_CHARS: usize = 80;

/// Sample values for previewing a template, as tokens. Empty or absent
/// fields are left unset, exactly as for a title without that data.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OverlaySampleValues {
    pub resolution: Option<String>,
    pub hdr: Option<String>,
    pub audio: Option<String>,
    pub audio_channels: Option<String>,
    pub edition: Option<String>,
    pub series_status: Option<String>,
    pub video_codec: Option<String>,
    pub source: Option<String>,
    /// Genre names, comma separated, primary first.
    pub genre: Option<String>,
    /// Days until a lifecycle rule deletes the title; the date is that many
    /// days from today.
    pub lifecycle_days_left: Option<u32>,
}

impl OverlayFields {
    /// Fields for a preview. Unknown tokens are rejected rather than ignored
    /// so the preview never silently differs from what a title would show.
    ///
    /// A refused sample is `PREVIEW_SAMPLE_INVALID`, naming the sample field
    /// and, for an unknown token or an out-of-range number, the value.
    pub fn from_sample(sample: &OverlaySampleValues) -> AppResult<Self> {
        fn present(value: &Option<String>) -> Option<&str> {
            value
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
        }
        fn refused(message: String, field: &str, value: Option<&str>) -> AppError {
            let mut facts = vec![RefusalFact::new(reasons::facts::FIELD, field)];
            if let Some(value) = value {
                facts.push(RefusalFact::new(reasons::facts::VALUE, value));
            }
            AppError::validation_refused_with_facts(
                reasons::PREVIEW_SAMPLE_INVALID,
                format!("preview sample: {message}"),
                facts,
            )
        }
        fn parse<T>(
            value: &Option<String>,
            field: &str,
            from_token: fn(&str) -> Option<T>,
        ) -> AppResult<Option<T>> {
            present(value)
                .map(|token| {
                    from_token(token).ok_or_else(|| {
                        refused(format!("unknown {field} \"{token}\""), field, Some(token))
                    })
                })
                .transpose()
        }
        let audio_channels = present(&sample.audio_channels)
            .map(|layout| {
                CHANNEL_LAYOUTS
                    .contains(&layout)
                    .then(|| layout.to_string())
                    .ok_or_else(|| {
                        refused(
                            format!("unknown audio_channels \"{layout}\""),
                            "audio_channels",
                            Some(layout),
                        )
                    })
            })
            .transpose()?;
        let edition = present(&sample.edition)
            .map(|edition| {
                if edition.chars().count() > MAX_SAMPLE_EDITION_CHARS {
                    Err(refused(
                        format!("edition must be at most {MAX_SAMPLE_EDITION_CHARS} characters"),
                        "edition",
                        None,
                    ))
                } else {
                    Ok(edition.to_string())
                }
            })
            .transpose()?;
        let genres = present(&sample.genre)
            .map(|genre| {
                if genre.chars().count() > MAX_SAMPLE_GENRE_CHARS {
                    return Err(refused(
                        format!("genre must be at most {MAX_SAMPLE_GENRE_CHARS} characters"),
                        "genre",
                        None,
                    ));
                }
                let mut genres: Vec<OverlayGenre> = Vec::new();
                for name in genre.split(',').map(str::trim) {
                    let token = genre_token(name);
                    if !token.is_empty() && !genres.iter().any(|known| known.token == token) {
                        genres.push(OverlayGenre {
                            token,
                            name: name.to_string(),
                        });
                    }
                }
                Ok(genres)
            })
            .transpose()?
            .unwrap_or_default();
        Ok(Self {
            genres,
            resolution: parse(
                &sample.resolution,
                "resolution",
                OverlayResolution::from_token,
            )?,
            hdr: parse(&sample.hdr, "hdr", OverlayHdr::from_token)?,
            audio: parse(&sample.audio, "audio_codec", OverlayAudio::from_token)?,
            audio_channels,
            editions: edition
                .map(|edition| {
                    edition
                        .split(',')
                        .map(str::trim)
                        .filter(|name| !edition_token(name).is_empty())
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default(),
            series_status: parse(
                &sample.series_status,
                "series_status",
                OverlaySeriesStatus::from_token,
            )?,
            video_codec: parse(
                &sample.video_codec,
                "video_codec",
                OverlayVideoCodec::from_token,
            )?,
            source: parse(&sample.source, "source", OverlaySource::from_token)?,
            title: OverlayTitleFacts::default(),
            bit_depth: None,
            frame_rate: None,
            aspect_ratio: None,
            ratings: BTreeMap::new(),
            countdown: sample
                .lifecycle_days_left
                .map(|days| {
                    if days > MAX_COUNTDOWN_DAYS {
                        return Err(refused(
                            format!("lifecycle_days_left must be at most {MAX_COUNTDOWN_DAYS}"),
                            "lifecycle_days_left",
                            Some(&days.to_string()),
                        ));
                    }
                    let today = Local::now().date_naive();
                    Ok(OverlayCountdown {
                        date: today
                            .checked_add_days(Days::new(u64::from(days)))
                            .unwrap_or(today),
                        days_left: days,
                    })
                })
                .transpose()?,
        })
    }
}

fn channel_layout(channels: i64) -> Option<String> {
    match channels {
        1 => Some("1.0".into()),
        2 => Some("2.0".into()),
        3 => Some("2.1".into()),
        6 => Some("5.1".into()),
        7 => Some("6.1".into()),
        8 => Some("7.1".into()),
        n if n > 8 => Some(format!("{n}ch")),
        _ => None,
    }
}

/// `edition` holds every edition's token, comma separated; a condition
/// matches when any of them equals a listed value.
pub const EDITION_TOKEN_SEPARATOR: &str = ",";
/// `edition_label` joins the display names.
pub const EDITION_LABEL_SEPARATOR: &str = " / ";
/// `user_tag` and `list` hold every slug, comma separated; a condition
/// matches when any of them equals a listed value.
pub const LIST_TOKEN_SEPARATOR: &str = ",";

/// The values a condition compares against for one field: each edition
/// or genre separately for the multi-valued edition and genre fields, the
/// whole value otherwise.
pub fn condition_value_set<'v>(field: &str, value: &'v str) -> Vec<&'v str> {
    if value.is_empty() {
        return Vec::new();
    }
    match field {
        "edition" => value.split(EDITION_TOKEN_SEPARATOR).collect(),
        "edition_label" => value.split(EDITION_LABEL_SEPARATOR).collect(),
        "genre" => value.split(GENRE_TOKEN_SEPARATOR).collect(),
        "genres_label" => value.split(GENRES_LABEL_SEPARATOR).collect(),
        "user_tag" | "list" => value.split(LIST_TOKEN_SEPARATOR).collect(),
        _ => vec![value],
    }
}

/// The name in a `{edition-Name}` tag (Plex and Radarr naming) in the file
/// name of `path`.
pub fn edition_from_file_name(path: &str) -> Option<String> {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let lower = name.to_ascii_lowercase();
    let start = lower.find("{edition-")? + "{edition-".len();
    let end = start + lower[start..].find('}')?;
    let edition = name[start..end].trim();
    (!edition.is_empty()).then(|| edition.to_string())
}

/// Lowercase ASCII slug for an edition, for conditional matching:
/// `Director's Cut` becomes `directors_cut`.
pub fn edition_token(edition: &str) -> String {
    let mut out = String::with_capacity(edition.len());
    let mut pending_separator = false;
    for ch in edition.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            if pending_separator && !out.is_empty() {
                out.push('_');
            }
            pending_separator = false;
            out.push(ch.to_ascii_lowercase());
        } else if ch == '\'' || ch == '\u{2019}' {
            continue;
        } else {
            pending_separator = true;
        }
    }
    out
}

/// Every placeholder and condition field a template may reference, in the
/// order `template_values` yields them. Part of the public contract.
pub const TEMPLATE_FIELDS: &[&str] = &[
    "aspect_ratio",
    "aspect_ratio_label",
    "audio_channels",
    "audio_codec",
    "audio_label",
    "bit_depth",
    "content_rating_au",
    "content_rating_br",
    "content_rating_ca",
    "content_rating_de",
    "content_rating_es",
    "content_rating_fr",
    "content_rating_gb",
    "content_rating_it",
    "content_rating_jp",
    "content_rating_kr",
    "content_rating_nl",
    "content_rating_nz",
    "content_rating_us",
    "country",
    "edition",
    "edition_label",
    "frame_rate",
    "genre",
    "genre_label",
    "genres_label",
    "hdr",
    "hdr_label",
    "lifecycle_date",
    "lifecycle_days_left",
    "lifecycle_days_text",
    "list",
    "network",
    "network_label",
    "original_language",
    "rating_imdb",
    "rating_letterboxd",
    "rating_mdblist",
    "rating_metacritic",
    "rating_metacritic_user",
    "rating_popcornmeter",
    "rating_rottentomatoes",
    "rating_tmdb",
    "rating_trakt",
    "resolution",
    "resolution_label",
    "series_status",
    "series_status_label",
    "source",
    "source_label",
    "streaming_original",
    "streaming_original_label",
    "studio",
    "studio_label",
    "user_tag",
    "video_codec",
    "video_codec_label",
];

/// Version of the template contract this build understands.
pub const TEMPLATE_SPEC_VERSION: u32 = 1;

/// Bumped when the renderer's output changes for identical inputs (encoder
/// settings, output sizes, font), so every poster rebuilds once.
pub const RENDERER_REVISION: u32 = 1;

/// Digest of an image an overlay is drawn from: an original poster or an
/// uploaded collection logo.
pub fn source_digest(bytes: &[u8]) -> String {
    blake3_identity_hex_of_bytes(HashDomain::PosterOverlaySource, bytes)
}

/// Digest of a template body.
pub fn template_digest(svg: &str) -> String {
    blake3_identity_hex(HashDomain::PosterOverlayTemplate, svg)
}

/// Digest of a rendered poster the web client is served; its ETag.
pub fn output_digest(bytes: &[u8]) -> String {
    blake3_identity_hex_of_bytes(HashDomain::PosterOverlayOutput, bytes)
}

/// [`output_digest`] of a composite's width, height (little-endian) and
/// RGBA pixels, without copying the pixels into one buffer first.
pub fn output_digest_of_pixels(width: u32, height: u32, rgba: &[u8]) -> String {
    blake3_identity_hex_of_parts(
        HashDomain::PosterOverlayOutput,
        &[&width.to_le_bytes(), &height.to_le_bytes(), rgba],
    )
}

/// Digest of a poster copy pushed to a media server, kept to tell whether
/// the server still shows what was sent.
pub fn pushed_bytes_digest(bytes: &[u8]) -> String {
    blake3_identity_hex_of_bytes(HashDomain::PosterOverlayPushedBytes, bytes)
}

/// `template_version` for a template body: the contract version, renderer
/// revision and a content hash, so editing a template rebuilds its posters
/// without anyone having to bump a number.
pub fn template_version(svg: &str) -> String {
    format!(
        "{TEMPLATE_SPEC_VERSION}.{RENDERER_REVISION}:{}",
        template_digest(svg)
    )
}

/// Identity of everything one poster is drawn from. The original's digest
/// and the template version are hex and dotted digits, so the NUL between
/// them and the field values cannot be forged by either.
pub fn input_hash(original_hash: &str, template_version: &str, fields: &OverlayFields) -> String {
    blake3_identity_hex(
        HashDomain::PosterOverlayInput,
        format!(
            "{original_hash}\0{template_version}\0{}",
            fields.canonical()
        ),
    )
}

/// Separates a pushed copy's input hash from its countdown in its change
/// key. Neither an input hash (hex) nor a countdown stamp contains it.
const COUNTDOWN_KEY_SEPARATOR: char = '+';

/// The date and day count a pushed copy's countdown shows, as its change key
/// carries them.
pub fn countdown_stamp(countdown: OverlayCountdown) -> String {
    format!(
        "{}.{}",
        countdown.date.format("%Y-%m-%d"),
        countdown.days_left
    )
}

/// The key a pushed copy is known by: `input_hash`, the identity of
/// everything drawn but the countdown, and, when there is a countdown, its
/// date and day count and the [`countdown_version`] of the countdown
/// template. A new day or another countdown template changes the key and
/// nothing else; an undated copy's key is its input hash.
pub fn push_change_key(
    input_hash: &str,
    countdown: Option<OverlayCountdown>,
    countdown_version: &str,
) -> String {
    match countdown {
        Some(countdown) => format!(
            "{input_hash}{COUNTDOWN_KEY_SEPARATOR}{}.{countdown_version}",
            countdown_stamp(countdown)
        ),
        None => input_hash.to_string(),
    }
}

/// The short identity of a countdown template that change keys carry.
pub fn countdown_version(svg: &str) -> String {
    let mut digest = template_digest(svg);
    digest.truncate(COUNTDOWN_VERSION_LEN);
    digest
}

/// Hex digits of a countdown template's digest in a change key: enough to
/// tell one template from the next.
const COUNTDOWN_VERSION_LEN: usize = 12;

/// The countdown stamp in a change key [`push_change_key`] made, if it has
/// one.
pub fn change_key_countdown(change_key: &str) -> Option<&str> {
    change_key
        .split_once(COUNTDOWN_KEY_SEPARATOR)
        .map(|(_, stamp)| stamp)
}

#[cfg(test)]
mod output_digest_tests {
    use super::*;

    /// The digest as the blake3 crate's hasher gave it before the helper
    /// moved to blake3_scryer_media: domain, separator, then one update per
    /// part.
    fn blake3_crate_digest(width: u32, height: u32, rgba: &[u8]) -> String {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"scryer.poster-overlay.output.v1");
        hasher.update(&[0u8]);
        hasher.update(&width.to_le_bytes());
        hasher.update(&height.to_le_bytes());
        hasher.update(rgba);
        hasher.finalize().to_hex().to_string()
    }

    /// Seeded bytes, so a buffer is not one repeated value.
    fn noise(len: usize) -> Vec<u8> {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        (0..len)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect()
    }

    /// Every stored output hash stays valid: the digest is the one the
    /// blake3 crate's hasher gave for the same parts, and BLAKE3 of the bytes
    /// it covers, for an empty, a tiny and a poster-sized composite.
    #[test]
    fn the_output_digest_is_unchanged_blake3_of_the_same_bytes() {
        for (width, height) in [(0_u32, 0_u32), (1, 1), (3, 2), (1000, 1500)] {
            let rgba = noise(width as usize * height as usize * 4);
            let digest = output_digest_of_pixels(width, height, &rgba);
            assert_eq!(
                digest,
                blake3_crate_digest(width, height, &rgba),
                "{width}x{height}"
            );
            let mut bytes = b"scryer.poster-overlay.output.v1\0".to_vec();
            bytes.extend_from_slice(&width.to_le_bytes());
            bytes.extend_from_slice(&height.to_le_bytes());
            bytes.extend_from_slice(&rgba);
            assert_eq!(digest, blake3::hash(&bytes).to_hex().to_string());
        }
    }

    /// Throughput of the output digest of a 1000x1500 composite (6,000,008
    /// bytes after the domain), single thread, each form alternated in one
    /// process: the blake3 crate's hasher as the shared helper fed it before,
    /// the blake3 crate one-shot over the same bytes in one buffer,
    /// `output_digest_of_pixels`, and blake3_scryer_media one-shot; then
    /// both crates' `update_rayon` on Rayon's global pool as a data point.
    /// Run with `--cargo-profile release-thin --run-ignored only
    /// --no-capture`.
    #[test]
    #[ignore = "measurement"]
    fn measure_output_digest_throughput() {
        const ROUNDS: usize = 41;
        let (width, height) = (1000_u32, 1500_u32);
        let rgba = noise(width as usize * height as usize * 4);
        let mut whole = b"scryer.poster-overlay.output.v1\0".to_vec();
        whole.extend_from_slice(&width.to_le_bytes());
        whole.extend_from_slice(&height.to_le_bytes());
        whole.extend_from_slice(&rgba);
        let hashed = (width as usize * height as usize * 4 + 8) as f64;
        let forms: [(&str, &dyn Fn() -> String); 6] = [
            ("before: blake3 crate Hasher, helper call shape", &|| {
                blake3_crate_digest(width, height, &rgba)
            }),
            ("blake3::hash one-shot, one buffer", &|| {
                blake3::hash(&whole).to_hex().to_string()
            }),
            (
                "after: output_digest_of_pixels (blake3_scryer_media Hasher)",
                &|| output_digest_of_pixels(width, height, &rgba),
            ),
            ("blake3_scryer_media::hash one-shot, one buffer", &|| {
                blake3_scryer_media::hash(&whole).to_hex().to_string()
            }),
            ("blake3 Hasher::update_rayon, global pool", &|| {
                blake3::Hasher::new()
                    .update_rayon(&whole)
                    .finalize()
                    .to_hex()
                    .to_string()
            }),
            (
                "blake3_scryer_media Hasher::update_rayon, global pool",
                &|| {
                    blake3_scryer_media::Hasher::new()
                        .update_rayon(&whole)
                        .finalize()
                        .to_hex()
                        .to_string()
                },
            ),
        ];
        let expected = forms[0].1();
        let mut samples = vec![Vec::new(); forms.len()];
        for _ in 0..ROUNDS {
            for (index, (_, form)) in forms.iter().enumerate() {
                let clock = std::time::Instant::now();
                let digest = std::hint::black_box(form());
                samples[index].push(clock.elapsed().as_secs_f64() * 1000.0);
                assert_eq!(digest, expected);
            }
        }
        eprintln!(
            "{} bytes hashed after the domain; {ROUNDS} rounds alternated; global pool {} threads",
            hashed as u64,
            std::thread::available_parallelism().map_or(0, usize::from)
        );
        for ((label, _), mut samples) in forms.iter().zip(samples) {
            samples.sort_by(f64::total_cmp);
            let (min, median) = (samples[0], samples[samples.len() / 2]);
            eprintln!(
                "  {label}: min {min:.3} ms, median {median:.3} ms, {:.2} GB/s at the median, \
                 {:.2} min per 200,000",
                hashed / median / 1e6,
                median * 200_000.0 / 60_000.0
            );
        }
    }
}
