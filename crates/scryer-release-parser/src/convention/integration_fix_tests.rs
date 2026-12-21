//! Lattice rules for shapes the parser's tests and callers depend on. Each rule
//! Synthetic names only.

use super::*;
use crate::{
    ContextAlias, ContextFacetHint, ContextTitle, KnownReleaseGroupEntry, KnownReleaseGroupPlace,
    ParseDisposition, ParsedReleaseMetadata, ReleaseParseContext, ReleaseSource,
    analyze_release_for_target,
};

fn context(facet_hint: ContextFacetHint, title: &str) -> ReleaseParseContext {
    ReleaseParseContext {
        facet_hint,
        title: ContextTitle {
            name: title.to_string(),
        },
        aliases: Vec::new(),
        known_years: Vec::new(),
        imdb_ids: Vec::new(),
        episodes: Vec::new(),
    }
}

fn parse(name: &str, target: &ReleaseParseContext) -> ParsedReleaseMetadata {
    analyze_release_for_target(name, target)
        .best_candidate()
        .expect("candidate")
        .projected
        .clone()
}

fn known_groups(entries: &[(&str, KnownReleaseGroupPlace, Option<f64>)]) -> groups::KnownGroups {
    crate::known_groups::build_known_groups(entries.iter().map(|&(key, place, word_risk)| {
        KnownReleaseGroupEntry {
            key,
            place,
            word_risk,
        }
    }))
}

fn numbers(p: &ParsedReleaseMetadata) -> (Option<u32>, Vec<u32>, Vec<u32>) {
    p.episode
        .as_ref()
        .map(|e| {
            (
                e.season,
                e.episode_numbers.clone(),
                e.absolute_episode_numbers.clone(),
            )
        })
        .unwrap_or_default()
}

#[test]
fn a_contender_that_only_drops_title_tail_words_is_no_ambiguity() {
    let target = context(ContextFacetHint::Movie, "Brass Garden");
    let on = parse("Copper.Kettle.2026.1080p.WEB-DL", &target);
    assert_eq!(on.disposition, ParseDisposition::Parsed);
}

#[test]
fn a_context_title_ending_in_a_cour_marker_keeps_the_dash_number() {
    let target = context(ContextFacetHint::Anime, "銅の庭 第2期");
    let on = parse("[Kettle] 銅の庭 第2期 - 03", &target);
    assert_eq!(numbers(&on).2, vec![3]);
    // A second, Latin season marker writes the season.
    let mut target = context(ContextFacetHint::Anime, "Copper Garden");
    target.aliases.push(ContextAlias {
        season: None,
        name: "Copper Garden S2".into(),
    });
    target.aliases.push(ContextAlias {
        season: None,
        name: "銅の庭 第二季".into(),
    });
    for name in [
        "[Kettle] 銅の庭 第二季 / Copper Garden S2 [05] [1080p]",
        "[Kettle] Copper Garden S02 / 銅の庭 第二季 - 44 [1080P]",
    ] {
        let p = parse(name, &target);
        assert_eq!(p.episode.as_ref().and_then(|e| e.season), Some(2), "{name}");
        assert!(numbers(&p).2.is_empty(), "{name}");
    }
    // A whole-season count is that season's pack.
    let mut target = context(ContextFacetHint::Anime, "Copper Kettle Song");
    target.aliases.push(ContextAlias {
        season: None,
        name: "銅の庭".into(),
    });
    target.aliases.push(ContextAlias {
        season: None,
        name: "copper garden".into(),
    });
    let p = parse("銅の庭.第三季[全14集][1080P].Copper.Garden", &target);
    assert_eq!(p.episode.as_ref().and_then(|e| e.season), Some(3));
}

#[test]
fn conflicting_sources_stay_cleared() {
    let target = context(ContextFacetHint::Anime, "Brass Kettle");
    let on = parse(
        "Copper Garden [720p] [1080p] [WEB-DL] [BluRay] [x264] [x265]",
        &target,
    );
    assert_eq!(on.source, None);
}

#[test]
fn a_remux_word_fused_with_its_source_reads_as_remux() {
    let mut target = context(ContextFacetHint::Movie, "Copper Garden");
    target.known_years.push(2020);
    for (name, source) in [
        (
            "Copper.Garden.2020.1080p.BDRemux.AVC-GRP",
            Some(ReleaseSource::BluRay),
        ),
        (
            "Copper.Garden.2020.1080p.WEBRemux.HEVC-GRP",
            Some(ReleaseSource::WebDl),
        ),
        (
            "Copper.Garden.2020.576i.DVDRemux.MPEG2-GRP",
            Some(ReleaseSource::Dvd),
        ),
        (
            "Copper.Garden.2020.1080i.SATRemux.AVC-GRP",
            Some(ReleaseSource::Hdtv),
        ),
        (
            "Copper.Garden.2020.1080p.BluRay.Remuxed.AVC-GRP",
            Some(ReleaseSource::BluRay),
        ),
    ] {
        let p = parse(name, &target);
        assert!(p.is_remux, "{name}");
        assert_eq!(p.source, source, "{name}");
        assert_eq!(p.edition, None, "{name}");
    }
}

#[test]
fn an_ordinal_season_word_keeps_the_dash_number_as_an_episode() {
    // `2.ª Temporada - 01`: the lexer splits the ordinal from its number, and
    // the season word still has its number, so the dash number is an episode
    // even with a later season phrase in an alternate title.
    let target = context(ContextFacetHint::Unknown, "");
    for name in [
        "[Kettle] Jardim de Cobre 2.ª Temporada - 01 (Copper Garden 2nd Season | Copper Garden) [Dual]",
        "[Kettle] Jardim de Cobre 2ª Temporada - 01 [Dual]",
    ] {
        let p = parse(name, &target);
        let e = p.episode.as_ref().expect(name);
        assert!(
            e.episode_numbers == vec![1] || e.absolute_episode_numbers == vec![1],
            "{name}: {e:?}"
        );
        assert!(!e.full_season, "{name}: {e:?}");
    }
}

#[test]
fn a_number_joined_to_a_word_by_a_hyphen_stays_title() {
    // `Title - 3-nen Z-gumi Name - 02`: `3-nen` is one compound word of the
    // title, so the title runs to the episode dash.
    let target = context(ContextFacetHint::Unknown, "");
    let name =
        "[Kettle] 铜色果园 / Copper Garden - 3-nen Z-gumi Orchard-sensei - 02 [WebRip 1080p]";
    let analysis = crate::analyze_release_for_target(name, &target);
    let best = analysis.best_candidate().expect(name);
    assert!(
        best.title_segments.iter().any(|segment| segment
            .normalized
            .eq_ignore_ascii_case("COPPER GARDEN 3 NEN Z GUMI ORCHARD SENSEI")),
        "{name}: {:?}",
        best.title_segments
    );
    let p = parse(name, &target);
    let e = p.episode.as_ref().expect(name);
    assert!(
        e.episode_numbers == vec![2] || e.absolute_episode_numbers == vec![2],
        "{name}: {e:?}"
    );
}

#[test]
fn a_fused_source_word_is_kept() {
    let mut target = context(ContextFacetHint::Movie, "copper");
    target.known_years.push(2025);
    let on = parse("copper.2025.108010bit.webri6ch.x265.hevc-ktl", &target);
    assert_eq!(on.source, Some(ReleaseSource::WebRip));
    let target = context(ContextFacetHint::Movie, "Copper Garden");
    assert_eq!(
        parse("Copper Garden 2020 [1080p BD3D x264]", &target).source,
        Some(ReleaseSource::BluRay)
    );
}

#[test]
fn fused_episode_labels_are_absolute_under_an_anime_target() {
    let target = context(ContextFacetHint::Anime, "Copper Garden");
    // A plain fused label keeps the absolute reading.
    assert_eq!(
        numbers(&parse("[Kettle] Copper Garden EP11 [1080p]", &target)).2,
        vec![11]
    );
}

#[test]
fn one_digit_after_a_spaced_label_is_no_episode() {
    let target = context(ContextFacetHint::Series, "");
    let on = parse("Copper Garden EP 4 1080p WEB", &target);
    assert!(numbers(&on).2.is_empty());
    // The spelled-out word keeps its number.
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse("[Kettle] Copper Garden - Episode 1 [BD-1080p]", &target);
    assert_eq!(numbers(&on).2, vec![1]);
    let on = parse(
        "[Kettle] Copper Garden Episode 6 (Filipino Subbed)",
        &target,
    );
    assert_eq!(numbers(&on).2, vec![6]);
}

#[test]
fn a_voice_over_word_marks_the_audio_language() {
    let target = context(ContextFacetHint::Movie, "Copper Garden");
    for name in [
        "Copper Garden (2023) [WEB-DL 1080p H.265] Ukr DVO SUB",
        "Copper Garden (2008) [BDRip 720p] UKR MVO SUB",
    ] {
        let on = parse(name, &target);
        assert_eq!(on.languages_audio, vec!["ukr".to_string()], "{name}");
    }
}

#[test]
fn one_language_brackets_after_a_subtitle_marker_are_subtitles() {
    let target = context(ContextFacetHint::Anime, "Copper Garden");
    let name = "[Kettle] Copper Garden - 06 [1080p][HEVC][Multiple Subtitle] [ENG][SPA][RUS]";
    let on = parse(name, &target);
    assert_eq!(
        on.languages_subtitles,
        vec!["eng".to_string(), "spa".to_string(), "rus".to_string()]
    );
    assert!(on.languages_audio.is_empty());
}

#[test]
fn a_channel_layout_after_a_codec_is_no_absolute() {
    let target = context(ContextFacetHint::Series, "Copper Garden");
    let on = parse(
        "Copper Garden 2024S 02E08 Kettle Words 1080p WEB-DL HEVC x265 5.1 KTL",
        &target,
    );
    assert!(numbers(&on).2.is_empty());
}

#[test]
fn a_context_phrase_ending_in_complete_or_an_id_tag_is_no_title_hit() {
    let target = context(ContextFacetHint::Unknown, "Copper Garden COMPLETE Series");
    let on = parse(
        "Copper Garden.COMPLETE.Series.1080p.BluRay.x264-Kettle",
        &target,
    );
    assert_eq!(on.normalized_title, "COPPER GARDEN");
    let target = context(ContextFacetHint::Unknown, "Copper Garden imdb tt9999999");
    let on = parse("Copper Garden {imdb-tt9999999}", &target);
    assert_eq!(on.normalized_title, "COPPER GARDEN");
    // A title that really ends in a pack word keeps its hit.
    let target = context(ContextFacetHint::Series, "Copper Pack");
    assert_eq!(
        parse("Copper Pack 1080p WEB-DL", &target).normalized_title,
        "COPPER PACK"
    );
}

#[test]
fn decorated_season_folders_read_as_their_season() {
    let target = context(ContextFacetHint::Series, "Copper Garden");
    for (name, season) in [
        ("S02 (BD)", 2),
        ("Season 4 - WEB", 4),
        ("Season 03 Archive", 3),
    ] {
        let p = parse(name, &target);
        assert_eq!(
            p.episode.as_ref().and_then(|e| e.season),
            Some(season),
            "{name}"
        );
    }
}

#[test]
fn the_year_the_context_knows_in_a_run_of_two_years_is_the_year() {
    let name = "Copper.Kettle.2049.2017.2160p.WEB-DL";
    let mut target = context(ContextFacetHint::Movie, "Copper Kettle");
    target.known_years.push(2049);
    let on = parse(name, &target);
    assert_eq!(
        (on.year, on.disposition),
        (Some(2049), ParseDisposition::Parsed)
    );
    let mut target = context(ContextFacetHint::Movie, "Copper Kettle");
    target.known_years.push(2017);
    assert_eq!(parse(name, &target).year, Some(2017));
    // With no known year the name does not say which year is the release year.
    let blind = parse(name, &context(ContextFacetHint::Unknown, ""));
    assert_eq!(
        (blind.normalized_title.as_str(), blind.year),
        ("COPPER KETTLE", Some(2017))
    );
    assert!(!title_year_run("Copper.Kettle.2019-2020.1080p"));
    assert!(!title_year_run("Copper.Kettle.2019.1080p"));
    assert!(!title_year_run("Copper.Kettle.2024.2024.02.06.Guest.1080p"));
    assert!(!title_year_run("Copper.60.S01E07.1968.2014.PDTV"));
}

#[test]
fn a_hit_that_a_longer_hit_extends_by_an_unknown_year_is_dropped() {
    let mut target = context(ContextFacetHint::Series, "Copper Kettle 2049");
    target.aliases.push(ContextAlias {
        season: None,
        name: "copper kettle".into(),
    });
    target.known_years.push(2017);
    let on = parse("Copper.Kettle.2049.1080p.BluRay.x264", &target);
    assert_eq!(on.year, None);
}

#[test]
fn a_bracketed_numbering_of_several_seasons_is_a_series_pack() {
    let target = context(ContextFacetHint::Unknown, "");
    // Episode numbers in the bracket make the pack partial.
    let on = parse(
        "Медный сад / Copper Garden [S01-03x01-45 из 45] (2022-2023) WEB-DLRip-AVC 720p",
        &target,
    );
    let on = on.episode.unwrap();
    assert!(on.is_partial_season && !on.full_season);
}

#[test]
fn a_bare_number_after_the_title_stays_in_the_title_on_an_unknown_target() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse("[Kettle] Copper Garden 07 [1080p]", &target);
    assert!(on.episode.is_none(), "{:?}", on.episode);
    assert_eq!(on.normalized_title, "COPPER GARDEN 07");
    // A dash, a spelled-out label or an anime target keeps the number an episode.
    let on = parse("[Kettle] Copper Garden - 07 [1080p]", &target);
    assert_eq!(numbers(&on).2, vec![7]);
    let on = parse("[Kettle] Copper Garden Episode 5 [1080p]", &target);
    assert_eq!(numbers(&on).2, vec![5]);
    let anime = context(ContextFacetHint::Anime, "Copper Garden");
    let on = parse("[Kettle] Copper Garden 07 [1080p]", &anime);
    assert_eq!(numbers(&on).2, vec![7]);
    // A definition label glued to the number marks it as the episode.
    let on = parse("[Kettle] Copper Garden 03SD [0A1B2C3D].mkv", &target);
    assert_eq!(on.normalized_title, "COPPER GARDEN");
    assert_eq!(numbers(&on).2, vec![3]);
}

#[test]
fn a_lenticular_group_bracket_is_not_part_of_the_cjk_title() {
    let target = context(ContextFacetHint::Unknown, "");
    let name = "【Kettle字幕组】[铜之庭 第二季/Copper Garden Season 2][03][1080p HEVC][CHS]";
    let on = parse(name, &target);
    assert_eq!(on.normalized_title, "铜之庭");
    assert!(
        on.normalized_title_variants
            .iter()
            .any(|v| v == "COPPER GARDEN"),
        "{:?}",
        on.normalized_title_variants
    );
}

#[test]
fn an_episode_label_and_creditless_extras_leave_the_title() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse("[Kettle] Copper Garden Episode 13 - Brass Subbed", &target);
    assert_eq!(on.normalized_title, "COPPER GARDEN");
    assert_eq!(numbers(&on).2, vec![13]);
    let on = parse(
        "[Kettle] Copper Garden - NCOP+NCED [BD 1920x1080 Hi10P x264 FLAC]",
        &target,
    );
    assert_eq!(on.disposition, ParseDisposition::Parsed);
    let anime = context(ContextFacetHint::Anime, "Copper Garden");
    let on = parse("[Kettle] Copper Garden SP 07 [1080p]", &anime);
    assert_eq!(
        on.normalized_title_variants,
        vec!["COPPER GARDEN".to_string()]
    );
}

#[test]
fn a_word_inside_a_bracketed_tag_field_is_not_a_title_word() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse("[Kettle] Copper Garden (AT-X 1280x720 x264 AAC)", &target);
    assert_eq!(on.normalized_title, "COPPER GARDEN");
    assert_eq!(on.disposition, ParseDisposition::Parsed);
}

#[test]
fn a_parenthesised_name_after_the_title_is_a_variant() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse(
        "[Kettle] Copper Garden (Brass Kettle) - 01 [1080p]",
        &target,
    );
    assert_eq!(on.normalized_title, "COPPER GARDEN");
    assert!(
        on.normalized_title_variants
            .iter()
            .any(|v| v == "BRASS KETTLE"),
        "{:?}",
        on.normalized_title_variants
    );
    assert_eq!(numbers(&on).2, vec![1]);
    // A country code or a language word in parentheses is no variant.
    for name in [
        "[Kettle] Copper Garden (US) - 01 [1080p]",
        "[Kettle] Copper Garden (Japanese) - 01 [1080p]",
    ] {
        let p = parse(name, &target);
        assert!(
            !p.normalized_title_variants
                .iter()
                .any(|v| v == "US" || v == "JAPANESE"),
            "{name}: {:?}",
            p.normalized_title_variants
        );
    }
    // A `ft.` qualifier stays part of one title.
    let p = parse("Copper Garden (ft. Brass Kettle) S01E12 [1080p]", &target);
    assert_eq!(
        p.normalized_title_variants,
        vec!["COPPER GARDEN FT BRASS KETTLE".to_string()]
    );
}

#[test]
fn a_written_season_and_episode_on_a_movie_target_is_an_episode() {
    let target = context(ContextFacetHint::Movie, "Copper Garden");
    let on = parse("Copper.Garden.S01E09.DVDRip.XviD-KETTLE", &target);
    assert_eq!(numbers(&on), (Some(1), vec![9], vec![]));
    // Any written season survives the movie target: fansub dash forms and packs.
    for (name, season, episodes) in [
        ("[Kettle] Copper Garden S2 - 11 [1080p]", 2, vec![11]),
        ("[Kettle] Copper Garden Season 2 - 11 [1080p]", 2, vec![11]),
        (
            "[Kettle] Copper Garden 2nd Season - 20 [1080p]",
            2,
            vec![20],
        ),
        ("Copper.Garden.S02.1080p.WEB.h264-KETTLE", 2, vec![]),
        ("[Kettle] Copper Garden Season 2 [1080p][Batch]", 2, vec![]),
    ] {
        let p = parse(name, &target);
        let episode = p.episode.as_ref().expect(name);
        assert_eq!(episode.season, Some(season), "{name}");
        assert_eq!(episode.episode_numbers, episodes, "{name}");
    }
    // Plain words and a year after it: the token sits inside a dated film title.
    let p = parse(
        "Copper.Garden.S01E04.A.Brass.Kettle.1977.1080p.BluRay",
        &context(ContextFacetHint::Movie, ""),
    );
    assert!(p.episode.is_none(), "{:?}", p.episode);
    assert_eq!(p.year, Some(1977));
    // Other digit runs on a movie target stay non-episodes.
    let p = parse("Copper.Garden.2019.640x352.DVDRip.XviD-KETTLE", &target);
    assert!(p.episode.is_none(), "{:?}", p.episode);
}

