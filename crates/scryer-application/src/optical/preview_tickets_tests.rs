use super::*;
use crate::optical::folder::{LISTING_FILE, ListedFile, Listing, NAV_FOLDER};
use crate::optical::menu::PREVIEWS_FOLDER;
use crate::optical::previews::{OpticalPreviewRequest, keep_finished_for_tests, preview_file_name};
use crate::optical::test_harness::{Harness, IMPORT_ID, stranger};
use scryer_domain::{OpticalImportState, OpticalReadPhase};

const OTHER_IMPORT: &str = "6d2e1c4b-0b8f-4f43-9d7c-3e2d1c4b6a0f";

/// A ready import keeping one clip, preview 0, with one file of 4 bytes.
fn with_kept_clip() -> Harness {
    let harness = Harness::new(OpticalReadPhase::Ready);
    let folder = harness.import_folder();
    std::fs::write(
        folder.join(NAV_FOLDER).join(LISTING_FILE),
        serde_json::to_vec(&Listing {
            files: vec![ListedFile {
                path: "BDMV/STREAM/00001.m2ts".into(),
                length: 4096,
                navigation: false,
            }],
        })
        .unwrap(),
    )
    .unwrap();
    let previews = folder.join(PREVIEWS_FOLDER);
    std::fs::create_dir_all(&previews).unwrap();
    std::fs::write(previews.join(preview_file_name(0, 0, true)), b"clip").unwrap();
    keep_finished_for_tests(
        &harness.previews(),
        harness.scratch(),
        IMPORT_ID,
        0,
        OpticalPreviewRequest::Clip {
            title_id: "00001".into(),
            start_ms: 0,
        },
        vec![4],
    );
    harness
        .app
        .runtime
        .environment
        .set_fixed_now_for_tests(Some(start()));
    harness
}

fn start() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-12-19T15:00:00Z")
        .unwrap()
        .with_timezone(&Utc)
}

fn at(harness: &Harness, offset: std::time::Duration) {
    harness
        .app
        .runtime
        .environment
        .set_fixed_now_for_tests(Some(start() + chrono::Duration::from_std(offset).unwrap()));
}

#[tokio::test]
async fn a_ticket_opens_its_file_until_it_lapses() {
    let harness = with_kept_clip();
    let issued = harness
        .app
        .issue_optical_preview_ticket(&harness.admin, IMPORT_ID, 0, 0)
        .await
        .unwrap();
    assert_eq!(
        issued.expires_at,
        start() + chrono::Duration::from_std(PREVIEW_TICKET_LIFETIME).unwrap()
    );
    assert_eq!(
        URL_SAFE_NO_PAD.decode_to_vec(&issued.ticket).unwrap().len(),
        TICKET_BYTES
    );
    let by_session = harness
        .app
        .optical_preview_file(&harness.admin, IMPORT_ID, 0, 0)
        .await
        .unwrap();
    // The same file, as often as a player asks for its ranges.
    for _ in 0..3 {
        assert_eq!(
            harness
                .app
                .optical_preview_file_by_ticket(&issued.ticket, IMPORT_ID, 0, 0)
                .await
                .unwrap(),
            by_session
        );
    }
    at(
        &harness,
        PREVIEW_TICKET_LIFETIME - std::time::Duration::from_secs(1),
    );
    harness
        .app
        .optical_preview_file_by_ticket(&issued.ticket, IMPORT_ID, 0, 0)
        .await
        .expect("still open a second before it lapses");
    at(&harness, PREVIEW_TICKET_LIFETIME);
    let error = harness
        .app
        .optical_preview_file_by_ticket(&issued.ticket, IMPORT_ID, 0, 0)
        .await
        .unwrap_err();
    assert_eq!(
        error.reason(),
        Some(refusal::OpticalReason::PreviewTicketExpired.code())
    );
    // A lapsed ticket is dropped: asked again, Scryer no longer holds it.
    let error = harness
        .app
        .optical_preview_file_by_ticket(&issued.ticket, IMPORT_ID, 0, 0)
        .await
        .unwrap_err();
    assert_eq!(
        error.reason(),
        Some(refusal::OpticalReason::PreviewTicketInvalid.code())
    );
    assert!(harness.previews().tickets.is_empty());
}

