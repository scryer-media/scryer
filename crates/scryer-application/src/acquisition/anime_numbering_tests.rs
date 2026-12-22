//! Numbering-translation rules, against a synthetic four-cour anime.
//!
//! The fixture layout is the shape this feature exists for: TVDB carries one
//! official season of 60 episodes, while the community carries four seasons of
//! 14 / 12 / 10 / 24. Every show, season and group name here is invented.

use super::super::coverage::{
    ReleaseCoverage, parsed_numbering_contradicts_episode,
    parsed_release_contradicts_requested_episode, resolve_release_coverage,
};
use super::*;
use chrono::NaiveDate;
use scryer_domain::{
    AnimeCommunitySeason, AnimeCommunitySeasonRange, AnimeNumberingBridge, Episode, EpisodeType,
    MediaFacet, TaggedAlias, Title,
};
use std::assert_matches;

const SERIES_NAME: &str = "Lantern Verge";
const COUR_TITLES: [&str; 4] = [
    "Lantern Verge",
    "Lantern Verge: Ember Circuit",
    "Lantern Verge: Glass Meridian",
    "Lantern Verge: Final Chorus",
];
const COUR_LENGTHS: [i32; 4] = [14, 12, 10, 24];

fn title(name: &str) -> Title {
    Title {
        id: "title-1".to_string(),
        name: name.to_string(),
        facet: MediaFacet::Anime,
        library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Anime),
        root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
        monitored: true,
        tags: Vec::new(),
        canonical_tags: Vec::new(),
        external_ids: Vec::new(),
        created_by: None,
        created_at: chrono::Utc::now(),
        year: Some(2025),
        overview: None,
        poster_url: None,
        poster_source_url: None,
        background_url: None,
        background_source_url: None,
        sort_title: None,
        catalog_sort_key: String::new(),
        slug: None,
        imdb_id: None,
        runtime_minutes: None,
        popularity: None,
        content_status: None,
        language: None,
        first_aired: None,
        network: None,
        studio: None,
        country: None,
        aliases: Vec::new(),
        tagged_aliases: Vec::new(),
        metadata_language: None,
        metadata_fetched_at: None,
        min_availability: None,
        digital_release_date: None,
        movie_release_dates: None,
        folder_path: None,
    }
}

fn episode(id: &str, season: u32, number: u32, absolute: Option<u32>, aired: &str) -> Episode {
    Episode {
        layout: None,
        id: id.to_string(),
        title_id: "title-1".to_string(),
        collection_id: Some(format!("season-{season}")),
        episode_type: EpisodeType::Standard,
        episode_number: Some(number.to_string()),
        season_number: Some(season.to_string()),
        episode_label: None,
        title: None,
        air_date: (!aired.is_empty()).then(|| aired.to_string()),
        duration_seconds: Some(1_440),
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: absolute.map(|value| value.to_string()),
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: None,
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: chrono::Utc::now(),
    }
}

/// TVDB official order: one season, 60 episodes, weekly from a fixed start,
/// absolute numbers present.
fn official_episodes(with_absolute: bool) -> Vec<Episode> {
    let start = NaiveDate::from_ymd_opt(2025, 7, 6).expect("valid date");
    (1..=60u32)
        .map(|number| {
            let aired = start + chrono::Duration::days(i64::from(number - 1) * 7);
            episode(
                &format!("ep-{number}"),
                1,
                number,
                with_absolute.then_some(number),
                &aired.format("%Y-%m-%d").to_string(),
            )
        })
        .collect()
}

/// Community layout: 1-14, 15-26, 27-36, 37-60 of TVDB season 1.
fn bridge() -> AnimeNumberingBridge {
    let mut seasons = Vec::new();
    let mut tvdb_start = 1;
    for (offset, length) in COUR_LENGTHS.iter().enumerate() {
        let index = i32::try_from(offset).expect("small index") + 1;
        seasons.push(AnimeCommunitySeason {
            season_number: None,
            display_title: None,
            index,
            anidb_id: Some(90_000 + i64::from(index)),
            anilist_id: None,
            mal_id: None,
            titles: vec![COUR_TITLES[offset].to_string()],
            ranges: vec![AnimeCommunitySeasonRange {
                community_episode_start: 1,
                community_episode_end: Some(*length),
                tvdb_season: 1,
                tvdb_episode_start: tvdb_start,
                tvdb_episode_end: Some(tvdb_start + length - 1),
            }],
            absolute_start: Some(tvdb_start),
            contiguous_absolute_start: None,
            episode_count: Some(*length),
        });
        tvdb_start += length;
    }
    AnimeNumberingBridge {
        source: Default::default(),
        generated_on: "2026-08-30".to_string(),
        corroborating_order: Some("dvd".to_string()),
        seasons,
    }
}

fn parsed(season: Option<u32>, episodes: &[u32]) -> ParsedEpisodeMetadata {
    ParsedEpisodeMetadata {
        season,
        episode_numbers: episodes.to_vec(),
        ..Default::default()
    }
}

/// A release that carries only an absolute number — no season, no episode
/// token — which is how a great deal of anime is posted.
fn absolute_only_parse(absolute: u32) -> ParsedEpisodeMetadata {
    ParsedEpisodeMetadata {
        absolute_episode: Some(absolute),
        absolute_episode_numbers: vec![absolute],
        ..Default::default()
    }
}

fn resolve(
    bridge: &AnimeNumberingBridge,
    title: &Title,
    episodes: &[Episode],
    parsed: &ParsedEpisodeMetadata,
    variants: &[String],
    reference_date: Option<NaiveDate>,
) -> NumberingResolution {
    resolve_numbering(&NumberingInput {
        bridge,
        title,
        episodes,
        parsed,
        parsed_title_variants: variants,
        reference_date,
        forced_alternate_numbering: false,
        uncorroborated_is_ambiguous: false,
    })
}

// ── community numbering ───────────────────────────────────────────────────

/// The whole point: `S04E20` is community season 4 episode 20, which TVDB
/// records as S01E56. Official order has no season 4, so nothing competes.
#[test]
fn a_community_season_token_maps_onto_the_official_order() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(4), &[20]),
        &[],
        None,
    );

    let candidate = resolution.resolved().expect("community candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Community);
    assert_eq!(candidate.season, 1);
    assert_eq!(candidate.episode_numbers, vec![56]);
    assert_eq!(candidate.episode_ids, vec!["ep-56".to_string()]);
    assert!(candidate.covers_episode_id("ep-56"));
}

#[test]
fn translated_parser_metadata_resolves_coverage_and_vetoes_against_official_coordinates() {
    let series = title(SERIES_NAME);
    let episodes = official_episodes(true);
    let mut release = crate::parse_release_metadata("Lantern.Verge.S04E20.1080p.WEB-DL-GROUP");
    let raw_title = release.raw_title.clone();
    let original = release.episode.as_ref().expect("parser-produced episode");
    let raw_episode = original.raw.clone();
    assert_eq!(original.season, Some(4));
    assert_eq!(original.episode_numbers, vec![20]);

    let resolution =
        translate_release_numbering(Some(&bridge()), &series, &episodes, &mut release, None);

    assert_eq!(
        resolution
            .resolved()
            .expect("community candidate")
            .episode_ids,
        vec!["ep-56".to_string()]
    );
    assert_eq!(release.raw_title, raw_title);
    let translated = release.episode.as_ref().expect("translated episode");
    assert_eq!(translated.raw, raw_episode);
    assert_eq!(translated.season, Some(1));
    assert_eq!(translated.season_numbers, vec![1]);
    assert_eq!(translated.episode_numbers, vec![56]);
    assert_eq!(translated.absolute_episode, Some(56));
    assert_eq!(translated.absolute_episode_numbers, vec![56]);
    assert_eq!(
        resolve_release_coverage(&release, &episodes, &[], Some(&episodes[55])),
        ReleaseCoverage::SingleEpisode("ep-56".to_string())
    );
    assert!(!parsed_numbering_contradicts_episode(
        Some(1),
        Some(56),
        Some(56),
        translated,
    ));
    assert!(parsed_numbering_contradicts_episode(
        Some(1),
        Some(55),
        Some(55),
        translated,
    ));
    assert!(!parsed_release_contradicts_requested_episode(
        &release,
        &episodes[55],
        scryer_domain::AbsoluteScale::Raw,
    ));
    assert!(parsed_release_contradicts_requested_episode(
        &release,
        &episodes[54],
        scryer_domain::AbsoluteScale::Raw,
    ));
}

#[test]
fn translation_rebuilds_complete_absolute_coordinates() {
    let episodes = official_episodes(true);
    let mut parsed = parsed(Some(4), &[20, 19]);

    translate_parsed_episode_numbering(
        &bridge(),
        &title(SERIES_NAME),
        &episodes,
        &mut parsed,
        &[],
        None,
    );

    assert_eq!(parsed.season, Some(1));
    assert_eq!(parsed.season_numbers, vec![1]);
    assert_eq!(parsed.episode_numbers, vec![55, 56]);
    assert_eq!(parsed.absolute_episode, Some(55));
    assert_eq!(parsed.absolute_episode_numbers, vec![55, 56]);
    assert!(parsed.special_absolute_episode_numbers.is_empty());
}

#[test]
fn translation_clears_incomplete_absolute_coordinates() {
    let mut episodes = official_episodes(true);
    episodes[55].absolute_number = None;
    let mut parsed = parsed(Some(4), &[20, 19]);
    parsed.absolute_episode = Some(20);
    parsed.absolute_episode_numbers = vec![20, 19];
    parsed.special_absolute_episode_numbers = vec![20];

    translate_parsed_episode_numbering(
        &bridge(),
        &title(SERIES_NAME),
        &episodes,
        &mut parsed,
        &[],
        None,
    );

    assert_eq!(parsed.season, Some(1));
    assert_eq!(parsed.season_numbers, vec![1]);
    assert_eq!(parsed.episode_numbers, vec![55, 56]);
    assert_eq!(parsed.absolute_episode, None);
    assert!(parsed.absolute_episode_numbers.is_empty());
    assert!(parsed.special_absolute_episode_numbers.is_empty());
}

#[test]
fn translation_clears_inconsistent_absolute_coordinates() {
    let mut episodes = official_episodes(true);
    episodes[55].absolute_number = Some("55".to_string());
    let mut parsed = parsed(Some(4), &[20, 19]);

    translate_parsed_episode_numbering(
        &bridge(),
        &title(SERIES_NAME),
        &episodes,
        &mut parsed,
        &[],
        None,
    );

    assert_eq!(parsed.season, Some(1));
    assert_eq!(parsed.season_numbers, vec![1]);
    assert_eq!(parsed.episode_numbers, vec![55, 56]);
    assert_eq!(parsed.absolute_episode, None);
    assert!(parsed.absolute_episode_numbers.is_empty());
    assert!(parsed.special_absolute_episode_numbers.is_empty());
}

/// Community season 1 is TVDB season 1 episodes 1-14, so an `S01E05` release
/// reads the same either way and the literal reading stands untouched.
#[test]
fn an_agreeing_reading_leaves_the_literal_numbering_alone() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(1), &[5]),
        &[],
        None,
    );

    assert_eq!(resolution, NumberingResolution::Unchanged);
}

/// A community season boundary is respected: episode 13 of a 12-episode cour
/// belongs to no range, so that reading is simply not offered.
#[test]
fn an_episode_past_a_cour_boundary_is_not_translated() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(2), &[13]),
        &[],
        None,
    );

    assert_eq!(resolution, NumberingResolution::Unchanged);
}

