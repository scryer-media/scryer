//! The background cutoff pass: which scopes it scores, how many catalog reads
//! a page costs, and the cross-cycle landed-bar memo that lets an idle library
//! skip re-scoring. Every memoised answer is checked against a fresh
//! derivation — the memo may only ever save work, never change a number.

use super::*;
use crate::acquisition_workflow::LandedBarScope;
use std::collections::BTreeSet;

struct Fixture {
    app: AppUseCase,
    user: User,
    settings: Arc<StoredSettingsRepo>,
    quality_profiles: Arc<StoredQualityProfileRepo>,
    media_files: Arc<MockMediaFileRepo>,
    titles: Arc<MockTitleRepo>,
    shows: Arc<MockShowRepo>,
    libraries: Arc<MockLibraryRepo>,
}

async fn fixture(profile: QualityProfile) -> Fixture {
    let settings = Arc::new(StoredSettingsRepo::default());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    let media_files = Arc::new(MockMediaFileRepo::default());
    let (mut app, user, titles) = bootstrap_with_cutoff_projection_state(
        settings.clone(),
        quality_profiles.clone(),
        media_files.clone(),
    );
    let shows = Arc::new(MockShowRepo {
        titles: Some(titles.clone()),
        ..MockShowRepo::default()
    });
    app.services.catalog.shows = shows.clone();
    let libraries = Arc::new(MockLibraryRepo::default());
    app.services.catalog.libraries = libraries.clone();
    let fixture = Fixture {
        app,
        user,
        settings,
        quality_profiles,
        media_files,
        titles,
        shows,
        libraries,
    };
    fixture
        .settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            &format!("\"{}\"", profile.id),
        )
        .await;
    fixture.quality_profiles.set_profiles(vec![profile]).await;
    fixture
}

impl Fixture {
    fn memo(&self) -> &crate::quality::landed_bar_memo::LandedBarMemo {
        &self.app.runtime.acquisition.landed_bar_memo
    }

    async fn add_movie(&self, name: &str, scene_name: &str, size_bytes: i64) -> Title {
        let title = self
            .app
            .add_title(
                &self.user,
                NewTitle {
                    name: name.into(),
                    facet: MediaFacet::Movie,
                    monitored: true,
                    year: Some(2024),
                    // An unhydrated fixture has no release dates to wait on.
                    min_availability: Some("announced".into()),
                    ..Default::default()
                },
            )
            .await
            .expect("create title");
        let quality = if scene_name.contains("720p") {
            "720P"
        } else {
            "1080P"
        };
        self.media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: format!("/library/{name}/{scene_name}.mkv"),
                size_bytes,
                quality_label: Some(quality.into()),
                scene_name: Some(scene_name.into()),
                role: MediaFileRole::Primary,
                ..Default::default()
            })
            .await
            .expect("insert media file");
        title
    }

    async fn target_titles(&self) -> BTreeSet<String> {
        self.app
            .derive_acquisition_targets(&Utc::now())
            .await
            .expect("derive targets")
            .into_iter()
            .map(|target| target.title_id)
            .collect()
    }

    async fn edit_file(&self, title_id: &str, edit: impl Fn(&mut TitleMediaFile)) {
        let mut store = self.media_files.store.lock().await;
        for row in store.iter_mut().filter(|row| row.title_id == title_id) {
            edit(row);
        }
    }

    async fn set_movie_setting(&self, key: &str, value: &str) {
        self.settings
            .set_scoped_value(SETTINGS_SCOPE_SYSTEM, key, "movie", value)
            .await;
    }

    async fn edit_title(&self, title_id: &str, edit: impl Fn(&mut Title)) {
        let mut store = self.titles.store.lock().await;
        for title in store.iter_mut().filter(|title| title.id == title_id) {
            edit(title);
        }
    }

    /// A memoised derivation after an input changed: it must miss, fill, and
    /// return exactly what a fresh derivation returns — then hit on repeat.
    async fn assert_misses_then_hits(&self, scopes: &[LandedBarScope], change: &str) {
        let fresh = self.app.landed_bars_for_scopes(scopes).await;
        assert!(
            fresh.iter().all(Option::is_some),
            "{change}: every scope is occupied"
        );
        let (hits, fills) = self.memo().counters();
        let memoised = scores(self.app.landed_bars_for_scopes_memoized(scopes).await);
        assert_eq!(
            memoised, fresh,
            "{change}: memoised bar must equal a fresh one"
        );
        assert_eq!(
            self.memo().counters(),
            (hits, fills + scopes.len() as u64),
            "{change}: a changed input must miss the memo"
        );
        assert_eq!(
            scores(self.app.landed_bars_for_scopes_memoized(scopes).await),
            fresh,
            "{change}: the repeat must return the same bar"
        );
        assert_eq!(
            self.memo().counters(),
            (hits + scopes.len() as u64, fills + scopes.len() as u64),
            "{change}: unchanged inputs must hit"
        );
    }
}

