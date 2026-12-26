use crate::types::overlays::*;
use crate::types::{Long, MediaServerProviderValue};
use graphql_turbo::ID;
use scryer_application::AppError;
use scryer_application::overlays::reasons;
use scryer_application::overlays::{
    CHANNEL_LAYOUTS, DEFAULT_COUNTDOWN_STYLE, EpisodeMasterLibraryCounts, ItemArtworkKind,
    ItemBadgeCounts, LogoChoice, MAX_COLLECTION_LOGO_BYTES, MAX_COLLECTION_POSTER_TEXT,
    OverlayAspectRatio, OverlayAudio, OverlayDiskEstimate, OverlayDiskUsage, OverlayFrameRate,
    OverlayHdr, OverlayResolution, OverlaySampleValues, OverlaySeriesStatus, OverlaySource,
    OverlayStreamingOriginal, OverlayTemplateShape, OverlayVideoCodec, PlexCollectionListStatus,
    PosterCountdownStyle, PosterOverlayLibraryConfig, PosterOverlayOverview,
    PosterOverlayPassProgress, PosterOverlayPreviewChoice, PosterOverlaySettings,
    PosterOverlayStatusCounts, PosterOverlayTemplate, PosterPushTarget, TEMPLATE_FIELDS,
    TEMPLATE_SPEC_VERSION, episode_overlays_offered,
};
use scryer_domain::MediaServerProvider;

impl OverlayLimitsPayload {
    pub fn current() -> Self {
        Self {
            collection_poster_text_max_chars: i32::try_from(MAX_COLLECTION_POSTER_TEXT)
                .unwrap_or(i32::MAX),
            collection_logo_max_bytes: i32::try_from(MAX_COLLECTION_LOGO_BYTES).unwrap_or(i32::MAX),
        }
    }
}

impl From<PosterCountdownStyle> for PosterCountdownStyleValue {
    fn from(value: PosterCountdownStyle) -> Self {
        match value {
            PosterCountdownStyle::CornerRibbon => Self::CornerRibbon,
            PosterCountdownStyle::CornerRibbonLeft => Self::CornerRibbonLeft,
            PosterCountdownStyle::Flag => Self::Flag,
            PosterCountdownStyle::Bookmark => Self::Bookmark,
            PosterCountdownStyle::Badge => Self::Badge,
        }
    }
}

impl From<PosterCountdownStyleValue> for PosterCountdownStyle {
    fn from(value: PosterCountdownStyleValue) -> Self {
        match value {
            PosterCountdownStyleValue::CornerRibbon => Self::CornerRibbon,
            PosterCountdownStyleValue::CornerRibbonLeft => Self::CornerRibbonLeft,
            PosterCountdownStyleValue::Flag => Self::Flag,
            PosterCountdownStyleValue::Bookmark => Self::Bookmark,
            PosterCountdownStyleValue::Badge => Self::Badge,
        }
    }
}

impl From<PosterOverlaySettings> for OverlaySettingsPayload {
    fn from(value: PosterOverlaySettings) -> Self {
        Self {
            reconcile_interval_seconds: i64::try_from(value.reconcile_interval_seconds)
                .unwrap_or(i64::MAX),
            show_deletion_dates: value.show_deletion_dates,
        }
    }
}

impl OverlayLibraryPayload {
    /// `None` for a library whose facet cannot be read, which no list of
    /// libraries shows.
    pub(crate) fn of(value: PosterOverlayLibraryConfig) -> Option<Self> {
        let facet = value.facet.ok()?;
        Some(Self {
            library_id: ID(value.library_id),
            episodes_offered: episode_overlays_offered(&facet),
            library_name: value.library_name,
            facet: facet.as_str().to_string(),
            enabled: value.enabled,
            episodes_enabled: value.episodes_enabled,
            template_id: value.template_id.map(ID),
            episode_template_id: value.episode_template_id.map(ID),
        })
    }
}

impl From<OverlayTemplateShape> for OverlayTemplateShapeValue {
    fn from(value: OverlayTemplateShape) -> Self {
        match value {
            OverlayTemplateShape::Poster => Self::Poster,
            OverlayTemplateShape::Episode => Self::Episode,
        }
    }
}

impl From<OverlayTemplateShapeValue> for OverlayTemplateShape {
    fn from(value: OverlayTemplateShapeValue) -> Self {
        match value {
            OverlayTemplateShapeValue::Poster => Self::Poster,
            OverlayTemplateShapeValue::Episode => Self::Episode,
        }
    }
}

