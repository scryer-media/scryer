//! Optical imports as the API gives them: one import, a page of them, and
//! the titles of an import's disc.

use async_graphql::{Enum, ID, Json, SimpleObject};
use chrono::{DateTime, Utc};
use scryer_application::optical::{
    OpticalDiscTitlePage, OpticalImportPage, optical_attention_facts, optical_readers_tried,
};
use scryer_application::{RefusalFact, RefusalFactValue};
use scryer_domain::{
    OpticalDiscType, OpticalImport, OpticalImportState, OpticalReadPhase, OpticalReaderKind,
    OpticalSelectionPhase,
};
use scryer_interface_media::types::{Long, ManualImportDiscFolderTitlePayload};

/// Whether an optical import is still live.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalImportState", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalImportStateValue {
    /// The import is inspected, read or waits for its titles to be picked.
    Open,
    /// Every picked title was imported.
    Completed,
    /// Someone cancelled it.
    Cancelled,
    /// Its copy was idle for too long and was removed.
    Expired,
    /// It ended on a failure.
    Failed,
}

impl From<OpticalImportState> for OpticalImportStateValue {
    fn from(value: OpticalImportState) -> Self {
        match value {
            OpticalImportState::Open => Self::Open,
            OpticalImportState::Completed => Self::Completed,
            OpticalImportState::Cancelled => Self::Cancelled,
            OpticalImportState::Expired => Self::Expired,
            OpticalImportState::Failed => Self::Failed,
        }
    }
}

impl From<OpticalImportStateValue> for OpticalImportState {
    fn from(value: OpticalImportStateValue) -> Self {
        match value {
            OpticalImportStateValue::Open => Self::Open,
            OpticalImportStateValue::Completed => Self::Completed,
            OpticalImportStateValue::Cancelled => Self::Cancelled,
            OpticalImportStateValue::Expired => Self::Expired,
            OpticalImportStateValue::Failed => Self::Failed,
        }
    }
}

/// Where the disc's read stands.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReadPhase", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalReadPhaseValue {
    /// Inspected; no read was started.
    None,
    /// The disc's navigation files are being read.
    Navigating,
    /// Reading the navigation files failed.
    NavigationFailed,
    /// The read waits for its turn.
    Queued,
    /// The disc is being read.
    Reading,
    /// The read waits for the disc to be put back.
    HeldForDisc,
    /// The read waits for its worker to connect.
    WaitingForWorker,
    /// The disc is read into Scryer's scratch.
    Ready,
    /// The read failed.
    Failed,
}

impl From<OpticalReadPhase> for OpticalReadPhaseValue {
    fn from(value: OpticalReadPhase) -> Self {
        match value {
            OpticalReadPhase::None => Self::None,
            OpticalReadPhase::Navigating => Self::Navigating,
            OpticalReadPhase::NavigationFailed => Self::NavigationFailed,
            OpticalReadPhase::Queued => Self::Queued,
            OpticalReadPhase::Reading => Self::Reading,
            OpticalReadPhase::HeldForDisc => Self::HeldForDisc,
            OpticalReadPhase::WaitingForWorker => Self::WaitingForWorker,
            OpticalReadPhase::Ready => Self::Ready,
            OpticalReadPhase::Failed => Self::Failed,
        }
    }
}

/// Whether the titles to import are confirmed.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalSelectionPhase", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalSelectionPhaseValue {
    /// No titles are confirmed yet.
    Awaiting,
    /// The titles to import are confirmed.
    Confirmed,
}

impl From<OpticalSelectionPhase> for OpticalSelectionPhaseValue {
    fn from(value: OpticalSelectionPhase) -> Self {
        match value {
            OpticalSelectionPhase::Awaiting => Self::Awaiting,
            OpticalSelectionPhase::Confirmed => Self::Confirmed,
        }
    }
}

/// A program that reads a disc's streams.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReaderKind", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalReaderKindValue {
    /// FreeMKV.
    FreeMkv,
    /// MakeMKV.
    MakeMkv,
}

impl From<OpticalReaderKind> for OpticalReaderKindValue {
    fn from(value: OpticalReaderKind) -> Self {
        match value {
            OpticalReaderKind::FreeMkv => Self::FreeMkv,
            OpticalReaderKind::MakeMkv => Self::MakeMkv,
        }
    }
}

/// The kind of disc an import holds.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalDiscType", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalDiscTypeValue {
    /// Blu-ray.
    BluRay,
    /// UHD Blu-ray.
    Uhd,
    /// DVD.
    Dvd,
}

impl From<OpticalDiscType> for OpticalDiscTypeValue {
    fn from(value: OpticalDiscType) -> Self {
        match value {
            OpticalDiscType::BluRay => Self::BluRay,
            OpticalDiscType::Uhd => Self::Uhd,
            OpticalDiscType::Dvd => Self::Dvd,
        }
    }
}

/// One reader a read tried, and how it ended.
#[derive(SimpleObject)]
#[graphql(name = "OpticalReaderTried")]
pub struct OpticalReaderTriedPayload {
    /// The reader.
    reader: OpticalReaderKindValue,
    /// The code it ended with; null while it runs or when its files were
    /// used.
    end_code: Option<String>,
}

