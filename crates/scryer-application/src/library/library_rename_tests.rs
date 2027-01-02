use super::*;
use chrono::Utc;
use scryer_domain::{Collection, CollectionType, ExternalId, MediaFacet, Title};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn tokens(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

// ── render_rename_template ────────────────────────────────────────────────

#[test]
fn render_simple_tokens() {
    let t = tokens(&[("title", "Neon Cipher"), ("year", "2010"), ("ext", "mkv")]);
    let result = render_rename_template("{title} ({year}).{ext}", &t);
    assert_eq!(result, "Neon Cipher (2010).mkv");
}

#[test]
fn render_full_movie_template() {
    let t = tokens(&[
        ("title", "Neon Cipher"),
        ("year", "2010"),
        ("quality", "1080p"),
        ("ext", "mkv"),
    ]);
    let result = render_rename_template("{title} ({year}) - {quality}.{ext}", &t);
    assert_eq!(result, "Neon Cipher (2010) - 1080p.mkv");
}

#[test]
fn render_rename_template_literal_braces_with_double_brace_escape() {
    let t = tokens(&[("ext", "mkv")]);
    let result = render_rename_template("{{edition-Directors Cut}}.{ext}", &t);
    assert_eq!(result, "{edition-Directors Cut}.mkv");
}

#[test]
fn render_rename_template_literal_braces_around_resolved_token() {
    let t = tokens(&[("edition", "IMAX"), ("ext", "mkv")]);
    let result = render_rename_template("{{edition-{edition}}}.{ext}", &t);
    assert_eq!(result, "{edition-IMAX}.mkv");
}

#[test]
fn render_rename_template_replaces_token_spaces_with_underscore() {
    let t = tokens(&[("title", "12 Tides a Shore"), ("ext", "mkv")]);
    let result = render_rename_template("{title|space:_}.{ext}", &t);
    assert_eq!(result, "12_Tides_a_Shore.mkv");
}

#[test]
fn render_rename_template_replaces_token_spaces_with_dot() {
    let t = tokens(&[("title", "12 Tides a Shore"), ("ext", "mkv")]);
    let result = render_rename_template("{title|space:.}.{ext}", &t);
    assert_eq!(result, "12.Tides.a.Shore.mkv");
}

#[test]
fn render_rename_template_replaces_token_spaces_with_dash() {
    let t = tokens(&[("title", "12 Tides a Shore"), ("ext", "mkv")]);
    let result = render_rename_template("{title|space:-}.{ext}", &t);
    assert_eq!(result, "12-Tides-a-Shore.mkv");
}

#[test]
fn render_rename_template_removes_token_spaces() {
    let t = tokens(&[("title", "12 Tides a Shore"), ("ext", "mkv")]);
    let result = render_rename_template("{title|space:}.{ext}", &t);
    assert_eq!(result, "12TidesaShore.mkv");
}

#[test]
fn render_rename_template_truncates_token_chars() {
    let t = tokens(&[("title", "Harbor Kestrels"), ("ext", "mkv")]);
    let result = render_rename_template("{title|truncate:6}.{ext}", &t);
    assert_eq!(result, "Harbor.mkv");
}

#[test]
fn render_rename_template_applies_truncate_before_later_filters() {
    let t = tokens(&[("title", "12 Tides a Shore"), ("ext", "mkv")]);
    let result = render_rename_template("{title|truncate:8|space:}.{ext}", &t);
    assert_eq!(result, "12Tides.mkv");
}

#[test]
fn validate_rename_template_accepts_supported_filters_and_literals() {
    validate_rename_template("{title|truncate:64|space:_}.{ext}")
        .expect("filtered rename template is allowed");
    validate_rename_template("{{title|truncate:0}}.{ext}")
        .expect("escaped literal braces are not token filters");
}

#[test]
fn validate_rename_template_for_facet_rejects_unavailable_tokens() {
    validate_rename_template_for_facet(
        "{title} - S{season_order:2}E{episode:2} ({absolute_episode}) - {quality}.{ext}",
        &MediaFacet::Anime,
    )
    .expect("anime episode tokens are allowed");

    let error = validate_rename_template_for_facet(
        "{title} - S{season_order:2}E{episode:2} - {quality}.{ext}",
        &MediaFacet::Movie,
    )
    .expect_err("movie templates cannot use episode tokens");
    assert!(
        error
            .to_string()
            .contains("unsupported rename template token")
    );
}

#[test]
fn validate_rename_template_rejects_invalid_filters_and_tokens() {
    let error = validate_rename_template("{title|truncate:0}.{ext}")
        .expect_err("truncate limit must be positive");
    assert!(
        error
            .to_string()
            .contains("unsupported rename template token")
    );

    let error =
        validate_rename_template("{unknown}.{ext}").expect_err("unknown tokens are rejected");
    assert!(
        error
            .to_string()
            .contains("unsupported rename template token")
    );
}

#[test]
fn render_rename_template_sanitizes_space_filter_in_literal_braces() {
    let t = tokens(&[("ext", "mkv")]);
    let result = render_rename_template("{{title|space:_}}.{ext}", &t);
    assert_eq!(result, "{title space _}.mkv");
}

#[test]
fn render_rename_template_sanitizes_escaped_literal_illegal_chars() {
    let t = tokens(&[("ext", "mkv")]);
    let result = render_rename_template("{{title|space:_}} {{bad:literal}}.{ext}", &t);

    assert!(!result.contains('|'));
    assert!(!result.contains(':'));
    assert_eq!(result, "{title space _} {bad literal}.mkv");
}

#[test]
fn render_rename_template_replaces_token_spaces_inside_literal_braces() {
    let t = tokens(&[("edition", "Directors Cut"), ("ext", "mkv")]);
    let result = render_rename_template("{{edition-{edition|space:_}}}.{ext}", &t);
    assert_eq!(result, "{edition-Directors_Cut}.mkv");
}

#[test]
fn render_with_zero_padding() {
    let t = tokens(&[
        ("title", "Show"),
        ("season", "2"),
        ("episode", "5"),
        ("ext", "mkv"),
    ]);
    let result = render_rename_template("{title} - S{season:2}E{episode:2}.{ext}", &t);
    assert_eq!(result, "Show - S02E05.mkv");
}

#[test]
fn render_padding_non_numeric_passthrough() {
    let t = tokens(&[("title", "Show"), ("quality", "1080p")]);
    // "1080p" is not purely digits, so padding is skipped
    let result = render_rename_template("{quality:5}", &t);
    assert_eq!(result, "1080p");
}

#[test]
fn render_missing_token_empty() {
    let t = tokens(&[("title", "Movie")]);
    let result = render_rename_template("{title} ({year}).{ext}", &t);
    assert_eq!(result, "Movie ()"); // missing tokens become empty; trailing dot trimmed
}

#[test]
fn render_rename_template_optional_group_includes_present_guard() {
    let t = tokens(&[
        ("title", "Quiet Meridian"),
        ("season_order", "0"),
        ("episode", "4"),
        ("absolute_episode", ""),
        ("episode_title", "The Sudden Signal Rehearsal"),
        ("quality", "2160p"),
        ("ext", "mkv"),
    ]);
    let template = "{title} - S{season_order:2}E{episode:2}{?absolute_episode: ({absolute_episode})}{?episode_title: - {episode_title|truncate:64}} - {quality}.{ext}";

    assert_eq!(
        render_rename_template(template, &t),
        "Quiet Meridian - S00E04 - The Sudden Signal Rehearsal - 2160p.mkv"
    );

    let numbered = tokens(&[
        ("title", "Quiet Meridian"),
        ("season_order", "1"),
        ("episode", "1"),
        ("absolute_episode", "1"),
        (
            "episode_title",
            "A title that is deliberately longer than sixty-four characters to verify truncation",
        ),
        ("quality", "1080p"),
        ("ext", "mkv"),
    ]);
    assert_eq!(
        render_rename_template(template, &numbered),
        "Quiet Meridian - S01E01 (1) - A title that is deliberately longer than sixty-four characters t - 1080p.mkv"
    );
}

#[test]
fn render_rename_template_optional_group_supports_literal_braces_and_filters() {
    let t = tokens(&[("edition", "Directors Cut")]);
    let result = render_rename_template("{?edition:{{cut-{edition|space:_}}}}", &t);

    assert_eq!(result, "{cut-Directors_Cut}");
}

#[test]
fn validate_rename_template_optional_groups() {
    validate_rename_template_for_facet(
        "{title}{?absolute_episode: ({absolute_episode})}{?episode_title: - {episode_title|truncate:64}}.{ext}",
        &MediaFacet::Anime,
    )
    .expect("anime optional groups should allow episode tokens and filters");
    validate_rename_template("{?edition:{{literal|else:edition}}}")
        .expect("escaped literal text is not an optional fallback branch");

    let unavailable_guard = validate_rename_template_for_facet(
        "{title}{?absolute_episode: ({absolute_episode})}.{ext}",
        &MediaFacet::Movie,
    )
    .expect_err("movie templates cannot use anime optional guards");
    assert!(
        unavailable_guard
            .to_string()
            .contains("unsupported rename template token")
    );

    let nested = validate_rename_template("{?title: {?edition: ({edition})}}");
    assert!(
        nested
            .expect_err("nested optional groups are unsupported")
            .to_string()
            .contains("does not support nested optional groups")
    );

    let fallback = validate_rename_template("{?title: {title}|else: fallback}");
    assert!(
        fallback
            .expect_err("optional fallback branches are unsupported")
            .to_string()
            .contains("does not support optional-group fallback branches")
    );
}

#[test]
fn render_title_folder_template_trims_empty_year_group() {
    let t = tokens(&[("title", "Movie")]);
    let result = render_title_folder_template("{title} ({year})", &t);
    assert_eq!(result, "Movie");
}

#[test]
fn title_folder_template_optional_group_omits_missing_values() {
    validate_title_folder_template("{title}{?year: ({year})}")
        .expect("title folder optional groups should be supported");
    validate_season_folder_template("{?season:Season {season}}")
        .expect("the required season token can be an optional group guard");

    let without_year = tokens(&[("title", "Movie")]);
    assert_eq!(
        render_title_folder_template("{title}{?year: ({year})}", &without_year),
        "Movie"
    );

    let with_year = tokens(&[("title", "Movie"), ("year", "2004")]);
    assert_eq!(
        render_title_folder_template("{title}{?year: ({year})}", &with_year),
        "Movie (2004)"
    );
}

#[test]
fn movie_title_order_tokens_move_leading_articles_and_bucket_by_sorted_title() {
    for (name, expected) in [
        ("The Grey Harbor (2008)", "Grey Harbor, The (2008)"),
        (
            "The Grey Harbor (Extended) (2008)",
            "Grey Harbor, The (Extended) (2008)",
        ),
        ("Grey Harbor (2008)", "Grey Harbor (2008)"),
    ] {
        assert_eq!(
            scryer_domain::title_naming::title_with_article(name, Some("en")),
            expected,
            "{name}"
        );
    }

    let mut title = test_movie_title("The Grey Harbor");
    title.year = Some(2008);
    let tokens = build_title_folder_tokens(&title, None);

    assert_eq!(
        tokens.get("title_with_article").map(String::as_str),
        Some("Grey Harbor, The")
    );
    assert_eq!(
        tokens.get("title_first_character").map(String::as_str),
        Some("G")
    );
    assert_eq!(
        render_title_folder_template(
            "{title_first_character}/{title_with_article} ({year})",
            &tokens
        ),
        "G/Grey Harbor, The (2008)"
    );

    let number_title = test_movie_title("An 8th Voyage");
    let number_tokens = build_title_folder_tokens(&number_title, None);
    assert_eq!(
        number_tokens.get("title_with_article").map(String::as_str),
        Some("8th Voyage, An")
    );
    assert_eq!(
        number_tokens
            .get("title_first_character")
            .map(String::as_str),
        Some("8")
    );

    let punctuation_title = test_movie_title("The !Grey Harbor");
    let punctuation_tokens = build_title_folder_tokens(&punctuation_title, None);
    assert_eq!(
        punctuation_tokens
            .get("title_first_character")
            .map(String::as_str),
        Some("G")
    );

    let accented_title = test_movie_title("The Élan");
    let accented_tokens = build_title_folder_tokens(&accented_title, None);
    assert_eq!(
        accented_tokens
            .get("title_first_character")
            .map(String::as_str),
        Some("E")
    );

    let symbol_title = test_movie_title("The !!");
    let symbol_tokens = build_title_folder_tokens(&symbol_title, None);
    assert_eq!(
        symbol_tokens
            .get("title_first_character")
            .map(String::as_str),
        Some("_")
    );
}

#[test]
fn movie_title_folder_templates_allow_safe_nested_paths_only() {
    validate_title_folder_template("{title_first_character}/{title_with_article} ({year})")
        .expect("relative nested title folders should be valid");

    for template in [
        "/A/{title}",
        "A//{title}",
        "../{title}",
        "A/../{title}",
        "{title}/ /{title}",
        "A/ .. /{title}",
        " . /{title}",
    ] {
        assert!(
            validate_title_folder_template(template).is_err(),
            "unsafe movie folder template should be rejected: {template}"
        );
    }

    let title = test_movie_title("The ../Escape");
    let path = configured_title_folder_path(
        "/library",
        &title,
        "{title_first_character}/{title_with_article}",
        None,
    );
    assert!(path.starts_with("/library"));
    assert_eq!(path.components().count(), 4, "rendered path: {path:?}");
}

#[test]
fn title_folder_template_leaf_must_name_the_title() {
    for template in [
        "{title_first_character}/{title_with_year}",
        "{year}/{title}",
        "{title_first_character}/{title_with_article} ({year})",
        "{title_first_character}/[{tvdb_id}]",
        "{title}{?year: ({year})}",
    ] {
        validate_title_folder_template(template)
            .unwrap_or_else(|error| panic!("{template}: {error}"));
    }
    for template in [
        "{title_first_character}",
        "{year}",
        "{title}/Movie",
        "{imdb_id}/x",
        "{title}/{year}",
        "{title_first_character}/{?imdb_id:{title}}",
    ] {
        let error = validate_title_folder_template(template).expect_err(template);
        assert!(
            error.to_string().contains("last folder"),
            "{template}: {error}"
        );
    }
}

#[test]
fn title_folder_template_rendering_rejects_empty_components_without_changing_depth() {
    let title = test_movie_title("The A/B\\C: Example");
    let template = "{title_first_character}/{title_with_article}";
    validate_title_folder_rendering(&title, template).unwrap();
    let rendered = render_title_folder_template(template, &build_title_folder_tokens(&title, None));
    assert_eq!(rendered.split('/').count(), 2);
    assert!(!rendered.contains(['\\', ':']));
    assert!(validate_title_folder_rendering(&title, "{imdb_id}/{title}").is_err());
    assert!(
        render_title_folder_template(
            "{imdb_id}/{title}",
            &build_title_folder_tokens(&title, None)
        )
        .starts_with("_/")
    );
}

#[test]
fn title_order_tokens_are_valid_for_every_facet() {
    for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
        validate_rename_template_for_facet("{title_with_article}.{ext}", &facet).unwrap();
        validate_rename_template_for_facet("{title_first_character}.{ext}", &facet).unwrap();
    }
}

