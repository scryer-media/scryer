//! What a media file was produced from.
//!
//! An encode keeps its place on the upgrade ladder by being judged by its
//! source: the file it was made from, as that file's row held it. The source
//! is recorded once, when the encode is first seen, and a file encoded again
//! keeps the original source.

use std::borrow::Cow;

use chrono::{DateTime, Utc};

use crate::location::model::PersistedContentHashes;
use crate::release_parser::VideoCodec;
use crate::{ArrFileEvidence, MediaFileAnalysis, TitleMediaFile};

/// How a media file came to be produced from another file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaFileSourceKind {
    /// An encode Scryer ran from a transcode profile, placed in its
    /// original's stead.
    Transcode,
    /// An encode Scryer ran from a transcode profile, placed beside the
    /// original it was made from, which stays.
    KeptTranscode,
    /// A file a library scan found replaced in place by an encode Scryer did
    /// not run: the same path, a different size and video codec, and the same
    /// duration.
    ExternalEncode,
}

impl MediaFileSourceKind {
    pub const ALL: [Self; 3] = [Self::Transcode, Self::KeptTranscode, Self::ExternalEncode];

    /// The stored token. A stored token is a durable contract.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Transcode => "transcode",
            Self::KeptTranscode => "kept_transcode",
            Self::ExternalEncode => "external_encode",
        }
    }

    pub fn from_stored(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == value)
    }
}

/// The facts of the file a media file was produced from that judge it: its
/// size, its analysed facts and its release identity, as its row held them.
///
/// Every media file read carries these when the file has a source, so
/// scoring never needs a second read.
#[derive(Clone, Debug)]
pub struct MediaFileSourceFacts {
    pub kind: MediaFileSourceKind,
    /// Where the source file lived.
    pub file_path: String,
    pub size_bytes: i64,
    pub announced_size_bytes: Option<i64>,
    pub scan_status: crate::MediaFileScanStatus,
    /// The source's local analysis; `None` when it had none published.
    pub analysis: Option<MediaFileAnalysis>,
    pub quality_label: Option<String>,
    pub resolution: Option<String>,
    pub scene_name: Option<String>,
    pub release_group: Option<String>,
    pub source_type: Option<String>,
    pub video_codec_parsed: Option<VideoCodec>,
    pub audio_codec_parsed: Option<String>,
    pub audio_channels_parsed: Option<String>,
    pub edition: Option<String>,
    pub grabbed_release_title: Option<String>,
    pub indexer_source: Option<String>,
    pub release_hash: Option<String>,
    pub release_listing_json: Option<String>,
    pub arr_file_evidence: Option<Box<ArrFileEvidence>>,
    pub acquisition_score: Option<i32>,
    /// The transcode profile that produced the file from this source, and
    /// the profile's revision then; `None` for an external encode. Facts
    /// built for a new source leave them unset: the encode records its own.
    pub transcode_profile_id: Option<String>,
    pub transcode_profile_revision: Option<i64>,
    /// That profile's name now; `None` once the profile is removed.
    pub transcode_profile_name: Option<String>,
    /// For a transcode kept beside its original: the original is no longer
    /// among the title's files, because it was upgraded, replaced or
    /// deleted since. Read with the row; facts built for a new source leave
    /// it unset.
    pub original_replaced: bool,
}

impl MediaFileSourceFacts {
    /// The facts `file`'s row holds now, as the source of a file produced
    /// from it. A file that is itself produced from another passes its own
    /// source on, so an encode of an encode keeps the original.
    pub fn of(file: &TitleMediaFile, kind: MediaFileSourceKind) -> Self {
        if let Some(source) = file.source.as_deref() {
            return Self {
                kind,
                transcode_profile_id: None,
                transcode_profile_revision: None,
                transcode_profile_name: None,
                original_replaced: false,
                ..source.clone()
            };
        }
        Self {
            kind,
            file_path: file.file_path.clone(),
            size_bytes: file.size_bytes,
            announced_size_bytes: file.announced_size_bytes,
            scan_status: file.scan_status.clone(),
            analysis: file
                .has_published_local_analysis()
                .then(|| crate::quality::canonical::local_media_analysis(file)),
            quality_label: file.quality_label.clone(),
            resolution: file.resolution.clone(),
            scene_name: file.scene_name.clone(),
            release_group: file.release_group.clone(),
            source_type: file.source_type.clone(),
            video_codec_parsed: file.video_codec_parsed,
            audio_codec_parsed: file.audio_codec_parsed.clone(),
            audio_channels_parsed: file.audio_channels_parsed.clone(),
            edition: file.edition.clone(),
            grabbed_release_title: file.grabbed_release_title.clone(),
            indexer_source: file.indexer_source.clone(),
            release_hash: file.release_hash.clone(),
            release_listing_json: file.release_listing_json.clone(),
            arr_file_evidence: file.arr_file_evidence.clone(),
            acquisition_score: file.acquisition_score,
            transcode_profile_id: None,
            transcode_profile_revision: None,
            transcode_profile_name: None,
            original_replaced: false,
        }
    }

