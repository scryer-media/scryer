use scryer_domain::SubtitleDownload;
use std::collections::BTreeMap;

use super::language::same_subtitle_language;

/// Represents a subtitle that is wanted but not yet downloaded.
#[derive(Debug, Clone)]
pub struct WantedSubtitle {
    pub media_file_id: String,
    pub title_id: String,
    pub episode_id: Option<String>,
    pub language: String,
    pub hearing_impaired: bool,
    pub forced: bool,
    /// File path to the video on disk.
    pub video_path: String,
    /// Title name (for metadata-based search).
    pub title_name: String,
    /// Content facet (movie, series, anime).
    pub facet: Option<String>,
    /// Release year.
    pub year: Option<i32>,
    /// IMDb ID.
    pub imdb_id: Option<String>,
    /// Season number (series only).
    pub season: Option<i32>,
    /// Episode number (series only).
    pub episode: Option<i32>,
    /// Absolute episode number when available.
    pub absolute_episode: Option<i32>,
    /// Provider-specific external identifiers grouped by normalized source key.
    pub external_ids: BTreeMap<String, Vec<String>>,
}

/// Whether a wanted language takes hearing-impaired subtitles.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleHearingImpaired {
    /// Only subtitles that are not hearing-impaired.
    #[default]
    Exclude,
    /// Either kind; a normal subtitle is preferred, and a hearing-impaired
    /// one is taken when nothing else is found.
    Accept,
    /// Only hearing-impaired subtitles.
    Require,
}

impl SubtitleHearingImpaired {
    /// Whether a subtitle with the given hearing-impaired flag is acceptable.
    pub fn admits(self, hearing_impaired: bool) -> bool {
        match self {
            Self::Exclude => !hearing_impaired,
            Self::Accept => true,
            Self::Require => hearing_impaired,
        }
    }

    /// The hearing-impaired filter to send to providers: none for Accept, so
    /// both kinds come back.
    pub fn provider_filter(self) -> Option<bool> {
        match self {
            Self::Exclude => Some(false),
            Self::Accept => None,
            Self::Require => Some(true),
        }
    }

    /// Settings saved before the three modes stored a flag: `false` meant
    /// Exclude and `true` meant Require.
    pub fn from_legacy_flag(hearing_impaired: bool) -> Self {
        if hearing_impaired {
            Self::Require
        } else {
            Self::Exclude
        }
    }
}

impl<'de> serde::Deserialize<'de> for SubtitleHearingImpaired {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ModeVisitor;

        impl serde::de::Visitor<'_> for ModeVisitor {
            type Value = SubtitleHearingImpaired;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("\"exclude\", \"accept\", \"require\" or a boolean")
            }

            fn visit_bool<E: serde::de::Error>(self, value: bool) -> Result<Self::Value, E> {
                Ok(SubtitleHearingImpaired::from_legacy_flag(value))
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                match value {
                    "exclude" => Ok(SubtitleHearingImpaired::Exclude),
                    "accept" => Ok(SubtitleHearingImpaired::Accept),
                    "require" => Ok(SubtitleHearingImpaired::Require),
                    other => Err(E::unknown_variant(other, &["exclude", "accept", "require"])),
                }
            }
        }

        deserializer.deserialize_any(ModeVisitor)
    }
}

/// Language preference for subtitle downloading.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SubtitleLanguagePref {
    /// ISO 639-2 code (e.g., "eng").
    pub code: String,
    /// Whether hearing-impaired subtitles are excluded, accepted or required.
    /// Saved settings from before the modes hold a boolean here.
    pub hearing_impaired: SubtitleHearingImpaired,
    /// Whether to specifically request forced subs.
    pub forced: bool,
}

/// Determine which subtitles are missing for a set of media files.
///
/// Compares the wanted languages against:
/// 1. Already-downloaded external subtitles (from `subtitle_downloads` table)
/// 2. Embedded subtitle streams (from the stored media analysis, `media_file_analyses`)
///
/// Returns only the combinations that are still needed.
pub fn compute_missing_subtitles(
    wanted_languages: &[SubtitleLanguagePref],
    existing_downloads: &[SubtitleDownload],
    embedded_languages: &[String],
) -> Vec<SubtitleLanguagePref> {
    wanted_languages
        .iter()
        .filter(|want| {
            let lang = &want.code;

            if !want.forced
                && embedded_languages
                    .iter()
                    .any(|embedded| same_subtitle_language(embedded, lang))
            {
                return false;
            }

            !existing_downloads.iter().any(|dl| {
                same_subtitle_language(&dl.language, lang)
                    && dl.forced == want.forced
                    && want.hearing_impaired.admits(dl.hearing_impaired)
            })
        })
        .cloned()
        .collect()
}