/// An optical import: a disc inspected in a drive, its read, and where it
/// stands. Carries no selection.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImport")]
pub struct OpticalImportPayload {
    /// Identifies the import to the queries and mutations; not for display.
    id: ID,
    /// The drive the disc is in, as `opticalDrives` names it; not for
    /// display.
    drive_id: ID,
    /// The worker the drive is attached to; not for display.
    worker_id: ID,
    /// The disc's label, when it has one.
    disc_label: Option<String>,
    /// The kind of disc; null until it is inspected.
    disc_type: Option<OpticalDiscTypeValue>,
    /// Whether the import is still live.
    state: OpticalImportStateValue,
    /// Where the read stands.
    read_phase: OpticalReadPhaseValue,
    /// Whether the titles to import are confirmed.
    selection_phase: OpticalSelectionPhaseValue,
    /// How many times the read was started.
    attempt: i32,
    /// Why the import needs attention, as an `OPTICAL_*` code; null when it
    /// needs none.
    attention_code: Option<String>,
    /// The facts beside `attentionCode`, as an object of fact name to a
    /// string or a list of strings; null when there are none.
    attention_facts: Option<Json<serde_json::Value>>,
    /// The reader of the current or last read; null before one ran.
    reader_kind: Option<OpticalReaderKindValue>,
    /// The readers the read tried, in order.
    readers_tried: Vec<OpticalReaderTriedPayload>,
    /// The disc's size in bytes; 0 while it is unknown.
    total_bytes: Long,
    /// Bytes read so far.
    received_bytes: Long,
    /// The library title the read was started for; null until it starts.
    title_id: Option<ID>,
    /// When the disc's copy is removed if nothing changes.
    expires_at: DateTime<Utc>,
    /// When the disc was first inspected.
    created_at: DateTime<Utc>,
    /// When the import last changed.
    updated_at: DateTime<Utc>,
}

fn facts_json(facts: Vec<RefusalFact>) -> Option<Json<serde_json::Value>> {
    (!facts.is_empty()).then(|| {
        Json(serde_json::Value::Object(
            facts
                .into_iter()
                .map(|fact| {
                    let value = match fact.value {
                        RefusalFactValue::Text(text) => serde_json::Value::String(text),
                        RefusalFactValue::List(items) => serde_json::Value::Array(
                            items.into_iter().map(serde_json::Value::String).collect(),
                        ),
                    };
                    (fact.key.to_owned(), value)
                })
                .collect(),
        ))
    })
}

fn long(value: u64) -> Long {
    Long(i64::try_from(value).unwrap_or(i64::MAX))
}

impl From<OpticalImport> for OpticalImportPayload {
    fn from(row: OpticalImport) -> Self {
        let attention_facts = facts_json(optical_attention_facts(&row));
        let readers_tried = optical_readers_tried(&row)
            .into_iter()
            .map(|tried| OpticalReaderTriedPayload {
                reader: tried.reader.into(),
                end_code: tried.end,
            })
            .collect();
        Self {
            id: ID(row.id),
            drive_id: ID(format!("{}:{}", row.worker_id, row.drive_id)),
            worker_id: ID(row.worker_id),
            disc_label: row.disc_label,
            disc_type: row.disc_type.map(Into::into),
            state: row.state.into(),
            read_phase: row.read_phase.into(),
            selection_phase: row.selection_phase.into(),
            attempt: i32::try_from(row.attempt).unwrap_or(i32::MAX),
            attention_code: row.attention_code,
            attention_facts,
            reader_kind: row.reader_kind.map(Into::into),
            readers_tried,
            total_bytes: long(row.total_bytes),
            received_bytes: long(row.received_bytes),
            title_id: row.title_id.map(ID),
            expires_at: row.expires_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

/// A page of optical imports, newest first.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImportConnection")]
pub struct OpticalImportConnectionPayload {
    /// The imports of this page.
    items: Vec<OpticalImportPayload>,
    /// The cursor to pass as `after` for the next page; null when the page
    /// is empty.
    end_cursor: Option<String>,
    /// Whether another page follows.
    has_next_page: bool,
}

impl From<OpticalImportPage> for OpticalImportConnectionPayload {
    fn from(page: OpticalImportPage) -> Self {
        Self {
            items: page.items.into_iter().map(Into::into).collect(),
            end_cursor: page.end_cursor,
            has_next_page: page.has_next_page,
        }
    }
}

/// A page of the titles an operator picks from on an inspected disc.
#[derive(SimpleObject)]
#[graphql(name = "OpticalDiscTitleConnection")]
pub struct OpticalDiscTitleConnectionPayload {
    /// Why automatic selection holds the disc, as an import reason code;
    /// null when the disc names its film on its own.
    hold_reason_code: Option<String>,
    /// The title automatic selection chooses; null when it holds.
    automatic_title_id: Option<String>,
    /// How many titles the disc has, listed or not.
    title_count: i32,
    /// The listed titles of this page, longest first.
    titles: Vec<ManualImportDiscFolderTitlePayload>,
    /// The cursor to pass as `after` for the next page.
    end_cursor: Option<String>,
    /// Whether another page follows.
    has_next_page: bool,
}

impl From<OpticalDiscTitlePage> for OpticalDiscTitleConnectionPayload {
    fn from(page: OpticalDiscTitlePage) -> Self {
        Self {
            hold_reason_code: page.hold_reason.map(str::to_owned),
            automatic_title_id: page.automatic_title_id,
            title_count: i32::try_from(page.title_count).unwrap_or(i32::MAX),
            titles: page.titles.into_iter().map(Into::into).collect(),
            end_cursor: page.end_cursor,
            has_next_page: page.has_next_page,
        }
    }
}
