//! Bilingual titles, the Russian release group and settled readings on the
//! convention path. Synthetic names only.

use crate::{
    ContextFacetHint, ContextTitle, ParsedReleaseMetadata, ReleaseParseContext,
    analyze_release_for_target,
};
use chrono::NaiveDate;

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

fn parse_with(name: &str, target: &ReleaseParseContext) -> ParsedReleaseMetadata {
    analyze_release_for_target(name, target)
        .best_candidate()
        .expect("candidate")
        .projected
        .clone()
}

fn parse(name: &str) -> ParsedReleaseMetadata {
    parse_with(name, &context(ContextFacetHint::Unknown, ""))
}

fn title(p: &ParsedReleaseMetadata) -> String {
    p.normalized_title.to_lowercase()
}

fn variants(p: &ParsedReleaseMetadata) -> Vec<String> {
    p.normalized_title_variants
        .iter()
        .map(|v| v.to_lowercase())
        .collect()
}

fn absolute(p: &ParsedReleaseMetadata) -> Vec<u32> {
    p.episode
        .as_ref()
        .map(|e| e.absolute_episode_numbers.clone())
        .unwrap_or_default()
}

fn asserts_numbering(p: &ParsedReleaseMetadata) -> bool {
    p.episode.as_ref().is_some_and(|e| {
        e.season.is_some()
            || !e.season_numbers.is_empty()
            || !e.episode_numbers.is_empty()
            || !e.absolute_episode_numbers.is_empty()
            || e.air_date.is_some()
    })
}

// ------------------------------------------------------------ bilingual titles

#[test]
fn russian_slash_title_keeps_the_latin_title_and_the_cyrillic_variant() {
    let p = parse("Медный сад / Copper Garden [S01] (2021) WEB-DL 1080p");
    assert_eq!(title(&p), "copper garden");
    assert!(
        variants(&p).iter().any(|v| v == "медный сад"),
        "{:?}",
        variants(&p)
    );
}

#[test]
fn russian_pipe_titles_keep_the_first_title() {
    let p = parse("Медный сад | Copper Garden | Kupari Puutarha [S01] (2021) WEB-DL 1080p");
    assert_eq!(title(&p), "медный сад");
    assert!(
        variants(&p).iter().any(|v| v == "copper garden"),
        "{:?}",
        variants(&p)
    );
}

#[test]
fn russian_title_ends_at_the_first_square_bracket() {
    let p = parse("Медный сад [эфир от 14.07] (2021) WEB-DL 1080p");
    assert_eq!(title(&p), "медный сад");
}

#[test]
fn cjk_slash_title_keeps_the_first_title() {
    let p = parse("[Kettle] 銅の庭 / Dou no Niwa - 05 [1080p][WEB-DL]");
    assert_eq!(title(&p), "銅の庭");
    assert!(
        variants(&p).iter().any(|v| v == "dou no niwa"),
        "{:?}",
        variants(&p)
    );
}

#[test]
fn cjk_season_tail_is_not_part_of_the_title() {
    let p = parse("[Kettle] 銅の庭 第二季 / Dou no Niwa 2nd Season - 05 [1080p]");
    assert_eq!(title(&p), "銅の庭");
}

#[test]
fn cjk_punctuation_inside_a_title_separates_words() {
    let p = parse("[Kettle] 請穿上、銅庭同學 - 05 [1080p]");
    assert_eq!(title(&p), "請穿上 銅庭同學");
}

#[test]
fn cjk_lenticular_group_ahead_of_the_title_is_not_the_title() {
    let p = parse("【銅庭字幕組】[銅の庭 / Dou no Niwa][05][1080p]");
    assert_eq!(title(&p), "銅の庭");
}

#[test]
fn cjk_native_title_followed_by_romaji_splits() {
    let p = parse("[Kettle] 銅の庭 Dou no Niwa - 05 [1080p]");
    assert_eq!(title(&p), "銅の庭");
    assert!(
        variants(&p).iter().any(|v| v == "dou no niwa"),
        "{:?}",
        variants(&p)
    );
    // Romaji followed by its native title stays one title.
    let p = parse("[Kettle] Dou no Niwa 銅の庭 - 05 [1080p]");
    assert_eq!(title(&p), "dou no niwa 銅の庭");
}

// ------------------------------------------------------------ Russian release group