#[test]
fn render_title_folder_template_literal_braces_around_resolved_token() {
    let t = tokens(&[("edition", "IMAX")]);
    let result = render_title_folder_template("{{edition-{edition}}}", &t);
    assert_eq!(result, "{edition-IMAX}");
}

#[test]
fn render_title_folder_template_literal_braces_around_external_id() {
    let t = tokens(&[("tmdb_id", "123")]);
    let result = render_title_folder_template("{{tmdb-{tmdb_id}}}", &t);
    assert_eq!(result, "{tmdb-123}");
}

#[test]
fn render_title_folder_template_trims_empty_literal_brace_group() {
    let t = tokens(&[]);
    let result = render_title_folder_template("{{{edition}}}", &t);
    assert_eq!(result, "_");
}

#[test]
fn render_title_folder_template_replaces_token_spaces() {
    let t = tokens(&[("title", "12 Tides a Shore"), ("year", "2013")]);
    let result = render_title_folder_template("{title|space:_} ({year})", &t);
    assert_eq!(result, "12_Tides_a_Shore (2013)");
}

#[test]
fn render_title_folder_template_truncates_before_replacing_spaces() {
    let t = tokens(&[("title", "12 Tides a Shore"), ("year", "2013")]);
    let result = render_title_folder_template("{title|truncate:8|space:_} ({year})", &t);
    assert_eq!(result, "12_Tides (2013)");
}

#[test]
fn render_rename_template_disarms_reserved_device_filename() {
    let t = tokens(&[("title", "CON"), ("ext", "mkv")]);
    let result = render_rename_template("{title}.{ext}", &t);
    assert_eq!(result, "CON_.mkv");
}

#[test]
fn render_title_folder_template_disarms_reserved_device_prefix() {
    let t = tokens(&[("title", "Com1 Sat"), ("year", "2024")]);
    let result = render_title_folder_template("{title} ({year})", &t);
    assert_eq!(result, "Com1_Sat (2024)");
}

#[test]
fn configured_title_folder_path_disarms_reserved_device_title() {
    let title = test_movie_title("CON");
    let path = configured_title_folder_path("/library", &title, "{title}", None);
    assert_eq!(path, std::path::Path::new("/library/CON_"));
}

#[test]
fn configured_title_folder_path_sanitizes_empty_template_fallback_title() {
    let title = test_movie_title("../Escape");
    let path = configured_title_folder_path("/library", &title, "", None);
    assert_eq!(path, std::path::Path::new("/library/Escape"));
}

#[test]
fn configured_title_folder_path_prefers_title_year_over_parsed_release_year() {
    let mut title = test_movie_title("Movie");
    title.year = Some(2024);
    let path =
        configured_title_folder_path("/library/movies", &title, "{title} ({year})", Some(2025));
    assert_eq!(path, std::path::Path::new("/library/movies/Movie (2024)"));
}

#[test]
fn title_folder_tmdb_token_uses_the_titles_entity_kind() {
    for (facet, expected) in [
        (MediaFacet::Series, "136315"),
        (MediaFacet::Anime, "136315"),
        (MediaFacet::Movie, "9001"),
    ] {
        let mut title = test_movie_title("Fixture Show");
        title.facet = facet;
        title.year = Some(2022);
        title.external_ids = vec![
            ExternalId::with_kind("tvdb", "series", "4242"),
            ExternalId::with_kind("tmdb", "movie", "9001"),
            ExternalId::with_kind("tmdb", "series", "136315"),
        ];
        let tokens = build_title_folder_tokens(&title, None);
        assert_eq!(
            render_title_folder_template("{title} ({year}) [tmdbid-{tmdb_id}]", &tokens),
            format!("Fixture Show (2022) [tmdbid-{expected}]")
        );
    }
}

#[test]
fn title_folder_tokens_include_external_ids_and_prefer_normalized_imdb() {
    let mut title = test_movie_title("Movie");
    title.imdb_id = Some("https://www.imdb.com/title/tt0468569/".to_string());
    title.external_ids = vec![
        ExternalId::new("imdb".to_string(), "tt0000001".to_string()),
        ExternalId::new("TMDB".to_string(), " 155 ".to_string()),
        ExternalId::new("tvdb".to_string(), " 123456 ".to_string()),
        ExternalId::new("anidb".to_string(), " 69 ".to_string()),
        ExternalId::new("mal".to_string(), " 21 ".to_string()),
        ExternalId::new("anilist".to_string(), " 21 ".to_string()),
    ];

    let tokens = build_title_folder_tokens(&title, None);

    assert_eq!(tokens.get("imdb_id").map(String::as_str), Some("tt0468569"));
    assert_eq!(tokens.get("tmdb_id").map(String::as_str), Some("155"));
    assert_eq!(tokens.get("tvdb_id").map(String::as_str), Some("123456"));
    assert_eq!(tokens.get("anidb_id").map(String::as_str), Some("69"));
    assert_eq!(tokens.get("mal_id").map(String::as_str), Some("21"));
    assert_eq!(tokens.get("anilist_id").map(String::as_str), Some("21"));
}

#[test]
fn title_folder_template_accepts_external_id_tokens_and_trims_missing_groups() {
    validate_title_folder_template("{title} [{tmdb_id}]").expect("external ID token is allowed");
    validate_title_folder_template("{title} [{tmdb_id:8}]")
        .expect("external ID token padding is allowed");
    validate_title_folder_template("{title|space:_} [{tmdb_id|truncate:4}]")
        .expect("folder token filters are allowed");

    let mut title = test_movie_title("Movie");
    title.external_ids = vec![ExternalId::new("tmdb".to_string(), "155".to_string())];
    let tokens = build_title_folder_tokens(&title, None);
    let rendered = render_title_folder_template("{title} [{tmdb_id:8}]", &tokens);

    assert_eq!(rendered, "Movie [00000155]");

    let title = test_movie_title("Movie");
    let tokens = build_title_folder_tokens(&title, None);
    let rendered = render_title_folder_template("{title} [{tmdb_id}]", &tokens);
    assert_eq!(rendered, "Movie");
}

#[test]
fn title_folder_template_rejects_invalid_truncate_filter() {
    let error = validate_title_folder_template("{title|truncate:0}")
        .expect_err("truncate limit must be positive");
    assert!(
        error
            .to_string()
            .contains("unsupported folder template token")
    );

    let error = validate_title_folder_template("{title|truncate:abc}")
        .expect_err("truncate limit must be numeric");
    assert!(
        error
            .to_string()
            .contains("unsupported folder template token")
    );
}

#[test]
fn season_folder_template_requires_season_and_rejects_episode_tokens() {
    validate_season_folder_template("Season {season}")
        .expect("the regular season template should accept the season token");
    validate_season_folder_template("Season {season:0}")
        .expect("zero-width padding should be accepted");
    validate_season_folder_template("{title} S{season:2}")
        .expect("season templates should accept title tokens and numeric padding");
    validate_season_folder_template("{{S{season}}}")
        .expect("season templates should accept escaped literal braces");

    assert!(validate_season_folder_template("Season").is_err());
    assert!(validate_season_folder_template("Season {episode}").is_err());
}

#[test]
fn season_folder_template_rejects_invalid_padding() {
    for template in [
        "Season {season:}",
        "Season {season:abc}",
        "Season {season:2x}",
        "Season {season:241}",
        "Season {season:999999999999999999999999999999999999999}",
    ] {
        assert!(
            validate_season_folder_template(template).is_err(),
            "invalid padding should be rejected: {template}"
        );
    }
}

#[test]
fn folder_templates_reject_illegal_literal_characters() {
    for illegal in ['<', '>', ':', '"', '/', '\\', '|', '?', '*', '\n'] {
        let template = format!("Season{illegal} {{season}}");
        assert!(
            validate_season_folder_template(&template).is_err(),
            "illegal literal should be rejected: {illegal:?}"
        );
    }
}

#[test]
fn specials_folder_template_accepts_literal_and_folder_safe_tokens() {
    validate_specials_folder_template("Specials").expect("literal specials folders are valid");
    validate_specials_folder_template("{title} Specials")
        .expect("specials folders should accept title tokens");

    assert!(validate_specials_folder_template("Specials {quality}").is_err());
}

#[test]
fn render_episode_folder_name_selects_regular_and_specials_templates() {
    let title = test_movie_title("Neon Cipher");

    assert_eq!(
        render_episode_folder_name(&title, 0, None, "Season {season}", "{tvdb_id}"),
        "Specials"
    );
    assert_eq!(
        render_episode_folder_name(&title, 0, None, "Season {season}", "_"),
        "_"
    );

    assert_eq!(
        render_episode_folder_name(&title, 3, None, "Season {season}", "Specials"),
        "Season 3"
    );
    assert_eq!(
        render_episode_folder_name(&title, 12, None, "{title|space:.}.S{season:3}", "Specials"),
        "Neon.Cipher.S012"
    );
    assert_eq!(
        render_episode_folder_name(&title, 3, None, "{{S{season}}}", "Specials"),
        "{S3}"
    );
    assert_eq!(
        render_episode_folder_name(&title, 0, None, "Season {season}", "{title} Specials"),
        "Neon Cipher Specials"
    );
}

#[test]
fn render_no_tokens_passthrough() {
    let t = BTreeMap::new();
    let result = render_rename_template("plain text no tokens", &t);
    assert_eq!(result, "plain text no tokens");
}

#[test]
fn render_unclosed_brace_passthrough() {
    let t = tokens(&[("title", "Movie")]);
    let result = render_rename_template("{title} - {unclosed", &t);
    assert_eq!(result, "Movie - {unclosed");
}

#[test]
fn render_token_case_insensitive() {
    let t = tokens(&[("title", "Movie")]);
    let result = render_rename_template("{Title}", &t);
    assert_eq!(result, "Movie");
}

// ── sanitize_filesystem_component ─────────────────────────────────────────

#[test]
fn sanitize_replaces_illegal_chars() {
    let result = sanitize_filesystem_component("movie: title <v2> | test");
    assert!(!result.contains(':'));
    assert!(!result.contains('<'));
    assert!(!result.contains('>'));
    assert!(!result.contains('|'));
}

#[test]
fn sanitize_replaces_slashes() {
    let result = sanitize_filesystem_component("movie/title\\test");
    assert!(!result.contains('/'));
    assert!(!result.contains('\\'));
}

#[test]
fn sanitize_replaces_question_and_asterisk() {
    let result = sanitize_filesystem_component("What? No*Way");
    assert!(!result.contains('?'));
    assert!(!result.contains('*'));
}

#[test]
fn sanitize_replaces_ascii_control_chars() {
    let result = sanitize_filesystem_component("Bad\u{0000}Name\u{001f}: Cut");
    assert!(!result.contains('\u{0000}'));
    assert!(!result.contains('\u{001f}'));
    assert!(!result.contains(':'));
    assert_eq!(result, "Bad Name Cut");
}

#[test]
fn sanitize_preserves_valid_chars() {
    let result = sanitize_filesystem_component("Movie Title (2024) - 1080p.mkv");
    assert_eq!(result, "Movie Title (2024) - 1080p.mkv");
}

