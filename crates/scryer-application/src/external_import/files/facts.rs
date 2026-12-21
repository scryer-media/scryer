use crate::release_parser::{ReleaseSource, VideoCodec, parse_release_metadata};
use crate::{
    ArrFileEvidence, ArrFileOrigin, ArrFileReleaseType, ArrReleaseRevision, AudioStreamDetail,
    MediaFileAnalysis, SubtitleStreamDetail,
};

use super::super::wire::{
    ArrayOr, FileRecord, LanguageField, MediaInfo, ObjectOr, QualityModel, Scalar,
};

/// An integer that fits `i32`; floats are not integers.
fn int32(value: Option<&Scalar<'_>>) -> Option<i32> {
    value?.as_i64()?.try_into().ok()
}

/// The object of a present field, when it is one.
fn object<T>(value: &Option<ObjectOr<T>>) -> Option<&T> {
    value.as_ref()?.0.as_ref()
}

pub(super) fn file_facts(file: &FileRecord<'_>, origin: ArrFileOrigin) -> ArrFileEvidence {
    let mut facts = ArrFileEvidence {
        origin,
        scene_name: name(file.scene_name.as_ref()),
        original_file_name: basename(file.original_file_path.as_ref()),
        date_added: file
            .date_added
            .as_ref()
            .and_then(Scalar::as_str)
            .and_then(|date| date.parse().ok()),
        indexer_flags: file.indexer_flags.as_ref().and_then(Scalar::as_i64),
        release_type: file.release_type.as_ref().and_then(release_type),
        release_group: label(file.release_group.as_ref()),
        edition: label(file.edition.as_ref()),
        ..Default::default()
    };
    facts_from_quality(&mut facts, object(&file.quality));
    if let Some(media) = object(&file.media_info) {
        (facts.media, facts.atmos) = media_info(media);
    }
    if facts.media.audio_languages.is_empty()
        && let Some(ArrayOr(Some(languages))) = &file.languages
    {
        facts.media.audio_languages = languages.iter().filter_map(LanguageField::name).collect();
    }
    prefer_named_revision(&mut facts);
    facts
}

/// Facts from a quality model, when the model is an object.
pub(super) fn facts_from_quality(facts: &mut ArrFileEvidence, model: Option<&QualityModel<'_>>) {
    let Some(model) = model else {
        return;
    };
    let quality = model.view();
    let (source, source_is_remux) = source_quality(facts.origin, quality.source);
    let modifier = label(quality.modifier);
    let modifier_id = int32(quality.modifier);
    let is_radarr = matches!(facts.origin, ArrFileOrigin::Radarr);
    if facts.source.is_none() {
        let disk = modifier
            .as_deref()
            .is_some_and(|modifier| modifier.eq_ignore_ascii_case("brdisk"))
            || (is_radarr && modifier_id == Some(4));
        let dvd_screener = is_radarr
            && source == Some(ReleaseSource::Dvd)
            && (modifier_id == Some(2)
                || modifier
                    .as_deref()
                    .is_some_and(|modifier| modifier.eq_ignore_ascii_case("screener")));
        facts.source = if disk {
            Some(ReleaseSource::BrDisk)
        } else if dvd_screener {
            Some(ReleaseSource::DvdScr)
        } else {
            source
        };
    }
    if facts.is_remux.is_none() {
        facts.is_remux = source_is_remux
            .or_else(|| {
                modifier.as_deref().and_then(|modifier| {
                    match modifier.to_ascii_lowercase().as_str() {
                        "remux" => Some(true),
                        "none" | "regional" | "screener" | "rawhd" | "brdisk" => Some(false),
                        _ => None,
                    }
                })
            })
            .or_else(|| {
                (is_radarr && matches!(modifier_id, Some(0..=5))).then(|| modifier_id == Some(5))
            })
            .or_else(|| {
                let name = label(quality.name)?;
                name.split(|c: char| !c.is_ascii_alphanumeric())
                    .any(|word| word.eq_ignore_ascii_case("remux"))
                    .then_some(true)
            });
    }
    if facts.quality.is_none() {
        facts.quality = match int32(quality.resolution) {
            Some(2160) => Some("2160p"),
            Some(1440) => Some("1440p"),
            Some(1080) => Some("1080p"),
            Some(720) => Some("720p"),
            Some(576) => Some("576p"),
            Some(540) => Some("540p"),
            Some(480) => Some("480p"),
            Some(360) => Some("360p"),
            _ => None,
        }
        .map(str::to_owned);
    }
    if facts.revision.is_none() {
        facts.revision = object(&model.revision).and_then(|revision| {
            let reported_version = int32(revision.version.as_ref());
            let real = int32(revision.real.as_ref());
            let is_repack = revision.is_repack.as_ref().and_then(Scalar::as_bool);
            if reported_version.is_none() && is_repack.is_none() && real.is_none() {
                return None;
            }
            let is_repack = is_repack.unwrap_or_default();
            Some(ArrReleaseRevision {
                version: if is_repack {
                    reported_version.unwrap_or(1).saturating_sub(1).max(1)
                } else {
                    0
                },
                is_repack,
                is_proper: false,
                reported_version,
                real,
            })
        });
        if is_radarr {
            apply_reported_proper_revision(facts);
        }
    }
}