#[test]
fn russian_release_group_is_never_a_resolution_or_a_voice_tag() {
    let p = parse("Медный сад [S01] (2021) WEB-DL 1080p | P");
    assert_eq!(p.release_group, None);
    let p = parse("Медный сад [S01] (2021) WEBRip 720p by Kettle | P");
    assert_eq!(p.release_group.as_deref(), Some("Kettle"));
    let p = parse("Медный сад [01x01-07 из 24] (2022) WEBRip 1080p by Kettle| L | Brass");
    assert_eq!(p.release_group.as_deref(), Some("Kettle"));
}

// ------------------------------------------------------------ release-group word classes

#[test]
fn russian_ot_credit_is_the_release_group() {
    let p = parse("Медный сад [S01] (2021) WEB-DL 1080p от Kettle | P");
    assert_eq!(p.release_group.as_deref(), Some("Kettle"));
    let p = parse("Медный сад [S01] (2021) WEB-DLRip 1080p от Copper-Kettle");
    assert_eq!(p.release_group.as_deref(), Some("Copper-Kettle"));
}

#[test]
fn no_group_words_mean_no_group() {
    let p = parse("Copper.Garden.S01E05.1080p.WEB-DL.x264-NoGroup");
    assert_eq!(p.release_group, None);
    let p = parse("Copper.Garden.S01E05.1080p.WEB-DL.x264-NOGRP");
    assert_eq!(p.release_group, None);
}

#[test]
fn tag_and_broadcast_words_are_never_the_group() {
    let p = parse("[BDMV] Copper Garden Vol.1 [1080p]");
    assert_ne!(p.release_group.as_deref(), Some("BDMV"));
    let p = parse("[初] 銅の庭 第05話 [1080p]");
    assert_ne!(p.release_group.as_deref(), Some("初"));
    let p = parse("Copper.Garden.S01E05.1080p.WEB-DL.x264-60FPS");
    assert_ne!(p.release_group.as_deref(), Some("60FPS"));
}

// ------------------------------------------------------------ Stack H groups

fn group_of(name: &str) -> Option<String> {
    parse(name).release_group
}

#[test]
fn a_date_bracket_or_language_list_is_not_the_group() {
    assert_ne!(
        group_of("[2022.01.31] Copper Garden - 03 [1080p]").as_deref(),
        Some("2022.01.31")
    );
    assert_ne!(
        group_of("Copper.Garden.S01E01.1080p.WEB.H264.Sub.ITA-ENG").as_deref(),
        Some("ENG")
    );
}

#[test]
fn a_leading_full_width_or_credit_bracket_names_the_group() {
    assert_eq!(
        group_of("【铜壶字幕组】★07月新番★[铜之庭 / Copper Garden][03][1080p][简体]").as_deref(),
        Some("铜壶字幕组")
    );
    assert_eq!(
        group_of("[Kettle-Raws x Brass] Copper Garden 03 [1080p]").as_deref(),
        Some("Kettle-Raws x Brass")
    );
    assert_eq!(
        group_of("[Kettle-Raws x kettle.io] Copper Garden - 03 [WEB-DL][1080p]").as_deref(),
        Some("Kettle-Raws")
    );
    assert_eq!(
        group_of("[Kettle + brass0099] Copper Garden - 01 (v2)").as_deref(),
        Some("Kettle + brass0099")
    );
}

#[test]
fn a_leading_group_reads_its_ampersand_as_and() {
    // '&' inside a leading group does not cut it; it reads as `and`.
    assert_eq!(
        group_of("[Kettle&Brass] Copper Garden - 12 [WebRip 1080p]").as_deref(),
        Some("Kettle and Brass")
    );
    assert_eq!(
        group_of("[铜壶合成&二次壓制][Copper Garden][03][1080p]").as_deref(),
        Some("铜壶合成 and 二次壓制")
    );
}

#[test]
fn a_russian_by_credit_ends_at_the_pipe() {
    let p = parse("Медный сад (2021) WEB-DL 1080p by Kettle|D");
    assert_eq!(p.release_group.as_deref(), Some("Kettle"));
}

// ------------------------------------------------------------ D1 range guards

#[test]
fn a_span_of_two_years_is_not_an_episode_range() {
    let p = parse("Медный кубок. Финал 2024-2025 (2025) WEB-DL 1080p");
    assert!(absolute(&p).is_empty(), "{:?}", p.episode);
}