/// A multi-episode release inside one cour translates as a block.
#[test]
fn a_multi_episode_release_translates_as_a_block() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(3), &[4, 5]),
        &[],
        None,
    );

    let candidate = resolution.resolved().expect("community candidate");
    assert_eq!(candidate.episode_numbers, vec![30, 31]);
    assert_eq!(
        candidate.episode_ids,
        vec!["ep-30".to_string(), "ep-31".to_string()]
    );
}

/// A complete community cour can become a bounded official range, while an
/// explicit member bound remains just that member instead of widening again.
#[test]
fn complete_cour_packs_translate_only_when_their_mapping_is_closed() {
    let mut season_pack = parsed(Some(4), &[]);
    season_pack.full_season = true;
    season_pack.release_type = crate::release_parser::ParsedEpisodeReleaseType::SeasonPack;
    let season_candidate = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &season_pack,
        &[],
        None,
    )
    .resolved()
    .cloned()
    .expect("complete cour candidate");
    assert_eq!(
        season_candidate.episode_numbers,
        (37..=60).collect::<Vec<_>>()
    );

    let mut series_pack = parsed(Some(4), &[20]);
    series_pack.is_series_pack = true;
    let bounded_candidate = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &series_pack,
        &[],
        None,
    )
    .resolved()
    .cloned()
    .expect("bounded cour member");
    assert_eq!(bounded_candidate.episode_numbers, vec![56]);
}

// ── absolute numbering ────────────────────────────────────────────────────

/// Absolute numbering already worked through `Episode.absolute_number`, and it
/// still does: an absolute-only release resolves without any bridge help.
#[test]
fn absolute_numbering_still_resolves_through_the_catalog() {
    let absolute_only = absolute_only_parse(56);

    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only,
        &[],
        None,
    );

    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_ids, vec!["ep-56".to_string()]);
}

/// When the catalog carries no absolute numbers at all, the bridge's
/// `absolute_start` places the release instead.
#[test]
fn an_absolute_release_falls_back_to_the_bridge_absolute_start() {
    let absolute_only = absolute_only_parse(56);

    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(false),
        &absolute_only,
        &[],
        None,
    );

    let candidate = resolution.resolved().expect("community candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Community);
    assert_eq!(candidate.episode_numbers, vec![56]);
}

/// Official order where TVDB files a special into the absolute order at raw
/// 13, so story episode 13 carries raw absolute 14 and contiguous 13. The
/// special keeps its raw absolute and has no contiguous number.
fn episodes_with_an_interleaved_special() -> Vec<Episode> {
    let mut episodes: Vec<Episode> = official_episodes(true)
        .into_iter()
        .map(|mut episode| {
            let number: u32 = episode
                .episode_number
                .as_deref()
                .and_then(|value| value.parse().ok())
                .expect("episode number");
            let raw = if number >= 13 { number + 1 } else { number };
            episode.absolute_number = Some(raw.to_string());
            episode.contiguous_absolute_number = Some(i32::try_from(number).expect("small"));
            episode
        })
        .collect();
    episodes.push(episode("sp-1", 0, 1, Some(13), "2025-09-28"));
    episodes
}

/// A bare `- 13` names story episode 13 on the contiguous scale, never the
/// special TVDB placed at raw absolute 13 nor story episode 12's neighbour.
#[test]
fn an_absolute_release_resolves_on_the_contiguous_scale_when_the_catalog_carries_it() {
    let series = title(SERIES_NAME);
    let episodes = episodes_with_an_interleaved_special();
    assert_eq!(
        scryer_domain::AbsoluteScale::for_catalog(&episodes),
        scryer_domain::AbsoluteScale::Contiguous
    );

    let resolution = resolve(
        &bridge(),
        &series,
        &episodes,
        &absolute_only_parse(13),
        &[],
        None,
    );
    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_ids, vec!["ep-13".to_string()]);

    let mut release = crate::parse_release_metadata("[Group] Lantern Verge - 13 [1080p].mkv");
    assert_eq!(
        release
            .episode
            .as_ref()
            .and_then(|episode| episode.absolute_episode),
        Some(13)
    );
    let untranslated = release.clone();

    // Without a bridge the literal coverage lane reads the same scale.
    assert_eq!(
        resolve_release_coverage(&untranslated, &episodes, &[], Some(&episodes[12])),
        ReleaseCoverage::SingleEpisode("ep-13".to_string())
    );

    let resolution =
        translate_release_numbering(Some(&bridge()), &series, &episodes, &mut release, None);
    assert_eq!(
        resolution
            .resolved()
            .expect("absolute candidate")
            .episode_ids,
        vec!["ep-13".to_string()]
    );
    assert_eq!(
        resolve_release_coverage(&release, &episodes, &[], Some(&episodes[12])),
        ReleaseCoverage::SingleEpisode("ep-13".to_string())
    );

    let scale = scryer_domain::AbsoluteScale::Contiguous;
    assert!(!parsed_release_contradicts_requested_episode(
        &release,
        &episodes[12],
        scale
    ));
    assert!(parsed_release_contradicts_requested_episode(
        &release,
        &episodes[11],
        scale
    ));
    // Read on the raw scale the same release would have been vetoed for the
    // story episode it names.
    assert!(parsed_release_contradicts_requested_episode(
        &untranslated,
        &episodes[12],
        scryer_domain::AbsoluteScale::Raw
    ));
}

// ── title anchoring ───────────────────────────────────────────────────────

/// A release named after a cour pins that cour even when its season token says
/// something else — `S01E08` of "Glass Meridian" is TVDB S01E34.
#[test]
fn a_cour_title_pins_the_season_over_the_season_token() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(1), &[8]),
        &["Lantern Verge Glass Meridian".to_string()],
        None,
    );

    let candidate = resolution.resolved().expect("title-anchored candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::TitleAnchored);
    assert_eq!(candidate.episode_numbers, vec![34]);
}

/// A release that names the plain series title carries no season evidence, so
/// nothing is pinned and the literal reading stands.
#[test]
fn the_plain_series_title_anchors_nothing() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(1), &[8]),
        &["Lantern Verge".to_string()],
        None,
    );

    assert_eq!(resolution, NumberingResolution::Unchanged);
}

/// A cour's own name is normally a series alias too — a metadata provider's
/// alias list for a long-running anime is the union of every cour's names — so
/// an alias match is not evidence that the release named the series rather
/// than a season within it. The cour still anchors.
#[test]
fn a_cour_name_that_is_also_a_series_alias_still_anchors() {
    let mut series = title(SERIES_NAME);
    series.aliases = vec!["Lantern Verge: Ember Circuit".to_string()];
    series.tagged_aliases = vec![TaggedAlias {
        name: "Lantern Verge: Ember Circuit".to_string(),
        language: "eng".to_string(),
        country: None,
    }];

    let resolution = resolve(
        &bridge(),
        &series,
        &official_episodes(true),
        &parsed(Some(1), &[8]),
        &["Lantern Verge Ember Circuit".to_string()],
        None,
    );

    let candidate = resolution.resolved().expect("title-anchored candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::TitleAnchored);
    assert_eq!(candidate.episode_numbers, vec![22]);
}

/// The parser projects every release onto the title it matched, so the series'
/// canonical name is always among the variants. Anchoring has to look past it
/// to the variant that says something the series name does not — otherwise no
/// release ever anchors.
#[test]
fn the_projected_series_name_does_not_block_a_cour_variant() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(1), &[8]),
        &[
            SERIES_NAME.to_string(),
            "Lantern Verge Glass Meridian".to_string(),
        ],
        None,
    );

    let candidate = resolution.resolved().expect("title-anchored candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::TitleAnchored);
    assert_eq!(candidate.episode_numbers, vec![34]);
}

/// A cour catalogued under the series' own name is the franchise, not a season
/// within it. Without this guard the first cour — which is normally named for
/// the series — would swallow every release that names the franchise.
#[test]
fn a_cour_named_for_the_series_anchors_nothing() {
    let mut franchise_named = bridge();
    franchise_named.seasons[0]
        .titles
        .push("Opening Movement".to_string());

    let resolution = resolve(
        &franchise_named,
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(1), &[8]),
        &[SERIES_NAME.to_string(), "Opening Movement".to_string()],
        None,
    );

    assert_eq!(resolution, NumberingResolution::Unchanged);
}

/// A name shared by two community seasons pins neither, and it refuses the
/// release outright rather than leaving the catalog's own reading standing:
/// the release names a cour, so reading its number series-wide would place it
/// on an episode nothing in the release pointed at.
#[test]
fn a_name_shared_by_two_cours_anchors_nothing() {
    let mut shared = bridge();
    shared.seasons[1]
        .titles
        .push("Shared Cour Name".to_string());
    shared.seasons[2]
        .titles
        .push("Shared Cour Name".to_string());

    let resolution = resolve(
        &shared,
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(1), &[8]),
        &["Shared Cour Name".to_string()],
        None,
    );

    assert!(
        resolution.is_ambiguous(),
        "a shared cour name must refuse the release, got {resolution:?}"
    );
    assert_eq!(resolution.resolved(), None);
    assert_ne!(resolution, NumberingResolution::Unchanged);
}

/// The shape this rule exists for. Groups that title a release after its cour
/// number it within that cour, so the bare number behind the cour name is the
/// cour's episode 20 — official S01E56 — not series-wide absolute 20. The
/// catalog carrying its own absolute numbers does not change that: it is what
/// makes the wrong reading available in the first place.
#[test]
fn a_bare_number_behind_a_cour_name_counts_within_that_cour() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(20),
        &[
            SERIES_NAME.to_string(),
            "Lantern Verge Final Chorus".to_string(),
        ],
        None,
    );

    let candidate = resolution.resolved().expect("title-anchored candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::TitleAnchored);
    assert_eq!(candidate.season, 1);
    assert_eq!(candidate.episode_numbers, vec![56]);
    assert_eq!(candidate.episode_ids, vec!["ep-56".to_string()]);
}

/// A group that names the cour but numbers absolutely is still read correctly:
/// 45 is past the end of a 10-episode cour, so that reading maps to nothing
/// and the absolute one stands.
#[test]
fn a_number_past_the_named_cour_falls_back_to_absolute_numbering() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(45),
        &[
            SERIES_NAME.to_string(),
            "Lantern Verge Glass Meridian".to_string(),
        ],
        None,
    );

    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_numbers, vec![45]);
}

// ── precedence, ambiguity and tie-breaking ────────────────────────────────

/// With a multi-season official order, the literal and the community readings
/// both land somewhere — and the community reading wins the disagreement.
#[test]
fn community_numbering_outranks_the_literal_reading_when_they_disagree() {
    // Official order here has four seasons of 14/12/10/24, but the bridge maps
    // the community cours onto season 1 as a single 60-episode run.
    let mut episodes = official_episodes(true);
    let mut absolute = 61;
    for (offset, length) in COUR_LENGTHS.iter().enumerate() {
        let season = u32::try_from(offset).expect("small index") + 2;
        for number in 1..=u32::try_from(*length).expect("small length") {
            episodes.push(episode(
                &format!("s{season}-e{number}"),
                season,
                number,
                Some(absolute),
                "",
            ));
            absolute += 1;
        }
    }

    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &episodes,
        &parsed(Some(4), &[20]),
        &[],
        None,
    );

    let candidate = resolution.resolved().expect("community candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Community);
    assert_eq!(candidate.episode_ids, vec!["ep-56".to_string()]);
}