pub(super) fn apply_reported_proper_revision(facts: &mut ArrFileEvidence) {
    if let Some(revision) = facts.revision.as_mut()
        && !revision.is_repack
        && !revision.is_proper
        && let Some(reported) = revision.reported_version
        && reported > 1
        // The normal parser keeps a named v2+ as an anime version with its own rank.
        && ![
            facts.scene_name.as_deref(),
            facts.original_file_name.as_deref(),
            facts.grabbed_release_title.as_deref(),
        ]
        .into_iter()
        .flatten()
        .any(|title| parse_release_metadata(title).anime_version.is_some_and(|version| version > 1))
    {
        revision.is_proper = true;
        revision.version = reported - 1;
    }
}

fn source_quality(
    origin: ArrFileOrigin,
    source: Option<&Scalar<'_>>,
) -> (Option<ReleaseSource>, Option<bool>) {
    let Some(source) = source else {
        return (None, None);
    };
    use ReleaseSource::*;

    let known = match (origin, source.as_i64()) {
        (ArrFileOrigin::Sonarr, Some(1 | 2)) | (ArrFileOrigin::Radarr, Some(6)) => Some(Hdtv),
        (ArrFileOrigin::Sonarr, Some(3)) | (ArrFileOrigin::Radarr, Some(7)) => Some(WebDl),
        (ArrFileOrigin::Sonarr, Some(4)) | (ArrFileOrigin::Radarr, Some(8)) => Some(WebRip),
        (_, Some(5)) => Some(Dvd),
        (ArrFileOrigin::Sonarr, Some(6)) | (ArrFileOrigin::Radarr, Some(9)) => Some(BluRay),
        (ArrFileOrigin::Sonarr, Some(7)) => return (Some(BluRay), Some(true)),
        (ArrFileOrigin::Radarr, Some(1)) => Some(Cam),
        (ArrFileOrigin::Radarr, Some(2)) => Some(Telesync),
        (ArrFileOrigin::Radarr, Some(3)) => Some(Telecine),
        (ArrFileOrigin::Radarr, Some(4)) => Some(Workprint),
        _ => None,
    };
    if known.is_some() {
        return (known, None);
    }
    let Some(text) = source.as_str() else {
        return (None, None);
    };
    match text.to_ascii_lowercase().as_str() {
        "blurayraw" if matches!(origin, ArrFileOrigin::Sonarr) => (Some(BluRay), Some(true)),
        "television" | "televisionraw" | "tv" => (Some(Hdtv), None),
        _ => (ReleaseSource::parse(text), None),
    }
}

pub(super) fn release_type(value: &Scalar<'_>) -> Option<ArrFileReleaseType> {
    use ArrFileReleaseType::*;

    if let Some(number) = value
        .as_i64()
        .or_else(|| value.as_str()?.trim().parse().ok())
    {
        return match number {
            0 => Some(Unknown),
            1 => Some(SingleEpisode),
            2 => Some(MultiEpisode),
            3 => Some(SeasonPack),
            4 => Some(MultiSeasonPack),
            _ => None,
        };
    }
    match value
        .as_str()?
        .to_ascii_lowercase()
        .replace([' ', '-', '_'], "")
        .as_str()
    {
        "unknown" => Some(Unknown),
        "singleepisode" => Some(SingleEpisode),
        "multiepisode" => Some(MultiEpisode),
        "seasonpack" => Some(SeasonPack),
        "multiseasonpack" => Some(MultiSeasonPack),
        _ => None,
    }
}

pub(super) fn prefer_named_revision(facts: &mut ArrFileEvidence) {
    let sources = [
        facts.scene_name.as_deref(),
        facts.original_file_name.as_deref(),
        facts.grabbed_release_title.as_deref(),
    ];
    for name in sources.into_iter().flatten() {
        let parsed = parse_release_metadata(name);
        if ArrReleaseRevision::has_explicit_named_revision(&parsed) {
            let revision = facts.revision.get_or_insert(ArrReleaseRevision {
                version: 0,
                reported_version: None,
                real: None,
                is_proper: false,
                is_repack: false,
            });
            revision.version = parsed.revision;
            revision.is_proper = parsed.is_proper_upload;
            revision.is_repack = parsed.is_repack;
            break;
        }
    }
}