#[test]
fn a_bracketed_year_span_ends_the_title() {
    let p = parse(
        "[Kettle] The Copper Garden (2021-2022) (Season 1 | Part 01+Part 02) [BDRip] [1080p]",
    );
    assert_eq!(title(&p), "the copper garden");
    assert!(absolute(&p).is_empty(), "{:?}", p.episode);
}

#[test]
fn a_bracketed_day_month_is_not_an_episode_range() {
    let p = parse("Copper.Cup.[06.08].1080p.WEB");
    assert!(absolute(&p).is_empty(), "{:?}", p.episode);
}

#[test]
fn an_absurd_span_is_not_an_episode_range() {
    let p = parse("Медный кубок 2025-20256 (2025) WEB-DL 1080p");
    assert!(absolute(&p).is_empty(), "{:?}", p.episode);
}

#[test]
fn a_number_after_a_word_is_not_a_fused_season_and_episode_in_russian_names() {
    let p = parse("Медный кубок. Copper Night 251: Иванов vs Петров (2025) WEB-DL 1080p");
    let e = p.episode.as_ref();
    assert!(
        !e.is_some_and(|e| e.season == Some(2) && e.episode_numbers == [51]),
        "{e:?}"
    );
}

// ------------------------------------------------------------ D2 regional languages

#[test]
fn regional_language_tags_name_the_regional_variant() {
    let p = parse("Copper.Garden.S01E02.LATINO.1080p.WEB-DL-KTL");
    assert_eq!(p.languages_audio, ["spa-419"]);
    let p = parse("Copper.Garden.S01E02.SPANISH.LATINO.1080p.WEB-DL-KTL");
    assert_eq!(p.languages_audio, ["spa-419"]);
    let p = parse("Copper.Garden.S01E02.CASTELLANO.1080p.WEB-DL-KTL");
    assert_eq!(p.languages_audio, ["spa"]);
    let p = parse("Copper.Garden.S01E02.1080p.WEB-DL.Dubbed.pt-BR.AAC");
    assert_eq!(p.languages_audio, ["por-BR"]);
    let p = parse("Copper.Garden.S01E02.VFQ.1080p.WEB.H264-KTL");
    assert_eq!(p.languages_audio, ["fra-CA"]);
    let p = parse("Copper.Garden.S01E02.MULTi.VF2.1080p.WEB.H264-KTL");
    let mut audio = p.languages_audio.clone();
    audio.sort();
    assert_eq!(audio, ["fra", "fra-CA"]);
}

#[test]
fn a_regional_subtitle_tag_is_not_an_audio_language() {
    let p = parse("[Kettle] Copper Garden - 05 [1080p] [Sub Español Latino]");
    assert!(
        !p.languages_audio.iter().any(|code| code.starts_with("spa")),
        "{:?}",
        p.languages_audio
    );
}

// ------------------------------------------------------------ D3 Russian dated episodes

#[test]
fn russian_day_month_takes_the_bracketed_year() {
    let p = parse("Медный вечер [эфир от 27.09] (2020) WEBRip 1080p");
    assert_eq!(
        p.episode.as_ref().and_then(|e| e.air_date),
        NaiveDate::from_ymd_opt(2020, 9, 27)
    );
    let p = parse("Медный вечер. [Эфир 04.12] (2015) WEB-DL 720p");
    assert_eq!(
        p.episode.as_ref().and_then(|e| e.air_date),
        NaiveDate::from_ymd_opt(2015, 12, 4)
    );
}

#[test]
fn russian_day_month_without_a_single_year_has_no_date() {
    let p = parse("Медный вечер [эфир от 27.09] (2020-2021) WEBRip 1080p");
    assert_eq!(p.episode.as_ref().and_then(|e| e.air_date), None);
}

// ------------------------------------------------------------ D4 season lists

#[test]
fn two_bare_seasons_are_a_range_and_three_are_a_list() {
    let p = parse("Copper.Garden.2016.S01.S03.1080p.WEB-DL.DDP5.1.H.264-KTL");
    assert_eq!(
        p.episode.as_ref().map(|e| e.season_numbers.clone()),
        Some(vec![1, 2, 3])
    );
    assert_eq!(p.episode.as_ref().map(|e| e.is_series_pack), Some(true));
    let p = parse("Copper.Garden.S01.S03.S05.1080p.WEB-DL.H.264-KTL");
    assert_eq!(
        p.episode.as_ref().map(|e| e.season_numbers.clone()),
        Some(vec![1, 3, 5])
    );
}