fn movie_scope(title: &Title) -> LandedBarScope {
    LandedBarScope {
        title_id: title.id.clone(),
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        profile_slot: Default::default(),
    }
}

fn score_cutoff_profile(cutoff_score: Option<i32>) -> QualityProfile {
    let mut profile = cutoff_projection_test_profile("memo", "1080P");
    profile.criteria.cutoff_score = cutoff_score;
    profile
}

/// A profile without a cutoff score whose chosen order compares the tier and
/// revision, then the languages. The language steps are opt-in, so a profile
/// that should nominate language targets chooses them.
fn language_order_profile() -> QualityProfile {
    let mut profile = score_cutoff_profile(None);
    profile.criteria.set_decision_pipeline(
        crate::DecisionPipeline::try_from_gates([
            crate::DecisionGate::QualityTier,
            crate::DecisionGate::Revision,
            crate::DecisionGate::PreferredLanguage,
            crate::DecisionGate::OptionalLanguages,
        ])
        .unwrap(),
    );
    profile
}

fn scores(bars: Vec<Option<crate::quality::landed_bar_memo::LandedBar>>) -> Vec<Option<i32>> {
    bars.into_iter()
        .map(|bar| bar.map(|bar| bar.score))
        .collect()
}

#[tokio::test]
async fn the_score_pass_skips_tier_targets_and_its_memo_never_changes_the_target_set() {
    let fixture = fixture(score_cutoff_profile(None)).await;
    // Source and codec weights come from the bundled rules in production.
    fixture.app.swap_user_rules_engine(
        AppUseCase::build_user_rules_engine(
            crate::rules::builtin_trash::baseline_rule_sets(),
            Vec::new(),
        )
        .expect("bundled scoring rules compile"),
    );
    let below_tier = fixture
        .add_movie(
            "Tier Short",
            "Tier.Short.2024.720p.WEB-DL.x264-GRP",
            2_000_000_000,
        )
        .await;
    let below_score = fixture
        .add_movie(
            "Score Short",
            "Score.Short.2024.1080p.HDTV.x264-GRP",
            1_500_000_000,
        )
        .await;
    let at_score = fixture
        .add_movie(
            "Score Met",
            "Score.Met.2024.1080p.BluRay.x265.DTS-HD.MA.5.1-GRP",
            12_000_000_000,
        )
        .await;

    let bars = fixture
        .app
        .landed_bars_for_scopes(&[movie_scope(&below_score), movie_scope(&at_score)])
        .await;
    let (Some(short_bar), Some(met_bar)) = (bars[0], bars[1]) else {
        panic!("both 1080p files must score: {bars:?}");
    };
    assert!(
        short_bar < met_bar,
        "the fixture needs one file below the other: {short_bar} vs {met_bar}"
    );
    fixture
        .quality_profiles
        .set_profiles(vec![score_cutoff_profile(Some(met_bar))])
        .await;

    // Below tier (quality sweep), at tier but below score (score pass); the
    // file sitting exactly at `cutoff_score` has reached it.
    let expected = BTreeSet::from([below_tier.id.clone(), below_score.id.clone()]);
    assert_eq!(fixture.target_titles().await, expected);
    assert_eq!(
        fixture.memo().len(),
        2,
        "the tier-short scope is a target whatever it scores, so it is never scored"
    );
    assert_eq!(fixture.memo().counters(), (0, 2));

    // An idle cycle: nothing changed, nothing is re-scored.
    assert_eq!(fixture.target_titles().await, expected);
    assert_eq!(fixture.memo().counters(), (2, 0));

    // Memo off (as while an engine reads the clock): the same targets.
    fixture.memo().reset_for_engine(true);
    assert_eq!(fixture.target_titles().await, expected);
    assert_eq!(fixture.memo().len(), 0);
    fixture.memo().reset_for_engine(false);
    assert_eq!(fixture.target_titles().await, expected);
    assert_eq!(fixture.memo().counters(), (0, 2));

    // A re-scanned file is a new key; the completed pass drops the old one.
    fixture
        .edit_file(&at_score.id, |row| row.size_bytes += 1)
        .await;
    let fresh = fixture
        .app
        .landed_bars_for_scopes(&[movie_scope(&at_score)])
        .await[0]
        .expect("still scored");
    let mut expected = expected;
    if fresh < met_bar {
        expected.insert(at_score.id.clone());
    }
    assert_eq!(fixture.target_titles().await, expected);
    assert_eq!(fixture.memo().counters(), (1, 1));
    assert_eq!(
        fixture.memo().len(),
        2,
        "the superseded entry is swept, not kept beside its replacement"
    );
}

