//! One DVD title copied as several episode files: each run of its chapters
//! is a title of the import, with a job, a hold and an answer of its own.

use super::*;
use crate::media::disc_pieces::tests::six_episodes;
use crate::optical::dvd_fixture::dvd_files;
use crate::optical::{OpticalAnswersInput, folder, refusal};
use scryer_domain::DiscImportTitleState::{self, Held, Running};
use scryer_domain::OpticalExistingFiles;

const ID: &str = "e49b1c2d-65d7-4324-ac6f-a27bcf93ede1";
const SERIES: &str = "series-synthetic";
const SIX: [&str; 6] = [
    "1.1-5", "1.6-10", "1.11-15", "1.16-20", "1.21-25", "1.26-30",
];
const SECTOR: u64 = 2048;

/// The disc read for a series of six episodes, nothing chosen yet.
async fn seeded() -> (Fixture, Arc<TrackingImportRepo>, tempfile::TempDir) {
    let (f, imports, scratch) = disc_copy_fixture().await;
    seed_read_disc_of(
        &f,
        &imports,
        scratch.path(),
        ID,
        scryer_domain::OpticalReaderKind::FreeMkv,
        &[],
        &dvd_files(&[six_episodes()]),
    )
    .await;
    f.app
        .services
        .catalog
        .titles
        .create(catalog_title(SERIES, MediaFacet::Series, &[]))
        .await
        .expect("series stored");
    for number in 1..=6 {
        f.app
            .services
            .catalog
            .shows
            .create_episode(episode(number))
            .await
            .expect("episode stored");
    }
    for record in imports.records.lock().await.iter_mut() {
        let mut payload: serde_json::Value = serde_json::from_str(&record.payload_json).unwrap();
        payload["title_id"] = SERIES.into();
        payload["facet"] = "series".into();
        record.payload_json = payload.to_string();
    }
    for row in imports.optical_rows.lock().await.iter_mut() {
        row.title_id = Some(SERIES.into());
        row.library_id = Some(scryer_domain::default_library_id_for_facet(
            &MediaFacet::Series,
        ));
        row.selection_phase = scryer_domain::OpticalSelectionPhase::Awaiting;
    }
    (f, imports, scratch)
}

fn episode(number: u32) -> scryer_domain::Episode {
    scryer_domain::Episode {
        layout: None,
        id: format!("episode-{number}"),
        title_id: SERIES.into(),
        collection_id: None,
        episode_type: scryer_domain::EpisodeType::Standard,
        episode_number: Some(number.to_string()),
        season_number: Some("1".into()),
        episode_label: None,
        title: None,
        air_date: None,
        duration_seconds: None,
        has_multi_audio: false,
        has_subtitle: false,
        is_filler: false,
        is_recap: false,
        absolute_number: None,
        contiguous_absolute_number: None,
        overview: None,
        tvdb_id: None,
        tmdb_id: None,
        image_url: None,
        monitored: true,
        created_at: Utc::now(),
    }
}

/// Give each part the episode in its place.
async fn confirm(f: &Fixture, existing: Option<OpticalExistingFiles>) -> AppResult<()> {
    let titles = SIX
        .iter()
        .zip(1..)
        .map(|(id, number)| scryer_domain::OpticalSelectedTitle {
            disc_title_id: (*id).into(),
            episode_ids: vec![format!("episode-{number}")],
        })
        .collect();
    let answers = existing.map(|existing| OpticalAnswersInput {
        accept_unvouched: false,
        existing_files: Some(existing),
    });
    f.app
        .confirm_optical_import(&f.admin, ID, titles, answers)
        .await
        .map(|_| ())
}

fn import() -> String {
    format!("import-{ID}")
}

async fn states(
    imports: &TrackingImportRepo,
) -> Vec<(String, DiscImportTitleState, Option<String>)> {
    disc_title_holds(imports, &import())
        .await
        .into_iter()
        .map(|(title, state, reason, _, _)| (title, state, reason))
        .collect()
}