// ------------------------------------------------------------ D5 bare trailing numbers

#[test]
fn a_written_range_and_the_dash_shape_stay_numbering_on_a_series() {
    let series = context(ContextFacetHint::Series, "Copper Garden");
    // A bare written range is a pack of those episodes under a series target.
    assert!(asserts_numbering(&parse_with(
        "[Kettle] Copper Garden 01-05 [1080p]",
        &series
    )));
    // The dash shape and an episode word stay episodes.
    assert_eq!(
        absolute(&parse_with("[Kettle] Copper Garden - 03 [1080p]", &series)),
        [3]
    );
    assert_eq!(
        absolute(&parse_with(
            "[Kettle] Copper Garden - Episode 03 [1080p]",
            &series
        )),
        [3]
    );
    // An anime match keeps the bare number.
    let anime = context(ContextFacetHint::Anime, "Copper Garden");
    assert_eq!(
        absolute(&parse_with("[Kettle] Copper Garden 03", &anime)),
        [3]
    );
}

#[test]
fn star_delimited_fields_and_fused_range_markers_read_as_episodes() {
    let p = parse("銅庭字幕組★銅の庭 Dou no Niwa★07★1920x1080★AVC AAC MP4★繁體中文");
    assert_eq!(absolute(&p), [7]);
    let p = parse("銅庭字幕組★銅の庭 Dou no Niwa★01~12_完★1920x1080★AVC AAC MP4★繁體中文");
    assert_eq!(absolute(&p), (1..=12).collect::<Vec<_>>());
    let p = parse("[銅庭字幕組] 銅の庭/Dou no Niwa (01-12Fin WEBRIP 720p AVC AAC MP4 繁中)");
    assert_eq!(absolute(&p), (1..=12).collect::<Vec<_>>());
    let p = parse(
        "[銅庭-Raws][銅の庭/Dou no Niwa][05-08TV][BOX2][1080P][BDRip][HEVC-10bit][FLAC][MKV]",
    );
    assert_eq!(absolute(&p), [5, 6, 7, 8]);
}

// ------------------------------------------------------------ English title words

fn languages(p: &ParsedReleaseMetadata) -> Vec<String> {
    let mut all: Vec<String> = p
        .languages_audio
        .iter()
        .chain(&p.languages_subtitles)
        .cloned()
        .collect();
    all.sort();
    all.dedup();
    all
}

fn episode(p: &ParsedReleaseMetadata) -> (Option<u32>, Vec<u32>) {
    p.episode
        .as_ref()
        .map(|e| (e.season, e.episode_numbers.clone()))
        .unwrap_or_default()
}

#[test]
fn tag_words_before_the_first_marker_stay_in_the_title() {
    let p = parse("Copper.Kettle.CA.S03E04.720p.HDTV.x264-GRP");
    assert_eq!(title(&p), "copper kettle ca");
    assert_eq!(episode(&p), (Some(3), vec![4]));
    let p = parse("Amazon.Copper.Garden.S01E02.720p.HDTV.x264-GRP");
    assert_eq!(title(&p), "amazon copper garden");
    let p = parse("Copper.French.Kettle.S01E01.720p.HDTV.x264-GRP");
    assert_eq!(title(&p), "copper french kettle");
    assert!(languages(&p).is_empty(), "{:?}", languages(&p));
    let p = parse("21st.Copper.Kettle.2008.1080p.BluRay.x264-GRP");
    assert_eq!(title(&p), "21st copper kettle");
    let p = parse("303.Copper.Kettles.1961.1080p.BluRay.x264-GRP");
    assert_eq!(title(&p), "303 copper kettles");
    assert_eq!(p.year, Some(1961));
}

#[test]
fn an_upper_case_language_tag_after_the_title_is_still_a_language() {
    let p = parse("Copper.Kettle.GERMAN.DOKU.720p.HDTV.x264-GRP");
    assert_eq!(title(&p), "copper kettle");
    assert_eq!(languages(&p), ["deu"]);
    let p = parse("Copper.Kettle.S01E01.German.Doku.720p.HDTV.x264-GRP");
    assert_eq!(title(&p), "copper kettle");
    assert_eq!(languages(&p), ["deu"]);
}