impl From<PosterOverlayTemplate> for OverlayTemplatePayload {
    fn from(value: PosterOverlayTemplate) -> Self {
        let is_default = value.is_default();
        Self {
            id: ID(value.id),
            name: value.name,
            svg: value.svg,
            content_hash: value.content_hash,
            shape: value.shape.into(),
            countdown_style: value.countdown_style.into(),
            is_default,
            created_at: value.created_at,
            updated_at: value.updated_at,
        }
    }
}

impl From<PosterOverlayStatusCounts> for OverlayCountsPayload {
    fn from(value: PosterOverlayStatusCounts) -> Self {
        Self {
            enabled_titles: value.enabled_titles,
            rendered: value.rendered,
            failed: value.failed,
            no_artwork: value.no_artwork,
        }
    }
}

impl From<ItemBadgeCounts> for PosterItemBadgeCountsPayload {
    fn from(value: ItemBadgeCounts) -> Self {
        Self {
            kind: match value.kind {
                ItemArtworkKind::Season => PosterItemKindValue::Season,
                ItemArtworkKind::Episode => PosterItemKindValue::Episode,
            },
            badged: value.badged,
            unsupported: value.unsupported,
            skipped: value.skipped,
            changed: value.changed,
            failed: value.failed,
        }
    }
}