    /// The view an actor without privileged library access may see, matching
    /// [`TitleMediaFile::redacted_for_viewer`]: the source's file name without
    /// its directory, its quality and analysis, and none of its acquisition
    /// provenance.
    #[must_use]
    pub fn redacted_for_viewer(mut self) -> Self {
        self.file_path = crate::types::file_name_only(&self.file_path).to_string();
        self.scene_name = None;
        self.release_group = None;
        self.grabbed_release_title = None;
        self.indexer_source = None;
        self.release_hash = None;
        self.release_listing_json = None;
        self.arr_file_evidence = None;
        self.acquisition_score = None;
        self
    }
}

/// Everything recorded about what a media file was produced from: the facts
/// that judge it, and the provenance of the encode.
#[derive(Clone, Debug)]
pub struct MediaFileSource {
    pub media_file_id: String,
    pub facts: MediaFileSourceFacts,
    /// The source file's content hashes, when it had them.
    pub content_hashes: Option<PersistedContentHashes>,
    /// The source row's import source path.
    pub original_file_path: Option<String>,
    pub grabbed_at: Option<String>,
    /// The transcode profile and its revision; `None` for an external encode.
    pub transcode_profile_id: Option<String>,
    pub transcode_profile_revision: Option<i64>,
    pub executor: Option<String>,
    pub encoder_name: Option<String>,
    pub encoder_version: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub recorded_at: DateTime<Utc>,
    /// What a transcode Scryer placed was made with, written with the row
    /// it inserts. Reads of the row leave it out; it has its own read.
    pub transcode_record: Option<Box<crate::transcoding::record::TranscodeRecord>>,
}

impl MediaFileSource {
    /// `file`'s row as it is now, recorded as the source of an encode that
    /// replaced it in place without Scryer running it.
    pub fn external_encode_of(file: &TitleMediaFile, recorded_at: DateTime<Utc>) -> Self {
        let carried = file.source.is_some();
        Self {
            media_file_id: file.id.clone(),
            facts: MediaFileSourceFacts::of(file, MediaFileSourceKind::ExternalEncode),
            // A row that already has a source describes an encode; its own
            // hashes are not the original's.
            content_hashes: if carried {
                None
            } else {
                file.content_hashes.clone()
            },
            original_file_path: file.original_file_path.clone(),
            grabbed_at: file.grabbed_at.clone(),
            transcode_profile_id: None,
            transcode_profile_revision: None,
            executor: None,
            encoder_name: None,
            encoder_version: None,
            started_at: None,
            finished_at: None,
            recorded_at,
            transcode_record: None,
        }
    }
}

impl MediaFileSource {
    /// The source of `file`, for another name of the same file: a hard link
    /// of it under another title. The link is the same bytes, so it is judged
    /// by the same source; `None` when `file` has none.
    pub(crate) fn shared_with_link(
        file: &TitleMediaFile,
        recorded_at: DateTime<Utc>,
    ) -> Option<Self> {
        let facts = file.source.as_deref()?.clone();
        Some(Self {
            media_file_id: String::new(),
            transcode_profile_id: facts.transcode_profile_id.clone(),
            transcode_profile_revision: facts.transcode_profile_revision,
            facts,
            content_hashes: None,
            original_file_path: file.original_file_path.clone(),
            grabbed_at: file.grabbed_at.clone(),
            executor: None,
            encoder_name: None,
            encoder_version: None,
            started_at: None,
            finished_at: None,
            recorded_at,
            transcode_record: None,
        })
    }