#[tokio::test]
async fn an_unavailable_movie_is_neither_a_tier_nor_a_score_cutoff_target() {
    let fixture = fixture(score_cutoff_profile(None)).await;
    fixture.app.swap_user_rules_engine(
        AppUseCase::build_user_rules_engine(
            crate::rules::builtin_trash::baseline_rule_sets(),
            Vec::new(),
        )
        .expect("bundled scoring rules compile"),
    );
    let below_tier = fixture
        .add_movie(
            "Gate Tier Short",
            "Gate.Tier.Short.2024.720p.WEB-DL.x264-GRP",
            2_000_000_000,
        )
        .await;
    let below_score = fixture
        .add_movie(
            "Gate Score Short",
            "Gate.Score.Short.2024.1080p.HDTV.x264-GRP",
            1_500_000_000,
        )
        .await;
    fixture
        .quality_profiles
        .set_profiles(vec![score_cutoff_profile(Some(i32::MAX))])
        .await;
    assert_eq!(
        fixture.target_titles().await,
        BTreeSet::from([below_tier.id.clone(), below_score.id.clone()])
    );

    // Neither fixture title is hydrated, so `released` has no date to open on:
    // both the tier sweep and the score pass must drop them.
    for title_id in [&below_tier.id, &below_score.id] {
        fixture
            .edit_title(title_id, |title| {
                title.min_availability = Some("released".into());
            })
            .await;
    }
    assert!(fixture.target_titles().await.is_empty());
}

#[tokio::test]
async fn every_scoring_input_change_misses_the_memo() {
    let fixture = fixture(score_cutoff_profile(None)).await;
    let title = fixture
        .add_movie(
            "Memo Inputs",
            "Memo.Inputs.2024.1080p.WEB-DL.DDP5.1.H.264-GRP",
            4_000_000_000,
        )
        .await;
    let scopes = [movie_scope(&title)];

    fixture
        .assert_misses_then_hits(&scopes, "first derivation")
        .await;

    fixture
        .edit_file(&title.id, |row| {
            row.scene_name = Some("Memo.Inputs.2024.1080p.BluRay.REMUX.AVC.TrueHD-GRP".into());
        })
        .await;
    fixture
        .assert_misses_then_hits(&scopes, "file analysis")
        .await;

    let mut profile = score_cutoff_profile(None);
    profile.criteria.prefer_remux = true;
    fixture
        .quality_profiles
        .set_profiles(vec![profile.clone()])
        .await;
    fixture
        .assert_misses_then_hits(&scopes, "ranking-only profile field")
        .await;

    profile.criteria.required_audio_languages = vec!["ja".into()];
    fixture
        .quality_profiles
        .set_profiles(vec![profile.clone()])
        .await;
    fixture
        .assert_misses_then_hits(&scopes, "required audio languages")
        .await;

    fixture
        .settings
        .set_value(SETTINGS_SCOPE_SYSTEM, SCORING_PERSONA_KEY, "\"Compatible\"")
        .await;
    fixture.assert_misses_then_hits(&scopes, "persona").await;

    fixture
        .edit_title(&title.id, |title| title.tags.push("synthetic-tag".into()))
        .await;
    fixture.assert_misses_then_hits(&scopes, "title tags").await;

    fixture
        .edit_title(&title.id, |title| title.runtime_minutes = Some(95))
        .await;
    fixture.assert_misses_then_hits(&scopes, "runtime").await;

    {
        let mut libraries = fixture.libraries.libraries.lock().await;
        for library in libraries
            .iter_mut()
            .filter(|library| library.id == title.library_id)
        {
            library.name = "Renamed Library".into();
        }
    }
    fixture
        .assert_misses_then_hits(&scopes, "library rename")
        .await;

    fixture.app.swap_user_rules_engine(
        AppUseCase::build_user_rules_engine(
            crate::rules::builtin_trash::baseline_rule_sets(),
            Vec::new(),
        )
        .expect("bundled scoring rules compile"),
    );
    assert_eq!(fixture.memo().len(), 0, "a rules swap clears the memo");
    fixture.assert_misses_then_hits(&scopes, "rules swap").await;
}