#[test]
fn sanitize_disarms_exact_windows_reserved_device_names() {
    for (raw, expected) in [
        ("CON", "CON_"),
        ("prn", "prn_"),
        ("AUX", "AUX_"),
        ("NUL", "NUL_"),
        ("COM1", "COM1_"),
        ("LPT9", "LPT9_"),
    ] {
        assert_eq!(sanitize_filesystem_component(raw), expected);
    }
}

#[test]
fn sanitize_disarms_reserved_device_extension_forms() {
    for (raw, expected) in [("CON.mkv", "CON_.mkv"), ("aux.srt", "aux_.srt")] {
        assert_eq!(sanitize_filesystem_component(raw), expected);
    }
}

#[test]
fn sanitize_disarms_reserved_device_leading_tokens() {
    for (raw, expected) in [
        ("Con Game", "Con_Game"),
        ("Com1 Sat", "Com1_Sat"),
        ("LPT9 - Finale.mkv", "LPT9_Finale.mkv"),
    ] {
        assert_eq!(sanitize_filesystem_component(raw), expected);
    }
}

#[test]
fn sanitize_leaves_non_reserved_device_prefixes_unchanged() {
    for value in ["Conan", "Comedy", "COM10", "LPT10", "Auxiliary"] {
        assert_eq!(sanitize_filesystem_component(value), value);
    }
}

#[test]
fn truncate_generated_filename_preserves_extension_and_utf8_byte_budget() {
    let long_stem = "長".repeat(120);
    let filename = format!("{long_stem}.mkv");
    let result = truncate_generated_filename_component(&filename);

    assert!(result.ends_with(".mkv"));
    assert!(
        result.len() <= GENERATED_COMPONENT_MAX_BYTES - GENERATED_COMPONENT_SUFFIX_RESERVE_BYTES,
        "truncated filename exceeded budget: {} bytes",
        result.len()
    );
    assert!(std::str::from_utf8(result.as_bytes()).is_ok());
}

#[test]
fn finalize_generated_filename_sanitizes_fallback_title_before_join() {
    let result = finalize_generated_filename_component("../Unsafe\\Title:Name.mkv");

    assert!(!result.contains('/'));
    assert!(!result.contains('\\'));
    assert!(!result.contains(':'));
    assert_eq!(result, "Unsafe Title Name.mkv");
}

#[cfg(windows)]
#[test]
fn configured_title_folder_path_truncates_generated_folder_component() {
    let title = test_movie_title(&"Long ".repeat(100));
    let path = configured_title_folder_path("/library", &title, "{title}", None);
    let folder = path.file_name().unwrap().to_string_lossy();

    assert!(
        folder.len() <= GENERATED_COMPONENT_MAX_BYTES - GENERATED_COMPONENT_SUFFIX_RESERVE_BYTES,
        "truncated folder exceeded budget: {} bytes",
        folder.len()
    );
}

#[cfg(not(windows))]
#[test]
fn configured_title_folder_path_caps_long_component() {
    let title_name = format!("{}Long", "Long ".repeat(99));
    let title = test_movie_title(&title_name);
    let path = configured_title_folder_path("/library", &title, "{title}", None);
    let expected = truncate_generated_folder_component(&title_name);

    assert_eq!(
        path.file_name().and_then(|folder| folder.to_str()),
        Some(expected.as_str())
    );
}

/// Every destination a rename plans for a title lies under the one folder the
/// plan records for it, whatever the layout change: flattening, un-flattening,
/// a renamed title folder, specials, and files with no season. Recording that
/// folder once is only sound if no planned target escapes it.
#[test]
fn every_planned_rename_parent_lies_under_the_configured_title_folder() {
    let mut title = test_movie_title("Planned Folder Fixture");
    title.facet = MediaFacet::Series;
    title.year = Some(2031);
    let media_root = "/library/series";

    let current_files = [
        "/library/series/Old Fixture Name/Season 01/Episode 01.mkv",
        "/library/series/Old Fixture Name/Season 02/Episode 02.mkv",
        "/library/series/Old Fixture Name/Episode 03.mkv",
        "/library/series/Old Fixture Name/Extras/Deep/Episode 04.mkv",
        "/library/series/Unrelated Folder/Episode 05.mkv",
    ];
    for recorded_folder in [
        Some("/library/series/Old Fixture Name"),
        // A record damaged into the root itself, or an ancestor of it.
        Some("/library/series"),
        Some("/library"),
        None,
    ] {
        title.folder_path = recorded_folder.map(str::to_string);
        for folder_template in ["{title}", "{title} ({year})", ""] {
            let planned =
                configured_title_folder_path(media_root, &title, folder_template, title.year);
            for use_season_folders in [true, false] {
                for season in [Some(1), Some(0), None] {
                    for current in current_files {
                        let parent = episode_parent_path_for_renamed_file(
                            &title,
                            use_season_folders,
                            std::path::Path::new(current),
                            media_root,
                            folder_template,
                            season,
                            None,
                            "Season {season:2}",
                            "Specials",
                        );
                        assert!(
                            parent.starts_with(&planned),
                            "{parent:?} escapes {planned:?} (recorded {recorded_folder:?}, \
                             season folders {use_season_folders}, season {season:?})"
                        );
                    }
                }
            }
            for current in current_files {
                let parent = title_folder_path_for_renamed_file(
                    &title,
                    std::path::Path::new(current),
                    media_root,
                    folder_template,
                );
                assert!(
                    parent.starts_with(&planned),
                    "{parent:?} escapes {planned:?}"
                );
            }
        }
    }
}

/// A record damaged into the library root must not carry the old title
/// folder's name into the new one: the movie lands directly in the planned
/// folder rather than in `<planned>/<old name>`.
#[test]
fn a_recorded_root_does_not_nest_the_old_title_folder() {
    let mut title = test_movie_title("Nesting Fixture");
    title.folder_path = Some("/library/movies".to_string());
    let parent = title_folder_path_for_renamed_file(
        &title,
        std::path::Path::new("/library/movies/Old Nesting Name/Nesting Fixture.mkv"),
        "/library/movies",
        "{title}",
    );
    assert_eq!(parent, PathBuf::from("/library/movies/Nesting Fixture"));

    title.folder_path = Some("/library/movies/Old Nesting Name".to_string());
    let parent = title_folder_path_for_renamed_file(
        &title,
        std::path::Path::new("/library/movies/Old Nesting Name/Featurettes/Clip.mkv"),
        "/library/movies",
        "{title}",
    );
    assert_eq!(
        parent,
        PathBuf::from("/library/movies/Nesting Fixture/Featurettes")
    );
}

#[cfg(unix)]
#[test]
fn renamed_file_parent_decodes_an_escaped_recorded_folder() {
    use std::os::unix::ffi::OsStringExt;

    let existing_root = PathBuf::from(std::ffi::OsString::from_vec(
        b"/library/movies/old-\xFF-root".to_vec(),
    ));
    let current_path = existing_root.join("Featurettes").join("Clip.mkv");
    let mut title = test_movie_title("Encoded Root");
    title.folder_path = Some(path_to_stored_string(&existing_root));

    let parent =
        title_folder_path_for_renamed_file(&title, &current_path, "/library/movies", "{title}");

    assert_eq!(
        parent,
        PathBuf::from("/library/movies/Encoded Root/Featurettes")
    );
}

#[test]
fn planned_rename_title_folder_is_looked_up_by_title() {
    let mut plan = build_rename_plan_from_items(
        MediaFacet::Series,
        None,
        String::new(),
        RenameCollisionPolicy::Skip,
        RenameMissingMetadataPolicy::FallbackTitle,
        Vec::new(),
    )
    .expect("plan builds");
    assert_eq!(planned_rename_title_folder(&plan, "title-a"), None);
    plan.title_folders = vec![
        RenamePlanTitleFolder {
            title_id: "title-a".to_string(),
            folder_path: "/library/series/Show A".to_string(),
        },
        RenamePlanTitleFolder {
            title_id: "title-b".to_string(),
            folder_path: "  ".to_string(),
        },
    ];
    assert_eq!(
        planned_rename_title_folder(&plan, "title-a"),
        Some("/library/series/Show A")
    );
    assert_eq!(planned_rename_title_folder(&plan, "title-b"), None);

    // A plan serialized before the field existed still reads, and records
    // no folder.
    let mut value = serde_json::to_value(&plan).expect("serialize plan");
    value
        .as_object_mut()
        .expect("plan object")
        .remove("title_folders");
    let restored: RenamePlan = serde_json::from_value(value).expect("deserialize plan");
    assert!(restored.title_folders.is_empty());
}

#[tokio::test]
async fn existing_title_folder_spelling_wins_for_case_only_path_changes() {
    let directory = tempfile::tempdir().expect("create temporary root");
    let existing = directory.path().join("Example Title");
    let planned = directory.path().join("example title");
    std::fs::create_dir(&existing).expect("create existing title folder");

    assert_eq!(
        AppUseCase::resolve_existing_path_spelling(&planned).await,
        existing,
        "persisted folder spelling must match the directory entry on disk"
    );
}

#[test]
fn title_folder_spelling_lookup_runs_only_for_case_only_changes() {
    assert!(AppUseCase::rename_folder_differs_only_by_case(
        Some("/library/movies/Example Title"),
        "/library/movies/example title",
    ));
    assert!(
        !AppUseCase::rename_folder_differs_only_by_case(
            Some("/library/movies/Example Title"),
            "/library/movies/Other Title",
        ),
        "a real rename must not scan the library root"
    );
    assert!(!AppUseCase::rename_folder_differs_only_by_case(
        Some("/library/movies/Example Title"),
        "/library/movies/Example Title",
    ));
    assert!(!AppUseCase::rename_folder_differs_only_by_case(
        None,
        "/library/movies/Example Title",
    ));
}

#[test]
fn episode_rename_parent_uses_configured_season_folder_template() {
    let mut title = test_movie_title("Test Show");
    title.facet = MediaFacet::Series;
    title.folder_path = Some("/library/old/Test Show".to_string());
    let current_file = std::path::Path::new("/library/old/Test Show/Season 01/Episode.mkv");

    let regular = episode_parent_path_for_renamed_file(
        &title,
        true,
        current_file,
        "/library/series",
        "{title}",
        Some(3),
        None,
        "{title|space:.}.S{season:2}",
        "Extras",
    );
    assert_eq!(
        regular,
        PathBuf::from("/library/series/Test Show/Test.Show.S03")
    );

    let specials = episode_parent_path_for_renamed_file(
        &title,
        true,
        current_file,
        "/library/series",
        "{title}",
        Some(0),
        None,
        "Season {season}",
        "Extras",
    );
    assert_eq!(specials, PathBuf::from("/library/series/Test Show/Extras"));

    title.assign_from_tag_bag(&["scryer:season-folder:disabled".to_string()]);
    let flat = episode_parent_path_for_renamed_file(
        &title,
        false,
        current_file,
        "/library/series",
        "{title}",
        Some(3),
        None,
        "Season {season}",
        "Extras",
    );
    assert_eq!(flat, PathBuf::from("/library/series/Test Show"));
}

#[cfg(not(windows))]
#[test]
fn rename_planning_path_key_preserves_case_on_non_windows() {
    assert_ne!(
        rename_planning_path_key("/media/Movie.mkv"),
        rename_planning_path_key("/media/movie.mkv")
    );
}

#[cfg(windows)]
#[test]
fn rename_planning_path_key_folds_case_and_separators_on_windows() {
    assert_eq!(
        rename_planning_path_key(r"C:\Media\Movie.mkv"),
        rename_planning_path_key("C:/media/movie.mkv")
    );
}

// ── collapse_separators ───────────────────────────────────────────────────

#[test]
fn collapse_double_spaces() {
    let result = collapse_separators("movie  title   name");
    assert_eq!(result, "movie title name");
}

#[test]
fn collapse_double_dots() {
    let result = collapse_separators("movie..title...name");
    assert_eq!(result, "movie.title.name");
}

#[test]
fn collapse_double_dashes() {
    let result = collapse_separators("movie--title---name");
    assert_eq!(result, "movie-title-name");
}

#[test]
fn collapse_trims_leading_trailing_separators() {
    let result = collapse_separators("..movie.title..");
    assert_eq!(result, "movie.title");
}

#[test]
fn collapse_mixed_whitespace() {
    let result = collapse_separators("movie \t title");
    // tabs become spaces
    assert!(!result.contains('\t'));
}

// ── resolve_template_token ────────────────────────────────────────────────

#[test]
fn resolve_token_simple() {
    let t = tokens(&[("title", "Movie")]);
    assert_eq!(resolve_template_token(&t, "title"), "Movie");
}

#[test]
fn resolve_token_with_padding() {
    let t = tokens(&[("episode", "3")]);
    assert_eq!(resolve_template_token(&t, "episode:2"), "03");
}

#[test]
fn resolve_token_padding_wider() {
    let t = tokens(&[("episode", "5")]);
    assert_eq!(resolve_template_token(&t, "episode:3"), "005");
}

#[test]
fn resolve_token_already_wide_enough() {
    let t = tokens(&[("episode", "123")]);
    assert_eq!(resolve_template_token(&t, "episode:2"), "123");
}

#[test]
fn resolve_token_missing_returns_empty() {
    let t = BTreeMap::new();
    assert_eq!(resolve_template_token(&t, "missing"), "");
}