/// Two community entries claiming the same index both answer to `S02`, and
/// they land on different episodes. Nothing ranks one above the other, so the
/// release is unplaceable and must be reported rather than guessed at. (The
/// contract makes `index` unique, so this is the defensive case: Scryer never
/// silently takes whichever entry came first.)
#[test]
fn two_equally_ranked_readings_are_ambiguous() {
    let mut conflicted = bridge();
    conflicted.seasons[2].index = 2;

    let resolution = resolve(
        &conflicted,
        &title(SERIES_NAME),
        &official_episodes(false),
        &parsed(Some(2), &[3]),
        &[],
        None,
    );

    assert!(
        resolution.is_ambiguous(),
        "expected ambiguity: {resolution:?}"
    );
    let summary = resolution.ambiguity_summary().expect("summary");
    assert!(summary.contains("community season 2"), "{summary}");
    assert!(summary.contains("S01E17"), "{summary}");
    assert!(summary.contains("S01E29"), "{summary}");
}

/// A reference date near one reading's air date settles an otherwise equal tie.
#[test]
fn a_reference_date_settles_an_otherwise_equal_tie() {
    let mut conflicted = bridge();
    conflicted.seasons[2].index = 2;
    let episodes = official_episodes(false);

    // Community season 2 episode 3 is TVDB episode 17 (aired 2025-10-26); the
    // conflicting entry's episode 3 is TVDB episode 29 (aired 2026-01-18).
    assert!(
        resolve(
            &conflicted,
            &title(SERIES_NAME),
            &episodes,
            &parsed(Some(2), &[3]),
            &[],
            None
        )
        .is_ambiguous()
    );

    let settled = resolve(
        &conflicted,
        &title(SERIES_NAME),
        &episodes,
        &parsed(Some(2), &[3]),
        &[],
        NaiveDate::from_ymd_opt(2025, 10, 27),
    );
    let candidate = settled.resolved().expect("date-settled candidate");
    assert_eq!(candidate.episode_numbers, vec![17]);

    // A date far from either reading leaves the ambiguity standing.
    assert!(
        resolve(
            &conflicted,
            &title(SERIES_NAME),
            &episodes,
            &parsed(Some(2), &[3]),
            &[],
            NaiveDate::from_ymd_opt(2027, 3, 1),
        )
        .is_ambiguous()
    );
}

/// A bridge with no seasons is the same as no bridge at all.
#[test]
fn an_empty_bridge_changes_nothing() {
    let resolution = resolve(
        &AnimeNumberingBridge::default(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(4), &[20]),
        &[],
        None,
    );

    assert_eq!(resolution, NumberingResolution::Unchanged);
}

/// A reading that lands on no catalog episode is discarded rather than offered.
#[test]
fn a_reading_with_no_catalog_episode_is_discarded() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true)[..10],
        &parsed(Some(4), &[20]),
        &[],
        None,
    );

    assert_eq!(resolution, NumberingResolution::Unchanged);
}

// ── search-side translation ───────────────────────────────────────────────

/// The inverse translation used to build community-numbered search queries.
#[test]
fn a_wanted_tvdb_episode_translates_back_into_community_numbering() {
    let bridge = bridge();

    let coordinates = community_coordinates_for_tvdb_episode(&bridge, 1, 56, None)
        .expect("community coordinates");
    assert_eq!(coordinates.entry_index, 4);
    assert_eq!(coordinates.season, Some(4));
    assert_eq!(coordinates.episode, 20);
    assert_eq!(
        coordinates.season_title.as_deref(),
        Some("Lantern Verge: Final Chorus")
    );

    assert_eq!(
        community_coordinates_for_tvdb_episode(&bridge, 1, 1, None)
            .expect("first cour")
            .season,
        Some(1)
    );
    assert!(community_coordinates_for_tvdb_episode(&bridge, 2, 1, None).is_none());
    assert!(community_coordinates_for_tvdb_episode(&bridge, 1, 99, None).is_none());
}

// ── fuzzy title anchoring ─────────────────────────────────────────────────

/// The bridge's own romanisation of each cour, long enough that a group's
/// spelling of the same name is a handful of letters away rather than a
/// different string.
const LONG_COUR_TITLES: [&str; 4] = [
    "Rantan Kyoukai Monogatari Hajimari no Akari wo Motomete Tabi no Uta",
    "Rantan Kyoukai Monogatari Kagayaku Yoru no Kioku to Tomo ni Ayumu Uta",
    "Rantan Kyoukai Monogatari Garasu no Shigosen wo Koete Susumu Michi no Uta",
    "Rantan Kyoukai Monogatari Saigo no Gasshou wo Utau Toki no Hikari to Kage no Uta",
];

fn bridge_with_cour_titles(titles: &[&str]) -> AnimeNumberingBridge {
    let mut bridge = bridge();
    for (season, title) in bridge.seasons.iter_mut().zip(titles) {
        season.titles = vec![(*title).to_string()];
    }
    bridge
}

/// Long enough to be fuzzed at all, short enough that the tolerance it earns
/// is two edits rather than the ceiling.
const MID_LENGTH_COUR_TITLE: &str = "Rantan Kyoukai Monogatari Hikari no Utagoe";
/// Past the point where length alone would buy a fifth edit of tolerance.
const OVERLONG_COUR_TITLE: &str = concat!(
    "Rantan Kyoukai Monogatari Saigo no Gasshou wo Utau Toki no Hikari to Kage no Uta ",
    "Owari naki Yoake no Shou"
);
/// The series' own long romanisation, and a cour catalogued one letter away
/// from it — the drift a written-out macron leaves behind.
const LONG_SERIES_NAME: &str = "Rantan Kyoukai Monogatari Honzuki no Gekokujou";
const COUR_TITLED_ALMOST_LIKE_THE_SERIES: &str = "Rantan Kyoukai Monogatari Honzuki no Gekokujo";

fn bridge_with_cour_title_lists(titles: &[&[&str]]) -> AnimeNumberingBridge {
    let mut bridge = bridge();
    for (season, season_titles) in bridge.seasons.iter_mut().zip(titles) {
        season.titles = season_titles
            .iter()
            .map(|title| (*title).to_string())
            .collect();
    }
    bridge
}

/// The case the whole cour-aware chain exists for: the group romanises the
/// cour's long title its own way — three letters apart from the bridge's — and
/// numbers the release within that cour. Nothing else names it, so the near
/// miss is allowed to anchor.
#[test]
fn a_romanised_cour_title_anchors_within_tolerance() {
    let resolution = resolve(
        &bridge_with_cour_titles(&LONG_COUR_TITLES),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(5),
        &[
            "Rantan Kyokai Monogatari Saigo no Gassho o Utau Toki no Hikari to Kage no Uta"
                .to_string(),
        ],
        None,
    );

    let candidate = resolution.resolved().expect("title-anchored candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::TitleAnchored);
    // Community episode 5 of cour 4, which starts at TVDB 37.
    assert_eq!(candidate.episode_numbers, vec![41]);
}

/// Sibling cours differ by a single character when they are numbered, so
/// letter distance alone would anchor a release to the cour next door. The
/// numbers a title carries have to agree before any of its letters are
/// compared.
#[test]
fn an_adjacent_cour_number_anchors_nothing() {
    let numbered: Vec<String> = LONG_COUR_TITLES
        .iter()
        .enumerate()
        .map(|(offset, title)| format!("{title} S{}", offset + 1))
        .collect();
    let numbered: Vec<&str> = numbered.iter().map(String::as_str).collect();

    let resolution = resolve(
        &bridge_with_cour_titles(&numbered),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(5),
        // One character from cour 4's title, and that character is its number.
        &[format!("{} S3", LONG_COUR_TITLES[3])],
        None,
    );

    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_numbers, vec![5]);
}

/// A release naming a cour but leaving its number off cannot be read as that
/// cour: carrying no number where the catalogued title carries one is itself a
/// disagreement, whatever the letters do. This is what stops the series' own
/// romanisation — which never carries a cour number — from anchoring anywhere.
#[test]
fn an_unnumbered_title_never_matches_a_numbered_cour() {
    let numbered: Vec<String> = LONG_COUR_TITLES
        .iter()
        .enumerate()
        .map(|(offset, title)| format!("{title} S{}", offset + 1))
        .collect();
    let numbered: Vec<&str> = numbered.iter().map(String::as_str).collect();

    let resolution = resolve(
        &bridge_with_cour_titles(&numbered),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(5),
        &[LONG_COUR_TITLES[3].to_string()],
        None,
    );

    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_numbers, vec![5]);
}

/// A search may ask for a cour titled `Name (year)` without its year, and then
/// the series' own absolute releases answer it. Their bare number stays an
/// absolute episode of the series; it never becomes that cour's.
#[test]
fn a_cour_named_for_the_series_and_a_year_does_not_claim_the_series_releases() {
    let cour_titles = [
        SERIES_NAME,
        COUR_TITLES[1],
        COUR_TITLES[2],
        "Lantern Verge (2026)",
    ];
    let resolve_as = |variant: &str| {
        resolve(
            &bridge_with_cour_titles(&cour_titles),
            &title(SERIES_NAME),
            &official_episodes(true),
            &absolute_only_parse(5),
            &[variant.to_string()],
            None,
        )
    };

    let resolution = resolve_as(SERIES_NAME);
    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_numbers, vec![5]);

    // Naming the cour in full still anchors: cour 4 starts at TVDB 37.
    let resolution = resolve_as("Lantern Verge (2026)");
    let candidate = resolution.resolved().expect("title-anchored candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::TitleAnchored);
    assert_eq!(candidate.episode_numbers, vec![41]);
}

/// A release that already says which season it belongs to needs no anchoring,
/// so the near-miss tier never runs for it: the community reading of its own
/// season token stands.
#[test]
fn a_season_numbered_parse_never_reaches_the_fuzzy_tier() {
    let resolution = resolve(
        &bridge_with_cour_titles(&LONG_COUR_TITLES),
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(4), &[20]),
        &[
            "Rantan Kyokai Monogatari Saigo no Gassho o Utau Toki no Hikari to Kage no Uta"
                .to_string(),
        ],
        None,
    );

    let candidate = resolution.resolved().expect("community candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Community);
    assert_eq!(candidate.episode_numbers, vec![56]);
}

/// Two cours near enough to the same name pin nothing. A romanisation that
/// could plausibly be either is evidence for neither.
#[test]
fn two_cours_within_tolerance_anchor_nothing() {
    let mut near_twins: Vec<&str> = LONG_COUR_TITLES.to_vec();
    // Cour 3 restated as a one-letter variation of cour 4's title.
    near_twins[2] =
        "Rantan Kyoukai Monogatari Saigo no Gasshou wo Utau Toki no Hikari to Kage no Ute";

    let resolution = resolve(
        &bridge_with_cour_titles(&near_twins),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(5),
        &[
            "Rantan Kyokai Monogatari Saigo no Gassho o Utau Toki no Hikari to Kage no Uta"
                .to_string(),
        ],
        None,
    );

    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_numbers, vec![5]);
}

/// Below the length floor a single edit is most of the difference between two
/// cours, so nothing fuzzes at all — the short catalogued forms stay exact-only.
#[test]
fn a_cour_title_below_the_length_floor_anchors_nothing() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(5),
        // One letter from cour 4's catalogued title, which is 26 characters.
        &["Lantern Verge: Final Chorum".to_string()],
        None,
    );

    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_numbers, vec![5]);
}

/// Tolerance is proportional to length, so a 42-character title allows two
/// edits and a third is one too many.
#[test]
fn a_romanisation_past_the_tolerance_anchors_nothing() {
    let resolution = resolve(
        &bridge_with_cour_titles(&[
            LONG_COUR_TITLES[0],
            LONG_COUR_TITLES[1],
            LONG_COUR_TITLES[2],
            MID_LENGTH_COUR_TITLE,
        ]),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(5),
        // Three edits from cour 4's title, which earns two.
        &["Rantan Kyokai Monogatari Hikaru no Utagoo".to_string()],
        None,
    );

    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_numbers, vec![5]);
}