impl From<PosterPushTarget> for PosterPushTargetPayload {
    fn from(value: PosterPushTarget) -> Self {
        Self {
            connection_id: ID(value.connection_id),
            display_name: value.display_name,
            provider: match value.provider {
                MediaServerProvider::Plex => MediaServerProviderValue::Plex,
                MediaServerProvider::Jellyfin => MediaServerProviderValue::Jellyfin,
                MediaServerProvider::Emby => MediaServerProviderValue::Emby,
            },
            silo: value.silo,
            enabled: value.enabled,
            available: value.available,
            pushed: value.counts.pushed,
            changed: value.counts.changed,
            failed: value.counts.failed,
            item_badges: value.items.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<PosterOverlayPassProgress> for OverlayPassPayload {
    fn from(value: PosterOverlayPassProgress) -> Self {
        let count = |value: usize| i64::try_from(value).unwrap_or(i64::MAX);
        Self {
            queued: value.queued,
            running: value.running,
            total: count(value.total),
            processed: count(value.processed),
            rendered: count(value.rendered),
            failed: count(value.failed),
        }
    }
}

impl From<OverlayDiskUsage> for OverlayDiskUsagePayload {
    fn from(value: OverlayDiskUsage) -> Self {
        let long = |value: u64| Long(i64::try_from(value).unwrap_or(i64::MAX));
        Self {
            items: long(value.items),
            bytes: long(value.bytes),
        }
    }
}

impl From<OverlayDiskEstimate> for OverlayDiskEstimatePayload {
    fn from(value: OverlayDiskEstimate) -> Self {
        Self {
            library_id: ID(value.library_id),
            posters: value.posters.into(),
            episodes: value.episodes.map(Into::into),
        }
    }
}

impl From<EpisodeMasterLibraryCounts> for OverlayEpisodeMastersPayload {
    fn from(value: EpisodeMasterLibraryCounts) -> Self {
        Self {
            library_id: ID(value.library_id),
            with_file: Long(value.with_file),
            ready: Long(value.ready),
            failed: Long(value.failed),
            pending: Long(value.pending),
            top_failure_reason: value.top_failure_reason,
        }
    }
}

impl OverlayShippedTemplatePayload {
    pub fn shipped(svg: &str) -> Self {
        Self {
            svg: svg.to_string(),
            countdown_style: DEFAULT_COUNTDOWN_STYLE.into(),
        }
    }
}

impl OverlaySampleOptionsPayload {
    pub(crate) fn current() -> Self {
        fn option(token: &str, label: &str) -> OverlaySampleOptionPayload {
            OverlaySampleOptionPayload {
                token: token.to_string(),
                label: label.to_string(),
            }
        }
        Self {
            resolutions: OverlayResolution::ALL
                .iter()
                .map(|value| option(value.token(), value.label()))
                .collect(),
            hdr: OverlayHdr::ALL
                .iter()
                .map(|value| option(value.token(), value.label()))
                .collect(),
            audio: OverlayAudio::ALL
                .iter()
                .map(|value| option(value.token(), value.label()))
                .collect(),
            source: OverlaySource::ALL
                .iter()
                .map(|value| option(value.token(), value.label()))
                .collect(),
            video_codec: OverlayVideoCodec::ALL
                .iter()
                .map(|value| option(value.token(), value.label()))
                .collect(),
            series_status: OverlaySeriesStatus::ALL
                .iter()
                .map(|value| option(value.token(), value.label()))
                .collect(),
            audio_channels: CHANNEL_LAYOUTS
                .iter()
                .map(|layout| layout.to_string())
                .collect(),
            frame_rate: OverlayFrameRate::ALL
                .iter()
                .map(|value| option(value.token(), value.token()))
                .collect(),
            aspect_ratio: OverlayAspectRatio::ALL
                .iter()
                .map(|value| option(value.token(), value.label()))
                .collect(),
            streaming_original: OverlayStreamingOriginal::ALL
                .iter()
                .map(|value| option(value.token(), value.label()))
                .collect(),
        }
    }
}

impl From<PosterOverlayOverview> for OverlayOverviewPayload {
    fn from(value: PosterOverlayOverview) -> Self {
        Self {
            settings: value.settings.into(),
            libraries: value
                .libraries
                .into_iter()
                .filter_map(OverlayLibraryPayload::of)
                .collect(),
            templates: value.templates.into_iter().map(Into::into).collect(),
            counts: value.counts.into(),
            countdown_styles: value
                .countdown_styles
                .into_iter()
                .map(|(style, svg)| PosterCountdownStyleOptionPayload {
                    style: style.into(),
                    svg: svg.to_string(),
                })
                .collect(),
            template_spec_version: i32::try_from(TEMPLATE_SPEC_VERSION).unwrap_or(i32::MAX),
            template_fields: TEMPLATE_FIELDS
                .iter()
                .map(|field| field.to_string())
                .collect(),
            sample_options: OverlaySampleOptionsPayload::current(),
            pass: value.pass.into(),
        }
    }
}

impl PreviewOverlayTemplateInput {
    pub fn poster_choice(&self) -> PosterOverlayPreviewChoice {
        PosterOverlayPreviewChoice {
            facet: self.poster_facet.clone(),
            title_id: self.poster_title_id.as_ref().map(|id| id.to_string()),
            shape: self.shape.map(Into::into).unwrap_or_default(),
            countdown_style: self.countdown_style.map(Into::into),
            still_shown: self.still_shown.unwrap_or(false),
        }
    }

    pub fn sample(&self) -> OverlaySampleValues {
        OverlaySampleValues {
            resolution: self.resolution.clone(),
            hdr: self.hdr.clone(),
            audio: self.audio.clone(),
            audio_channels: self.audio_channels.clone(),
            edition: self.edition.clone(),
            series_status: self.series_status.clone(),
            video_codec: self.video_codec.clone(),
            source: self.source.clone(),
            genre: self.genre.clone(),
            lifecycle_days_left: self.lifecycle_days_left,
        }
    }
}

impl OverlayTemplateThumbnailsInput {
    pub fn sample(&self) -> OverlaySampleValues {
        OverlaySampleValues {
            resolution: self.resolution.clone(),
            hdr: self.hdr.clone(),
            audio: self.audio.clone(),
            audio_channels: self.audio_channels.clone(),
            edition: self.edition.clone(),
            series_status: self.series_status.clone(),
            video_codec: self.video_codec.clone(),
            source: self.source.clone(),
            genre: self.genre.clone(),
            lifecycle_days_left: None,
        }
    }
}

impl PlexCollectionPosterInput {
    /// The logo to draw, or why `logoSource` was refused.
    pub fn logo_choice(&self) -> Result<LogoChoice, AppError> {
        let value = self.logo_source.as_str();
        LogoChoice::parse(value).ok_or_else(|| {
            AppError::validation_refused(
                reasons::OverlayReason::CollectionLogoSourceUnknown,
                format!("\"{value}\" is not a logo source; use provider, custom or none"),
            )
        })
    }
}

impl From<PlexCollectionListStatus> for PlexCollectionListPayload {
    fn from(value: PlexCollectionListStatus) -> Self {
        let count = |value: usize| i64::try_from(value).unwrap_or(i64::MAX);
        Self {
            subscription_id: ID(value.subscription_id),
            name: value.name,
            enabled: value.enabled,
            titles: count(value.titles),
            pushed_items: count(value.pushed_items),
            failed_items: count(value.failed_items),
            last_error: value.last_error,
            provider: value.provider,
            slot: value.slot.and_then(|slot| i32::try_from(slot).ok()),
            position: value
                .position
                .and_then(|position| i32::try_from(position).ok()),
            sort_title: value.sort_title,
            poster_enabled: value.poster_enabled,
            poster_background: value.poster_background,
            poster_text: value.poster_text,
            poster_logo_available: value.poster_logo_available,
            poster_logo_source: value.poster_logo_source.as_str().to_string(),
            poster_custom_logo: value.poster_custom_logo,
        }
    }
}