#[tokio::test]
async fn a_ticket_opens_no_other_file_and_none_is_made_up() {
    let harness = with_kept_clip();
    let issued = harness
        .app
        .issue_optical_preview_ticket(&harness.admin, IMPORT_ID, 0, 0)
        .await
        .unwrap();
    for (import, number, index) in [(OTHER_IMPORT, 0, 0), (IMPORT_ID, 1, 0), (IMPORT_ID, 0, 1)] {
        let error = harness
            .app
            .optical_preview_file_by_ticket(&issued.ticket, import, number, index)
            .await
            .unwrap_err();
        assert_eq!(
            error.reason(),
            Some(refusal::OpticalReason::PreviewTicketInvalid.code()),
            "{import} {number} {index}"
        );
    }
    let error = harness
        .app
        .optical_preview_file_by_ticket("not-a-ticket", IMPORT_ID, 0, 0)
        .await
        .unwrap_err();
    assert_eq!(
        error.reason(),
        Some(refusal::OpticalReason::PreviewTicketInvalid.code())
    );
    // The right file still opens with it.
    harness
        .app
        .optical_preview_file_by_ticket(&issued.ticket, IMPORT_ID, 0, 0)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_ticket_is_refused_to_whoever_may_not_see_the_previews_and_for_a_missing_file() {
    let harness = with_kept_clip();
    let error = harness
        .app
        .issue_optical_preview_ticket(&stranger(), IMPORT_ID, 0, 0)
        .await
        .unwrap_err();
    assert_eq!(
        crate::IntegrationReason::of(&error),
        Some(crate::IntegrationReason::LibraryAccessDenied)
    );
    let error = harness
        .app
        .issue_optical_preview_ticket(&harness.admin, IMPORT_ID, 1, 0)
        .await
        .unwrap_err();
    assert_eq!(
        error.reason(),
        Some(refusal::OpticalReason::PreviewNotFound.code())
    );
    assert!(harness.previews().tickets.is_empty());
}

#[tokio::test]
async fn tickets_past_the_bound_drop_the_one_that_lapses_first() {
    let harness = with_kept_clip();
    let mut issued = Vec::new();
    for second in 0..MAX_PREVIEW_TICKETS as u64 {
        at(&harness, std::time::Duration::from_secs(second / 4));
        issued.push(
            harness
                .app
                .issue_optical_preview_ticket(&harness.admin, IMPORT_ID, 0, 0)
                .await
                .unwrap(),
        );
    }
    assert_eq!(harness.previews().tickets.len(), MAX_PREVIEW_TICKETS);
    let newest = harness
        .app
        .issue_optical_preview_ticket(&harness.admin, IMPORT_ID, 0, 0)
        .await
        .unwrap();
    assert_eq!(harness.previews().tickets.len(), MAX_PREVIEW_TICKETS);
    let open = |ticket: String| {
        let app = harness.app.clone();
        async move {
            app.optical_preview_file_by_ticket(&ticket, IMPORT_ID, 0, 0)
                .await
                .is_ok()
        }
    };
    // One of the four that lapse first went; the newest and the later ones
    // stay.
    let mut first_four = 0;
    for ticket in &issued[..4] {
        if open(ticket.ticket.clone()).await {
            first_four += 1;
        }
    }
    assert_eq!(first_four, 3);
    for ticket in &issued[4..] {
        assert!(open(ticket.ticket.clone()).await);
    }
    assert!(open(newest.ticket).await);
}

#[tokio::test]
async fn an_ended_import_refuses_its_tickets_and_drops_them() {
    let harness = with_kept_clip();
    let issued = harness
        .app
        .issue_optical_preview_ticket(&harness.admin, IMPORT_ID, 0, 0)
        .await
        .unwrap();
    harness.imports.row.lock().unwrap().as_mut().unwrap().state = OpticalImportState::Cancelled;
    let error = harness
        .app
        .optical_preview_file_by_ticket(&issued.ticket, IMPORT_ID, 0, 0)
        .await
        .unwrap_err();
    assert_eq!(
        error.reason(),
        Some(refusal::OpticalReason::ImportEnded.code())
    );
    assert!(harness.previews().tickets.is_empty());
}

#[tokio::test]
async fn tickets_go_with_the_import_previews() {
    let harness = with_kept_clip();
    let issued = harness
        .app
        .issue_optical_preview_ticket(&harness.admin, IMPORT_ID, 0, 0)
        .await
        .unwrap();
    harness
        .app
        .end_optical_previews_of(IMPORT_ID, refusal::OpticalReason::ImportCancelled)
        .await;
    assert!(harness.previews().tickets.is_empty());
    let error = harness
        .app
        .optical_preview_file_by_ticket(&issued.ticket, IMPORT_ID, 0, 0)
        .await
        .unwrap_err();
    assert_eq!(
        error.reason(),
        Some(refusal::OpticalReason::PreviewTicketInvalid.code())
    );
}