/// The tolerance belongs to the two names actually being compared. A cour that
/// also answers to a much longer name must not lend that name's larger
/// allowance to its shorter one.
#[test]
fn the_tolerance_is_earned_by_the_pair_not_by_the_cours_longest_title() {
    let resolution = resolve(
        &bridge_with_cour_title_lists(&[
            &[LONG_COUR_TITLES[0]],
            &[LONG_COUR_TITLES[1]],
            &[LONG_COUR_TITLES[2]],
            // The long form would earn four edits; the short one earns two.
            &[MID_LENGTH_COUR_TITLE, OVERLONG_COUR_TITLE],
        ]),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(5),
        &["Rantan Kyokai Monogatari Hikaru no Utagoo".to_string()],
        None,
    );

    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_numbers, vec![5]);
}

/// Length buys tolerance only up to a ceiling: a 105-character title would
/// otherwise earn five edits, and five edits is a different name.
#[test]
fn a_very_long_title_still_caps_its_tolerance() {
    let resolution = resolve(
        &bridge_with_cour_titles(&[
            LONG_COUR_TITLES[0],
            LONG_COUR_TITLES[1],
            LONG_COUR_TITLES[2],
            OVERLONG_COUR_TITLE,
        ]),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(5),
        &[
            "Rantan Kyokai Monogatari Saigo no Gassho o Utau Toki no Hikari to Kaje no Uta \
             Owari naki Yoake no Sho"
                .to_string(),
        ],
        None,
    );

    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_numbers, vec![5]);
}

/// The series' own name competes with the cours. A cour catalogued one letter
/// from the franchise name slips past the exact test that drops franchise-named
/// cours, and would otherwise collect every release that names the series.
#[test]
fn a_cour_titled_almost_like_the_series_anchors_nothing() {
    let resolution = resolve(
        &bridge_with_cour_titles(&[
            COUR_TITLED_ALMOST_LIKE_THE_SERIES,
            LONG_COUR_TITLES[1],
            LONG_COUR_TITLES[2],
            LONG_COUR_TITLES[3],
        ]),
        &title(LONG_SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(5),
        // A group's romanisation of the series name: one edit from the series,
        // two from the cour catalogued under almost the same name.
        &["Rantan Kyokai Monogatari Honzuki no Gekokujou".to_string()],
        None,
    );

    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_numbers, vec![5]);
}

fn whole_pack(season: Option<u32>, episode_numbers: &[u32]) -> ParsedEpisodeMetadata {
    ParsedEpisodeMetadata {
        season,
        season_numbers: season.into_iter().collect(),
        episode_numbers: episode_numbers.to_vec(),
        full_season: true,
        release_type: ParsedEpisodeReleaseType::SeasonPack,
        ..Default::default()
    }
}

#[test]
fn an_exact_cour_pack_projects_only_its_closed_official_episode_set() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &whole_pack(Some(1), &[]),
        &[COUR_TITLES[2].to_string()],
        None,
    );

    let candidate = resolution.resolved().expect("bounded cour candidate");
    assert_eq!(candidate.episode_numbers, (27..=36).collect::<Vec<_>>());
    assert_eq!(
        candidate.episode_ids.first().map(String::as_str),
        Some("ep-27")
    );
    assert_eq!(
        candidate.episode_ids.last().map(String::as_str),
        Some("ep-36")
    );
}

#[test]
fn unqualified_complete_pack_with_distinct_official_and_community_readings_is_unresolved() {
    assert_matches!(
        resolve(
            &bridge(),
            &title(SERIES_NAME),
            &official_episodes(true),
            &whole_pack(Some(1), &[]),
            &[SERIES_NAME.to_string()],
            None,
        ),
        NumberingResolution::UnresolvedPack
    );
}

#[test]
fn incomplete_cour_mapping_cannot_fall_back_to_official_collection_scope() {
    let mut incomplete = bridge();
    incomplete.seasons[2].episode_count = None;
    assert_matches!(
        resolve(
            &incomplete,
            &title(SERIES_NAME),
            &official_episodes(true),
            &whole_pack(Some(3), &[]),
            &[],
            None,
        ),
        NumberingResolution::UnresolvedPack
    );
}

#[test]
fn incomplete_absolute_range_is_not_reduced_to_its_present_catalog_endpoint() {
    let episodes = official_episodes(true)
        .into_iter()
        .filter(|episode| episode.absolute_number.as_deref() == Some("55"))
        .collect::<Vec<_>>();
    let parsed = ParsedEpisodeMetadata {
        absolute_episode: Some(55),
        absolute_episode_numbers: vec![55, 56],
        ..Default::default()
    };
    assert_eq!(
        resolve(
            &bridge(),
            &title(SERIES_NAME),
            &episodes,
            &parsed,
            &[],
            None
        ),
        NumberingResolution::Unchanged
    );
}

#[test]
fn explicit_bounds_outrank_completion_flags() {
    let mut relative = whole_pack(Some(3), &[1]);
    relative.is_series_pack = true;
    let relative = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &relative,
        &[],
        None,
    );
    assert_eq!(
        relative
            .resolved()
            .expect("bounded relative candidate")
            .episode_numbers,
        vec![27]
    );

    let mut absolute = whole_pack(None, &[]);
    absolute.absolute_episode = Some(27);
    absolute.absolute_episode_numbers = vec![27];
    let absolute = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute,
        &[],
        None,
    );
    assert_eq!(
        absolute
            .resolved()
            .expect("bounded absolute candidate")
            .episode_numbers,
        vec![27]
    );

    let mut translated = whole_pack(Some(3), &[1, 2]);
    translated.release_type = ParsedEpisodeReleaseType::MultiEpisode;
    translate_parsed_episode_numbering(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &mut translated,
        &[],
        None,
    );
    assert_eq!(translated.episode_numbers, vec![27, 28]);
    assert!(!translated.full_season);
    assert_eq!(
        translated.release_type,
        ParsedEpisodeReleaseType::MultiEpisode
    );
}

#[test]
fn parser_complete_cour_with_local_s01_projects_only_the_named_cour() {
    let mut release = crate::parse_release_metadata(
        "Lantern.Verge.Glass.Meridian.S01.Complete.1080p.WEB-DL-GROUP",
    );
    let resolution = translate_release_numbering(
        Some(&bridge()),
        &title(SERIES_NAME),
        &official_episodes(true),
        &mut release,
        None,
    );
    assert_eq!(
        resolution
            .resolved()
            .expect("cour three candidate")
            .episode_numbers,
        (27..=36).collect::<Vec<_>>()
    );
}

#[test]
fn ambiguous_exact_titles_block_fuzzy_and_whole_pack_widening() {
    let mut ambiguous = bridge();
    ambiguous.seasons[1]
        .titles
        .push("Shared Exact Name".to_string());
    ambiguous.seasons[2]
        .titles
        .push("Shared Exact Name".to_string());
    ambiguous.seasons[3]
        .titles
        .push(LONG_COUR_TITLES[3].to_string());

    let mut pack = whole_pack(None, &[]);
    pack.season_numbers.clear();
    pack.season = None;
    assert_eq!(
        resolve(
            &ambiguous,
            &title(SERIES_NAME),
            &official_episodes(true),
            &pack,
            &["Shared Exact Name".to_string()],
            None,
        ),
        NumberingResolution::UnresolvedPack
    );

    // The ambiguous cour name blocks the absolute reading too. A release that
    // names a cour is numbered within that cour, so when the name answers to
    // two of them the series-wide absolute reading is not a safe fallback —
    // it is a different episode. Refuse instead.
    let episodic = resolve(
        &ambiguous,
        &title(SERIES_NAME),
        &official_episodes(true),
        &absolute_only_parse(5),
        &[
            "Shared Exact Name".to_string(),
            LONG_COUR_TITLES[3].to_string(),
        ],
        None,
    );
    assert!(
        episodic.is_ambiguous(),
        "an ambiguous cour name must refuse the release, got {episodic:?}"
    );
    assert_eq!(episodic.resolved(), None);
    assert_ne!(episodic, NumberingResolution::Unchanged);
}

#[test]
fn exact_entry_remains_authoritative_when_indexes_duplicate() {
    let mut duplicated = bridge();
    duplicated.seasons[2].index = 2;
    let resolution = resolve(
        &duplicated,
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(2), &[8]),
        &["Lantern Verge Glass Meridian".to_string()],
        None,
    );
    assert_eq!(
        resolution
            .resolved()
            .expect("exact cour candidate")
            .episode_numbers,
        vec![34]
    );
    assert!(matches!(exact_cour_title_match(
            SERIES_NAME,
            &duplicated,
            &["Lantern Verge Glass Meridian".to_string()],
        ), ExactCourTitleMatch::Unique(cour) if std::ptr::eq(cour, &duplicated.seasons[2])));
}

#[test]
fn bounded_cour_packs_do_not_discard_conflicting_season_restrictions() {
    let mut pack = whole_pack(Some(2), &[1, 2]);
    pack.season_numbers = vec![2, 3];
    assert_matches!(
        resolve(
            &bridge(),
            &title(SERIES_NAME),
            &official_episodes(true),
            &pack,
            &[],
            None
        ),
        NumberingResolution::UnresolvedPack
    );
    pack.season_numbers = vec![2];
    assert_matches!(
        resolve(
            &bridge(),
            &title(SERIES_NAME),
            &official_episodes(true),
            &pack,
            &[COUR_TITLES[2].to_string()],
            None
        ),
        NumberingResolution::UnresolvedPack
    );
}

#[test]
fn explicit_cour_lists_keep_exact_coverage_and_reject_reused_catalog_ids() {
    let mut episodes = official_episodes(true);
    let mut pack = whole_pack(Some(2), &[]);
    pack.season_numbers = vec![2, 3];
    pack.is_multi_season = true;
    let resolution = resolve(&bridge(), &title(SERIES_NAME), &episodes, &pack, &[], None);
    let candidate = resolution.resolved().expect("closed cours two and three");
    assert_eq!(candidate.episode_numbers, (15..=36).collect::<Vec<_>>());
    episodes[26].id = episodes[14].id.clone();
    assert_matches!(
        resolve(&bridge(), &title(SERIES_NAME), &episodes, &pack, &[], None),
        NumberingResolution::UnresolvedPack
    );
}

#[test]
fn identical_official_multi_season_packs_need_no_community_projection() {
    let mut bridge = bridge();
    bridge.seasons.truncate(2);
    let mut episodes = Vec::new();
    for cour in &mut bridge.seasons {
        cour.ranges[0].tvdb_season = cour.index;
        cour.ranges[0].tvdb_episode_start = 1;
        cour.ranges[0].tvdb_episode_end = cour.episode_count;
        for number in 1..=cour.episode_count.unwrap() {
            episodes.push(episode(
                &format!("s{}e{number}", cour.index),
                cour.index as u32,
                number as u32,
                None,
                "",
            ));
        }
    }
    let mut pack = whole_pack(Some(1), &[]);
    pack.season_numbers = vec![1, 2];
    pack.is_multi_season = true;
    assert_eq!(
        resolve(&bridge, &title(SERIES_NAME), &episodes, &pack, &[], None),
        NumberingResolution::Unchanged
    );
}

#[test]
fn multi_season_official_pack_disagreement_is_unresolved() {
    let mut episodes = official_episodes(true);
    episodes.extend((1..=3).map(|number| episode(&format!("s2-{number}"), 2, number, None, "")));
    let mut pack = whole_pack(Some(1), &[]);
    pack.season_numbers = vec![1, 2];
    pack.is_multi_season = true;
    assert_matches!(
        resolve(&bridge(), &title(SERIES_NAME), &episodes, &pack, &[], None),
        NumberingResolution::UnresolvedPack
    );
}