    /// `original` recorded as the source of a transcode Scryer ran and placed
    /// as the media file `transcode_id`, with the record of the run that made
    /// it. An original that is itself an encode passes on its own source, so
    /// a chain stays judged by the first file.
    pub(crate) fn transcode_of(
        original: &TitleMediaFile,
        transcode_id: &str,
        job: &crate::transcoding::jobs::PlacementRequest,
        original_kept: bool,
        recorded_at: DateTime<Utc>,
        transcode_record: Option<crate::transcoding::record::TranscodeRecord>,
    ) -> Self {
        let carried = original.source.is_some();
        let kind = if original_kept {
            MediaFileSourceKind::KeptTranscode
        } else {
            MediaFileSourceKind::Transcode
        };
        Self {
            media_file_id: transcode_id.to_string(),
            facts: MediaFileSourceFacts::of(original, kind),
            content_hashes: if carried {
                None
            } else {
                original.content_hashes.clone()
            },
            original_file_path: original.original_file_path.clone(),
            grabbed_at: original.grabbed_at.clone(),
            transcode_profile_id: Some(job.profile_id.clone()),
            transcode_profile_revision: Some(job.profile_revision),
            executor: Some(job.executor.clone()),
            encoder_name: None,
            encoder_version: None,
            started_at: job.started_at,
            finished_at: Some(recorded_at),
            recorded_at,
            transcode_record: transcode_record.map(Box::new),
        }
    }
}

/// How far a re-encode's duration may drift from its source's and still be
/// the same programme: two seconds, or half a percent of a long one.
pub(crate) fn durations_match(before: i32, after: i32) -> bool {
    let tolerance = (before.max(after) / 200).max(2);
    (before - after).abs() <= tolerance
}

/// Whether a library scan that re-analysed a known file at the same path
/// found an encode of the file the row described: the size and the video
/// codec changed while the duration still matches, and the new file is no
/// better than the old. Codec and duration must be measured on both sides; a
/// missing one is no evidence.
///
/// A replacement with a larger picture or a higher video bitrate is a
/// different release, judged as itself. When either bitrate is unknown, a
/// file that grew is taken as a different release.
pub(crate) fn is_external_encode(
    before: &TitleMediaFile,
    new_size_bytes: i64,
    after: &MediaFileAnalysis,
) -> bool {
    let larger = |old: Option<i32>, new: Option<i32>| matches!((old, new), (Some(old), Some(new)) if new > old);
    let no_better_picture = !larger(before.video_width, after.video_width)
        && !larger(before.video_height, after.video_height);
    let no_higher_bitrate = match (before.video_bitrate_kbps, after.video_bitrate_kbps) {
        (Some(old), Some(new)) => new <= old,
        _ => new_size_bytes < before.size_bytes,
    };
    before.has_published_local_analysis()
        && before.size_bytes != new_size_bytes
        && matches!(
            (before.video_codec, after.video_codec),
            (Some(old), Some(new)) if old != new
        )
        && matches!(
            (before.duration_seconds, after.duration_seconds),
            (Some(old), Some(new)) if old > 0 && durations_match(old, new)
        )
        && no_better_picture
        && no_higher_bitrate
}