/// Which embedded subtitle streams count toward a wanted language.
#[derive(Clone, Copy, Debug)]
pub struct EmbeddedSubtitlePolicy {
    /// Whether image-based tracks (PGS, VobSub, DVB) count. Commentary
    /// tracks never count.
    pub count_image_streams: bool,
}

impl Default for EmbeddedSubtitlePolicy {
    fn default() -> Self {
        Self {
            count_image_streams: true,
        }
    }
}

pub fn compute_missing_subtitles_from_streams(
    wanted_languages: &[SubtitleLanguagePref],
    existing_downloads: &[SubtitleDownload],
    embedded_streams: &[crate::SubtitleStreamDetail],
    policy: EmbeddedSubtitlePolicy,
) -> Vec<SubtitleLanguagePref> {
    wanted_languages
        .iter()
        .filter(|want| {
            let lang = &want.code;

            if embedded_streams
                .iter()
                .filter(|stream| embedded_stream_counts(stream, policy))
                .any(|stream| embedded_stream_satisfies(stream, want))
            {
                return false;
            }

            !existing_downloads.iter().any(|dl| {
                same_subtitle_language(&dl.language, lang)
                    && dl.forced == want.forced
                    && want.hearing_impaired.admits(dl.hearing_impaired)
            })
        })
        .cloned()
        .collect()
}

/// Whether an embedded stream can stand in for a downloaded subtitle at all.
fn embedded_stream_counts(
    stream: &crate::SubtitleStreamDetail,
    policy: EmbeddedSubtitlePolicy,
) -> bool {
    if stream.commentary || stream_name_is_commentary(stream.name.as_deref()) {
        return false;
    }
    policy.count_image_streams || !stream.codec.as_deref().is_some_and(is_image_subtitle_codec)
}

fn stream_name_is_commentary(name: Option<&str>) -> bool {
    name.is_some_and(|name| name.to_ascii_lowercase().contains("commentary"))
}

/// Bitmap subtitle codecs, by the names the analyzer and imported media
/// details use.
fn is_image_subtitle_codec(codec: &str) -> bool {
    matches!(
        codec.trim().to_ascii_lowercase().as_str(),
        "hdmv_pgs_subtitle"
            | "pgs"
            | "pgssub"
            | "s_hdmv/pgs"
            | "dvd_subtitle"
            | "dvdsub"
            | "vobsub"
            | "s_vobsub"
            | "dvb_subtitle"
            | "dvbsub"
            | "xsub"
    )
}

/// Whether text made from this image track would be the wanted subtitle:
/// a track that is not commentary, in the wanted language, with the wanted
/// forced and hearing-impaired kind.
pub(crate) fn image_stream_serves(
    stream: &crate::SubtitleStreamDetail,
    wanted: &SubtitleLanguagePref,
) -> bool {
    !stream.commentary
        && !stream_name_is_commentary(stream.name.as_deref())
        && stream.codec.as_deref().is_some_and(is_image_subtitle_codec)
        && embedded_stream_satisfies(stream, wanted)
}

fn embedded_stream_satisfies(
    stream: &crate::SubtitleStreamDetail,
    wanted: &SubtitleLanguagePref,
) -> bool {
    let Some(language) = stream.language.as_deref() else {
        return false;
    };
    if !same_subtitle_language(language, &wanted.code) {
        return false;
    }

    if wanted.forced {
        return stream.forced;
    }
    if stream.forced {
        return false;
    }

    let embedded_hi =
        stream.hearing_impaired || stream_name_is_hearing_impaired(stream.name.as_deref());
    wanted.hearing_impaired.admits(embedded_hi)
}