// ── build_rename_plan_fingerprint ─────────────────────────────────────────

#[test]
fn fingerprint_deterministic() {
    let items = vec![RenamePlanItem {
        collection_id: None,
        media_file_id: None,
        series_movie_link_ids: Vec::new(),
        current_path: "/data/movie.mkv".to_string(),
        proposed_path: Some("/data/Movie (2024).mkv".to_string()),
        normalized_filename: Some("Movie (2024).mkv".to_string()),
        collision: false,
        reason_code: crate::StoredRenameReason::parse("rename"),
        write_action: RenameWriteAction::Move,
        source_size_bytes: Some(1024),
        source_mtime_unix_ms: Some(1000),
        companion_of: None,
        episode_collision: None,
        moves_after: None,
    }];
    let fp1 = build_rename_plan_fingerprint(
        &items,
        "{title}.{ext}",
        &RenameCollisionPolicy::Skip,
        &RenameMissingMetadataPolicy::FallbackTitle,
    )
    .expect("fingerprint encodes");
    let fp2 = build_rename_plan_fingerprint(
        &items,
        "{title}.{ext}",
        &RenameCollisionPolicy::Skip,
        &RenameMissingMetadataPolicy::FallbackTitle,
    )
    .expect("fingerprint encodes");
    assert_eq!(fp1, fp2);
    assert!(!fp1.is_empty());
}

#[test]
fn fingerprint_changes_with_different_template() {
    let items = vec![];
    let fp1 = build_rename_plan_fingerprint(
        &items,
        "template_a",
        &RenameCollisionPolicy::Skip,
        &RenameMissingMetadataPolicy::FallbackTitle,
    )
    .expect("fingerprint encodes");
    let fp2 = build_rename_plan_fingerprint(
        &items,
        "template_b",
        &RenameCollisionPolicy::Skip,
        &RenameMissingMetadataPolicy::FallbackTitle,
    )
    .expect("fingerprint encodes");
    assert_ne!(fp1, fp2);
}

#[test]
fn fingerprint_changes_with_different_policy() {
    let items = vec![];
    let fp1 = build_rename_plan_fingerprint(
        &items,
        "template",
        &RenameCollisionPolicy::Skip,
        &RenameMissingMetadataPolicy::FallbackTitle,
    )
    .expect("fingerprint encodes");
    let fp2 = build_rename_plan_fingerprint(
        &items,
        "template",
        &RenameCollisionPolicy::Error,
        &RenameMissingMetadataPolicy::FallbackTitle,
    )
    .expect("fingerprint encodes");
    assert_ne!(fp1, fp2);
}

// ── RenameWriteAction / RenameApplyStatus as_str ──────────────────────────

#[test]
fn write_action_as_str() {
    assert_eq!(RenameWriteAction::Noop.as_str(), "noop");
    assert_eq!(RenameWriteAction::Move.as_str(), "move");
    assert_eq!(RenameWriteAction::Replace.as_str(), "replace");
    assert_eq!(RenameWriteAction::Skip.as_str(), "skip");
    assert_eq!(RenameWriteAction::Error.as_str(), "error");
}

#[test]
fn apply_status_as_str() {
    assert_eq!(RenameApplyStatus::Applied.as_str(), "applied");
    assert_eq!(RenameApplyStatus::Skipped.as_str(), "skipped");
    assert_eq!(RenameApplyStatus::Failed.as_str(), "failed");
}

fn test_movie_title(name: &str) -> Title {
    Title {
        options: Default::default(),
        anime_facts: Default::default(),
        id: "title-1".to_string(),
        name: name.to_string(),
        facet: MediaFacet::Movie,
        library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
        monitored: true,
        tags: vec![],
        canonical_tags: vec![],
        external_ids: vec![],
        created_by: None,
        created_at: Utc::now(),
        year: Some(2024),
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
        aliases: vec![],
        tagged_aliases: vec![],
        metadata_language: Some("eng".into()),
        metadata_fetched_at: None,
        min_availability: None,
        digital_release_date: None,
        movie_release_dates: None,
        folder_path: None,
    }
}

fn test_movie_collection(path: &str) -> Collection {
    Collection {
        id: "collection-1".to_string(),
        title_id: "title-1".to_string(),
        collection_type: CollectionType::Movie,
        collection_index: "1".to_string(),
        label: Some("720p".to_string()),
        ordered_path: Some(path.to_string()),
        narrative_order: None,
        first_episode_number: None,
        last_episode_number: None,
        monitored: true,
        created_at: Utc::now(),
    }
}

fn test_media_file(path: &str) -> TitleMediaFile {
    TitleMediaFile {
        analysis_details: Default::default(),
        analysis_attempt: None,
        analysis_attempt_of_this_source: false,
        id: "media-1".to_string(),
        title_id: "title-1".to_string(),
        episode_id: None,
        series_movie_link_ids: Vec::new(),
        role: crate::MediaFileRole::Primary,
        profile_slot: crate::ProfileSlot::main(),
        file_path: path.to_string(),
        size_bytes: 1_000,
        announced_size_bytes: None,
        source_signature_scheme: None,
        source_signature_value: None,
        content_hashes: None,
        quality_label: Some("720p".to_string()),
        scan_status: crate::MediaFileScanStatus::Scanned,
        created_at: "2026-04-11T00:00:00Z".to_string(),
        video_codec: Some(crate::release_parser::VideoCodec::H265),
        video_width: Some(3840),
        video_height: Some(2160),
        video_bitrate_kbps: Some(15_000),
        video_bit_depth: Some(10),
        video_hdr_format: Some("HDR10".to_string()),
        dovi_profile: None,
        dovi_bl_compat_id: None,
        video_frame_rate: Some("23.976".to_string()),
        video_profile: Some("Main 10".to_string()),
        audio_codec: Some("dts".to_string()),
        audio_profile: Some("DTS-HD MA + DTS:X IMAX".to_string()),
        audio_channels: Some(8),
        audio_bitrate_kbps: Some(4_000),
        audio_languages: vec!["eng".to_string()],
        audio_streams: vec![crate::AudioStreamDetail {
            codec: Some("dts".to_string()),
            profile: Some("DTS-HD MA + DTS:X IMAX".to_string()),
            channels: Some(8),
            language: Some("eng".to_string()),
            name: None,
            bitrate_kbps: Some(4_000),
        }],
        subtitle_languages: vec![],
        subtitle_codecs: vec![],
        subtitle_streams: vec![],
        has_multiaudio: false,
        duration_seconds: Some(7200),
        num_chapters: Some(12),
        container_format: Some("matroska".to_string()),
        scene_name: None,
        release_group: Some("FraMeSToR".to_string()),
        source_type: Some("BluRay".to_string()),
        resolution: Some("2160p".to_string()),
        video_codec_parsed: Some(crate::release_parser::VideoCodec::H264),
        audio_codec_parsed: Some("AAC".to_string()),
        audio_channels_parsed: Some("2.0".to_string()),
        acquisition_score: None,
        scoring_log: None,
        indexer_source: None,
        grabbed_release_title: None,
        grabbed_at: None,
        edition: Some("IMAX Enhanced".to_string()),
        original_file_path: None,
        release_hash: None,
        release_listing_json: None,
        arr_file_evidence: None,
        source: None,
    }
}

#[test]
fn rename_tokens_expose_dynamic_range_revision_and_stereoscopy() {
    let title = test_movie_title("Movie");
    let cases = [
        (
            "Movie.2024.2160p.WEB-DL.HDR10+.PROPER.3D-GROUP",
            "HDR10+",
            "Proper",
            "3D",
        ),
        ("Movie.2024.2160p.WEB-DL.DV.HDR10-GROUP", "DV HDR10", "", ""),
        ("Movie.2024.2160p.WEB-DL.REPACK-GROUP", "", "REPACK", ""),
        ("Movie.2024.1080p.WEB-DL-GROUP", "", "", ""),
    ];

    for (release, dynamic_range, revision, is_3d) in cases {
        let parsed = parse_release_metadata(release);
        let tokens = title_rename_tokens(&title, None, &parsed, "mkv").0;

        assert_eq!(
            tokens.get("dynamic_range").map(String::as_str),
            Some(dynamic_range),
            "{release}"
        );
        assert_eq!(
            tokens.get("revision").map(String::as_str),
            Some(revision),
            "{release}"
        );
        assert_eq!(
            tokens.get("is_3d").map(String::as_str),
            Some(is_3d),
            "{release}"
        );
    }
}

#[test]
fn analysed_dolby_vision_names_its_base_layer() {
    let title = test_movie_title("Movie");
    let cases = [
        // Profile 8 carries an HDR10-compatible base layer.
        ("Movie.2024.2160p.WEB-DL-GROUP", Some(8), None, "DV HDR10"),
        // Profile 5 has no compatible base layer and the name claims none.
        ("Movie.2024.2160p.WEB-DL-GROUP", Some(5), Some(0), "DV"),
        // The name supplies HDR10+ metadata the probe cannot see.
        (
            "Movie.2024.2160p.WEB-DL.DV.HDR10+-GROUP",
            None,
            None,
            "DV HDR10+",
        ),
        // Profile 8.4 is HLG-compatible.
        ("Movie.2024.2160p.WEB-DL-GROUP", Some(8), Some(4), "DV HLG"),
        // Profile 8.2 has an SDR base layer.
        ("Movie.2024.2160p.WEB-DL-GROUP", Some(8), Some(2), "DV"),
    ];

    for (release, dovi_profile, dovi_bl_compat_id, expected) in cases {
        let parsed = parse_release_metadata(release);
        let mut media_file = test_media_file(&format!("/library/{release}.mkv"));
        media_file.video_hdr_format = Some("Dolby Vision".to_string());
        media_file.dovi_profile = dovi_profile;
        media_file.dovi_bl_compat_id = dovi_bl_compat_id;
        let tokens = title_rename_tokens(
            &title,
            Some(RenameMediaEvidence::from_media_file(&media_file)),
            &parsed,
            "mkv",
        )
        .0;

        assert_eq!(
            tokens.get("dynamic_range").map(String::as_str),
            Some(expected),
            "{release} profile {dovi_profile:?} compat {dovi_bl_compat_id:?}"
        );
    }
}

#[test]
fn primary_audio_rename_uses_mono_main_track_instead_of_stereo_commentary() {
    let mut media = test_media_file("/library/Movie.2024.FLAC2.0.mkv");
    let mut commentary = media.audio_streams[0].clone();
    commentary.codec = Some("flac".into());
    commentary.profile = None;
    commentary.channels = Some(2);
    commentary.name = Some("Audio Commentary".into());
    let mut main = commentary.clone();
    main.codec = Some("aac".into());
    main.channels = Some(1);
    main.name = Some("Original Mono".into());
    media.audio_streams = vec![commentary, main];
    media.audio_channels = Some(2); // Older cached summary must not override track evidence.
    let parsed = parse_release_metadata("Movie.2024.FLAC2.0");
    let resolved =
        resolve_rename_common_metadata(Some(&media), &parsed, "Movie", Some("2024"), "mkv");
    assert_eq!(resolved.common.audio_channels, "1.0");
    assert_eq!(resolved.common.audio_codec, "AAC");

    media.audio_streams[1].channels = None;
    media.audio_channels_parsed = Some("2.0".into());
    let resolved =
        resolve_rename_common_metadata(Some(&media), &parsed, "Movie", Some("2024"), "mkv");
    assert_eq!(resolved.common.audio_channels, "");
    assert_eq!(resolved.common.audio_codec, "AAC");

    media.audio_streams[1].channels = Some(1);
    media.audio_streams[1].codec = None;
    media.audio_codec_parsed = Some("FLAC".into());
    let resolved =
        resolve_rename_common_metadata(Some(&media), &parsed, "Movie", Some("2024"), "mkv");
    assert_eq!(resolved.common.audio_channels, "1.0");
    assert_eq!(resolved.common.audio_codec, "");

    media.audio_streams.clear();
    media.audio_codec = None;
    media.audio_profile = None;
    media.audio_channels = None;
    let resolved =
        resolve_rename_common_metadata(Some(&media), &parsed, "Movie", Some("2024"), "mkv");
    assert_eq!(resolved.common.audio_channels, "2.0");
    assert_eq!(resolved.common.audio_codec, "FLAC");
}