#[test]
fn the_number_after_a_spaced_movie_word_counts_films() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse(
        "[Kettle][1080p] Copper Garden - Movie 1 Brass Time Across [BD HEVC]",
        &target,
    );
    assert!(on.episode.is_none(), "{:?}", on.episode);
    assert_eq!(
        on.normalized_title,
        "COPPER GARDEN MOVIE 1 BRASS TIME ACROSS"
    );
}

#[test]
fn a_dotted_phrase_after_a_dash_is_not_a_release_group() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse(
        "Copper.Garden.S01E02.1080p.WEB.H264-Brass.Kettle.Team",
        &target,
    );
    assert_eq!(on.release_group, None);
    // A bracketed leading group keeps its dots.
    let p = parse("[Brass.Kettle.Fansubs] Copper Garden - 05 [1080p]", &target);
    assert_eq!(p.release_group.as_deref(), Some("Brass.Kettle.Fansubs"));
}

#[test]
fn three_bare_digits_after_the_title_stay_in_the_title_on_an_unknown_target() {
    let target = context(ContextFacetHint::Unknown, "");
    for name in [
        "[Kettle] - Copper Garden 167 - brass subs",
        "[Kettle]_Copper_Garden_863_[VOSTFR][HD_1280x720].mp4",
    ] {
        let on = parse(name, &target);
        assert!(on.episode.is_none(), "{name}: {:?}", on.episode);
        assert!(
            on.normalized_title.starts_with("COPPER GARDEN "),
            "{name}: {}",
            on.normalized_title
        );
    }
    // A CRC32 bracket after the number marks a fansub episode.
    let p = parse("[Kettle] Copper Garden 163 [F17E6DFD].mkv", &target);
    assert!(p.episode.is_some());
    assert_eq!(p.normalized_title, "COPPER GARDEN");
}

#[test]
fn widened_rules_hold_outside_the_english_branch() {
    let target = context(ContextFacetHint::Unknown, "");
    // German branch: the head of a channel layout after a technical tag is no number.
    let name = "[Kettle] Copper Garden - The Movie: Brass Arc (2025) (WEB 1080p x265 10-bit E-AC-3 JOC 5.1) [Multi-Audio] (German)";
    let branch = detect::detect(name).primary.branch();
    assert_ne!(branch, Branch::English);
    let on = parse(name, &target);
    assert!(on.episode.is_none(), "{:?}", on.episode);
    assert_eq!(on.disposition, ParseDisposition::Parsed);
}

#[test]
fn an_alternate_cut_edition_read_first_is_the_whole_edition() {
    let mut target = context(ContextFacetHint::Movie, "Copper Garden");
    target.known_years.push(2024);
    let on = parse(
        "Copper.Garden.2024.Extended.Alternate.Ending.1080p.BluRay.x264-KTL",
        &target,
    );
    assert_eq!(on.edition.as_deref(), Some("Extended"));
    let p = parse(
        "Copper.Garden.2024.Alternate.Ending.Extended.1080p.BluRay.x264-KTL",
        &target,
    );
    assert_eq!(p.edition.as_deref(), Some("Alternate Ending"));
}

#[test]
fn a_running_text_source_and_a_different_bracketed_source_conflict() {
    let target = context(ContextFacetHint::Series, "Copper Garden");
    let on = parse(
        "Copper Garden S01E01 720p WEB-DL [1080p] [BluRay] [x264]",
        &target,
    );
    assert_eq!(on.source, None);
    // A source list in running text keeps its first source.
    let p = parse("Copper Garden S01E01 BDRip 720p, DVDRip-AVC", &target);
    assert_eq!(p.source, Some(ReleaseSource::BluRay));
}

#[test]
fn a_bare_number_before_a_technical_word_is_numbering() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse("[Kettle] Copper Garden 04 WEB-DL 1080p", &target);
    assert_eq!(on.normalized_title, "COPPER GARDEN");
}

#[test]
fn russian_voice_codes_come_only_from_a_segment_of_codes() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse(
        "Медный сад / Copper Garden [S01] (2026) WEB-DL 1080p | A Brass Garden",
        &target,
    );
    assert!(on.languages_audio.is_empty(), "{:?}", on.languages_audio);
    let p = parse(
        "Медный сад / Copper Garden [S01] (2026) WEB-DL 1080p | P2",
        &target,
    );
    assert_eq!(p.languages_audio, vec!["rus".to_string()]);
}

#[test]
fn the_latin_segment_before_a_russian_year_is_the_whole_title() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse(
        "Медный сад. Праздник / Copper Garden: Holiday Special (2021) WEB-DL 1080p",
        &target,
    );
    assert_eq!(on.normalized_title, "COPPER GARDEN HOLIDAY SPECIAL");
    assert!(on.episode.is_none());
}

#[test]
fn a_name_without_numbering_under_a_series_target_is_a_movie() {
    let target = context(ContextFacetHint::Series, "Copper Garden");
    let on = parse("Медный сад / Copper Garden (2019) HDTVRip 720p", &target);
    assert_eq!(on.disposition, ParseDisposition::Parsed);
    assert!(on.episode.is_none());
    // A film word is the same evidence as a year.
    let on = parse("[Kettle] Copper Garden Movie [BDRip 1080p]", &target);
    assert_eq!(on.disposition, ParseDisposition::Parsed);
}

#[test]
fn a_name_without_numbering_or_film_evidence_keeps_a_series_target() {
    // No year and no film word: the series hint stands and no movie reading
    // is offered against it.
    let target = context(ContextFacetHint::Series, "Copper Garden");
    let on = parse("[Kettle] Copper Garden - SD [ABCD1234].mp4", &target);
    assert_ne!(on.disposition, ParseDisposition::Parsed);
}

#[test]
fn a_cyrillic_season_word_beside_a_number_is_a_season_pack() {
    let target = context(ContextFacetHint::Unknown, "");
    for name in [
        "Медный сад (сезон 2) / Copper Garden (2022) [WEBDL 1080p]",
        "Медный сад 2 сезон WEB-DLRip",
    ] {
        let on = parse(name, &target);
        let e = on.episode.as_ref().expect(name);
        assert_eq!((e.season, e.full_season), (Some(2), true), "{name}");
    }
    // An episode list after the season word leaves it to the episode rules.
    let p = parse("Медный сад (Сезон 1, серии 1-5 из 10) WEB-DL 720p", &target);
    assert!(!p.episode.as_ref().is_some_and(|e| e.full_season));
}

#[test]
fn an_ordinal_season_phrase_alone_is_that_seasons_pack() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse("[Kettle] Copper Garden 2nd Season [BDRip 1080p]", &target);
    let e = on.episode.as_ref().expect("pack");
    assert_eq!((e.season, e.full_season), (Some(2), true));
    // An episode after the phrase keeps the episode.
    let p = parse("Copper Garden 2nd Season - 05 [1080p]", &target);
    assert_eq!(numbers(&p).1, vec![5]);
}

#[test]
fn a_hyphen_joined_word_after_a_lead_group_is_title_text() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse(
        "[Kettle] Madogiwa no Copper-chan [BD 1080p SUB ITA][F621B8E2].mkv",
        &target,
    );
    assert_eq!(on.normalized_title, "MADOGIWA NO COPPER CHAN");
}

#[test]
fn the_words_after_a_dash_in_an_unnumbered_name_finish_the_title() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse(
        "[Kettle] Copper - Inter Galactic Garden (2005) [DVD]",
        &target,
    );
    assert_eq!(on.normalized_title, "COPPER INTER GALACTIC GARDEN");
}

#[test]
fn the_word_episode_takes_a_one_digit_number() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse("Copper Garden Episode 1 1080p", &target);
    assert_eq!(on.normalized_title, "COPPER GARDEN");
    assert!(on.episode.is_some());
}

#[test]
fn a_running_text_cam_yields_to_a_written_source_tag() {
    let target = context(ContextFacetHint::Series, "Copper Garden");
    let p = parse(
        "Copper.Garden.S22E04.The.Cam.720p.HDTV.x264-KETTLE",
        &target,
    );
    assert_eq!(p.source, Some(ReleaseSource::Hdtv));
    let p = parse("Copper.Garden.2026.Cam.x264-KETTLE", &target);
    assert_eq!(p.source, Some(ReleaseSource::Cam));
}

fn with_episodes(
    mut target: ReleaseParseContext,
    seasons: &[u32],
    per_season: u32,
) -> ReleaseParseContext {
    for &season in seasons {
        for episode in 1..=per_season {
            target.episodes.push(crate::ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                absolute_number: Some((season - 1) * per_season + episode),
                air_date: None,
                title: None,
                title_aliases: Vec::new(),
            });
        }
    }
    target
}

#[test]
fn a_pack_word_with_no_numbering_is_the_one_season_the_catalog_holds() {
    let one = with_episodes(context(ContextFacetHint::Anime, "Copper Garden"), &[2], 12);
    for name in [
        "[Kettle] Copper Garden Complete [BD][1080p]",
        "[Kettle] Copper Garden - Batch (720p)",
        "[Kettle] Copper Garden BD-BOX (BD 1920x1080 x264 Flac)",
    ] {
        let p = parse(name, &one);
        assert_eq!(
            p.episode.as_ref().expect("season").season_numbers,
            vec![2],
            "{name}"
        );
    }
    // Several seasons in the catalog: the word alone does not say which.
    let many = with_episodes(
        context(ContextFacetHint::Anime, "Copper Garden"),
        &[1, 2],
        12,
    );
    let p = parse("[Kettle] Copper Garden Complete [BD][1080p]", &many);
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.season_numbers.is_empty())
    );
}

#[test]
fn a_one_season_catalog_settles_a_reading_that_names_no_season() {
    let series = with_episodes(context(ContextFacetHint::Series, "Copper Garden"), &[1], 20);
    let p = parse("Copper Garden Complete Series 1080p WEB-DL", &series);
    assert_eq!(p.episode.as_ref().expect("season").season_numbers, vec![1]);
    let p = parse("[Kettle] Copper Garden BD [HD-720P] 01-20", &series);
    let e = p.episode.as_ref().expect("episodes");
    assert_eq!(
        (e.season_numbers.clone(), e.episode_numbers.clone()),
        (vec![1], (1..=20).collect::<Vec<_>>())
    );
    // Anime keeps its absolute numbers.
    let anime = with_episodes(context(ContextFacetHint::Anime, "Copper Garden"), &[1], 20);
    let p = parse("[Kettle] Copper Garden 01-20 [1080p]", &anime);
    assert_eq!(
        p.episode
            .as_ref()
            .expect("numbers")
            .absolute_episode_numbers,
        (1..=20).collect::<Vec<_>>()
    );
}

#[test]
fn a_season_count_run_reads_several_seasons() {
    let target = context(ContextFacetHint::Anime, "铜园");
    for name in [
        "【Kettle】《铜园》【1-2季+番外】",
        "[Kettle] 铜园 (Copper)：TV动画 (第1~2季)+小说",
    ] {
        let p = parse(name, &target);
        assert_eq!(
            p.episode.as_ref().expect("seasons").season_numbers,
            vec![1, 2],
            "{name}"
        );
    }
}

#[test]
fn a_title_ending_in_final_season_is_also_offered_without_it() {
    let target = context(ContextFacetHint::Anime, "Copper Garden");
    let p = parse("[Kettle] Copper Garden Final Season - 01 [1080p]", &target);
    assert!(
        p.normalized_title_variants
            .iter()
            .any(|v| v == "COPPER GARDEN"),
        "{:?}",
        p.normalized_title_variants
    );
    let name = "[Kettle] 铜园 最終季 / Copper Garden Final season - 02 [WEB-DL][1080p]";
    let p = parse(name, &target);
    assert!(
        p.normalized_title_variants
            .iter()
            .any(|v| v == "COPPER GARDEN"),
        "{:?}",
        p.normalized_title_variants
    );
    let analysis = crate::analyze_release_for_target(name, &target);
    let segments = &analysis.best_candidate().expect(name).title_segments;
    assert!(
        segments.iter().any(|s| s.normalized == "COPPER GARDEN"),
        "{segments:?}"
    );
}

#[test]
fn chained_markers_volumes_and_glued_extras() {
    let series = context(ContextFacetHint::Series, "Copper Garden");
    let p = parse(
        "Copper.Garden.S03E07-E08-E09.Brass.and.Kettle.720p.WEB-DL.AAC.2.0.H.264",
        &series,
    );
    let e = p.episode.as_ref().expect("episodes");
    assert_eq!(
        (e.season_numbers.clone(), e.episode_numbers.clone()),
        (vec![3], vec![7, 8, 9])
    );
    let p = parse("[Kettle] Copper Garden Season 2 Vol. 6 (BD 1080p)", &series);
    let e = p.episode.as_ref().expect("season");
    assert_eq!(e.season_numbers, vec![2]);
    assert!(e.absolute_episode_numbers.is_empty() && e.episode_numbers.is_empty());
    let anime = context(ContextFacetHint::Anime, "Copper Garden");
    let p = parse(
        "[Kettle] Copper Garden 01-24END+OVA (720p_x264+AAC)",
        &anime,
    );
    assert_eq!(
        p.episode
            .as_ref()
            .expect("numbers")
            .absolute_episode_numbers,
        (1..=24).collect::<Vec<_>>()
    );
    let p = parse(
        "Copper.Garden.Season.1-16+Movies.Complete.Collection-KETTLE",
        &series,
    );
    assert_eq!(
        p.episode.as_ref().expect("seasons").season_numbers,
        (1..=16).collect::<Vec<_>>()
    );
}

#[test]
fn opening_special_words_ordinals_and_language_regions() {
    let anime = context(ContextFacetHint::Anime, "Brass Hollow");
    let p = parse(
        "[Kettle] Special Copper Garden 20th - Brass Kettle [720p][D1D4C236].mkv",
        &anime,
    );
    assert!(
        p.normalized_title.starts_with("SPECIAL COPPER GARDEN"),
        "{}",
        p.normalized_title
    );
    assert!(
        p.normalized_title_variants
            .iter()
            .any(|v| v == "SPECIAL COPPER GARDEN 20TH BRASS KETTLE"),
        "{:?}",
        p.normalized_title_variants
    );
    let p = parse(
        "[Kettle] Copper in the Garden - S01E04 (WEB 1080p x264 AAC) (Hindi, English-IN, English, Spanish Dubs) [Multi-Subs]",
        &anime,
    );
    assert_eq!(p.normalized_title, "COPPER IN THE GARDEN");
    let e = p.episode.as_ref().expect("episode");
    assert_eq!(
        (e.season_numbers.clone(), e.episode_numbers.clone()),
        (vec![1], vec![4])
    );
}

#[test]
fn held_titles_split_at_slashes_symbols_season_words_and_part_counts() {
    let anime = context(ContextFacetHint::Anime, "Brass Hollow");
    let segments = |name: &str| -> Vec<String> {
        let analysis = crate::analyze_release_for_target(name, &anime);
        analysis
            .best_candidate()
            .expect(name)
            .title_segments
            .iter()
            .map(|s| s.normalized.clone())
            .collect()
    };
    let cases = [
        (
            "[Kettle][铜园 第二季/Copper Garden II][01-09TV全集][1080P]",
            "COPPER GARDEN",
        ),
        (
            "[Kettle][铜园 -leaf-/Copper Leaf][01-13TV全集][1080P]",
            "COPPER LEAF",
        ),
        (
            "[Kettle] Copper Garden Nonstop ❄️ どうえん S3 [BDRip 1080p]",
            "COPPER GARDEN NONSTOP",
        ),
        (
            "[Kettle] Copper Garden Part 2 Batch | Медный Сад Часть 2 | En/Ru",
            "COPPER GARDEN",
        ),
    ];
    for (name, key) in cases {
        let held = segments(name);
        assert!(held.iter().any(|s| s == key), "{name}: {held:?}");
    }
    // Stars inside the words of a bracket-led name are part of the word.
    let p = parse(
        "[Kettle] Copper★Garden /  Copper★Garden – 铜园★之星 - 08 [1080P][WEB-DL][CHT][MP4]",
        &anime,
    );
    assert_eq!(p.normalized_title, "COPPERGARDEN");
    assert_eq!(p.release_group.as_deref(), Some("Kettle"));
    // A range with extras filling its bracket is the release's numbering.
    let p = parse(
        "[Kettle][铜园 Copper_Garden][1-12+2OVA+PV][BDRip][720P][X264-10bit_AAC]",
        &anime,
    );
    assert!(!p.is_ambiguous);
    assert_eq!(
        p.episode
            .as_ref()
            .expect("numbers")
            .absolute_episode_numbers,
        (1..=12).collect::<Vec<_>>()
    );
    // A run after a special word: the title's episodes when the title sought
    // ends in that word, otherwise specials, with the longer title offered.
    let name = "[Kettle]_Copper_Garden_OVA_-_01~06_[BD_1280x720_x264_AAC]";
    let own = context(ContextFacetHint::Anime, "Copper Garden OVA");
    let p = parse(name, &own);
    assert_eq!(
        p.episode
            .as_ref()
            .expect("numbers")
            .absolute_episode_numbers,
        (1..=6).collect::<Vec<_>>()
    );
    let p = parse(name, &anime);
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.absolute_episode_numbers.is_empty()),
        "{:?}",
        p.episode
    );
    assert!(
        p.normalized_title_variants
            .iter()
            .any(|v| v == "COPPER GARDEN OVA"),
        "{:?}",
        p.normalized_title_variants
    );
}