#[test]
fn only_explicit_series_packs_preserve_unqualified_scope() {
    let mut series = whole_pack(None, &[]);
    series.season_numbers.clear();
    series.is_series_pack = true;
    assert_eq!(
        resolve(
            &bridge(),
            &title(SERIES_NAME),
            &official_episodes(true),
            &series,
            &[],
            None
        ),
        NumberingResolution::Unchanged
    );

    let mut extra = whole_pack(Some(3), &[]);
    extra.is_season_extra = true;
    assert_matches!(
        resolve(
            &bridge(),
            &title(SERIES_NAME),
            &official_episodes(true),
            &extra,
            &[],
            None
        ),
        NumberingResolution::UnresolvedPack
    );
}

#[test]
fn malformed_community_ranges_are_rejected_before_projection() {
    let source = bridge().seasons[2].clone();
    let cases = [
        (
            "gap",
            vec![AnimeCommunitySeasonRange {
                community_episode_start: 2,
                ..source.ranges[0].clone()
            }],
        ),
        (
            "overlap",
            vec![
                source.ranges[0].clone(),
                AnimeCommunitySeasonRange {
                    community_episode_start: 2,
                    community_episode_end: Some(3),
                    tvdb_episode_start: 28,
                    tvdb_episode_end: Some(29),
                    ..source.ranges[0].clone()
                },
            ],
        ),
        (
            "outside count",
            vec![AnimeCommunitySeasonRange {
                community_episode_end: Some(11),
                tvdb_episode_end: Some(37),
                ..source.ranges[0].clone()
            }],
        ),
        (
            "open source",
            vec![AnimeCommunitySeasonRange {
                community_episode_end: None,
                ..source.ranges[0].clone()
            }],
        ),
        (
            "open destination",
            vec![AnimeCommunitySeasonRange {
                tvdb_episode_end: None,
                ..source.ranges[0].clone()
            }],
        ),
        (
            "duplicate destination",
            vec![
                AnimeCommunitySeasonRange {
                    community_episode_end: Some(5),
                    tvdb_episode_end: Some(31),
                    ..source.ranges[0].clone()
                },
                AnimeCommunitySeasonRange {
                    community_episode_start: 6,
                    tvdb_episode_start: 27,
                    ..source.ranges[0].clone()
                },
            ],
        ),
        (
            "mismatched span",
            vec![AnimeCommunitySeasonRange {
                tvdb_episode_start: i32::MAX,
                tvdb_episode_end: Some(i32::MAX),
                ..source.ranges[0].clone()
            }],
        ),
    ];
    for (name, ranges) in cases {
        let mut season = source.clone();
        season.ranges = ranges;
        assert!(complete_community_projection(&season).is_none(), "{name}");
    }
}

#[test]
fn whole_cour_packs_reject_missing_duplicate_and_cross_season_catalog_rows() {
    let pack = whole_pack(Some(3), &[]);
    let missing = official_episodes(true)
        .into_iter()
        .filter(|episode| episode.id != "ep-28")
        .collect::<Vec<_>>();
    assert_matches!(
        resolve(&bridge(), &title(SERIES_NAME), &missing, &pack, &[], None),
        NumberingResolution::UnresolvedPack
    );

    let mut duplicate = official_episodes(true);
    duplicate.push(duplicate[26].clone());
    assert_matches!(
        resolve(&bridge(), &title(SERIES_NAME), &duplicate, &pack, &[], None),
        NumberingResolution::UnresolvedPack
    );

    let mut split = bridge();
    split.seasons[2].ranges = vec![
        AnimeCommunitySeasonRange {
            community_episode_start: 1,
            community_episode_end: Some(5),
            tvdb_season: 1,
            tvdb_episode_start: 27,
            tvdb_episode_end: Some(31),
        },
        AnimeCommunitySeasonRange {
            community_episode_start: 6,
            community_episode_end: Some(10),
            tvdb_season: 2,
            tvdb_episode_start: 1,
            tvdb_episode_end: Some(5),
        },
    ];
    let mut multi_season = official_episodes(true);
    multi_season
        .extend((1..=5).map(|number| episode(&format!("split-{number}"), 2, number, None, "")));
    assert_matches!(
        resolve(&split, &title(SERIES_NAME), &multi_season, &pack, &[], None),
        NumberingResolution::UnresolvedPack
    );
}

// ── TVDB alternate-order bridges (non-anime series) ───────────────────────
//
// A synthetic ordinary series: TVDB's official season 1 runs E24..E28, while
// the alternate order the release groups follow numbers the same five episodes
// E25..E29 — a one-episode shift introduced partway through the season, which
// is exactly the `S01E27E28` = official 26+27 case.

mod alternate_order {
    use super::*;
    use std::assert_matches;

    const ALT_SERIES_NAME: &str = "Harbor Kiln";
    const OFFICIAL_EPISODE_TITLES: [&str; 5] = [
        "Lantern Pass",
        "Salt Marsh Relay",
        "Quarry Signal Tower",
        "Tin Roof Choir",
        "Winter Ferry Landing",
    ];

    fn series_title() -> Title {
        let mut title = title(ALT_SERIES_NAME);
        title.facet = MediaFacet::Series;
        title
    }

    fn alternate_episodes() -> Vec<Episode> {
        (24..=28u32)
            .map(|number| {
                let mut row = episode(
                    &format!("alt-ep-{number}"),
                    1,
                    number,
                    None,
                    &format!("2026-01-{:02}", number - 20),
                );
                row.title = Some(OFFICIAL_EPISODE_TITLES[(number - 24) as usize].to_string());
                row
            })
            .collect()
    }

    /// Alternate E25..E29 map onto official E24..E28 of the same season.
    fn alternate_bridge() -> AnimeNumberingBridge {
        AnimeNumberingBridge {
            generated_on: "alternate".to_string(),
            corroborating_order: Some("alternate".to_string()),
            source: scryer_domain::NumberingBridgeSource::TvdbAlternate,
            seasons: vec![AnimeCommunitySeason {
                season_number: None,
                display_title: None,
                index: 1,
                anidb_id: None,
                anilist_id: None,
                mal_id: None,
                titles: Vec::new(),
                ranges: vec![AnimeCommunitySeasonRange {
                    community_episode_start: 25,
                    community_episode_end: Some(29),
                    tvdb_season: 1,
                    tvdb_episode_start: 24,
                    tvdb_episode_end: Some(28),
                }],
                absolute_start: None,
                contiguous_absolute_start: None,
                episode_count: None,
            }],
        }
    }

    fn alternate_parse(raw: &str, season: u32, episodes: &[u32]) -> ParsedEpisodeMetadata {
        ParsedEpisodeMetadata {
            season: Some(season),
            episode_numbers: episodes.to_vec(),
            raw: Some(raw.to_string()),
            ..Default::default()
        }
    }

    fn resolve_alternate(
        title: &Title,
        parsed: &ParsedEpisodeMetadata,
        forced: bool,
    ) -> NumberingResolution {
        let bridge = alternate_bridge();
        let episodes = alternate_episodes();
        resolve_numbering(&NumberingInput {
            bridge: &bridge,
            title,
            episodes: &episodes,
            parsed,
            parsed_title_variants: &[ALT_SERIES_NAME.to_string()],
            reference_date: None,
            forced_alternate_numbering: forced,
            uncorroborated_is_ambiguous: false,
        })
    }

    #[test]
    fn an_episode_title_corroborates_the_alternate_reading() {
        // Alternate S01E27E28 is official E26 ("Quarry Signal Tower") + E27
        // ("Tin Roof Choir"); the release names the first of them.
        let parsed = alternate_parse(
            "Harbor Kiln S01E27E28 Quarry Signal Tower 1080p WEB-DL",
            1,
            &[27, 28],
        );
        let resolution = resolve_alternate(&series_title(), &parsed, false);
        let candidate = resolution.resolved().expect("resolved");
        assert_eq!(candidate.kind, NumberingCandidateKind::Alternate);
        assert_eq!(candidate.season, 1);
        assert_eq!(candidate.episode_numbers, vec![26, 27]);
        assert!(candidate.covers_episode_id("alt-ep-26"));
        assert!(candidate.covers_episode_id("alt-ep-27"));
    }

    #[test]
    fn an_uncorroborated_alternate_reading_is_left_unchanged() {
        // Nothing in the release text tells the two readings of `S01E27E28`
        // apart, so the literal one stands. It must NOT come back `Ambiguous`:
        // downstream that is a veto, and it would hold or reject ordinary
        // official-numbered releases for every series with a differing TVDB
        // order.
        let parsed = alternate_parse("Harbor Kiln S01E27E28 1080p WEB-DL", 1, &[27, 28]);
        let resolution = resolve_alternate(&series_title(), &parsed, false);
        assert_matches!(resolution, NumberingResolution::Unchanged, "{resolution:?}");
    }

    /// The regression guard for the veto above: a plain official-numbered
    /// release of a series that merely *has* a TVDB alternate bridge must pass
    /// through untouched, exactly as it did before any bridge existed.
    #[test]
    fn a_plain_official_release_of_a_bridged_series_is_left_unchanged() {
        let parsed = alternate_parse("Harbor Kiln S01E05 1080p WEB-DL", 1, &[5]);
        let resolution = resolve_alternate(&series_title(), &parsed, false);
        assert_matches!(resolution, NumberingResolution::Unchanged, "{resolution:?}");
        assert!(resolution.resolved().is_none(), "{resolution:?}");
        assert!(!resolution.is_ambiguous(), "{resolution:?}");
    }

    #[test]
    fn a_release_naming_the_literal_readings_episode_keeps_the_literal_reading() {
        // "Tin Roof Choir" is official E27 — the literal reading of `S01E27`.
        // Naming it must not license the alternate reading onto E26; the
        // literal reading simply stands.
        let parsed = alternate_parse("Harbor Kiln S01E27 Tin Roof Choir 1080p WEB-DL", 1, &[27]);
        let resolution = resolve_alternate(&series_title(), &parsed, false);
        assert_matches!(resolution, NumberingResolution::Unchanged, "{resolution:?}");
    }

    #[test]
    fn pinning_the_title_to_the_alternate_order_resolves_without_corroboration() {
        let parsed = alternate_parse("Harbor Kiln S01E27E28 1080p WEB-DL", 1, &[27, 28]);
        let resolution = resolve_alternate(&series_title(), &parsed, true);
        let candidate = resolution.resolved().expect("resolved");
        assert_eq!(candidate.episode_numbers, vec![26, 27]);
    }

    #[test]
    fn an_impossible_literal_reading_resolves_on_the_alternate_one_alone() {
        // Alternate E29 is official E28; there is no official E29 in the
        // catalog, so the literal reading is not a competing answer.
        let parsed = alternate_parse("Harbor Kiln S01E29 1080p WEB-DL", 1, &[29]);
        let resolution = resolve_alternate(&series_title(), &parsed, false);
        let candidate = resolution.resolved().expect("resolved");
        assert_eq!(candidate.episode_numbers, vec![28]);
    }

    #[test]
    fn an_alternate_reading_that_agrees_with_the_literal_one_changes_nothing() {
        // Alternate E25 and official E24 are different numbers, but alternate
        // E24 maps to nothing, so a release of official E24 read literally is
        // the only reading and nothing downstream changes.
        let parsed = alternate_parse("Harbor Kiln S01E24 1080p WEB-DL", 1, &[24]);
        assert_eq!(
            resolve_alternate(&series_title(), &parsed, false),
            NumberingResolution::Unchanged
        );
    }