#[tokio::test]
async fn an_engine_that_reads_the_clock_is_never_memoised() {
    let fixture = fixture(score_cutoff_profile(None)).await;
    let title = fixture
        .add_movie(
            "Clock Rules",
            "Clock.Rules.2024.1080p.WEB-DL.H.264-GRP",
            4_000_000_000,
        )
        .await;
    let policy = scryer_rules::UserPolicy {
        id: "clock_rule".to_string(),
        name: "Clock rule".to_string(),
        rego_source: scryer_rules::rewrite_package_declaration(
            "score_entry[\"late\"] := 0 if {\n    time.now_ns() > 0\n}\n",
            "clock_rule",
        ),
        origin: scryer_rules::PolicyOrigin::User,
        applied_facets: vec![],
    };
    let engine = scryer_rules::UserRulesEngine::build(&[policy]).expect("clock rule compiles");
    assert!(engine.reads_clock());
    fixture.app.swap_user_rules_engine(engine);

    let scopes = [movie_scope(&title)];
    let fresh = fixture.app.landed_bars_for_scopes(&scopes).await;
    for _ in 0..2 {
        assert_eq!(
            scores(fixture.app.landed_bars_for_scopes_memoized(&scopes).await),
            fresh
        );
    }
    assert_eq!(fixture.memo().len(), 0);
    assert_eq!(fixture.memo().counters(), (0, 0));
}

#[tokio::test]
async fn a_page_of_series_scopes_reads_episodes_once_and_a_changed_span_misses() {
    let fixture = fixture(score_cutoff_profile(None)).await;
    let mut scopes = Vec::new();
    let mut spans = Vec::new();
    for name in ["Batch One", "Batch Two", "Batch Three"] {
        let title = fixture
            .app
            .add_title(
                &fixture.user,
                NewTitle {
                    name: name.into(),
                    facet: MediaFacet::Series,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .expect("create title");
        let collection = fixture
            .app
            .create_collection(
                &fixture.user,
                title.id.clone(),
                "season".into(),
                "1".into(),
                Some("Season One".into()),
                None,
                Some("1".into()),
                Some("2".into()),
            )
            .await
            .expect("create collection");
        let mut episode_ids = Vec::new();
        for number in 1..=2 {
            let episode = fixture
                .app
                .create_episode(
                    &fixture.user,
                    title.id.clone(),
                    Some(collection.id.clone()),
                    "standard".into(),
                    Some(number.to_string()),
                    Some("1".into()),
                    None,
                    Some(format!("Episode {number}")),
                    Some((Utc::now() - chrono::Duration::days(30)).to_rfc3339()),
                    Some(1_440),
                    false,
                    false,
                )
                .await
                .expect("create episode");
            episode_ids.push(episode.id);
        }
        let dotted = name.replace(' ', ".");
        let file_id = fixture
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: title.id.clone(),
                file_path: format!("/library/{name}/Season 01/{name} - S01E01.mkv"),
                size_bytes: 1_400_000_000,
                quality_label: Some("1080P".into()),
                scene_name: Some(format!("{dotted}.S01E01.1080p.WEB-DL.H.264-GRP")),
                ..Default::default()
            })
            .await
            .expect("insert media file");
        fixture
            .media_files
            .link_file_to_episode(&file_id, &episode_ids[0])
            .await
            .expect("link episode");
        // A new link starts Additional, as in the store.
        fixture
            .media_files
            .set_media_file_roles_for_episode(&title.id, &episode_ids[0], &file_id, &[])
            .await
            .expect("make the file the episode's primary");
        scopes.push(LandedBarScope {
            title_id: title.id.clone(),
            episode_id: Some(episode_ids[0].clone()),
            collection_id: None,
            series_movie_link_id: None,
            profile_slot: Default::default(),
        });
        spans.push((file_id, episode_ids));
    }

    let reads = || {
        (
            fixture.shows.titles_episode_reads.load(Ordering::SeqCst),
            fixture.shows.title_episode_reads.load(Ordering::SeqCst),
        )
    };
    let before = reads();
    fixture
        .assert_misses_then_hits(&scopes, "first derivation")
        .await;
    let after = reads();
    // `assert_misses_then_hits` derives three times (fresh, miss, hit).
    assert_eq!(
        (after.0 - before.0, after.1 - before.1),
        (3, 0),
        "each derivation reads every title's episodes in one batched query"
    );

    // The first file now also covers E02, the way the join emits a second
    // link: a longer span is a different size basis, so a different key.
    {
        let (file_id, episode_ids) = &spans[0];
        let mut store = fixture.media_files.store.lock().await;
        let mut second = store
            .iter()
            .find(|row| &row.id == file_id)
            .cloned()
            .expect("seeded file");
        second.episode_id = Some(episode_ids[1].clone());
        store.push(second);
    }
    let (hits, fills) = fixture.memo().counters();
    let fresh = fixture.app.landed_bars_for_scopes(&scopes).await;
    assert_eq!(
        scores(fixture.app.landed_bars_for_scopes_memoized(&scopes).await),
        fresh
    );
    assert_eq!(
        fixture.memo().counters(),
        (hits + 2, fills + 1),
        "only the scope whose episode span changed is re-scored"
    );
}

