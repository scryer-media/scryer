//! A disc inspection precedes the import and can end without one.
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const MAX_OPTICAL_SELECTION_BYTES: usize = 1 << 20;

macro_rules! optical_codes {
    ($name:ident { $($variant:ident => $code:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name {
            $(#[serde(rename = $code)] $variant),+
        }

        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $code),+ }
            }

            pub fn parse(value: &str) -> Option<Self> {
                match value {
                    $($code => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

optical_codes!(OpticalDiscType {
    BluRay => "blu_ray",
    Uhd => "uhd",
    Dvd => "dvd",
});

optical_codes!(OpticalImportState {
    Open => "open",
    Completed => "completed",
    Cancelled => "cancelled",
    Expired => "expired",
    Failed => "failed",
});

optical_codes!(OpticalReadPhase {
    None => "none",
    Navigating => "navigating",
    NavigationFailed => "navigation_failed",
    Queued => "queued",
    Reading => "reading",
    HeldForDisc => "held_for_disc",
    WaitingForWorker => "waiting_for_worker",
    Ready => "ready",
    Failed => "failed",
});

optical_codes!(OpticalSelectionPhase {
    Awaiting => "awaiting",
    Confirmed => "confirmed",
});

optical_codes!(OpticalReaderKind {
    FreeMkv => "free_mkv",
    MakeMkv => "make_mkv",
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalImport {
    pub id: String,
    pub import_id: Option<String>,
    pub created_by: String,
    pub worker_id: String,
    pub drive_id: String,
    pub disc_fingerprint: Option<String>,
    pub disc_label: Option<String>,
    pub disc_type: Option<OpticalDiscType>,
    pub state: OpticalImportState,
    pub read_phase: OpticalReadPhase,
    pub attempt: u32,
    pub read_job_id: Option<String>,
    pub selection_phase: OpticalSelectionPhase,
    pub attention_code: Option<String>,
    pub reader_kind: Option<OpticalReaderKind>,
    pub readers_tried_json: String,
    pub total_bytes: u64,
    pub reserved_bytes: u64,
    pub received_bytes: u64,
    pub expires_at: DateTime<Utc>,
    pub selection_json: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl OpticalImport {
    pub fn navigating(
        id: String,
        created_by: String,
        worker_id: String,
        drive_id: String,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            import_id: None,
            created_by,
            worker_id,
            drive_id,
            disc_fingerprint: None,
            disc_label: None,
            disc_type: None,
            state: OpticalImportState::Open,
            read_phase: OpticalReadPhase::Navigating,
            attempt: 0,
            read_job_id: None,
            selection_phase: OpticalSelectionPhase::Awaiting,
            attention_code: None,
            reader_kind: None,
            readers_tried_json: "[]".into(),
            total_bytes: 0,
            reserved_bytes: 0,
            received_bytes: 0,
            expires_at: now + chrono::Duration::days(7),
            selection_json: None,
            created_at: now,
            updated_at: now,
        }
    }
}