#[test]
fn bare_resolution_numbers_inside_a_title_are_title_words() {
    let p = parse("Copper.360.S01E03.720p.HDTV.x264-GRP");
    assert_eq!(title(&p), "copper 360");
    assert_eq!(p.quality.as_deref(), Some("720p"));
}

#[test]
fn adjacent_language_codes_and_audio_tags_read_as_languages() {
    let p = parse("Copper.Kettle.2013.Spa.Eng.1080p.BluRay.x264-GRP");
    assert_eq!(languages(&p), ["eng", "spa"]);
    let p = parse("Copper.Kettle.2021.PL.DUAL.1080p.WEB-DL.x264-GRP");
    assert_eq!(languages(&p), ["pol"]);
    let p = parse("Copper.Kettle.S01E01.GERMAN.ANiME.DL.720p.WEB.x264-GRP");
    assert_eq!(languages(&p), ["deu"]);
}

#[test]
fn tag_words_after_bare_numbering_or_before_season_stay_tags() {
    let p = parse("[Grp] Copper Garden 09 Sub espanol");
    assert_eq!(title(&p), "copper garden");
    let p = parse("[Grp] Copper Garden 2nd Season - 06 [1080p]");
    assert_eq!(title(&p), "copper garden");
    assert_eq!(episode(&p), (Some(2), vec![6]));
    let p = parse("Copper.Garden.Hindi.S01.1080p.WEB-DL.x264-GRP");
    assert_eq!(title(&p), "copper garden");
    assert_eq!(languages(&p), ["hin"]);
    let p = parse("Copper Garden vostfr LD");
    assert_eq!(title(&p), "copper garden");
}

#[test]
fn a_subtitle_marker_before_a_code_pair_names_subtitles() {
    let p = parse("Copper Garden (1978) DVDRip SUB (Rus, Eng)");
    assert!(p.languages_audio.is_empty(), "{:?}", p.languages_audio);
}

// ------------------------------------------------------------ tag rules

#[test]
fn stacked_fix_tokens_and_capital_real_add_revisions() {
    assert_eq!(
        parse("Copper.Kettle.S01E01.REPACK.PROPER.720p.HDTV.x264-GRP").revision,
        2
    );
    assert_eq!(
        parse("Copper.Kettle.S18E16.REAL.PROPER.720p.HDTV.x264-GRP").revision,
        2
    );
    assert_eq!(
        parse("Copper.Kettle.S02E05.REAL.720p.HDTV.x264-GRP").revision,
        1
    );
    let p = parse("THE.REAL.KETTLE.S01E01.720p.WEB.h264-GRP");
    assert_eq!(title(&p), "the real kettle");
    assert_eq!(p.revision, 0);
}

#[test]
fn pt_br_without_a_dub_word_is_a_subtitle_in_a_fansub_name() {
    let p = parse("[Grp] Copper Garden - 05 [1080p][PT-BR]");
    assert!(p.languages_audio.is_empty(), "{:?}", p.languages_audio);
    assert_eq!(p.languages_subtitles, ["por-BR"]);
    let p = parse("[Grp] Copper Garden - 05 [PT-BR][DUAL][1080p]");
    assert!(!p.languages_audio.is_empty());
}

#[test]
fn a_language_joined_by_and_before_subbed_keeps_its_audio() {
    let p = parse("[Grp] Copper Garden (2012) - English & Korean Subbed [DVD-RIP][480p]");
    assert_eq!(p.languages_audio, ["eng"]);
}

#[test]
fn limited_as_a_tag_ends_the_title_and_as_a_word_stays() {
    let p = parse("Copper.Kettle.Garden.LIMITED.MULTi.1080p.BluRay.x264-GRP");
    assert_eq!(title(&p), "copper kettle garden");
    let p = parse("Copper.Kettle.2003.LiMiTED.DVDRip.XviD-GRP");
    assert_eq!(title(&p), "copper kettle");
    let p = parse("The.Copper.Limited.Express.S01E01.720p.WEB.h264-GRP");
    assert_eq!(title(&p), "the copper limited express");
}

#[test]
fn dtv_is_the_tv_source_where_it_ends_the_tag_region() {
    let p = parse("Copper.Kettle.GERMAN.DOKU.WS.dTV.XviD-GRP");
    assert_eq!(p.source, Some(crate::ReleaseSource::Hdtv));
}

// ------------------------------------------------------------ season and episode readings