#[tokio::test]
async fn a_file_without_the_preferred_language_is_a_target_without_any_cutoff_score() {
    let fixture = fixture(language_order_profile()).await;
    let german = fixture
        .add_movie(
            "German Cut",
            "German.Cut.2024.GERMAN.1080p.BluRay.x264-GRP",
            8_000_000_000,
        )
        .await;
    let english = fixture
        .add_movie(
            "English Cut",
            "English.Cut.2024.ENGLISH.1080p.BluRay.x264-GRP",
            8_000_000_000,
        )
        .await;
    assert_eq!(
        fixture.target_titles().await,
        BTreeSet::new(),
        "both files are at the cutoff tier and no preference is set"
    );

    fixture
        .set_movie_setting(crate::PREFERRED_AUDIO_LANGUAGES_KEY, "[\"de\"]")
        .await;
    assert_eq!(
        fixture.target_titles().await,
        BTreeSet::from([english.id.clone()])
    );

    fixture
        .set_movie_setting(crate::PREFERRED_AUDIO_LANGUAGES_KEY, "[\"en\", \"de\"]")
        .await;
    assert_eq!(
        fixture.target_titles().await,
        BTreeSet::from([german.id.clone()]),
        "the best-placed preferred language decides, not any preferred language"
    );

    let mut no_upgrades = language_order_profile();
    no_upgrades.criteria.allow_upgrades = false;
    fixture
        .quality_profiles
        .set_profiles(vec![no_upgrades])
        .await;
    assert_eq!(
        fixture.target_titles().await,
        BTreeSet::new(),
        "a profile that refuses upgrades nominates nothing"
    );
}

#[tokio::test]
async fn a_missing_optional_language_is_a_target_only_when_keep_searching_is_on() {
    let fixture = fixture(language_order_profile()).await;
    let german_only = fixture
        .add_movie(
            "German Only",
            "German.Only.2024.GERMAN.1080p.BluRay.x264-GRP",
            8_000_000_000,
        )
        .await;
    fixture
        .add_movie(
            "Dual Audio",
            "Dual.Audio.2024.GERMAN.ENGLISH.1080p.BluRay.x264-GRP",
            8_000_000_000,
        )
        .await;
    fixture
        .set_movie_setting(crate::OPTIONAL_AUDIO_LANGUAGES_KEY, "[\"en\"]")
        .await;
    assert_eq!(fixture.target_titles().await, BTreeSet::new());

    fixture
        .set_movie_setting(crate::OPTIONAL_AUDIO_LANGUAGES_KEEP_SEARCHING_KEY, "true")
        .await;
    assert_eq!(
        fixture.target_titles().await,
        BTreeSet::from([german_only.id.clone()])
    );
}

#[tokio::test]
async fn a_title_preferred_language_override_alone_makes_a_language_target() {
    let fixture = fixture(language_order_profile()).await;
    let english = fixture
        .add_movie(
            "Override Cut",
            "Override.Cut.2024.ENGLISH.1080p.BluRay.x264-GRP",
            8_000_000_000,
        )
        .await;
    let other = fixture
        .add_movie(
            "Plain Cut",
            "Plain.Cut.2024.ENGLISH.1080p.BluRay.x264-GRP",
            8_000_000_000,
        )
        .await;
    assert_eq!(fixture.target_titles().await, BTreeSet::new());

    fixture
        .settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
            &english.id,
            "[\"de\"]",
        )
        .await;
    assert_eq!(
        fixture.target_titles().await,
        BTreeSet::from([english.id.clone()]),
        "only the title that prefers German is a target, with no library or facet preference"
    );

    // A facet preference the title's own ladder already satisfies leaves it alone.
    fixture
        .set_movie_setting(crate::PREFERRED_AUDIO_LANGUAGES_KEY, "[\"de\"]")
        .await;
    fixture
        .settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
            &english.id,
            "[\"en\"]",
        )
        .await;
    assert_eq!(
        fixture.target_titles().await,
        BTreeSet::from([other.id.clone()]),
        "the title override wins over the facet's preference"
    );
}

#[tokio::test]
async fn without_a_cutoff_score_only_titles_with_their_own_preference_are_targets() {
    let fixture = fixture(language_order_profile()).await;
    let mut titles = Vec::new();
    for index in 0..6 {
        let name = format!("Fixture Reel {index}");
        let release = format!("Fixture.Reel.{index}.2024.ENGLISH.1080p.BluRay.x264-GRP");
        titles.push(fixture.add_movie(&name, &release, 8_000_000_000).await);
    }

    // An override whose title is gone matches nothing.
    fixture
        .settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
            "title-that-was-deleted",
            "[\"de\"]",
        )
        .await;
    assert_eq!(fixture.target_titles().await, BTreeSet::new());

    fixture
        .settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
            &titles[3].id,
            "[\"de\"]",
        )
        .await;
    assert_eq!(
        fixture.target_titles().await,
        BTreeSet::from([titles[3].id.clone()])
    );
}

