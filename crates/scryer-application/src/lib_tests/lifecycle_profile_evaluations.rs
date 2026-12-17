//! Lifecycle rules over a title that keeps files under more than one quality
//! profile: the whole-title evaluation decides what acts on the whole title,
//! and each quality profile's evaluation decides what acts on its own files.
//! Deletion runs over real temporary files.

use super::*;

use crate::lib_tests::lifecycle_execution::{ExecutionFixture, execution_app};
use crate::lib_tests::lifecycle_sequence_deletion::deletion_steps;
use crate::lib_tests::lifecycle_sequence_execution::{
    arm_and_evaluate_all, sequence_draft, with_source,
};
use crate::lib_tests::lifecycle_title_completion::record_fixture_title_folder;
use crate::lifecycle_rules::{
    LifecycleActionStep, LifecycleActionStepKind, LifecycleActionStepParameters,
    LifecyclePreviewRequest, LifecyclePreviewSelection, LifecyclePreviewSource,
    LifecycleSearchCondition,
};
use crate::null_repositories::InMemoryQualityProfileSlotRepository;
use crate::ports::{LifecycleActionStepRepository, QualityProfileSlotRepository};
use scryer_domain::{
    EffectiveProfileSlot, LibraryProfileSlot, LifecycleCandidate, LifecycleCandidateState,
    LifecycleRuleState, ProfileSlot, ProfileSlotPlacement,
};
use scryer_rules::lifecycle_actions::LifecycleActionHead;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

/// The added quality profile's key in every fixture.
const ADDED_KEY: &str = "q00000000000000d4";

/// Matches only the evaluation of an added quality profile.
const ADDED_PROFILE_ONLY: &str = "match if {\n\tnot input.quality_profile.main\n}\n";

/// Matches only an evaluation that describes the main quality profile.
const MAIN_PROFILE_ONLY: &str = "match if {\n\tinput.quality_profile.main\n}\n";

const PROFILE_IDS: [&str; 3] = ["4k", "1080p", "720p"];

struct ProfilesFixture {
    execution: ExecutionFixture,
    slots: Arc<InMemoryQualityProfileSlotRepository>,
    title: Title,
    root: PathBuf,
    /// The quality profile main resolves to.
    main_profile: String,
    /// The quality profile the library adds under [`ADDED_KEY`].
    added_profile: String,
    /// A known quality profile the title does not keep.
    spare_profile: String,
    _tempdir: tempfile::TempDir,
}

fn added_key() -> ProfileSlot {
    ProfileSlot::parse_added(ADDED_KEY).expect("generated form")
}

/// A title in the default library of `facet`, under a temporary root. When
/// `placement` is given, the library adds a quality profile beside main.
async fn profiles_fixture(
    name: &str,
    facet: MediaFacet,
    placement: Option<ProfileSlotPlacement>,
) -> ProfilesFixture {
    let mut execution = execution_app(None);
    let slots = Arc::new(InMemoryQualityProfileSlotRepository::default());
    execution.app = execution
        .app
        .with_test_overrides(|builder| builder.with_quality_profile_slot_store(slots.clone()));
    execution
        .app
        .services
        .config
        .quality_profiles
        .replace_quality_profiles(
            SETTINGS_SCOPE_SYSTEM,
            None,
            PROFILE_IDS
                .iter()
                .map(|id| QualityProfile {
                    id: (*id).to_string(),
                    name: (*id).to_string(),
                    criteria: QualityProfileCriteria::default(),
                })
                .collect(),
        )
        .await
        .expect("seed quality profiles");
    execution
        .app
        .services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            None,
            serde_json::to_string(PROFILE_IDS[0]).expect("profile id json"),
            "test",
            None,
        )
        .await
        .expect("select the default profile");
    let tempdir = tempfile::tempdir().expect("tempdir");
    let root = tempdir.path().join("media");
    std::fs::create_dir_all(&root).expect("create media root");
    update_default_library_roots(
        &execution.app,
        &execution.user,
        facet.clone(),
        vec![build_root_folder_entry(&root, true)],
    )
    .await
    .expect("save media root");
    let title = execution
        .app
        .add_title(
            &execution.user,
            NewTitle {
                name: name.to_string(),
                facet,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    slots.place_title(&title.id, &title.library_id);
    let main_profile = execution
        .app
        .resolve_quality_profile_for_title(&title)
        .await
        .expect("main resolves")
        .id;
    let mut others = PROFILE_IDS
        .iter()
        .filter(|id| **id != main_profile)
        .map(|id| (*id).to_string());
    let added_profile = others.next().expect("a second profile");
    let spare_profile = others.next().expect("a third profile");
    if let Some(placement) = placement {
        add_library_profile(&execution.app, &slots, &title, &added_profile, placement).await;
    }
    ProfilesFixture {
        execution,
        slots,
        title,
        root,
        main_profile,
        added_profile,
        spare_profile,
        _tempdir: tempdir,
    }
}

async fn add_library_profile(
    app: &AppUseCase,
    slots: &InMemoryQualityProfileSlotRepository,
    title: &Title,
    quality_profile_id: &str,
    placement: ProfileSlotPlacement,
) {
    slots
        .upsert_library_profile_slot(&LibraryProfileSlot {
            library_id: title.library_id.clone(),
            profile_slot: added_key(),
            quality_profile_id: quality_profile_id.to_string(),
            position: 0,
            placement,
        })
        .await
        .expect("add the quality profile");
    app.runtime.acquisition.added_profile_keys.invalidate();
}

impl ProfilesFixture {
    fn app(&self) -> &AppUseCase {
        &self.execution.app
    }

    /// Write `relative` under the root and file it under `profile`, linked to
    /// `episode_id` when given.
    async fn add_file(
        &self,
        relative: &str,
        profile: ProfileSlot,
        episode_id: Option<&str>,
    ) -> (PathBuf, String) {
        let path = self.root.join(relative);
        std::fs::create_dir_all(path.parent().expect("media parent")).expect("media parent");
        std::fs::write(&path, b"video").expect("write media file");
        let folder = self.root.join(
            Path::new(relative)
                .components()
                .next()
                .expect("title folder"),
        );
        record_fixture_title_folder(self.app(), &self.title.id, &folder).await;
        let file_id = self
            .app()
            .services
            .library
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: self.title.id.clone(),
                file_path: path.to_string_lossy().to_string(),
                size_bytes: 5,
                role: MediaFileRole::Primary,
                profile_slot: profile,
                ..Default::default()
            })
            .await
            .expect("insert media file");
        if let Some(episode_id) = episode_id {
            self.app()
                .services
                .library
                .media_files
                .link_file_to_episode(&file_id, episode_id)
                .await
                .expect("link media file to episode");
        }
        (path, file_id)
    }

    /// Season 1 and its episode 1 of the fixture's series.
    async fn first_episode(&self) -> Episode {
        let user = &self.execution.user;
        let season = self
            .app()
            .create_collection(
                user,
                self.title.id.clone(),
                "season".into(),
                "1".into(),
                None,
                None,
                None,
                None,
            )
            .await
            .expect("create season");
        self.app()
            .create_episode(
                user,
                self.title.id.clone(),
                Some(season.id),
                "standard".into(),
                Some("1".into()),
                Some("1".into()),
                None,
                Some("Episode 1-1".into()),
                Some("2020-01-01".into()),
                None,
                false,
                false,
            )
            .await
            .expect("create episode")
    }

    async fn file_row_exists(&self, file_id: &str) -> bool {
        self.app()
            .services
            .library
            .media_files
            .get_media_file_by_id(file_id)
            .await
            .expect("read media file row")
            .is_some()
    }

    async fn title_now(&self) -> Option<Title> {
        self.app()
            .services
            .catalog
            .titles
            .get_by_id(&self.title.id)
            .await
            .expect("read title")
    }

    async fn effective_keys(&self) -> Vec<String> {
        self.slots
            .effective_profile_slots_for_titles(std::slice::from_ref(&self.title.id))
            .await
            .expect("read the title's quality profiles")
            .remove(&self.title.id)
            .unwrap_or_default()
            .into_iter()
            .map(|slot| match slot {
                EffectiveProfileSlot::Main => String::new(),
                EffectiveProfileSlot::Added { profile_slot, .. } => profile_slot.as_str().into(),
            })
            .collect()
    }

    async fn own_choice(&self) -> Option<scryer_domain::TitleProfileSlotOverride> {
        self.slots
            .list_title_profile_slot_overrides(&self.title.id)
            .await
            .expect("read the title's own choices")
            .into_iter()
            .find(|choice| choice.profile_slot == added_key())
    }

    async fn arm_enabled(&self, rule_set_id: &str, ack: Option<i64>) {
        super::lifecycle_rules::arm_rule(
            self.app(),
            &self.execution.user,
            rule_set_id,
            LifecycleRuleState::Enabled,
            ack,
        )
        .await;
    }

    async fn handle(&self) -> crate::lifecycle_rules::LifecycleActionHandlingReport {
        self.app()
            .run_every_rule_action_pass_for_tests()
            .await
            .expect("action pass")
    }

    async fn candidate(&self, id: &str) -> LifecycleCandidate {
        self.execution
            .evaluation
            .all_candidates()
            .await
            .into_iter()
            .find(|candidate| candidate.id == id)
            .expect("candidate")
    }

    /// The one accepted dispatch of the candidate's search step.
    async fn search_receipt(
        &self,
        candidate: &LifecycleCandidate,
    ) -> scryer_domain::LifecycleActionJobReceipt {
        let mut receipts = self
            .execution
            .evaluation
            .list_action_job_receipts(&scryer_domain::LifecycleActionStepKey {
                candidate_id: candidate.id.clone(),
                match_generation: candidate.match_generation,
                revision_number: candidate.revision_number,
                step_id: "search".to_string(),
            })
            .await
            .expect("read search receipts");
        assert_eq!(receipts.len(), 1, "{receipts:?}");
        receipts.remove(0)
    }

    /// The search request the candidate's search step dispatched.
    async fn search_request(&self, candidate: &LifecycleCandidate) -> serde_json::Value {
        let receipt = self.search_receipt(candidate).await;
        let evidence: serde_json::Value =
            serde_json::from_str(&receipt.reconciliation_evidence_json).expect("evidence");
        evidence.get("request").cloned().expect("request")
    }

    async fn steps_of(
        &self,
        candidate: &LifecycleCandidate,
    ) -> Vec<scryer_domain::LifecycleActionStepRun> {
        self.execution
            .evaluation
            .list_action_steps(
                &candidate.id,
                candidate.match_generation,
                candidate.revision_number,
            )
            .await
            .expect("read the candidate's steps")
    }
}