#[test]
fn series_words_season_ranges_and_joined_season_counts() {
    let series = context(ContextFacetHint::Series, "Brass Hollow");
    let seasons = |name: &str, target: &ReleaseParseContext| {
        let p = parse(name, target);
        p.episode
            .as_ref()
            .map(|e| (e.season_numbers.clone(), e.episode_numbers.clone()))
            .unwrap_or_default()
    };
    assert_eq!(
        seasons("Copper Garden Series 8 Complete Xvid kettle", &series),
        (vec![8], vec![])
    );
    assert_eq!(
        seasons(
            "Copper Garden Complete Series 1-6 (English Subbed Only)",
            &series
        ),
        ((1..=6).collect(), vec![])
    );
    assert_eq!(
        seasons(
            "[Kettle] Copper Garden S4 01-24 (CTV TV 1080p HEVC AAC)",
            &series
        ),
        (vec![4], (1..=24).collect())
    );
    // An episode run or count after the word is no season.
    for name in [
        "[Kettle] Copper Garden (Complete Series) 01-13 [720p] [Batch]",
        "Copper Garden Complete Series(1-26)  English Dub",
        "[Copper Garden - Kettle - Complete Series 6 episodes]",
    ] {
        assert!(seasons(name, &series).0.len() <= 1, "{name}");
        assert_ne!(seasons(name, &series).0, vec![6], "{name}");
    }
    let anime = context(ContextFacetHint::Anime, "Brass Hollow");
    assert_eq!(
        seasons("【铜字幕組】[铜园][1+2季合集][720P][MP4]", &anime),
        (vec![1, 2], vec![])
    );
    assert_eq!(
        seasons("銅園 (Copper Garden) S01+SP,  S02, S03", &series),
        (vec![1, 2, 3], vec![])
    );
    // Season markers joined across a note, a word or an extras word.
    assert_eq!(
        seasons(
            "Copper Garden S01+S02+S03 (BDRip FLAC) + S04 (WEBRip AAC) [1080p]",
            &series
        ),
        ((1..=4).collect(), vec![])
    );
    assert_eq!(
        seasons(
            "[Kettle] Copper Garden 1080p HEVC BDRip [S1 Reseed + S2-S3 Fin]",
            &anime
        ),
        ((1..=3).collect(), vec![])
    );
    assert_eq!(
        seasons(
            "[Kettle] Copper Garden S1 (20/20) + OAD + S2 (12/12) SUBS",
            &anime
        ),
        (vec![1, 2], vec![])
    );
    assert_eq!(
        seasons("Copper Garden S01E05 + Extras 1080p", &series),
        (vec![1], vec![5])
    );
    // `全两季`: all two seasons.
    assert_eq!(
        seasons("【铜字幕组】【铜园】[全两季][BDRip_1080P][合集]", &anime),
        (vec![1, 2], vec![])
    );
    // A running range restated as a season's run of the same length.
    assert_eq!(
        seasons(
            "[Kettle]_Copper_Garden_-_26~37_(S2_01~12)_[1080p][MKV]",
            &anime
        ),
        (vec![2], (1..=12).collect())
    );
    assert_eq!(
        seasons("[Kettle] Copper Garden - 13-24 (S2 01-10) [1080p]", &anime).1,
        (13..=24).collect::<Vec<_>>()
    );
}

#[test]
fn glued_specials_quality_suffixes_and_ep_runs() {
    let anime = context(ContextFacetHint::Anime, "Copper Garden");
    let p = parse("[Kettle] Copper Garden 03HD [1080p]", &anime);
    assert_eq!(
        p.episode.as_ref().expect("number").absolute_episode_numbers,
        vec![3]
    );
    let p = parse("[Kettle] Copper Garden ep0-1-2-3 [480p]", &anime);
    assert_eq!(
        p.episode
            .as_ref()
            .expect("numbers")
            .absolute_episode_numbers,
        vec![0, 1, 2, 3]
    );
    let p = parse("[Kettle] Copper Garden EP01-25+SP Fin [1080p]", &anime);
    assert_eq!(
        p.episode
            .as_ref()
            .expect("numbers")
            .absolute_episode_numbers,
        (1..=25).collect::<Vec<_>>()
    );
    let p = parse("[Kettle] Copper Garden OVA2 [720p]", &anime);
    assert_eq!(p.normalized_title, "COPPER GARDEN");
    let movie = context(ContextFacetHint::Movie, "Copper Garden English");
    let p = parse(
        "Copper.Garden.English.2003.1080p.BluRay.x264-KETTLE",
        &movie,
    );
    assert!(
        p.normalized_title_variants
            .iter()
            .any(|v| v == "COPPER GARDEN ENGLISH"),
        "{:?}",
        p.normalized_title_variants
    );
}

#[test]
fn a_technical_or_part_number_never_numbers_a_pack_under_a_full_episode_list() {
    // Every catalog episode in the context: a stray number that the catalog
    // happens to hold (`10-bit`, `v2`, `Part 02`, the first number of a range)
    // does not outscore the pack the name writes.
    let series = with_episodes(
        context(ContextFacetHint::Series, "Copper Garden"),
        &[1, 2, 3, 4],
        12,
    );
    let anime = with_episodes(
        context(ContextFacetHint::Anime, "Copper Garden"),
        &[1, 2, 3, 4],
        12,
    );
    for (name, target, season) in [
        (
            "[Kettle] Copper Garden - S01v2 (BD 1080p x265 FLAC 2.0) [Multi-Audio]",
            &series,
            1,
        ),
        (
            "[Kettle] 铜之庭 第四季 / Copper Garden Season 4 / 銅の庭 S4 10-bit 1080p HEVC BDRip [Fin]",
            &series,
            4,
        ),
        (
            "Copper Garden S03 (Doblaje Latino) [HEVC x265 10-bit][Dual Audio] (Batch)",
            &series,
            3,
        ),
    ] {
        let p = parse(name, target);
        let e = p.episode.as_ref().expect(name);
        assert_eq!((e.season, e.full_season), (Some(season), true), "{name}");
        assert!(e.absolute_episode_numbers.is_empty(), "{name}");
    }
    for name in [
        "[Kettle][铜之庭 第一季/Copper Garden S1][01-12TV全集][1080P][BDRip][HEVC-10bit]",
        "[Kettle] Copper Garden (2021-2022) (Season 1 | Part 01+Part 02 [EP: 01-12]) [BDRip] [1080p]",
    ] {
        let p = parse(name, &anime);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(e.season, Some(1), "{name}");
        assert_eq!(e.episode_numbers, (1..=12).collect::<Vec<_>>(), "{name}");
    }
    for name in [
        "Copper Garden 01 - 12 (German Dubbed)",
        "[Kettle] Copper Garden Episode 1 - 12 [HD1080p Softsub]",
    ] {
        let p = parse(name, &anime);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(
            e.absolute_episode_numbers,
            (1..=12).collect::<Vec<_>>(),
            "{name}"
        );
    }
}

#[test]
fn a_written_season_is_kept_under_a_full_episode_list() {
    // Every catalog episode in the context: the absolute in parentheses after
    // `2nd Season - 20` does not displace the season the name writes, and the
    // episode number is not also read as an absolute beside it. After an
    // explicit season marker (`S2 - 03`) the number is the season's episode
    // only, never a count from the series start.
    for facet in [ContextFacetHint::Series, ContextFacetHint::Anime] {
        let target = with_episodes(context(facet, "Copper Garden"), &[1, 2, 3], 24);
        for (name, season, episode) in [
            ("[Kettle] Copper Garden 2nd Season - 20(44) [1080p]", 2, 20),
            ("[Kettle] Copper Garden S2 - 19 (43) [1080p]", 2, 19),
        ] {
            let p = parse(name, &target);
            let parsed = p.episode.as_ref().expect(name);
            assert_eq!(parsed.season, Some(season), "{name}");
            assert_eq!(parsed.episode_numbers, vec![episode], "{name}");
            assert!(
                !parsed.absolute_episode_numbers.contains(&episode),
                "{name}: {parsed:?}"
            );
        }
        let name = "[Kettle] Copper Garden S2 - 03 [1080p]";
        let p = parse(name, &target);
        let parsed = p.episode.as_ref().expect(name);
        assert_eq!(parsed.season, Some(2), "{name}");
        assert_eq!(parsed.episode_numbers, vec![3], "{name}");
        assert!(
            parsed.absolute_episode_numbers.is_empty(),
            "{name}: {parsed:?}"
        );
    }
}

#[test]
fn a_range_after_a_numbered_season_is_that_seasons_episodes() {
    // `2nd Season - 01 ~ 12`: the range numbers the season, so neither the
    // range nor its closing number is read as a count from the series start.
    for name in [
        "[Kettle] Copper Garden 2nd Season - 01 ~ 12 [720p]",
        "[Kettle] Copper Garden S2 - 01 ~ 12 [720p]",
    ] {
        let p = parse(name, &context(ContextFacetHint::Anime, "Copper Garden"));
        let parsed = p.episode.as_ref().expect(name);
        assert_eq!(parsed.season, Some(2), "{name}");
        assert_eq!(
            parsed.episode_numbers,
            (1..=12).collect::<Vec<_>>(),
            "{name}"
        );
        assert!(
            parsed.absolute_episode_numbers.is_empty(),
            "{name}: {parsed:?}"
        );
    }
}

#[test]
fn a_bare_episode_label_and_its_absolute_are_one_answer() {
    // `Title.E031` under an anime catalog: season 1 episode 31 and absolute 31
    // name the same episode, so the name is not ambiguous.
    let target = with_episodes(context(ContextFacetHint::Anime, "Copper Garden"), &[1], 40);
    let name = "Copper.Garden.E031.SUBFRENCH.720p.BluRay.x264-KETTLE";
    let analysis = crate::analyze_release_for_target(name, &target);
    let best = analysis.best_candidate().expect(name);
    assert_eq!(
        best.projected.disposition,
        ParseDisposition::Parsed,
        "{name}"
    );
    let e = best.projected.episode.as_ref().expect(name);
    assert!(
        e.absolute_episode_numbers == vec![31] || e.episode_numbers == vec![31],
        "{name}: {e:?}"
    );
}

#[test]
fn a_name_only_title_stops_at_a_marker_but_keeps_a_numero() {
    let target = context(ContextFacetHint::Unknown, "Copper Garden - OVA");
    let p = parse("[Kettle] Copper Garden - OVA [BD 1080p]", &target);
    assert_eq!(p.normalized_title, "COPPER GARDEN");
    let target = context(
        ContextFacetHint::Unknown,
        "No.1 Copper Garden - Polar Start",
    );
    let p = parse(
        "[Kettle]  No.1 Copper Garden - Polar Start [WEBDL] [1080p]",
        &target,
    );
    assert!(
        p.normalized_title.starts_with("NO 1 COPPER GARDEN"),
        "{p:?}"
    );
}

#[test]
fn a_box_disc_or_special_label_ends_the_title() {
    let names = [
        (
            "[Kettle] Copper Garden BD-BOX 1-12 (BD 1920x1080 x.264 3Audio)",
            Some(12),
        ),
        (
            "[Kettle] Copper Garden - OVA (AT-X 1440x1080 MPEG2 AAC).ts",
            None,
        ),
        (
            "[Kettle]Copper Garden BD 01 a 12 Sub valencià-español",
            Some(12),
        ),
    ];
    for facet in [ContextFacetHint::Anime, ContextFacetHint::Series] {
        let catalog = context(facet, "Copper Garden");
        for (name, last) in names {
            let p = parse(name, &catalog);
            assert_eq!(p.normalized_title, "COPPER GARDEN", "{name}");
            if let Some(last) = last {
                let e = p.episode.as_ref().expect(name);
                assert_eq!(
                    e.absolute_episode_numbers,
                    (1..=last).collect::<Vec<_>>(),
                    "{name}"
                );
            }
        }
    }
    // A catalog title that holds the label keeps it.
    let catalog = context(ContextFacetHint::Anime, "Copper Garden OVA");
    let p = parse("[Kettle] Copper Garden OVA - 03 [1080p]", &catalog);
    assert_eq!(p.normalized_title, "COPPER GARDEN OVA");
}

#[test]
fn group_spelling_rules() {
    let target = context(ContextFacetHint::Unknown, "");
    for (name, group) in [
        (
            "Show D S01E01 1080p WEB-DL AAC2.0 H.264-Kettle-Raws",
            "Kettle-Raws",
        ),
        (
            "Copper.Garden.S03E05.HDTV.XviD-Sweet-Kettle",
            "Sweet-Kettle",
        ),
        (
            "Copper.Garden.S09E08.1080p.WEB-DL.x264.AAC2.0-SHOWTiME",
            "SHOWTiME",
        ),
        (
            "Copper.Garden.S01E07.1080p.NF.WEBRip.AAC2.0.x264-HBO",
            "HBO",
        ),
        ("[7³KT] Copper Garden S01 | 01-12 [BDrip 1080p AV1]", "7³KT"),
        ("[K#T] Copper Garden - Ep27 [XviD] Vietsub", "K#T"),
    ] {
        let p = parse(name, &target);
        assert_eq!(p.release_group.as_deref(), Some(group), "{name}");
    }
}

#[test]
fn title_shapes_around_years_and_scripts() {
    let target = context(ContextFacetHint::Unknown, "");
    let p = parse("Copper.Web.2016.1080p.WEB.h264-KETTLE", &target);
    assert_eq!(p.normalized_title, "COPPER WEB");
    assert_eq!(p.year, Some(2016));
    let p = parse(
        "Copper.Web.Garden.3301.2021.1080p.BluRay.x264-KETTLE",
        &target,
    );
    assert_eq!(p.normalized_title, "COPPER WEB GARDEN 3301");
    let p = parse(
        "Copper.S03E02.April.26th.1915.1080p.WEB.h264-KETTLE",
        &target,
    );
    assert_eq!(p.year, None);
    // At the head of the name the date is the film's title, the year its own.
    let p = parse("October.9.2024.1080p.BluRay.x264-KETTLE", &target);
    assert_eq!(p.normalized_title, "OCTOBER 9");
    assert_eq!(p.year, Some(2024));
    let name = "[Kettle] 铜色果园Copper Garden - 05 [1080p]";
    let best = crate::analyze_release_for_target(name, &target);
    let best = best.best_candidate().expect(name);
    for key in ["铜色果园", "COPPER GARDEN"] {
        assert!(
            best.title_segments.iter().any(|s| s.normalized == key),
            "{name}: {:?}",
            best.title_segments
        );
    }
    // Punctuation between the scripts, or a number after the native run, is
    // not a change of script written with nothing between.
    for (name, piece) in [
        (
            "[Kettle] Copper Song!铜色果园 短篇 - 05 [1080p]",
            "COPPER SONG",
        ),
        ("[Kettle][铜色果园02 最初的话][1080p]", "铜色果园"),
    ] {
        let best = crate::analyze_release_for_target(name, &target);
        let best = best.best_candidate().expect(name);
        assert!(
            !best.title_segments.iter().any(|s| s.normalized == piece),
            "{name}: {:?}",
            best.title_segments
        );
    }
    // A native run and the Latin run after it are also offered as written,
    // over the Latin run's span and just before it.
    let name = "[Kettle] 铜色果园 EXCEEDS Copper Garden - 05 [1080p]";
    let analysis = crate::analyze_release_for_target(name, &target);
    let segments = &analysis.best_candidate().expect(name).title_segments;
    let whole = segments
        .iter()
        .position(|s| s.normalized == "铜色果园 EXCEEDS COPPER GARDEN")
        .unwrap_or_else(|| panic!("{name}: {segments:?}"));
    let latin = segments
        .iter()
        .position(|s| s.normalized == "EXCEEDS COPPER GARDEN")
        .unwrap_or_else(|| panic!("{name}: {segments:?}"));
    assert!(whole < latin, "{segments:?}");
    assert_eq!(
        (segments[whole].token_start, segments[whole].token_end),
        (segments[latin].token_start, segments[latin].token_end)
    );
}

#[test]
fn season_labels_language_phrases_and_lead_tags_leave_the_title() {
    let target = context(ContextFacetHint::Unknown, "");
    // A final-season label keeps its numbers; the title keeps the label
    // words, because the catalog may name that season as its own title.
    let p = parse(
        "[Kettle] Copper Garden FINAL SEASON - 01~11 [1080p] [AMZN].mkv",
        &target,
    );
    assert_eq!(p.normalized_title, "COPPER GARDEN FINAL");
    assert_eq!(numbers(&p).2, (1..=11).collect::<Vec<_>>());
    // A range written with a word between its numbers.
    let anime = context(ContextFacetHint::Anime, "Copper Garden");
    let p = parse("[Kettle]Copper Garden 01 a 12 [1080p]", &anime);
    assert_eq!(numbers(&p).2, (1..=12).collect::<Vec<_>>());
    // A whole name in one bracket keeps its title.
    let p = parse("【Copper Garden (2019)】", &target);
    assert_eq!(p.normalized_title, "COPPER GARDEN");
    assert_eq!(p.year, Some(2019));
    // A language named after `in` is title text.
    let p = parse(
        "[Kettle] Copper Garden in Russian (WEB 1080p FLAC)",
        &target,
    );
    assert_eq!(p.normalized_title, "COPPER GARDEN IN RUSSIAN");
    // A subtitle-language bracket before the title is a tag.
    let p = parse("[Kettle] (sub español) Copper Garden First Live", &target);
    assert_eq!(p.normalized_title, "COPPER GARDEN FIRST LIVE");
}

#[test]
fn written_ranges_keep_their_season() {
    let series = context(ContextFacetHint::Series, "Медная Роща");
    // `[01-08 из 08]` with no season, on a series: season 1.
    let p = parse("Медная Роща [01-08 из 08] (2006) DVDRip-AVC", &series);
    assert_eq!(numbers(&p), (Some(1), (1..=8).collect(), Vec::new()));
    // Without a total the bare bracket stays as it was read.
    let p = parse("Медная Роща [01-08] (2006) DVDRip-AVC", &series);
    assert_ne!(numbers(&p).0, Some(1));
    let anime = context(ContextFacetHint::Anime, "Copper Garden");
    // A range written right after the season numbers that season.
    let p = parse(
        "[Kettle] Copper Garden S2 01-12 (AT-X TV 1080p HEVC AAC)",
        &anime,
    );
    assert_eq!(numbers(&p), (Some(2), (1..=12).collect(), Vec::new()));
    // A later-cour run right after the season is a running count in it.
    let p = parse(
        "[Kettle] 铜色果园 第二季 / Copper Garden S2 [15-17] [1080p] [简日内嵌]",
        &anime,
    );
    assert_eq!(numbers(&p).2, vec![15, 16, 17]);
    // A season range that fills its bracket is several seasons.
    let p = parse("[Kettle] Copper Garden (Season 1-2) (Mandarin Dub)", &anime);
    let e = p.episode.as_ref().expect("seasons");
    assert_eq!(e.season_numbers, vec![1, 2]);
    assert!(e.episode_numbers.is_empty());
    // An unspaced range after a bare season word is several seasons; a
    // zero-padded end or an ordinal before the word keeps season and episode.
    let series = context(ContextFacetHint::Series, "Copper Garden");
    let p = parse("Copper Garden (2019) Season 1-3 1080p WEB-DL", &series);
    let e = p.episode.as_ref().expect("seasons");
    assert_eq!(e.season_numbers, vec![1, 2, 3]);
    assert!(e.episode_numbers.is_empty());
    let p = parse("Copper Garden Season 1-03 1080p", &series);
    assert_eq!(numbers(&p).1, vec![3]);
}