pub(super) fn label(value: Option<&Scalar<'_>>) -> Option<String> {
    let value = value?.as_str()?.trim();
    // History may contain opaque links and paths. Only human-facing labels enter snapshots.
    (!value.is_empty()
        && value.len() <= 1024
        && !value.contains("://")
        && !value.chars().any(char::is_control))
    .then(|| value.to_owned())
}

pub(super) fn name(value: Option<&Scalar<'_>>) -> Option<String> {
    basename(value).map(|basename| stem(&basename).to_owned())
}

fn basename(value: Option<&Scalar<'_>>) -> Option<String> {
    let value = label(value)?;
    let base = value.rsplit(['/', '\\']).next()?.trim();
    if base.is_empty() || matches!(base, "." | "..") {
        return None;
    }
    Some(base.to_owned())
}

fn stem(base: &str) -> &str {
    let basename = base.rsplit_once('.').filter(|(_, extension)| {
        matches!(
            extension.to_ascii_lowercase().as_str(),
            "mkv"
                | "mp4"
                | "m4v"
                | "avi"
                | "mov"
                | "wmv"
                | "ts"
                | "m2ts"
                | "mpg"
                | "mpeg"
                | "webm"
                | "iso"
        )
    });
    basename.map_or(base, |(stem, _)| stem)
}

fn media_info(media: &MediaInfo<'_>) -> (MediaFileAnalysis, Option<bool>) {
    let (width, height) = media
        .resolution
        .as_ref()
        .and_then(Scalar::as_str)
        .and_then(|resolution| resolution.split_once(['x', 'X']))
        .map_or((None, None), |(width, height)| {
            (
                width.trim().parse::<i32>().ok(),
                height.trim().parse::<i32>().ok(),
            )
        });
    // Whether each list is an array decides the fallbacks below, whatever
    // its elements are.
    let audio_tracks = match &media.audio_streams {
        Some(ArrayOr(Some(tracks))) => Some(tracks),
        _ => None,
    };
    let subtitle_tracks = match &media.subtitle_streams {
        Some(ArrayOr(Some(tracks))) => Some(tracks),
        _ => None,
    };
    let audio_objects = || {
        audio_tracks
            .into_iter()
            .flatten()
            .filter_map(|track| track.0.as_ref())
    };
    let audio_streams: Vec<_> = audio_objects()
        .map(|track| AudioStreamDetail {
            codec: label(track.codec.as_ref()),
            profile: label(track.profile.as_ref()),
            channels: audio_channels(track.channels.as_ref()),
            language: label(track.language.as_ref()),
            name: label(track.title.as_ref()),
            bitrate_kbps: kbps(track.bitrate.as_ref()),
        })
        .collect();
    let subtitle_streams: Vec<_> = subtitle_tracks
        .into_iter()
        .flatten()
        .filter_map(|track| track.0.as_ref())
        .map(|track| SubtitleStreamDetail {
            codec: label(track.format.as_ref()).or_else(|| label(track.codec.as_ref())),
            language: label(track.language.as_ref()),
            name: label(track.title.as_ref()),
            forced: track
                .forced
                .as_ref()
                .and_then(Scalar::as_bool)
                .unwrap_or_default(),
            default: track
                .default
                .as_ref()
                .and_then(Scalar::as_bool)
                .unwrap_or_default(),
            commentary: false,
            hearing_impaired: false,
        })
        .collect();
    let (audio_codec, audio_profile, channels, audio_bitrate, audio_languages, has_multiaudio) =
        if let Some(main) = audio_streams.first() {
            (
                main.codec.clone(),
                main.profile.clone(),
                main.channels,
                main.bitrate_kbps,
                audio_streams
                    .iter()
                    .filter_map(|track| track.language.clone())
                    .collect(),
                audio_streams.len() > 1,
            )
        } else if audio_tracks.is_none() {
            (
                label(media.audio_codec.as_ref()),
                label(media.audio_profile.as_ref()),
                audio_channels(media.audio_channels.as_ref()),
                kbps(media.audio_bitrate.as_ref()),
                languages(media.audio_languages.as_ref()),
                int32(media.audio_stream_count.as_ref()).is_some_and(|count| count > 1),
            )
        } else {
            (None, None, None, None, Vec::new(), false)
        };
    let subtitle_languages = if subtitle_tracks.is_some() {
        subtitle_streams
            .iter()
            .filter_map(|track| track.language.clone())
            .collect()
    } else {
        languages(media.subtitles.as_ref())
    };
    let mut atmos = media.atmos.as_ref().and_then(Scalar::as_bool);
    if atmos != Some(true)
        && (audio_codec.as_deref().is_some_and(explicit_atmos)
            || audio_profile.as_deref().is_some_and(explicit_atmos)
            || audio_streams.iter().any(|track| {
                track.codec.as_deref().is_some_and(explicit_atmos)
                    || track.profile.as_deref().is_some_and(explicit_atmos)
            })
            || audio_objects().any(|track| {
                track.atmos.as_ref().and_then(Scalar::as_bool) == Some(true)
                    || label(track.additional_features.as_ref())
                        .as_deref()
                        .is_some_and(explicit_atmos)
            }))
    {
        atmos = Some(true);
    }
    (
        MediaFileAnalysis {
            video_codec: label(media.video_codec.as_ref())
                .as_deref()
                .and_then(VideoCodec::parse),
            video_width: width.filter(|width| *width > 0),
            video_height: height.filter(|height| *height > 0),
            video_bitrate_kbps: kbps(media.video_bitrate.as_ref()),
            video_bit_depth: int32(media.video_bit_depth.as_ref()).filter(|depth| *depth > 0),
            video_hdr_format: hdr_format(media),
            dovi_profile: int32(media.dovi_profile.as_ref())
                .and_then(|value| value.try_into().ok()),
            dovi_bl_compat_id: int32(media.dovi_bl_compat_id.as_ref())
                .and_then(|value| value.try_into().ok()),
            video_frame_rate: media
                .video_fps
                .as_ref()
                .filter(|fps| fps.as_f64().is_some_and(|fps| fps > 0.0))
                .and_then(Scalar::number_text),
            audio_codec,
            audio_profile,
            audio_channels: channels,
            audio_bitrate_kbps: audio_bitrate,
            audio_languages,
            subtitle_languages,
            subtitle_codecs: subtitle_streams
                .iter()
                .filter_map(|track| track.codec.clone())
                .collect(),
            audio_streams,
            subtitle_streams,
            has_multiaudio,
            duration_seconds: runtime_seconds(media.run_time.as_ref()),
            ..Default::default()
        },
        atmos,
    )
}

