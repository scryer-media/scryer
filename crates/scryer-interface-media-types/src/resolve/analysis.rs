use crate::types::Long;
use crate::types::analysis::*;

impl From<MediaDiscSelectionInput> for scryer_media_types::DiscSelection {
    fn from(value: MediaDiscSelectionInput) -> Self {
        Self {
            title_id: value.title_id,
            episode_mappings: value
                .episode_mappings
                .unwrap_or_default()
                .into_iter()
                .map(Into::into)
                .collect(),
        }
    }
}

impl From<MediaDiscEpisodeMappingInput> for scryer_media_types::DiscEpisodeMapping {
    fn from(value: MediaDiscEpisodeMappingInput) -> Self {
        Self {
            disc_title_id: value.disc_title_id,
            episode_ids: vec![value.episode_id.to_string()],
        }
    }
}

impl From<scryer_media_types::Provenance> for MediaProvenanceValue {
    fn from(value: scryer_media_types::Provenance) -> Self {
        match value {
            scryer_media_types::Provenance::Unknown => Self::Unknown,
            scryer_media_types::Provenance::Container => Self::Container,
            scryer_media_types::Provenance::Bitstream => Self::Bitstream,
            scryer_media_types::Provenance::Observed => Self::Observed,
            scryer_media_types::Provenance::Estimated => Self::Estimated,
            scryer_media_types::Provenance::Legacy => Self::Legacy,
        }
    }
}

impl From<scryer_media_types::ProbeStatus> for MediaProbeStatusValue {
    fn from(value: scryer_media_types::ProbeStatus) -> Self {
        match value {
            scryer_media_types::ProbeStatus::Unknown => Self::Unknown,
            scryer_media_types::ProbeStatus::Complete => Self::Complete,
            scryer_media_types::ProbeStatus::Incomplete => Self::Incomplete,
            scryer_media_types::ProbeStatus::Unsupported => Self::Unsupported,
            scryer_media_types::ProbeStatus::Encrypted => Self::Encrypted,
            scryer_media_types::ProbeStatus::Malformed => Self::Malformed,
        }
    }
}

impl From<scryer_media_types::StreamKind> for MediaStreamKindValue {
    fn from(value: scryer_media_types::StreamKind) -> Self {
        match value {
            scryer_media_types::StreamKind::Video => Self::Video,
            scryer_media_types::StreamKind::Audio => Self::Audio,
            scryer_media_types::StreamKind::Subtitle => Self::Subtitle,
        }
    }
}

impl From<scryer_media_types::AnalysisAttempt> for MediaAnalysisAttemptPayload {
    fn from(value: scryer_media_types::AnalysisAttempt) -> Self {
        Self {
            revision: i64::from(value.revision),
            attempted_at: value.attempted_at,
            succeeded: value.succeeded,
            report: value.report.into(),
            disc: value.disc.map(Into::into),
        }
    }
}

#[test]
pub(crate) fn stereo_boolean_survives_storage_and_api_projection() {
    let mut details: scryer_media_types::AnalysisDetails = serde_json::from_str("{}").unwrap();
    assert!(!MediaAnalysisDetailsPayload::from(details.clone()).is_3d);
    details.streams.push(scryer_media_types::StreamDetail {
        metadata: scryer_media_types::StreamMetadata {
            is_3d: true,
            ..Default::default()
        },
        ..Default::default()
    });
    let restored: scryer_media_types::AnalysisDetails =
        serde_json::from_str(&serde_json::to_string(&details).unwrap()).unwrap();
    assert!(MediaAnalysisDetailsPayload::from(restored).is_3d);
}