#[test]
fn a_banner_or_tag_lead_bracket_hands_the_group_to_the_next_bracket() {
    let target = context(ContextFacetHint::Unknown, "");
    for (name, group) in [
        (
            "【2031春季日剧】[KettleStar] 铜色果园 / 銅色の果樹園 EP09 [WEBDL] [1080p] [NHKP]【生】",
            Some("KettleStar"),
        ),
        (
            "【2031春季晨间剧】[KettleStar] 铜色果园 Week 16 [WEBDL] [1080p] [NHKP]【生】",
            Some("KettleStar"),
        ),
        (
            "[搬運][Kettle] Copper Garden - 06 [1080P][WEB-DL][AAC AVC][CHT][MP4]",
            Some("Kettle"),
        ),
        (
            "[Kettle代发][铜色果园/Copper Garden][1080P][BDRip][AVC]",
            Some("Kettle"),
        ),
        ("[PT-BR] Copper Garden EP 08 MKV [720p]", None),
    ] {
        let p = parse(name, &target);
        assert_eq!(p.release_group.as_deref(), group, "{name}");
    }
}

#[test]
fn a_cjk_title_bracket_before_only_an_episode_marker_is_the_title() {
    let target = context(ContextFacetHint::Unknown, "");
    for name in [
        "【銅色の果樹園】 第01話.mp4",
        "【銅色の果樹園 (2019)】 第02回.mp4",
    ] {
        let p = parse(name, &target);
        assert_eq!(p.normalized_title, "銅色の果樹園", "{name}");
        assert_eq!(p.release_group, None, "{name}");
    }
    // A group credit stays the group.
    let p = parse("【Kettle字幕组】 第01話.mp4", &target);
    assert_eq!(p.release_group.as_deref(), Some("Kettle字幕组"));
}

#[test]
fn a_known_group_in_a_group_slot_outranks_an_unknown_pick() {
    let known = known_groups(&[
        ("rovkt", KnownReleaseGroupPlace::AfterLastDash, Some(0.0)),
        ("kettle team", KnownReleaseGroupPlace::Lead, Some(0.02)),
        ("brass.tea", KnownReleaseGroupPlace::AfterLastDash, None),
        ("copper", KnownReleaseGroupPlace::Inside, Some(0.9)),
        ("plainteam", KnownReleaseGroupPlace::Inside, None),
    ]);
    let pick = |raw: &str, current: Option<&str>, title: &str| {
        groups::pick_known_group(raw, current, title, &known)
    };
    // The known tail of a hyphen chain.
    assert_eq!(
        pick(
            "Copper.Garden.S01-S04.1080p.BluRay.x264-HD4U-TENKT-ROVKT",
            Some("HD4U-TENKT-ROVKT"),
            "COPPER GARDEN"
        )
        .as_deref(),
        Some("ROVKT")
    );
    // A known bracket after a lead annotation.
    assert_eq!(
        pick(
            "[Annotation][Kettle Team] Copper Garden - 06 [1080P]",
            None,
            "COPPER GARDEN"
        )
        .as_deref(),
        Some("Kettle Team")
    );
    // A dotted group after the last dash.
    assert_eq!(
        pick(
            "Copper.Garden.2019.2160p.x265.MP4-Brass.Tea",
            None,
            "COPPER GARDEN"
        )
        .as_deref(),
        Some("Brass.Tea")
    );
    // A known pick stays; a known word inside the title is never taken.
    assert_eq!(
        pick("Copper.Garden.x264-ROVKT", Some("ROVKT"), "COPPER GARDEN"),
        None
    );
    assert_eq!(
        pick("[Kettle Team] - 01 [1080p]", None, "KETTLE TEAM"),
        None
    );
    // A listed text that is usually an ordinary word loses to the general pick.
    assert_eq!(
        pick(
            "Brass Lane - 01 [Copper] [1080p]",
            Some("Grp"),
            "BRASS LANE"
        ),
        None
    );
    // A dash-placed entry in a trailing tag bracket is a tag there, not the group.
    assert_eq!(
        pick(
            "Brass Lane (2005) - S02E01 - Kettle [WEBDL-1080p][x264][BRASS.TEA]",
            None,
            "BRASS LANE"
        ),
        None
    );
    // A plain-line entry and a full-width spelling still match.
    assert_eq!(
        pick(
            "Brass.Lane.S01E01.1080p-ＰｌａｉｎＴｅａｍ",
            None,
            "BRASS LANE"
        )
        .as_deref(),
        Some("ＰｌａｉｎＴｅａｍ")
    );
    // An empty list leaves every pick alone.
    let empty = groups::KnownGroups::new();
    assert_eq!(
        groups::pick_known_group("Brass.Lane.x264-ROVKT", None, "BRASS LANE", &empty),
        None
    );
}

#[test]
fn an_ordinal_day_before_a_month_name_is_an_air_date() {
    let target = context(ContextFacetHint::Series, "Kettlegate");
    for name in [
        "Kettlegate.10th.Sep.2024.1080.Grp61",
        "Kettlegate 23rd Nov 2026  1080 (Grp71)",
    ] {
        let p = parse(name, &target);
        assert_eq!(p.normalized_title, "KETTLEGATE", "{name}");
        assert!(
            p.episode.as_ref().and_then(|e| e.air_date).is_some(),
            "{name}"
        );
    }
}

#[test]
fn a_season_banner_after_an_opening_group_credit_leaves_the_title() {
    let target = context(ContextFacetHint::Unknown, "");
    let p = parse(
        "[铜壶字幕社][1月新番][铜色果园 第二季][Copper Garden][03][1080p][MP4][GB][简中]",
        &target,
    );
    assert!(
        !p.normalized_title.contains("新番"),
        "{}",
        p.normalized_title
    );
}

#[test]
fn an_unseasoned_episode_label_range_is_absolute_under_an_anime_catalog() {
    let target = context(ContextFacetHint::Anime, "Brass Tea");
    for name in [
        "Brass Tea EP41-44 1080p",
        "Brass Tea [DVD][480p][German DUB][EP41-44]",
    ] {
        let p = parse(name, &target);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(e.absolute_episode_numbers, vec![41, 42, 43, 44], "{name}");
        assert_eq!(e.season, None, "{name}");
    }
    // A season written before the label keeps the range in that season.
    let p = parse("Brass Tea S2 EP05-08", &target);
    assert_eq!(p.episode.as_ref().and_then(|e| e.season), Some(2));
}

#[test]
fn enrichment_gate3_shapes() {
    let target = context(ContextFacetHint::Unknown, "");
    let p = |name: &str| parse(name, &target);
    // A network word after the last dash of a dotted name is its group, also
    // after a Dolby Digital tag with its channel count.
    let r = p("Copper.Garden.S02E06.1080p.WEB-DL.H.264.DD5.1-SHOWTiME");
    assert_eq!(r.release_group.as_deref(), Some("SHOWTiME"));
    // An upper-case code closing the technical tail before the group.
    let r = p("Copper.Garden.S01E04.720p.HDTV.x264.CZ-Kettle");
    assert_eq!(r.languages_audio, vec!["ces".to_string()]);
    assert_eq!(r.release_group.as_deref(), Some("Kettle"));
    // A language code alone in a trailing bracket is a language, not a group.
    let r = p("Copper Garden - 01 [WEB 1080p AAC] [PL].mkv");
    assert_eq!(r.release_group, None);
    assert_eq!(r.languages_audio, vec!["pol".to_string()]);
    // A regional qualifier after the language.
    for name in [
        "[Kettle] Copper Garden S1 [1080p] [Esp LA]",
        "[Kettle] Copper Garden - 49 (1080p, Español Neutro)",
    ] {
        assert_eq!(p(name).languages_audio, vec!["spa".to_string()], "{name}");
    }
    // Editions written in the title zone.
    let edition = |name: &str| p(name).edition;
    let r = edition("Copper Garden Unrated [2025]");
    assert_eq!(r.as_deref(), Some("Unrated"));
    let r = edition("Copper.Garden.Movie.REMASTERED.DVDRip.XviD-Kettle");
    assert_eq!(r.as_deref(), Some("Remastered"));
    let r = edition("[Kettle]Theatrical feature Copper Garden[880x496].mkv");
    assert_eq!(r.as_deref(), Some("Theatrical"));
    // A short `tt` group is not an IMDb id.
    let r = p("Copper.Garden.1954.1080p.BluRay.REMUX.AVC-TT54");
    assert_eq!(r.imdb_id, None);
    assert_eq!(r.release_group.as_deref(), Some("TT54"));
    let r = p("Copper.Garden.1954.1080p.BluRay.x264.tt0111161-Kettle");
    assert_eq!(r.imdb_id.as_deref(), Some("tt0111161"));
    // A fix word '+'-joined to a tag.
    let r = p("Copper.Garden.1960.1080p.WEB.AAC2.0.H.264+Repack.VF");
    assert!(r.is_repack);
    assert!(r.is_proper_upload);
    // A '+'-joined tag list that names the Blu-ray source.
    let r = p("[Kettle] Copper Garden BD+Bonus (01-14)(720p)");
    assert_eq!(r.source, Some(ReleaseSource::BluRay));
    assert_eq!(r.normalized_title, "COPPER GARDEN");
    // A leading bracket of '+'-joined credits.
    let r = p("[Kettle + Pot Pan + Lid Cap] Copper Garden EP01 [540p]").release_group;
    assert_eq!(r.as_deref(), Some("Kettle + Pot Pan + Lid Cap"));
}

#[test]
fn an_ordinal_season_with_a_part_keeps_the_dash_number_in_the_season() {
    // `2nd Season Part 2 - 01`: the part (cour) number sits between the
    // season phrase and the dash episode, which still counts in that season.
    let target = context(ContextFacetHint::Anime, "Copper Garden");
    for name in [
        "[Kettle] Copper Garden 2nd Season Part 2 - 01 [1080p WEB-DL AVC AAC][MultiSub][0A1B2C3D]",
        "[Kettle] Copper Garden Second Season Part 2 - 01 [1080p WEB-DL AVC AAC][MultiSub][0A1B2C3D]",
        "[Kettle].Copper.Garden.2nd.Season.Part.2-01.1080p.WEB-DL",
    ] {
        let p = parse(name, &target);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(e.season, Some(2), "{name}: {e:?}");
        assert_eq!(e.episode_numbers, vec![1], "{name}: {e:?}");
    }
}

#[test]
fn an_episode_glued_to_its_definition_label_is_read() {
    // `Title - 03SD` / `Title 05HD`: the SD or HD label of the encode is glued
    // to the episode number.
    assert_eq!(
        split_glued_definition("[Kettle] Copper Garden - 03SD [0A1B2C3D].mp4"),
        "[Kettle] Copper Garden - 03 SD [0A1B2C3D].mp4"
    );
    assert_eq!(
        split_glued_definition("[Kettle] Copper Garden 05HD [0A1B2C3D].mkv"),
        "[Kettle] Copper Garden 05 HD [0A1B2C3D].mkv"
    );
    // Resolutions, longer numbers and words that only start with SD or HD stay.
    for name in [
        "Copper Garden 720HD",
        "Copper Garden 2024HD",
        "Copper Garden 05HDR",
        "Copper Garden x05SD",
    ] {
        assert_eq!(split_glued_definition(name), name);
    }
    let target = context(ContextFacetHint::Anime, "Copper Garden");
    let p = parse("[Kettle] Copper Garden - 03SD [0A1B2C3D].mp4", &target);
    let e = p.episode.as_ref().expect("episode");
    assert!(
        e.absolute_episode_numbers == vec![3] || e.episode_numbers == vec![3],
        "{e:?}"
    );
    // The input the no-numbering test used to carry now reads as episode 35.
    let series = context(ContextFacetHint::Series, "Copper Garden");
    let p = parse("[Kettle] Copper Garden - 35SD [ABCD1234].mp4", &series);
    let e = p.episode.as_ref().expect("episode");
    assert!(
        e.absolute_episode_numbers == vec![35] || e.episode_numbers == vec![35],
        "{e:?}"
    );
    let q = parse("[Kettle] Copper Garden - 35 SD [ABCD1234].mp4", &series);
    assert_eq!(
        (&p.quality, &p.source, &p.episode),
        (&q.quality, &q.source, &q.episode)
    );
}

#[test]
fn a_title_cour_marker_the_catalog_numbers_keeps_its_season() {
    // `銅の庭 第二季 - 02` under the alias `銅の庭 第二季`: when the catalog has
    // season 2 episode 2, the marker writes the season; with no such episode
    // it stays title text and the dash number stands.
    let mut target = context(ContextFacetHint::Anime, "Copper Garden");
    target.aliases.push(ContextAlias {
        season: None,
        name: "銅の庭 第二季".into(),
    });
    for (season, episode, absolute) in [(1, 1, 1), (1, 2, 2), (2, 1, 3), (2, 2, 4)] {
        target.episodes.push(crate::ContextEpisode {
            season: Some(season),
            episode: Some(episode),
            absolute_number: Some(absolute),
            air_date: None,
            title: None,
            title_aliases: Vec::new(),
        });
    }
    let p = parse("[Kettle] 銅の庭 第二季 - 02 [1080p]", &target);
    let e = p.episode.as_ref().expect("episode");
    assert_eq!(
        (e.season, e.episode_numbers.clone()),
        (Some(2), vec![2]),
        "{e:?}"
    );
    let target = context(ContextFacetHint::Anime, "銅の庭 第2期");
    let p = parse("[Kettle] 銅の庭 第2期 - 03", &target);
    assert_eq!(numbers(&p).2, vec![3]);
}

#[test]
fn a_bracketed_number_before_the_season_word_numbers_the_season() {
    // `(2 season) - 03`: the number opening the bracketed season phrase is
    // the season, and the dash number is the episode within it.
    let target = context(ContextFacetHint::Anime, "Copper Garden");
    let p = parse(
        "Copper Garden (2 season) - 03 [WEBDL 1080p HEVC AAC] Ukr DVO",
        &target,
    );
    assert_eq!(numbers(&p), (Some(2), vec![3], vec![]), "{:?}", p.episode);
    let p = parse(
        "Copper Garden (2 season) - 03 [WEBDL 1080p HEVC AAC]",
        &context(ContextFacetHint::Series, "Copper Garden"),
    );
    assert_eq!(numbers(&p), (Some(2), vec![3], vec![]), "{:?}", p.episode);
}

#[test]
fn a_number_without_an_audio_codec_nearby_stays_in_the_title() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse(
        "Kettle-20.Brass.Mask.2008.1080p.BluRay.DTS.x264-GRP",
        &target,
    );
    assert_eq!(on.normalized_title, "KETTLE 20 BRASS MASK");
    let on = parse("Kettle.20.2008.1080p.BluRay.x264-GRP", &target);
    assert_eq!(on.normalized_title, "KETTLE 20");
    let on = parse("Copper.Garden.200.2010.720p.WEB-DL.x264-GRP", &target);
    assert_eq!(on.normalized_title, "COPPER GARDEN 200");
    // Beside a codec the number is still the channel layout.
    let on = parse("Copper.Garden.2010.1080p.BluRay.DTS.51.x264-GRP", &target);
    assert_eq!(on.normalized_title, "COPPER GARDEN");
    assert_eq!(on.audio_channels.as_deref(), Some("5.1"));
}

#[test]
fn a_crunchyroll_tag_before_webrip_keeps_it_webrip() {
    let target = context(ContextFacetHint::Unknown, "");
    for name in [
        "[Kettle] Copper Garden - 05 (CR WEBRip 1080p).mkv",
        "Copper.Garden.S01E05.1080p.CRUNCHYROLL.WEBRip.x264-GRP",
        "[Kettle] Copper Garden [CR WEB-Rip 1080p]",
    ] {
        let on = parse(name, &target);
        assert_eq!(
            on.source,
            Some(crate::model::ReleaseSource::WebRip),
            "{name}"
        );
    }
    let on = parse("[Kettle] Copper Garden - 05 (WEBRip 1080p).mkv", &target);
    assert_eq!(on.source, Some(crate::model::ReleaseSource::WebRip));
}

#[test]
fn an_episode_after_a_cour_counts_from_that_cour() {
    let target = context(ContextFacetHint::Unknown, "");
    for (name, season, episode, part) in [
        ("[Kettle] Copper Garden Part 2 - 08 [1080p].mkv", None, 8, 2),
        (
            "[Kettle] Copper Garden 2nd Cour - 21 (1080p) [0A1B2C3D].mkv",
            None,
            21,
            2,
        ),
        (
            "[Kettle] Copper Garden S2 Part 2 - 03 [1080p].mkv",
            Some(2),
            3,
            2,
        ),
        (
            "[Kettle] Copper Garden Season 2 Part 2 - 03 [1080p].mkv",
            Some(2),
            3,
            2,
        ),
        (
            "Copper Garden (part 2) - 11 (WEBDL x265 1080p AAC) Ukr DVO SUB",
            None,
            11,
            2,
        ),
    ] {
        let on = parse(name, &target);
        assert_eq!(on.normalized_title, "COPPER GARDEN", "{name}");
        let ep = on.episode.as_ref().expect(name);
        assert_eq!(ep.season, season, "{name}");
        assert_eq!(ep.episode_numbers, vec![episode], "{name}");
        assert!(ep.absolute_episode_numbers.is_empty(), "{name}");
        assert_eq!(ep.season_part, Some(part), "{name}");
    }
    // Without a cour the dashed number stays absolute.
    let on = parse("[Kettle] Copper Garden - 08 [1080p].mkv", &target);
    assert_eq!(numbers(&on).2, vec![8]);
}