fn season_episode(p: &ParsedReleaseMetadata) -> (Option<u32>, Vec<u32>) {
    p.episode
        .as_ref()
        .map(|e| (e.season, e.episode_numbers.clone()))
        .unwrap_or_default()
}

#[test]
fn a_season_phrase_before_an_episode_number_is_one_episode() {
    let p = parse("[Grp] Copper Garden 2nd Season - 18 [1080p]");
    assert_eq!(season_episode(&p), (Some(2), vec![18]));
    let p = parse("[Grp] 铜花园 第二季 / Copper Garden S2 [06][1080p]");
    assert_eq!(season_episode(&p), (Some(2), vec![6]));
    // After a part or cour phrase the number counts from that cour.
    let p = parse("[Grp] Copper Garden Season 2 Part 2 - 18 [1080p]");
    assert_eq!(season_episode(&p), (Some(2), vec![18]));
    assert_eq!(p.episode.as_ref().and_then(|e| e.season_part), Some(2));
}

#[test]
fn a_running_total_after_the_episode_is_not_a_range() {
    let p = parse("[Grp][铜花园 第四季 / Copper Garden S4][01(73)][1080p]");
    assert_eq!(season_episode(&p), (Some(4), vec![1]));
}

#[test]
fn a_written_season_beats_the_absolute_reading_with_catalog_context() {
    let p = parse_with(
        "[Grp] 铜花园 第三季 - 14 [1080p]",
        &context(ContextFacetHint::Anime, "Copper Garden"),
    );
    assert_eq!(season_episode(&p), (Some(3), vec![14]));
}

#[test]
fn an_unseasoned_episode_label_is_absolute_under_an_anime_catalog() {
    let p = parse_with(
        "[Grp] Copper Garden EP11 [1080p]",
        &context(ContextFacetHint::Anime, "Copper Garden"),
    );
    assert_eq!(absolute(&p), [11]);
}

#[test]
fn a_bare_four_digit_number_is_never_season_and_episode() {
    let p = parse("Copper_Garden_1177_[1080p].mkv");
    assert_ne!(season_episode(&p), (Some(11), vec![77]));
}

#[test]
fn a_crc_alone_in_a_bracket_is_not_an_episode() {
    let p = parse("[Grp] Copper Garden - 40 [E4E14031]");
    assert_eq!(absolute(&p), [40]);
}

#[test]
fn a_bracketed_language_on_a_fansub_name_is_an_audio_language() {
    let p = parse("[Grp] Copper Garden - 17 [Dutch]");
    assert!(!p.languages_audio.is_empty());
}

#[test]
fn a_season_episode_reading_keeps_its_year_and_the_common_shapes() {
    let p = parse("[Grp-Raws] Copper Garden Season 3 (2019) - 09 (NHKG 1280x720 x264 AAC).mp4");
    assert_eq!(episode(&p), (Some(3), vec![9]));
    assert_eq!(p.year, Some(2019));
    let p = parse("铜花园 copper garden 2022 S01 E03 WEBDL 720p");
    assert_eq!(episode(&p).1, vec![3]);
    let p = parse("[Grp] 铜花园 Copper Garden S1-S7+OVA+Movie BDRip 1080p MKV");
    assert_ne!(
        p.episode.as_ref().map(|e| e.season_numbers.clone()),
        Some(vec![1])
    );
    let p = parse(
        "[S1.O.F.S x FLsub][铜花园 THE MOVIE -出会いのキセキ！/Copper Garden][Webrip][CHS/CHT]",
    );
    assert!(
        p.episode
            .as_ref()
            .is_none_or(|e| e.season_numbers.is_empty()),
        "{:?}",
        p.episode
    );
    let p = parse(
        "[Grp] Copper Garden Season 1 (COMPLETE) [Dual Audio] (BD 1080p) - 铜花园 S01 (VOSTFR)",
    );
    assert_eq!(title(&p), "copper garden");
}

#[test]
fn a_season_pack_reading_leaves_a_range_field_to_the_general_reading() {
    let p = parse(
        "[Grp][铜花园 第一季/Copper Garden S1][01-13TV全集+特典映像][1080P][BDRip](铜花园 S1)",
    );
    assert_eq!(episode(&p), (Some(1), (1..=13).collect::<Vec<u32>>()));
    let p = parse(
        "[Grp] Copper Garden Season 2 (S02) (BD Remux 1080p) [Dual Audio] | Copper Garden 2nd Season | 铜花园 第2期",
    );
    assert_eq!(
        p.episode.as_ref().map(|e| e.season_numbers.clone()),
        Some(vec![2])
    );
}