fn stream_name_is_hearing_impaired(name: Option<&str>) -> bool {
    let Some(name) = name else {
        return false;
    };
    let upper = name.to_ascii_uppercase();
    if upper.contains("HEARING IMPAIRED") {
        return true;
    }

    upper
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|token| !token.is_empty())
        .any(|token| matches!(token, "SDH" | "HI" | "CC"))
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    fn make_download(lang: &str, forced: bool, hi: bool) -> SubtitleDownload {
        SubtitleDownload {
            id: "test".into(),
            media_file_id: "mf1".into(),
            title_id: "t1".into(),
            episode_id: None,
            source_kind: scryer_domain::ExternalSubtitleSourceKind::Downloaded,
            language: lang.into(),
            provider: Some("opensubtitles".into()),
            provider_file_id: None,
            file_path: "/tmp/test.srt".into(),
            score: Some(300),
            hearing_impaired: hi,
            forced,
            ai_translated: false,
            machine_translated: false,
            uploader: None,
            release_info: None,
            synced: false,
            downloaded_at: "2026-01-01T00:00:00Z".into(),
        }
    }

    fn make_stream(lang: &str, forced: bool, name: Option<&str>) -> crate::SubtitleStreamDetail {
        crate::SubtitleStreamDetail {
            codec: Some("srt".into()),
            language: Some(lang.into()),
            name: name.map(str::to_string),
            forced,
            default: false,
            commentary: false,
            hearing_impaired: false,
        }
    }

    #[test]
    fn nothing_missing_when_all_downloaded() {
        let wanted = vec![SubtitleLanguagePref {
            code: "eng".into(),
            hearing_impaired: SubtitleHearingImpaired::Exclude,
            forced: false,
        }];
        let downloads = vec![make_download("eng", false, false)];
        let missing = compute_missing_subtitles(&wanted, &downloads, &[]);
        assert!(missing.is_empty());
    }

    #[test]
    fn missing_when_no_downloads() {
        let wanted = vec![SubtitleLanguagePref {
            code: "eng".into(),
            hearing_impaired: SubtitleHearingImpaired::Exclude,
            forced: false,
        }];
        let missing = compute_missing_subtitles(&wanted, &[], &[]);
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].code, "eng");
    }

    #[test]
    fn embedded_satisfies_non_forced() {
        let wanted = vec![SubtitleLanguagePref {
            code: "eng".into(),
            hearing_impaired: SubtitleHearingImpaired::Exclude,
            forced: false,
        }];
        let embedded = vec!["eng".to_string()];
        let missing = compute_missing_subtitles(&wanted, &[], &embedded);
        assert!(missing.is_empty());
    }

    #[test]
    fn embedded_does_not_satisfy_forced() {
        let wanted = vec![SubtitleLanguagePref {
            code: "eng".into(),
            hearing_impaired: SubtitleHearingImpaired::Exclude,
            forced: true,
        }];
        let embedded = vec!["eng".to_string()];
        let missing = compute_missing_subtitles(&wanted, &[], &embedded);
        assert_eq!(missing.len(), 1);
    }

    // ── Multiple languages, some satisfied ──────────────────────────

    #[test]
    fn multiple_languages_some_satisfied() {
        let wanted = vec![
            SubtitleLanguagePref {
                code: "eng".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "spa".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "fre".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: false,
            },
        ];
        let downloads = vec![make_download("eng", false, false)];
        let missing = compute_missing_subtitles(&wanted, &downloads, &[]);
        assert_eq!(missing.len(), 2);
        let codes: Vec<&str> = missing.iter().map(|m| m.code.as_str()).collect();
        assert!(codes.contains(&"spa"));
        assert!(codes.contains(&"fre"));
        assert!(!codes.contains(&"eng"));
    }

    #[test]
    fn multiple_languages_all_satisfied() {
        let wanted = vec![
            SubtitleLanguagePref {
                code: "eng".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "spa".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: false,
            },
        ];
        let downloads = vec![
            make_download("eng", false, false),
            make_download("spa", false, false),
        ];
        let missing = compute_missing_subtitles(&wanted, &downloads, &[]);
        assert!(missing.is_empty());
    }

    #[test]
    fn multiple_languages_one_embedded_one_downloaded() {
        let wanted = vec![
            SubtitleLanguagePref {
                code: "eng".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "spa".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: false,
            },
        ];
        let downloads = vec![make_download("spa", false, false)];
        let embedded = vec!["eng".to_string()];
        let missing = compute_missing_subtitles(&wanted, &downloads, &embedded);
        assert!(missing.is_empty());
    }

    // ── HI wanted but non-HI downloaded ─────────────────────────────

    #[test]
    fn hi_wanted_but_non_hi_downloaded_still_missing() {
        let wanted = vec![SubtitleLanguagePref {
            code: "eng".into(),
            hearing_impaired: SubtitleHearingImpaired::Require,
            forced: false,
        }];
        // Download has hearing_impaired = false
        let downloads = vec![make_download("eng", false, false)];
        let missing = compute_missing_subtitles(&wanted, &downloads, &[]);
        assert_eq!(missing.len(), 1);
        assert_eq!(
            missing[0].hearing_impaired,
            SubtitleHearingImpaired::Require
        );
    }

    #[test]
    fn hi_wanted_and_hi_downloaded_is_satisfied() {
        let wanted = vec![SubtitleLanguagePref {
            code: "eng".into(),
            hearing_impaired: SubtitleHearingImpaired::Require,
            forced: false,
        }];
        let downloads = vec![make_download("eng", false, true)];
        let missing = compute_missing_subtitles(&wanted, &downloads, &[]);
        assert!(missing.is_empty());
    }

    #[test]
    fn non_hi_wanted_but_hi_downloaded_still_missing() {
        let wanted = vec![SubtitleLanguagePref {
            code: "eng".into(),
            hearing_impaired: SubtitleHearingImpaired::Exclude,
            forced: false,
        }];
        // Download has hearing_impaired = true but we want non-HI
        let downloads = vec![make_download("eng", false, true)];
        let missing = compute_missing_subtitles(&wanted, &downloads, &[]);
        assert_eq!(missing.len(), 1);
        assert_eq!(
            missing[0].hearing_impaired,
            SubtitleHearingImpaired::Exclude
        );
    }

    // ── Forced wanted, non-forced embedded ──────────────────────────

    #[test]
    fn forced_wanted_non_forced_embedded_still_missing() {
        let wanted = vec![SubtitleLanguagePref {
            code: "eng".into(),
            hearing_impaired: SubtitleHearingImpaired::Exclude,
            forced: true,
        }];
        // Embedded tracks are non-forced (embedded_languages are just language codes)
        let embedded = vec!["eng".to_string()];
        let missing = compute_missing_subtitles(&wanted, &[], &embedded);
        assert_eq!(missing.len(), 1);
        assert!(missing[0].forced);
    }

    #[test]
    fn forced_wanted_non_forced_downloaded_still_missing() {
        let wanted = vec![SubtitleLanguagePref {
            code: "eng".into(),
            hearing_impaired: SubtitleHearingImpaired::Exclude,
            forced: true,
        }];
        // Download has forced = false
        let downloads = vec![make_download("eng", false, false)];
        let missing = compute_missing_subtitles(&wanted, &downloads, &[]);
        assert_eq!(missing.len(), 1);
        assert!(missing[0].forced);
    }

    #[test]
    fn forced_wanted_forced_downloaded_is_satisfied() {
        let wanted = vec![SubtitleLanguagePref {
            code: "eng".into(),
            hearing_impaired: SubtitleHearingImpaired::Exclude,
            forced: true,
        }];
        let downloads = vec![make_download("eng", true, false)];
        let missing = compute_missing_subtitles(&wanted, &downloads, &[]);
        assert!(missing.is_empty());
    }

    // ── All satisfied by mix of embedded + downloads ────────────────

    #[test]
    fn all_satisfied_by_mix() {
        let wanted = vec![
            SubtitleLanguagePref {
                code: "eng".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "spa".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "fre".into(),
                hearing_impaired: SubtitleHearingImpaired::Require,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "jpn".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: true,
            },
        ];
        let downloads = vec![
            make_download("fre", false, true), // satisfies fre HI
            make_download("jpn", true, false), // satisfies jpn forced
        ];
        let embedded = vec!["eng".to_string(), "spa".to_string()];
        let missing = compute_missing_subtitles(&wanted, &downloads, &embedded);
        assert!(
            missing.is_empty(),
            "all should be satisfied, missing: {missing:?}"
        );
    }

    #[test]
    fn mix_of_satisfied_and_unsatisfied() {
        let wanted = vec![
            SubtitleLanguagePref {
                code: "eng".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "spa".into(),
                hearing_impaired: SubtitleHearingImpaired::Require,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "fre".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: true,
            },
        ];
        let downloads = vec![make_download("eng", false, false)];
        let embedded = vec![];
        let missing = compute_missing_subtitles(&wanted, &downloads, &embedded);
        assert_eq!(missing.len(), 2);
        let codes: Vec<&str> = missing.iter().map(|m| m.code.as_str()).collect();
        assert!(codes.contains(&"spa"));
        assert!(codes.contains(&"fre"));
    }

    // ── Empty wanted list ───────────────────────────────────────────

    #[test]
    fn empty_wanted_returns_empty_missing() {
        let wanted: Vec<SubtitleLanguagePref> = vec![];
        let downloads = vec![make_download("eng", false, false)];
        let embedded = vec!["spa".to_string()];
        let missing = compute_missing_subtitles(&wanted, &downloads, &embedded);
        assert!(missing.is_empty());
    }

    #[test]
    fn empty_wanted_empty_downloads_returns_empty() {
        let missing = compute_missing_subtitles(&[], &[], &[]);
        assert!(missing.is_empty());
    }

    // ── Same language, different flags ───────────────────────────────

    #[test]
    fn same_language_different_flags_tracked_independently() {
        let wanted = vec![
            SubtitleLanguagePref {
                code: "eng".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "eng".into(),
                hearing_impaired: SubtitleHearingImpaired::Require,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "eng".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: true,
            },
        ];
        // Only the normal eng is downloaded
        let downloads = vec![make_download("eng", false, false)];
        let missing = compute_missing_subtitles(&wanted, &downloads, &[]);
        assert_eq!(missing.len(), 2);
    }

    #[test]
    fn embedded_streams_distinguish_forced_and_hi() {
        let wanted = vec![
            SubtitleLanguagePref {
                code: "eng".into(),
                hearing_impaired: SubtitleHearingImpaired::Require,
                forced: false,
            },
            SubtitleLanguagePref {
                code: "eng".into(),
                hearing_impaired: SubtitleHearingImpaired::Exclude,
                forced: true,
            },
        ];
        let embedded = vec![
            make_stream("eng", false, Some("English SDH")),
            make_stream("eng", true, Some("English Forced")),
        ];

        let missing = compute_missing_subtitles_from_streams(
            &wanted,
            &[],
            &embedded,
            EmbeddedSubtitlePolicy::default(),
        );
        assert!(missing.is_empty());
    }

    #[test]
    fn embedded_streams_use_canonical_language_matching() {
        let wanted = vec![SubtitleLanguagePref {
            code: "fre".into(),
            hearing_impaired: SubtitleHearingImpaired::Exclude,
            forced: false,
        }];
        let embedded = vec![make_stream("fra", false, Some("French"))];

        let missing = compute_missing_subtitles_from_streams(
            &wanted,
            &[],
            &embedded,
            EmbeddedSubtitlePolicy::default(),
        );
        assert!(missing.is_empty());
    }

    fn want(
        code: &str,
        hearing_impaired: SubtitleHearingImpaired,
        forced: bool,
    ) -> SubtitleLanguagePref {
        SubtitleLanguagePref {
            code: code.into(),
            hearing_impaired,
            forced,
        }
    }

    fn missing_with(
        wanted: &[SubtitleLanguagePref],
        downloads: &[SubtitleDownload],
        embedded: &[crate::SubtitleStreamDetail],
        count_image_streams: bool,
    ) -> Vec<SubtitleLanguagePref> {
        compute_missing_subtitles_from_streams(
            wanted,
            downloads,
            embedded,
            EmbeddedSubtitlePolicy {
                count_image_streams,
            },
        )
    }

    #[test]
    fn accept_is_satisfied_by_either_kind() {
        let wanted = [want("eng", SubtitleHearingImpaired::Accept, false)];
        assert!(missing_with(&wanted, &[make_download("eng", false, true)], &[], true).is_empty());
        assert!(missing_with(&wanted, &[make_download("eng", false, false)], &[], true).is_empty());
        let sdh = make_stream("eng", false, Some("English SDH"));
        assert!(missing_with(&wanted, &[], &[sdh], true).is_empty());
        assert_eq!(missing_with(&wanted, &[], &[], true).len(), 1);
    }

    #[test]
    fn exclude_and_require_keep_their_meaning() {
        let exclude = [want("eng", SubtitleHearingImpaired::Exclude, false)];
        let require = [want("eng", SubtitleHearingImpaired::Require, false)];
        let hi = [make_download("eng", false, true)];
        let normal = [make_download("eng", false, false)];
        assert_eq!(missing_with(&exclude, &hi, &[], true).len(), 1);
        assert!(missing_with(&exclude, &normal, &[], true).is_empty());
        assert!(missing_with(&require, &hi, &[], true).is_empty());
        assert_eq!(missing_with(&require, &normal, &[], true).len(), 1);
    }

    #[test]
    fn disposition_marks_an_embedded_stream_hearing_impaired() {
        let mut stream = make_stream("eng", false, Some("English"));
        stream.hearing_impaired = true;
        let require = [want("eng", SubtitleHearingImpaired::Require, false)];
        let exclude = [want("eng", SubtitleHearingImpaired::Exclude, false)];
        assert!(missing_with(&require, &[], std::slice::from_ref(&stream), true).is_empty());
        assert_eq!(missing_with(&exclude, &[], &[stream], true).len(), 1);
    }

    #[test]
    fn commentary_streams_never_count() {
        let wanted = [want("eng", SubtitleHearingImpaired::Exclude, false)];
        let named = make_stream("eng", false, Some("Director's Commentary"));
        assert_eq!(missing_with(&wanted, &[], &[named], true).len(), 1);
        let mut flagged = make_stream("eng", false, Some("English"));
        flagged.commentary = true;
        assert_eq!(missing_with(&wanted, &[], &[flagged], true).len(), 1);
    }

    #[test]
    fn image_streams_count_unless_the_setting_turns_them_off() {
        let wanted = [want("eng", SubtitleHearingImpaired::Exclude, false)];
        let mut pgs = make_stream("eng", false, Some("English"));
        pgs.codec = Some("hdmv_pgs_subtitle".into());
        let mut vobsub = make_stream("eng", false, Some("English"));
        vobsub.codec = Some("dvd_subtitle".into());
        assert!(missing_with(&wanted, &[], std::slice::from_ref(&pgs), true).is_empty());
        assert_eq!(missing_with(&wanted, &[], &[pgs], false).len(), 1);
        assert_eq!(missing_with(&wanted, &[], &[vobsub], false).len(), 1);
        let text = make_stream("eng", false, Some("English"));
        assert!(missing_with(&wanted, &[], &[text], false).is_empty());
    }

    #[test]
    fn forced_and_full_for_one_language_are_wanted_separately() {
        let wanted = [
            want("eng", SubtitleHearingImpaired::Exclude, false),
            want("eng", SubtitleHearingImpaired::Exclude, true),
        ];
        let missing = missing_with(&wanted, &[make_download("eng", false, false)], &[], true);
        assert_eq!(missing.len(), 1);
        assert!(missing[0].forced);
    }

    #[test]
    fn saved_boolean_hearing_impaired_reads_as_exclude_or_require() {
        let saved: Vec<SubtitleLanguagePref> = scryer_codec::json::from_str(
            r#"[{"code":"eng","hearing_impaired":false,"forced":false},
                {"code":"fra","hearing_impaired":true,"forced":false},
                {"code":"deu","hearing_impaired":"accept","forced":true}]"#,
        )
        .unwrap();
        assert_eq!(saved[0].hearing_impaired, SubtitleHearingImpaired::Exclude);
        assert_eq!(saved[1].hearing_impaired, SubtitleHearingImpaired::Require);
        assert_eq!(saved[2].hearing_impaired, SubtitleHearingImpaired::Accept);
        let written = serde_json::to_value(&saved[2]).unwrap();
        assert_eq!(written["hearing_impaired"], "accept");
    }

    #[test]
    fn hi_detection_ignores_hi_substrings_inside_words() {
        assert!(!stream_name_is_hearing_impaired(Some("Thai")));
        assert!(!stream_name_is_hearing_impaired(Some("Hindi")));
        assert!(!stream_name_is_hearing_impaired(Some("Simplified Chinese")));
        assert!(stream_name_is_hearing_impaired(Some("English HI")));
        assert!(stream_name_is_hearing_impaired(Some("English SDH")));
        assert!(stream_name_is_hearing_impaired(Some("English CC")));
        assert!(stream_name_is_hearing_impaired(Some(
            "English Hearing Impaired"
        )));
    }
}
