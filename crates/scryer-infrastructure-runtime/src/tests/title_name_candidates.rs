//! The title-matching port, proven on both dialects against the derivation
//! test fakes answer with.
//!
//! Release and import matching no longer walks the catalog: it asks the title
//! repository a handful of indexed questions. Each of those questions has two
//! implementations — SQL over the persisted projection in `TitleStore`, and an
//! in-memory free function the trait's default methods (and therefore every
//! test fake) use. If the two ever disagree, matching answers one way under
//! test and another in production, which is precisely the class of silent
//! lookup miss this index was built to remove. So every assertion below runs
//! the SQL lane and the in-memory lane over the same titles and compares them.

use super::*;
use scryer_application::{
    TitleNameBucketQuery, lookup_keys_claimed_by_others, name_candidates_in_bucket,
    title_lookup_forms, titles_matching_external_id, titles_matching_lookup_key_shapes,
    titles_matching_lookup_keys,
};
use scryer_domain::title_spelling;

fn matching_title(
    id: &str,
    name: &str,
    facet: MediaFacet,
    language: Option<&str>,
    year: Option<i32>,
    aliases: &[&str],
) -> Title {
    let mut title = make_test_title(id, None);
    title.name = name.to_string();
    title.facet = facet.clone();
    title.library_id = scryer_domain::default_library_id_for_facet(&facet);
    title.metadata_language = language.map(str::to_string);
    title.year = year;
    title.aliases = aliases.iter().map(|alias| alias.to_string()).collect();
    title
}

fn ids(titles: &[Title]) -> Vec<String> {
    let mut ids = titles
        .iter()
        .map(|title| title.id.clone())
        .collect::<Vec<_>>();
    ids.sort();
    ids
}

fn candidate_pairs(candidates: &[scryer_application::TitleNameCandidate]) -> Vec<(String, String)> {
    let mut pairs = candidates
        .iter()
        .map(|candidate| (candidate.title_id.clone(), candidate.match_term.clone()))
        .collect::<Vec<_>>();
    pairs.sort();
    pairs.dedup();
    pairs
}

/// The SQL bucket narrows by key and by the fuzzy index; the in-memory bucket a fake
/// answers with returns the whole (facet, script, numbers) bucket and lets the
/// spelling comparison filter it. The fake may therefore hold more names, but
/// never fewer: a name the store can reach must be one a fake can reach too,
/// or matching would accept under test what it refuses in production.
fn assert_within(
    fetched: &[scryer_application::TitleNameCandidate],
    derived: &[scryer_application::TitleNameCandidate],
) {
    let derived = candidate_pairs(derived);
    for pair in candidate_pairs(fetched) {
        assert!(
            derived.contains(&pair),
            "the store returned {pair:?}, which the in-memory bucket does not hold: {derived:?}"
        );
    }
}

fn sorted(mut values: Vec<String>) -> Vec<String> {
    values.sort();
    values.dedup();
    values
}

/// The bucket query the spelling lane builds for one observed spelling.
fn bucket_query<'a>(
    facet: Option<&'a str>,
    anchor: &'a str,
    numbers_key: &'a str,
    collation_keys: &'a [(&'static str, Vec<u8>)],
    romanization_keys: &'a [String],
    typo_distance: Option<u8>,
    limit: i64,
) -> TitleNameBucketQuery<'a> {
    TitleNameBucketQuery {
        facet,
        script: title_spelling::title_script(anchor).as_str(),
        numbers_key,
        typo_distance,
        match_term: anchor,
        romanization_keys,
        romanization_scripts: &[],
        collation_keys,
        limit,
    }
}

fn collation_keys_for(anchor: &str) -> Vec<(&'static str, Vec<u8>)> {
    title_spelling::COLLATION_PROFILES
        .iter()
        .filter_map(|profile| {
            title_spelling::title_spelling_key(anchor, profile).map(|key| (*profile, key))
        })
        .collect()
}