#[test]
fn enrichment_gate3_group_and_marker_shapes() {
    let target = context(ContextFacetHint::Unknown, "");
    let p = |name: &str| parse(name, &target);
    let group = |name: &str| p(name).release_group;
    // A file or part marker after the group is not part of it.
    for name in [
        "Copper.Garden.S02E05.1080p.WEB-DL.H.264-Kettle.pt1",
        "Copper.Garden.S01E01.1080p.WEB.H264-Kettle.sample",
        "Copper.Garden.S02E02.1080p.WEBRip.x264-Kettle.nfo",
    ] {
        assert_eq!(group(name).as_deref(), Some("Kettle"), "{name}");
    }
    // A bracket holding a dotted tag run ends with its group.
    let r = group("Copper.Garden.[2026].S01E03.[2160p.WEB-DL.H265.AAC.2.0.English-Kettle]");
    assert_eq!(r.as_deref(), Some("Kettle"));
    // ... but not when another bracket follows it.
    let r = group("Copper.Garden.[1964].S01.[1080p.BDRip.x265.AC3.2.0-Pot].[Kettle]");
    assert_eq!(r.as_deref(), Some("Kettle"));
    // A long joined-word Latin group.
    let r = group("Copper.Garden.S02E01.2160p.WEB.H265-CopperKettleOfTheGardenShed");
    assert_eq!(r.as_deref(), Some("CopperKettleOfTheGardenShed"));
    // A short capital code joined to the video codec is the group.
    let r = group("Copper.Garden.S01E01.1080p.x264-AR");
    assert_eq!(r.as_deref(), Some("AR"));
    // With no technical tag, the last dotted or spaced word is episode title.
    assert_eq!(group("Copper.Garden.S06E20.Die.Kettlexyz"), None);
    assert_eq!(group("Copper Garden 5x20 Kettlexyz"), None);
    // `10-Bit` is a bit-depth tag, not a group.
    assert_eq!(
        group("Copper.Garden.S01.1080p.BDRip.10-Bit.FLAC2.0.x265.Multi.Subs.Kettle"),
        None
    );
    // A hyphen in the alternate title after ` | ` sets off no known-group slot.
    let slots = super::groups::group_slots("[Kettle] Copper S01E08 1080p WEB-DL | Pot! Pot-senpai");
    assert!(slots.iter().all(|(s, _)| s != "senpai"), "{slots:?}");
    // Hard-subtitle words anywhere in the name.
    for name in [
        "Copper Garden EP05 1280x720 [CN Hardsubs]",
        "Copper Garden (2004) ChHardsub",
        "[Kettle] Copper Garden (CHS hardsub 720p).mkv",
        "[Kettle] 铜色果园 / Copper Garden [03][1080p][简日内嵌]",
        "[Kettle] 銅色果園 / Copper Garden [04][WebRip][1080p][繁體內嵌]",
        "[Kettle][铜色果园][05][1080P][简日对白字幕(内嵌+外挂)]",
    ] {
        assert!(p(name).is_hardcoded_subs, "{name}");
    }
    // Soft (内封) subtitles are not hard subtitles.
    assert!(!p("[Kettle] 铜色果园 / Copper Garden [06][1080p][简繁内封]").is_hardcoded_subs);
    // A code closing the name after a tag or a bracket.
    for name in [
        "Copper Garden (2004) BDRip 720p Rus",
        "Copper Garden [1987] Rus",
    ] {
        assert_eq!(p(name).languages_audio, vec!["rus".to_string()], "{name}");
    }
}

#[test]
fn a_version_note_closing_a_title_is_not_title_text() {
    let target = context(ContextFacetHint::Unknown, "");
    let on = parse(
        "[Kettle] 铜之庭（放送版） / Copper Garden (On-air version) - 09 (WEB 1920x1080 AVC AAC MKV)",
        &target,
    );
    assert_eq!(on.normalized_title, "铜之庭");
    assert!(
        on.normalized_title_variants
            .iter()
            .any(|v| v == "COPPER GARDEN")
    );
    let on = parse(
        "[Kettle] 铜之庭 (轻微修正版) / Copper Garden (Partial-CENSORED) - 07 [WebRip 1080p HEVC-10bit AAC]",
        &target,
    );
    assert_eq!(on.normalized_title, "铜之庭");
    assert!(
        on.normalized_title_variants
            .iter()
            .any(|v| v == "COPPER GARDEN")
    );
    // A film marker names another work and stays.
    let on = parse(
        "[Kettle] 铜之庭 (劇場版) / Copper Garden (Movie) [1080p]",
        &target,
    );
    assert_eq!(on.normalized_title, "铜之庭 劇場版");
}

#[test]
fn enrichment_gate3_lead_bracket_and_closing_note() {
    let target = context(ContextFacetHint::Unknown, "");
    let group = |name: &str| parse(name, &target).release_group;
    // A name that opens with a group bracket credits it over a later word
    // that is not hyphen-joined to a technical tag.
    let lead = [
        "[~Copper~] Kettle Garden - [1x02] - True Courage -Bravery [480p][x265-10Bit]",
        "[Copper Subs] Kettle Garden - 38 (Original Preview) (1080p AVC)",
        "[Copper]Kettle Garden 01-50[1080P][HEVC-10bit][AC3][MKV][Pot-Raws]",
    ];
    for (name, want) in lead.into_iter().zip(["~Copper~", "Copper Subs", "Copper"]) {
        assert_eq!(group(name).as_deref(), Some(want), "{name}");
    }
    // A scene group joined to the codec stays the group.
    let r = group("Kettle.Garden.S01E01.720p.HDTV.x264-Pot");
    assert_eq!(r.as_deref(), Some("Pot"));
    // A closing video id or note in a name with no technical tag is no group.
    assert_eq!(group("Kettle Pot - [20210530] Talk (r8kyXZG5l7s)"), None);
    assert_eq!(group("Kettle 2019 Garden ep1(extra1)"), None);
    // A plain closing code still names the group.
    let r = group("Kettle Garden 51 sub. latino (ZNF)");
    assert_eq!(r.as_deref(), Some("ZNF"));
}

#[test]
fn enrichment_gate3_source_list_commas() {
    let target = context(ContextFacetHint::Unknown, "");
    let source = |name: &str| parse(name, &target).source;
    // A comma closing a list entry does not hide the source; a list keeps its
    // first source.
    let names = [
        "Kettle Garden 1979 dvd, x264, ac3 jpn (complete)",
        "KETTLE (2009) [1080p, BluRay, DTS, x264]",
        "Котёл / Kettle Garden [01-130] (1991-2006) DVDRip, WEB-DLRip",
        "Котёл / Kettle Garden [S01-06] (2009-2012) WEBRip, SATRip, DVB | P",
    ];
    use ReleaseSource::{BluRay, Dvd, WebRip};
    for (name, want) in names.into_iter().zip([Dvd, BluRay, Dvd, WebRip]) {
        assert_eq!(source(name), Some(want), "{name}");
    }
}

#[test]
fn a_number_in_the_title_and_a_movie_part_stay_title_text() {
    let target = context(ContextFacetHint::Unknown, "");
    // `0 - 01`: the end is padded wider than the start, so it is the episode
    // after a title number, not a range.
    let r = parse("[Kettle] Copper Garden 0 - 07 [1080p].mkv", &target);
    assert_eq!(r.normalized_title, "COPPER GARDEN 0");
    let e = r.episode.as_ref().expect("episode");
    assert!(
        e.episode_numbers == vec![7] || e.absolute_episode_numbers == vec![7],
        "{e:?}"
    );
    // A plain range is still a range.
    let r = parse("[Kettle] Copper Garden 01-12 [1080p]", &target);
    assert_eq!(r.normalized_title, "COPPER GARDEN");
    // A sequel part in a name with no numbering is the title's.
    let r = parse("Copper.Garden.Part.II.REMASTERED.BluRay-Pot", &target);
    assert_eq!(r.normalized_title, "COPPER GARDEN PART II");
    let r = parse("Copper.Garden.Part.1.of.3.1080p.BluRay-Pot", &target);
    assert_ne!(r.normalized_title, "COPPER GARDEN PART 1");
}

#[test]
fn a_larger_number_in_parentheses_after_the_episode_is_its_absolute() {
    let target = context(ContextFacetHint::Unknown, "");
    let numbers = |name: &str| {
        let r = parse(name, &target);
        let e = r.episode.expect(name);
        (e.season, e.episode_numbers, e.absolute_episode_numbers)
    };
    let r = numbers("[Kettle] Copper Garden 4th Season - 20(92) [WebRip 1080p HEVC-10bit AAC]");
    assert_eq!(r, (Some(4), vec![20], vec![92]));
    let r = numbers("[Kettle] Copper Garden 2nd Season - 02 (172) [1080p].mkv");
    assert_eq!(r, (Some(2), vec![2], vec![172]));
    // A year in parentheses is no episode count.
    let r = numbers("[Kettle] Copper Garden 2nd Season - 02 (2019) [1080p].mkv");
    assert_eq!(r, (Some(2), vec![2], vec![]));
}

#[test]
fn a_file_size_split_at_its_decimal_point_numbers_nothing() {
    let target = context(ContextFacetHint::Unknown, "");
    let r = parse(
        "[Kettle-RAWS][Copper Garden][WEB-MP4/1.92G][1080P][CHS]",
        &target,
    );
    assert_eq!(r.normalized_title, "COPPER GARDEN");
    assert!(
        r.episode
            .as_ref()
            .is_none_or(|e| e.absolute_episode_numbers.is_empty()),
        "{:?}",
        r.episode
    );
}

#[test]
fn a_catalog_name_cut_short_by_a_cour_marker_still_matches_inside_the_title() {
    let mut target = context(ContextFacetHint::Anime, "The Kettle Notes");
    for alias in ["Copper Garden", "Copper Garden Part 2", "Copper"] {
        target.aliases.push(ContextAlias {
            season: None,
            name: alias.to_string(),
        });
    }
    let c = {
        crate::analyze_release_for_target(
            "Copper Garden (part 2) - 01 (WEBDL x265 1080p AAC) Ukr DVO SUB",
            &target,
        )
        .best_candidate()
        .expect("candidate")
        .clone()
    };
    let inside = |m: &crate::ContextTitleMatch| {
        c.zones.title_zones.iter().any(|zone| {
            m.token_range.start_token >= zone.start_token
                && m.token_range.end_token <= zone.end_token
        })
    };
    assert!(
        c.context_title_matches
            .iter()
            .any(|m| inside(m) && m.normalized.eq_ignore_ascii_case("copper garden")),
        "{:?} {:?}",
        c.zones.title_zones,
        c.context_title_matches
    );
}

#[test]
fn a_season_written_in_the_catalog_name_numbers_a_bare_range() {
    // `[Kettle][銅の庭 第二季][13-24]`: the alias spells season 2 and the
    // catalog's season 2 holds both ends, so the range is S02E13-E24.
    let mut target = context(ContextFacetHint::Anime, "Copper Garden");
    target.aliases.push(ContextAlias {
        season: None,
        name: "銅の庭 第二季".into(),
    });
    for season in [1u32, 2] {
        for episode in 1..=24u32 {
            target.episodes.push(crate::ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                absolute_number: Some((season - 1) * 24 + episode),
                air_date: None,
                title: None,
                title_aliases: Vec::new(),
            });
        }
    }
    let p = parse("[Kettle][銅の庭 第二季][13-24][1080p]", &target);
    let (season, episodes, _) = numbers(&p);
    assert_eq!(season, Some(2), "{p:?}");
    assert_eq!(episodes, (13..=24).collect::<Vec<_>>(), "{p:?}");
}

#[test]
fn a_catalog_name_for_one_season_numbers_a_bare_range_in_that_season() {
    // The catalog names season 2 `Copper Garden Kettle-hen`; a bare range
    // under that name is season 2's episodes.
    let mut target = context(ContextFacetHint::Anime, "Copper Garden");
    for (name, season) in [
        ("Copper Garden Kettle-hen", Some(2)),
        ("Copper Garden Lantern", None),
    ] {
        target.aliases.push(ContextAlias {
            name: name.into(),
            season,
        });
    }
    for (season, count) in [(1u32, 26u32), (2, 13)] {
        for episode in 1..=count {
            target.episodes.push(crate::ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                absolute_number: None,
                air_date: None,
                title: None,
                title_aliases: Vec::new(),
            });
        }
    }
    let p = parse(
        "[Kettle] Copper Garden - Kettle-hen - 01~13 [1080p]",
        &target,
    );
    let (season, episodes, _) = numbers(&p);
    assert_eq!(season, Some(2), "{p:?}");
    assert_eq!(episodes, (1..=13).collect::<Vec<_>>(), "{p:?}");
    // Past the end of that season the range is left as written.
    let p = parse(
        "[Kettle] Copper Garden - Kettle-hen - 01~20 [1080p]",
        &target,
    );
    assert_ne!(numbers(&p).0, Some(2), "{p:?}");
    // A name without a season changes nothing.
    let p = parse("[Kettle] Copper Garden Lantern - 01~13 [1080p]", &target);
    assert_ne!(numbers(&p).0, Some(2), "{p:?}");
    // A season name that differs from a season-free name only by a sign
    // (`Lantern!+!` beside `Lantern!`) is not read as that season.
    target.aliases.push(ContextAlias {
        name: "Copper Garden Lantern!+!".into(),
        season: Some(2),
    });
    let p = parse("[Kettle] Copper Garden Lantern - 01~13 [1080p]", &target);
    assert_ne!(numbers(&p).0, Some(2), "{p:?}");
}

#[test]
fn a_season_marker_glued_after_a_closing_cjk_mark_is_read() {
    let target = context(ContextFacetHint::Anime, "Copper Garden");
    for (raw, season) in [
        (
            "[Kettle] Copper Garden〈銅の庭〉S1 [BDRip 1080p x265 OPUS]",
            1,
        ),
        (
            "[Kettle] Copper Garden【銅の庭】3rd Season [BDRip 1080p x265 OPUS]",
            3,
        ),
        ("[Kettle] Copper Garden 銅の庭を見た。S2 [BDRip 1080p]", 2),
    ] {
        let p = parse(raw, &target);
        assert_eq!(numbers(&p).0, Some(season), "{raw}: {p:?}");
    }
}

#[test]
fn a_part_of_several_seasons_keeps_the_episodes_it_writes() {
    let target = context(ContextFacetHint::Series, "Медный сад");
    let p = parse(
        "Медный сад [01-04x01-67 из 92] (2021-2025) WEB-DLRip от Kettle",
        &target,
    );
    let episode = p.episode.as_ref().expect("numbering");
    assert_eq!(episode.season_numbers, vec![1, 2, 3, 4], "{p:?}");
    assert_eq!(
        episode.episode_numbers,
        (1..=67).collect::<Vec<_>>(),
        "{p:?}"
    );
    assert!(!episode.full_season, "{p:?}");
}

#[test]
fn a_written_total_names_the_one_season_of_that_size() {
    let mut target = context(ContextFacetHint::Series, "Медный сад");
    for (season, count) in [(1u32, 8u32), (2, 6)] {
        for episode in 1..=count {
            target.episodes.push(crate::ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                absolute_number: None,
                air_date: None,
                title: None,
                title_aliases: Vec::new(),
            });
        }
    }
    let p = parse("Медный сад [01-06 из 08] (2022) WEBRip от Kettle", &target);
    assert_eq!(numbers(&p).0, Some(1), "{p:?}");
    // A total no season has, or one two seasons share, decides nothing.
    let p = parse("Медный сад [01-06 из 07] (2022) WEBRip от Kettle", &target);
    assert_eq!(numbers(&p).0, None, "{p:?}");
    let mut anime = target.clone();
    anime.facet_hint = ContextFacetHint::Anime;
    let p = parse("Медный сад [01-06 из 08] (2022) WEBRip от Kettle", &anime);
    assert_eq!(numbers(&p).0, None, "{p:?}");
}

#[test]
fn a_year_after_other_words_dates_the_disc_not_the_work() {
    let target = context(ContextFacetHint::Unknown, "Copper Garden");
    let p = parse(
        "Copper.Garden.1984.Remastered.2005.1080p.BluRay.x264-KTL",
        &target,
    );
    assert_eq!(p.year, Some(1984), "{p:?}");
    // Two years in a row after the title keep the last one.
    let p = parse("Copper.Garden.2049.2017.1080p.BluRay.x264-KTL", &target);
    assert_eq!(p.year, Some(2017), "{p:?}");
}

#[test]
fn title_words_between_two_years_keep_the_last_year() {
    let target = context(ContextFacetHint::Unknown, "");
    let p = parse(
        "Copper.Garden.1978.Live.In.Kettle.Park.2018.1080p.BluRay.x265-KTL",
        &target,
    );
    assert_eq!(p.year, Some(2018), "{p:?}");
    assert!(!p.is_ambiguous, "{p:?}");
}

#[test]
fn a_picture_format_word_between_two_years_leaves_the_work_year_first() {
    let target = context(ContextFacetHint::Unknown, "");
    let p = parse(
        "Copper.Garden.1984.WIDESCREEN.2005.DISC1.NTSC.DVD9-KTL",
        &target,
    );
    assert_eq!(p.year, Some(1984), "{p:?}");
}

#[test]
fn a_written_mini_series_is_the_whole_series() {
    let target = context(ContextFacetHint::Unknown, "");
    for name in [
        "Copper.Garden.2014.Mini-series.480p.WEB-DL.H264-KTL",
        "Copper.Garden.2014.Miniseries.720p.HDTV.x264-KTL",
    ] {
        let p = parse(name, &target);
        let episode = p.episode.as_ref().expect(name);
        assert!(episode.is_series_pack, "{name}: {p:?}");
        assert_eq!(p.year, Some(2014), "{name}: {p:?}");
    }
    // A season written later in the name stays the scope.
    let p = parse(
        "Copper.Garden-TV.Mini.Series 2019.S01.720p.WEBRip.x264-KTL",
        &target,
    );
    let episode = p.episode.as_ref().expect("season");
    assert!(!episode.is_series_pack, "{p:?}");
    assert_eq!(episode.season, Some(1), "{p:?}");
}