impl TitleMediaFile {
    /// The file as the upgrade ladder judges it: its source's size, analysed
    /// facts and release identity when it was produced from another file,
    /// otherwise the file itself.
    pub(crate) fn ladder_view(&self) -> Cow<'_, TitleMediaFile> {
        let Some(source) = self.source.as_deref() else {
            return Cow::Borrowed(self);
        };
        let mut view = self.clone();
        view.source = None;
        view.file_path.clone_from(&source.file_path);
        view.size_bytes = source.size_bytes;
        view.announced_size_bytes = source.announced_size_bytes;
        view.scan_status.clone_from(&source.scan_status);
        let analysis = source.analysis.clone().unwrap_or_default();
        view.analysis_details = analysis.details;
        view.video_codec = analysis.video_codec;
        view.video_width = analysis.video_width;
        view.video_height = analysis.video_height;
        view.video_bitrate_kbps = analysis.video_bitrate_kbps;
        view.video_bit_depth = analysis.video_bit_depth;
        view.video_hdr_format = analysis.video_hdr_format;
        view.dovi_profile = analysis.dovi_profile;
        view.dovi_bl_compat_id = analysis.dovi_bl_compat_id;
        view.video_frame_rate = analysis.video_frame_rate;
        view.video_profile = analysis.video_profile;
        view.audio_codec = analysis.audio_codec;
        view.audio_profile = analysis.audio_profile;
        view.audio_channels = analysis.audio_channels;
        view.audio_bitrate_kbps = analysis.audio_bitrate_kbps;
        view.audio_languages = analysis.audio_languages;
        view.audio_streams = analysis.audio_streams;
        view.subtitle_languages = analysis.subtitle_languages;
        view.subtitle_codecs = analysis.subtitle_codecs;
        view.subtitle_streams = analysis.subtitle_streams;
        view.has_multiaudio = analysis.has_multiaudio;
        view.duration_seconds = analysis.duration_seconds;
        view.num_chapters = analysis.num_chapters;
        view.container_format = analysis.container_format;
        view.quality_label.clone_from(&source.quality_label);
        view.resolution.clone_from(&source.resolution);
        view.scene_name.clone_from(&source.scene_name);
        view.release_group.clone_from(&source.release_group);
        view.source_type.clone_from(&source.source_type);
        view.video_codec_parsed = source.video_codec_parsed;
        view.audio_codec_parsed
            .clone_from(&source.audio_codec_parsed);
        view.audio_channels_parsed
            .clone_from(&source.audio_channels_parsed);
        view.edition.clone_from(&source.edition);
        view.grabbed_release_title
            .clone_from(&source.grabbed_release_title);
        view.indexer_source.clone_from(&source.indexer_source);
        view.release_hash.clone_from(&source.release_hash);
        view.release_listing_json
            .clone_from(&source.release_listing_json);
        view.arr_file_evidence.clone_from(&source.arr_file_evidence);
        view.acquisition_score = source.acquisition_score;
        Cow::Owned(view)
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;

    #[test]
    fn kinds_round_trip_through_their_stored_tokens() {
        for kind in MediaFileSourceKind::ALL {
            assert_eq!(MediaFileSourceKind::from_stored(kind.as_str()), Some(kind));
        }
        assert_eq!(MediaFileSourceKind::from_stored("unknown"), None);
    }

    fn scanned(size: i64, codec: VideoCodec, duration: i32) -> TitleMediaFile {
        TitleMediaFile {
            id: "file-1".into(),
            file_path: "/synthetic/Sample.Film.2001.mkv".into(),
            size_bytes: size,
            scan_status: crate::MediaFileScanStatus::Scanned,
            video_codec: Some(codec),
            duration_seconds: Some(duration),
            ..TitleMediaFile::default()
        }
    }

    fn analysis(codec: Option<VideoCodec>, duration: Option<i32>) -> MediaFileAnalysis {
        MediaFileAnalysis {
            video_codec: codec,
            duration_seconds: duration,
            ..MediaFileAnalysis::default()
        }
    }

    #[test]
    fn an_encode_changes_size_and_codec_and_keeps_the_duration() {
        let before = scanned(8_000, VideoCodec::H264, 6_000);
        assert!(is_external_encode(
            &before,
            3_000,
            &analysis(Some(VideoCodec::Av1), Some(6_001))
        ));
        // Same codec: a re-download or repair, not an encode.
        assert!(!is_external_encode(
            &before,
            3_000,
            &analysis(Some(VideoCodec::H264), Some(6_000))
        ));
        // A file that grew, with no bitrate to compare, is a different release.
        assert!(!is_external_encode(
            &before,
            9_000,
            &analysis(Some(VideoCodec::Av1), Some(6_000))
        ));
        // Same size: nothing was replaced.
        assert!(!is_external_encode(
            &before,
            8_000,
            &analysis(Some(VideoCodec::Av1), Some(6_000))
        ));
        // A different programme.
        assert!(!is_external_encode(
            &before,
            3_000,
            &analysis(Some(VideoCodec::Av1), Some(5_000))
        ));
        // Unmeasured facts are no evidence.
        assert!(!is_external_encode(
            &before,
            3_000,
            &analysis(None, Some(6_000))
        ));
        assert!(!is_external_encode(
            &before,
            3_000,
            &analysis(Some(VideoCodec::Av1), None)
        ));
        let unanalysed = TitleMediaFile {
            scan_status: crate::MediaFileScanStatus::Pending,
            ..before
        };
        assert!(!is_external_encode(
            &unanalysed,
            3_000,
            &analysis(Some(VideoCodec::Av1), Some(6_000))
        ));
    }