/// What `states` answers when each of the six runs, but for `held`.
fn running_but(held: &[&str], reason: &str) -> Vec<(String, DiscImportTitleState, Option<String>)> {
    SIX.iter()
        .map(|id| {
            if held.contains(id) {
                (id.to_string(), Held, Some(reason.to_owned()))
            } else {
                (id.to_string(), Running, None)
            }
        })
        .collect()
}

async fn job_of(f: &Fixture, title: &str) -> TranscodeJob {
    let id = f
        .app
        .open_disc_import_title_job(&import(), title)
        .await
        .expect("read")
        .expect("the part's copy is queued");
    f.job(&id).await
}

/// Every range `job` reads: the file, its first sector and how many.
fn ranges(job: &TranscodeJob) -> Vec<(String, u64, u64)> {
    let disc = job.disc.as_ref().expect("a disc copy");
    disc.items
        .iter()
        .flat_map(|item| {
            std::iter::once((item.clip_path.clone(), item.offset, item.length)).chain(
                item.continued
                    .iter()
                    .map(|part| (part.clip_path.clone(), part.offset, part.length)),
            )
        })
        .map(|(file, offset, length)| {
            assert_eq!((offset % SECTOR, length % SECTOR), (0, 0));
            (file, offset / SECTOR, length / SECTOR)
        })
        .collect()
}

#[tokio::test]
async fn six_parts_of_one_title_are_six_copies_of_one_read() {
    let (f, imports, _scratch) = seeded().await;
    confirm(&f, None).await.expect("confirmed");
    assert_eq!(states(&imports).await, running_but(&[], ""));

    let vob = |number: u32| format!("VIDEO_TS/VTS_01_{number}.VOB");
    let expected = [
        vec![(vob(1), 4, 5_000)],
        // The second and fourth episodes run on into the next file.
        vec![(vob(1), 5_004, 66), (vob(2), 0, 4_934)],
        vec![(vob(2), 4_934, 5_000)],
        vec![(vob(2), 9_934, 66), (vob(3), 0, 4_934)],
        vec![(vob(3), 4_934, 5_000)],
        vec![(vob(3), 9_934, 5_000)],
    ];
    let mut jobs = HashSet::new();
    for (title, expected) in SIX.iter().zip(expected) {
        let job = job_of(&f, title).await;
        let disc = job.disc.as_ref().expect("a disc copy");
        assert_eq!(disc.title_id, *title);
        assert_eq!(disc.items.len(), 1, "{title}: one video object is one run");
        assert_eq!(ranges(&job), expected, "{title}");
        assert_eq!(
            disc.chapters
                .iter()
                .map(|chapter| chapter.at_45k)
                .collect::<Vec<_>>(),
            (0..5).map(|at| at * 282 * 45_000).collect::<Vec<_>>(),
            "{title}: counted from its own start"
        );
        jobs.insert(job.id);
    }
    assert_eq!(jobs.len(), 6);
}

#[tokio::test]
async fn damage_holds_only_the_parts_that_play_the_file() {
    let (f, imports, _scratch) = seeded().await;
    imports.read_reports.lock().await.push((
        format!("read-{ID}"),
        scryer_domain::OpticalReadReport {
            reader: Some(scryer_domain::OpticalReaderKind::FreeMkv),
            unreadable: vec![scryer_domain::OpticalUnreadableFile {
                path: "VIDEO_TS/VTS_01_2.VOB".into(),
                bytes: Some(2048),
                doubt: scryer_domain::OpticalFileDoubt::Reported,
            }],
            ..Default::default()
        },
    ));
    confirm(&f, None).await.expect("confirmed");
    assert_eq!(
        states(&imports).await,
        running_but(
            &["1.6-10", "1.11-15", "1.16-20"],
            refusal::OpticalReason::DiscUnreadable.code()
        )
    );

    f.app
        .accept_optical_read(&f.admin, ID, Some("1.11-15"))
        .await
        .expect("accepted for one part");
    assert_eq!(
        states(&imports).await,
        running_but(
            &["1.6-10", "1.16-20"],
            refusal::OpticalReason::DiscUnreadable.code()
        )
    );
    job_of(&f, "1.11-15").await;
}