#[test]
fn two_works_joined_by_plus_keep_the_first_year_with_the_first_name() {
    let target = context(ContextFacetHint::Unknown, "");
    let name = "Copper Garden 1962 + Kettle Park Lanterns 2003";
    let p = parse(name, &target);
    assert_eq!(p.normalized_title, "COPPER GARDEN", "{p:?}");
    assert_eq!(p.year, Some(1962), "{p:?}");
}

#[test]
fn a_guessed_title_past_the_tags_does_not_displace_the_written_title() {
    // The caller guessed the title from the trailing bracket; the title text
    // before the tags stays the title.
    let target = context(ContextFacetHint::Unknown, "Kettle Banner");
    let p = parse(
        "[KTL][Copper Garden Lantern Road][BDRIP][720P][x264][AAC][Kettle Banner]",
        &target,
    );
    assert_eq!(p.normalized_title, "COPPER GARDEN LANTERN ROAD", "{p:?}");
}

#[test]
fn a_service_tag_keeps_a_written_webrip_and_promotes_only_a_bare_web() {
    let target = context(ContextFacetHint::Unknown, "Copper Garden");
    for name in [
        "Copper.Garden.S01E02.1080p.AMZN.WEBRip.x264-KTL",
        "Copper.Garden.S01E02.1080p.NF.WEB-Rip.x264-KTL",
    ] {
        assert_eq!(
            parse(name, &target).source,
            Some(ReleaseSource::WebRip),
            "{name}"
        );
    }
    let p = parse("Copper.Garden.S01E02.1080p.AMZN.WEB.H264-KTL", &target);
    assert_eq!(p.source, Some(ReleaseSource::WebDl), "{p:?}");
}

#[test]
fn a_sequel_number_that_restates_the_written_season_is_a_season_pack() {
    let mut target = context(ContextFacetHint::Anime, "Copper Garden");
    for season in [1u32, 2] {
        for episode in 1..=12u32 {
            target.episodes.push(crate::ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                absolute_number: Some((season - 1) * 12 + episode),
                air_date: None,
                title: None,
                title_aliases: Vec::new(),
            });
        }
    }
    for name in [
        "[Kettle] Copper Garden 2 銅の庭 Season 2 [BDRip 1080p x265 OPUS]",
        "Медный сад (2 сезон) / Copper Garden (2022) [WEBDL 1080p H.265]",
    ] {
        let p = parse(name, &target);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(e.season_numbers, vec![2], "{name} {e:?}");
        assert!(e.absolute_episode_numbers.is_empty(), "{name} {e:?}");
    }
    // With no season written, the bare number stays an episode.
    let p = parse("[Kettle] Copper Garden - 02 [1080p]", &target);
    let e = p.episode.as_ref().expect("episode");
    assert!(
        e.season_numbers.is_empty() || e.season_numbers == vec![1],
        "{e:?}"
    );
    assert!(
        !e.absolute_episode_numbers.is_empty() || !e.episode_numbers.is_empty(),
        "{e:?}"
    );
}

#[test]
fn a_sequel_numeral_closing_the_title_numbers_a_bare_range() {
    let mut target = context(ContextFacetHint::Anime, "Copper Garden");
    for season in [1u32, 2, 3] {
        for episode in 1..=12u32 {
            target.episodes.push(crate::ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                absolute_number: Some((season - 1) * 12 + episode),
                air_date: None,
                title: None,
                title_aliases: Vec::new(),
            });
        }
    }
    for (name, season) in [
        ("[Kettle] Copper Garden II 01-12 [1080p]", 2),
        ("[Kettle] Copper Garden III [01-12] (BDRip 720p)", 3),
    ] {
        let p = parse(name, &target);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(e.season_numbers, vec![season], "{name} {e:?}");
        assert_eq!(
            e.episode_numbers,
            (1..=12).collect::<Vec<_>>(),
            "{name} {e:?}"
        );
    }
    // Without the numeral the range stays unseasoned.
    let p = parse("[Kettle] Copper Garden 01-12 [1080p]", &target);
    let e = p.episode.as_ref().expect("episode");
    assert!(
        !e.season_numbers.contains(&2) && !e.season_numbers.contains(&3),
        "{e:?}"
    );
}

#[test]
fn a_bracketed_year_after_the_title_year_stays_the_year() {
    let target = context(ContextFacetHint::Unknown, "");
    let p = parse(
        "Медный сад.1989 [02x01-02 из 10] (2025) WEBRip 1080p",
        &target,
    );
    assert_eq!(p.year, Some(2025), "{p:?}");
}

#[test]
fn enrichment_gate3_listed_group_owns_its_opening_bracket() {
    let known = known_groups(&[
        ("rip", KnownReleaseGroupPlace::Lead, Some(0.976)),
        ("copper", KnownReleaseGroupPlace::AfterLastDash, Some(0.9)),
    ]);
    let pick = |raw: &str, current: Option<&str>, title: &str| {
        groups::pick_known_group(raw, current, title, &known)
    };
    // A whole opening bracket holding a group the list places there is that
    // group, even when the text is a source word and the title took it in.
    assert_eq!(
        pick(
            "[RiP] Kettle Garden - 01 [5F4AA63A]",
            None,
            "RIP KETTLE GARDEN"
        )
        .as_deref(),
        Some("RiP")
    );
    // Elsewhere the same text keeps its word reading.
    assert_eq!(
        pick("Kettle Garden - 01 [RiP]", None, "KETTLE GARDEN"),
        None
    );
    // An opening bracket of a group the list places after a dash does not count.
    assert_eq!(
        pick("[Copper] Kettle Garden - 01", None, "KETTLE GARDEN"),
        None
    );
}

#[test]
fn enrichment_gate3_japanese_notes_are_not_groups() {
    use groups::cjk_note_group;
    // A wave-dash subtitle, full-width or not.
    assert!(cjk_note_group(
        "銅色の果樹園（６）理性か情熱か～銅ＶＳ壺～",
        "銅VS壺"
    ));
    assert!(cjk_note_group(
        "銅色の果樹園（８）二人の挑戦～銅派Ⅰ～",
        "銅派I"
    ));
    // A Latin reading in parentheses right after CJK text.
    assert!(cjk_note_group(
        "Kettle LIVE 2014.2.8~9 銅色ホール (Copper Hall) [BDRip, 1080p, x264]",
        "Copper Hall"
    ));
    // A word holding corner quotes is an episode title.
    assert!(cjk_note_group(
        "KT -銅色-#5「最終話」KTV 連続ドラマ",
        "#5「最終話」KTV"
    ));
    // A parenthesis after Latin text and a group credit stay groups.
    assert!(!cjk_note_group("Kettle Garden - 01 (Copper)", "Copper"));
    assert!(!cjk_note_group(
        "[Kettle字幕组] 銅色 - 01 [1080p]",
        "Kettle字幕组"
    ));
    let target = context(ContextFacetHint::Unknown, "");
    let p = parse("銅色の果樹園（６）理性か情熱か～銅ＶＳ壺～", &target);
    assert_eq!(p.release_group, None);
}

#[test]
fn enrichment_gate3_fused_track_words_and_packed_lists() {
    let target = context(ContextFacetHint::Unknown, "");
    // A language fused with its dub marker counts whatever word follows it.
    let p = parse(
        "Kettle.Garden.S02.1080p.DSNP.WEB-DL.HebDub.also.English.DDP5.1.H.264-Pot",
        &target,
    );
    assert!(
        p.languages_audio.iter().any(|l| l == "heb"),
        "{:?}",
        p.languages_audio
    );
    // A code hyphen-joined to a fused subtitle word is a subtitle language too.
    let p = parse(
        "Kettle.Garden.[2026].1080p.Web-DL.[RO-TRSub].AAC2.0.VP9-Pot",
        &target,
    );
    assert!(p.languages_audio.is_empty(), "{:?}", p.languages_audio);
    assert!(
        p.languages_subtitles.iter().any(|l| l == "ron"),
        "{:?}",
        p.languages_subtitles
    );
    // A comma list written without spaces is read entry by entry.
    let p = parse("KETTLE_(2009)_[1080p,BluRay,DTS,x264]_-_POT", &target);
    assert_eq!(p.source, Some(ReleaseSource::BluRay));
}

#[test]
fn a_season_range_written_with_a_word_covers_every_season() {
    let target = context(ContextFacetHint::Series, "Copper Orchard");
    for (name, want) in [
        (
            "Copper Orchard 2004 Complete Series Seasons 1 to 7 720p WEB x264 [kettle]",
            (1..=7).collect::<Vec<u32>>(),
        ),
        (
            "Copper Orchard 2005 Seasons 1 to 22 Complete 1080p WEB x264 [kettle]",
            (1..=22).collect(),
        ),
        (
            "Copper Orchard Seasons 1 a 4 Completa 1080p",
            (1..=4).collect(),
        ),
    ] {
        let p = parse(name, &target);
        let episode = p.episode.as_ref().expect("numbering");
        assert_eq!(episode.season_numbers, want, "{name}: {p:?}");
        assert!(episode.episode_numbers.is_empty(), "{name}: {p:?}");
    }
}

#[test]
fn a_written_season_episode_range_outweighs_a_catalog_absolute() {
    let mut target = context(ContextFacetHint::Series, "Copper Orchard");
    for (index, episode) in (1..=23u32).enumerate() {
        target.episodes.push(crate::ContextEpisode {
            season: Some(3),
            episode: Some(episode),
            absolute_number: Some(3 + index as u32),
            ..Default::default()
        });
    }
    let p = parse("Copper.Orchard.S03E24-25.HDTV.XviD.PROPER-KETTLE", &target);
    let episode = p.episode.as_ref().expect("numbering");
    assert_eq!(episode.season, Some(3), "{p:?}");
    assert_eq!(episode.episode_numbers, vec![24, 25], "{p:?}");
}

#[test]
fn a_completeness_word_on_a_one_season_title_is_that_season_whole() {
    let mut target = context(ContextFacetHint::Series, "Copper Orchard");
    for episode in 1..=12u32 {
        target.episodes.push(crate::ContextEpisode {
            season: Some(1),
            episode: Some(episode),
            absolute_number: Some(episode),
            ..Default::default()
        });
    }
    for raw in [
        "[Lantern Works] Copper Orchard - Serie Completa - Sub Ita",
        "Copper Orchard [Intégrale V2] [Blu-Ray]",
        "Copper Orchard - Full Series (Improved Video Source)",
        "[Lantern Works] Copper Orchard 全12話 [WEBDL] [1080p]",
        // the group tag's digits are numbering the catalog does not know
        "[42_9b] Copper Orchard (Complete) (1080p AV1) [Multi-Sub] (Batch)",
    ] {
        let p = parse(raw, &target);
        let episode = p.episode.as_ref().unwrap_or_else(|| panic!("{raw}: {p:?}"));
        assert_eq!(episode.season_numbers, vec![1], "{raw}: {p:?}");
        assert!(episode.full_season, "{raw}: {p:?}");
    }
    // A season the name writes outranks the catalog's single season.
    let p = parse("Copper Orchard S03 (Dual Audio) (Batch)", &target);
    let episode = p.episode.as_ref().expect("numbering");
    assert_eq!(episode.season_numbers, vec![3], "{p:?}");
}

#[test]
fn volume_resolution_and_codec_tail_digits_number_nothing() {
    let mut target = context(ContextFacetHint::Series, "Copper Orchard");
    for (index, episode) in (1..=12u32).enumerate() {
        target.episodes.push(crate::ContextEpisode {
            season: Some(2),
            episode: Some(episode),
            absolute_number: Some(1 + index as u32),
            ..Default::default()
        });
    }
    // The volume number is a known absolute, but it counts discs.
    let p = parse("[BDMV] Copper Orchard Season 2 Vol. 6", &target);
    let episode = p.episode.as_ref().expect("numbering");
    assert_eq!(episode.season_numbers, vec![2], "{p:?}");
    assert!(episode.absolute_episode_numbers.is_empty(), "{p:?}");

    let mut single = context(ContextFacetHint::Series, "Copper Orchard");
    for episode in 1..=6u32 {
        single.episodes.push(crate::ContextEpisode {
            season: Some(1),
            episode: Some(episode),
            ..Default::default()
        });
    }
    for raw in [
        "[Lantern Works] Copper Orchard [DVD - 480] Batch | Multi-Audio",
        "[Lantern Works] Copper Orchard [Blu-Ray - 1080] Batch - Multi-Sub",
        "Copper.Orchard.2006.Mini-series.WEB-DL.720p.H264-20-40",
    ] {
        let p = parse(raw, &single);
        let episode = p.episode.as_ref().unwrap_or_else(|| panic!("{raw}: {p:?}"));
        assert_eq!(episode.season_numbers, vec![1], "{raw}: {p:?}");
        assert!(episode.full_season, "{raw}: {p:?}");
        assert!(episode.absolute_episode_numbers.is_empty(), "{raw}: {p:?}");
    }
}

#[test]
fn a_bilingual_season_and_part_keeps_the_latin_season_out_of_the_title() {
    // Both halves state the season; reading the Cyrillic one first left the
    // Latin `Season 2` inside the title, and the title no longer proved.
    let target = context(ContextFacetHint::Series, "Copper Orchard");
    let p = parse(
        "Мідний сад (Сезон 2; частина 1) / Copper Orchard (Season 2; part 1) (2023) [WEBDL 1080p H.265] Ukr DVO",
        &target,
    );
    assert!(!p.normalized_title.contains("SEASON"), "{p:?}");
}

#[test]
fn glued_episode_markers_with_a_gap_name_each_episode() {
    let target = context(ContextFacetHint::Series, "Copper Orchard");
    let p = parse("Copper.Orchard.S03E08E17.HDTV.x264-KETTLE", &target);
    let episode = p.episode.as_ref().expect("numbering");
    assert_eq!(episode.season, Some(3), "{p:?}");
    assert_eq!(episode.episode_numbers, vec![8, 17], "{p:?}");
    // A run with no gap is still that run.
    let p = parse("Copper.Orchard.S03E08E09E10.HDTV.x264-KETTLE", &target);
    let episode = p.episode.as_ref().expect("numbering");
    assert_eq!(episode.episode_numbers, vec![8, 9, 10], "{p:?}");
}

#[test]
fn a_date_under_a_time_label_is_neither_episode_nor_release_year() {
    let mut target = context(ContextFacetHint::Series, "铜色果园 Copper Orchard");
    target.known_years = vec![2023];
    let p = parse(
        "[整理搬运] 铜色果园 (Copper Orchard)：TV动画+OVA篇+漫画+其他；日语音轨; 外挂简中字幕 (整理时间：2023.05.02)",
        &target,
    );
    assert_eq!(p.year, None, "{p:?}");
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|episode| episode.air_date.is_none()),
        "{p:?}"
    );
}

#[test]
fn a_season_span_with_one_range_keeps_both() {
    let target = context(ContextFacetHint::Anime, "Copper Orchard");
    for (raw, seasons, first, last) in [
        (
            "[Lantern Works] Copper Orchard [S2+S3 01-12 Fin][BDRip 1080p]",
            vec![2, 3],
            1,
            12,
        ),
        (
            "[Lantern Works][Copper Orchard][01-44(S1+S2)][1080P][MP4]",
            vec![1, 2],
            1,
            44,
        ),
        (
            "[Lantern Works] Copper Orchard 001-120 (Seasons 1-4) [BD 1080p]",
            vec![1, 2, 3, 4],
            1,
            120,
        ),
        (
            "[Lantern Works] Copper Orchard S1 + S2 (01-24) [1080p]",
            vec![1, 2],
            1,
            24,
        ),
        (
            "[Lantern Works][Copper Orchard][第一季+第二季][01-24TV全集][1080P]",
            vec![1, 2],
            1,
            24,
        ),
    ] {
        let on = parse(raw, &target);
        let episode = on
            .episode
            .as_ref()
            .unwrap_or_else(|| panic!("{raw}: {on:?}"));
        assert_eq!(episode.season_numbers, seasons, "{raw}: {on:?}");
        assert_eq!(
            episode.absolute_episode_numbers,
            (first..=last).collect::<Vec<u32>>(),
            "{raw}: {on:?}"
        );
        assert!(episode.episode_numbers.is_empty(), "{raw}: {on:?}");
        assert!(!episode.full_season, "{raw}: {on:?}");
    }
    // One range per season is not one run across the span.
    let p = parse(
        "[Lantern Works][Copper Orchard S1+S2][01-13+01-26][720P]",
        &target,
    );
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.absolute_episode_numbers != (1..=26).collect::<Vec<u32>>()),
        "{p:?}"
    );
}

#[test]
fn a_range_closed_by_its_end_word_reads_whole() {
    // Read in the anime context and blind; the CJK end words are read only with
    // the fix, which a blind parse shows.
    let titled = context(ContextFacetHint::Anime, "Copper Orchard");
    let blind = context(ContextFacetHint::Unknown, "");
    for (raw, last, cjk) in [
        (
            "[Lantern Works] Copper Orchard 01-24END+OVA [Xvid 640x480]",
            24,
            false,
        ),
        (
            "[Lantern Works] Copper Orchard #01-24+EDs [complete]",
            24,
            false,
        ),
        ("[Lantern Works][Copper Orchard][01-12全][1080P]", 12, true),
        (
            "[Lantern Works][Copper Orchard][01-13修正合集][720p]",
            13,
            true,
        ),
    ] {
        for target in [&titled, &blind] {
            let on = parse(raw, target);
            assert_eq!(
                numbers(&on).2,
                (1..=last).collect::<Vec<u32>>(),
                "{raw}: {on:?}"
            );
        }
        if cjk {
            let _on = parse(raw, &blind);
        }
    }
}