#[test]
fn rename_tokens_expose_audio_languages_and_video_bit_depth() {
    let title = test_movie_title("Movie");
    let parsed = parse_release_metadata("Movie.2024.1080p.WEB-DL-GROUP");
    let mut media_file = test_media_file("/library/Movie.2024.1080p.WEB-DL-GROUP.mkv");
    media_file.video_bit_depth = Some(10);
    media_file.audio_languages = vec!["jpn".into(), "eng".into(), "und".into(), "jpn".into()];

    let tokens = title_rename_tokens(
        &title,
        Some(RenameMediaEvidence::from_media_file(&media_file)),
        &parsed,
        "mkv",
    )
    .0;
    assert_eq!(
        tokens.get("audio_languages").map(String::as_str),
        Some("JPN+ENG")
    );
    assert_eq!(
        tokens.get("video_bit_depth").map(String::as_str),
        Some("10")
    );

    let analysis = crate::MediaFileAnalysis {
        video_bit_depth: Some(8),
        audio_languages: vec!["eng".into()],
        ..Default::default()
    };
    let tokens = title_rename_tokens(
        &title,
        Some(RenameMediaEvidence::from_analysis(&analysis)),
        &parsed,
        "mkv",
    )
    .0;
    assert_eq!(
        tokens.get("audio_languages").map(String::as_str),
        Some("ENG")
    );
    assert_eq!(tokens.get("video_bit_depth").map(String::as_str), Some("8"));

    // Unknown facts render empty, like every other optional token.
    media_file.video_bit_depth = None;
    media_file.audio_languages.clear();
    for evidence in [
        None,
        Some(RenameMediaEvidence::from_media_file(&media_file)),
    ] {
        let tokens = title_rename_tokens(&title, evidence, &parsed, "mkv").0;
        assert_eq!(tokens.get("audio_languages").map(String::as_str), Some(""));
        assert_eq!(tokens.get("video_bit_depth").map(String::as_str), Some(""));
    }

    for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
        validate_rename_template_for_facet(
            "{title} [{audio_languages}][{video_bit_depth}bit].{ext}",
            &facet,
        )
        .expect("both tokens are offered for every facet");
    }
}

#[test]
fn resolve_rename_common_metadata_prefers_analysis_over_parsed_metadata() {
    let media_file = test_media_file("/library/Movie.2024.720p.WEB-DL.AAC2.0.H.264-Parsed.mkv");
    let parsed = parse_release_metadata("Movie.2024.720p.WEB-DL.AAC2.0.H.264-Parsed");

    let resolved =
        resolve_rename_common_metadata(Some(&media_file), &parsed, "Movie", Some("2024"), "mkv");

    assert_eq!(resolved.common.quality, "2160p");
    assert_eq!(resolved.common.source, "BluRay");
    assert_eq!(resolved.common.video_codec, "H.265");
    assert_eq!(resolved.common.audio_codec, "DTS:X");
    assert_eq!(resolved.common.audio_channels, "7.1");
    assert_eq!(resolved.common.group, "FraMeSToR");
    assert_eq!(resolved.edition, "IMAX Enhanced");
}

#[test]
fn resolve_rename_common_metadata_never_renders_a_parse_hint_as_edition() {
    let with_remux =
        "Paper Lantern Engine (2007) {tmdb-900001} [Remux][1080p][DTS-HD MA][5.1][H.264]";
    let without_remux = "Paper Lantern Engine (2007) {tmdb-900001} [1080p][DTS-HD MA][5.1][H.264]";
    for name in [with_remux, without_remux] {
        let parsed = parse_release_metadata(name);
        assert_eq!(parsed.edition, None, "{name}");
        let mut media_file = test_media_file(&format!("/library/{name}.mkv"));
        media_file.edition = None;
        let resolved = resolve_rename_common_metadata(
            Some(&media_file),
            &parsed,
            "Paper Lantern Engine",
            Some("2007"),
            "mkv",
        );
        assert_eq!(resolved.edition, "", "{name}");

        let resolved = resolve_rename_common_metadata(
            None,
            &parsed,
            "Paper Lantern Engine",
            Some("2007"),
            "mkv",
        );
        assert_eq!(resolved.edition, "", "{name}");
    }
}

#[test]
fn resolve_rename_common_metadata_falls_back_to_parsed_edition() {
    let parsed =
        parse_release_metadata("Paper.Lantern.Engine.2007.Directors.Cut.1080p.BluRay.x264-GRP");
    let parsed_edition = parsed.edition.clone().expect("parsed edition");
    assert!(parsed_edition.contains("Cut"), "{parsed_edition}");

    let mut media_file = test_media_file("/library/Paper Lantern Engine (2007).mkv");
    media_file.edition = None;
    let resolved = resolve_rename_common_metadata(
        Some(&media_file),
        &parsed,
        "Paper Lantern Engine",
        Some("2007"),
        "mkv",
    );
    assert_eq!(resolved.edition, parsed_edition);

    media_file.edition = Some("Extended".to_string());
    let resolved = resolve_rename_common_metadata(
        Some(&media_file),
        &parsed,
        "Paper Lantern Engine",
        Some("2007"),
        "mkv",
    );
    assert_eq!(resolved.edition, "Extended");
}

#[test]
fn resolve_rename_common_metadata_uses_persisted_parsed_backup_when_analysis_missing() {
    let mut media_file = test_media_file("/library/Movie.2024.mkv");
    media_file.video_codec = None;
    media_file.video_width = None;
    media_file.video_height = None;
    media_file.audio_codec = None;
    media_file.audio_profile = None;
    media_file.audio_channels = None;
    media_file.audio_streams.clear();
    media_file.source_type = Some("WEB-DL".to_string());
    media_file.release_group = Some("NTb".to_string());
    media_file.video_codec_parsed = Some(crate::release_parser::VideoCodec::H265);
    media_file.audio_codec_parsed = Some("TrueHD Atmos".to_string());
    media_file.audio_channels_parsed = Some("7.1".to_string());
    media_file.quality_label = Some("1080p".to_string());
    let parsed = parse_release_metadata("Movie");

    let resolved =
        resolve_rename_common_metadata(Some(&media_file), &parsed, "Movie", Some("2024"), "mkv");

    assert_eq!(resolved.common.quality, "1080p");
    assert_eq!(resolved.common.source, "WEB-DL");
    assert_eq!(resolved.common.video_codec, "H.265");
    assert_eq!(resolved.common.audio_codec, "TrueHD Atmos");
    assert_eq!(resolved.common.audio_channels, "7.1");
    assert_eq!(resolved.common.group, "NTb");
}

fn probed_series_analysis(channels: i32, layout: &str) -> crate::MediaFileAnalysis {
    crate::MediaFileAnalysis {
        details: scryer_media_types::AnalysisDetails {
            revision: scryer_media_types::ANALYSIS_REVISION,
            streams: vec![scryer_media_types::StreamDetail {
                kind: scryer_media_types::StreamKind::Audio,
                codec: Some(scryer_media_types::Codec::Aac),
                channels: Some(channels),
                metadata: scryer_media_types::StreamMetadata {
                    channel_layout: Some(layout.to_string()),
                    ..Default::default()
                },
                ..Default::default()
            }],
            ..Default::default()
        },
        video_codec: Some(crate::release_parser::VideoCodec::H264),
        video_width: Some(1920),
        video_height: Some(1080),
        video_bitrate_kbps: None,
        video_bit_depth: None,
        video_hdr_format: None,
        dovi_profile: None,
        dovi_bl_compat_id: None,
        video_frame_rate: None,
        video_profile: None,
        audio_codec: Some("aac".to_string()),
        audio_profile: None,
        audio_channels: Some(channels),
        audio_bitrate_kbps: None,
        audio_languages: vec!["eng".to_string()],
        audio_streams: vec![crate::AudioStreamDetail {
            codec: Some("aac".to_string()),
            profile: None,
            channels: Some(channels),
            language: Some("eng".to_string()),
            name: None,
            bitrate_kbps: None,
        }],
        subtitle_languages: vec![],
        subtitle_codecs: vec![],
        subtitle_streams: vec![],
        has_multiaudio: false,
        duration_seconds: Some(1440),
        num_chapters: None,
        container_format: Some("matroska".to_string()),
    }
}

/// The row import records for `analysis`: the same probe, and no stored
/// fallbacks beyond what the release name already parses to.
fn media_file_recorded_from_analysis(
    path: &str,
    episode_id: &str,
    analysis: &crate::MediaFileAnalysis,
) -> TitleMediaFile {
    let mut media_file = test_media_file(path);
    media_file.episode_id = Some(episode_id.to_string());
    media_file.analysis_details = analysis.details.clone();
    media_file.video_codec = analysis.video_codec;
    media_file.video_width = analysis.video_width;
    media_file.video_height = analysis.video_height;
    media_file.video_hdr_format = analysis.video_hdr_format.clone();
    media_file.dovi_profile = analysis.dovi_profile;
    media_file.dovi_bl_compat_id = analysis.dovi_bl_compat_id;
    media_file.audio_codec = analysis.audio_codec.clone();
    media_file.audio_profile = analysis.audio_profile.clone();
    media_file.audio_channels = analysis.audio_channels;
    media_file.audio_streams = analysis.audio_streams.clone();
    media_file.audio_languages = analysis.audio_languages.clone();
    media_file.video_bit_depth = analysis.video_bit_depth;
    media_file.quality_label = None;
    media_file.release_group = None;
    media_file.source_type = None;
    media_file.video_codec_parsed = None;
    media_file.audio_codec_parsed = None;
    media_file.audio_channels_parsed = None;
    media_file.edition = None;
    media_file
}

fn test_series_episode() -> Episode {
    Episode {
        layout: None,
        id: "episode-1".to_string(),
        title_id: "title-1".to_string(),
        collection_id: None,
        episode_type: scryer_domain::EpisodeType::Standard,
        episode_number: Some("1".to_string()),
        season_number: Some("1".to_string()),
        episode_label: None,
        title: Some("First Lantern".to_string()),
        air_date: None,
        duration_seconds: None,
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: Some("1".to_string()),
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: None,
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: Utc::now(),
    }
}

fn library_series_tokens(
    title: &Title,
    media_file: &TitleMediaFile,
    episode: &Episode,
    parsed: &ParsedReleaseMetadata,
) -> BTreeMap<String, String> {
    let episodes_by_id = HashMap::from([(episode.id.clone(), episode.clone())]);
    let source = GroupedTitleMediaFile {
        file: media_file.clone(),
        episode_ids: vec![episode.id.clone()],
    };
    let rename_metadata = resolve_series_rename_metadata(
        &[],
        &HashMap::new(),
        &episodes_by_id,
        &source,
        parsed,
        scryer_domain::LibraryNumbering::Official,
    );
    series_media_file_rename_tokens(title, media_file, parsed, "mkv", &rename_metadata)
}

#[test]
fn import_and_library_rename_render_identical_series_tokens() {
    let mut title = test_movie_title("Lantern Harbor");
    title.facet = MediaFacet::Anime;
    let episode = test_series_episode();
    let release = "Lantern.Harbor.S01E01.1080p.WEB-DL.AAC2.0.H.264.HDR10+.PROPER.3D-Glimmerwick";
    let parsed = parse_release_metadata(release);

    for (channels, layout, expected_channels) in [(2, "stereo", "2.0"), (6, "5.1(side)", "5.1")] {
        let mut analysis = probed_series_analysis(channels, layout);
        analysis.video_hdr_format = Some("HDR10+".to_string());
        let media_file = media_file_recorded_from_analysis(
            &format!("/library/Lantern Harbor/{release}.mkv"),
            &episode.id,
            &analysis,
        );

        let import_tokens = crate::import_workflow::episode_import_rename_tokens(
            &title,
            &parsed,
            Some(&analysis),
            "mkv",
            1,
            "1",
            episode.absolute_number.as_deref(),
            episode.title.as_deref(),
            None,
            None,
        );
        let library_tokens = library_series_tokens(&title, &media_file, &episode, &parsed);

        assert_eq!(import_tokens, library_tokens, "{channels}-channel track");
        assert_eq!(
            import_tokens.get("audio_codec").map(String::as_str),
            Some("AAC")
        );
        assert_eq!(
            import_tokens.get("audio_channels").map(String::as_str),
            Some(expected_channels)
        );
        assert_eq!(
            import_tokens.get("absolute_episode").map(String::as_str),
            Some("001")
        );
        assert_eq!(
            import_tokens.get("dynamic_range").map(String::as_str),
            Some("HDR10+")
        );
        assert_eq!(
            import_tokens.get("revision").map(String::as_str),
            Some("Proper")
        );
        assert_eq!(import_tokens.get("is_3d").map(String::as_str), Some("3D"));
    }
}

#[test]
fn import_and_library_rename_keep_the_year_in_series_file_titles() {
    let episode = test_series_episode();
    let release = "Lantern.Harbor.2018.S01E01.1080p.WEB-DL.AAC2.0.H.264-Glimmerwick";
    let parsed = parse_release_metadata(release);
    let analysis = probed_series_analysis(2, "stereo");
    let media_file = media_file_recorded_from_analysis(
        &format!("/library/Lantern Harbor (2018)/{release}.mkv"),
        &episode.id,
        &analysis,
    );

    for (facet, template) in [
        (MediaFacet::Series, crate::DEFAULT_RENAME_TEMPLATE_SERIES),
        (MediaFacet::Anime, crate::DEFAULT_RENAME_TEMPLATE_ANIME),
    ] {
        let mut title = test_movie_title("Lantern Harbor (2018)");
        title.facet = facet.clone();
        title.year = Some(2018);

        let import_tokens = crate::import_workflow::episode_import_rename_tokens(
            &title,
            &parsed,
            Some(&analysis),
            "mkv",
            1,
            "1",
            episode.absolute_number.as_deref(),
            episode.title.as_deref(),
            None,
            None,
        );
        let library_tokens = library_series_tokens(&title, &media_file, &episode, &parsed);

        assert_eq!(import_tokens, library_tokens, "{facet:?}");
        assert_eq!(
            import_tokens.get("title").map(String::as_str),
            Some("Lantern Harbor (2018)"),
            "{facet:?}"
        );
        assert_eq!(
            import_tokens.get("year").map(String::as_str),
            Some("2018"),
            "{facet:?}"
        );

        let rendered = render_rename_template(template, &import_tokens);
        assert!(
            rendered.starts_with("Lantern Harbor (2018) - S01E01"),
            "{facet:?}: {rendered}"
        );
        assert_eq!(
            rendered.matches("(2018)").count(),
            1,
            "{facet:?}: {rendered}"
        );
    }
}