#[test]
fn a_language_before_the_year_of_a_dotted_name_is_the_language() {
    let p = parse("Copper.Kettle.German.2011.DVDRiP.XviD-GRP");
    assert_eq!(title(&p), "copper kettle");
}

#[test]
fn a_dub_tag_names_the_audio_language() {
    let p = parse(
        "[Grp] 铜花园（泰配版） / Copper Garden (Thai version) - 09 (1920x1080 HEVC AAC MKV)",
    );
    assert!(
        p.languages_audio.iter().any(|l| l == "tha"),
        "{:?}",
        p.languages_audio
    );
    let p = parse("[Grp] Copper Garden / 銅花園 [中文配音] - 03 [1080P][WEB-DL][CHT]");
    assert!(
        p.languages_audio.iter().any(|l| l == "zho"),
        "{:?}",
        p.languages_audio
    );
}

#[test]
fn a_dotted_title_keeps_its_last_word_before_the_anchor() {
    assert_eq!(
        title(&parse("Copper.Garden.Chinese.S01E08.1080p.WEB.H264-GRP")),
        "copper garden chinese"
    );
    assert_eq!(
        title(&parse("The.417.2022.1080p.BluRay.x264-GRP")),
        "the 417"
    );
    assert_eq!(
        title(&parse("Copper.Garden.Part.Two.2024.1080p.BluRay.x264-GRP")),
        "copper garden part two"
    );
}

#[test]
fn head_tag_and_second_group_brackets_are_not_the_title() {
    let p = parse("[Grp][国漫][铜花园][Copper Garden][2024][17][1080P]");
    assert_ne!(title(&p), "国漫");
    let p = parse("[搬運][ANi] Copper Garden / 銅花園 - 12 [1080P][WEB-DL]");
    assert_eq!(title(&p), "copper garden");
}

// ------------------------------------------------------------ title regions

fn segments(name: &str) -> Vec<String> {
    {
        analyze_release_for_target(name, &context(ContextFacetHint::Unknown, ""))
            .best_candidate()
            .expect("candidate")
            .title_segments
            .iter()
            .map(|s| s.raw.to_lowercase())
            .collect()
    }
}

#[test]
fn each_slash_separated_title_is_its_own_segment() {
    let s = segments("Медный сад / Copper Garden / Mednyy Sad [01-12 из 12] (2021) WEB-DL 1080p");
    assert!(s.iter().any(|v| v == "медный сад"), "{s:?}");
    assert!(s.iter().any(|v| v == "copper garden"), "{s:?}");
    assert!(s.iter().all(|v| !v.contains('/')), "{s:?}");
}

#[test]
fn a_bracketed_episode_range_is_never_part_of_a_title() {
    let s = segments("Медный сад [01-08 из 12] (2021) WEB-DL 1080p");
    assert!(s.iter().any(|v| v == "медный сад"), "{s:?}");
    assert!(
        s.iter().all(|v| !v.chars().any(|c| c.is_ascii_digit())),
        "{s:?}"
    );
}

#[test]
fn a_change_of_script_splits_the_title_region() {
    let s = segments("[Group] 銅の庭 Copper Garden - 05 [1080p]");
    assert!(s.iter().any(|v| v == "銅の庭"), "{s:?}");
    assert!(s.iter().any(|v| v == "copper garden"), "{s:?}");
}

#[test]
fn a_leading_channel_name_also_yields_the_bare_title() {
    let p = parse("Discovery: Copper Garden S01E02 1080p WEB-DL");
    assert!(
        title(&p) == "copper garden" || variants(&p).iter().any(|v| v == "copper garden"),
        "{} {:?}",
        title(&p),
        variants(&p)
    );
}

#[test]
fn a_multiplication_sign_title_keeps_a_spelled_variant() {
    let p = parse("Copper × Garden S01E02 1080p WEB-DL");
    assert!(
        variants(&p)
            .iter()
            .any(|v| v.split_whitespace().collect::<Vec<_>>() == ["copper", "x", "garden"]),
        "{} {:?}",
        title(&p),
        variants(&p)
    );
}