#[tokio::test]
async fn a_part_the_read_contradicts_is_held_and_can_be_tried_again() {
    let (f, imports, scratch) = seeded().await;
    let tree = folder::import_folder(scratch.path(), ID)
        .unwrap()
        .join(folder::TREE_FOLDER);
    let navigation = tree.join("VIDEO_TS/VTS_01_0.IFO");
    let as_chosen = std::fs::read(&navigation).unwrap();
    // The disc read ends a cell of the last episode a sector early.
    let mut changed = six_episodes();
    let segment = &mut changed.segments[27];
    let cell = segment.dvd_cell.as_mut().unwrap();
    cell.last_sector -= 1;
    segment.path = format!(
        "VIDEO_TS/VTS_01_TITLE.VOB#{}-{}",
        cell.first_sector, cell.last_sector
    );
    let (_, contradicting) = dvd_files(&[changed])
        .into_iter()
        .find(|(path, _)| *path == "VIDEO_TS/VTS_01_0.IFO")
        .unwrap();
    std::fs::write(&navigation, contradicting).unwrap();
    confirm(&f, None).await.expect("confirmed");
    assert_eq!(
        states(&imports).await,
        running_but(&["1.26-30"], refusal::OpticalReason::SelectionStale.code())
    );

    // Tried again once the disc was read as it was chosen from.
    std::fs::write(&navigation, as_chosen).unwrap();
    f.app
        .retry_optical_titles(&f.admin, ID, Some("1.26-30"))
        .await
        .expect("tried again");
    assert_eq!(states(&imports).await, running_but(&[], ""));
    job_of(&f, "1.26-30").await;
}

#[tokio::test]
async fn the_answer_about_existing_files_is_kept_for_each_part() {
    let (f, imports, _scratch) = seeded().await;
    // The third episode has a file.
    let file = f.media_file("synthetic-episode").await;
    for entry in f.files.store.lock().await.iter_mut() {
        if entry.id == file {
            entry.title_id = SERIES.into();
            entry.episode_id = Some("episode-3".into());
            entry.role = crate::MediaFileRole::Primary;
        }
    }
    let unanswered = confirm(&f, None).await.unwrap_err();
    assert_eq!(
        unanswered.validation_reason(),
        Some("OPTICAL_EXISTING_FILES_UNANSWERED")
    );
    assert_eq!(
        unanswered.refusal_facts(),
        [crate::RefusalFact::list(
            refusal::TITLE_IDS_FACT,
            vec!["1.11-15".to_string()]
        )]
    );
    assert!(states(&imports).await.is_empty(), "nothing is chosen");
    confirm(&f, Some(OpticalExistingFiles::Keep))
        .await
        .expect("confirmed");
    assert_eq!(
        states(&imports).await,
        running_but(
            &["1.11-15"],
            refusal::OpticalReason::ExistingFileKept.code()
        )
    );
}

/// What a look at the bytes found of the disc's title `number`: its verdict,
/// and three bad sectors of the second file for one that failed.
fn found(
    number: u32,
    verdict: scryer_domain::OpticalTitleVerdict,
) -> scryer_domain::OpticalTitleEvidence {
    use scryer_domain::{
        OpticalSectorFault, OpticalTitleEvidence, OpticalTitleFault, OpticalTitleVerdict,
        OpticalUndecided,
    };
    let kind = match verdict {
        OpticalTitleVerdict::Vouched | OpticalTitleVerdict::Inconclusive => None,
        OpticalTitleVerdict::Damaged => Some(OpticalSectorFault::ZeroFilled),
        OpticalTitleVerdict::NotDescrambled => Some(OpticalSectorFault::StillScrambled),
        OpticalTitleVerdict::Incomplete => Some(OpticalSectorFault::Missing),
    };
    OpticalTitleEvidence {
        verdict,
        undecided: (verdict == OpticalTitleVerdict::Inconclusive)
            .then_some(OpticalUndecided::TooLittleTested),
        bad_sectors: if kind.is_some() { 3 } else { 0 },
        faults: kind
            .into_iter()
            .map(|kind| OpticalTitleFault {
                kind,
                sectors: 3,
                first_path: Some("VIDEO_TS/VTS_01_2.VOB".into()),
                first_sector: 77,
            })
            .collect(),
        ..OpticalTitleEvidence::undecided(number, OpticalUndecided::Unknown)
    }
}