    #[test]
    fn the_operator_setting_is_read_off_the_titles_tag_bag() {
        let mut pinned = series_title();
        assert!(!crate::anime_numbering::title_forces_alternate_numbering(
            &pinned
        ));
        pinned.tags.push(format!(
            "{}dvd",
            scryer_domain::RELEASE_NUMBERING_TAG_PREFIX
        ));
        assert!(crate::anime_numbering::title_forces_alternate_numbering(
            &pinned
        ));
        // `official` pins the catalog's own numbering, which is not a forced
        // alternate reading.
        pinned.tags.clear();
        pinned.tags.push(format!(
            "{}official",
            scryer_domain::RELEASE_NUMBERING_TAG_PREFIX
        ));
        assert!(!crate::anime_numbering::title_forces_alternate_numbering(
            &pinned
        ));
    }

    /// The regression that guards the anime lane: a community reading whose
    /// literal reading lands on no catalog episode resolves with no further
    /// corroboration, exactly as it did before alternate orders existed.
    #[test]
    fn an_anime_community_bridge_still_resolves_without_corroboration() {
        let bridge = bridge();
        let episodes = official_episodes(true);
        let anime = title(SERIES_NAME);
        // Community season 2 episode 3 is TVDB S01E17.
        let parsed = parsed(Some(2), &[3]);
        let resolution = resolve_numbering(&NumberingInput {
            bridge: &bridge,
            title: &anime,
            episodes: &episodes,
            parsed: &parsed,
            parsed_title_variants: &[SERIES_NAME.to_string()],
            reference_date: None,
            forced_alternate_numbering: false,
            uncorroborated_is_ambiguous: false,
        });
        let candidate = resolution.resolved().expect("resolved");
        assert_eq!(candidate.kind, NumberingCandidateKind::Community);
        assert_eq!(candidate.episode_numbers, vec![17]);
    }
}

// ── franchise names spelled apart from the cour titles ────────────────────

/// Three TVDB seasons of twelve with absolute numbers, `ep-<season>-<number>`.
fn three_season_catalog() -> Vec<Episode> {
    (1..=36u32)
        .map(|absolute| {
            let season = absolute.div_ceil(12);
            let number = (absolute - 1) % 12 + 1;
            episode(
                &format!("ep-{season}-{number}"),
                season,
                number,
                Some(absolute),
                "",
            )
        })
        .collect()
}

/// Three community cours that coincide with the three TVDB seasons.
fn three_cour_bridge(cour_titles: [&[&str]; 3]) -> AnimeNumberingBridge {
    let seasons = cour_titles
        .iter()
        .enumerate()
        .map(|(offset, titles)| {
            let index = i32::try_from(offset).expect("small index") + 1;
            AnimeCommunitySeason {
                season_number: None,
                display_title: None,
                index,
                anidb_id: None,
                anilist_id: None,
                mal_id: None,
                titles: titles.iter().map(|title| (*title).to_string()).collect(),
                ranges: vec![AnimeCommunitySeasonRange {
                    community_episode_start: 1,
                    community_episode_end: Some(12),
                    tvdb_season: index,
                    tvdb_episode_start: 1,
                    tvdb_episode_end: Some(12),
                }],
                absolute_start: Some((index - 1) * 12 + 1),
                contiguous_absolute_start: None,
                episode_count: Some(12),
            }
        })
        .collect();
    AnimeNumberingBridge {
        source: Default::default(),
        generated_on: "2026-09-26".to_string(),
        corroborating_order: None,
        seasons,
    }
}

/// Catalog names that differ from the first cour's title only in how they are
/// written, each paired with that cour's titles and the bare franchise name a
/// release carries.
const FRANCHISE_SPELLINGS: [(&str, &[&str], &str); 7] = [
    (
        "[Lantern Verge] - [Mein*Star]",
        &["Lantern Verge: Mein Star", "Lantern Verge"],
        "Lantern Verge",
    ),
    (
        "I`ll Hold the Lantern",
        &["I'll Hold the Lantern"],
        "I'll Hold the Lantern",
    ),
    (
        "I’ll Hold the Lantern",
        &["I'll Hold the Lantern"],
        "I'll Hold the Lantern",
    ),
    ("“Cinder” Atlas", &["\"Cinder\" Atlas"], "Cinder Atlas"),
    (
        "Cinder Atlas: Ember Tide",
        &["Cinder Atlas Ember Tide", "Cinder Atlas"],
        "Cinder Atlas",
    ),
    (
        "Cinder Atlas：Ember Tide",
        &["Cinder Atlas - Ember Tide", "Cinder Atlas"],
        "Cinder Atlas",
    ),
    ("Cinder Átlas", &["Cinder Atlas"], "Cinder Atlas"),
];

fn later_cours(first: &'static [&'static str]) -> [&'static [&'static str]; 3] {
    [
        first,
        &["Lantern Verge 2nd Season", "Cinder Atlas Season 2"],
        &[
            "Lantern Verge: Glass Meridian",
            "Cinder Atlas: Glass Meridian",
        ],
    ]
}

fn anchored_index(
    bridge: &AnimeNumberingBridge,
    series: &Title,
    parsed: &ParsedEpisodeMetadata,
    variants: &[String],
) -> Option<i32> {
    let episodes = three_season_catalog();
    anchored_community_season(&NumberingInput {
        bridge,
        title: series,
        episodes: &episodes,
        parsed,
        parsed_title_variants: variants,
        reference_date: None,
        forced_alternate_numbering: false,
        uncorroborated_is_ambiguous: false,
    })
    .map(|season| season.index)
}

/// The catalog spells the series one way, the first cour's title another,
/// and a release names the bare franchise. That is the series' own name, so
/// it anchors to no cour, and `S02E01` / `S03E01` keep the season they state.
#[test]
fn a_franchise_name_spelled_apart_from_the_first_cour_keeps_the_stated_season() {
    for (canonical, first_cour, franchise) in FRANCHISE_SPELLINGS {
        let bridge = three_cour_bridge(later_cours(first_cour));
        let series = title(canonical);
        let variants = vec![canonical.to_string(), franchise.to_string()];
        for season in [1_u32, 2, 3] {
            let resolution = resolve(
                &bridge,
                &series,
                &three_season_catalog(),
                &parsed(Some(season), &[1]),
                &variants,
                None,
            );
            assert_eq!(
                resolution,
                NumberingResolution::Unchanged,
                "{canonical} / {franchise} S{season:02}E01"
            );
        }
        assert_eq!(
            anchored_index(&bridge, &series, &absolute_only_parse(13), &variants),
            None,
            "{canonical}: the bare franchise name anchored a cour"
        );
    }
}

/// A catalog name in a language the bridge does not carry at all shares no
/// spelling with any cour. The bare franchise name is still recognisable as
/// the stem every cour's title grows from, so it anchors nothing; and even a
/// name that does match the first cour yields to an explicit `S02`.
#[test]
fn a_canonical_name_the_bridge_does_not_carry_still_keeps_the_stated_season() {
    let bridge = three_cour_bridge([
        &["Lantern Verge"],
        &["Lantern Verge 2nd Season"],
        &["Lantern Verge: Glass Meridian"],
    ]);
    let series = title("Фонарь на грани");
    let variants = vec!["Lantern Verge".to_string()];

    for season in [2_u32, 3] {
        assert_eq!(
            resolve(
                &bridge,
                &series,
                &three_season_catalog(),
                &parsed(Some(season), &[1]),
                &variants,
                None,
            ),
            NumberingResolution::Unchanged,
            "S{season:02}E01"
        );
    }
    assert_eq!(
        anchored_index(&bridge, &series, &absolute_only_parse(13), &variants),
        None
    );
}