#[test]
fn a_bracketed_part_range_is_not_read_as_its_last_part() {
    let p = parse("[Group] Copper Garden [Part 1-2] [1080p]");
    let e = p.episode.clone().unwrap_or_default();
    let nums: Vec<u32> = if e.episode_numbers.is_empty() {
        e.absolute_episode_numbers.clone()
    } else {
        e.episode_numbers.clone()
    };
    assert_ne!(nums, vec![2], "{e:?}");
}

fn with_catalog(title: &str) -> ReleaseParseContext {
    use crate::ContextEpisode;
    let mut c = context(ContextFacetHint::Series, title);
    let mut absolute = 0;
    for season in 1..=3u32 {
        for episode in 1..=24u32 {
            absolute += 1;
            c.episodes.push(ContextEpisode {
                season: Some(season),
                episode: Some(episode),
                absolute_number: Some(absolute),
                air_date: None,
                title: None,
                title_aliases: Vec::new(),
            });
        }
    }
    c
}

#[test]
fn a_written_episode_range_is_not_also_an_absolute_from_the_catalog() {
    let p = parse_with(
        "Медный сад [01x01-05 из 10] (2021) WEB-DL 1080p",
        &with_catalog("Copper Garden"),
    );
    let e = p.episode.expect("episode");
    assert_eq!(
        (e.season, e.episode_numbers.clone()),
        (Some(1), vec![1, 2, 3, 4, 5]),
        "{e:?}"
    );
    assert!(e.absolute_episode_numbers.is_empty(), "{e:?}");
}

#[test]
fn an_e_marker_after_a_season_episode_marker_ends_its_range() {
    for target in [
        context(ContextFacetHint::Unknown, ""),
        with_catalog("Copper and Garden"),
    ] {
        let p = parse_with("Copper.and.Garden.S02E20-E21.1080p.WEB.h264-GRP", &target);
        let e = p.episode.expect("episode");
        assert_eq!(
            (e.season, e.episode_numbers.clone()),
            (Some(2), vec![20, 21]),
            "{e:?}"
        );
    }
}

// ------------------------------------------------------------ name-only title keys

/// Every name-only key: the title, its variants and its segments.
fn keys(name: &str) -> Vec<String> {
    let p = parse(name);
    let mut keys = vec![title(&p)];
    keys.extend(variants(&p));
    keys.extend(segments(name));
    keys
}

fn assert_keys_free_of(name: &str, junk: &[&str]) {
    for key in keys(name) {
        for word in junk {
            assert!(
                !key.split_whitespace().any(|w| w == *word),
                "{name}: key {key:?} holds {word:?}"
            );
        }
    }
}

#[test]
fn a_track_word_and_its_languages_are_not_title_key_text() {
    assert_keys_free_of(
        "[Grp] Copper Garden - 01 Sub Español",
        &["sub", "español", "espanol", "01"],
    );
    assert_keys_free_of(
        "[Grp]Copper Garden 01 a 12 Sub Español",
        &["sub", "01", "12", "a"],
    );
    assert_keys_free_of(
        "[Grp] Copper Garden - Volume 2 VOSTFR [BD 1080]",
        &["volume", "2", "vostfr"],
    );
}

#[test]
fn a_season_marker_ends_the_title_key() {
    assert_keys_free_of(
        "[Grp] Copper Garden 🌸 銅の庭 S1+OVA [BDRip 1080p x265 OPUS]",
        &["s1+ova", "s1"],
    );
    assert_keys_free_of(
        "[Grp] Copper Garden Sezon 1 [BD 1080p Hi10p aac][转载]",
        &["sezon", "1"],
    );
}

#[test]
fn a_tag_bracket_and_a_numbering_bracket_are_not_title_key_text() {
    assert_keys_free_of(
        "[2014] [English + Français] Copper Garden [1080p]",
        &["français", "francais", "english"],
    );
    assert_keys_free_of(
        "[Grp]Copper Garden 銅の庭[933][2026.09.12][AVC][1080P]",
        &["933"],
    );
    assert_keys_free_of(
        "[Grp] Copper Garden (TV) 2nd Season - EP 1 [720p] [Legendado]",
        &["tv"],
    );
}

#[test]
fn a_number_before_an_edition_or_episode_word_is_not_title_key_text() {
    assert_keys_free_of(
        "Copper Garden 215 Remaster (BDRip 1080p x265 FLAC Multi) - Dōri 銅",
        &["215"],
    );
    assert_keys_free_of("Copper Garden 439. rész magyar felirattal", &["439"]);
}