#[tokio::test]
async fn the_override_only_targets_pass_matches_the_library_wide_pass() {
    let fixture = fixture(language_order_profile()).await;
    let mut second_library = mock_default_library(MediaFacet::Movie);
    second_library.id = "library-movie-second".to_string();
    second_library.slug = "movies-second".to_string();
    second_library.is_default = false;
    fixture
        .libraries
        .libraries
        .lock()
        .await
        .push(second_library);

    let mut titles = Vec::new();
    for index in 0..7 {
        let name = format!("Parity Reel {index}");
        let release = format!("Parity.Reel.{index}.2024.ENGLISH.1080p.BluRay.x264-GRP");
        titles.push(fixture.add_movie(&name, &release, 8_000_000_000).await);
    }
    // 0: default library, override. 1: second library, override.
    // 2: second library, no override. 3: unmonitored, override.
    // 4: in neither library, override. 5: default library, no override.
    // 6: default library, an override its file already satisfies.
    for index in [1, 2] {
        fixture
            .edit_title(&titles[index].id, |title| {
                title.library_id = "library-movie-second".to_string();
            })
            .await;
    }
    fixture
        .edit_title(&titles[3].id, |title| title.monitored = false)
        .await;
    fixture
        .edit_title(&titles[4].id, |title| {
            title.library_id = "library-that-is-not-listed".to_string();
        })
        .await;
    let overrides = [
        (titles[0].id.as_str(), "[\"de\"]"),
        (titles[1].id.as_str(), "[\"fr\"]"),
        (titles[3].id.as_str(), "[\"de\"]"),
        (titles[4].id.as_str(), "[\"de\"]"),
        (titles[6].id.as_str(), "[\"en\"]"),
        ("title-that-was-deleted", "[\"de\"]"),
    ];
    for (title_id, value) in overrides {
        fixture
            .settings
            .set_scoped_value(
                SETTINGS_SCOPE_SYSTEM,
                crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
                title_id,
                value,
            )
            .await;
    }

    let derive = |title_id: Option<String>, respect_title_monitoring: bool| {
        let app = &fixture.app;
        async move {
            app.derive_format_cutoff_targets_for_search(
                &Utc::now(),
                title_id.as_deref(),
                respect_title_monitoring,
                &[],
            )
            .await
            .expect("derive format targets")
            .into_iter()
            .map(|target| (target.title_id, target.scope_key))
            .collect::<BTreeSet<_>>()
        }
    };
    let cases = [
        (None, true),
        (Some(titles[0].id.clone()), true),
        (Some(titles[3].id.clone()), true),
        (Some(titles[3].id.clone()), false),
        (Some(titles[5].id.clone()), false),
    ];
    let mut listed = Vec::new();
    for (title_id, respect) in cases.clone() {
        listed.push(derive(title_id, respect).await);
    }
    // The store can no longer list the overrides: every case takes the
    // library-wide path and batch-loads the overrides of the titles it found.
    fixture
        .settings
        .cannot_list_explicit_values
        .store(true, std::sync::atomic::Ordering::SeqCst);
    for ((title_id, respect), listed) in cases.into_iter().zip(listed) {
        assert_eq!(
            derive(title_id.clone(), respect).await,
            listed,
            "title {title_id:?}, respecting monitoring {respect}"
        );
    }

    fixture
        .settings
        .cannot_list_explicit_values
        .store(false, std::sync::atomic::Ordering::SeqCst);
    let titles_of = |targets: BTreeSet<(String, String)>| {
        targets
            .into_iter()
            .map(|(title_id, _)| title_id)
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(
        titles_of(derive(None, true).await),
        BTreeSet::from([titles[0].id.clone(), titles[1].id.clone()]),
        "only monitored, listed titles whose override their file misses"
    );
    assert_eq!(
        titles_of(derive(Some(titles[3].id.clone()), false).await),
        BTreeSet::from([titles[3].id.clone()]),
        "an explicit title search reaches an unmonitored title"
    );
    assert!(derive(Some(titles[3].id.clone()), true).await.is_empty());
}

#[tokio::test]
async fn a_malformed_title_override_reads_as_inheriting_and_keeps_the_pass_going() {
    let fixture = fixture(language_order_profile()).await;
    let wanted = fixture
        .add_movie(
            "Sound Reel",
            "Sound.Reel.2024.ENGLISH.1080p.BluRay.x264-GRP",
            8_000_000_000,
        )
        .await;
    let broken = fixture
        .add_movie(
            "Broken Reel",
            "Broken.Reel.2024.ENGLISH.1080p.BluRay.x264-GRP",
            8_000_000_000,
        )
        .await;
    for (title_id, value) in [
        (wanted.id.as_str(), "[\"de\"]"),
        (broken.id.as_str(), "{not json"),
    ] {
        fixture
            .settings
            .set_scoped_value(
                SETTINGS_SCOPE_SYSTEM,
                crate::TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
                title_id,
                value,
            )
            .await;
    }

    let ids = vec![wanted.id.clone(), broken.id.clone()];
    let loaded = fixture
        .app
        .load_title_preferred_audio_overrides(&ids)
        .await
        .expect("a bad row does not fail the batch");
    assert_eq!(loaded.keys().collect::<Vec<_>>(), vec![&wanted.id]);
    let listed = fixture
        .app
        .list_title_preferred_audio_overrides()
        .await
        .expect("a bad row does not fail the listing")
        .expect("the store lists");
    assert_eq!(listed, loaded);
    assert_eq!(
        fixture.target_titles().await,
        BTreeSet::from([wanted.id.clone()])
    );
}

/// A rule that scores by the library a title sits in, so a library name read
/// for the wrong title, or not read at all, moves the bar.
fn library_named_rule_engine() -> scryer_rules::UserRulesEngine {
    let policy = scryer_rules::UserPolicy {
        id: "library_named".to_string(),
        name: "Library named".to_string(),
        rego_source: scryer_rules::rewrite_package_declaration(
            "score_entry[\"second_library\"] := 400 if {\n    input.context.library_name == \"Second Shelf\"\n}\nscore_entry[\"any_library\"] := 25 if {\n    input.context.library_name != null\n}\n",
            "library_named",
        ),
        origin: scryer_rules::PolicyOrigin::User,
        applied_facets: vec![],
    };
    scryer_rules::UserRulesEngine::build(&[policy]).expect("library rule compiles")
}

#[tokio::test]
async fn a_page_of_titles_reads_each_library_once_and_scores_as_one_title_at_a_time() {
    let fixture = fixture(score_cutoff_profile(None)).await;
    fixture
        .app
        .swap_user_rules_engine(library_named_rule_engine());
    let mut second_library = mock_default_library(MediaFacet::Movie);
    second_library.id = "library-movie-second".to_string();
    second_library.slug = "movies-second".to_string();
    second_library.name = "Second Shelf".to_string();
    second_library.is_default = false;
    fixture
        .libraries
        .libraries
        .lock()
        .await
        .push(second_library);

    let mut scopes = Vec::new();
    for index in 0..5 {
        let name = format!("Shelf Reel {index}");
        let release = format!("Shelf.Reel.{index}.2024.1080p.WEB-DL.H.264-GRP");
        let title = fixture.add_movie(&name, &release, 6_000_000_000).await;
        if index >= 3 {
            fixture
                .edit_title(&title.id, |title| {
                    title.library_id = "library-movie-second".to_string();
                })
                .await;
        }
        scopes.push(movie_scope(&title));
    }

    // One title per call is what every title paid before: its own library read.
    let mut one_at_a_time = Vec::new();
    for scope in &scopes {
        one_at_a_time.extend(
            fixture
                .app
                .landed_bars_for_scopes(std::slice::from_ref(scope))
                .await,
        );
    }
    let reads = || fixture.libraries.get_by_id_reads.load(Ordering::SeqCst);
    let before = reads();
    let page = fixture.app.landed_bars_for_scopes(&scopes).await;
    assert_eq!(page, one_at_a_time);
    assert_eq!(reads() - before, 2, "two libraries on the page, two reads");
    let (Some(first), Some(second)) = (page[0], page[3]) else {
        panic!("every scope is occupied: {page:?}");
    };
    assert_eq!(second - first, 400, "the library name reached the rules");

    // A failed read is never remembered: every title asks again, and scores
    // as a title whose library could not be read always has.
    fixture
        .libraries
        .get_by_id_fails
        .store(true, Ordering::SeqCst);
    let before = reads();
    let unreadable = fixture.app.landed_bars_for_scopes(&scopes).await;
    assert_eq!(reads() - before, scopes.len());
    let mut unreadable_one_at_a_time = Vec::new();
    for scope in &scopes {
        unreadable_one_at_a_time.extend(
            fixture
                .app
                .landed_bars_for_scopes(std::slice::from_ref(scope))
                .await,
        );
    }
    assert_eq!(unreadable, unreadable_one_at_a_time);
    assert_eq!(
        unreadable[0],
        Some(first - 25),
        "no library name, no library rule"
    );
}

#[tokio::test]
async fn a_mixed_page_scores_every_scope_as_it_scores_alone() {
    let fixture = fixture(score_cutoff_profile(None)).await;
    fixture.app.swap_user_rules_engine(
        AppUseCase::build_user_rules_engine(
            crate::rules::builtin_trash::baseline_rule_sets(),
            Vec::new(),
        )
        .expect("bundled scoring rules compile"),
    );
    let mut scopes = Vec::new();
    for (series, name) in ["Lantern Row", "Copper Vale", "Mist Annex"]
        .iter()
        .enumerate()
    {
        let title = fixture
            .app
            .add_title(
                &fixture.user,
                NewTitle {
                    name: (*name).into(),
                    facet: MediaFacet::Series,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .expect("create title");
        let mut collections = Vec::new();
        let mut episode_ids = Vec::new();
        for season in 1..=2 {
            let collection = fixture
                .app
                .create_collection(
                    &fixture.user,
                    title.id.clone(),
                    "season".into(),
                    season.to_string(),
                    Some(format!("Season {season}")),
                    None,
                    Some("1".into()),
                    Some("3".into()),
                )
                .await
                .expect("create collection");
            for number in 1..=3 {
                let episode = fixture
                    .app
                    .create_episode(
                        &fixture.user,
                        title.id.clone(),
                        Some(collection.id.clone()),
                        "standard".into(),
                        Some(number.to_string()),
                        Some(season.to_string()),
                        None,
                        Some(format!("Episode {number}")),
                        Some((Utc::now() - chrono::Duration::days(60)).to_rfc3339()),
                        Some(1_200 + 60 * number as i64 + 300 * series as i64),
                        false,
                        false,
                    )
                    .await
                    .expect("create episode");
                episode_ids.push((season, episode.id));
            }
            collections.push(collection.id);
        }
        let dotted = name.replace(' ', ".");
        // Season one: a single-episode file and a two-episode file. Season two
        // holds one file, so its other members are empty.
        let layout: [(&[usize], &str, i64); 3] = [
            (&[0], "S01E01.1080p.WEB-DL.H.264-GRP", 1_300_000_000),
            (
                &[1, 2],
                "S01E02E03.720p.HDTV.x264-GRP",
                1_900_000_000 + series as i64,
            ),
            (&[3], "S02E01.2160p.WEB-DL.H.265-GRP", 5_000_000_000),
        ];
        for (members, suffix, size) in layout {
            let file_id = fixture
                .media_files
                .insert_media_file(&InsertMediaFileInput {
                    title_id: title.id.clone(),
                    file_path: format!("/library/{name}/{dotted}.{suffix}.mkv"),
                    size_bytes: size,
                    quality_label: Some(
                        if suffix.contains("720p") {
                            "720P"
                        } else {
                            "1080P"
                        }
                        .into(),
                    ),
                    scene_name: Some(format!("{dotted}.{suffix}")),
                    ..Default::default()
                })
                .await
                .expect("insert media file");
            for member in members {
                let episode_id = &episode_ids[*member].1;
                fixture
                    .media_files
                    .link_file_to_episode(&file_id, episode_id)
                    .await
                    .expect("link episode");
                fixture
                    .media_files
                    .set_media_file_roles_for_episode(&title.id, episode_id, &file_id, &[])
                    .await
                    .expect("make the file the episode's primary");
            }
        }
        for (_, episode_id) in &episode_ids {
            scopes.push(LandedBarScope {
                title_id: title.id.clone(),
                episode_id: Some(episode_id.clone()),
                collection_id: None,
                series_movie_link_id: None,
                profile_slot: Default::default(),
            });
        }
        for collection_id in collections {
            scopes.push(LandedBarScope {
                title_id: title.id.clone(),
                episode_id: None,
                collection_id: Some(collection_id),
                series_movie_link_id: None,
                profile_slot: Default::default(),
            });
        }
        scopes.push(movie_scope(&title));
    }
    let movie = fixture
        .add_movie(
            "Harbor Lamp",
            "Harbor.Lamp.2024.1080p.BluRay.x264-GRP",
            9_000_000_000,
        )
        .await;
    scopes.push(movie_scope(&movie));
    // Interleave the titles so no title's scopes sit together on the page.
    let mut page = Vec::new();
    let per_series = scopes.len() / 3;
    for offset in 0..per_series {
        for series in 0..3 {
            page.push(scopes[series * per_series + offset].clone());
        }
    }
    page.extend(scopes[3 * per_series..].iter().cloned());

    let mut alone = Vec::new();
    for scope in &page {
        alone.extend(
            fixture
                .app
                .landed_bars_for_scopes(std::slice::from_ref(scope))
                .await,
        );
    }
    let together = fixture.app.landed_bars_for_scopes(&page).await;
    assert_eq!(together, alone);
    let occupied = together.iter().filter(|bar| bar.is_some()).count();
    // Per series: four occupied episodes (E01, E02, E03, S02E01) and two
    // occupied seasons; plus the movie.
    assert_eq!(occupied, 3 * 6 + 1, "{together:?}");
}