fn hdr_format(media: &MediaInfo<'_>) -> Option<String> {
    let value = label(media.video_dynamic_range_type.as_ref())
        .or_else(|| label(media.video_dynamic_range.as_ref()))?;
    let compact = value.to_ascii_uppercase().replace([' ', '-', '_'], "");
    let hdr = match compact.as_str() {
        "DV" | "DOVI" | "DOLBYVISION" | "DVSDR" | "DOLBYVISIONSDR" => "DV",
        "DVHDR10" | "DOLBYVISIONHDR10" => "DV HDR10",
        "DVHDR10+" | "DVHDR10PLUS" | "DOLBYVISIONHDR10+" | "DOLBYVISIONHDR10PLUS" => "DV HDR10+",
        "DVHLG" | "DOLBYVISIONHLG" => "DV HLG",
        "HDR10+" | "HDR10PLUS" => "HDR10+",
        "HDR10" => "HDR10",
        "HDR" => "HDR",
        "SDR" | "SDR10" | "STANDARDDYNAMICRANGE" => "SDR",
        "HLG" => "HLG",
        "PQ" => "PQ",
        _ => return None,
    };
    Some(hdr.to_owned())
}

fn languages(value: Option<&Scalar<'_>>) -> Vec<String> {
    label(value)
        .into_iter()
        .flat_map(|value| {
            value
                .split('/')
                .map(str::trim)
                .filter(|part| !part.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect()
}

fn audio_channels(value: Option<&Scalar<'_>>) -> Option<i32> {
    // Arr serializes surround layouts as decimal channel counts such as 5.1 or 7.1.
    let number = value?.as_f64()?;
    let tenths = (number * 10.0).round() as i32;
    let channels = tenths / 10 + tenths % 10;
    (channels > 0).then_some(channels)
}

fn kbps(value: Option<&Scalar<'_>>) -> Option<i32> {
    let kbps = i32::try_from(value?.as_u64()? / 1000).ok()?;
    (kbps > 0).then_some(kbps)
}

fn explicit_atmos(value: &str) -> bool {
    value
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|token| token.eq_ignore_ascii_case("atmos") || token.eq_ignore_ascii_case("joc"))
}

fn runtime_seconds(value: Option<&Scalar<'_>>) -> Option<i32> {
    let seconds = value?
        .as_str()?
        .split(':')
        .try_fold(0i32, |total, component| {
            total.checked_mul(60)?.checked_add(component.parse().ok()?)
        })?;
    (seconds > 0).then_some(seconds)
}