/// Have `reader` have read the disc, with what a look at its bytes found.
async fn read_by(
    imports: &TrackingImportRepo,
    reader: scryer_domain::OpticalReaderKind,
    titles: Option<Vec<scryer_domain::OpticalTitleEvidence>>,
    differing: &[&str],
) {
    for row in imports.optical_rows.lock().await.iter_mut() {
        row.reader_kind = Some(reader);
    }
    imports.read_reports.lock().await.push((
        format!("read-{ID}"),
        scryer_domain::OpticalReadReport {
            reader: Some(reader),
            unreadable: differing
                .iter()
                .map(|path| scryer_domain::OpticalUnreadableFile {
                    path: (*path).into(),
                    bytes: None,
                    doubt: scryer_domain::OpticalFileDoubt::ReadsDisagree,
                })
                .collect(),
            evidence: titles.map(|titles| scryer_domain::OpticalReadEvidence {
                undecided: None,
                reread: Some(scryer_domain::OpticalReread::Same),
                titles,
            }),
            ..Default::default()
        },
    ));
}

#[tokio::test]
async fn a_title_is_judged_by_what_was_found_of_it_whichever_reader_ran() {
    use refusal::OpticalReason::{
        DiscUnreadable, ReadIncompleteTitle, ReadNotDescrambled, ReadUnvouched,
    };
    use scryer_domain::OpticalReaderKind::{FreeMkv, MakeMkv};
    use scryer_domain::OpticalTitleVerdict::{
        Damaged, Incomplete, Inconclusive, NotDescrambled, Vouched,
    };
    for (verdict, reason, covered_ahead) in [
        (Some(Vouched), None, true),
        (Some(Damaged), Some(DiscUnreadable), false),
        (Some(NotDescrambled), Some(ReadNotDescrambled), false),
        (Some(Incomplete), Some(ReadIncompleteTitle), false),
        (Some(Inconclusive), Some(ReadUnvouched), true),
        // One the evidence leaves out.
        (None, Some(ReadUnvouched), true),
    ] {
        for reader in [MakeMkv, FreeMkv] {
            for ahead in [false, true] {
                let case = format!("{verdict:?} {reader:?} accepted ahead: {ahead}");
                let (f, imports, _scratch) = seeded().await;
                // The disc's other title, which is not imported, is the
                // opposite of the chosen one.
                let mut titles = vec![found(
                    2,
                    if verdict == Some(Vouched) {
                        Damaged
                    } else {
                        Vouched
                    },
                )];
                titles.extend(verdict.map(|verdict| found(1, verdict)));
                read_by(&imports, reader, Some(titles), &[]).await;
                if ahead {
                    accept_unvouched_ahead(&f, &imports).await;
                }
                confirm(&f, None).await.expect("confirmed");
                let held = reason.filter(|_| !(ahead && covered_ahead));
                assert_eq!(
                    states(&imports).await,
                    match held {
                        Some(reason) => running_but(&SIX, reason.code()),
                        None => running_but(&[], ""),
                    },
                    "{case}"
                );
                let row = imports.optical_import_summary(ID).await.unwrap().unwrap();
                assert_eq!(row.unreadable_pending, held.is_some(), "{case}");
            }
        }
    }
}