fn keys_of(candidates: &[LifecycleCandidate]) -> Vec<String> {
    let mut keys: Vec<String> = candidates
        .iter()
        .map(|candidate| candidate.profile_slot.clone())
        .collect();
    keys.sort();
    keys
}

fn deletion_draft(source: &str) -> crate::lifecycle_rules::LifecycleRuleDraft {
    let mut draft = sequence_draft(deletion_steps());
    with_source(&mut draft, source);
    draft
}

fn heads_draft(
    source: &str,
    heads: &[LifecycleActionHead],
) -> crate::lifecycle_rules::LifecycleRuleDraft {
    crate::lifecycle_rules::LifecycleRuleDraft {
        max_titles_per_run: Some(100),
        name: "Quality profile evaluations".to_string(),
        description: String::new(),
        rego_source: crate::lib_tests::heads_source(source, heads),
        grace_days: 0,
        library_ids: Vec::new(),
    }
}

#[tokio::test]
async fn a_title_with_its_main_profile_alone_is_evaluated_once_without_reading_its_profiles() {
    let fixture = profiles_fixture("Synthetic Lone Harbor", MediaFacet::Movie, None).await;
    let (_, candidates) = arm_and_evaluate_all(
        &fixture.execution,
        heads_draft(
            "match if {\n\tinput.quality_profile.main\n\tinput.quality_profile.evaluation == \"title\"\n}\n",
            &[LifecycleActionHead::Unmonitor],
        ),
    )
    .await;

    assert_eq!(keys_of(&candidates), [""], "{candidates:?}");
    assert_eq!(
        fixture.slots.effective_reads.load(Ordering::SeqCst),
        0,
        "no library adds a quality profile, so no title's profiles are read"
    );
}