    #[test]
    fn duration_tolerance_grows_with_length() {
        assert!(durations_match(100, 102));
        assert!(!durations_match(100, 103));
        assert!(durations_match(7_200, 7_236));
        assert!(!durations_match(7_200, 7_237));
    }

    #[test]
    fn an_encode_of_an_encode_keeps_the_original_source() {
        let original = TitleMediaFile {
            scene_name: Some("Sample.Film.2001.1080p.BluRay.REMUX-SYNTH".into()),
            ..scanned(30_000, VideoCodec::H264, 6_000)
        };
        let first = MediaFileSourceFacts::of(&original, MediaFileSourceKind::ExternalEncode);
        let encode = TitleMediaFile {
            source: Some(Box::new(first)),
            scene_name: Some("renamed".into()),
            ..scanned(8_000, VideoCodec::H265, 6_000)
        };
        let second = MediaFileSource::external_encode_of(&encode, Utc::now());
        assert_eq!(second.facts.size_bytes, 30_000);
        assert_eq!(
            second.facts.scene_name.as_deref(),
            Some("Sample.Film.2001.1080p.BluRay.REMUX-SYNTH")
        );
        assert_eq!(
            second
                .facts
                .analysis
                .as_ref()
                .and_then(|analysis| analysis.video_codec),
            Some(VideoCodec::H264)
        );
    }

    #[test]
    fn the_ladder_view_is_the_source_and_a_file_without_one_is_itself() {
        let plain = scanned(8_000, VideoCodec::H264, 6_000);
        assert!(matches!(plain.ladder_view(), Cow::Borrowed(_)));

        let original = TitleMediaFile {
            quality_label: Some("1080p".into()),
            release_group: Some("SYNTH".into()),
            announced_size_bytes: Some(31_000),
            ..scanned(30_000, VideoCodec::H264, 6_000)
        };
        let encode = TitleMediaFile {
            source: Some(Box::new(MediaFileSourceFacts::of(
                &original,
                MediaFileSourceKind::ExternalEncode,
            ))),
            ..scanned(8_000, VideoCodec::Av1, 6_000)
        };
        let view = encode.ladder_view();
        assert_eq!(view.size_bytes, 30_000);
        assert_eq!(view.announced_size_bytes, Some(31_000));
        assert_eq!(view.video_codec, Some(VideoCodec::H264));
        assert_eq!(view.quality_label.as_deref(), Some("1080p"));
        assert_eq!(view.release_group.as_deref(), Some("SYNTH"));
        assert_eq!(view.id, encode.id);
        assert!(view.source.is_none());
    }

    #[test]
    fn a_cutoff_summary_carries_the_source_and_a_file_without_one_itself() {
        let plain = TitleMediaFile {
            quality_label: Some("720p".into()),
            resolution: Some("720p".into()),
            ..scanned(8_000, VideoCodec::Av1, 6_000)
        };
        let summary = crate::MediaFileCutoffSummary::from(&plain);
        assert_eq!(summary.quality_label.as_deref(), Some("720p"));
        assert_eq!(summary.resolution.as_deref(), Some("720p"));

        let original = TitleMediaFile {
            quality_label: Some("2160p".into()),
            resolution: Some("2160p".into()),
            ..scanned(30_000, VideoCodec::H265, 6_000)
        };
        let encode = TitleMediaFile {
            source: Some(Box::new(MediaFileSourceFacts::of(
                &original,
                MediaFileSourceKind::Transcode,
            ))),
            ..plain
        };
        let summary = crate::MediaFileCutoffSummary::from(&encode);
        assert_eq!(summary.quality_label.as_deref(), Some("2160p"));
        assert_eq!(summary.resolution.as_deref(), Some("2160p"));
        assert_eq!(summary.id, encode.id);
    }
}