#[test]
pub(crate) fn analysis_attempt_projection_keeps_failure_separate_and_exposes_typed_fields() {
    let legacy: scryer_media_types::AnalysisAttempt = serde_json::from_value(serde_json::json!({
        "revision": 1, "attempted_at": "2026-09-08T00:00:00Z", "succeeded": false,
        "report": { "status": "incomplete" }
    }))
    .unwrap();
    assert!(legacy.disc.is_none());
    assert_eq!(
        legacy.report.status,
        scryer_media_types::ProbeStatus::Incomplete
    );
    let attempt = scryer_media_types::AnalysisAttempt {
        revision: 3,
        attempted_at: "2026-09-08T12:00:00Z".into(),
        succeeded: false,
        disc: Some(scryer_media_types::DiscMetadata {
            titles: vec![scryer_media_types::DiscTitle {
                id: "00077".into(),
                ..Default::default()
            }],
            ..Default::default()
        }),
        report: scryer_media_types::ProbeReport {
            status: scryer_media_types::ProbeStatus::Encrypted,
            warnings: vec![scryer_media_types::ProbeWarning {
                code: "encrypted_payload".into(),
                message: "The title payload is encrypted".into(),
                ..Default::default()
            }],
            ..Default::default()
        },
    };
    let payload = MediaAnalysisAttemptPayload::from(attempt);
    assert_eq!(payload.revision, 3);
    assert!(!payload.succeeded);
    assert_eq!(payload.report.status, MediaProbeStatusValue::Encrypted);
    assert_eq!(payload.report.warnings[0].code, "encrypted_payload");
    assert_eq!(payload.disc.as_ref().unwrap().titles[0].id, "00077");
    let schema = graphql_turbo::Schema::build(
        payload,
        graphql_turbo::EmptyMutation,
        graphql_turbo::EmptySubscription,
    )
    .int_width(graphql_turbo::IntWidth::Bits64)
    .finish()
    .expect("the schema is valid")
    .sdl();
    for field in [
        "attemptedAt: String!",
        "succeeded: Boolean!",
        "report: MediaProbeReportPayload!",
        "disc: MediaDiscMetadataPayload",
        "status: MediaProbeStatusValue!",
        "warnings: [MediaProbeWarningPayload!]!",
    ] {
        assert!(
            schema.contains(field),
            "missing typed field {field}: {schema}"
        );
    }
}

