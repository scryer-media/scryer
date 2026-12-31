use chrono::{DateTime, Utc};
use scryer_domain::DomainEventActorKind;
#[cfg(test)]
use scryer_domain::Title;
#[cfg(test)]
use std::collections::HashMap;

use crate::Id;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum ActivityKind {
    SettingSaved,
    MovieFetched,
    TitleAdded,
    TitleUpdated,
    MetadataHydrationStarted,
    MetadataHydrationCompleted,
    MetadataHydrationFailed,
    MovieDownloaded,
    SeriesEpisodeImported,
    AcquisitionSearchCompleted,
    AcquisitionCandidateAccepted,
    AcquisitionCandidateRejected,
    AcquisitionDownloadFailed,
    PostProcessingCompleted,
    FileAnalyzed,
    FileUpgraded,
    ImportRejected,
    SubtitleDownloaded,
    SubtitleSearchFailed,
    #[default]
    SystemNotice,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum ActivitySeverity {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActivityChannel {
    WebUi,
    Toast,
}

impl ActivityChannel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::WebUi => "web_ui",
            Self::Toast => "toast",
        }
    }
}

impl ActivitySeverity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

impl ActivityKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SettingSaved => "setting_saved",
            Self::MovieFetched => "movie_fetched",
            Self::TitleAdded => "title_added",
            Self::TitleUpdated => "title_updated",
            Self::MetadataHydrationStarted => "metadata_hydration_started",
            Self::MetadataHydrationCompleted => "metadata_hydration_completed",
            Self::MetadataHydrationFailed => "metadata_hydration_failed",
            Self::MovieDownloaded => "movie_downloaded",
            Self::SeriesEpisodeImported => "series_episode_imported",
            Self::AcquisitionSearchCompleted => "acquisition_search_completed",
            Self::AcquisitionCandidateAccepted => "acquisition_candidate_accepted",
            Self::AcquisitionCandidateRejected => "acquisition_candidate_rejected",
            Self::AcquisitionDownloadFailed => "acquisition_download_failed",
            Self::PostProcessingCompleted => "post_processing_completed",
            Self::FileAnalyzed => "file_analyzed",
            Self::FileUpgraded => "file_upgraded",
            Self::ImportRejected => "import_rejected",
            Self::SubtitleDownloaded => "subtitle_downloaded",
            Self::SubtitleSearchFailed => "subtitle_search_failed",
            Self::SystemNotice => "system_notice",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationMediaUpdate {
    pub path: String,
    pub update_type: &'static str,
}

impl NotificationMediaUpdate {
    pub fn created(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            update_type: "created",
        }
    }

    pub fn deleted(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            update_type: "deleted",
        }
    }
}

#[cfg(test)]
pub(crate) fn build_lifecycle_notification_metadata(
    title: &Title,
    media_updates: impl IntoIterator<Item = NotificationMediaUpdate>,
) -> HashMap<String, serde_json::Value> {
    let mut metadata = HashMap::new();
    metadata.insert("title_name".to_string(), serde_json::json!(title.name));
    metadata.insert(
        "title_facet".to_string(),
        serde_json::json!(title.facet.as_str()),
    );
    if let Some(year) = title.year {
        metadata.insert("title_year".to_string(), serde_json::json!(year));
    }
    if let Some(ref poster) = title.poster_url {
        metadata.insert("poster_url".to_string(), serde_json::json!(poster));
    }

    let mut external_ids = serde_json::Map::new();
    for external_id in &title.external_ids {
        match external_id.source.as_str() {
            "imdb" => {
                external_ids.insert("imdb_id".to_string(), serde_json::json!(external_id.value));
            }
            "tmdb" => {
                external_ids.insert("tmdb_id".to_string(), serde_json::json!(external_id.value));
            }
            "tvdb" => {
                external_ids.insert("tvdb_id".to_string(), serde_json::json!(external_id.value));
            }
            _ => {}
        }
    }
    if !external_ids.contains_key("imdb_id")
        && let Some(ref imdb_id) = title.imdb_id
    {
        external_ids.insert("imdb_id".to_string(), serde_json::json!(imdb_id));
    }
    if !external_ids.is_empty() {
        metadata.insert(
            "external_ids".to_string(),
            serde_json::Value::Object(external_ids),
        );
    }

    let updates: Vec<serde_json::Value> = media_updates
        .into_iter()
        .map(|update| {
            serde_json::json!({
                "path": update.path,
                "update_type": update.update_type,
            })
        })
        .collect();
    if !updates.is_empty() {
        if let Some(first_path) = updates
            .first()
            .and_then(|value| value.get("path"))
            .and_then(serde_json::Value::as_str)
        {
            metadata.insert("file_path".to_string(), serde_json::json!(first_path));
        }
        metadata.insert(
            "media_updates".to_string(),
            serde_json::Value::Array(updates),
        );
    }

    metadata
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActivityEvent {
    pub id: String,
    pub kind: ActivityKind,
    pub severity: ActivitySeverity,
    pub channels: Vec<ActivityChannel>,
    pub actor_kind: DomainEventActorKind,
    pub actor_user_id: Option<String>,
    pub actor_display_name: String,
    pub title_id: Option<String>,
    pub facet: Option<String>,
    pub episode_ids: Vec<String>,
    /// Release name for activity about one release, such as a grab.
    pub release_name: Option<String>,
    pub message: String,
    pub occurred_at: DateTime<Utc>,
}

impl ActivityEvent {
    pub fn new(
        kind: ActivityKind,
        actor_user_id: Option<String>,
        title_id: Option<String>,
        message: String,
        severity: ActivitySeverity,
        channels: Vec<ActivityChannel>,
    ) -> Self {
        let actor_kind = if actor_user_id.is_some() {
            DomainEventActorKind::User
        } else {
            DomainEventActorKind::System
        };
        let actor_display_name = actor_user_id
            .as_deref()
            .filter(|user_id| !user_id.trim().is_empty())
            .unwrap_or("System")
            .to_string();
        Self {
            id: Id::new().0,
            kind,
            severity,
            channels,
            actor_kind,
            actor_user_id,
            actor_display_name,
            title_id,
            facet: None,
            episode_ids: Vec::new(),
            release_name: None,
            message,
            occurred_at: Utc::now(),
        }
    }

    pub fn with_default_channels(
        kind: ActivityKind,
        actor_user_id: Option<String>,
        title_id: Option<String>,
        message: String,
    ) -> Self {
        Self::new(
            kind,
            actor_user_id,
            title_id,
            message,
            ActivitySeverity::Info,
            vec![ActivityChannel::WebUi],
        )
    }

    pub fn with_facet(mut self, facet: String) -> Self {
        self.facet = Some(facet);
        self
    }
}

#[cfg(all(test, unit_test_group = "7"))]
#[path = "activity_tests.rs"]
mod activity_tests;