#[tokio::test]
async fn the_evaluation_pass_reads_a_chunks_quality_profiles_once() {
    let fixture = profiles_fixture(
        "Synthetic Chunk Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    for name in ["Synthetic Chunk Cove", "Synthetic Chunk Reach"] {
        let title = fixture
            .app()
            .add_title(
                &fixture.execution.user,
                NewTitle {
                    name: name.to_string(),
                    facet: MediaFacet::Movie,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .expect("create title");
        fixture.slots.place_title(&title.id, &title.library_id);
    }
    fixture.slots.effective_reads.store(0, Ordering::SeqCst);
    let (_, candidates) = arm_and_evaluate_all(
        &fixture.execution,
        heads_draft(
            ALWAYS_MATCH,
            &[LifecycleActionHead::Unmonitor, LifecycleActionHead::Search],
        ),
    )
    .await;

    // Three titles, each with a whole-title, a main and an added evaluation.
    assert_eq!(candidates.len(), 9, "{candidates:?}");
    assert_eq!(fixture.slots.effective_reads.load(Ordering::SeqCst), 1);
}

const ALWAYS_MATCH: &str = "match := true\n";

#[tokio::test]
async fn an_added_profiles_delete_removes_its_files_and_switches_it_off() {
    let fixture = profiles_fixture(
        "Synthetic Archive Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (main_path, main_file) = fixture
        .add_file("Archive Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    let (added_path, added_file) = fixture
        .add_file("Archive Harbor/movie - Compact.mkv", added_key(), None)
        .await;

    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, deletion_draft(ADDED_PROFILE_ONLY)).await;
    assert_eq!(keys_of(&candidates), [ADDED_KEY], "{candidates:?}");
    fixture.arm_enabled(&rule_set_id, Some(1)).await;
    let report = fixture.handle().await;

    assert_eq!(report.executed, 1, "{report:?}");
    assert!(!added_path.exists(), "the added profile's file is deleted");
    assert!(!fixture.file_row_exists(&added_file).await);
    assert!(main_path.exists(), "the main profile's file stays on disk");
    assert!(fixture.file_row_exists(&main_file).await);
    let choice = fixture.own_choice().await.expect("the title's own choice");
    assert!(!choice.enabled, "the added profile is switched off");
    assert!(
        fixture.title_now().await.expect("title").monitored,
        "the title stays monitored"
    );
    assert_eq!(
        fixture.effective_keys().await,
        [""],
        "nothing acquires the switched-off profile for the title again"
    );
}

#[tokio::test]
async fn a_delete_title_rule_that_matches_one_profile_alone_deletes_nothing() {
    let fixture = profiles_fixture(
        "Synthetic Partial Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (main_path, _) = fixture
        .add_file("Partial Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    let (added_path, _) = fixture
        .add_file("Partial Harbor/movie - Compact.mkv", added_key(), None)
        .await;
    let source = format!(
        "match if {{\n\tinput.quality_profile.id == {:?}\n}}\n",
        fixture.added_profile
    );

    let (rule_set_id, candidates) = arm_and_evaluate_all(
        &fixture.execution,
        heads_draft(&source, &[LifecycleActionHead::DeleteTitle]),
    )
    .await;
    assert!(candidates.is_empty(), "{candidates:?}");
    fixture.arm_enabled(&rule_set_id, Some(0)).await;
    let report = fixture.handle().await;

    assert_eq!(report.executed, 0, "{report:?}");
    assert!(fixture.title_now().await.is_some());
    assert!(main_path.exists());
    assert!(added_path.exists());
}

#[tokio::test]
async fn a_delete_title_rule_that_matches_the_whole_title_deletes_it_once() {
    let fixture = profiles_fixture(
        "Synthetic Whole Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (main_path, _) = fixture
        .add_file("Whole Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    let (added_path, _) = fixture
        .add_file("Whole Harbor/movie - Compact.mkv", added_key(), None)
        .await;

    let (rule_set_id, candidates) = arm_and_evaluate_all(
        &fixture.execution,
        heads_draft(ALWAYS_MATCH, &[LifecycleActionHead::DeleteTitle]),
    )
    .await;
    assert_eq!(keys_of(&candidates), ["*"], "{candidates:?}");
    fixture.arm_enabled(&rule_set_id, Some(1)).await;
    let report = fixture.handle().await;

    assert_eq!(report.executed, 1, "{report:?}");
    assert!(fixture.title_now().await.is_none(), "the title is deleted");
    assert!(!main_path.exists());
    assert!(!added_path.exists());
}

/// A rule that acts only on whole titles decides a main-only title through its
/// single evaluation. Once the library adds a quality profile, the whole-title
/// evaluation decides instead: the main candidate still in its grace period is
/// canceled, and the whole-title candidate starts a grace period of its own
/// rather than inheriting the main one's.
#[tokio::test]
async fn adding_a_profile_moves_a_whole_title_rule_to_a_fresh_whole_title_candidate() {
    let fixture = profiles_fixture("Synthetic Grace Harbor", MediaFacet::Movie, None).await;
    let (main_path, _) = fixture
        .add_file("Grace Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    let mut draft = heads_draft(ALWAYS_MATCH, &[LifecycleActionHead::DeleteTitle]);
    draft.grace_days = 30;
    let (_, before) = arm_and_evaluate_all(&fixture.execution, draft).await;
    assert_eq!(keys_of(&before), [""], "{before:?}");
    let main = before[0].clone();
    assert_eq!(
        main.state_reason,
        crate::lifecycle_rules::candidate_reason::FIRST_MATCH
    );

    let added_at = Utc::now();
    add_library_profile(
        fixture.app(),
        &fixture.slots,
        &fixture.title,
        &fixture.added_profile,
        ProfileSlotPlacement::SameFolder,
    )
    .await;
    fixture
        .app()
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("evaluation pass");

    let after = fixture.execution.evaluation.all_candidates().await;
    assert_eq!(keys_of(&after), ["", "*"], "{after:?}");
    let canceled = fixture.candidate(&main.id).await;
    assert_eq!(
        canceled.state,
        LifecycleCandidateState::Canceled,
        "{canceled:?}"
    );
    assert_eq!(
        canceled.state_reason,
        crate::lifecycle_rules::candidate_reason::QUALITY_PROFILE_GONE
    );
    let whole = after
        .iter()
        .find(|candidate| candidate.profile_slot == "*")
        .expect("a whole-title candidate");
    assert_ne!(whole.id, main.id);
    assert_eq!(
        whole.state_reason,
        crate::lifecycle_rules::candidate_reason::FIRST_MATCH
    );
    assert!(
        whole.first_matched_at >= added_at,
        "the whole-title candidate's grace starts at its own first match: {whole:?}"
    );
    assert_eq!(
        whole.due_at,
        whole.first_matched_at + chrono::Duration::days(30)
    );
    assert!(whole.due_at > main.due_at);
    assert!(fixture.title_now().await.is_some());
    assert!(main_path.exists(), "nothing is due, so the file stays");
}

/// The shipped expired-request-leases rule deletes whole titles, so a title
/// that keeps files under an added quality profile matches it once, through
/// the whole-title evaluation, and never per quality profile.
#[tokio::test]
async fn the_expired_lease_rule_matches_a_title_with_an_added_profile_once() {
    let mut fixture = profiles_fixture(
        "Synthetic Lapsed Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let claims =
        Arc::new(crate::lib_tests::request_rules_support::InMemoryLifecycleClaimRepo::default());
    fixture.execution.app = fixture
        .execution
        .app
        .with_test_overrides(|builder| builder.with_lifecycle_claim_store(claims.clone()));
    fixture
        .add_file("Lapsed Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    fixture
        .add_file("Lapsed Harbor/movie - Compact.mkv", added_key(), None)
        .await;
    let now = Utc::now();
    claims
        .seed(scryer_domain::LifecycleClaim {
            id: "claim-lapsed".to_string(),
            title_id: fixture.title.id.clone(),
            library_id: fixture.title.library_id.clone(),
            producer: scryer_domain::LifecycleClaimProducer::RequestLease,
            producer_ref: Some("request-lapsed".to_string()),
            kind: scryer_domain::LifecycleClaimKind::RetainUntil,
            state: scryer_domain::LifecycleClaimState::Expired,
            duration_days: Some(30),
            starts_at: None,
            expires_at: None,
            created_by: Some("user-1".to_string()),
            created_at: now,
            updated_at: now,
            released_reason: None,
        })
        .await;
    fixture
        .app()
        .ensure_expired_request_leases_rule()
        .await
        .expect("seed the shipped rule");
    let rules = fixture
        .app()
        .list_lifecycle_rule_set_details(&fixture.execution.user)
        .await
        .expect("list rule sets");
    assert_eq!(rules.len(), 1, "{rules:?}");
    super::lifecycle_rules::open_lifecycle_gates(fixture.app(), false, false).await;
    super::lifecycle_rules::set_rule_state(
        fixture.app(),
        &fixture.execution.user,
        &rules[0].rule_set.id,
        LifecycleRuleState::Enabled,
        Some(0),
    )
    .await;

    let report = fixture
        .app()
        .run_lifecycle_rule_evaluation_job()
        .await
        .expect("evaluation pass");

    assert_eq!(report.candidates_created, 1, "{report:?}");
    let candidates = fixture.execution.evaluation.all_candidates().await;
    assert_eq!(keys_of(&candidates), ["*"], "{candidates:?}");
    assert_eq!(candidates[0].title_id, fixture.title.id);
}

#[tokio::test]
async fn a_main_profile_delete_removes_only_main_files_and_unmonitors() {
    let fixture = profiles_fixture(
        "Synthetic Main Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (main_path, main_file) = fixture
        .add_file("Main Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    let (added_path, added_file) = fixture
        .add_file("Main Harbor/movie - Compact.mkv", added_key(), None)
        .await;

    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, deletion_draft(MAIN_PROFILE_ONLY)).await;
    // A delete declares no whole-title action: the main profile's evaluation
    // unmonitors the title and deletes main's files.
    assert_eq!(keys_of(&candidates), [""], "{candidates:?}");
    fixture.arm_enabled(&rule_set_id, Some(1)).await;
    let report = fixture.handle().await;

    assert_eq!(report.executed, 1, "{report:?}");
    assert!(!main_path.exists(), "the main profile's file is deleted");
    assert!(!fixture.file_row_exists(&main_file).await);
    assert!(
        added_path.exists(),
        "the added profile's file stays on disk"
    );
    assert!(fixture.file_row_exists(&added_file).await);
    assert!(
        !fixture.title_now().await.expect("title").monitored,
        "a main profile delete unmonitors the title"
    );
    assert!(
        fixture.own_choice().await.is_none(),
        "the added profile is left as it was"
    );
}

#[tokio::test]
async fn an_added_profiles_episode_delete_is_refused_with_a_code() {
    let fixture = profiles_fixture(
        "Synthetic Episode Harbor",
        MediaFacet::Series,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let episode = fixture.first_episode().await;
    let (main_path, _) = fixture
        .add_file(
            "Episode Harbor/Season 01/S01E01.mkv",
            ProfileSlot::main(),
            Some(&episode.id),
        )
        .await;
    let (added_path, added_file) = fixture
        .add_file(
            "Episode Harbor/Season 01/S01E01 - Compact.mkv",
            added_key(),
            Some(&episode.id),
        )
        .await;
    let mut draft = deletion_draft(ADDED_PROFILE_ONLY);
    draft.rego_source = crate::lib_tests::episode_heads(&draft.rego_source);

    let (rule_set_id, candidates) = arm_and_evaluate_all(&fixture.execution, draft).await;
    let added: Vec<_> = candidates
        .iter()
        .filter(|candidate| candidate.profile_slot == ADDED_KEY)
        .collect();
    assert_eq!(added.len(), 1, "{candidates:?}");
    assert_eq!(added[0].subject_id, episode.id);
    fixture.arm_enabled(&rule_set_id, Some(1)).await;
    fixture.handle().await;

    let steps = fixture.steps_of(added[0]).await;
    let refused = steps
        .iter()
        .find(|step| step.key.step_id == "unmonitor")
        .expect("the first step ran");
    assert_eq!(
        refused.cause_code.as_deref(),
        Some(crate::error_reasons::lifecycle::QUALITY_PROFILE_PARTIAL_DELETE_UNSUPPORTED),
        "{refused:?}"
    );
    assert!(
        steps.iter().all(|step| step.key.step_id != "delete_files"),
        "{steps:?}"
    );
    assert!(
        added_path.exists(),
        "the added profile's file stays on disk"
    );
    assert!(fixture.file_row_exists(&added_file).await);
    assert!(main_path.exists());
    assert!(fixture.own_choice().await.is_none());
}

async fn assert_cancels_when_the_profile_is_gone(switch_off: bool) {
    let fixture = profiles_fixture(
        "Synthetic Gone Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    fixture
        .add_file("Gone Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    let (added_path, added_file) = fixture
        .add_file("Gone Harbor/movie - Compact.mkv", added_key(), None)
        .await;
    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, deletion_draft(ADDED_PROFILE_ONLY)).await;
    assert_eq!(keys_of(&candidates), [ADDED_KEY], "{candidates:?}");

    if switch_off {
        fixture
            .app()
            .set_title_profile_slot_override(
                &fixture.execution.user,
                &fixture.title.id,
                crate::TitleProfileSlotOverrideInput {
                    profile_slot: ADDED_KEY.to_string(),
                    enabled: false,
                    quality_profile_id: None,
                },
            )
            .await
            .expect("switch the profile off");
    } else {
        fixture
            .slots
            .delete_library_profile_slot(&fixture.title.library_id, &added_key())
            .await
            .expect("remove the profile");
        fixture
            .app()
            .runtime
            .acquisition
            .added_profile_keys
            .invalidate();
    }
    fixture.arm_enabled(&rule_set_id, Some(1)).await;
    let report = fixture.handle().await;

    assert_eq!(report.executed, 0, "{report:?}");
    let candidate = fixture.candidate(&candidates[0].id).await;
    assert_eq!(
        candidate.state,
        LifecycleCandidateState::Canceled,
        "{candidate:?}"
    );
    assert_eq!(
        candidate.state_reason,
        crate::lifecycle_rules::execution_reason::QUALITY_PROFILE_GONE
    );
    assert!(added_path.exists(), "nothing is deleted");
    assert!(fixture.file_row_exists(&added_file).await);
}

#[tokio::test]
async fn execution_cancels_when_the_profile_was_switched_off_after_planning() {
    assert_cancels_when_the_profile_is_gone(true).await;
}

#[tokio::test]
async fn execution_cancels_when_the_profile_was_removed_after_planning() {
    assert_cancels_when_the_profile_is_gone(false).await;
}

#[tokio::test]
async fn a_file_moved_to_another_profile_after_planning_is_kept() {
    let fixture = profiles_fixture(
        "Synthetic Moved Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (moved_path, moved_file) = fixture
        .add_file("Moved Harbor/movie - Compact.mkv", added_key(), None)
        .await;
    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, deletion_draft(ADDED_PROFILE_ONLY)).await;
    assert_eq!(keys_of(&candidates), [ADDED_KEY], "{candidates:?}");

    // The file is refiled under main between planning and execution.
    for file in fixture.execution.media_files.store.lock().await.iter_mut() {
        if file.id == moved_file {
            file.profile_slot = ProfileSlot::main();
        }
    }
    fixture.arm_enabled(&rule_set_id, Some(1)).await;
    fixture.handle().await;

    assert!(
        moved_path.exists(),
        "a file now under main is never deleted"
    );
    assert!(fixture.file_row_exists(&moved_file).await);
}

fn search_step() -> LifecycleActionStep {
    LifecycleActionStep {
        id: "search".to_string(),
        kind: LifecycleActionStepKind::Search,
        parameters: LifecycleActionStepParameters::Search {
            condition: LifecycleSearchCondition::Unconditional,
        },
    }
}

#[tokio::test]
async fn an_added_profiles_search_names_its_profile() {
    let fixture = profiles_fixture(
        "Synthetic Search Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let mut draft = sequence_draft(vec![search_step()]);
    with_source(&mut draft, ADDED_PROFILE_ONLY);
    let (rule_set_id, candidates) = arm_and_evaluate_all(&fixture.execution, draft).await;
    assert_eq!(keys_of(&candidates), [ADDED_KEY], "{candidates:?}");
    fixture.arm_enabled(&rule_set_id, None).await;
    let report = fixture.handle().await;
    assert_eq!(report.executed, 1, "{report:?}");

    let request = fixture.search_request(&candidates[0]).await;
    assert_eq!(
        request,
        serde_json::json!({
            "wanted_kind": "missing",
            "title_id": fixture.title.id,
            "profile_slot": ADDED_KEY,
        })
    );
}

/// Main's search request reads exactly as it did before titles kept more
/// than one quality profile, so its request hash is unchanged, whether or not
/// the title keeps an added profile.
#[tokio::test]
async fn main_searches_keep_their_request_and_its_hash() {
    for placement in [None, Some(ProfileSlotPlacement::SameFolder)] {
        let fixture =
            profiles_fixture("Synthetic Main Search Harbor", MediaFacet::Movie, placement).await;
        let mut draft = sequence_draft(vec![search_step()]);
        with_source(&mut draft, MAIN_PROFILE_ONLY);
        let (rule_set_id, candidates) = arm_and_evaluate_all(&fixture.execution, draft).await;
        assert_eq!(keys_of(&candidates), [""], "{candidates:?}");
        fixture.arm_enabled(&rule_set_id, None).await;
        let report = fixture.handle().await;
        assert_eq!(report.executed, 1, "{report:?}");

        let receipt = fixture.search_receipt(&candidates[0]).await;
        let legacy = format!(
            "{{\"wanted_kind\":\"missing\",\"title_id\":{:?}}}",
            fixture.title.id
        );
        assert_eq!(
            receipt.request_hash,
            blake3::hash(legacy.as_bytes()).to_hex().to_string(),
            "{placement:?}"
        );
        assert_eq!(
            fixture.search_request(&candidates[0]).await,
            serde_json::json!({"wanted_kind": "missing", "title_id": fixture.title.id})
        );
    }
}

fn change_profile_step(target: &str) -> LifecycleActionStep {
    LifecycleActionStep {
        id: "change_quality_profile".to_string(),
        kind: LifecycleActionStepKind::ChangeQualityProfile,
        parameters: LifecycleActionStepParameters::ChangeQualityProfile {
            target_quality_profile_id: target.to_string(),
        },
    }
}

#[tokio::test]
async fn an_added_profiles_change_keeps_its_files_attached() {
    let fixture = profiles_fixture(
        "Synthetic Change Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SecondRoot),
    )
    .await;
    let (added_path, added_file) = fixture
        .add_file("Change Harbor/movie - Compact.mkv", added_key(), None)
        .await;
    let mut draft = sequence_draft(vec![change_profile_step(&fixture.spare_profile)]);
    with_source(&mut draft, ADDED_PROFILE_ONLY);
    let (rule_set_id, candidates) = arm_and_evaluate_all(&fixture.execution, draft).await;
    assert_eq!(keys_of(&candidates), [ADDED_KEY], "{candidates:?}");
    fixture.arm_enabled(&rule_set_id, None).await;
    let report = fixture.handle().await;

    assert_eq!(report.executed, 1, "{report:?}");
    let choice = fixture.own_choice().await.expect("the title's own choice");
    assert!(choice.enabled);
    assert_eq!(
        choice.quality_profile_id.as_deref(),
        Some(fixture.spare_profile.as_str())
    );
    let file = fixture
        .app()
        .services
        .library
        .media_files
        .get_media_file_by_id(&added_file)
        .await
        .expect("read file")
        .expect("the file stays");
    assert_eq!(file.profile_slot, added_key(), "the file keeps its key");
    assert!(added_path.exists());
    assert!(
        !fixture
            .title_now()
            .await
            .expect("title")
            .tags
            .iter()
            .any(|tag| tag.contains(&fixture.spare_profile)),
        "the main profile is not changed"
    );
}

#[tokio::test]
async fn an_added_profiles_change_to_the_main_profile_is_refused() {
    let fixture = profiles_fixture(
        "Synthetic Refuse Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SecondRoot),
    )
    .await;
    let mut draft = sequence_draft(vec![change_profile_step(&fixture.main_profile)]);
    with_source(&mut draft, ADDED_PROFILE_ONLY);
    let (rule_set_id, candidates) = arm_and_evaluate_all(&fixture.execution, draft).await;
    assert_eq!(keys_of(&candidates), [ADDED_KEY], "{candidates:?}");
    fixture.arm_enabled(&rule_set_id, None).await;
    fixture.handle().await;

    let steps = fixture.steps_of(&candidates[0]).await;
    let change = steps
        .iter()
        .find(|step| step.key.step_id == "change_quality_profile")
        .expect("the change ran");
    assert_eq!(
        change.cause_code.as_deref(),
        Some(crate::error_reasons::profile_slots::SAME_AS_MAIN_PROFILE),
        "{change:?}"
    );
    assert!(fixture.own_choice().await.is_none(), "nothing is stored");
    assert_eq!(fixture.effective_keys().await, ["", ADDED_KEY]);
}

#[tokio::test]
async fn preview_shows_one_result_per_evaluation() {
    let fixture = profiles_fixture(
        "Synthetic Preview Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    fixture
        .add_file("Preview Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    fixture
        .add_file("Preview Harbor/movie - Compact.mkv", added_key(), None)
        .await;

    let preview = fixture
        .app()
        .preview_lifecycle_rule(
            &fixture.execution.user,
            LifecyclePreviewRequest {
                source: LifecyclePreviewSource::Inline {
                    library_ids: vec![],
                    rego_source: crate::lib_tests::heads_source(
                        ALWAYS_MATCH,
                        &[LifecycleActionHead::Unmonitor, LifecycleActionHead::Search],
                    ),
                    grace_days: 0,
                },
                selection: LifecyclePreviewSelection::Titles(vec![fixture.title.id.clone()]),
            },
        )
        .await
        .expect("preview");

    let mut rows: Vec<_> = preview
        .titles
        .iter()
        .map(|row| {
            (
                row.evaluation_key.clone(),
                row.whole_title,
                row.quality_profile_main,
                row.quality_profile_id.clone(),
                row.file_count,
            )
        })
        .collect();
    rows.sort();
    assert_eq!(
        rows,
        [
            (
                String::new(),
                false,
                true,
                Some(fixture.main_profile.clone()),
                1
            ),
            (
                "*".to_string(),
                true,
                true,
                Some(fixture.main_profile.clone()),
                2
            ),
            (
                ADDED_KEY.to_string(),
                false,
                false,
                Some(fixture.added_profile.clone()),
                1
            ),
        ]
    );
    let added = preview
        .titles
        .iter()
        .find(|row| row.evaluation_key == ADDED_KEY)
        .expect("added row");
    assert_eq!(
        added.quality_profile_name.as_deref(),
        Some(fixture.added_profile.as_str())
    );
}

/// A title that names no quality profile of its own is described by the one
/// main resolves to, as acquisition resolves it: here the library's default,
/// which overrides the global one. Evaluation, execution and preview agree.
#[tokio::test]
async fn an_inherited_main_profile_is_described_by_the_one_it_resolves_to() {
    let fixture = profiles_fixture(
        "Synthetic Inherit Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    fixture
        .app()
        .services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            Some(fixture.title.library_id.clone()),
            serde_json::to_string(&fixture.spare_profile).expect("profile id json"),
            "test",
            None,
        )
        .await
        .expect("set the library's default profile");
    let resolved = fixture
        .app()
        .resolve_quality_profile_for_title(&fixture.title)
        .await
        .expect("main resolves")
        .id;
    assert_eq!(
        resolved, fixture.spare_profile,
        "acquisition takes the library's default"
    );
    assert!(
        !fixture
            .title
            .tags
            .iter()
            .any(|tag| tag.starts_with(crate::lifecycle_rules::facts::QUALITY_PROFILE_TAG_PREFIX)),
        "the title names no quality profile of its own"
    );
    let (main_path, main_file) = fixture
        .add_file("Inherit Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    let (added_path, added_file) = fixture
        .add_file("Inherit Harbor/movie - Compact.mkv", added_key(), None)
        .await;
    // Deletes the files of the evaluation whose quality profile is the one
    // the library falls back to: main's, never the added profile's.
    let source = format!(
        "match if {{\n\tinput.quality_profile.id == {:?}\n\tinput.quality_profile.name == {:?}\n}}\n",
        resolved, resolved
    );

    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, deletion_draft(&source)).await;
    assert_eq!(keys_of(&candidates), [""], "{candidates:?}");
    fixture.arm_enabled(&rule_set_id, Some(1)).await;
    let report = fixture.handle().await;

    assert_eq!(
        report.executed, 1,
        "execution matches as evaluation did: {report:?}"
    );
    assert!(!main_path.exists(), "main's file is deleted");
    assert!(!fixture.file_row_exists(&main_file).await);
    assert!(
        added_path.exists(),
        "the added profile's file stays on disk"
    );
    assert!(fixture.file_row_exists(&added_file).await);
}

// ── Main's quality profile resolves as acquisition resolves it ─────────────

/// Store `value` (`None` clears it) as the quality profile setting of
/// `scope_id`: a library or a facet, or the global one for `None`.
async fn set_profile_setting(
    fixture: &ProfilesFixture,
    scope_id: Option<&str>,
    value: Option<&str>,
) {
    fixture
        .app()
        .services
        .config
        .settings
        .upsert_setting_json(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            scope_id.map(str::to_string),
            serde_json::to_string(&value).expect("setting json"),
            "test",
            None,
        )
        .await
        .expect("store the quality profile setting");
}

#[tokio::test]
async fn main_resolves_as_acquisition_resolves_it_at_every_level() {
    let fixture = profiles_fixture("Synthetic Resolve Harbor", MediaFacet::Movie, None).await;
    let library = fixture.title.library_id.clone();
    let facet = MediaFacet::Movie.as_str();
    let with_tag = |value: Option<&str>| {
        let mut title = fixture.title.clone();
        title.tags.retain(|tag| {
            !tag.starts_with(crate::lifecycle_rules::facts::QUALITY_PROFILE_TAG_PREFIX)
        });
        if let Some(value) = value {
            title.tags.push(format!(
                "{}{value}",
                crate::lifecycle_rules::facts::QUALITY_PROFILE_TAG_PREFIX
            ));
        }
        title
    };
    // (case, the title's own tag, library, facet, global, what main is)
    #[allow(clippy::type_complexity)]
    let cases: [(
        &str,
        Option<&str>,
        Option<&str>,
        Option<&str>,
        Option<&str>,
        Option<&str>,
    ); 12] = [
        (
            "tag",
            Some("1080p"),
            Some("720p"),
            Some("720p"),
            Some("720p"),
            Some("1080p"),
        ),
        (
            "tag in another case",
            Some("1080P"),
            None,
            None,
            Some("4k"),
            Some("1080p"),
        ),
        (
            "stale tag",
            Some("synthetic-gone"),
            Some("720p"),
            None,
            Some("4k"),
            None,
        ),
        (
            "inherit",
            Some(crate::QUALITY_PROFILE_INHERIT_VALUE),
            Some("720p"),
            None,
            Some("4k"),
            Some("720p"),
        ),
        (
            "library",
            None,
            Some("720p"),
            Some("1080p"),
            Some("4k"),
            Some("720p"),
        ),
        (
            "stale library",
            None,
            Some("synthetic-gone"),
            Some("1080p"),
            Some("4k"),
            None,
        ),
        (
            "facet",
            None,
            None,
            Some("1080p"),
            Some("4k"),
            Some("1080p"),
        ),
        (
            "stale facet",
            None,
            None,
            Some("synthetic-gone"),
            Some("4k"),
            None,
        ),
        ("global", None, None, None, Some("4k"), Some("4k")),
        (
            "stale global",
            None,
            None,
            None,
            Some("synthetic-gone"),
            None,
        ),
        ("nothing configured", None, None, None, None, None),
        (
            "inherit, nothing configured",
            Some(crate::QUALITY_PROFILE_INHERIT_VALUE),
            None,
            None,
            None,
            None,
        ),
    ];
    for (case, tag, library_value, facet_value, global_value, expected) in cases {
        set_profile_setting(&fixture, Some(&library), library_value).await;
        set_profile_setting(&fixture, Some(facet), facet_value).await;
        set_profile_setting(&fixture, None, global_value).await;
        let title = with_tag(tag);

        let acquisition = fixture
            .app()
            .resolve_quality_profile_for_title(&title)
            .await
            .ok()
            .map(|profile| profile.id);
        let lifecycle = fixture
            .app()
            .lifecycle_quality_profiles()
            .await
            .expect("read the quality profiles")
            .main_id_of(&title);
        assert_eq!(acquisition.as_deref(), expected, "acquisition, {case}");
        assert_eq!(lifecycle, acquisition, "lifecycle, {case}");
    }
}

// ── Conflicting actions hold in every evaluation ───────────────────────────

fn raw_draft(rego_source: &str) -> crate::lifecycle_rules::LifecycleRuleDraft {
    crate::lifecycle_rules::LifecycleRuleDraft {
        max_titles_per_run: Some(100),
        name: "Synthetic conflicting rule".to_string(),
        description: String::new(),
        rego_source: rego_source.to_string(),
        grace_days: 0,
        library_ids: Vec::new(),
    }
}

impl ProfilesFixture {
    /// Arm the rule for deletion, acknowledging the candidates it opened.
    async fn arm_destructive(&self, rule_set_id: &str) {
        let live = self
            .execution
            .evaluation
            .all_candidates()
            .await
            .iter()
            .filter(|candidate| !candidate.state.is_terminal())
            .count();
        self.arm_enabled(rule_set_id, Some(i64::try_from(live).expect("count")))
            .await;
    }

    /// Every candidate is held for its conflicting actions, with no step run.
    /// A conflict across levels also records the conflicting subjects.
    async fn assert_every_candidate_held_for_conflict(&self, case: &str, across_levels: bool) {
        let candidates = self.execution.evaluation.all_candidates().await;
        assert!(!candidates.is_empty(), "{case}");
        for held in candidates {
            assert_eq!(
                held.state,
                LifecycleCandidateState::Blocked,
                "{case}: {held:?}"
            );
            assert_eq!(
                held.state_reason,
                crate::lifecycle_rules::execution_reason::ACTIONS_CONFLICT,
                "{case}: {held:?}"
            );
            assert_eq!(
                held.actions_conflict.is_some(),
                across_levels,
                "{case}: {held:?}"
            );
            assert!(self.steps_of(&held).await.is_empty(), "{case}: {held:?}");
        }
    }
}

/// A rule that keeps or moves a title while it deletes the title's files is
/// held whether or not the title keeps an added profile: nothing is deleted
/// and nothing moves.
#[tokio::test]
async fn conflicting_title_actions_hold_whether_or_not_the_title_adds_a_profile() {
    for (head, placement) in [
        ("monitor", None),
        ("monitor", Some(ProfileSlotPlacement::SameFolder)),
        ("move_to_library", None),
        ("move_to_library", Some(ProfileSlotPlacement::SameFolder)),
    ] {
        let case = format!("{head}, {placement:?}");
        let fixture = profiles_fixture("Synthetic Hold Harbor", MediaFacet::Movie, placement).await;
        let library = fixture
            .app()
            .services
            .catalog
            .libraries
            .get_by_id(&fixture.title.library_id)
            .await
            .expect("read the library")
            .expect("the title's library");
        let keep = if head == "monitor" {
            "monitor if input.facts.monitored".to_string()
        } else {
            format!(
                "move_to_library := {} if input.facts.monitored",
                serde_json::to_string(&library.name).expect("library name")
            )
        };
        let (main_path, main_file) = fixture
            .add_file("Hold Harbor/movie.mkv", ProfileSlot::main(), None)
            .await;
        let added = if placement.is_some() {
            Some(
                fixture
                    .add_file("Hold Harbor/movie - Compact.mkv", added_key(), None)
                    .await,
            )
        } else {
            None
        };
        let (rule_set_id, candidates) = arm_and_evaluate_all(
            &fixture.execution,
            raw_draft(&format!(
                "package rules\nimport rego.v1\n\n{keep}\n\ndelete_files if input.facts.monitored\n"
            )),
        )
        .await;
        assert!(!candidates.is_empty(), "{case}");
        fixture.arm_destructive(&rule_set_id).await;
        let report = fixture.handle().await;

        assert_eq!(report.executed, 0, "{case}: {report:?}");
        fixture
            .assert_every_candidate_held_for_conflict(&case, false)
            .await;
        assert!(main_path.exists(), "{case}: main's file stays on disk");
        assert!(fixture.file_row_exists(&main_file).await, "{case}");
        if let Some((added_path, added_file)) = added {
            assert!(added_path.exists(), "{case}: the added file stays on disk");
            assert!(fixture.file_row_exists(&added_file).await, "{case}");
        }
        let title = fixture.title_now().await.expect("title");
        assert_eq!(title.library_id, fixture.title.library_id, "{case}");
        assert!(title.monitored, "{case}");
    }
}

/// A rule that monitors a series while it deletes the files of one of its
/// seasons is held when the series keeps an added profile, as it is when it
/// does not.
#[tokio::test]
async fn a_title_monitor_and_a_season_delete_hold_when_the_title_adds_a_profile() {
    for placement in [None, Some(ProfileSlotPlacement::SameFolder)] {
        let case = format!("{placement:?}");
        let fixture =
            profiles_fixture("Synthetic Season Hold", MediaFacet::Series, placement).await;
        let episode = fixture.first_episode().await;
        let (main_path, main_file) = fixture
            .add_file(
                "Season Hold/Season 01/S01E01.mkv",
                ProfileSlot::main(),
                Some(&episode.id),
            )
            .await;
        let added = if placement.is_some() {
            Some(
                fixture
                    .add_file(
                        "Season Hold/Season 01/S01E01 - Compact.mkv",
                        added_key(),
                        Some(&episode.id),
                    )
                    .await,
            )
        } else {
            None
        };
        let (rule_set_id, candidates) = arm_and_evaluate_all(
            &fixture.execution,
            raw_draft(
                "package rules\nimport rego.v1\n\n\
                 monitor if input.facts.monitored\n\n\
                 delete_season_files if input.subject.season_number == 1\n",
            ),
        )
        .await;
        assert!(!candidates.is_empty(), "{case}");
        fixture.arm_destructive(&rule_set_id).await;
        let report = fixture.handle().await;

        assert_eq!(report.executed, 0, "{case}: {report:?}");
        fixture
            .assert_every_candidate_held_for_conflict(&case, true)
            .await;
        assert!(main_path.exists(), "{case}: main's file stays on disk");
        assert!(fixture.file_row_exists(&main_file).await, "{case}");
        if let Some((added_path, added_file)) = added {
            assert!(added_path.exists(), "{case}: the added file stays on disk");
            assert!(fixture.file_row_exists(&added_file).await, "{case}");
        }
    }
}

/// Actions that do not conflict still run on a title with an added profile:
/// the title is unmonitored and main's file deleted, the added file kept.
#[tokio::test]
async fn non_conflicting_title_and_profile_actions_still_run() {
    let fixture = profiles_fixture(
        "Synthetic Free Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (main_path, main_file) = fixture
        .add_file("Free Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    let (added_path, added_file) = fixture
        .add_file("Free Harbor/movie - Compact.mkv", added_key(), None)
        .await;
    let (rule_set_id, candidates) = arm_and_evaluate_all(
        &fixture.execution,
        raw_draft(
            "package rules\nimport rego.v1\n\n\
             unmonitor if input.facts.monitored\n\n\
             delete_files if input.quality_profile.main\n",
        ),
    )
    .await;
    assert!(!candidates.is_empty());
    fixture.arm_destructive(&rule_set_id).await;
    let report = fixture.handle().await;

    assert!(report.executed >= 1, "{report:?}");
    assert_eq!(report.held, 0, "{report:?}");
    assert!(!main_path.exists(), "main's file is deleted");
    assert!(!fixture.file_row_exists(&main_file).await);
    assert!(added_path.exists(), "the added file stays on disk");
    assert!(fixture.file_row_exists(&added_file).await);
    assert!(
        !fixture.title_now().await.expect("title").monitored,
        "the title is unmonitored"
    );
}

// ── Whole-title actions run once as profiles come and go ───────────────────

impl ProfilesFixture {
    async fn evaluate(&self) {
        self.app()
            .run_lifecycle_rule_evaluation_job()
            .await
            .expect("evaluate again");
    }

    async fn remove_added_profile(&self) {
        self.slots
            .delete_library_profile_slot(&self.title.library_id, &added_key())
            .await
            .expect("remove the profile");
        self.app()
            .runtime
            .acquisition
            .added_profile_keys
            .invalidate();
    }

    /// How many times an unmonitor step ran, and the live candidates' keys.
    async fn unmonitor_runs_and_live_keys(&self) -> (usize, Vec<String>) {
        let runs = self
            .execution
            .evaluation
            .action_steps_with_id("unmonitor")
            .await
            .into_iter()
            .filter(|run| run.state.is_completion_success())
            .count();
        let live: Vec<LifecycleCandidate> = self
            .execution
            .evaluation
            .all_candidates()
            .await
            .into_iter()
            .filter(|candidate| !candidate.state.is_terminal())
            .collect();
        (runs, keys_of(&live))
    }
}

/// A whole-title action that ran while the title kept its main profile alone
/// does not run again once the library adds a profile, nor once it removes
/// that profile again.
#[tokio::test]
async fn a_whole_title_action_runs_once_as_a_profile_is_added_and_removed() {
    let fixture = profiles_fixture("Synthetic Once Harbor", MediaFacet::Movie, None).await;
    let (rule_set_id, candidates) = arm_and_evaluate_all(
        &fixture.execution,
        heads_draft(ALWAYS_MATCH, &[LifecycleActionHead::Unmonitor]),
    )
    .await;
    assert_eq!(keys_of(&candidates), [""], "{candidates:?}");
    fixture.arm_enabled(&rule_set_id, None).await;
    let report = fixture.handle().await;
    assert_eq!(report.executed, 1, "{report:?}");
    assert_eq!(fixture.unmonitor_runs_and_live_keys().await, (1, vec![]));

    // The library adds a profile: the whole-title evaluation finds the
    // action already run.
    add_library_profile(
        fixture.app(),
        &fixture.slots,
        &fixture.title,
        &fixture.added_profile,
        ProfileSlotPlacement::SameFolder,
    )
    .await;
    fixture.evaluate().await;
    fixture.handle().await;
    assert_eq!(
        fixture.unmonitor_runs_and_live_keys().await,
        (1, vec![]),
        "after the profile is added"
    );

    // The library removes it again: main's evaluation still finds it run.
    fixture.remove_added_profile().await;
    fixture.evaluate().await;
    fixture.handle().await;
    assert_eq!(
        fixture.unmonitor_runs_and_live_keys().await,
        (1, vec![]),
        "after the profile is removed"
    );
}

/// The same, for a rule that also deletes files under a condition no
/// evaluation meets, so main's evaluation decides more heads than it acts on.
#[tokio::test]
async fn a_whole_title_action_beside_an_unmet_delete_runs_once_as_a_profile_comes_and_goes() {
    let fixture = profiles_fixture("Synthetic Once Cove", MediaFacet::Movie, None).await;
    let (rule_set_id, candidates) = arm_and_evaluate_all(
        &fixture.execution,
        raw_draft(
            "package rules\nimport rego.v1\n\n\
             unmonitor := true\n\n\
             delete_files if input.quality_profile.id == \"synthetic-absent\"\n",
        ),
    )
    .await;
    assert_eq!(keys_of(&candidates), [""], "{candidates:?}");
    fixture.arm_destructive(&rule_set_id).await;
    let report = fixture.handle().await;
    assert_eq!(report.executed, 1, "{report:?}");
    assert_eq!(fixture.unmonitor_runs_and_live_keys().await, (1, vec![]));

    add_library_profile(
        fixture.app(),
        &fixture.slots,
        &fixture.title,
        &fixture.added_profile,
        ProfileSlotPlacement::SameFolder,
    )
    .await;
    fixture.evaluate().await;
    fixture.handle().await;
    assert_eq!(
        fixture.unmonitor_runs_and_live_keys().await,
        (1, vec![]),
        "after the profile is added"
    );

    fixture.remove_added_profile().await;
    fixture.evaluate().await;
    fixture.handle().await;
    assert_eq!(
        fixture.unmonitor_runs_and_live_keys().await,
        (1, vec![]),
        "after the profile is removed"
    );
}

// ── A switched-off profile's candidate of an earlier revision closes ───────

#[tokio::test]
async fn a_switched_off_profiles_candidate_closes_once_the_rule_is_edited() {
    use crate::ports::LifecycleCandidateRepository;
    let fixture = profiles_fixture(
        "Synthetic Revised Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    fixture
        .add_file("Revised Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    fixture
        .add_file("Revised Harbor/movie - Compact.mkv", added_key(), None)
        .await;
    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, deletion_draft(ADDED_PROFILE_ONLY)).await;
    assert_eq!(keys_of(&candidates), [ADDED_KEY], "{candidates:?}");
    fixture.arm_enabled(&rule_set_id, Some(1)).await;
    let report = fixture.handle().await;
    assert_eq!(report.executed, 1, "{report:?}");
    assert!(
        !fixture.own_choice().await.expect("own choice").enabled,
        "the profile's own step switched it off"
    );

    // The candidate is left live after its switch-off step, as a sequence
    // stopped part-way leaves it.
    let finished = fixture.candidate(&candidates[0].id).await;
    assert!(
        fixture
            .execution
            .evaluation
            .transition_candidate_state(
                &finished.id,
                LifecycleCandidateState::Blocked,
                "synthetic_stop",
                std::slice::from_ref(&finished.state),
                Utc::now(),
            )
            .await
            .expect("leave the candidate live")
    );

    // Under the same revision, its own execution still owns it.
    fixture.evaluate().await;
    assert_eq!(
        fixture.candidate(&finished.id).await.state,
        LifecycleCandidateState::Blocked
    );

    // Once the rule is edited, nothing can run it any more: it closes.
    let detail = fixture
        .app()
        .get_lifecycle_rule_set(&fixture.execution.user, &rule_set_id)
        .await
        .expect("read the rule")
        .expect("the rule");
    fixture
        .app()
        .update_lifecycle_rule_source(
            &fixture.execution.user,
            &rule_set_id,
            crate::lifecycle_rules::LifecycleSourceDraft {
                rego_source: format!("{}\n# edited\n", detail.revision.rego_source),
                grace_days: 0,
                max_titles_per_run: None,
            },
        )
        .await
        .expect("edit the rule");
    fixture.evaluate().await;
    let closed = fixture.candidate(&finished.id).await;
    assert_eq!(
        closed.state,
        LifecycleCandidateState::Canceled,
        "{closed:?}"
    );
    assert_eq!(
        closed.state_reason,
        crate::lifecycle_rules::execution_reason::QUALITY_PROFILE_GONE
    );
}

// ── The whole title's verdict holds every quality profile's ────────────────

/// Monitors a title with at least `files` files while it deletes main's
/// files: the whole title's view and main's differ in how many files they see.
fn monitor_beside_main_delete(files: usize) -> crate::lifecycle_rules::LifecycleRuleDraft {
    raw_draft(&format!(
        "package rules\nimport rego.v1\n\n\
         monitor if input.facts.file_count >= {files}\n\n\
         delete_files if input.quality_profile.main\n"
    ))
}

/// Deletes main's files when the storage their root is on is known.
const MAIN_DELETE_ON_KNOWN_STORAGE: &str = "package rules\nimport rego.v1\n\n\
     delete_files if {\n\tinput.quality_profile.main\n\
     \tsome root in input.facts.storage_roots\n\troot.available_bytes >= 0\n}\n";

impl ProfilesFixture {
    /// A second root of the library, with an added profile's file on it.
    async fn add_file_on_second_root(&self) -> (PathBuf, String) {
        let other = self.root.with_file_name("other-root");
        std::fs::create_dir_all(other.join("Harbor")).expect("create the second root");
        update_default_library_roots(
            self.app(),
            &self.execution.user,
            self.title.facet.clone(),
            vec![
                build_root_folder_entry(&self.root, true),
                build_root_folder_entry(&other, false),
            ],
        )
        .await
        .expect("save the second root");
        let path = other.join("Harbor/movie - Compact.mkv");
        std::fs::write(&path, b"video").expect("write the added file");
        let file_id = self
            .app()
            .services
            .library
            .media_files
            .insert_media_file(&InsertMediaFileInput {
                title_id: self.title.id.clone(),
                file_path: path.to_string_lossy().to_string(),
                size_bytes: 5,
                role: MediaFileRole::Primary,
                profile_slot: added_key(),
                ..Default::default()
            })
            .await
            .expect("insert the added file");
        (path, file_id)
    }

    /// The live candidates stored under `key`.
    async fn live_under(&self, key: &str) -> Vec<LifecycleCandidate> {
        self.execution
            .evaluation
            .all_candidates()
            .await
            .into_iter()
            .filter(|candidate| candidate.profile_slot == key && !candidate.state.is_terminal())
            .collect()
    }
}

/// A capacity probe that reads the second root as unknown while `unknown`
/// is set, and every other root as known.
fn second_root_probe(
    unknown: Arc<std::sync::atomic::AtomicBool>,
) -> crate::lifecycle_rules::storage::TestCapacityProbe {
    Arc::new(move |path: &str| {
        (!(path.contains("other-root") && unknown.load(Ordering::SeqCst))).then_some(
            crate::helpers::FilesystemSpace {
                total_bytes: 1_000,
                available_bytes: 900,
            },
        )
    })
}

/// The whole title decides conflicting actions only because it sees the
/// added profile's file too: main's delete holds and deletes nothing.
#[tokio::test]
async fn main_delete_holds_while_the_whole_title_decides_a_conflict() {
    let fixture = profiles_fixture(
        "Synthetic Split Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (main_path, main_file) = fixture
        .add_file("Split Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    fixture
        .add_file("Split Harbor/movie - Compact.mkv", added_key(), None)
        .await;
    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, monitor_beside_main_delete(2)).await;
    assert_eq!(keys_of(&candidates), ["", "*"], "{candidates:?}");
    let main = fixture.live_under("").await;
    assert!(
        main[0].actions_conflict.is_some(),
        "main's candidate is marked at evaluation: {main:?}"
    );
    fixture.arm_destructive(&rule_set_id).await;
    let report = fixture.handle().await;

    assert_eq!(report.executed, 0, "{report:?}");
    // The whole title's own actions hold it; main's carries the marker.
    for held in fixture.execution.evaluation.all_candidates().await {
        assert_eq!(held.state, LifecycleCandidateState::Blocked, "{held:?}");
        assert_eq!(
            held.state_reason,
            crate::lifecycle_rules::execution_reason::ACTIONS_CONFLICT,
            "{held:?}"
        );
        assert_eq!(
            held.actions_conflict.is_some(),
            held.profile_slot.is_empty(),
            "{held:?}"
        );
        assert!(fixture.steps_of(&held).await.is_empty(), "{held:?}");
    }
    assert!(main_path.exists(), "main's file stays on disk");
    assert!(fixture.file_row_exists(&main_file).await);
}

/// The same conflict appearing only after planning holds at execution.
#[tokio::test]
async fn main_delete_holds_when_the_whole_title_conflicts_at_execution() {
    let fixture = profiles_fixture(
        "Synthetic Late Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (main_path, main_file) = fixture
        .add_file("Late Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    fixture
        .add_file("Late Harbor/movie - Compact.mkv", added_key(), None)
        .await;
    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, monitor_beside_main_delete(3)).await;
    assert_eq!(keys_of(&candidates), [""], "{candidates:?}");
    fixture.arm_destructive(&rule_set_id).await;
    // The whole title now has a third file; main still has one.
    fixture
        .add_file("Late Harbor/movie - Compact Extra.mkv", added_key(), None)
        .await;
    let report = fixture.handle().await;

    assert_eq!(report.executed, 0, "{report:?}");
    let held = fixture.candidate(&candidates[0].id).await;
    assert_eq!(held.state, LifecycleCandidateState::Blocked, "{held:?}");
    assert_eq!(
        held.state_reason,
        crate::lifecycle_rules::execution_reason::ACTIONS_CONFLICT
    );
    assert!(fixture.steps_of(&held).await.is_empty(), "{held:?}");
    assert!(main_path.exists(), "main's file stays on disk");
    assert!(fixture.file_row_exists(&main_file).await);
}

/// A title head only the whole title decides pairs with main's season
/// delete: the season's delete holds and deletes nothing.
#[tokio::test]
async fn main_season_delete_holds_against_a_title_head_only_the_whole_title_decides() {
    let fixture = profiles_fixture(
        "Synthetic Split Season",
        MediaFacet::Series,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let episode = fixture.first_episode().await;
    let (main_path, main_file) = fixture
        .add_file(
            "Split Season/Season 01/S01E01.mkv",
            ProfileSlot::main(),
            Some(&episode.id),
        )
        .await;
    fixture
        .add_file(
            "Split Season/Season 01/S01E01 - Compact.mkv",
            added_key(),
            Some(&episode.id),
        )
        .await;
    let (rule_set_id, candidates) = arm_and_evaluate_all(
        &fixture.execution,
        raw_draft(
            "package rules\nimport rego.v1\n\n\
             monitor if input.facts.file_count >= 2\n\n\
             delete_season_files if {\n\tinput.quality_profile.main\n\
             \tinput.subject.season_number == 1\n}\n",
        ),
    )
    .await;
    assert_eq!(keys_of(&candidates), ["", "*"], "{candidates:?}");
    fixture.arm_destructive(&rule_set_id).await;
    let report = fixture.handle().await;

    assert_eq!(report.executed, 0, "{report:?}");
    fixture
        .assert_every_candidate_held_for_conflict("title head beside a season delete", true)
        .await;
    assert!(main_path.exists(), "main's file stays on disk");
    assert!(fixture.file_row_exists(&main_file).await);
}

/// The whole title is unknown because a root only the added profile's file
/// is on has no capacity figure: main's delete is not planned.
#[tokio::test]
async fn main_delete_holds_while_the_whole_title_is_unknown() {
    let fixture = profiles_fixture(
        "Synthetic Unknown Harbor",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (main_path, main_file) = fixture
        .add_file("Unknown Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    fixture.add_file_on_second_root().await;
    let unknown = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let _probe =
        crate::lifecycle_rules::storage::install_lifecycle_storage_capacity_probe_for_test(
            second_root_probe(unknown),
        )
        .await;
    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, raw_draft(MAIN_DELETE_ON_KNOWN_STORAGE)).await;
    assert!(candidates.is_empty(), "{candidates:?}");
    fixture.arm_destructive(&rule_set_id).await;
    let report = fixture.handle().await;

    assert_eq!(report.executed, 0, "{report:?}");
    assert!(main_path.exists(), "main's file stays on disk");
    assert!(fixture.file_row_exists(&main_file).await);
}

/// The whole title turning unknown after planning holds main's delete at
/// execution; once it is known again the delete runs.
#[tokio::test]
async fn main_delete_holds_when_the_whole_title_is_unknown_at_execution() {
    let fixture = profiles_fixture(
        "Synthetic Unknown Cove",
        MediaFacet::Movie,
        Some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (main_path, main_file) = fixture
        .add_file("Unknown Cove/movie.mkv", ProfileSlot::main(), None)
        .await;
    let (added_path, added_file) = fixture.add_file_on_second_root().await;
    let unknown = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let _probe =
        crate::lifecycle_rules::storage::install_lifecycle_storage_capacity_probe_for_test(
            second_root_probe(unknown.clone()),
        )
        .await;
    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, raw_draft(MAIN_DELETE_ON_KNOWN_STORAGE)).await;
    assert_eq!(keys_of(&candidates), [""], "{candidates:?}");
    fixture.arm_destructive(&rule_set_id).await;
    unknown.store(true, Ordering::SeqCst);
    let report = fixture.handle().await;

    assert_eq!(report.executed, 0, "{report:?}");
    let held = fixture.candidate(&candidates[0].id).await;
    assert_eq!(held.state, LifecycleCandidateState::Blocked, "{held:?}");
    assert_eq!(
        held.state_reason,
        crate::lifecycle_rules::execution_reason::UNKNOWN_AT_EXECUTION
    );
    assert!(main_path.exists(), "main's file stays on disk");
    assert!(fixture.file_row_exists(&main_file).await);

    // Known again: the delete that does not conflict runs, main's file alone.
    unknown.store(false, Ordering::SeqCst);
    fixture.evaluate().await;
    fixture.handle().await;
    assert!(!main_path.exists(), "main's file is deleted");
    assert!(added_path.exists(), "the added file stays on disk");
    assert!(fixture.file_row_exists(&added_file).await);
}

// ── Finished steps belong to the evaluation that decides them ──────────────

/// One step of a title's history.
#[derive(Clone, Copy)]
enum History {
    /// The library adds a quality profile.
    AddProfile,
    /// The library removes it again.
    RemoveProfile,
    /// A file is filed under main, or under the added profile (`true`).
    File(&'static str, bool),
    /// A file's row goes away.
    Drop(&'static str),
    /// The rule is evaluated and its actions run.
    Pass,
}

/// How many times `step` ran over `history` for a rule from `source`. With
/// `split`, the history is the title's as written; without it the title
/// stays main-only, every file is main's and the profile never comes, so
/// the rule's whole-title conditions see the same files at every pass.
async fn step_runs_over_history(
    name: &str,
    source: &str,
    destructive: bool,
    history: &[History],
    split: bool,
    step: &str,
) -> usize {
    step_runs_and_completion_reads(name, source, destructive, history, split, step, false)
        .await
        .0
}

/// [`step_runs_over_history`], with how many single-subject reads of
/// finished steps the passes made, and with the chunk's read of them
/// failing when `fail_chunk_reads` is set.
async fn step_runs_and_completion_reads(
    name: &str,
    source: &str,
    destructive: bool,
    history: &[History],
    split: bool,
    step: &str,
    fail_chunk_reads: bool,
) -> (usize, usize) {
    let fixture = profiles_fixture(name, MediaFacet::Movie, None).await;
    fixture
        .execution
        .evaluation
        .fail_subject_completion_lists
        .store(fail_chunk_reads, std::sync::atomic::Ordering::SeqCst);
    // A transcode step queues with the profile its rule names.
    if step.starts_with("transcode_") {
        fixture
            .app()
            .create_transcode_profile(
                &fixture.execution.user,
                crate::transcode_profiles::tests::simple_draft(TRANSCODE_PROFILE),
            )
            .await
            .expect("transcode profile");
    }
    let mut files: std::collections::HashMap<&str, String> = std::collections::HashMap::new();
    let mut rule_set_id: Option<String> = None;
    for entry in history {
        match *entry {
            History::AddProfile if split => {
                add_library_profile(
                    fixture.app(),
                    &fixture.slots,
                    &fixture.title,
                    &fixture.added_profile,
                    ProfileSlotPlacement::SameFolder,
                )
                .await;
            }
            History::RemoveProfile if split => fixture.remove_added_profile().await,
            History::AddProfile | History::RemoveProfile => {}
            History::File(file, added) => {
                let profile = if added && split {
                    added_key()
                } else {
                    ProfileSlot::main()
                };
                let (_, id) = fixture
                    .add_file(&format!("History Harbor/{file}.mkv"), profile, None)
                    .await;
                files.insert(file, id);
            }
            History::Drop(file) => {
                fixture
                    .app()
                    .services
                    .library
                    .media_files
                    .delete_media_file(&files.remove(file).expect("a filed file"))
                    .await
                    .expect("drop the file row");
            }
            History::Pass => {
                if rule_set_id.is_none() {
                    let (id, _) = arm_and_evaluate_all(&fixture.execution, raw_draft(source)).await;
                    if destructive {
                        fixture.arm_destructive(&id).await;
                    } else {
                        fixture.arm_enabled(&id, None).await;
                    }
                    rule_set_id = Some(id);
                } else {
                    fixture.evaluate().await;
                }
                fixture.handle().await;
            }
        }
    }
    (
        fixture
            .execution
            .evaluation
            .action_steps_with_id(step)
            .await
            .len(),
        fixture
            .execution
            .evaluation
            .single_subject_completion_reads
            .load(std::sync::atomic::Ordering::SeqCst),
    )
}

/// `step` runs as often on the title that adds a profile as on the same
/// history kept main-only, and that is `expected` times.
async fn assert_runs_as_main_only(
    name: &str,
    source: &str,
    destructive: bool,
    history: &[History],
    step: &str,
    expected: usize,
) {
    let main_only = step_runs_over_history(name, source, destructive, history, false, step).await;
    let split = step_runs_over_history(name, source, destructive, history, true, step).await;
    assert_eq!(main_only, expected, "main-only");
    assert_eq!(split, expected, "with an added profile");
}

/// Main's evaluation confirming that none of its own actions hold leaves
/// the whole-title step the title ran while main-only finished.
#[tokio::test]
async fn mains_no_match_keeps_a_whole_title_step_finished() {
    use History::*;
    assert_runs_as_main_only(
        "Synthetic Kept Harbor",
        "package rules\nimport rego.v1\n\n\
         unmonitor if input.facts.file_count >= 1\n\n\
         delete_files if input.quality_profile.id == \"synthetic-absent\"\n",
        true,
        &[
            File("a", false),
            Pass,
            AddProfile,
            File("c", true),
            Drop("a"),
            Pass,
            Pass,
        ],
        "unmonitor",
        1,
    )
    .await;
}

/// A whole-title step the title ran while main-only runs again once the
/// whole title stops matching and matches again.
#[tokio::test]
async fn the_whole_title_no_match_ends_a_step_finished_while_main_only() {
    use History::*;
    assert_runs_as_main_only(
        "Synthetic Ended Harbor",
        "package rules\nimport rego.v1\n\n\
         unmonitor if input.facts.file_count >= 2\n",
        false,
        &[
            File("a", false),
            File("b", false),
            Pass,
            AddProfile,
            Drop("b"),
            Pass,
            File("c", true),
            Pass,
            Pass,
        ],
        "unmonitor",
        2,
    )
    .await;
}

/// The finished steps each evaluation owns are read once per chunk, and a
/// chunk whose read fails reads each subject's own with the same outcome.
#[tokio::test]
async fn finished_steps_are_read_by_chunk_and_fall_back_per_subject() {
    use History::*;
    let source = "package rules\nimport rego.v1\n\n\
                  unmonitor if input.facts.file_count >= 2\n";
    let history = [
        File("a", false),
        File("b", false),
        Pass,
        AddProfile,
        Drop("b"),
        Pass,
        File("c", true),
        Pass,
        Pass,
    ];
    let (runs, reads) = step_runs_and_completion_reads(
        "Synthetic Chunked Harbor",
        source,
        false,
        &history,
        true,
        "unmonitor",
        false,
    )
    .await;
    assert_eq!((runs, reads), (2, 0));
    let (runs, reads) = step_runs_and_completion_reads(
        "Synthetic Fallback Harbor",
        source,
        false,
        &history,
        true,
        "unmonitor",
        true,
    )
    .await;
    assert_eq!(runs, 2);
    assert!(reads >= 1, "each subject read its own: {reads}");
}

/// A whole-title match left with only per-profile actions ends the
/// whole-title step it finished, so the step runs again when it holds again.
#[tokio::test]
async fn a_whole_title_match_without_its_own_actions_ends_its_finished_step() {
    use History::*;
    assert_runs_as_main_only(
        "Synthetic Narrowed Harbor",
        "package rules\nimport rego.v1\n\n\
         unmonitor if input.facts.file_count >= 2\n\n\
         search if {\n\tinput.quality_profile.evaluation == \"title\"\n\tinput.facts.file_count < 2\n}\n",
        false,
        &[
            AddProfile,
            File("a", false),
            File("c", true),
            Pass,
            Drop("c"),
            Pass,
            File("d", true),
            Pass,
            Pass,
        ],
        "unmonitor",
        2,
    )
    .await;
}

/// The transcode profile the transcode rules below name.
const TRANSCODE_PROFILE: &str = "Synthetic Compact";

/// Main's finished transcode is released when main's evaluation confirms
/// it no longer holds, so it runs again when it holds again, as it does on
/// a main-only title.
#[tokio::test]
async fn mains_finished_transcode_runs_again_after_a_confirmed_non_match() {
    use History::*;
    assert_runs_as_main_only(
        "Synthetic Encoded Harbor",
        &format!(
            "package rules\nimport rego.v1\n\n\
             transcode_keep := \"{TRANSCODE_PROFILE}\" if {{\n\tinput.quality_profile.main\n\tinput.facts.file_count >= 1\n}}\n"
        ),
        false,
        &[
            AddProfile,
            File("a", false),
            File("c", true),
            Pass,
            Drop("a"),
            Drop("c"),
            Pass,
            File("d", false),
            Pass,
            Pass,
        ],
        "transcode_keep",
        2,
    )
    .await;
}

/// Main's per-profile step that stopped holding while the title kept an
/// added profile runs again once the title is main-only and it holds again.
#[tokio::test]
async fn a_per_profile_step_that_stopped_holding_runs_again_once_main_only() {
    use History::*;
    let source = "package rules\nimport rego.v1\n\n\
         unmonitor if input.facts.file_count >= 1\n\n\
         search if {\n\tinput.quality_profile.main\n\tinput.facts.file_count >= 2\n}\n";
    let split = step_runs_over_history(
        "Synthetic Returned Harbor",
        source,
        false,
        &[
            AddProfile,
            File("a", false),
            File("b", false),
            File("c", true),
            Pass,
            Drop("b"),
            Pass,
            Drop("c"),
            RemoveProfile,
            File("d", false),
            Pass,
            Pass,
        ],
        true,
        "search",
    )
    .await;
    // Kept main-only, the search stops holding once two of the three files
    // go and holds again with the third.
    let main_only = step_runs_over_history(
        "Synthetic Returned Harbor",
        source,
        false,
        &[
            File("a", false),
            File("b", false),
            File("c", false),
            Pass,
            Drop("b"),
            Drop("c"),
            Pass,
            File("d", false),
            Pass,
            Pass,
        ],
        false,
        "search",
    )
    .await;
    assert_eq!(main_only, 2, "main-only");
    assert_eq!(split, 2, "with an added profile");
}

// ── The whole title is judged as it was before a profile's delete ──────────

/// Deletes main's files, and the title once it is unmonitored and still
/// has a file.
const MAIN_DELETE_THEN_TITLE: &str = "package rules\nimport rego.v1\n\n\
     delete_files if input.quality_profile.main\n\n\
     delete_title if {\n\tnot input.facts.monitored\n\tinput.facts.file_count >= 1\n}\n";

impl ProfilesFixture {
    async fn set_monitored(&self, monitored: bool) {
        self.app()
            .set_title_monitored(&self.execution.user, &self.title.id, monitored)
            .await
            .expect("set the title's monitoring");
    }

    /// Leave `candidate`'s delete between its steps: held, with its
    /// unmonitor finished and the title unmonitored by it.
    async fn hold_between_unmonitor_and_delete(&self, candidate: &LifecycleCandidate) {
        assert!(
            self.execution
                .evaluation
                .transition_candidate_state(
                    &candidate.id,
                    LifecycleCandidateState::Blocked,
                    "synthetic_hold_between_steps",
                    &[candidate.state],
                    chrono::Utc::now(),
                )
                .await
                .expect("hold the candidate between its steps")
        );
        self.set_monitored(false).await;
        crate::lib_tests::lifecycle_sequence_deletion::persist_succeeded_step_with_before(
            &self.execution,
            candidate,
            &crate::lifecycle_rules::action_execution::declared_candidate_sequence(
                candidate,
                &Default::default(),
            )
            .expect("the candidate's own sequence"),
            LifecycleActionStepKind::Unmonitor,
            serde_json::json!({
                "schema_version": 1,
                "facts_monitored": true,
                "monitoring_changed": true,
            }),
        )
        .await;
    }
}

/// Main's delete held between its unmonitor and its delete, then resumed:
/// the title stays and main's file goes, with or without an added profile.
async fn main_delete_held_between_steps_keeps_the_title(name: &str, split: bool) {
    let fixture = profiles_fixture(
        name,
        MediaFacet::Movie,
        split.then_some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (main_path, main_file) = fixture
        .add_file("Between Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, raw_draft(MAIN_DELETE_THEN_TITLE)).await;
    assert_eq!(keys_of(&candidates), [""], "{candidates:?}");
    fixture
        .hold_between_unmonitor_and_delete(&candidates[0])
        .await;

    // The whole title reads the title as it was before main's delete began.
    fixture.evaluate().await;
    assert!(
        fixture.live_under("*").await.is_empty(),
        "no whole-title delete is opened on main's half-finished delete"
    );

    fixture.arm_destructive(&rule_set_id).await;
    fixture.handle().await;
    fixture.evaluate().await;
    fixture.handle().await;

    assert!(fixture.title_now().await.is_some(), "the title stays");
    assert!(!main_path.exists(), "main's delete finishes");
    assert!(!fixture.file_row_exists(&main_file).await);
}

#[tokio::test]
async fn main_delete_held_between_steps_keeps_a_main_only_title() {
    main_delete_held_between_steps_keeps_the_title("Synthetic Between Lone", false).await;
}

#[tokio::test]
async fn main_delete_held_between_steps_keeps_a_title_with_an_added_profile() {
    main_delete_held_between_steps_keeps_the_title("Synthetic Between Split", true).await;
}

/// The whole title's delete was planned while the title was unmonitored
/// from outside. It is monitored again, then main's delete begins and holds
/// between its steps. The whole title's delete, run first, reads the title
/// as it was before main's delete: monitored, so it does not run. A
/// main-only title's single candidate holds on its changed actions.
async fn a_title_delete_planned_before_mains_delete_holds(name: &str, split: bool) {
    let fixture = profiles_fixture(
        name,
        MediaFacet::Movie,
        split.then_some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let (main_path, main_file) = fixture
        .add_file("Planned Harbor/movie.mkv", ProfileSlot::main(), None)
        .await;
    fixture.set_monitored(false).await;
    let (rule_set_id, candidates) =
        arm_and_evaluate_all(&fixture.execution, raw_draft(MAIN_DELETE_THEN_TITLE)).await;
    fixture.set_monitored(true).await;
    fixture.arm_destructive(&rule_set_id).await;
    if split {
        assert_eq!(keys_of(&candidates), ["", "*"], "{candidates:?}");
        let main = fixture.live_under("").await.remove(0);
        let whole = fixture.live_under("*").await.remove(0);
        let now = chrono::Utc::now();
        fixture
            .execution
            .evaluation
            .set_due_at(&whole.id, now - chrono::Duration::seconds(2))
            .await;
        fixture
            .execution
            .evaluation
            .set_due_at(&main.id, now - chrono::Duration::seconds(1))
            .await;
        let main = fixture.candidate(&main.id).await;
        fixture.hold_between_unmonitor_and_delete(&main).await;
    } else {
        assert_eq!(keys_of(&candidates), [""], "{candidates:?}");
    }

    let report = fixture.handle().await;

    assert_eq!(report.executed, 0, "{report:?}");
    assert!(fixture.title_now().await.is_some(), "the title stays");
    assert!(
        main_path.exists(),
        "main's file is not removed with the title"
    );
    assert!(fixture.file_row_exists(&main_file).await);
    if split {
        assert!(
            fixture.live_under("*").await.is_empty(),
            "the whole title's delete ends"
        );
    }
}

#[tokio::test]
async fn a_title_delete_planned_before_a_main_only_delete_holds() {
    a_title_delete_planned_before_mains_delete_holds("Synthetic Planned Lone", false).await;
}

#[tokio::test]
async fn a_title_delete_planned_before_mains_delete_holds_at_execution() {
    a_title_delete_planned_before_mains_delete_holds("Synthetic Planned Split", true).await;
}

/// Monitors a title with exactly one file, and deletes main's files when
/// their roots' storage is known.
const MONITOR_ONE_FILE_BESIDE_MAIN_DELETE: &str = "package rules\nimport rego.v1\n\n\
     monitor if input.facts.file_count == 1\n\n\
     delete_files if {\n\tinput.quality_profile.main\n\
     \tsome root in input.facts.storage_roots\n\troot.available_percent >= 0\n}\n";

/// Main's delete of its two files holds after the first, and resumes once
/// the storage reads again. The files its own delete removed still count in
/// the whole title's view, so the title does not read as one with a single
/// file and the delete finishes, as it does on a main-only title.
async fn a_resumed_main_delete_finishes(name: &str, split: bool) {
    let fixture = profiles_fixture(
        name,
        MediaFacet::Movie,
        split.then_some(ProfileSlotPlacement::SameFolder),
    )
    .await;
    let first = fixture
        .add_file("Resumed Harbor/first.mkv", ProfileSlot::main(), None)
        .await;
    let second = fixture
        .add_file("Resumed Harbor/second.mkv", ProfileSlot::main(), None)
        .await;
    let mut ordered = [first, second];
    ordered.sort_unstable_by(|left, right| left.1.cmp(&right.1));
    let [(deleted_path, _), (remaining_path, remaining_file)] = ordered;
    let recovered = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let probe_path = deleted_path.clone();
    let probe_recovered = recovered.clone();
    let _probe =
        crate::lifecycle_rules::storage::install_lifecycle_storage_capacity_probe_for_test(
            Arc::new(move |_: &str| {
                (probe_path.exists() || probe_recovered.load(Ordering::SeqCst)).then_some(
                    crate::helpers::FilesystemSpace {
                        total_bytes: 1_000,
                        available_bytes: 100,
                    },
                )
            }),
        )
        .await;
    let (rule_set_id, candidates) = arm_and_evaluate_all(
        &fixture.execution,
        raw_draft(MONITOR_ONE_FILE_BESIDE_MAIN_DELETE),
    )
    .await;
    assert_eq!(keys_of(&candidates), [""], "{candidates:?}");
    fixture.arm_destructive(&rule_set_id).await;
    let report = fixture.handle().await;
    assert_eq!(report.held, 1, "{report:?}");
    assert!(!deleted_path.exists(), "the first file is deleted");
    assert!(remaining_path.exists(), "the second file waits");

    recovered.store(true, Ordering::SeqCst);
    fixture.evaluate().await;
    let report = fixture.handle().await;

    assert_eq!(report.executed, 1, "{report:?}");
    assert!(!remaining_path.exists(), "the delete resumes to the end");
    assert!(!fixture.file_row_exists(&remaining_file).await);
    assert!(fixture.title_now().await.is_some());
}

#[tokio::test]
async fn a_resumed_main_delete_finishes_on_a_main_only_title() {
    a_resumed_main_delete_finishes("Synthetic Resumed Lone", false).await;
}

#[tokio::test]
async fn a_resumed_main_delete_finishes_beside_an_added_profile() {
    a_resumed_main_delete_finishes("Synthetic Resumed Split", true).await;
}