/// One body, run against SQLite and PostgreSQL.
async fn assert_title_matching_port(catalog: &TitleStore) -> AppResult<()> {
    // A German title and an unmonitored ASCII-spelled rival. The rival is the
    // collider every ambiguity guard has to see, monitored or not.
    let hoehle = matching_title(
        "de-hoehle",
        "Die Höhle der Löwen",
        MediaFacet::Series,
        Some("de"),
        Some(2024),
        &[],
    );
    let mut rival = matching_title(
        "de-hoehle-rival",
        "Die Hoehle der Loewen",
        MediaFacet::Series,
        Some("de"),
        Some(2020),
        &[],
    );
    rival.monitored = false;

    // The year-suffixed alias shape: `Tide Chart` must reach both, and the
    // suffixed alias must read as a shared key rather than a unique one.
    let tide_series = matching_title(
        "tide-series",
        "Tide Chart",
        MediaFacet::Series,
        Some("en"),
        Some(2023),
        &["Tide Chart (2023)"],
    );
    let mut tide_anime = matching_title(
        "tide-anime",
        "Tide Chart",
        MediaFacet::Anime,
        Some("en"),
        Some(1999),
        &[],
    );
    tide_anime.monitored = false;

    // A romanized anime alias: romanization is an equality lane, not an edit
    // distance, so it has to be fetched by key.
    let mut romaji = matching_title(
        "anime-romaji",
        "鋼の錬金術師",
        MediaFacet::Anime,
        Some("ja"),
        Some(2009),
        &[],
    );
    // Unmonitored, so the anime scope below has no monitored title at all.
    romaji.monitored = false;
    romaji.tagged_aliases = vec![TaggedAlias {
        name: "Hagane no Renkinjutsushi".to_string(),
        language: "x-jat".to_string(),
        country: None,
    }];

    // Romanized aliases whose topic particle is written one way in the catalog
    // and may be written the other way in a release: joined, then spaced.
    let mut particle = matching_title(
        "anime-particle",
        "星空の彼方",
        MediaFacet::Anime,
        Some("ja"),
        Some(2021),
        &[],
    );
    particle.monitored = false;
    particle.tagged_aliases = vec![
        TaggedAlias {
            name: "Hoshizora no Kanata dewa Nemurenai".to_string(),
            language: "x-jat".to_string(),
            country: None,
        },
        TaggedAlias {
            name: "Kumori no Oka to wa Iwanai".to_string(),
            language: "x-jat".to_string(),
            country: None,
        },
    ];

    let mut movie = matching_title(
        "movie-ids",
        "Signal Runner",
        MediaFacet::Movie,
        Some("en"),
        Some(2017),
        &[],
    );
    movie.imdb_id = Some("tt1856101".to_string());
    movie.external_ids = vec![
        ExternalId {
            source: "imdb".to_string(),
            kind: None,
            value: "tt1856101".to_string(),
        },
        ExternalId {
            source: "tvdb".to_string(),
            kind: None,
            value: "445123".to_string(),
        },
    ];

    // Cyrillic-only names: two Russian ones sharing a transliteration, and
    // one the catalog does not mark as Russian, which therefore has no key.
    let mut russian = matching_title(
        "ru-ekhor",
        "Эхор в Ночи",
        MediaFacet::Series,
        Some("ru"),
        Some(2026),
        &[],
    );
    russian.monitored = false;
    let mut russian_rival = matching_title(
        "ru-ekhor-rival",
        "Ехор в Ночи",
        MediaFacet::Series,
        Some("rus"),
        Some(2019),
        &[],
    );
    russian_rival.monitored = false;
    let mut untagged_cyrillic = matching_title(
        "uk-ekhor",
        "Ехор в Ночи",
        MediaFacet::Series,
        Some("uk"),
        Some(2021),
        &[],
    );
    untagged_cyrillic.monitored = false;

    let titles = vec![
        hoehle.clone(),
        rival.clone(),
        tide_series.clone(),
        tide_anime.clone(),
        romaji.clone(),
        particle.clone(),
        movie.clone(),
        russian.clone(),
        russian_rival.clone(),
        untagged_cyrillic.clone(),
    ];
    for title in &titles {
        TitleRepository::create(catalog, title.clone()).await?;
    }

    // --- exact lookup keys ------------------------------------------------
    let keys = vec![title_spelling::title_lookup_form("Die Höhle der Löwen")];
    let found = TitleRepository::find_titles_by_lookup_keys(catalog, &keys).await?;
    assert_eq!(ids(&found), vec!["de-hoehle".to_string()]);
    assert_eq!(
        ids(&found),
        ids(&titles_matching_lookup_keys(titles.clone(), &keys)),
        "the SQL lane and the in-memory lane must name the same titles"
    );

    // --- year-stripped key shapes ----------------------------------------
    let shapes = vec!["tide chart".to_string()];
    let found = TitleRepository::find_titles_by_lookup_key_shapes(catalog, &shapes).await?;
    assert_eq!(
        ids(&found),
        vec!["tide-anime".to_string(), "tide-series".to_string()],
        "a bare release name must reach the year-suffixed alias too"
    );
    assert_eq!(
        ids(&found),
        ids(&titles_matching_lookup_key_shapes(titles.clone(), &shapes)),
    );

    // --- collision guard --------------------------------------------------
    let tide_keys = title_lookup_forms(&tide_series);
    let shared =
        TitleRepository::lookup_keys_claimed_by_other_titles(catalog, &tide_series.id, &tide_keys)
            .await?;
    assert!(
        shared.contains(&"tide chart".to_string()),
        "the unmonitored twin is still a collider: {shared:?}"
    );
    assert!(
        shared.contains(&"tide chart 2023".to_string()),
        "a year-suffixed alias is a shared shape, not a unique one: {shared:?}"
    );
    assert_eq!(
        sorted(shared),
        sorted(lookup_keys_claimed_by_others(
            &titles,
            &tide_series.id,
            &tide_keys
        )),
    );
    // A title that shares nothing claims nothing.
    let movie_keys = title_lookup_forms(&movie);
    assert!(
        TitleRepository::lookup_keys_claimed_by_other_titles(catalog, &movie.id, &movie_keys)
            .await?
            .is_empty()
    );

    // --- external ids -----------------------------------------------------
    for (source, value) in [("imdb", "tt1856101"), ("tvdb", "445123")] {
        let found = TitleRepository::find_titles_by_external_id(catalog, source, value).await?;
        assert_eq!(ids(&found), vec!["movie-ids".to_string()], "{source}");
        assert_eq!(
            ids(&found),
            ids(&titles_matching_external_id(titles.clone(), source, value)),
            "{source}"
        );
    }

    // --- monitored scopes -------------------------------------------------
    let scopes = TitleRepository::monitored_library_scopes(catalog)
        .await?
        .into_iter()
        .map(|(library_id, facet)| (library_id, facet.as_str().to_string()))
        .collect::<Vec<_>>();
    assert!(
        scopes.contains(&(
            scryer_domain::default_library_id_for_facet(&MediaFacet::Series),
            "series".to_string()
        )),
        "{scopes:?}"
    );
    assert!(
        !scopes.contains(&(
            scryer_domain::default_library_id_for_facet(&MediaFacet::Anime),
            "anime".to_string()
        )),
        "every anime title here is unmonitored, so the scope is not polled: {scopes:?}"
    );
    let mut in_memory_scopes = titles
        .iter()
        .filter(|title| title.monitored)
        .map(|title| (title.library_id.clone(), title.facet.as_str().to_string()))
        .collect::<Vec<_>>();
    in_memory_scopes.sort();
    in_memory_scopes.dedup();
    assert_eq!(scopes, in_memory_scopes);

    // --- the spelling buckets --------------------------------------------
    // Equality on the compared form.
    let anchor = title_spelling::title_lookup_form("Die Höhle der Löwen");
    let numbers = title_spelling::title_numbers_key("Die Höhle der Löwen");
    let collation = collation_keys_for(&anchor);
    let query = bucket_query(Some("series"), &anchor, &numbers, &collation, &[], None, 64);
    let candidates = TitleRepository::find_title_name_candidates(catalog, query).await?;
    assert!(
        candidate_pairs(&candidates)
            .iter()
            .any(|(id, term)| id == "de-hoehle" && term == &anchor),
        "{candidates:?}"
    );
    let query = bucket_query(Some("series"), &anchor, &numbers, &collation, &[], None, 64);
    assert_within(&candidates, &name_candidates_in_bucket(&titles, &query));

    // A lookup that also carries the keys of the name as written reaches the
    // ASCII-spelled rival: the German phonebook key equates `ö` with `oe`,
    // which the lookup form, having dropped the umlaut, cannot show.
    let written = title_spelling::title_spelling_text("Die Höhle der Löwen", &anchor);
    let mut written_collation = collation.clone();
    written_collation.extend(collation_keys_for(&written));
    let query = bucket_query(
        Some("series"),
        &anchor,
        &numbers,
        &written_collation,
        &[],
        None,
        64,
    );
    let candidates = TitleRepository::find_title_name_candidates(catalog, query).await?;
    assert!(
        candidate_pairs(&candidates)
            .iter()
            .any(|(id, _)| id == "de-hoehle-rival"),
        "the locale-equal rival must come back on the collation lane: {candidates:?}"
    );

    // The ASCII spelling of the same name is not literally equal to the
    // umlaut-spelled title and no fuzzy lane was asked for here, but the German
    // phonebook collation key equates `oe` with `ö` — which is exactly how a
    // competitor is found. The stored key is built from the name as written;
    // the lookup form drops the umlaut and could not be told from `o`.
    let anchor = title_spelling::title_lookup_form("Die Hoehle der Loewen");
    let numbers = title_spelling::title_numbers_key("Die Hoehle der Loewen");
    let collation = collation_keys_for(&anchor);
    let query = bucket_query(Some("series"), &anchor, &numbers, &collation, &[], None, 64);
    let candidates = TitleRepository::find_title_name_candidates(catalog, query).await?;
    assert!(
        candidate_pairs(&candidates)
            .iter()
            .any(|(id, term)| id == "de-hoehle-rival" && term == &anchor),
        "{candidates:?}"
    );
    assert!(
        candidate_pairs(&candidates)
            .iter()
            .any(|(id, _)| id == "de-hoehle"),
        "the locale-equal title must come back on the collation lane: {candidates:?}"
    );
    let query = bucket_query(Some("series"), &anchor, &numbers, &collation, &[], None, 64);
    assert_within(&candidates, &name_candidates_in_bucket(&titles, &query));

    // The romanization lane: a romaji spelling reaches the tagged alias
    // without any edit-distance band.
    let observed = title_spelling::title_lookup_form("Hagane no Renkinjutsushi");
    let romanization = scryer_domain::title_normalization::release_romanization_keys(&observed);
    let numbers = title_spelling::title_numbers_key("Hagane no Renkinjutsushi");
    let collation = collation_keys_for(&observed);
    let query = bucket_query(
        Some("anime"),
        &observed,
        &numbers,
        &collation,
        &romanization,
        None,
        64,
    );
    let candidates = TitleRepository::find_title_name_candidates(catalog, query).await?;
    assert!(
        candidate_pairs(&candidates)
            .iter()
            .any(|(id, _)| id == "anime-romaji"),
        "{candidates:?}"
    );
    assert_eq!(
        romanization.len(),
        2,
        "a Latin name has one key per registered rule set that reads it"
    );
    // With a key per registered rule set, any one of them reaching the alias
    // is enough.
    let keys = ["kagenokanata".to_string(), romanization[0].clone()];
    let query = bucket_query(
        Some("anime"),
        &observed,
        &numbers,
        &collation,
        &keys,
        None,
        64,
    );
    let candidates = TitleRepository::find_title_name_candidates(catalog, query).await?;
    assert!(
        candidate_pairs(&candidates)
            .iter()
            .any(|(id, _)| id == "anime-romaji"),
        "{candidates:?}"
    );
    let query = bucket_query(
        Some("anime"),
        &observed,
        &numbers,
        &collation,
        &romanization,
        None,
        64,
    );
    assert_within(&candidates, &name_candidates_in_bucket(&titles, &query));

    // The romanization lane folds word spacing on the persisted key as well:
    // a spaced particle reaches a joined alias, and a joined particle reaches
    // a spaced one.
    for spelling in [
        "Hoshizora no Kanata de wa Nemurenai",
        "Kumori no Oka towa Iwanai",
    ] {
        let observed = title_spelling::title_lookup_form(spelling);
        let romanization = scryer_domain::title_normalization::release_romanization_keys(&observed);
        let numbers = title_spelling::title_numbers_key(spelling);
        let collation = collation_keys_for(&observed);
        let query = bucket_query(
            Some("anime"),
            &observed,
            &numbers,
            &collation,
            &romanization,
            None,
            64,
        );
        let candidates = TitleRepository::find_title_name_candidates(catalog, query).await?;
        assert!(
            candidate_pairs(&candidates)
                .iter()
                .any(|(id, _)| id == "anime-particle"),
            "{spelling}: {candidates:?}"
        );
        let query = bucket_query(
            Some("anime"),
            &observed,
            &numbers,
            &collation,
            &romanization,
            None,
            64,
        );
        assert_within(&candidates, &name_candidates_in_bucket(&titles, &query));
    }

    // The romanization lane across scripts: a Latin spelling reaches the
    // Cyrillic names a rule set transliterates to it, by key, and both of two
    // names sharing that key. A Cyrillic name the catalog does not mark as
    // Russian carries no key and stays out of reach.
    let observed = title_spelling::title_lookup_form("Ekhor v Nochi");
    let romanization = scryer_domain::title_normalization::release_romanization_keys(&observed);
    let scripts = scryer_domain::title_normalization::release_romanization_scripts(&observed)
        .into_iter()
        .map(title_spelling::TitleScript::as_str)
        .collect::<Vec<_>>();
    assert_eq!(scripts, vec!["latin", "cyrillic"]);
    let numbers = title_spelling::title_numbers_key("Ekhor v Nochi");
    let collation = collation_keys_for(&observed);
    let cross_script = |romanization_scripts| TitleNameBucketQuery {
        romanization_scripts,
        ..bucket_query(
            Some("series"),
            &observed,
            &numbers,
            &collation,
            &romanization,
            None,
            64,
        )
    };
    let candidates =
        TitleRepository::find_title_name_candidates(catalog, cross_script(&scripts)).await?;
    assert_eq!(
        candidate_pairs(&candidates)
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
        vec!["ru-ekhor".to_string(), "ru-ekhor-rival".to_string()],
        "{candidates:?}"
    );
    // The in-memory bucket holds the whole Latin bucket besides; in the
    // other script it reaches exactly what the store's key lane reaches.
    let derived = name_candidates_in_bucket(&titles, &cross_script(&scripts));
    assert_within(&candidates, &derived);
    let derived_cyrillic = derived
        .into_iter()
        .filter(|candidate| {
            title_spelling::title_script(&candidate.match_term)
                == title_spelling::TitleScript::Cyrillic
        })
        .collect::<Vec<_>>();
    assert_eq!(
        candidate_pairs(&candidates),
        candidate_pairs(&derived_cyrillic),
        "the SQL lane and the in-memory lane must reach the same Cyrillic names"
    );
    // Without the catalog scripts the lane stays in the observed script.
    let candidates =
        TitleRepository::find_title_name_candidates(catalog, cross_script(&[])).await?;
    assert!(candidates.is_empty(), "{candidates:?}");
    assert!(
        name_candidates_in_bucket(&titles, &cross_script(&[]))
            .iter()
            .all(
                |candidate| title_spelling::title_script(&candidate.match_term)
                    == title_spelling::TitleScript::Latin
            )
    );

    // The typo lane: a misspelling equals nothing, so only the fuzzy index
    // can reach the name.
    let observed = title_spelling::title_lookup_form("Die Höhle der Lowen");
    let numbers = title_spelling::title_numbers_key("Die Höhle der Lowen");
    let collation = collation_keys_for(&observed);
    let query = bucket_query(
        Some("series"),
        &observed,
        &numbers,
        &collation,
        &[],
        Some(4),
        64,
    );
    let candidates = TitleRepository::find_title_name_candidates(catalog, query).await?;
    assert!(
        candidate_pairs(&candidates)
            .iter()
            .any(|(id, _)| id == "de-hoehle"),
        "a typo must still reach the name through the fuzzy index: {candidates:?}"
    );
    let query = bucket_query(
        Some("series"),
        &observed,
        &numbers,
        &collation,
        &[],
        Some(4),
        64,
    );
    assert_within(&candidates, &name_candidates_in_bucket(&titles, &query));

    // Every spelling a group ships for the umlaut name reaches it through the
    // persisted lanes, asked exactly as the resolver asks: the distance is the
    // one a 16-letter anchor can consume (one edit, plus one for the
    // competitor check), not a blanket ceiling. Marks kept is equality, marks
    // dropped and marks written out are collation equivalences, and the
    // half-typed spelling is the fuzzy index's.
    for spelling in [
        "Die Höhle der Löwen",
        "Die Hohle der Lowen",
        "Die Hoehle der Loewen",
        "Die Höhle der Lowen",
    ] {
        let observed = title_spelling::title_lookup_form(spelling);
        let numbers = title_spelling::title_numbers_key(spelling);
        let collation = collation_keys_for(&observed);
        let candidates = TitleRepository::find_title_name_candidates(
            catalog,
            bucket_query(
                Some("series"),
                &observed,
                &numbers,
                &collation,
                &[],
                Some(2),
                2000,
            ),
        )
        .await?;
        assert!(
            candidates
                .iter()
                .any(|candidate| candidate.title_id == "de-hoehle"),
            "{spelling} must reach the umlaut title: {candidates:?}"
        );
    }

    // The cap bounds the fuzzy lane only. Asking for one row still returns
    // the equality matches, which are what identity is actually proven
    // against.
    let anchor = title_spelling::title_lookup_form("Die Höhle der Löwen");
    let numbers = title_spelling::title_numbers_key("Die Höhle der Löwen");
    let collation = collation_keys_for(&anchor);
    let capped = TitleRepository::find_title_name_candidates(
        catalog,
        bucket_query(Some("series"), &anchor, &numbers, &collation, &[], None, 1),
    )
    .await?;
    assert!(
        capped
            .iter()
            .any(|candidate| candidate.title_id == "de-hoehle"),
        "the equality lanes are never capped: {capped:?}"
    );

    // What the cap does to the fuzzy lane, on the other hand, is not a short
    // list. A bounded-distance lane that fills its cap was cut off somewhere
    // arbitrary, and a caller reading that as "no competing name" would
    // attribute a release to the wrong title, so it is an error instead.
    let saturated = TitleRepository::find_title_name_candidates(
        catalog,
        bucket_query(
            Some("series"),
            &anchor,
            &numbers,
            &collation,
            &[],
            Some(4),
            1,
        ),
    )
    .await;
    let Err(error) = saturated else {
        panic!("a fuzzy lane that fills its cap must not answer short: {saturated:?}");
    };
    assert!(
        error.to_string().contains("incomplete"),
        "the cap error must say the answer is incomplete: {error}"
    );

    // A facet hint narrows the bucket, as the in-memory index's facet key did.
    let anchor = title_spelling::title_lookup_form("Tide Chart");
    let numbers = title_spelling::title_numbers_key("Tide Chart");
    let collation = collation_keys_for(&anchor);
    let series_only = TitleRepository::find_title_name_candidates(
        catalog,
        bucket_query(Some("series"), &anchor, &numbers, &collation, &[], None, 64),
    )
    .await?;
    assert!(
        series_only
            .iter()
            .all(|candidate| candidate.facet == Ok(scryer_domain::MediaFacet::Series)),
        "{series_only:?}"
    );
    let every_facet = TitleRepository::find_title_name_candidates(
        catalog,
        bucket_query(None, &anchor, &numbers, &collation, &[], None, 64),
    )
    .await?;
    assert!(
        every_facet
            .iter()
            .any(|candidate| candidate.title_id == "tide-anime"),
        "no facet hint means every facet: {every_facet:?}"
    );

    assert_batched_reads_answer_as_single_reads(catalog, &titles).await?;

    Ok(())
}