#[tokio::test]
async fn a_read_found_bad_says_how_much_and_where_and_can_be_accepted_for_a_part() {
    let (f, imports, _scratch) = seeded().await;
    read_by(
        &imports,
        scryer_domain::OpticalReaderKind::MakeMkv,
        Some(vec![found(1, scryer_domain::OpticalTitleVerdict::Damaged)]),
        &[],
    )
    .await;
    confirm(&f, None).await.expect("confirmed");
    let (_, _, _, facts, _) = disc_title_holds(&imports, &import()).await.remove(0);
    assert_eq!(
        facts,
        Some(serde_json::json!({
            "files": ["VIDEO_TS/VTS_01_2.VOB"],
            "bytes": "6144",
            "badSectors": "3",
            "firstBadFile": "VIDEO_TS/VTS_01_2.VOB",
            "firstBadSector": "77",
        }))
    );
    f.app
        .accept_optical_read(&f.admin, ID, Some("1.11-15"))
        .await
        .expect("accepted for one part");
    let others: Vec<&str> = SIX.into_iter().filter(|id| *id != "1.11-15").collect();
    assert_eq!(
        states(&imports).await,
        running_but(&others, refusal::OpticalReason::DiscUnreadable.code())
    );
}

#[tokio::test]
async fn a_vouched_part_two_attempts_differ_on_is_held() {
    let (f, imports, _scratch) = seeded().await;
    read_by(
        &imports,
        scryer_domain::OpticalReaderKind::MakeMkv,
        Some(vec![found(1, scryer_domain::OpticalTitleVerdict::Vouched)]),
        &["VIDEO_TS/VTS_01_2.VOB"],
    )
    .await;
    confirm(&f, None).await.expect("confirmed");
    assert_eq!(
        states(&imports).await,
        running_but(
            &["1.6-10", "1.11-15", "1.16-20"],
            refusal::OpticalReason::ReadsDisagree.code()
        )
    );
}

#[tokio::test]
async fn a_read_nobody_looked_at_is_judged_by_its_reader() {
    use scryer_domain::OpticalReaderKind::{FreeMkv, MakeMkv};
    for (reader, held) in [(MakeMkv, true), (FreeMkv, false)] {
        let (f, imports, _scratch) = seeded().await;
        read_by(&imports, reader, None, &[]).await;
        confirm(&f, None).await.expect("confirmed");
        let expected = if held {
            running_but(&SIX, refusal::OpticalReason::ReadUnvouched.code())
        } else {
            running_but(&[], "")
        };
        assert_eq!(states(&imports).await, expected, "{reader:?}");
    }
}

#[tokio::test]
async fn what_was_found_is_told_to_whoever_may_see_the_import_and_nobody_else() {
    use crate::optical::OpticalImportTitleParts;
    let (f, imports, _scratch) = seeded().await;
    read_by(
        &imports,
        scryer_domain::OpticalReaderKind::MakeMkv,
        Some(vec![found(1, scryer_domain::OpticalTitleVerdict::Vouched)]),
        &[],
    )
    .await;
    confirm(&f, None).await.expect("confirmed");
    let parts = OpticalImportTitleParts {
        evidence: true,
        ..Default::default()
    };
    let titles = f
        .app
        .optical_import_titles(&f.admin, ID, parts)
        .await
        .expect("read");
    assert_eq!(titles.len(), 6);
    for title in titles {
        let evidence = title.evidence.expect("the read has evidence");
        assert_eq!(
            (evidence.title, evidence.verdict),
            (1, scryer_domain::OpticalTitleVerdict::Vouched)
        );
        assert_eq!(title.reread, Some(scryer_domain::OpticalReread::Same));
    }
    let plain = f
        .app
        .optical_import_titles(&f.admin, ID, Default::default())
        .await
        .expect("read");
    assert!(plain.iter().all(|title| title.evidence.is_none()));

    let mut other = test_user_with_app_permissions("other", AppPermissionMask::NONE);
    other.authorization.loaded = true;
    assert!(
        f.app
            .optical_import_titles(&other, ID, parts)
            .await
            .is_err()
    );
}