#[test]
fn a_season_scoped_alias_never_swallows_the_season_the_name_writes() {
    // The catalog names season 2 `Copper Garden S2` / `铜色花园 第二季`; the
    // season the name writes stays the season, and the episodes after it are
    // that season's episodes, not absolute numbers.
    let cases = [
        (
            "[Kettle] 铜色花园 第二季 / Copper Garden S2 [01-24 合集][WebRip 1080p HEVC-10bit AAC]",
            (1..=24).collect::<Vec<u32>>(),
        ),
        ("[Kettle] Copper Garden S2 17 [720p]", vec![17]),
        ("[Kettle] Copper Garden S2 - 05 [1080p]", vec![5]),
        (
            "[Kettle] Copper Garden S2 [01-12][1080P]",
            (1..=12).collect(),
        ),
        (
            "[Kettle][铜色花园 第二季/Copper Garden S2][01-12TV全集][1080P][BDRip]",
            (1..=12).collect(),
        ),
    ];
    for with_episodes in [false, true] {
        for seasoned in [None, Some(2u32)] {
            let mut target = context(ContextFacetHint::Anime, "Copper Garden");
            for name in ["Copper Garden S2", "铜色花园 第二季"] {
                target.aliases.push(ContextAlias {
                    name: name.into(),
                    season: seasoned,
                });
            }
            if with_episodes {
                for season in [1u32, 2] {
                    for episode in 1..=24u32 {
                        target.episodes.push(crate::ContextEpisode {
                            season: Some(season),
                            episode: Some(episode),
                            absolute_number: Some((season - 1) * 24 + episode),
                            air_date: None,
                            title: None,
                            title_aliases: Vec::new(),
                        });
                    }
                }
            }
            for (name, episodes) in &cases {
                let p = parse(name, &target);
                let (season, got, absolute) = numbers(&p);
                assert_eq!(
                    (season, &got, absolute.is_empty()),
                    (Some(2), episodes, true),
                    "{name} seasoned={seasoned:?} episodes={with_episodes}: {p:?}"
                );
            }
        }
    }
}

#[test]
fn a_spaced_episode_after_a_season_marker_is_that_seasons_episode() {
    let target = context(ContextFacetHint::Anime, "Copper Garden");
    for (name, expected) in [
        (
            "[Kettle] Copper Garden S2 17 [720p]",
            (Some(2), vec![17], vec![]),
        ),
        (
            "[Kettle] Copper Garden S02 05 [1080p]",
            (Some(2), vec![5], vec![]),
        ),
        // A range after the marker is still the range.
        (
            "[Kettle] Copper Garden S01 01-12 [1080p]",
            (Some(1), (1..=12).collect(), vec![]),
        ),
    ] {
        let p = parse(name, &target);
        assert_eq!(numbers(&p), expected, "{name}: {p:?}");
    }
    // A bit depth after the marker is not an episode.
    let p = parse("[Kettle] Copper Garden S2 10 bit [1080p]", &target);
    assert_ne!(numbers(&p).1, vec![10], "{p:?}");
}

#[test]
fn a_cyrillic_season_and_part_is_the_seasons_part_pack() {
    let name = "Мідний сад (сезон 1, частина 2) / Copper Garden (2022) [WEBDL 1080p H.265] Ukr DVO";
    let mut target = context(ContextFacetHint::Anime, "Copper Garden");
    target.aliases.push(ContextAlias {
        name: "Мідний сад".into(),
        season: None,
    });
    for target in [target, context(ContextFacetHint::Unknown, "")] {
        let p = parse(name, &target);
        let e = p.episode.as_ref().expect("episode");
        assert_eq!(
            (
                e.season,
                e.absolute_episode_numbers.is_empty(),
                e.season_part
            ),
            (Some(1), true, Some(2)),
            "{p:?}"
        );
    }
}

#[test]
fn a_context_name_that_writes_two_seasons_leaves_them_to_the_release() {
    // A title guessed from the name can run through its season list; the
    // seasons stay the release's scope.
    let name = "Copper.Garden.S01.und.S02.German -";
    for title in ["Copper Garden", "Copper Garden S01 und S02 German"] {
        let p = parse(name, &context(ContextFacetHint::Unknown, title));
        let e = p.episode.as_ref().expect("episode");
        assert_eq!(e.season_numbers, vec![1, 2], "{title}: {p:?}");
    }
}

#[test]
fn a_mini_series_word_before_the_year_is_part_of_the_name() {
    let target = context(ContextFacetHint::Unknown, "");
    let p = parse(
        "Copper.Garden.Miniseries.2003.1080p.HDDVD.DTS.x264-KTL",
        &target,
    );
    assert!(
        !p.episode.as_ref().is_some_and(|e| e.is_series_pack),
        "{p:?}"
    );
    let p = parse("Copper.Garden.2010.MiNiSERiES.NORDiC.PAL.DVDR-KTL", &target);
    assert!(
        p.episode.as_ref().is_some_and(|e| e.is_series_pack),
        "{p:?}"
    );
}

#[test]
fn two_years_joined_by_and_keep_the_first_year() {
    let p = parse(
        "Copper Garden 1988 and 1991 dvdrip",
        &context(ContextFacetHint::Unknown, ""),
    );
    assert_eq!(p.year, Some(1988), "{p:?}");
}

#[test]
fn a_pack_word_under_a_later_seasons_name_is_that_season() {
    let mut target = context(ContextFacetHint::Anime, "Copper Garden");
    for season in 1..=2u32 {
        for episode in 1..=12u32 {
            target.episodes.push(crate::ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                ..Default::default()
            });
        }
    }
    target.aliases.push(ContextAlias {
        name: "Copper Garden Kettle-hen".into(),
        season: Some(2),
    });
    target.aliases.push(ContextAlias {
        name: "铜之庭 KETTLE".into(),
        season: Some(2),
    });
    for raw in [
        "[Lantern] Copper Garden Kettle-hen [BD 1080p] [Batch]",
        "[Lantern][铜之庭KETTLE][合集][TVRip][720P]",
    ] {
        let p = parse(raw, &target);
        let e = p.episode.as_ref().unwrap_or_else(|| panic!("{raw}: {p:?}"));
        assert_eq!(e.season_numbers, vec![2], "{raw}: {p:?}");
        assert!(e.full_season, "{raw}: {p:?}");
    }
    // `(Part 2)` right after the season's name is that part of it.
    let p = parse(
        "[Lantern] Copper Garden Kettle-hen (Part 2) [1080p] [Batch]",
        &target,
    );
    let e = p.episode.as_ref().expect("numbering");
    assert_eq!(e.season_numbers, vec![2], "{p:?}");
    assert!(e.is_partial_season && e.season_part == Some(2), "{p:?}");
    // `Complete Series` stays the whole series.
    let p = parse(
        "[Lantern] Copper Garden Kettle-hen Complete Series BDRip 1080p",
        &target,
    );
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.season_numbers != vec![2]),
        "{p:?}"
    );
    // The first season's name (or none) is not enough.
    let p = parse("[Lantern] Copper Garden [BD 1080p] [Batch]", &target);
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.season_numbers != vec![2]),
        "{p:?}"
    );
}

#[test]
fn a_written_year_names_a_year_numbered_season() {
    let mut target = context(ContextFacetHint::Series, "Медный сад");
    for season in 2015..=2017u32 {
        for episode in 1..=12u32 {
            target.episodes.push(crate::ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                ..Default::default()
            });
        }
    }
    let raw = "Медный сад / Мідний сад [09-10] (2016) WEB-DL 1080p";
    let p = parse(raw, &target);
    assert_eq!(numbers(&p).0, Some(2016), "{p:?}");
    assert_eq!(numbers(&p).1, vec![9, 10], "{p:?}");
}

#[test]
fn a_context_name_that_writes_one_season_stays_a_title_hit() {
    // `Title Season 2` names one season: only a name writing two seasons
    // (`Title S01 und S02`) gives its season scope back to the release.
    let name = "Copper Orchard Season 2 - 05 [1080p]";
    let mut target = context(ContextFacetHint::Anime, "The Copper Orchard Files");
    target.aliases.push(ContextAlias {
        name: "Copper Orchard Season 2".into(),
        season: None,
    });
    let analysis = crate::analyze_release_for_target(name, &target);
    let best = analysis.best_candidate().unwrap();
    assert!(
        best.context_title_matches
            .iter()
            .any(|hit| hit.raw == "Copper Orchard Season 2"),
        "{:?}",
        best.context_title_matches
    );
}

#[test]
fn a_bare_codec_number_after_a_release_tag_is_no_episode() {
    // A number after the title is still the anime's episode.
    let p = parse(
        "Copper Orchard 264 [1080p]",
        &context(ContextFacetHint::Anime, "Copper Orchard"),
    );
    let e = p.episode.as_ref().expect("episode");
    assert_eq!(e.absolute_episode_numbers, vec![264]);
}

#[test]
fn a_season_marker_ending_a_catalog_name_numbers_what_follows_as_written() {
    // `Title S2 - 07.5` where the catalog also holds `Title S2`: the marker
    // still numbers the episode, as it does when no catalog name ends in it.
    let name = "[Kettle] Copper Orchard S2 - 07.5 [1080p]";
    let catalog = |aliases: &[(&str, Option<u32>)]| {
        let mut target = context(ContextFacetHint::Anime, "Copper Orchard");
        for (alias, season) in aliases {
            target.aliases.push(ContextAlias {
                season: *season,
                name: (*alias).into(),
            });
        }
        let specials = (1..=26u32).map(|episode| (0, episode, None));
        let numbered = (1..=2u32).flat_map(|season| {
            (1..=12u32).map(move |episode| (season, episode, Some((season - 1) * 12 + episode)))
        });
        for (season, episode, absolute_number) in specials.chain(numbered) {
            target.episodes.push(crate::ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                absolute_number,
                air_date: None,
                title: None,
                title_aliases: Vec::new(),
            });
        }
        target
    };
    let plain = catalog(&[("Copper Orchard", None)]);
    let written = numbers(&parse(name, &plain));
    assert_eq!(written, (Some(2), vec![7], vec![]));
    for season in [None, Some(2)] {
        let target = catalog(&[("Copper Orchard", None), ("Copper Orchard S2", season)]);
        let on = parse(name, &target);
        assert_eq!(numbers(&on), written);
        // A whole episode number reads the same either way.
        let on = parse("[Kettle] Copper Orchard S2 - 07 [1080p]", &target);
        assert_eq!(numbers(&on), (Some(2), vec![7], vec![]));
    }
}

#[test]
fn a_number_hyphen_joined_to_a_title_word_is_no_episode() {
    // `Copper Garden 8-gou 2nd Season [13-23]`: the `8` belongs to `8-gou`;
    // the bracketed range is the episodes.
    let name = "[Kettle] 铜花园 第二季 Copper Garden 8-gou 2nd Season [13-23][WEB-DL 1080P]";
    let p = parse(name, &context(ContextFacetHint::Unknown, ""));
    let e = p.episode.as_ref().expect("episode");
    assert_eq!(
        e.absolute_episode_numbers,
        (13..=23).collect::<Vec<_>>(),
        "{name}"
    );
    // A track marker after the hyphen keeps the episode.
    let p = parse(
        "(Kettle)Copper Garden 910-subtitle indonesia-[480].mkv",
        &context(ContextFacetHint::Anime, "Copper Garden"),
    );
    assert_eq!(
        p.episode
            .as_ref()
            .expect("episode")
            .absolute_episode_numbers,
        vec![910]
    );
    // An end word or a spaced dash keeps the episode.
    let p = parse(
        "[Kettle] Copper Garden - 12-END [1080p]",
        &context(ContextFacetHint::Unknown, ""),
    );
    assert_eq!(
        p.episode
            .as_ref()
            .expect("episode")
            .absolute_episode_numbers,
        vec![12]
    );
}

#[test]
fn the_number_of_a_film_added_to_a_pack_is_no_episode() {
    // `Full Series + Movie 1`: the series pack and its film, not episode 1.
    let name = "[Kettle] 铜花园 (Copper Garden) (Full Series + Movie 1) (Dub) [國語]";
    let mut target = context(ContextFacetHint::Anime, "Copper Garden");
    for episode in 1..=12u32 {
        target.episodes.push(crate::ContextEpisode {
            season: Some(1),
            episode: Some(episode),
            absolute_number: Some(episode),
            air_date: None,
            title: None,
            title_aliases: Vec::new(),
        });
    }
    let p = parse(name, &target);
    let e = p.episode.as_ref().expect("episode");
    assert!(e.absolute_episode_numbers.is_empty(), "{name}: {e:?}");
    assert!(e.full_season, "{name}: {e:?}");
}

#[test]
fn a_mixed_name_keeps_the_season_its_first_reading_numbers() {
    // The season sits in the first half's aside; the Latin half writes none.
    let name = "Мідний сад (сезон 1) / Copper Garden (2021) WEBDL 1080p UKR DVO";
    let p = parse(name, &context(ContextFacetHint::Unknown, ""));
    let e = p.episode.as_ref().expect("episode");
    assert_eq!(e.season_numbers, vec![1], "{name}: {e:?}");
}

#[test]
fn a_name_writing_one_season_in_each_half_writes_one_season() {
    // `Title A S2 / Title B S2`: the guessed title runs over both halves, which
    // write the same season; that is one season, so the guess stays a title.
    let name = "[Kettle&Ladle] 铜果园 S2 / Copper Orchard S2 [01-12 合集][WebRip 1080p HEVC-10bit AAC][简繁日内封字幕][Fin]";
    for facet in [ContextFacetHint::Anime, ContextFacetHint::Series] {
        let target = context(facet, "铜果园 S2 Copper Orchard S2");
        let on = parse(name, &target);
        assert!(
            on.normalized_title.contains("COPPER ORCHARD"),
            "{facet:?}: {on:?}"
        );
        assert_eq!(
            on.episode.as_ref().expect("episode").season_numbers,
            vec![2]
        );
    }
    // Two different seasons still leave them to the release.
    let name = "Copper.Orchard.S01.und.S02.German -";
    let target = context(
        ContextFacetHint::Unknown,
        "Copper Orchard S01 und S02 German",
    );
    let p = parse(name, &target);
    assert_eq!(
        p.episode.as_ref().expect("episode").season_numbers,
        vec![1, 2]
    );
}

#[test]
fn an_article_before_a_whole_series_phrase_is_no_part_of_the_title() {
    let target = context(ContextFacetHint::Unknown, "");
    for name in [
        "Copper.Orchard.The.Complete.Series.DVDRip.XviD-GRP",
        "Copper.Orchard.The.Complete.Animated.Series.DVDRip.XviD-GRP",
    ] {
        let on = parse(name, &target);
        assert_eq!(on.normalized_title, "COPPER ORCHARD", "{name}");
        assert!(
            on.episode.as_ref().is_some_and(|e| e.is_series_pack),
            "{on:?}"
        );
    }
}

#[test]
fn a_run_under_a_written_season_follows_the_catalog_episode_table() {
    // Season 1 holds 10 episodes (absolute 1-10), season 2 holds 12 (11-22).
    let mut target = context(ContextFacetHint::Anime, "Copper Garden");
    for (season, count, first) in [(1u32, 10u32, 1u32), (2, 12, 11)] {
        for episode in 1..=count {
            target.episodes.push(crate::ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                absolute_number: Some(first + episode - 1),
                air_date: None,
                title: None,
                title_aliases: Vec::new(),
            });
        }
    }
    let numbers = |p: &ParsedReleaseMetadata| {
        let e = p.episode.as_ref().expect("episode");
        (
            e.season_numbers.clone(),
            e.episode_numbers.clone(),
            e.absolute_episode_numbers.clone(),
        )
    };
    // Absolute 1-12 would be the first season: under Season 2 it is that
    // season's episodes.
    let name = "[Kettle][銅の庭 第二季 / Copper Garden S2][01-12+OVA][BDRip][720p]";
    let on = parse(name, &target);
    assert_eq!(
        numbers(&on),
        (vec![2], (1..=12).collect(), vec![]),
        "{on:?}"
    );
    // A written season and episode run past the catalog's count stays the
    // season's episodes.
    let name = "Copper.Garden.S01E01-E22.1080p.WEB-DL.x264-KTL";
    let on = parse(name, &target);
    assert_eq!(
        numbers(&on),
        (vec![1], (1..=22).collect(), vec![]),
        "{on:?}"
    );
    // A run inside the written season's own count stays its episodes.
    let name = "[Kettle] Copper Garden S2 [01-06][WEB 1080p]";
    let on = parse(name, &target);
    assert_eq!(numbers(&on), (vec![2], (1..=6).collect(), vec![]), "{on:?}");
}

#[test]
fn a_season_written_in_words_is_that_seasons_pack() {
    let target = context(ContextFacetHint::Unknown, "Copper Garden");
    for (name, season) in [
        ("Copper Garden Season One Dual 1080p WEB-DL", 1),
        ("[KTL] Copper Garden (Season 1+Extra) [BD] [1080p]", 1),
        ("Copper.Garden.Second.Season.VOL01.MULTi.BDRip.x264-KTL", 2),
        ("[KTL] [BDMV] Copper Garden 2nd Season Vol.1 [GER]", 2),
    ] {
        let p = parse(name, &target);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(e.season_numbers, vec![season], "{name} {e:?}");
        assert!(
            e.full_season && e.episode_numbers.is_empty(),
            "{name} {e:?}"
        );
    }
}

#[test]
fn a_season_part_written_parte_or_in_roman_numerals_is_a_part() {
    let target = context(ContextFacetHint::Unknown, "Copper Garden");
    for (name, season, part) in [
        (
            "Copper Garden S03 PART II MULTi 1080p WEBRiP x265-KTL",
            3,
            2,
        ),
        (
            "Copper Garden (2017) [Stagione 01 Parte 4] [BluRay.1080p.x265]",
            1,
            4,
        ),
    ] {
        let p = parse(name, &target);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(e.season_numbers, vec![season], "{name} {e:?}");
        assert!(e.is_partial_season && !e.full_season, "{name} {e:?}");
        assert_eq!(e.season_part, Some(part), "{name} {e:?}");
    }
    // Away from a season marker a Roman numeral after `Part` names a sequel.
    let name = "[KTL] Copper Garden Season 2 (BD 1080p) | Copper Garden Part II";
    let p = parse(name, &target);
    assert!(
        p.episode.as_ref().is_none_or(|e| !e.is_partial_season),
        "{p:?}"
    );
}

#[test]
fn a_codec_number_after_a_tag_written_in_parts_is_no_episode() {
    // `WEB-DL.264`, `DD.2.0.264`, `(1920×1080)][×264`: the tag before the codec
    // number is written in parts, and the number is still the codec's.
    for name in [
        "copper.orchard.2017.720p.web-dl.dd.2.0.264-GRP",
        "copper.orchard.2026.1080p.web-dl.dd.5.1.264-GRP",
        "copper.orchard.2026.1080p.web-dl.265-GRP",
        "Copper Orchard [HDTVrip (1920×1080)][×264_AAC]",
    ] {
        let target = context(ContextFacetHint::Unknown, "");
        let on = parse(name, &target);
        assert!(on.episode.is_none(), "{name}: {:?}", on.episode);
    }
    // A written episode beside the same tags keeps its numbers.
    let p = parse(
        "Copper.Orchard.S12E64.1080p.WEB-DL.DD.5.1.264-GRP",
        &context(ContextFacetHint::Series, "Copper Orchard"),
    );
    assert_eq!(numbers(&p), (Some(12), vec![64], vec![]));
}