#[test]
fn series_folder_keeps_a_single_year_when_the_title_name_carries_one() {
    for facet in [MediaFacet::Series, MediaFacet::Anime] {
        let mut title = test_movie_title("Lantern Harbor (2018)");
        title.facet = facet.clone();
        title.year = Some(2018);

        let tokens = build_title_folder_tokens(&title, title.year);

        assert_eq!(
            render_title_folder_template(crate::DEFAULT_FOLDER_TEMPLATE_SERIES, &tokens),
            "Lantern Harbor (2018)",
            "{facet:?}"
        );
    }
}

/// A catalog name with a year hint, one without but with a known year, and one
/// with no year at all: (name, year, title_with_year, title_without_year).
const TITLE_YEAR_CASES: [(&str, Option<i32>, &str, &str); 3] = [
    (
        "Lantern Harbor (2018)",
        Some(2018),
        "Lantern Harbor (2018)",
        "Lantern Harbor",
    ),
    (
        "Lantern Harbor",
        Some(2018),
        "Lantern Harbor (2018)",
        "Lantern Harbor",
    ),
    ("Lantern Harbor", None, "Lantern Harbor", "Lantern Harbor"),
];

/// The file tokens each facet builds: import-time episode tokens for series and
/// anime (checked against the library rename tokens), title tokens for movies.
fn file_rename_tokens_for(title: &Title) -> BTreeMap<String, String> {
    let parsed = parse_release_metadata("Lantern.Harbor.S01E01.1080p.WEB-DL-Glimmerwick");
    if title.facet == MediaFacet::Movie {
        return title_rename_tokens(title, None, &parsed, "mkv").0;
    }
    let episode = test_series_episode();
    let analysis = probed_series_analysis(2, "stereo");
    let media_file = media_file_recorded_from_analysis(
        "/library/Lantern Harbor/Lantern.Harbor.S01E01.mkv",
        &episode.id,
        &analysis,
    );
    let import_tokens = crate::import_workflow::episode_import_rename_tokens(
        title,
        &parsed,
        Some(&analysis),
        "mkv",
        1,
        "1",
        episode.absolute_number.as_deref(),
        episode.title.as_deref(),
        None,
        None,
    );
    let library_tokens = library_series_tokens(title, &media_file, &episode, &parsed);
    assert_eq!(import_tokens, library_tokens, "{:?}", title.facet);
    import_tokens
}

#[test]
fn title_year_tokens_render_the_year_at_most_once_for_every_facet() {
    for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
        for (name, year, with_year, without_year) in TITLE_YEAR_CASES {
            let mut title = test_movie_title(name);
            title.facet = facet.clone();
            title.year = year;
            let case = format!("{facet:?} {name:?} {year:?}");

            let tokens = file_rename_tokens_for(&title);
            assert_eq!(
                tokens.get("title_with_year").map(String::as_str),
                Some(with_year),
                "{case}"
            );
            assert_eq!(
                tokens.get("title_without_year").map(String::as_str),
                Some(without_year),
                "{case}"
            );
            let expected_title = if facet == MediaFacet::Movie {
                without_year
            } else {
                name
            };
            assert_eq!(
                tokens.get("title").map(String::as_str),
                Some(expected_title),
                "{case}"
            );
            assert_eq!(
                tokens.get("year").map(String::as_str),
                Some(
                    year.map(|value| value.to_string())
                        .unwrap_or_default()
                        .as_str()
                ),
                "{case}"
            );

            let template = if facet == MediaFacet::Movie {
                "{title_with_year} - {quality}.{ext}"
            } else {
                "{title_with_year} - S{season:2}E{episode:2} - {quality}.{ext}"
            };
            validate_rename_template_for_facet(template, &facet).expect("token is supported");
            let rendered = render_rename_template(template, &tokens);
            assert!(rendered.starts_with(with_year), "{case}: {rendered}");
            assert!(rendered.matches("2018").count() <= 1, "{case}: {rendered}");

            let without_template = "{title_without_year}{?year: ({year})}.{ext}";
            validate_rename_template_for_facet(without_template, &facet)
                .expect("token is supported");
            let rendered = render_rename_template(without_template, &tokens);
            let expected = match year {
                Some(_) => "Lantern Harbor (2018).mkv",
                None => "Lantern Harbor.mkv",
            };
            assert_eq!(rendered, expected, "{case}");
        }
    }
}

#[test]
fn title_year_tokens_work_with_optional_groups_and_filters() {
    let mut title = test_movie_title("Lantern Harbor (2018)");
    title.facet = MediaFacet::Series;
    let tokens = file_rename_tokens_for(&title);

    let template =
        "{?title_with_year:{title_with_year|space:.}} - {title_without_year|truncate:7}.{ext}";
    validate_rename_template_for_facet(template, &MediaFacet::Series).expect("valid template");
    assert_eq!(
        render_rename_template(template, &tokens),
        "Lantern.Harbor.(2018) - Lantern.mkv"
    );
}

#[test]
fn folder_templates_accept_title_year_tokens() {
    for template in [
        "{title_with_year}",
        "{title_without_year} ({year})",
        "{title_with_year|space:_} [{tmdb_id}]",
    ] {
        validate_title_folder_template(template).expect("title folder template");
    }
    validate_season_folder_template("{title_without_year} S{season:2}")
        .expect("season folder template");
    validate_specials_folder_template("{title_with_year} Specials")
        .expect("specials folder template");

    for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
        for (name, year, with_year, without_year) in TITLE_YEAR_CASES {
            let mut title = test_movie_title(name);
            title.facet = facet.clone();
            title.year = year;
            let case = format!("{facet:?} {name:?} {year:?}");
            let tokens = build_title_folder_tokens(&title, year);

            assert_eq!(
                render_title_folder_template("{title_with_year}", &tokens),
                with_year,
                "{case}"
            );
            assert_eq!(
                render_title_folder_template("{title_without_year}", &tokens),
                without_year,
                "{case}"
            );
            assert_eq!(
                render_title_folder_template("{title}", &tokens),
                without_year,
                "{case}"
            );
            assert_eq!(
                render_episode_folder_name(
                    &title,
                    2,
                    None,
                    "{title_with_year} S{season:2}",
                    "Specials"
                ),
                format!("{with_year} S02"),
                "{case}"
            );
        }
    }
}

#[test]
fn title_with_year_keeps_a_bracketed_year_and_ignores_a_year_inside_the_name() {
    let mut bracketed = test_movie_title("Lantern Harbor [2018]");
    bracketed.year = Some(2018);
    let tokens = build_title_folder_tokens(&bracketed, bracketed.year);
    assert_eq!(tokens["title_with_year"], "Lantern Harbor [2018]");
    assert_eq!(tokens["title_without_year"], "Lantern Harbor");

    let mut numbered = test_movie_title("Harbor 2049");
    numbered.year = Some(2017);
    let tokens = build_title_folder_tokens(&numbered, numbered.year);
    assert_eq!(tokens["title_with_year"], "Harbor 2049 (2017)");
    assert_eq!(tokens["title_without_year"], "Harbor 2049");
}

#[test]
fn movie_rename_items_render_title_year_tokens() {
    let dir = tempfile::tempdir().expect("tempdir");
    let current_path = dir
        .path()
        .join("Lantern.Harbor.2018.1080p.BluRay.x264-GROUP.mkv");
    std::fs::write(&current_path, b"movie").expect("seed movie file");
    let current_path = current_path.to_string_lossy().to_string();

    let mut title = test_movie_title("Lantern Harbor (2018)");
    title.year = Some(2018);
    let collection = test_movie_collection(&current_path);
    let media_file = test_media_file(&current_path);
    let mut planning = RenamePlanningState::default();
    let mut options = MovieRenamePlanOptions {
        media_root: dir.path().to_str().expect("tempdir path"),
        folder_template: "{title_with_year}",
        template: "{title_with_year} - {title_without_year}.{ext}",
        missing_metadata_policy: &RenameMissingMetadataPolicy::FallbackTitle,
        quality_profile_names: &Default::default(),
        planning: &mut planning,
    };

    let items =
        build_movie_rename_plan_items(&title, vec![collection], vec![media_file], &mut options);

    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].normalized_filename.as_deref(),
        Some("Lantern Harbor (2018) - Lantern Harbor.mkv")
    );
}

#[test]
fn library_rename_never_renders_a_layout_word_as_audio_channels() {
    let mut title = test_movie_title("Lantern Harbor");
    title.facet = MediaFacet::Series;
    let episode = test_series_episode();
    let parsed = parse_release_metadata("Lantern.Harbor.S01E01");
    let analysis = probed_series_analysis(2, "stereo");
    let media_file = media_file_recorded_from_analysis(
        "/library/Lantern Harbor/Lantern.Harbor.S01E01.mkv",
        &episode.id,
        &analysis,
    );

    let tokens = library_series_tokens(&title, &media_file, &episode, &parsed);

    assert_eq!(
        tokens.get("audio_channels").map(String::as_str),
        Some("2.0")
    );
    assert!(
        tokens.values().all(|value| !value.contains("stereo")),
        "{tokens:?}"
    );
}

#[test]
fn movie_rename_items_use_matched_media_file_analysis_instead_of_path_parse() {
    let dir = tempfile::tempdir().expect("tempdir");
    let current_path = dir
        .path()
        .join("Movie.2024.720p.WEB-DL.AAC2.0.H.264-Parsed.mkv");
    std::fs::write(&current_path, b"movie").expect("seed movie file");
    let current_path = current_path.to_string_lossy().to_string();

    let title = test_movie_title("Movie (2024)");
    let collection = test_movie_collection(&current_path);
    let media_file = test_media_file(&current_path);
    let mut planning = RenamePlanningState::default();
    let mut options = MovieRenamePlanOptions {
        media_root: dir.path().to_str().expect("tempdir path"),
        folder_template: "{title} ({year})",
        template: "{title} ({year}) [{quality} {video_codec} {audio_codec} {audio_channels}].{ext}",
        missing_metadata_policy: &RenameMissingMetadataPolicy::FallbackTitle,
        quality_profile_names: &Default::default(),
        planning: &mut planning,
    };

    let items = build_movie_rename_plan_items(
        &title,
        vec![collection],
        vec![media_file.clone()],
        &mut options,
    );

    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].media_file_id.as_deref(),
        Some(media_file.id.as_str())
    );
    assert_eq!(
        items[0].normalized_filename.as_deref(),
        Some("Movie (2024) [2160p H.265 DTS X 7.1].mkv")
    );
}

#[test]
fn movie_rename_items_render_external_id_tokens() {
    let dir = tempfile::tempdir().expect("tempdir");
    let current_path = dir.path().join("Movie.2024.1080p.BluRay.x264-GROUP.mkv");
    std::fs::write(&current_path, b"movie").expect("seed movie file");
    let current_path = current_path.to_string_lossy().to_string();

    let mut title = test_movie_title("Movie (2024)");
    title.imdb_id = Some("0468569".to_string());
    title.external_ids = vec![
        ExternalId::new("tmdb".to_string(), "155".to_string()),
        ExternalId::new("tvdb".to_string(), "123456".to_string()),
        ExternalId::new("anidb".to_string(), "69".to_string()),
        ExternalId::new("mal".to_string(), "21".to_string()),
        ExternalId::new("anilist".to_string(), "21".to_string()),
    ];
    let collection = test_movie_collection(&current_path);
    let media_file = test_media_file(&current_path);
    let mut planning = RenamePlanningState::default();
    let mut options = MovieRenamePlanOptions {
        media_root: dir.path().to_str().expect("tempdir path"),
        folder_template: "{title} ({year}) [{tmdb_id}]",
        template: "{title} ({year}) [{imdb_id} {tmdb_id} {tvdb_id} {anidb_id} {mal_id} {anilist_id}].{ext}",
        missing_metadata_policy: &RenameMissingMetadataPolicy::FallbackTitle,
        quality_profile_names: &Default::default(),
        planning: &mut planning,
    };

    let items =
        build_movie_rename_plan_items(&title, vec![collection], vec![media_file], &mut options);

    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].normalized_filename.as_deref(),
        Some("Movie (2024) [tt0468569 155 123456 69 21 21].mkv")
    );
}