/// The RSS cycle reads the index once per lane for a whole batch of feed
/// items. Each batched read must give every request exactly the answer its own
/// single read gives — same titles, same names in the same order, same
/// collision keys — however the requests are packed into statements,
/// including repeated, empty and unanswerable requests.
async fn assert_batched_reads_answer_as_single_reads(
    catalog: &TitleStore,
    titles: &[Title],
) -> AppResult<()> {
    // --- key shapes ------------------------------------------------------
    let key_sets = vec![
        vec!["tide chart".to_string()],
        vec![
            title_spelling::title_lookup_form("Die Höhle der Löwen"),
            "signal runner".to_string(),
        ],
        Vec::new(),
        vec!["no title answers to this".to_string()],
        vec!["tide chart 2023".to_string(), "tide chart".to_string()],
        vec!["tide chart".to_string()],
    ];
    let batched =
        TitleRepository::find_titles_by_lookup_key_shapes_batch(catalog, &key_sets).await?;
    assert_eq!(batched.len(), key_sets.len());
    for (keys, found) in key_sets.iter().zip(&batched) {
        let single = TitleRepository::find_titles_by_lookup_key_shapes(catalog, keys).await?;
        assert_eq!(ids(found), ids(&single), "{keys:?}");
    }

    // --- external ids ----------------------------------------------------
    let lookups = [
        ("imdb", "tt1856101"),
        ("imdb", "1856101"),
        ("tvdb", "445123"),
        ("TVDB", " 445123 "),
        ("tmdb", "445123"),
        ("tvdb", "999999"),
        ("tvdb", "445123"),
    ]
    .map(|(source, value)| (source.to_string(), value.to_string()));
    let batched = TitleRepository::find_titles_by_external_ids_batch(catalog, &lookups).await?;
    assert_eq!(batched.len(), lookups.len());
    for ((source, value), found) in lookups.iter().zip(&batched) {
        let single = TitleRepository::find_titles_by_external_id(catalog, source, value).await?;
        assert_eq!(ids(found), ids(&single), "{source}={value}");
    }

    // --- collision keys --------------------------------------------------
    let mut requests = titles
        .iter()
        .map(|title| (title.id.clone(), title_lookup_forms(title)))
        .collect::<Vec<_>>();
    requests.push(("not-a-title".to_string(), vec!["tide chart".to_string()]));
    requests.push(("tide-series".to_string(), Vec::new()));
    let batched =
        TitleRepository::lookup_keys_claimed_by_other_titles_batch(catalog, &requests).await?;
    assert_eq!(batched.len(), requests.len());
    for ((title_id, keys), claimed) in requests.iter().zip(&batched) {
        let single =
            TitleRepository::lookup_keys_claimed_by_other_titles(catalog, title_id, keys).await?;
        assert_eq!(sorted(claimed.clone()), sorted(single), "{title_id}");
    }

    // --- index names -----------------------------------------------------
    let mut title_ids = titles
        .iter()
        .map(|title| title.id.clone())
        .collect::<Vec<_>>();
    title_ids.push("not-a-title".to_string());
    title_ids.push(titles[0].id.clone());
    let batched = TitleRepository::list_title_index_names_batch(catalog, &title_ids).await?;
    assert_eq!(batched.len(), title_ids.len());
    for (title_id, names) in title_ids.iter().zip(&batched) {
        let single = TitleRepository::list_title_index_names(catalog, title_id).await?;
        assert_eq!(format!("{names:?}"), format!("{single:?}"), "{title_id}");
    }

    // --- spelling buckets ------------------------------------------------
    // Equality, collation, romanization and fuzzy lanes in one batch, with a
    // repeated query, answered in the order each single read answers.
    struct Spelling {
        facet: Option<&'static str>,
        anchor: String,
        numbers: String,
        collation: Vec<(&'static str, Vec<u8>)>,
        romanization: Vec<String>,
        typo_distance: Option<u8>,
    }
    let spelling = |facet, raw: &str, typo_distance| {
        let anchor = title_spelling::title_lookup_form(raw);
        Spelling {
            facet,
            numbers: title_spelling::title_numbers_key(raw),
            collation: collation_keys_for(&anchor),
            romanization: scryer_domain::title_normalization::release_romanization_keys(&anchor),
            anchor,
            typo_distance,
        }
    };
    let spellings = [
        spelling(Some("series"), "Die Höhle der Löwen", None),
        spelling(Some("anime"), "Hagane no Renkinjutsushi", None),
        spelling(Some("anime"), "Hoshizora no Kanata de wa Nemurenai", None),
        spelling(Some("series"), "Die Höhle der Lowen", Some(4)),
        spelling(Some("series"), "Die Hoehle der Loewen", Some(2)),
        spelling(None, "Tide Chart", None),
        spelling(Some("movie"), "No Title Answers To This", Some(2)),
        spelling(Some("series"), "Die Höhle der Löwen", None),
    ];
    let queries = spellings
        .iter()
        .map(|spelling| {
            bucket_query(
                spelling.facet,
                &spelling.anchor,
                &spelling.numbers,
                &spelling.collation,
                &spelling.romanization,
                spelling.typo_distance,
                2000,
            )
        })
        .collect::<Vec<_>>();
    let batched = TitleRepository::find_title_name_candidates_batch(catalog, &queries).await?;
    assert_eq!(batched.len(), queries.len());
    for (query, candidates) in queries.iter().zip(&batched) {
        let single = TitleRepository::find_title_name_candidates(catalog, query.clone()).await?;
        assert_eq!(
            format!("{candidates:?}"),
            format!("{single:?}"),
            "{}",
            query.match_term
        );
    }
    assert!(
        batched[0]
            .iter()
            .any(|candidate| candidate.title_id == "de-hoehle"),
        "{:?}",
        batched[0]
    );
    assert!(
        batched[3]
            .iter()
            .any(|candidate| candidate.title_id == "de-hoehle"),
        "the fuzzy lane answers inside a batch too: {:?}",
        batched[3]
    );

    // A batch larger than one statement's bind and compound-select ceilings
    // is split across statements without moving any row to another request.
    let repeated = queries
        .iter()
        .cycle()
        .take(queries.len() * 60)
        .cloned()
        .collect::<Vec<_>>();
    let answers = TitleRepository::find_title_name_candidates_batch(catalog, &repeated).await?;
    assert_eq!(answers.len(), repeated.len());
    for (index, candidates) in answers.iter().enumerate() {
        assert_eq!(
            format!("{candidates:?}"),
            format!("{:?}", batched[index % queries.len()]),
            "request {index}"
        );
    }

    Ok(())
}

/// An anime bridge's cour names are names of the title that exist only in the
/// index: the bridge write restates the projection, and the title row is left
/// alone. Everything that reads the index has to answer to them — the matcher's
/// proof step through `list_title_index_names`, and the catalog search a user
/// types a cour name into.
async fn assert_index_carries_cour_names(catalog: &TitleStore, shows: &ShowStore) -> AppResult<()> {
    const COUR_NAME: &str = "Saltmarsh Beacon Owari no Koukai";
    let title = matching_title(
        "cour-anime",
        "Saltmarsh Beacon",
        MediaFacet::Anime,
        Some("ja"),
        Some(2014),
        &["Shiosai no Tomoshibi"],
    );
    let libraries = vec![title.library_id.clone()];
    TitleRepository::create(catalog, title).await?;
    ShowRepository::replace_anime_numbering_bridge(
        shows,
        "cour-anime",
        Some(&scryer_domain::AnimeNumberingBridge {
            source: Default::default(),
            generated_on: "2026-01-01".into(),
            corroborating_order: None,
            seasons: vec![scryer_domain::AnimeCommunitySeason {
                index: 2,
                titles: vec![COUR_NAME.into()],
                absolute_start: Some(13),
                ..Default::default()
            }],
        }),
    )
    .await?;

    let row = TitleRepository::get_by_id(catalog, "cour-anime")
        .await?
        .expect("title exists");
    assert!(
        row.aliases.iter().all(|alias| alias != COUR_NAME)
            && row
                .tagged_aliases
                .iter()
                .all(|alias| alias.name != COUR_NAME),
        "the bridge write must not put a cour name on the title row"
    );

    let names = TitleRepository::list_title_index_names(catalog, "cour-anime").await?;
    let raw_terms = names
        .iter()
        .map(|name| name.raw_term.as_str())
        .collect::<Vec<_>>();
    for expected in ["Saltmarsh Beacon", "Shiosai no Tomoshibi", COUR_NAME] {
        assert!(
            raw_terms.contains(&expected),
            "index names lack {expected:?}: {raw_terms:?}"
        );
    }
    assert!(names.iter().all(|name| name.title_id == "cour-anime"));
    assert!(
        TitleRepository::list_title_index_names(catalog, "no-such-title")
            .await?
            .is_empty()
    );

    // A release named after the cour reaches the title through the key lane,
    // by way of the cour name alone.
    let keys = vec![title_spelling::title_lookup_form(COUR_NAME)];
    let found = TitleRepository::find_titles_by_lookup_keys(catalog, &keys).await?;
    assert_eq!(ids(&found), vec!["cour-anime".to_string()]);

    for query in ["owari no koukai", "Saltmarsh Beacon Owari"] {
        let page = TitleRepository::list_for_libraries_catalog(
            catalog,
            None,
            &libraries,
            Some(query.into()),
            TitleCatalogFilter::default(),
            TitleCatalogSort::default(),
            10,
            0,
            TitleListProjection::default(),
            TitleCatalogAggregates {
                total_count: true,
                filter_counts: false,
                file_state_counts: false,
                managed_bytes: false,
            },
        )
        .await?;
        assert!(
            page.items.iter().any(|item| item.id == "cour-anime"),
            "catalog search for a cour name ({query:?}) must find its title"
        );
    }
    Ok(())
}

#[tokio::test]
async fn title_matching_port_on_sqlite() -> AppResult<()> {
    let db = std::env::temp_dir().join(format!(
        "scryer_title_name_candidates_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy()).await?;
    let (catalog, _index_dir) = super::title_store_with_fuzzy_index(&services).await;
    let shows = super::show_store(&services);
    let result = async {
        assert_title_matching_port(&catalog).await?;
        assert_index_carries_cour_names(&catalog, &shows).await
    }
    .await;
    services.pool().close().await;
    let _ = std::fs::remove_file(&db);
    result
}

/// The equality read runs once per anchor per facet for every release a
/// search returns, so it has to stay on its key indexes: when the lanes were
/// ORed into one predicate, the collation lane pushed it onto a scan of the
/// whole (facet, script, numbers) bucket. Splitting the lanes must not widen
/// what they read either. Token rows carry the same spelling keys as names, so
/// every lane must keep the name/alias term-kind filter.
#[tokio::test]
async fn title_name_equality_read_stays_on_key_indexes_and_name_terms() -> AppResult<()> {
    use crate::queries::sql_runtime::SqlRuntime;
    use scryer_infrastructure_library::media::titles::store::title_name_equality_statement;

    let db = std::env::temp_dir().join(format!(
        "scryer_title_name_equality_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy()).await?;
    let (catalog, _index_dir) = super::title_store_with_fuzzy_index(&services).await;
    let result = async {
        let harbor = matching_title(
            "harbor-series",
            "Brightwater Harbor",
            MediaFacet::Series,
            Some("en"),
            None,
            &[],
        );
        TitleRepository::create(&catalog, harbor).await?;

        // One word of the name: it is a token row's spelling, never a name.
        let anchor = title_spelling::title_lookup_form("Brightwater");
        let numbers = title_spelling::title_numbers_key("Brightwater");
        let collation = collation_keys_for(&anchor);
        assert!(!collation.is_empty());
        let query = bucket_query(
            Some("series"),
            &anchor,
            &numbers,
            &collation,
            std::slice::from_ref(&anchor),
            None,
            64,
        );
        let (sql, args) = title_name_equality_statement(&query);

        let without_term_kind =
            sql.replace("t.term_kind IN ('name', 'alias', 'tagged_alias') AND ", "");
        assert_ne!(without_term_kind, sql);
        let token_hits =
            SqlRuntime::fetch_all(services.datastore().read_exec(), &without_term_kind, &args)
                .await?;
        assert!(
            !token_hits.is_empty(),
            "the fixture must hold a token row the key lanes reach without the term-kind filter"
        );
        let candidates = TitleRepository::find_title_name_candidates(
            &catalog,
            bucket_query(
                Some("series"),
                &anchor,
                &numbers,
                &collation,
                std::slice::from_ref(&anchor),
                None,
                64,
            ),
        )
        .await?;
        assert!(
            candidates.is_empty(),
            "a token row is not a name candidate: {candidates:?}"
        );

        let plan = SqlRuntime::fetch_all(
            services.datastore().read_exec(),
            &format!("EXPLAIN QUERY PLAN {sql}"),
            &args,
        )
        .await?
        .iter()
        .map(|row| row.text("detail"))
        .collect::<AppResult<Vec<_>>>()?
        .join("\n");
        for index in [
            "idx_title_search_terms_facet_match_term",
            "idx_title_search_terms_facet_romanization",
            "idx_title_search_collation_keys_profile_key",
        ] {
            assert!(plan.contains(index), "the plan must use {index}:\n{plan}");
        }

        // A second registered romanization rule set gives the observed name a
        // second key; the lane probes both on the same index.
        let keys = [anchor.clone(), format!("{anchor}qq")];
        let query = bucket_query(
            Some("series"),
            &anchor,
            &numbers,
            &collation,
            &keys,
            None,
            64,
        );
        let (sql, args) = title_name_equality_statement(&query);
        assert!(sql.contains("t.romanization_key IN ("), "{sql}");
        assert!(!sql.contains("(t.script || '') IN ("), "{sql}");
        let plan = SqlRuntime::fetch_all(
            services.datastore().read_exec(),
            &format!("EXPLAIN QUERY PLAN {sql}"),
            &args,
        )
        .await?
        .iter()
        .map(|row| row.text("detail"))
        .collect::<AppResult<Vec<_>>>()?
        .join("\n");
        assert!(
            plan.contains("idx_title_search_terms_facet_romanization"),
            "{plan}"
        );

        // A rule set that reads a catalog name in another script widens only
        // the romanization lane's script filter; the lane stays on its key
        // index, and the bucket index stays out of every lane.
        let query = TitleNameBucketQuery {
            romanization_scripts: &["latin", "cyrillic"],
            ..bucket_query(
                Some("series"),
                &anchor,
                &numbers,
                &collation,
                &keys,
                None,
                64,
            )
        };
        let (sql, args) = title_name_equality_statement(&query);
        assert_eq!(sql.matches("(t.script || '') IN (").count(), 1, "{sql}");
        assert_eq!(sql.matches("(t.script || '') = ").count(), 2, "{sql}");
        let plan = SqlRuntime::fetch_all(
            services.datastore().read_exec(),
            &format!("EXPLAIN QUERY PLAN {sql}"),
            &args,
        )
        .await?
        .iter()
        .map(|row| row.text("detail"))
        .collect::<AppResult<Vec<_>>>()?
        .join("\n");
        for index in [
            "idx_title_search_terms_facet_match_term",
            "idx_title_search_terms_facet_romanization",
            "idx_title_search_collation_keys_profile_key",
        ] {
            assert!(plan.contains(index), "the plan must use {index}:\n{plan}");
        }
        assert!(!plan.contains("idx_title_search_terms_bucket"), "{plan}");
        Ok(())
    }
    .await;
    services.pool().close().await;
    let _ = std::fs::remove_file(&db);
    result
}

#[tokio::test]
async fn title_matching_port_on_postgres() -> AppResult<()> {
    let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        eprintln!(
            "skipping PostgreSQL title matching port test; SCRYER_TEST_POSTGRES_URL is not set"
        );
        return Ok(());
    };

    let admin_pool = sqlx::PgPool::connect(&raw_url)
        .await
        .map_err(|error| AppError::Repository(format!("failed to connect to postgres: {error}")))?;
    let schema = format!(
        "scryer_test_{}_{}",
        std::process::id(),
        Id::new().0.replace('-', "_")
    );

    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin_pool)
        .await
        .map_err(|error| AppError::Repository(format!("failed to create schema: {error}")))?;

    let result = async {
        let mut url = url::Url::parse(&raw_url)
            .map_err(|error| AppError::Validation(format!("invalid postgres test URL: {error}")))?;
        url.query_pairs_mut()
            .append_pair("options", &format!("-csearch_path={schema}"));
        let services =
            crate::PostgresServices::new_with_mode(url.to_string(), crate::MigrationMode::Apply)
                .await?;
        let index_dir =
            tempfile::tempdir().map_err(|error| AppError::Repository(error.to_string()))?;
        // Drains on every read, so the fixture's writes are visible at once.
        let fuzzy = scryer_infrastructure_library_search::TitleFuzzyIndex::open_with_drain_interval(
            index_dir.path(),
            std::sync::Arc::new(
                scryer_infrastructure_library::media::titles::fuzzy_source::DatastoreTitleTermSource::new(
                    services.datastore(),
                ),
            ),
            std::time::Duration::ZERO,
        )
        .await?;
        let catalog = TitleStore::new(services.datastore()).with_fuzzy_index(fuzzy.clone());
        let wanted = WantedStore::new(services.datastore()).with_fuzzy_index(fuzzy);
        let result = async {
            assert_title_matching_port(&catalog).await?;
            assert_index_carries_cour_names(&catalog, &ShowStore::new(services.datastore()))
                .await?;
            super::wanted_items_and_search::assert_catalog_search(&catalog, &wanted).await
        }.await;
        services.pool().close().await;
        result
    }
    .await;

    let cleanup = sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin_pool)
        .await;
    admin_pool.close().await;
    cleanup.map_err(|error| AppError::Repository(format!("failed to drop schema: {error}")))?;
    result
}