/// A season token that contradicts the named cour wins over the name for a
/// single episode, the way it already does for packs: `S03E02` under cour 2's
/// title is read by its season token, not as cour 2's second episode. Every
/// cour of this fixture lands in TVDB season 1, so `3` is neither `1`, cour
/// 2's own index, nor a TVDB season it lands in.
#[test]
fn an_explicit_season_that_contradicts_the_named_cour_wins() {
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(3), &[2]),
        &["Lantern Verge Ember Circuit".to_string()],
        None,
    );

    let candidate = resolution.resolved().expect("community candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Community);
    assert_eq!(candidate.episode_numbers, vec![28]);

    // The cour's own index agrees with the name and keeps the anchor.
    let resolution = resolve(
        &bridge(),
        &title(SERIES_NAME),
        &official_episodes(true),
        &parsed(Some(2), &[2]),
        &["Lantern Verge Ember Circuit".to_string()],
        None,
    );
    let candidate = resolution.resolved().expect("title-anchored candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::TitleAnchored);
    assert_eq!(candidate.episode_numbers, vec![16]);
}

/// Loosening the franchise comparison must not cost a genuine cour name its
/// anchor, whichever way the catalog spells the series.
#[test]
fn a_genuine_cour_name_still_anchors_beside_a_loosely_spelled_franchise() {
    for canonical in ["[Lantern Verge] - [Mein*Star]", "Фонарь на грани"] {
        let bridge = three_cour_bridge([
            &["Lantern Verge: Mein Star", "Lantern Verge"],
            &["Lantern Verge Season 2", "Lantern Verge 2nd Season"],
            &["Lantern Verge: Glass Meridian"],
        ]);
        let series = title(canonical);
        for (variant, expected) in [
            ("Lantern Verge Season 2", 2),
            ("Lantern Verge 2nd Season", 2),
            ("Lantern Verge Glass Meridian", 3),
            ("Lantern Verge - Glass*Meridian", 3),
        ] {
            let variants = vec![canonical.to_string(), variant.to_string()];
            assert_eq!(
                anchored_index(&bridge, &series, &absolute_only_parse(3), &variants),
                Some(expected),
                "{canonical} / {variant}"
            );
        }
    }
}

/// A leading run of the series' own name is the franchise; the same words
/// followed by more are not. `Lantern Verge 2` is not inside `Lantern Verge`.
#[test]
fn only_a_leading_run_of_the_series_name_counts_as_the_franchise() {
    let bridge = three_cour_bridge([
        &["Lantern Verge: Mein Star"],
        &["Lantern Verge 2"],
        &["Lantern Verge: Glass Meridian"],
    ]);
    let series = title("Lantern Verge Mein Star");

    assert_eq!(
        anchored_index(
            &bridge,
            &series,
            &absolute_only_parse(3),
            &["Lantern Verge".to_string()]
        ),
        None
    );
    assert_eq!(
        anchored_index(
            &bridge,
            &series,
            &absolute_only_parse(3),
            &["Lantern Verge 2".to_string()]
        ),
        Some(2)
    );
}

/// Two cours whose titles differ only by punctuation are one name to the
/// loose comparison, so naming it pins neither and refuses the release.
#[test]
fn cour_titles_differing_only_by_punctuation_are_ambiguous() {
    let bridge = three_cour_bridge([
        &["Lantern Verge"],
        &["Lantern Verge: Ember Circuit"],
        &["Lantern Verge - Ember*Circuit"],
    ]);
    let variants = vec!["Lantern Verge Ember Circuit".to_string()];

    assert!(matches!(
        exact_cour_title_match(SERIES_NAME, &bridge, &variants),
        ExactCourTitleMatch::Ambiguous
    ));
    let resolution = resolve(
        &bridge,
        &title(SERIES_NAME),
        &three_season_catalog(),
        &parsed(Some(1), &[3]),
        &variants,
        None,
    );
    assert!(resolution.is_ambiguous(), "{resolution:?}");
}

/// A release that names only the franchise and carries a bare number has no
/// cour to be read within, so the catalog's own absolute reading places it.
/// That is the ordinary shape of an absolute-numbered release and stays
/// resolvable; only a name that collides between cours refuses.
#[test]
fn a_bare_franchise_name_with_an_absolute_number_reads_absolutely() {
    let (canonical, first_cour, franchise) = FRANCHISE_SPELLINGS[0];
    let bridge = three_cour_bridge(later_cours(first_cour));
    let resolution = resolve(
        &bridge,
        &title(canonical),
        &three_season_catalog(),
        &absolute_only_parse(13),
        &[canonical.to_string(), franchise.to_string()],
        None,
    );

    let candidate = resolution.resolved().expect("absolute candidate");
    assert_eq!(candidate.kind, NumberingCandidateKind::Absolute);
    assert_eq!(candidate.episode_ids, vec!["ep-2-1".to_string()]);
}

/// TVDB keeps the first two cours in season 1 and gives the third its own
/// season 2; the catalog follows TVDB.
fn split_cour_catalog_and_bridge() -> (Vec<Episode>, AnimeNumberingBridge) {
    let mut episodes = Vec::new();
    for (season, length) in [(1_u32, 24_u32), (2, 12)] {
        for number in 1..=length {
            episodes.push(episode(
                &format!("ep-{season}-{number}"),
                season,
                number,
                None,
                "",
            ));
        }
    }
    let cour = |index: i32, title: &str, tvdb_season: i32, tvdb_start: i32| AnimeCommunitySeason {
        season_number: None,
        display_title: None,
        index,
        anidb_id: None,
        anilist_id: None,
        mal_id: None,
        titles: vec![title.to_string()],
        ranges: vec![AnimeCommunitySeasonRange {
            community_episode_start: 1,
            community_episode_end: Some(12),
            tvdb_season,
            tvdb_episode_start: tvdb_start,
            tvdb_episode_end: Some(tvdb_start + 11),
        }],
        absolute_start: None,
        contiguous_absolute_start: None,
        episode_count: Some(12),
    };
    let bridge = AnimeNumberingBridge {
        source: Default::default(),
        generated_on: "2026-09-26".to_string(),
        corroborating_order: None,
        seasons: vec![
            cour(1, "Lantern Verge", 1, 1),
            cour(2, "Lantern Verge: Ember Circuit", 1, 13),
            cour(3, "Lantern Verge: Glass Meridian", 2, 1),
        ],
    };
    (episodes, bridge)
}

/// A cour TVDB records as its own season is released under that season
/// number. `Glass Meridian S02E05` names cour 3, which TVDB keeps as season
/// 2, so `S02` agrees with the name and the release stays on S02E05 rather
/// than being read as community season 2 (official S01E17).
#[test]
fn a_season_token_matching_the_named_cours_tvdb_season_keeps_the_anchor() {
    let (episodes, bridge) = split_cour_catalog_and_bridge();
    let series = title(SERIES_NAME);
    let parse = parsed(Some(2), &[5]);
    let variants = vec![
        SERIES_NAME.to_string(),
        "Lantern Verge Glass Meridian".to_string(),
    ];
    let input = NumberingInput {
        bridge: &bridge,
        title: &series,
        episodes: &episodes,
        parsed: &parse,
        parsed_title_variants: &variants,
        reference_date: None,
        forced_alternate_numbering: false,
        uncorroborated_is_ambiguous: false,
    };

    let anchored = title_anchored_candidates(&input);
    assert_eq!(anchored.len(), 1, "{anchored:?}");
    assert_eq!(anchored[0].episode_ids, vec!["ep-2-5".to_string()]);
    assert_eq!(resolve_numbering(&input), NumberingResolution::Unchanged);

    // Cour 1 lands only in TVDB season 1, so `S02` still contradicts it.
    let parse = parsed(Some(2), &[1]);
    let named_first = three_cour_bridge([
        &["Lantern Verge: Mein Star"],
        &["Lantern Verge 2nd Season"],
        &["Lantern Verge: Glass Meridian"],
    ]);
    let catalog = three_season_catalog();
    let series = title("Фонарь на грани");
    let input = NumberingInput {
        bridge: &named_first,
        title: &series,
        episodes: &catalog,
        parsed: &parse,
        parsed_title_variants: &["Lantern Verge Mein Star".to_string()],
        reference_date: None,
        forced_alternate_numbering: false,
        uncorroborated_is_ambiguous: false,
    };
    assert!(title_anchored_candidates(&input).is_empty());
    assert_eq!(resolve_numbering(&input), NumberingResolution::Unchanged);
}

/// The catalog writes the series with a trailing article (`Lantern, The`),
/// the first cour with a leading one, and the parsed variants arrive in the
/// lookup form that moves the article to the front. Both sides are read the
/// same way, so the franchise name anchors nothing and a genuine cour name
/// still anchors uniquely.
#[test]
fn a_trailing_article_canonical_is_still_the_franchise() {
    let bridge = three_cour_bridge([&["The Lantern"], &["Ember Circuit"], &["Glass Meridian"]]);
    let canonical = "Lantern, The";
    let projected = crate::app_usecase_rss::normalize_for_matching(canonical);

    assert!(matches!(
        exact_cour_title_match(canonical, &bridge, std::slice::from_ref(&projected)),
        ExactCourTitleMatch::None
    ));
    assert!(matches!(exact_cour_title_match(
            canonical,
            &bridge,
            &[projected.clone(), "Ember Circuit".to_string()]
        ), ExactCourTitleMatch::Unique(cour) if cour.index == 2));
    assert_eq!(
        resolve(
            &bridge,
            &title(canonical),
            &three_season_catalog(),
            &parsed(Some(2), &[1]),
            &[projected, "The Lantern".to_string()],
            None,
        ),
        NumberingResolution::Unchanged
    );
}

/// The lookup form drops a `*` without a word break, so a release written
/// `Lantern*Verge` arrives as the single word `lanternverge`. It is still the
/// stem every cour title grows from, so it anchors nothing.
#[test]
fn a_franchise_stem_run_together_by_punctuation_is_still_the_stem() {
    let bridge = three_cour_bridge([
        &["Lantern Verge"],
        &["Lantern Verge 2nd Season"],
        &["Lantern Verge: Glass Meridian"],
    ]);
    let series = title("Фонарь на грани");

    assert_eq!(
        anchored_index(
            &bridge,
            &series,
            &absolute_only_parse(13),
            &["Lantern*Verge".to_string()]
        ),
        None
    );
    // A word cut inside a title word is not a stem.
    assert_eq!(
        anchored_index(
            &bridge,
            &series,
            &absolute_only_parse(3),
            &["Lantern Verge 2nd*Season".to_string()]
        ),
        Some(2)
    );
}

// ── contested community indexes ───────────────────────────────────────────
//
// A synthetic series whose community cours split TVDB seasons: TVDB carries
// seasons of 23, 24 and 14 episodes, while the community numbers six cours.
// Community index 3 is a real TVDB season too, but it lands in TVDB season 2,
// so `S03E05` has two valid readings and only corroboration may move it off
// the literal one.

mod contested_community_index {
    use super::*;

    const CONTESTED_SERIES_NAME: &str = "Hollow Bell";
    const COMMUNITY_TARGET_TITLE: &str = "Cinder Lighthouse Vigil";
    const LITERAL_TARGET_TITLE: &str = "Paper Kite Armistice";

    fn season_rows(season: u32, count: u32, first_aired: NaiveDate) -> Vec<Episode> {
        (1..=count)
            .map(|number| {
                let aired = first_aired + chrono::Duration::days(i64::from(number - 1) * 7);
                episode(
                    &format!("hb-s{season}-e{number}"),
                    season,
                    number,
                    None,
                    &aired.format("%Y-%m-%d").to_string(),
                )
            })
            .collect()
    }

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("valid date")
    }

    /// TVDB S1 (23, from 2016), S2 (24, from 2019), S3 (14, from 2023).
    /// S2E5 aired 2019-02-03; S3E5 aired 2023-04-30.
    fn contested_catalog() -> Vec<Episode> {
        let mut rows = season_rows(1, 23, date(2016, 1, 3));
        rows.extend(season_rows(2, 24, date(2019, 1, 6)));
        rows.extend(season_rows(3, 14, date(2023, 4, 2)));
        for row in &mut rows {
            if row.id == "hb-s2-e5" {
                row.title = Some(COMMUNITY_TARGET_TITLE.to_string());
            } else if row.id == "hb-s3-e5" {
                row.title = Some(LITERAL_TARGET_TITLE.to_string());
            }
        }
        rows
    }

    fn range(
        community_start: i32,
        community_end: i32,
        tvdb_season: i32,
        tvdb_start: i32,
        tvdb_end: i32,
    ) -> AnimeCommunitySeasonRange {
        AnimeCommunitySeasonRange {
            community_episode_start: community_start,
            community_episode_end: Some(community_end),
            tvdb_season,
            tvdb_episode_start: tvdb_start,
            tvdb_episode_end: Some(tvdb_end),
        }
    }

    fn cour(
        index: i32,
        anidb_id: Option<i64>,
        anilist_id: Option<i64>,
        title: &str,
        ranges: Vec<AnimeCommunitySeasonRange>,
        episode_count: i32,
    ) -> AnimeCommunitySeason {
        AnimeCommunitySeason {
            season_number: None,
            display_title: None,
            index,
            anidb_id,
            anilist_id,
            mal_id: anilist_id,
            titles: vec![title.to_string()],
            ranges,
            absolute_start: None,
            contiguous_absolute_start: None,
            episode_count: Some(episode_count),
        }
    }

    /// The production shape, including its warts: cour 3 carries two
    /// overlapping ranges onto the same TVDB episodes and an episode count
    /// that overstates them, and cours 5 and 6 cover the same TVDB season.
    fn contested_bridge() -> AnimeNumberingBridge {
        AnimeNumberingBridge {
            source: Default::default(),
            generated_on: "2026-10-23".to_string(),
            corroborating_order: None,
            seasons: vec![
                cour(
                    1,
                    Some(81_001),
                    Some(82_001),
                    "Hollow Bell",
                    vec![range(1, 11, 1, 1, 11)],
                    11,
                ),
                cour(
                    2,
                    Some(81_002),
                    Some(82_002),
                    "Hollow Bell: Second Toll",
                    vec![range(1, 12, 1, 12, 23)],
                    12,
                ),
                cour(
                    3,
                    Some(81_003),
                    Some(82_003),
                    "Hollow Bell: Ashen Tide",
                    vec![range(1, 12, 2, 1, 12), range(2, 13, 2, 1, 12)],
                    24,
                ),
                cour(
                    4,
                    Some(81_004),
                    Some(82_004),
                    "Hollow Bell: Ashen Tide Part 2",
                    vec![range(1, 12, 2, 13, 24)],
                    12,
                ),
                cour(
                    5,
                    Some(81_005),
                    None,
                    "Hollow Bell: Quiet Belfry",
                    vec![range(1, 12, 3, 1, 12)],
                    12,
                ),
                cour(
                    6,
                    None,
                    Some(82_006),
                    "Hollow Bell: Quiet Belfry Season",
                    vec![range(1, 14, 3, 1, 14)],
                    14,
                ),
            ],
        }
    }

    fn contested_parse(raw: &str, season: u32, episodes: &[u32]) -> ParsedEpisodeMetadata {
        ParsedEpisodeMetadata {
            season: Some(season),
            episode_numbers: episodes.to_vec(),
            raw: Some(raw.to_string()),
            ..Default::default()
        }
    }

    fn resolve_contested(
        bridge: &AnimeNumberingBridge,
        episodes: &[Episode],
        parsed: &ParsedEpisodeMetadata,
        reference_date: Option<NaiveDate>,
    ) -> NumberingResolution {
        resolve(
            bridge,
            &title(CONTESTED_SERIES_NAME),
            episodes,
            parsed,
            &[CONTESTED_SERIES_NAME.to_string()],
            reference_date,
        )
    }

    #[test]
    fn an_uncorroborated_contested_community_index_keeps_the_literal_episode() {
        let episodes = contested_catalog();
        let mut parsed = contested_parse("Hollow Bell S03E05 1080p WEB-DL-NOGROUP", 3, &[5]);

        let resolution = resolve_contested(&contested_bridge(), &episodes, &parsed, None);
        assert_eq!(resolution, NumberingResolution::Unchanged);

        // Through the lane entry point the parse is left exactly as released.
        let resolution = translate_parsed_episode_numbering(
            &contested_bridge(),
            &title(CONTESTED_SERIES_NAME),
            &episodes,
            &mut parsed,
            &[CONTESTED_SERIES_NAME.to_string()],
            None,
        );
        assert_eq!(resolution, NumberingResolution::Unchanged);
        assert_eq!(parsed.season, Some(3));
        assert_eq!(parsed.episode_numbers, vec![5]);
    }

    #[test]
    fn a_reference_date_near_the_community_target_corroborates_it() {
        let episodes = contested_catalog();
        let parsed = contested_parse("Hollow Bell S03E05 1080p WEB-DL-NOGROUP", 3, &[5]);

        // Posted two days after S2E5 aired, four years before S3E5.
        let resolution = resolve_contested(
            &contested_bridge(),
            &episodes,
            &parsed,
            Some(date(2019, 2, 5)),
        );
        let candidate = resolution.resolved().expect("date-corroborated reading");
        assert_eq!(candidate.kind, NumberingCandidateKind::Community);
        assert_eq!(candidate.season, 2);
        assert_eq!(candidate.episode_ids, vec!["hb-s2-e5".to_string()]);

        // A date near the literal episode, or near neither, corroborates
        // nothing.
        for reference in [date(2023, 5, 2), date(2021, 6, 1)] {
            assert_eq!(
                resolve_contested(&contested_bridge(), &episodes, &parsed, Some(reference)),
                NumberingResolution::Unchanged,
                "reference date {reference}"
            );
        }
    }

    #[test]
    fn naming_the_community_targets_episode_title_corroborates_it() {
        let episodes = contested_catalog();
        let parsed = contested_parse(
            "Hollow Bell S03E05 Cinder Lighthouse Vigil 1080p WEB-DL-NOGROUP",
            3,
            &[5],
        );
        let resolution = resolve_contested(&contested_bridge(), &episodes, &parsed, None);
        let candidate = resolution.resolved().expect("title-corroborated reading");
        assert_eq!(candidate.kind, NumberingCandidateKind::Community);
        assert_eq!(candidate.episode_ids, vec!["hb-s2-e5".to_string()]);

        // Naming the literal episode keeps the literal reading.
        let literal = contested_parse(
            "Hollow Bell S03E05 Paper Kite Armistice 1080p WEB-DL-NOGROUP",
            3,
            &[5],
        );
        assert_eq!(
            resolve_contested(&contested_bridge(), &episodes, &literal, None),
            NumberingResolution::Unchanged
        );
    }

    #[test]
    fn a_contested_second_season_token_keeps_the_literal_episode() {
        let parsed = contested_parse("Hollow Bell S02E03 1080p WEB-DL-NOGROUP", 2, &[3]);
        assert_eq!(
            resolve_contested(&contested_bridge(), &contested_catalog(), &parsed, None),
            NumberingResolution::Unchanged
        );
    }

    #[test]
    fn a_community_index_past_the_tvdb_seasons_still_resolves_on_its_own() {
        // TVDB has no season 4, so community cour 4 competes with nothing.
        let parsed = contested_parse("Hollow Bell S04E02 1080p WEB-DL-NOGROUP", 4, &[2]);
        let resolution =
            resolve_contested(&contested_bridge(), &contested_catalog(), &parsed, None);
        let candidate = resolution.resolved().expect("uncontested reading");
        assert_eq!(candidate.kind, NumberingCandidateKind::Community);
        assert_eq!(candidate.episode_ids, vec!["hb-s2-e14".to_string()]);
    }

    #[test]
    fn a_cour_title_still_anchors_a_contested_index_without_corroboration() {
        let parsed = contested_parse("Hollow Bell Ashen Tide S03E05 1080p", 3, &[5]);
        let resolution = resolve(
            &contested_bridge(),
            &title(CONTESTED_SERIES_NAME),
            &contested_catalog(),
            &parsed,
            &["Hollow Bell Ashen Tide".to_string()],
            None,
        );
        let candidate = resolution.resolved().expect("title-anchored reading");
        assert_eq!(candidate.kind, NumberingCandidateKind::TitleAnchored);
        assert_eq!(candidate.episode_ids, vec!["hb-s2-e5".to_string()]);
    }

    #[test]
    fn duplicate_contested_indexes_keep_the_literal_episode_rather_than_holding() {
        let mut duplicated = contested_bridge();
        duplicated.seasons[3].index = 3;
        let parsed = contested_parse("Hollow Bell S03E05 1080p WEB-DL-NOGROUP", 3, &[5]);
        assert_eq!(
            resolve_contested(&duplicated, &contested_catalog(), &parsed, None),
            NumberingResolution::Unchanged
        );
    }

    /// TVDB S1–S5 is the original run (26 episodes a season, 2001–2005) and
    /// S17 a reboot (12 episodes, 2025); the bridge maps community cours 2–5
    /// onto the reboot.
    fn reboot_catalog() -> Vec<Episode> {
        let mut rows = Vec::new();
        for season in 1..=5u32 {
            let first_aired = date(2000 + i32::try_from(season).expect("small season"), 1, 7);
            rows.extend(season_rows(season, 26, first_aired));
        }
        rows.extend(season_rows(17, 12, date(2025, 4, 6)));
        rows
    }

    fn reboot_bridge() -> AnimeNumberingBridge {
        AnimeNumberingBridge {
            source: Default::default(),
            generated_on: "2026-10-23".to_string(),
            corroborating_order: None,
            seasons: vec![
                cour(
                    1,
                    Some(83_001),
                    None,
                    "Hollow Bell",
                    vec![range(1, 26, 1, 1, 26)],
                    26,
                ),
                cour(
                    2,
                    Some(83_002),
                    None,
                    "Hollow Bell Reborn",
                    vec![range(1, 3, 17, 1, 3)],
                    3,
                ),
                cour(
                    3,
                    Some(83_003),
                    None,
                    "Hollow Bell Reborn Act 2",
                    vec![range(1, 3, 17, 4, 6)],
                    3,
                ),
                cour(
                    4,
                    Some(83_004),
                    None,
                    "Hollow Bell Reborn Act 3",
                    vec![range(1, 3, 17, 7, 9)],
                    3,
                ),
                cour(
                    5,
                    Some(83_005),
                    None,
                    "Hollow Bell Reborn Act 4",
                    vec![range(1, 3, 17, 10, 12)],
                    3,
                ),
            ],
        }
    }

    #[test]
    fn an_original_run_file_is_not_moved_into_the_reboot_season() {
        let episodes = reboot_catalog();
        let parsed = contested_parse("Hollow Bell S02E01 DVDRip-NOGROUP", 2, &[1]);
        assert_eq!(
            resolve_contested(&reboot_bridge(), &episodes, &parsed, None),
            NumberingResolution::Unchanged
        );
        // A file downloaded years after either aired corroborates nothing.
        assert_eq!(
            resolve_contested(
                &reboot_bridge(),
                &episodes,
                &parsed,
                Some(date(2026, 10, 1))
            ),
            NumberingResolution::Unchanged
        );
        // Posted the week the reboot's first episode aired, it is the reboot.
        let resolution =
            resolve_contested(&reboot_bridge(), &episodes, &parsed, Some(date(2025, 4, 7)));
        let candidate = resolution
            .resolved()
            .expect("date-corroborated reboot reading");
        assert_eq!(candidate.episode_ids, vec!["hb-s17-e1".to_string()]);
    }

    #[test]
    fn an_identity_bridge_leaves_every_release_unchanged() {
        let identity = AnimeNumberingBridge {
            source: Default::default(),
            generated_on: "2026-10-23".to_string(),
            corroborating_order: None,
            seasons: vec![
                cour(
                    1,
                    Some(84_001),
                    None,
                    "Hollow Bell",
                    vec![range(1, 23, 1, 1, 23)],
                    23,
                ),
                cour(
                    2,
                    Some(84_002),
                    None,
                    "Hollow Bell II",
                    vec![range(1, 24, 2, 1, 24)],
                    24,
                ),
                cour(
                    3,
                    Some(84_003),
                    None,
                    "Hollow Bell III",
                    vec![range(1, 14, 3, 1, 14)],
                    14,
                ),
            ],
        };
        let episodes = contested_catalog();
        for (season, number) in [(1, 4), (2, 3), (3, 5)] {
            let parsed = contested_parse("Hollow Bell 1080p WEB-DL-NOGROUP", season, &[number]);
            for reference in [None, Some(date(2019, 2, 5))] {
                assert_eq!(
                    resolve_contested(&identity, &episodes, &parsed, reference),
                    NumberingResolution::Unchanged,
                    "S{season:02}E{number:02} with {reference:?}"
                );
            }
        }
    }

    /// A reference date corroborates a community reading only. An alternate
    /// order's corroboration is unchanged: a date near the alternate target
    /// and far from the literal one still leaves the literal reading.
    #[test]
    fn a_reference_date_does_not_corroborate_an_alternate_order_reading() {
        let alternate = AnimeNumberingBridge {
            source: scryer_domain::NumberingBridgeSource::TvdbAlternate,
            ..contested_bridge()
        };
        let mut series = title(CONTESTED_SERIES_NAME);
        series.facet = MediaFacet::Series;
        let parsed = contested_parse("Hollow Bell S03E05 1080p WEB-DL-NOGROUP", 3, &[5]);
        let episodes = contested_catalog();
        let resolution = resolve_numbering(&NumberingInput {
            bridge: &alternate,
            title: &series,
            episodes: &episodes,
            parsed: &parsed,
            parsed_title_variants: &[CONTESTED_SERIES_NAME.to_string()],
            reference_date: Some(date(2019, 2, 5)),
            forced_alternate_numbering: false,
            uncorroborated_is_ambiguous: false,
        });
        assert_eq!(resolution, NumberingResolution::Unchanged);
    }

    /// The pending (delay-profile) lane hands the parked release's posted date
    /// to the resolver: without it the contested release keeps its literal
    /// numbering, and posted the week the community target aired it is
    /// rewritten onto that episode.
    #[test]
    fn the_pending_lane_passes_the_posted_date_to_the_resolver() {
        let series = title(CONTESTED_SERIES_NAME);
        let episodes = contested_catalog();
        let release_name = "Hollow.Bell.S03E05.1080p.WEB-DL-NOGROUP";

        let mut unposted = crate::parse_release_metadata(release_name);
        let resolution = crate::acquisition::pending::translate_pending_release_numbering(
            Some(&contested_bridge()),
            &series,
            &episodes,
            &mut unposted,
            None,
        );
        assert_eq!(resolution, NumberingResolution::Unchanged);
        let literal = unposted.episode.as_ref().expect("parsed episode");
        assert_eq!(
            (literal.season, literal.episode_numbers.clone()),
            (Some(3), vec![5])
        );

        let mut posted = crate::parse_release_metadata(release_name);
        let resolution = crate::acquisition::pending::translate_pending_release_numbering(
            Some(&contested_bridge()),
            &series,
            &episodes,
            &mut posted,
            Some("2019-02-05T12:00:00Z"),
        );
        assert_eq!(
            resolution
                .resolved()
                .expect("posted-date reading")
                .episode_ids,
            vec!["hb-s2-e5".to_string()]
        );
        let translated = posted.episode.as_ref().expect("translated episode");
        assert_eq!(
            (translated.season, translated.episode_numbers.clone()),
            (Some(2), vec![5])
        );
    }
}