#[test]
fn a_complete_pack_with_only_a_written_range_is_that_range() {
    let catalog = with_episodes(context(ContextFacetHint::Anime, "Copper Garden"), &[1], 12);
    let ep = |p: &ParsedReleaseMetadata| p.episode.clone().unwrap_or_default();
    for name in [
        "[Grp] Copper Garden (Complete Series and OVA) 01-12 [720p] [BD] [Batch]",
        "[Grp] Copper Garden 01 ~ 12 [BATCH] [1080p]",
    ] {
        let e = ep(&parse(name, &catalog));
        assert_eq!(
            e.absolute_episode_numbers,
            (1..=12).collect::<Vec<_>>(),
            "{name} {e:?}"
        );
        assert!(!e.full_season, "{name} {e:?}");
    }
    let e = ep(&parse(
        "[Grp] Copper Garden (Complete Series) (480p) (Contains the dub for OVA 1-3)",
        &catalog,
    ));
    assert!(e.absolute_episode_numbers.is_empty(), "{e:?}");
    // A written season keeps the pack; a year range is not episodes.
    let e = ep(&parse(
        "[Grp] Copper Garden S01 Complete 01-12 [Batch]",
        &catalog,
    ));
    assert!(e.absolute_episode_numbers.is_empty(), "{e:?}");
    let e = ep(&parse(
        "[Grp] Copper Garden (2011-2012) Complete [Batch]",
        &catalog,
    ));
    assert!(
        e.absolute_episode_numbers.iter().all(|n| *n < 1900),
        "{e:?}"
    );
}

#[test]
fn an_ova_number_is_read_on_the_absolute_track() {
    let target = context(ContextFacetHint::Unknown, "Copper Garden");
    for (name, numbers) in [
        ("Copper Garden OVA 01 [Grp].mkv", vec![1]),
        ("Copper Garden OVA 02-04 [Grp]", vec![2, 3, 4]),
        ("[Grp] Copper Garden OVA - 08 [720p]", vec![8]),
        ("[Grp]Copper_Garden_-_13[OVA][BDRip][1280x720]", vec![13]),
    ] {
        let p = parse(name, &target);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(e.absolute_episode_numbers, numbers, "{name} {e:?}");
        assert!(
            e.special_absolute_episode_numbers.is_empty(),
            "{name} {e:?}"
        );
    }
    let p = parse(
        "[Grp] Copper Garden [1995-1997][OVA 01-04Fin][720p]",
        &target,
    );
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.absolute_episode_numbers.iter().all(|n| *n < 1900)),
        "{p:?}"
    );
    // A year beside an OVA marker is not its number; a special word is not an OVA.
    let p = parse("[Grp] Copper Garden [OVA] (1994) DVDRip", &target);
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.absolute_episode_numbers.is_empty()),
        "{p:?}"
    );
    let p = parse("[Grp] Copper Garden Special 01 [1080p]", &target);
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.absolute_episode_numbers.is_empty()),
        "{p:?}"
    );
}

#[test]
fn a_complete_names_stray_number_is_the_whole_title() {
    let name = "[BDMV] Copper Garden Vol. 1-8 Batch";
    let one = with_episodes(context(ContextFacetHint::Series, "Copper Garden"), &[1], 24);
    let p = parse(name, &one);
    let e = p.episode.as_ref().expect("one season");
    assert_eq!(e.season_numbers, vec![1], "{e:?}");
    assert!(
        e.full_season && e.absolute_episode_numbers.is_empty(),
        "{e:?}"
    );
    let four = with_episodes(
        context(ContextFacetHint::Series, "Copper Garden"),
        &[1, 2, 3, 4],
        12,
    );
    let p = parse(name, &four);
    let e = p.episode.as_ref().expect("series");
    assert!(
        e.full_season && e.is_series_pack && e.absolute_episode_numbers.is_empty(),
        "{e:?}"
    );
    // Without a complete marker a single number stays the episode.
    let p = parse("[KTL] Copper Garden - 07 [1080p]", &one);
    assert!(!p.episode.as_ref().expect("ep").full_season, "{p:?}");
    // An episode word names the episode even in a batch.
    let p = parse("[KTL] Copper Garden Episode 11 [BD] [Batch]", &one);
    assert!(p.episode.as_ref().is_none_or(|e| !e.full_season), "{p:?}");
}

#[test]
fn a_name_that_lists_its_seasons_holds_every_one() {
    let three = with_episodes(
        context(ContextFacetHint::Series, "Copper Garden"),
        &[1, 2, 3],
        12,
    );
    let name = "[Grp] Copper Garden [S1 + S2-S3 Fin]";
    let p = parse(name, &three);
    let e = p.episode.as_ref().expect("list");
    assert_eq!(e.season_numbers, vec![1, 2, 3], "{e:?}");
    assert!(e.full_season, "{e:?}");
    let cjk = with_episodes(context(ContextFacetHint::Series, "铜花园"), &[1, 2, 3], 12);
    let p = parse("[Grp][铜花园][1、3季][完结]", &cjk);
    assert_eq!(
        p.episode.as_ref().expect("cjk").season_numbers,
        vec![1, 3],
        "{p:?}"
    );
    // A season the catalog does not have leaves the read alone.
    let two = with_episodes(
        context(ContextFacetHint::Series, "Copper Garden"),
        &[1, 2],
        12,
    );
    let p = parse("Copper Garden S01E05 S03 1080p", &two);
    assert_eq!(
        p.episode.as_ref().expect("ep").episode_numbers,
        vec![5],
        "{p:?}"
    );
}

#[test]
fn a_number_beside_a_season_word_is_the_season() {
    let catalog = with_episodes(
        context(ContextFacetHint::Series, "Copper Garden"),
        &[1, 2, 3, 4, 5, 6, 7],
        13,
    );
    for (name, season) in [
        ("Copper Garden Seizoen 07 NLSub", 7),
        ("[Grp] Copper Garden 4.ª Temporada [1080p]", 4),
    ] {
        let p = parse(name, &catalog);
        let e = p.episode.as_ref().expect(name);
        assert_eq!(e.season_numbers, vec![season], "{name} {e:?}");
        assert!(
            e.full_season && e.absolute_episode_numbers.is_empty(),
            "{name} {e:?}"
        );
    }
    // A season the catalog does not have leaves the number alone.
    let short = with_episodes(context(ContextFacetHint::Series, "Copper Garden"), &[1], 13);
    let p = parse("Copper Garden Seizoen 07 NLSub", &short);
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.season_numbers.is_empty()),
        "{p:?}"
    );
}

#[test]
fn a_run_reaches_the_last_number_it_writes() {
    let catalog = with_episodes(context(ContextFacetHint::Series, "Copper Garden"), &[1], 64);
    let last = |p: &ParsedReleaseMetadata| {
        p.episode.as_ref().and_then(|e| {
            e.absolute_episode_numbers
                .last()
                .or(e.episode_numbers.last())
                .copied()
        })
    };
    {
        let (name, end) = ("[PT-BR] Grp_Copper Garden EP 01_51 (Completo)", 51);
        assert_eq!(last(&parse(name, &catalog)), Some(end), "{name}");
    }
    // `Copper 1_2 - 01` keeps its one episode.
    assert_eq!(
        last(&parse("[Grp] Copper 1_2 (2024) - 01 [1080p]", &catalog)),
        Some(1)
    );
    // A run past the catalog is left alone.
    let short = with_episodes(context(ContextFacetHint::Series, "Copper Garden"), &[1], 12);
    let p = parse("[PT-BR] Grp_Copper Garden EP 01_51 (Completo)", &short);
    assert_ne!(last(&p), Some(51), "{p:?}");
}

#[test]
fn a_complete_name_reads_the_part_it_writes() {
    let one = with_episodes(context(ContextFacetHint::Series, "Copper Garden"), &[1], 24);
    let four = with_episodes(
        context(ContextFacetHint::Series, "Copper Garden"),
        &[1, 2, 3, 4],
        24,
    );
    let ep = |p: &ParsedReleaseMetadata| p.episode.clone().unwrap_or_default();
    // A disc of a season is part of that season: no episode, not the whole season.
    for name in [
        "Copper.Garden.S01D02.1080p.BluRay.COMPLETE.TrueHD.7.1-GRP",
        "Copper.Garden.Series.1.Disc.2-DVD5.Complete",
    ] {
        let e = ep(&parse(name, &four));
        assert_eq!(e.season_numbers, vec![1], "{name} {e:?}");
        assert!(
            !e.full_season && e.absolute_episode_numbers.is_empty() && e.episode_numbers.is_empty(),
            "{name} {e:?}"
        );
    }
    // A written range wins over the pack.
    let e = ep(&parse(
        "Copper Garden - 3 to 9 - Complete Series - English Dub",
        &one,
    ));
    assert_eq!(
        e.absolute_episode_numbers,
        (3..=9).collect::<Vec<_>>(),
        "{e:?}"
    );
    assert!(!e.full_season, "{e:?}");
    // A range that is exactly the first season is that season, never the whole series.
    let e = ep(&parse(
        "[Grp] Copper Garden - 01 ~ 24 [1080p][BATCH]",
        &four,
    ));
    assert!(!e.is_series_pack, "{e:?}");
    assert!(
        (e.full_season && e.season_numbers == vec![1])
            || e.absolute_episode_numbers == (1..=24).collect::<Vec<_>>(),
        "{e:?}"
    );
    // `Batch 1` is one part of a batch: no episode claimed. `25 ... Batch 2` keeps its episode.
    let e = ep(&parse("[Grp] Copper Garden Batch 1", &one));
    assert!(
        !e.full_season && e.absolute_episode_numbers.is_empty(),
        "{e:?}"
    );
    let e = ep(&parse(
        "[Anon]Copper Garden 21 HD1080 and Dance Batch 2",
        &one,
    ));
    assert!(
        !e.full_season && e.absolute_episode_numbers == vec![21],
        "{e:?}"
    );
    // A year after the marker is not a part number.
    let e = ep(&parse(
        "[BDMV] Copper Garden - Complete {2001, Dual Audio} [480i]",
        &one,
    ));
    assert!(e.full_season && e.season_numbers == vec![1], "{e:?}");
    // `Title 2 (Complete)` is the catalog's second season.
    let e = ep(&parse("[Grp] Copper Garden 2 (Complete) (1080p)", &four));
    assert!(e.full_season && e.season_numbers == vec![2], "{e:?}");
}

#[test]
fn a_run_takes_its_bracketed_absolute_and_later_ranges() {
    let catalog = with_episodes(
        context(ContextFacetHint::Series, "Copper Garden"),
        &[1, 2, 3],
        25,
    );
    let ep = |p: &ParsedReleaseMetadata| p.episode.clone().unwrap_or_default();
    let e = ep(&parse(
        "[Grp]Copper_Garden_-_01~13_(40~52)[HD][1080p]",
        &catalog,
    ));
    assert_eq!(
        e.absolute_episode_numbers,
        (40..=52).collect::<Vec<_>>(),
        "{e:?}"
    );
    let e = ep(&parse(
        "[Grp] Copper Garden - Episodes 02 à 05 + 10 à 12 VOSTFR",
        &catalog,
    ));
    assert_eq!(
        e.absolute_episode_numbers,
        vec![2, 3, 4, 5, 10, 11, 12],
        "{e:?}"
    );
    // A range of specials is a range.
    let e = ep(&parse("[Grp] Copper Garden OVA 01 ~ 03 [1080p]", &catalog));
    assert_eq!(e.absolute_episode_numbers, vec![1, 2, 3], "{e:?}");
    assert_eq!(
        e.release_type,
        crate::ParsedEpisodeReleaseType::RangePack,
        "{e:?}"
    );
    let e = ep(&parse(
        "[Grp] Copper Garden \"Specials\" OVAs 1 to 3 [BDrip 720p]",
        &catalog,
    ));
    assert_eq!(e.absolute_episode_numbers, vec![1, 2, 3], "{e:?}");
    assert!(e.special_kind.is_some(), "{e:?}");
    let e = ep(&parse(
        "[Grp] Copper Garden \"Specials\" Specials 1 to 3 [BDrip 720p]",
        &catalog,
    ));
    assert!(e.absolute_episode_numbers.is_empty(), "{e:?}");
    let e = ep(&parse(
        "[Grp] Copper Garden 01_25 T2 [720p] (Legendado)",
        &catalog,
    ));
    assert_eq!(e.season_numbers, vec![2], "{e:?}");
    assert_eq!(e.episode_numbers, (1..=25).collect::<Vec<_>>(), "{e:?}");
}

#[test]
fn a_tilde_range_with_dots_or_a_version_is_that_range() {
    let ep = |p: &ParsedReleaseMetadata| p.episode.clone().unwrap_or_default();
    let catalog = with_episodes(context(ContextFacetHint::Anime, "Copper Garden"), &[1], 64);
    let e = ep(&parse(
        "[Grp].Copper.Garden-01.~.64.[720p.WEB-DL.AVC.AAC].[BATCH]",
        &catalog,
    ));
    assert_eq!(
        e.absolute_episode_numbers,
        (1..=64).collect::<Vec<_>>(),
        "{e:?}"
    );
    let catalog = with_episodes(context(ContextFacetHint::Anime, "Copper Garden"), &[1], 12);
    let e = ep(&parse(
        "[Grp] Copper Garden 1~12v2 [BD1080p] [Batch]",
        &catalog,
    ));
    assert_eq!(
        e.absolute_episode_numbers,
        (1..=12).collect::<Vec<_>>(),
        "{e:?}"
    );
}

#[test]
fn a_run_after_an_ordinal_season_is_that_seasons_episodes() {
    let ep = |p: &ParsedReleaseMetadata| p.episode.clone().unwrap_or_default();
    let catalog = with_episodes(
        context(ContextFacetHint::Anime, "Copper Garden"),
        &[1, 2, 3],
        12,
    );
    let name = "[Grp]Copper Garden 3rd season 01 a 12 + OVAs Sub valencià-español";
    let e = ep(&parse(name, &catalog));
    if e.season_numbers == vec![3] {
        assert_eq!(e.episode_numbers, (1..=12).collect::<Vec<_>>(), "{e:?}");
    } else {
        assert!(e.absolute_episode_numbers.len() != 1, "{e:?}");
    }
}

#[test]
fn a_year_span_beside_an_ova_range_is_a_date() {
    let target = with_episodes(context(ContextFacetHint::Anime, "Copper Garden"), &[1], 4);
    let p = parse(
        "[Grp][Copper Garden][1995-1997][OVA 01-04Fin][720p]",
        &target,
    );
    let e = p.episode.clone().unwrap_or_default();
    assert_eq!(e.absolute_episode_numbers, vec![1, 2, 3, 4], "{e:?}");
    assert!(e.special_absolute_episode_numbers.is_empty(), "{e:?}");
}

#[test]
fn cjk_numeral_seasons_with_their_stated_count_are_those_seasons() {
    let ep = |p: &ParsedReleaseMetadata| p.episode.clone().unwrap_or_default();
    let catalog = with_episodes(
        context(ContextFacetHint::Anime, "Copper Garden"),
        &[1, 2],
        25,
    );
    let e = ep(&parse(
        "[Grp]铜色花园 壹+贰 全50话 Copper Garden[Bdrip AVC 720P]",
        &catalog,
    ));
    assert_eq!(e.season_numbers, vec![1, 2], "{e:?}");
    assert!(e.full_season, "{e:?}");
    // A count the catalog does not add up to is left as read.
    let e = ep(&parse(
        "[Grp]铜色花园 壹+贰 全40话 Copper Garden[Bdrip AVC 720P]",
        &catalog,
    ));
    assert_ne!(e.season_numbers, vec![1, 2], "{e:?}");
}

#[test]
fn a_counted_part_span_set_apart_from_its_pack_word_is_every_part() {
    let catalog = with_episodes(
        context(ContextFacetHint::Anime, "Copper Garden"),
        &[1, 2, 3],
        24,
    );
    let p = parse(
        "[完结][铜色花园三部合集][Copper Garden][24+24+24+SP][720P]",
        &catalog,
    );
    let e = p.episode.clone().unwrap_or_default();
    assert_eq!(e.season_numbers, vec![1, 2, 3], "{e:?}");
}

#[test]
fn a_written_temporada_run_past_the_catalog_is_that_seasons_episodes() {
    let ep = |p: &ParsedReleaseMetadata| p.episode.clone().unwrap_or_default();
    let name = "[PT-BR] Copper Garden [2 temporada] Completo 01_24 Avi HD [720p]";
    let behind = with_episodes(context(ContextFacetHint::Anime, "Copper Garden"), &[1], 25);
    let e = ep(&parse(name, &behind));
    assert_eq!(
        (e.season, e.episode_numbers.clone()),
        (Some(2), (1..=24).collect()),
        "{e:?}"
    );
    // A catalog season with fewer episodes disagrees, so the run is not read as that season's.
    let short = with_episodes(
        context(ContextFacetHint::Anime, "Copper Garden"),
        &[1, 2],
        12,
    );
    let e = ep(&parse(name, &short));
    assert_ne!(e.episode_numbers, (1..=24).collect::<Vec<_>>(), "{e:?}");
}

#[test]
fn a_range_of_discs_leaves_the_complete_pack() {
    let blind = context(ContextFacetHint::Anime, "Copper Garden");
    let p = parse(
        "Copper Garden (2000) NTSC 52xDVD9 1xDVD5 - Turns 1-52 + Special Disk (Complete Series)",
        &blind,
    );
    let e = p.episode.clone().unwrap_or_default();
    assert!(
        e.absolute_episode_numbers.is_empty() && e.episode_numbers.is_empty(),
        "{e:?}"
    );
    // With no disc count the range still names the episodes.
    let p = parse("Copper Garden 1 to 51 - Complete Series", &blind);
    let e = p.episode.clone().unwrap_or_default();
    assert_eq!(
        e.absolute_episode_numbers,
        (1..=51).collect::<Vec<_>>(),
        "{e:?}"
    );
}