#[test]
fn movie_rename_items_use_saved_hydrated_localized_title_name() {
    let dir = tempfile::tempdir().expect("tempdir");
    let current_path = dir.path().join("Sandline.2021.1080p.BluRay.x264-GROUP.mkv");
    std::fs::write(&current_path, b"movie").expect("seed movie file");
    let current_path = current_path.to_string_lossy().to_string();

    let mut title = test_movie_title("サンドライン");
    title.year = Some(2021);
    title.aliases = vec!["Sandline".to_string()];
    title.metadata_language = Some("jpn".to_string());
    let collection = test_movie_collection(&current_path);
    let media_file = test_media_file(&current_path);
    let mut planning = RenamePlanningState::default();
    let mut options = MovieRenamePlanOptions {
        media_root: dir.path().to_str().expect("tempdir path"),
        folder_template: "{title} ({year})",
        template: "{title}.{ext}",
        missing_metadata_policy: &RenameMissingMetadataPolicy::FallbackTitle,
        quality_profile_names: &Default::default(),
        planning: &mut planning,
    };

    let items =
        build_movie_rename_plan_items(&title, vec![collection], vec![media_file], &mut options);

    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].normalized_filename.as_deref(),
        Some("サンドライン.mkv")
    );
    assert!(items[0].proposed_path.as_deref().is_some_and(|path| {
        std::path::Path::new(path)
            .file_name()
            .is_some_and(|name| name == "サンドライン.mkv")
    }));
}

#[test]
fn collision_policy_as_str() {
    assert_eq!(RenameCollisionPolicy::Skip.as_str(), "skip");
    assert_eq!(RenameCollisionPolicy::Error.as_str(), "error");
    assert_eq!(
        RenameCollisionPolicy::ReplaceIfBetter.as_str(),
        "replace_if_better"
    );
}

#[test]
fn missing_metadata_policy_as_str() {
    assert_eq!(RenameMissingMetadataPolicy::Skip.as_str(), "skip");
    assert_eq!(
        RenameMissingMetadataPolicy::FallbackTitle.as_str(),
        "fallback_title"
    );
}

/// An SMB share hands back decomposed names for files written precomposed, so
/// without normalization every accented title plans a rename forever, and each
/// pass does real work over the network.
#[test]
fn rename_planning_key_ignores_unicode_form() {
    let precomposed = "/media/TV/Pok\u{e9}mon/Pok\u{e9}mon - S20E01.mkv";
    let decomposed = "/media/TV/Poke\u{301}mon/Poke\u{301}mon - S20E01.mkv";
    assert_ne!(precomposed, decomposed, "the spellings differ as bytes");
    assert_eq!(
        rename_planning_path_key(precomposed),
        rename_planning_path_key(decomposed)
    );
}

#[test]
fn rename_planning_key_still_separates_different_paths() {
    assert_ne!(
        rename_planning_path_key("/media/TV/Show/one.mkv"),
        rename_planning_path_key("/media/TV/Show/two.mkv")
    );
}

fn planned_folder(title_id: &str, folder_path: &str) -> RenamePlanTitleFolder {
    RenamePlanTitleFolder {
        title_id: title_id.to_string(),
        folder_path: folder_path.to_string(),
    }
}

fn overlap_titles(overlap: &PlannedTitleFolderOverlap<'_>) -> (String, String) {
    (
        overlap.outer.folder.title_id.clone(),
        overlap.inner.folder.title_id.clone(),
    )
}

#[test]
fn two_titles_planned_into_the_same_folder_overlap() {
    let folders = vec![
        planned_folder("title-a", "/media/movies/Shared Name (2024)"),
        planned_folder("title-b", "/media/movies/Other Name (2021)"),
        planned_folder("title-c", "/media/movies/Shared Name (2024)/"),
    ];
    let overlap = planned_title_folder_overlap(&folders, &[]).expect("the shared folder is found");
    assert!(!overlap.nested);
    let (outer, inner) = overlap_titles(&overlap);
    let mut pair = [outer, inner];
    pair.sort();
    assert_eq!(pair, ["title-a", "title-c"]);
}

#[test]
fn nested_title_case_only_destinations_are_blocked_when_volume_case_is_unknown() {
    let root = tempfile::tempdir().unwrap();
    let planned = [
        planned_folder("first", &root.path().join("E/Example").to_string_lossy()),
        planned_folder("second", &root.path().join("e/example").to_string_lossy()),
    ];
    assert!(planned_title_folder_overlap(&planned, &[]).is_some());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
}

#[test]
fn a_title_planned_inside_another_titles_folder_overlaps() {
    let folders = vec![
        planned_folder("title-inner", "/media/movies/Outer Name (2020)/Extras Name"),
        planned_folder("title-outer", "/media/movies/Outer Name (2020)"),
    ];
    let overlap = planned_title_folder_overlap(&folders, &[]).expect("the nesting is found");
    assert!(overlap.nested);
    assert_eq!(
        overlap_titles(&overlap),
        ("title-outer".to_string(), "title-inner".to_string())
    );
}

#[test]
fn distinct_planned_folders_do_not_overlap() {
    let folders = vec![
        planned_folder("title-a", "/media/movies/Name (2020)"),
        // A shared name prefix is not containment.
        planned_folder("title-b", "/media/movies/Name (2020) Remastered"),
        planned_folder("title-c", "/media/series/Name (2020)"),
        // One title listed twice is still one title.
        planned_folder("title-a", "/media/movies/Name (2020)"),
    ];
    assert!(planned_title_folder_overlap(&folders, &[]).is_none());
}

#[test]
fn titles_left_where_they_are_never_overlap_each_other() {
    let planned = vec![planned_folder(
        "title-moving",
        "/media/movies/Fresh Name (2022)",
    )];
    let standing = vec![
        planned_folder("title-a", "/media/movies/Shared Name (2024)"),
        planned_folder("title-b", "/media/movies/Shared Name (2024)"),
        planned_folder("title-c", "/media/movies/Shared Name (2024)/Nested Name"),
    ];
    assert!(planned_title_folder_overlap(&planned, &standing).is_none());
}

#[test]
fn a_planned_folder_that_is_another_titles_current_folder_overlaps() {
    let planned = vec![planned_folder(
        "title-moving",
        "/media/movies/Shared Name (2024)",
    )];
    let standing = vec![planned_folder(
        "title-idle",
        "/media/movies/Shared Name (2024)/",
    )];
    let overlap =
        planned_title_folder_overlap(&planned, &standing).expect("the shared folder is found");
    assert!(!overlap.nested);
    assert!(overlap.outer.planned != overlap.inner.planned);
}

#[test]
fn a_planned_folder_nested_with_another_titles_current_folder_overlaps() {
    let planned = vec![planned_folder(
        "title-moving",
        "/media/movies/Outer Name (2020)/Inner Name",
    )];
    let standing = vec![planned_folder(
        "title-idle",
        "/media/movies/Outer Name (2020)",
    )];
    let overlap = planned_title_folder_overlap(&planned, &standing).expect("inside is found");
    assert!(overlap.nested);
    assert_eq!(
        overlap_titles(&overlap),
        ("title-idle".to_string(), "title-moving".to_string())
    );

    let planned = vec![planned_folder(
        "title-moving",
        "/media/movies/Outer Name (2020)",
    )];
    let standing = vec![planned_folder(
        "title-idle",
        "/media/movies/Outer Name (2020)/Inner Name",
    )];
    let overlap = planned_title_folder_overlap(&planned, &standing).expect("around is found");
    assert!(overlap.nested);
    assert_eq!(
        overlap_titles(&overlap),
        ("title-moving".to_string(), "title-idle".to_string())
    );
}

// ── layout check ──────────────────────────────────────────────────────────

fn apply_result(
    path: &str,
    write_action: RenameWriteAction,
    status: RenameApplyStatus,
) -> RenameApplyItemResult {
    RenameApplyItemResult {
        collection_id: None,
        media_file_id: None,
        series_movie_link_ids: Vec::new(),
        current_path: path.to_string(),
        proposed_path: None,
        final_path: None,
        write_action,
        status,
        reason_code: crate::StoredRenameReason::parse(""),
        error_message: None,
    }
}

/// A title follows its layout only when every laid-out file has a result and
/// every result for it ended in place.
#[test]
fn a_layout_is_followed_only_when_every_laid_out_file_ended_in_place() {
    let check = |paths: &[&str]| RenameLayoutCheck {
        title_id: "title-1".to_string(),
        layouts: Vec::new(),
        layout_file_paths: paths.iter().map(|path| path.to_string()).collect(),
    };
    let results = vec![
        apply_result(
            "/a.mkv",
            RenameWriteAction::Move,
            RenameApplyStatus::Applied,
        ),
        apply_result(
            "/b.mkv",
            RenameWriteAction::Noop,
            RenameApplyStatus::Skipped,
        ),
        apply_result("/c.mkv", RenameWriteAction::Move, RenameApplyStatus::Failed),
        apply_result(
            "/d.mkv",
            RenameWriteAction::Move,
            RenameApplyStatus::Applied,
        ),
        apply_result(
            "/d.mkv",
            RenameWriteAction::Move,
            RenameApplyStatus::Skipped,
        ),
    ];
    let placement = rename_results_in_place(&results);
    assert!(check(&["/a.mkv", "/b.mkv"]).files_follow_layout(&placement));
    assert!(check(&[]).files_follow_layout(&placement));
    assert!(!check(&["/a.mkv", "/c.mkv"]).files_follow_layout(&placement));
    assert!(!check(&["/a.mkv", "/missing.mkv"]).files_follow_layout(&placement));
    assert!(!check(&["/d.mkv"]).files_follow_layout(&placement));
}

#[test]
fn quality_profile_token_names_added_profiles_and_leaves_main_bare() {
    let template = "{title} ({year}) - {quality}{?quality_profile: - {quality_profile}}.{ext}";
    let added = scryer_domain::ProfileSlot::new_added();
    let render = |profile_slot: &scryer_domain::ProfileSlot| {
        let mut t = tokens(&[
            ("title", "Quiet Meridian"),
            ("year", "2024"),
            ("quality", "2160p"),
            ("ext", "mkv"),
        ]);
        t.insert(
            QUALITY_PROFILE_RENAME_TOKEN.to_string(),
            quality_profile_rename_token(profile_slot, "Ultra"),
        );
        render_rename_template(template, &t)
    };

    assert_eq!(
        render(&scryer_domain::ProfileSlot::main()),
        "Quiet Meridian (2024) - 2160p.mkv"
    );
    assert_eq!(render(&added), "Quiet Meridian (2024) - 2160p - Ultra.mkv");
    for facet in [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime] {
        validate_rename_template_for_facet(template, &facet)
            .unwrap_or_else(|error| panic!("{facet:?} accepts the token: {error}"));
    }
}

#[test]
fn a_template_names_the_quality_profile_directly_or_as_a_guard() {
    assert!(rename_template_names_quality_profile(
        "{title} - {quality_profile}.{ext}"
    ));
    assert!(rename_template_names_quality_profile(
        "{title}{?quality_profile: - {quality_profile}}.{ext}"
    ));
    assert!(!rename_template_names_quality_profile(
        "{title} ({year}) - {quality}.{ext}"
    ));
    assert!(!rename_template_names_quality_profile(
        "{title} - {{quality_profile}}.{ext}"
    ));
}

/// Whether either file's stem reads as the other's `<stem>.` sibling, the
/// way subtitle attribution and rename companion matching read them.
fn stems_read_as_siblings(first: &str, second: &str) -> bool {
    let stem = |name: &str| {
        Path::new(name)
            .file_stem()
            .expect("a file stem")
            .to_string_lossy()
            .into_owned()
    };
    let (first, second) = (stem(first), stem(second));
    second.starts_with(&format!("{first}.")) || first.starts_with(&format!("{second}."))
}

#[test]
fn an_accepted_template_keeps_each_quality_profiles_file_stem_apart() {
    let refused = "{title} ({year}) - {quality}{?quality_profile:.{quality_profile}}.{ext}";
    let accepted = "{title} ({year}) - {quality}{?quality_profile: - {quality_profile}}.{ext}";
    let added = scryer_domain::ProfileSlot::new_added();
    let main = scryer_domain::ProfileSlot::main();
    let render = |template: &str, profile_slot: &scryer_domain::ProfileSlot, name: &str| {
        let mut t = tokens(&[
            ("title", "Movie"),
            ("year", "2024"),
            ("quality", "1080p"),
            ("ext", "mkv"),
        ]);
        t.insert(
            QUALITY_PROFILE_RENAME_TOKEN.to_string(),
            quality_profile_rename_token(profile_slot, name),
        );
        render_rename_template(template, &t)
    };

    // The refused form names the added file as the main file's sibling.
    assert!(rename_template_quality_profile_follows_dot(refused));
    assert_eq!(render(refused, &main, "4K"), "Movie (2024) - 1080p.mkv");
    assert_eq!(render(refused, &added, "4K"), "Movie (2024) - 1080p.4K.mkv");
    assert!(stems_read_as_siblings(
        &render(refused, &main, "4K"),
        &render(refused, &added, "4K")
    ));

    assert!(!rename_template_quality_profile_follows_dot(accepted));
    for name in ["4K", "Ultra.HD"] {
        let main_file = render(accepted, &main, name);
        let added_file = render(accepted, &added, name);
        assert_eq!(main_file, "Movie (2024) - 1080p.mkv");
        assert!(
            !stems_read_as_siblings(&main_file, &added_file),
            "{main_file} / {added_file}"
        );

        // The fixed series-movie name carries ` - <profile name>`.
        let series_movie = |profile_name| {
            crate::import::workflow::series_movie_import_filename_for_profile(
                "Movie Series",
                Some("S00E01"),
                "Movie",
                profile_name,
                "mkv",
            )
        };
        let (main_file, added_file) = (series_movie(None), series_movie(Some(name)));
        assert_ne!(main_file, added_file);
        assert!(
            !stems_read_as_siblings(&main_file, &added_file),
            "{main_file} / {added_file}"
        );
    }
}