impl From<scryer_media_types::ProbeReport> for MediaProbeReportPayload {
    fn from(value: scryer_media_types::ProbeReport) -> Self {
        Self {
            status: value.status.into(),
            bytes_read: Long::from(i64::try_from(value.bytes_read).unwrap_or(i64::MAX)),
            seeks: Long::from(i64::try_from(value.seeks).unwrap_or(i64::MAX)),
            elapsed_ms: Long::from(i64::try_from(value.elapsed_ms).unwrap_or(i64::MAX)),
            budget_exhausted: value.budget_exhausted,
            warnings: value
                .warnings
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<scryer_media_types::DvdNavigationWarning> for MediaDvdNavigationWarningValue {
    fn from(value: scryer_media_types::DvdNavigationWarning) -> Self {
        use scryer_media_types::DvdNavigationWarning as Warning;
        match value {
            Warning::DynamicNavigation => Self::DynamicNavigation,
            Warning::ProgramChainsNotLinked => Self::ProgramChainsNotLinked,
            Warning::ProgramChainRevisited => Self::ProgramChainRevisited,
            Warning::ProgramChainLoop => Self::ProgramChainLoop,
            Warning::ProgramChainAngles => Self::ProgramChainAngles,
            Warning::ProgramChainStreamsDiffer => Self::ProgramChainStreamsDiffer,
            Warning::InteractiveProgramChain => Self::InteractiveProgramChain,
            Warning::ProgramChainCommands => Self::ProgramChainCommands,
            Warning::InterleavedAngles => Self::InterleavedAngles,
            Warning::CellNavigation => Self::CellNavigation,
        }
    }
}

impl From<scryer_media_types::UnsupportedTitleCause> for MediaUnsupportedTitleCauseValue {
    fn from(value: scryer_media_types::UnsupportedTitleCause) -> Self {
        use scryer_media_types::UnsupportedTitleCause as Cause;
        match value {
            Cause::HoldsOnStill => Self::HoldsOnStill,
            Cause::ClipTracksDiffer => Self::ClipTracksDiffer,
            Cause::ClipDescriptionUnusable => Self::ClipDescriptionUnusable,
            Cause::ClipFormatsDiffer => Self::ClipFormatsDiffer,
            Cause::ClipUnsupported => Self::ClipUnsupported,
            Cause::Unknown => Self::Unknown,
        }
    }
}

#[test]
pub(crate) fn a_probe_warning_names_its_dvd_navigation_cause() {
    use scryer_media_types::DvdNavigationWarning;
    let payload = |code: &str| {
        MediaProbeWarningPayload::from(scryer_media_types::ProbeWarning {
            code: code.into(),
            ..Default::default()
        })
    };
    for known in DvdNavigationWarning::ALL {
        let found = payload(known.code());
        assert_eq!(found.dvd_navigation, Some(known.into()));
        assert_eq!(found.code, known.code());
    }
    for other in ["bluray_still", "dvd_something_later"] {
        assert_eq!(payload(other).dvd_navigation, None, "{other}");
    }
    let schema = graphql_turbo::Schema::build(
        payload("dvd_pgc_loop"),
        graphql_turbo::EmptyMutation,
        graphql_turbo::EmptySubscription,
    )
    .int_width(graphql_turbo::IntWidth::Bits64)
    .finish()
    .expect("the schema is valid")
    .sdl();
    assert!(schema.contains("dvdNavigation: MediaDvdNavigationWarningValue"));
    for value in [
        "DYNAMIC_NAVIGATION",
        "PROGRAM_CHAINS_NOT_LINKED",
        "PROGRAM_CHAIN_REVISITED",
        "PROGRAM_CHAIN_LOOP",
        "PROGRAM_CHAIN_ANGLES",
        "PROGRAM_CHAIN_STREAMS_DIFFER",
        "INTERACTIVE_PROGRAM_CHAIN",
        "PROGRAM_CHAIN_COMMANDS",
        "INTERLEAVED_ANGLES",
        "CELL_NAVIGATION",
    ] {
        assert!(schema.contains(value), "missing {value}: {schema}");
    }
}

impl From<scryer_media_types::ProbeWarning> for MediaProbeWarningPayload {
    fn from(value: scryer_media_types::ProbeWarning) -> Self {
        Self {
            dvd_navigation: scryer_media_types::DvdNavigationWarning::from_code(&value.code)
                .map(Into::into),
            code: value.code,
            message: value.message,
            stream_id: value.stream_id,
            offset: value
                .offset
                .map(|value| Long::from(i64::try_from(value).unwrap_or(i64::MAX))),
            declared_extent: value.declared_extent.map(Into::into),
        }
    }
}

impl From<scryer_media_types::DeclaredExtent> for MediaDeclaredExtentPayload {
    fn from(value: scryer_media_types::DeclaredExtent) -> Self {
        let long = |value: u64| Long::from(i64::try_from(value).unwrap_or(i64::MAX));
        Self {
            structure: value.structure.into(),
            declared_end: long(value.declared_end),
            file_length: long(value.file_length),
            missing_bytes: long(value.missing_bytes()),
        }
    }
}

impl From<scryer_media_types::ExtentStructure> for MediaExtentStructureValue {
    fn from(value: scryer_media_types::ExtentStructure) -> Self {
        use scryer_media_types::ExtentStructure;
        match value {
            ExtentStructure::MatroskaSegment => Self::MatroskaSegment,
            ExtentStructure::MatroskaSeekEntry => Self::MatroskaSeekEntry,
            ExtentStructure::Mp4TopLevelBox => Self::Mp4TopLevelBox,
            ExtentStructure::Mp4SampleTable => Self::Mp4SampleTable,
            ExtentStructure::RiffSize => Self::RiffSize,
            ExtentStructure::AviMovi => Self::AviMovi,
            ExtentStructure::AviIndex => Self::AviIndex,
            _ => Self::Unknown,
        }
    }
}

impl From<scryer_media_types::StructuralDiagnostics> for MediaStructuralDiagnosticsPayload {
    fn from(value: scryer_media_types::StructuralDiagnostics) -> Self {
        fn long(value: u64) -> Long {
            Long::from(i64::try_from(value).unwrap_or(i64::MAX))
        }
        Self {
            report: value.report.into(),
            source_length: long(value.source_length),
            coverage: value
                .coverage
                .into_iter()
                .map(|range| MediaDiagnosticCoveragePayload {
                    offset: long(range.offset),
                    length: long(range.length),
                })
                .collect(),
            coverage_truncated: value.coverage_truncated,
            warnings_truncated: value.warnings_truncated,
            packets_sampled: long(value.packets_sampled),
            frame_headers_sampled: long(value.frame_headers_sampled),
            checks: value.checks,
        }
    }
}

impl From<scryer_media_types::Rational> for MediaRationalPayload {
    fn from(value: scryer_media_types::Rational) -> Self {
        Self {
            numerator: Long::from(value.numerator),
            denominator: Long::from(i64::try_from(value.denominator).unwrap_or(i64::MAX)),
        }
    }
}

impl From<scryer_media_types::StreamDisposition> for MediaStreamDispositionPayload {
    fn from(value: scryer_media_types::StreamDisposition) -> Self {
        Self {
            default: value.default,
            forced: value.forced,
            original: value.original,
            commentary: value.commentary,
            hearing_impaired: value.hearing_impaired,
            visual_impaired: value.visual_impaired,
            attached_picture: value.attached_picture,
            still_image: value.still_image,
        }
    }
}

impl From<scryer_media_types::ColorMetadata> for MediaColorMetadataPayload {
    fn from(value: scryer_media_types::ColorMetadata) -> Self {
        Self {
            primaries: value.primaries,
            transfer: value.transfer,
            matrix: value.matrix,
            full_range: value.full_range,
            provenance: value.provenance.into(),
            mastering_display: value.mastering_display.map(|value| value.into()),
            content_light: value.content_light.map(|value| value.into()),
        }
    }
}

impl From<scryer_media_types::MasteringDisplay> for MediaMasteringDisplayPayload {
    fn from(value: scryer_media_types::MasteringDisplay) -> Self {
        Self {
            red_x: value.red_x,
            red_y: value.red_y,
            green_x: value.green_x,
            green_y: value.green_y,
            blue_x: value.blue_x,
            blue_y: value.blue_y,
            white_x: value.white_x,
            white_y: value.white_y,
            min_luminance: value.min_luminance,
            max_luminance: value.max_luminance,
        }
    }
}

impl From<scryer_media_types::ContentLight> for MediaContentLightPayload {
    fn from(value: scryer_media_types::ContentLight) -> Self {
        Self {
            max_cll: value.max_cll,
            max_fall: value.max_fall,
        }
    }
}

impl From<scryer_media_types::DolbyVision> for MediaDolbyVisionPayload {
    fn from(value: scryer_media_types::DolbyVision) -> Self {
        Self {
            profile: value.profile,
            level: value.level,
            base_layer_compatibility_id: value.base_layer_compatibility_id,
            rpu_present: value.rpu_present,
            enhancement_layer_present: value.enhancement_layer_present,
            base_layer_present: value.base_layer_present,
        }
    }
}

impl From<scryer_media_types::HdrCapabilities> for MediaHdrCapabilitiesPayload {
    fn from(value: scryer_media_types::HdrCapabilities) -> Self {
        Self {
            dolby_vision: value.dolby_vision,
            hdr10plus: value.hdr10plus,
            hdr10: value.hdr10,
            hlg: value.hlg,
            pq: value.pq,
            dovi: value.dovi.map(|value| value.into()),
        }
    }
}

impl From<scryer_media_types::StreamMetadata> for MediaStreamMetadataPayload {
    fn from(value: scryer_media_types::StreamMetadata) -> Self {
        Self {
            id: value.id,
            program_id: value.program_id,
            original_language: value.original_language,
            language_provenance: value.language_provenance.into(),
            disposition: value.disposition.into(),
            duration_seconds: value.duration_seconds,
            bitrate_bps: value
                .bitrate_bps
                .map(|value| Long::from(i64::try_from(value).unwrap_or(i64::MAX))),
            bitrate_provenance: value.bitrate_provenance.into(),
            estimated_bitrate_bps: value
                .estimated_bitrate_bps
                .map(|value| Long::from(i64::try_from(value).unwrap_or(i64::MAX))),
            sample_rate: value.sample_rate,
            sample_format: value.sample_format,
            sample_bit_depth: value.sample_bit_depth,
            channel_layout: value.channel_layout,
            pixel_format: value.pixel_format,
            profile: value.profile,
            level: value.level,
            bit_depth: value.bit_depth,
            field_order: value.field_order,
            sample_aspect_ratio: value.sample_aspect_ratio.map(|value| value.into()),
            display_aspect_ratio: value.display_aspect_ratio.map(|value| value.into()),
            rotation_degrees: value.rotation_degrees,
            declared_frame_rate: value.declared_frame_rate.map(|value| value.into()),
            observed_frame_rate: value.observed_frame_rate.map(|value| value.into()),
            variable_frame_rate: value.variable_frame_rate,
            color: value.color.into(),
            hdr: value.hdr.into(),
        }
    }
}

impl From<scryer_media_types::StreamDetail> for MediaStreamDetailPayload {
    fn from(value: scryer_media_types::StreamDetail) -> Self {
        let inferred_language = matches!(value.kind, scryer_media_types::StreamKind::Audio)
            .then(|| {
                scryer_application::inferred_audio_track_language(
                    value.language.as_deref(),
                    value.name.as_deref(),
                )
            })
            .flatten();
        Self {
            kind: value.kind.into(),
            codec: value.codec.map(String::from),
            width: value.width,
            height: value.height,
            channels: value.channels,
            language: value.language,
            inferred_language,
            name: value.name,
            metadata: value.metadata.into(),
        }
    }
}

impl From<scryer_media_types::Chapter> for MediaChapterPayload {
    fn from(value: scryer_media_types::Chapter) -> Self {
        Self {
            id: value.id,
            title: value.title,
            start_seconds: value.start_seconds,
            end_seconds: value.end_seconds,
        }
    }
}

impl From<scryer_media_types::Attachment> for MediaAttachmentPayload {
    fn from(value: scryer_media_types::Attachment) -> Self {
        Self {
            id: value.id,
            name: value.name,
            media_type: value.media_type,
            size_bytes: Long::from(i64::try_from(value.size_bytes).unwrap_or(i64::MAX)),
        }
    }
}

impl From<scryer_media_types::CaptionService> for MediaCaptionServicePayload {
    fn from(value: scryer_media_types::CaptionService) -> Self {
        Self {
            stream_id: value.stream_id,
            standard: value.standard,
            service_number: value.service_number,
            language: value.language,
        }
    }
}

impl From<scryer_media_types::Program> for MediaProgramPayload {
    fn from(value: scryer_media_types::Program) -> Self {
        Self {
            id: value.id,
            name: value.name,
            stream_ids: value.stream_ids,
            duration_seconds: value.duration_seconds,
        }
    }
}

impl From<scryer_media_types::DiscSegment> for MediaDiscSegmentPayload {
    fn from(value: scryer_media_types::DiscSegment) -> Self {
        Self {
            path: value.path,
            in_seconds: value.in_seconds,
            out_seconds: value.out_seconds,
            angle: value.angle,
            sequence_id: value.sequence_id.map(i32::from),
        }
    }
}

impl From<scryer_media_types::DiscTitle> for MediaDiscTitlePayload {
    fn from(value: scryer_media_types::DiscTitle) -> Self {
        Self {
            id: value.id,
            aliases: value.aliases,
            duration_seconds: value.duration_seconds,
            angle_count: value.angle_count,
            segments: value
                .segments
                .into_iter()
                .map(|value| value.into())
                .collect(),
            chapters: value
                .chapters
                .into_iter()
                .map(|value| value.into())
                .collect(),
            streams: value
                .streams
                .into_iter()
                .map(|value| value.into())
                .collect(),
            report: value.report.into(),
        }
    }
}

impl From<scryer_media_types::DiscEpisodeMapping> for MediaDiscEpisodeMappingPayload {
    fn from(value: scryer_media_types::DiscEpisodeMapping) -> Self {
        Self {
            disc_title_id: value.disc_title_id,
            episode_ids: value.episode_ids,
        }
    }
}

impl From<scryer_media_types::DiscSelection> for MediaDiscSelectionPayload {
    fn from(value: scryer_media_types::DiscSelection) -> Self {
        Self {
            title_id: value.title_id,
            episode_mappings: value
                .episode_mappings
                .into_iter()
                .map(|value| value.into())
                .collect(),
        }
    }
}

impl From<scryer_media_types::DiscMetadata> for MediaDiscMetadataPayload {
    fn from(value: scryer_media_types::DiscMetadata) -> Self {
        Self {
            disc_type: value.disc_type,
            filesystem: value.filesystem,
            volume_label: value.volume_label,
            titles: value.titles.into_iter().map(|value| value.into()).collect(),
            selected_title_id: value.selected_title_id,
            automatic_selection: value.automatic_selection,
            selection: value.selection.into(),
        }
    }
}

impl From<scryer_media_types::AnalysisDetails> for MediaAnalysisDetailsPayload {
    fn from(value: scryer_media_types::AnalysisDetails) -> Self {
        Self {
            is_3d: value.is_3d(),
            revision: value.revision,
            duration_seconds: value.duration_seconds,
            duration_provenance: value.duration_provenance.into(),
            overall_bitrate_bps: value
                .overall_bitrate_bps
                .map(|value| Long::from(i64::try_from(value).unwrap_or(i64::MAX))),
            selected_video_id: value.selected_video_id,
            selected_program_id: value.selected_program_id,
            streams: value
                .streams
                .into_iter()
                .map(|value| value.into())
                .collect(),
            programs: value
                .programs
                .into_iter()
                .map(|value| value.into())
                .collect(),
            chapters: value
                .chapters
                .into_iter()
                .map(|value| value.into())
                .collect(),
            attachments: value
                .attachments
                .into_iter()
                .map(|value| value.into())
                .collect(),
            caption_services: value
                .caption_services
                .into_iter()
                .map(|value| value.into())
                .collect(),
            disc: value.disc.map(|value| value.into()),
            report: value.report.into(),
        }
    }
}