#[test]
fn the_quality_profile_directly_after_a_dot_is_detected() {
    for template in [
        "{title} - {quality}.{quality_profile}.{ext}",
        "{title} - {quality}.{?quality_profile:{quality_profile}}.{ext}",
        "{title} - {quality}{?quality_profile:.{quality_profile}}.{ext}",
    ] {
        assert!(
            rename_template_quality_profile_follows_dot(template),
            "{template}"
        );
    }
    for template in [
        "{title} - {quality}{?quality_profile: - {quality_profile}}.{ext}",
        "{title}.{quality} - {quality_profile}.{ext}",
        "{title} - {quality} {quality_profile}.{ext}",
        "{title} - {quality}.{{quality_profile}}.{ext}",
    ] {
        assert!(
            !rename_template_quality_profile_follows_dot(template),
            "{template}"
        );
    }
}

// ── rename plan fingerprint: golden bytes and hashes ──────────────────────

/// An item with every optional field set, so each one reaches the bytes.
fn golden_full_item(write_action: RenameWriteAction) -> RenamePlanItem {
    RenamePlanItem {
        collection_id: Some("collection-1".to_string()),
        media_file_id: Some("file-1".to_string()),
        series_movie_link_ids: vec!["link-1".to_string(), "link-2".to_string()],
        current_path: "/library/Show/Show - S01E01.mkv".to_string(),
        proposed_path: Some("/library/Show/Season 01/Show - S01E01.mkv".to_string()),
        normalized_filename: Some("Show - S01E01.mkv".to_string()),
        collision: true,
        reason_code: crate::StoredRenameReason::parse("collision_with_other_episode"),
        write_action,
        source_size_bytes: Some(1_234_567_890),
        source_mtime_unix_ms: Some(-42),
        companion_of: Some("/library/Show/primary.mkv".to_string()),
        episode_collision: Some(RenameEpisodeCollision {
            episode_ids: vec!["episode-1".to_string()],
            occupant_episode_ids: vec!["episode-2".to_string(), "episode-3".to_string()],
        }),
        moves_after: Some("/library/Show/occupant.mkv".to_string()),
    }
}

/// An item with every optional field absent.
fn golden_bare_item() -> RenamePlanItem {
    RenamePlanItem {
        collection_id: None,
        media_file_id: None,
        series_movie_link_ids: Vec::new(),
        current_path: "/library/Movie.mkv".to_string(),
        proposed_path: None,
        normalized_filename: None,
        collision: false,
        reason_code: crate::StoredRenameReason::parse("noop"),
        write_action: RenameWriteAction::Noop,
        source_size_bytes: None,
        source_mtime_unix_ms: None,
        companion_of: None,
        episode_collision: None,
        moves_after: None,
    }
}

/// The plan fingerprint confirms a preview before files move; any change to
/// its encoding makes every plan a client holds look stale.
#[test]
fn rename_plan_item_fingerprint_is_pinned() {
    let items = vec![
        golden_full_item(RenameWriteAction::Move),
        golden_bare_item(),
    ];
    let bytes = serde_json::to_vec(&(
        "{title} - {episode}.{ext}",
        RenameCollisionPolicy::ReplaceIfBetter.as_str(),
        RenameMissingMetadataPolicy::Skip.as_str(),
        &items,
    ))
    .unwrap();
    assert_eq!(
        String::from_utf8(bytes).unwrap(),
        r#"["{title} - {episode}.{ext}","replace_if_better","skip",[{"collection_id":"collection-1","media_file_id":"file-1","series_movie_link_ids":["link-1","link-2"],"current_path":"/library/Show/Show - S01E01.mkv","proposed_path":"/library/Show/Season 01/Show - S01E01.mkv","normalized_filename":"Show - S01E01.mkv","collision":true,"reason_code":"collision_with_other_episode","write_action":"move","source_size_bytes":1234567890,"source_mtime_unix_ms":-42,"companion_of":"/library/Show/primary.mkv","episode_collision":{"episode_ids":["episode-1"],"occupant_episode_ids":["episode-2","episode-3"]},"moves_after":"/library/Show/occupant.mkv"},{"collection_id":null,"media_file_id":null,"series_movie_link_ids":[],"current_path":"/library/Movie.mkv","proposed_path":null,"normalized_filename":null,"collision":false,"reason_code":"noop","write_action":"noop","source_size_bytes":null,"source_mtime_unix_ms":null}]]"#
    );
    assert_eq!(
        build_rename_plan_fingerprint(
            &items,
            "{title} - {episode}.{ext}",
            &RenameCollisionPolicy::ReplaceIfBetter,
            &RenameMissingMetadataPolicy::Skip,
        )
        .unwrap(),
        "2d02903ad0e7627209d57a0eb1d7e01655f44ff581c7816e31419be773504f49"
    );
    assert_eq!(
        build_rename_plan_fingerprint(
            &[golden_bare_item()],
            "",
            &RenameCollisionPolicy::Skip,
            &RenameMissingMetadataPolicy::FallbackTitle,
        )
        .unwrap(),
        "7e4146f3a949c51f88176746fb250cbe783a46e198c0b38b05c7b246552c2f9c"
    );
    assert_eq!(
        build_rename_plan_fingerprint(
            &[],
            "",
            &RenameCollisionPolicy::Error,
            &RenameMissingMetadataPolicy::FallbackTitle,
        )
        .unwrap(),
        "5b390c1c6f84b0471a36206eb2e0cb270ccfb46fb77f7e6b06cd8feedc9f257e"
    );
}

/// Each write action and policy is pinned to the token it puts in the bytes.
#[test]
fn rename_plan_enum_tokens_are_pinned() {
    let actions = [
        (RenameWriteAction::Noop, "\"noop\""),
        (RenameWriteAction::Move, "\"move\""),
        (RenameWriteAction::Replace, "\"replace\""),
        (RenameWriteAction::Skip, "\"skip\""),
        (RenameWriteAction::Error, "\"error\""),
    ];
    for (action, token) in actions {
        assert_eq!(serde_json::to_string(&action).unwrap(), token);
    }
    let fingerprints = [
        RenameWriteAction::Noop,
        RenameWriteAction::Move,
        RenameWriteAction::Replace,
        RenameWriteAction::Skip,
        RenameWriteAction::Error,
    ]
    .map(|action| {
        build_rename_plan_fingerprint(
            &[golden_full_item(action)],
            "t",
            &RenameCollisionPolicy::Skip,
            &RenameMissingMetadataPolicy::FallbackTitle,
        )
        .unwrap()
    });
    assert_eq!(
        fingerprints,
        [
            "03e67214f39ac988e21646e58bb5ddb8902b5f35a2b9f5e1d0871c1bfbe5ce8e",
            "eb6ecb857a7d7be11cb01b83bfca38d0a8e4591e71adbe600194495b63f7757e",
            "9769d03fc8d0f79d69bb0afb5e7a63aa32680b75aeccc755e67600ee22ec6944",
            "2659c6f05add7e8ea3218cf858d3ece04babd0a0efbeefc084f1190ffbb746ad",
            "d9cd47c85b9dcfd1ce19f0cda8c4fcba94ef4d2e71285f385b84161f8452ab21",
        ]
    );
    assert_eq!(RenameCollisionPolicy::Skip.as_str(), "skip");
    assert_eq!(RenameCollisionPolicy::Error.as_str(), "error");
    assert_eq!(
        RenameCollisionPolicy::ReplaceIfBetter.as_str(),
        "replace_if_better"
    );
    assert_eq!(RenameMissingMetadataPolicy::Skip.as_str(), "skip");
    assert_eq!(
        RenameMissingMetadataPolicy::FallbackTitle.as_str(),
        "fallback_title"
    );
}

/// The second step folds naming context and title folders into the item
/// fingerprint; pinned with the optional relative path both ways.
#[test]
fn rename_plan_context_fingerprint_is_pinned() {
    let naming_context = vec![
        RenameNamingContext {
            title_id: "title-1".to_string(),
            language: "eng".to_string(),
            current_relative_path: Some("Show (2001)".to_string()),
            proposed_relative_path: "Show (2001) [tvdb-1]".to_string(),
            organizing_folder_changed: true,
        },
        RenameNamingContext {
            title_id: "title-2".to_string(),
            language: "jpn".to_string(),
            current_relative_path: None,
            proposed_relative_path: "Other".to_string(),
            organizing_folder_changed: false,
        },
    ];
    let title_folders = vec![RenamePlanTitleFolder {
        title_id: "title-1".to_string(),
        folder_path: "/library/Show (2001) [tvdb-1]".to_string(),
    }];
    let item_fingerprint = "0123456789abcdef";
    assert_eq!(
        serde_json::to_string(&(item_fingerprint, &naming_context, &title_folders)).unwrap(),
        r#"["0123456789abcdef",[{"title_id":"title-1","language":"eng","current_relative_path":"Show (2001)","proposed_relative_path":"Show (2001) [tvdb-1]","organizing_folder_changed":true},{"title_id":"title-2","language":"jpn","current_relative_path":null,"proposed_relative_path":"Other","organizing_folder_changed":false}],[{"title_id":"title-1","folder_path":"/library/Show (2001) [tvdb-1]"}]]"#
    );
    assert_eq!(
        rename_plan_context_fingerprint(item_fingerprint, &naming_context, &title_folders).unwrap(),
        "1570be4f73571cb04a2fad0a7a20ed8ed945c4488da79863a00d2202c250a699"
    );
    assert_eq!(
        rename_plan_context_fingerprint(item_fingerprint, &[], &[]).unwrap(),
        "689d26516e752232041255afea312aad01401a8f018bb607a607a606bc238cda"
    );
}

#[test]
fn a_rename_leaves_out_an_additional_file_only_for_a_movie() {
    let plans = |role| {
        [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime]
            .map(|facet| rename_plans_file(&facet, role))
    };
    assert_eq!(plans(crate::MediaFileRole::Primary), [true, true, true]);
    assert_eq!(plans(crate::MediaFileRole::Additional), [false, true, true]);
}

#[test]
fn each_facet_takes_its_own_naming_tokens_and_only_a_movie_drops_the_year() {
    let supports = |token| {
        [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime]
            .map(|facet| is_supported_rename_template_token_for_facet(token, &facet))
    };
    assert_eq!(supports("title"), [true, true, true]);
    assert_eq!(supports("edition"), [true, false, false]);
    for token in [
        "season",
        "season_order",
        "episode",
        "episode_title",
        "absolute_episode",
        "season_name",
    ] {
        assert_eq!(supports(token), [false, true, true], "{token}");
    }
    assert_eq!(supports("unknown"), [false, false, false]);

    let parsed = crate::parse_release_metadata("Lantern.Harbor.1080p.WEB-DL-GROUP.mkv");
    let titles = [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime].map(|facet| {
        let title = Title {
            facet,
            ..test_movie_title("Lantern Harbor (2018)")
        };
        title_rename_tokens(&title, None, &parsed, "mkv").0["title"].clone()
    });
    assert_eq!(
        titles,
        [
            "Lantern Harbor",
            "Lantern Harbor (2018)",
            "Lantern Harbor (2018)"
        ]
    );
}

#[test]
fn rename_reason_codes_keep_their_text_and_read_back() {
    assert_eq!(
        crate::RenameReason::CODES,
        [
            "collision_with_other_episode",
            "collision_within_plan",
            "collision_existing_tracked",
            "title_outside_library_roots",
            "cross_root_rename_refused",
            "folder_record_failed",
            "rename_companion_move",
            "quality_profile_names_unavailable",
            "RENAME_EPISODE_TYPE_UNKNOWN",
            "RENAME_EPISODE_OUTSIDE_ORDER",
            "LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED",
            "invalid_title_folder_template",
            "no_source_path",
            "missing_metadata",
            "same_path",
            "rename_move",
            "not_planned",
            "rename_plan_failed",
            "rename_refused",
            "missing_result",
            "db_update_failed",
            "companion_primary_not_applied",
            "companion_rolled_back_with_primary",
            "companion_rollback_failed",
            "replace_not_supported",
            "missing_target",
            "target_exists",
            "target_parent_unwritable",
            "source_missing",
            "source_not_file",
            "rename_io_failed",
            "DISK_LINK_NOT_FOLLOWED",
        ]
    );
    let distinct = crate::RenameReason::CODES
        .iter()
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(distinct.len(), crate::RenameReason::ALL.len());
    assert_eq!(
        crate::RenameReason::AdditionalFolderMoveBlocked.code(),
        crate::LibraryReason::RenameAdditionalFolderMoveBlocked.code()
    );
    assert_eq!(
        crate::RenameReason::LinkNotFollowed.code(),
        crate::disk::reason::DISK_LINK_NOT_FOLLOWED
    );
    for code in crate::RenameReason::CODES
        .iter()
        .copied()
        .chain(["", "noop"])
    {
        assert_eq!(crate::StoredRenameReason::parse(code).code(), code);
    }
    assert_eq!(crate::StoredRenameReason::parse("noop").known(), None);
}
