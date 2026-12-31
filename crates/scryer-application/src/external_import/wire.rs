//! Sonarr and Radarr API records, decoded straight from the body.
//!
//! The source is another application's API, so every field is read
//! leniently, the way the importer always has: a field of an unexpected type
//! counts as absent, and a list element that is not an object is skipped.
//! Fields the importer does not use are skipped in place by the decoder and
//! never allocated; strings borrow from the body until they are kept.

use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;

use serde::Deserialize;
use serde::de::{self, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

use super::ArrSettingValue;
pub(super) use scryer_codec::json::lenient::{Array, OptionalObject, Scalar, Sent, Shaped};
use scryer_codec::json::lenient::{Leftovers, SentField, present, sent_owned, sent_scalar};
use scryer_codec::lenient_record;

pub(super) type Field<'a> = Option<Scalar<'a>>;

pub(super) fn trimmed_string(value: &Field<'_>) -> Option<String> {
    value
        .as_ref()
        .and_then(Scalar::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

pub(super) fn str_or_number(value: &Field<'_>) -> Option<String> {
    match value.as_ref()? {
        Scalar::Str(text) if !text.trim().is_empty() => Some(text.trim().to_string()),
        number @ (Scalar::Int(_) | Scalar::UInt(_) | Scalar::Float(_)) => number.number_text(),
        Scalar::Str(_) | Scalar::Bool(_) | Scalar::Null | Scalar::Composite => None,
    }
}

/// `true`/`false`, the strings `true 1 yes on` / `false 0 no off`, or the
/// integers 1 and 0.
pub(super) fn bool_like(value: &Field<'_>) -> Option<bool> {
    match value.as_ref()? {
        Scalar::Bool(value) => Some(*value),
        Scalar::Str(text) => match text.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Some(true),
            "false" | "0" | "no" | "off" => Some(false),
            _ => None,
        },
        number @ (Scalar::Int(_) | Scalar::UInt(_)) => match number.as_i64() {
            Some(1) => Some(true),
            Some(0) => Some(false),
            _ => None,
        },
        Scalar::Float(_) | Scalar::Null | Scalar::Composite => None,
    }
}

pub(super) fn i64_field(value: &Field<'_>) -> Option<i64> {
    value.as_ref().and_then(Scalar::as_i64)
}

pub(super) fn i32_field(value: &Field<'_>) -> Option<i32> {
    i64_field(value).and_then(|value| value.try_into().ok())
}

pub(super) fn bool_field(value: &Field<'_>) -> Option<bool> {
    value.as_ref().and_then(Scalar::as_bool)
}

/// Integers and integer strings of a list; anything else in it is skipped.
pub(super) fn i64_list(values: &Option<Array<Field<'_>>>) -> Vec<i64> {
    let Some(Array::Items(values)) = values else {
        return Vec::new();
    };
    values
        .iter()
        .filter_map(|value| match value.as_ref()? {
            Scalar::Str(text) => text.trim().parse::<i64>().ok(),
            number => number.as_i64(),
        })
        .collect()
}

/// A language given as its name, or as an object naming it.
#[derive(Debug, Default)]
pub(super) struct LanguageField<'a> {
    name: Field<'a>,
    name_lower: Field<'a>,
    id: Field<'a>,
    is_text: bool,
}

impl LanguageField<'_> {
    pub(super) fn name(&self) -> Option<String> {
        if self.is_text {
            return trimmed_string(&self.name);
        }
        trimmed_string(&self.name)
            .or_else(|| trimmed_string(&self.name_lower))
            .or_else(|| trimmed_string(&self.id))
            .or_else(|| str_or_number(&self.id))
    }
}

/// A language given as an object.
#[derive(Debug, Default)]
struct Named<'a> {
    name: Field<'a>,
    name_lower: Field<'a>,
    id: Field<'a>,
}

lenient_record!(Named {
    "name" => name,
    "nameLower" => name_lower,
    "id" => id,
});

impl<'de: 'a, 'a> Deserialize<'de> for LanguageField<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match deserialize_language(deserializer)? {
            LanguageShape::Text(text) => Ok(Self {
                name: Some(Scalar::Str(text)),
                is_text: true,
                ..Self::default()
            }),
            LanguageShape::Object(named) => {
                let named: Named<'de> = named;
                Ok(Self {
                    name: named.name,
                    name_lower: named.name_lower,
                    id: named.id,
                    is_text: false,
                })
            }
            LanguageShape::Other => Ok(Self::default()),
        }
    }
}

enum LanguageShape<'a, T> {
    Text(Cow<'a, str>),
    Object(T),
    Other,
}

fn deserialize_language<'de, D, T>(deserializer: D) -> Result<LanguageShape<'de, T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct LanguageVisitor<T>(PhantomData<T>);

    impl<'de, T: Deserialize<'de>> Visitor<'de> for LanguageVisitor<T> {
        type Value = LanguageShape<'de, T>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("any JSON value")
        }

        fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
            Ok(LanguageShape::Text(Cow::Borrowed(value)))
        }

        fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
            Ok(LanguageShape::Text(Cow::Owned(value.to_owned())))
        }

        fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
            Ok(LanguageShape::Text(Cow::Owned(value)))
        }

        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
            T::deserialize(de::value::MapAccessDeserializer::new(map)).map(LanguageShape::Object)
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            while seq.next_element::<IgnoredAny>()?.is_some() {}
            Ok(LanguageShape::Other)
        }

        fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
            Ok(LanguageShape::Other)
        }

        fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
            Ok(LanguageShape::Other)
        }

        fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
            Ok(LanguageShape::Other)
        }

        fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
            Ok(LanguageShape::Other)
        }

        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(LanguageShape::Other)
        }
    }

    deserializer.deserialize_any(LanguageVisitor(PhantomData))
}

/// A positive id given as an integer or an integer string.
pub(super) fn positive_id(value: &Field<'_>) -> Option<i64> {
    match value.as_ref()? {
        Scalar::Str(text) => text.parse().ok(),
        number => number.as_i64(),
    }
    .filter(|id| *id > 0)
}

pub(super) type List<T> = Option<Array<OptionalObject<T>>>;

/// The objects of a lenient list, non-objects skipped.
pub(super) fn objects<T>(list: Option<Array<OptionalObject<T>>>) -> impl Iterator<Item = T> {
    list.and_then(Array::into_items)
        .into_iter()
        .flatten()
        .filter_map(OptionalObject::into_inner)
}

#[derive(Debug, Default)]
pub(super) struct RootFolder<'a> {
    pub(super) id: Field<'a>,
    pub(super) path: Field<'a>,
}

lenient_record!(RootFolder {
    "id" => id,
    "path" => path,
});

/// One `{ "name": ..., "value": ... }` entry of a provider's settings.
#[derive(Debug, Default)]
pub(super) struct SettingField<'a> {
    pub(super) name: Field<'a>,
    /// Present (`null` included) or absent.
    pub(super) value: Option<ArrSettingValue>,
}

lenient_record!(SettingField {
    "name" => name,
    "value" => value via present,
});

/// A download client, indexer or metadata provider.
#[derive(Debug, Default)]
pub(super) struct Provider<'a> {
    pub(super) id: Field<'a>,
    pub(super) name: Field<'a>,
    pub(super) implementation: Field<'a>,
    pub(super) enable: Field<'a>,
    pub(super) fields: List<SettingField<'a>>,
}

lenient_record!(Provider {
    "id" => id,
    "name" => name,
    "implementation" => implementation,
    "enable" => enable,
    "fields" => fields,
});

#[derive(Debug, Default)]
pub(super) struct ProviderFields<'a> {
    pub(super) fields: List<SettingField<'a>>,
}

lenient_record!(ProviderFields {
    "fields" => fields,
});

#[derive(Debug, Default)]
pub(super) struct SystemStatus<'a> {
    pub(super) app_name: Field<'a>,
    pub(super) version: Field<'a>,
}

lenient_record!(SystemStatus {
    "appName" => app_name,
    "version" => version,
});

#[derive(Debug, Default)]
pub(super) struct NamingConfig<'a> {
    pub(super) rename_episodes: Field<'a>,
    pub(super) rename_movies: Field<'a>,
    pub(super) replace_illegal_characters: Field<'a>,
    pub(super) colon_replacement_format: Field<'a>,
    pub(super) standard_episode_format: Field<'a>,
    pub(super) standard_movie_format: Field<'a>,
    pub(super) series_folder_format: Field<'a>,
    pub(super) movie_folder_format: Field<'a>,
    pub(super) season_folder_format: Field<'a>,
    pub(super) specials_folder_format: Field<'a>,
}

lenient_record!(NamingConfig {
    "renameEpisodes" => rename_episodes,
    "renameMovies" => rename_movies,
    "replaceIllegalCharacters" => replace_illegal_characters,
    "colonReplacementFormat" => colon_replacement_format,
    "standardEpisodeFormat" => standard_episode_format,
    "standardMovieFormat" => standard_movie_format,
    "seriesFolderFormat" => series_folder_format,
    "movieFolderFormat" => movie_folder_format,
    "seasonFolderFormat" => season_folder_format,
    "specialsFolderFormat" => specials_folder_format,
});

#[derive(Debug, Default)]
pub(super) struct MediaManagementConfig<'a> {
    pub(super) set_permissions_linux: Field<'a>,
    pub(super) chmod_folder: Field<'a>,
    pub(super) chown_group: Field<'a>,
}

lenient_record!(MediaManagementConfig {
    "setPermissionsLinux" => set_permissions_linux,
    "chmodFolder" => chmod_folder,
    "chownGroup" => chown_group,
});

#[derive(Debug, Default)]
pub(super) struct QualityProfile<'a> {
    pub(super) id: Field<'a>,
    pub(super) name: Field<'a>,
    pub(super) language: Option<LanguageField<'a>>,
    pub(super) format_items: List<FormatItem<'a>>,
}

lenient_record!(QualityProfile {
    "id" => id,
    "name" => name,
    "language" => language,
    "formatItems" => format_items,
});

#[derive(Debug, Default)]
pub(super) struct FormatItem<'a> {
    pub(super) format: Field<'a>,
    pub(super) name: Field<'a>,
    pub(super) score: Field<'a>,
}

lenient_record!(FormatItem {
    "format" => format,
    "name" => name,
    "score" => score,
});

#[derive(Debug, Default)]
pub(super) struct Movie<'a> {
    pub(super) id: Field<'a>,
    pub(super) title: Field<'a>,
    pub(super) root_folder_path: Field<'a>,
    pub(super) path: Field<'a>,
    /// The embedded file record. Present (`null` included) or absent.
    pub(super) movie_file: Option<OptionalObject<FileRecord<'a>>>,
    pub(super) movie_file_id: Field<'a>,
    pub(super) tmdb_id: Field<'a>,
    pub(super) imdb_id: Field<'a>,
    pub(super) monitored: Field<'a>,
    pub(super) quality_profile_id: Field<'a>,
    pub(super) minimum_availability: Field<'a>,
    pub(super) original_language: Option<LanguageField<'a>>,
    pub(super) tags: Option<Array<Field<'a>>>,
}

lenient_record!(Movie {
    "id" => id,
    "title" => title,
    "rootFolderPath" => root_folder_path,
    "path" => path,
    "movieFile" => movie_file via present,
    "movieFileId" => movie_file_id,
    "tmdbId" => tmdb_id,
    "imdbId" => imdb_id,
    "monitored" => monitored,
    "qualityProfileId" => quality_profile_id,
    "minimumAvailability" => minimum_availability,
    "originalLanguage" => original_language,
    "tags" => tags,
});

#[derive(Debug, Default)]
pub(super) struct Season<'a> {
    pub(super) season_number: Field<'a>,
    pub(super) monitored: Field<'a>,
}

lenient_record!(Season {
    "seasonNumber" => season_number,
    "monitored" => monitored,
});

#[derive(Debug, Default)]
pub(super) struct SeriesStatistics<'a> {
    pub(super) total_episode_count: Field<'a>,
    pub(super) episode_count: Field<'a>,
    pub(super) monitored_episode_count: Field<'a>,
}

lenient_record!(SeriesStatistics {
    "totalEpisodeCount" => total_episode_count,
    "episodeCount" => episode_count,
    "monitoredEpisodeCount" => monitored_episode_count,
});

#[derive(Debug, Default)]
pub(super) struct Series<'a> {
    pub(super) id: Field<'a>,
    pub(super) title: Field<'a>,
    pub(super) root_folder_path: Field<'a>,
    pub(super) path: Field<'a>,
    pub(super) tvdb_id: Field<'a>,
    pub(super) monitored: Field<'a>,
    pub(super) quality_profile_id: Field<'a>,
    pub(super) series_type: Field<'a>,
    pub(super) season_folder: Field<'a>,
    pub(super) monitor_new_items: Field<'a>,
    pub(super) original_language: Option<LanguageField<'a>>,
    pub(super) tags: Option<Array<Field<'a>>>,
    pub(super) seasons: List<Season<'a>>,
    pub(super) statistics: Option<OptionalObject<SeriesStatistics<'a>>>,
}

lenient_record!(Series {
    "id" => id,
    "title" => title,
    "rootFolderPath" => root_folder_path,
    "path" => path,
    "tvdbId" => tvdb_id,
    "monitored" => monitored,
    "qualityProfileId" => quality_profile_id,
    "seriesType" => series_type,
    "seasonFolder" => season_folder,
    "monitorNewItems" => monitor_new_items,
    "originalLanguage" => original_language,
    "tags" => tags,
    "seasons" => seasons,
    "statistics" => statistics,
});

#[derive(Debug, Default)]
pub(super) struct Episode<'a> {
    pub(super) id: Field<'a>,
    pub(super) season_number: Field<'a>,
    pub(super) episode_number: Field<'a>,
    pub(super) tvdb_id: Field<'a>,
    /// The embedded file record. Present (`null` included) or absent.
    pub(super) episode_file: Option<OptionalObject<FileRecord<'a>>>,
    pub(super) episode_file_id: Field<'a>,
    pub(super) monitored: Field<'a>,
}

lenient_record!(Episode {
    "id" => id,
    "seasonNumber" => season_number,
    "episodeNumber" => episode_number,
    "tvdbId" => tvdb_id,
    "episodeFile" => episode_file via present,
    "episodeFileId" => episode_file_id,
    "monitored" => monitored,
});

/// A movie or episode file, embedded in its parent record or listed by
/// `moviefile` / `episodefile`.
#[derive(Debug, Default)]
pub(super) struct FileRecord<'a> {
    pub(super) id: Field<'a>,
    pub(super) movie_id: Field<'a>,
    pub(super) series_id: Field<'a>,
    pub(super) path: Field<'a>,
    pub(super) relative_path: Field<'a>,
    pub(super) size: Field<'a>,
    pub(super) scene_name: Field<'a>,
    pub(super) original_file_path: Field<'a>,
    pub(super) date_added: Field<'a>,
    pub(super) indexer_flags: Field<'a>,
    pub(super) release_type: Field<'a>,
    pub(super) release_group: Field<'a>,
    pub(super) edition: Field<'a>,
    pub(super) quality: Option<OptionalObject<QualityModel<'a>>>,
    pub(super) media_info: Option<OptionalObject<MediaInfo<'a>>>,
    pub(super) languages: Option<Array<LanguageField<'a>>>,
}

lenient_record!(FileRecord {
    "id" => id,
    "movieId" => movie_id,
    "seriesId" => series_id,
    "path" => path,
    "relativePath" => relative_path,
    "size" => size,
    "sceneName" => scene_name,
    "originalFilePath" => original_file_path,
    "dateAdded" => date_added,
    "indexerFlags" => indexer_flags,
    "releaseType" => release_type,
    "releaseGroup" => release_group,
    "edition" => edition,
    "quality" => quality,
    "mediaInfo" => media_info,
    "languages" => languages,
});

/// A quality model: `{ "quality": {...}, "revision": {...} }`, or the
/// quality fields directly.
///
/// Every key is kept as sent, so two models are equal exactly when the
/// objects they were read from are: a value of an unexpected shape is
/// kept in its field, and a key the model does not read is kept in its
/// leftovers. Neither allocates for a model of the usual shape.
#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct QualityModel<'a> {
    /// Present (`null` included) or absent. When present it is the quality,
    /// even if it is not an object.
    pub(super) quality: Option<Shaped<'a, QualityFields<'a>>>,
    pub(super) id: SentField<'a>,
    pub(super) name: SentField<'a>,
    pub(super) source: SentField<'a>,
    pub(super) modifier: SentField<'a>,
    pub(super) resolution: SentField<'a>,
    pub(super) revision: Option<Shaped<'a, Revision<'a>>>,
    rest: Leftovers<'a>,
}

lenient_record!(QualityModel {
    "quality" => quality via present,
    "id" => id via present,
    "name" => name via present,
    "source" => source via present,
    "modifier" => modifier via present,
    "resolution" => resolution via present,
    "revision" => revision via present,
} rest => rest);

/// The fields of a quality, kept as sent like [`QualityModel`]'s.
#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct QualityFields<'a> {
    pub(super) id: SentField<'a>,
    pub(super) name: SentField<'a>,
    pub(super) source: SentField<'a>,
    pub(super) modifier: SentField<'a>,
    pub(super) resolution: SentField<'a>,
    rest: Leftovers<'a>,
}

lenient_record!(QualityFields {
    "id" => id via present,
    "name" => name via present,
    "source" => source via present,
    "modifier" => modifier via present,
    "resolution" => resolution via present,
} rest => rest);

/// The quality a model names: its `quality` when that key is present,
/// otherwise the model itself.
#[derive(Default)]
pub(super) struct QualityView<'r, 'a> {
    pub(super) name: Option<&'r Scalar<'a>>,
    pub(super) source: Option<&'r Scalar<'a>>,
    pub(super) modifier: Option<&'r Scalar<'a>>,
    pub(super) resolution: Option<&'r Scalar<'a>>,
}

impl<'a> QualityModel<'a> {
    pub(super) fn view(&self) -> QualityView<'_, 'a> {
        match &self.quality {
            Some(Shaped::Object(quality)) => QualityView {
                name: sent_scalar(&quality.name),
                source: sent_scalar(&quality.source),
                modifier: sent_scalar(&quality.modifier),
                resolution: sent_scalar(&quality.resolution),
            },
            Some(Shaped::Other(_)) => QualityView::default(),
            None => QualityView {
                name: sent_scalar(&self.name),
                source: sent_scalar(&self.source),
                modifier: sent_scalar(&self.modifier),
                resolution: sent_scalar(&self.resolution),
            },
        }
    }

    /// The revision, when it is an object.
    pub(super) fn revision(&self) -> Option<&Revision<'a>> {
        self.revision.as_ref()?.object()
    }

    pub(super) fn into_owned(self) -> QualityModel<'static> {
        QualityModel {
            quality: self
                .quality
                .map(|quality| quality.into_owned(QualityFields::into_owned)),
            id: sent_owned(self.id),
            name: sent_owned(self.name),
            source: sent_owned(self.source),
            modifier: sent_owned(self.modifier),
            resolution: sent_owned(self.resolution),
            revision: self
                .revision
                .map(|revision| revision.into_owned(Revision::into_owned)),
            rest: self.rest.into_owned(),
        }
    }
}

impl QualityFields<'_> {
    fn into_owned(self) -> QualityFields<'static> {
        QualityFields {
            id: sent_owned(self.id),
            name: sent_owned(self.name),
            source: sent_owned(self.source),
            modifier: sent_owned(self.modifier),
            resolution: sent_owned(self.resolution),
            rest: self.rest.into_owned(),
        }
    }
}

/// A field no longer borrowed from the body.
pub(super) fn owned(field: Field<'_>) -> Field<'static> {
    field.map(Scalar::into_owned)
}

/// A quality revision, kept as sent like [`QualityModel`]'s fields.
#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct Revision<'a> {
    pub(super) version: SentField<'a>,
    pub(super) real: SentField<'a>,
    pub(super) is_repack: SentField<'a>,
    rest: Leftovers<'a>,
}

lenient_record!(Revision {
    "version" => version via present,
    "real" => real via present,
    "isRepack" => is_repack via present,
} rest => rest);

impl<'a> Revision<'a> {
    pub(super) fn version(&self) -> Option<&Scalar<'a>> {
        sent_scalar(&self.version)
    }

    pub(super) fn real(&self) -> Option<&Scalar<'a>> {
        sent_scalar(&self.real)
    }

    pub(super) fn is_repack(&self) -> Option<&Scalar<'a>> {
        sent_scalar(&self.is_repack)
    }

    fn into_owned(self) -> Revision<'static> {
        Revision {
            version: sent_owned(self.version),
            real: sent_owned(self.real),
            is_repack: sent_owned(self.is_repack),
            rest: self.rest.into_owned(),
        }
    }
}

/// A file's `mediaInfo`.
#[derive(Debug, Default)]
pub(super) struct MediaInfo<'a> {
    pub(super) resolution: Field<'a>,
    pub(super) audio_streams: List<AudioStream<'a>>,
    pub(super) subtitle_streams: List<SubtitleStream<'a>>,
    pub(super) audio_codec: Field<'a>,
    pub(super) audio_profile: Field<'a>,
    pub(super) audio_channels: Field<'a>,
    pub(super) audio_bitrate: Field<'a>,
    pub(super) audio_languages: Field<'a>,
    pub(super) audio_stream_count: Field<'a>,
    pub(super) subtitles: Field<'a>,
    pub(super) atmos: Field<'a>,
    pub(super) video_codec: Field<'a>,
    pub(super) video_bitrate: Field<'a>,
    pub(super) video_bit_depth: Field<'a>,
    pub(super) video_dynamic_range_type: Field<'a>,
    pub(super) video_dynamic_range: Field<'a>,
    pub(super) dovi_profile: Field<'a>,
    pub(super) dovi_bl_compat_id: Field<'a>,
    pub(super) video_fps: Field<'a>,
    pub(super) run_time: Field<'a>,
}

lenient_record!(MediaInfo {
    "resolution" => resolution,
    "audioStreams" => audio_streams,
    "subtitleStreams" => subtitle_streams,
    "audioCodec" => audio_codec,
    "audioProfile" => audio_profile,
    "audioChannels" => audio_channels,
    "audioBitrate" => audio_bitrate,
    "audioLanguages" => audio_languages,
    "audioStreamCount" => audio_stream_count,
    "subtitles" => subtitles,
    "atmos" => atmos,
    "videoCodec" => video_codec,
    "videoBitrate" => video_bitrate,
    "videoBitDepth" => video_bit_depth,
    "videoDynamicRangeType" => video_dynamic_range_type,
    "videoDynamicRange" => video_dynamic_range,
    "doviProfile" => dovi_profile,
    "doviBlCompatId" => dovi_bl_compat_id,
    "videoFps" => video_fps,
    "runTime" => run_time,
});

#[derive(Debug, Default)]
pub(super) struct AudioStream<'a> {
    pub(super) codec: Field<'a>,
    pub(super) profile: Field<'a>,
    pub(super) channels: Field<'a>,
    pub(super) language: Field<'a>,
    pub(super) title: Field<'a>,
    pub(super) bitrate: Field<'a>,
    pub(super) atmos: Field<'a>,
    pub(super) additional_features: Field<'a>,
}

lenient_record!(AudioStream {
    "codec" => codec,
    "profile" => profile,
    "channels" => channels,
    "language" => language,
    "title" => title,
    "bitrate" => bitrate,
    "atmos" => atmos,
    "additionalFeatures" => additional_features,
});

#[derive(Debug, Default)]
pub(super) struct SubtitleStream<'a> {
    pub(super) format: Field<'a>,
    pub(super) codec: Field<'a>,
    pub(super) language: Field<'a>,
    pub(super) title: Field<'a>,
    pub(super) forced: Field<'a>,
    pub(super) default: Field<'a>,
}

lenient_record!(SubtitleStream {
    "format" => format,
    "codec" => codec,
    "language" => language,
    "title" => title,
    "forced" => forced,
    "default" => default,
});

#[cfg(all(test, unit_test_group = "2"))]
mod tests {
    use super::*;

    fn decode<'a, T: Deserialize<'a>>(json: &'a str) -> T {
        scryer_codec::json::from_str(json).expect("decodes")
    }

    #[test]
    fn list_skips_non_objects_and_reads_mistyped_fields_as_absent() {
        let body = r#"[
            {"id": 7, "rootFolderPath": "/media/example", "monitored": "yes",
             "tags": [1, "2", " 3 ", "x", 4.5, null, {"id": 9}],
             "tmdbId": 12.5, "imdbId": "  ", "qualityProfileId": "4",
             "originalLanguage": {"nameLower": "english"},
             "movieFile": {"path": "/media/example/a.mkv"}, "movieFileId": "11",
             "unused": {"deep": [1, 2, {"x": true}]}},
            42,
            "text",
            {"id": "8"}
        ]"#;
        let movies = decode::<Array<OptionalObject<Movie<'_>>>>(body)
            .into_items()
            .expect("an array");
        assert_eq!(movies.len(), 4);
        let objects = movies
            .into_iter()
            .filter_map(OptionalObject::into_inner)
            .collect::<Vec<_>>();
        assert_eq!(objects.len(), 2);
        let movie = &objects[0];
        assert_eq!(i64_field(&movie.id), Some(7));
        assert_eq!(bool_field(&movie.monitored), None);
        assert_eq!(bool_like(&movie.monitored), Some(true));
        assert_eq!(i64_list(&movie.tags), vec![1, 2, 3]);
        assert_eq!(str_or_number(&movie.tmdb_id), Some("12.5".to_string()));
        assert_eq!(trimmed_string(&movie.imdb_id), None);
        assert_eq!(i64_field(&movie.quality_profile_id), None);
        assert_eq!(
            movie
                .original_language
                .as_ref()
                .and_then(LanguageField::name),
            Some("english".to_string())
        );
        assert_eq!(positive_id(&movie.movie_file_id), Some(11));
        assert!(movie.movie_file.is_some());
        assert_eq!(i64_field(&objects[1].id), None);
    }

    #[test]
    fn a_repeated_key_keeps_its_last_value() {
        let movie = decode::<Movie<'_>>(
            r#"{"id": 1, "monitored": true, "id": 2, "monitored": false,
                "originalLanguage": {"name": "German", "name": "Dutch"}}"#,
        );
        assert_eq!(i64_field(&movie.id), Some(2));
        assert_eq!(bool_field(&movie.monitored), Some(false));
        assert_eq!(
            movie
                .original_language
                .as_ref()
                .and_then(LanguageField::name),
            Some("Dutch".to_string())
        );
        let field = decode::<SettingField<'_>>(r#"{"name": "host", "value": 1, "value": null}"#);
        assert_eq!(field.value, Some(ArrSettingValue::Null));
    }

    #[test]
    fn a_body_that_is_not_an_array_reads_as_none() {
        assert!(
            decode::<Array<OptionalObject<RootFolder<'_>>>>(r#"{"id": 1}"#)
                .into_items()
                .is_none()
        );
        assert!(
            decode::<Array<OptionalObject<RootFolder<'_>>>>("null")
                .into_items()
                .is_none()
        );
        assert!(
            decode::<OptionalObject<SystemStatus<'_>>>("[1]")
                .0
                .is_none()
        );
    }

    #[test]
    fn settings_keep_present_nulls_and_drop_missing_values() {
        let provider = decode::<Provider<'_>>(
            r#"{"fields": [
                {"name": "host", "value": "example.invalid"},
                {"name": "apiKey", "value": null},
                {"name": "noValue"},
                {"value": 3},
                "junk"
            ]}"#,
        );
        let fields = objects(provider.fields)
            .filter_map(|field| Some((field.name?.as_str()?.to_string(), field.value?)))
            .collect::<Vec<_>>();
        assert_eq!(
            fields,
            vec![
                (
                    "host".to_string(),
                    ArrSettingValue::Text("example.invalid".to_string())
                ),
                ("apiKey".to_string(), ArrSettingValue::Null),
            ]
        );
    }

    #[test]
    fn language_text_is_its_name_and_numbers_are_not() {
        let text = decode::<LanguageField<'_>>(r#"" French ""#);
        assert_eq!(text.name(), Some("French".to_string()));
        let by_id = decode::<LanguageField<'_>>(r#"{"id": 2}"#);
        assert_eq!(by_id.name(), Some("2".to_string()));
        let number = decode::<LanguageField<'_>>("5");
        assert_eq!(number.name(), None);
    }

    fn fields(json: &str) -> Vec<Field<'_>> {
        decode::<Array<Field<'_>>>(json)
            .into_items()
            .expect("an array")
    }

    #[test]
    fn a_switch_is_a_bool_the_integers_one_and_zero_or_a_named_string() {
        let read = fields(
            r#"[true, false, 1, 0, 1.0, 0.0, 2, -1, " TRUE ", "False", "1", "0",
                "Yes", "no", " ON", "off ", "y", "", null, [], {}]"#,
        )
        .iter()
        .map(bool_like)
        .collect::<Vec<_>>();
        let expected = [
            Some(true),
            Some(false),
            Some(true),
            Some(false),
            None,
            None,
            None,
            None,
            Some(true),
            Some(false),
            Some(true),
            Some(false),
            Some(true),
            Some(false),
            Some(true),
            Some(false),
            None,
            None,
            None,
            None,
            None,
        ];
        assert_eq!(read, expected);
    }

    #[test]
    fn listed_ids_are_integers_or_trimmed_integer_strings() {
        let tags = |json: &str| {
            let movie = decode::<Movie<'_>>(json);
            i64_list(&movie.tags)
        };
        assert_eq!(
            tags(
                r#"{"tags": [1, " 2 ", "3", 4.0, 5.5, "6.0", "x", true, null, [7], {"id": 8}, -9]}"#
            ),
            vec![1, 2, 3, -9]
        );
        for not_a_list in [
            r#"{"tags": "1,2"}"#,
            r#"{"tags": 3}"#,
            r#"{"tags": {"1": 1}}"#,
            "{}",
        ] {
            assert!(tags(not_a_list).is_empty(), "{not_a_list}");
        }
    }

    #[test]
    fn a_file_id_is_a_positive_integer_or_an_untrimmed_integer_string() {
        let read =
            fields(r#"[7, "8", " 9", "10 ", 0, -3, "-4", "0", 11.0, "12.0", true, null, {}]"#)
                .iter()
                .map(positive_id)
                .collect::<Vec<_>>();
        assert_eq!(
            read,
            [
                Some(7),
                Some(8),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                None
            ]
        );
    }

    #[test]
    fn an_embedded_file_kept_as_sent_tells_null_from_missing() {
        let movie = decode::<Movie<'_>>(r#"{"movieFile": null}"#);
        assert!(matches!(movie.movie_file, Some(OptionalObject(None))));
        let movie = decode::<Movie<'_>>(r#"{"movieFile": [1]}"#);
        assert!(matches!(movie.movie_file, Some(OptionalObject(None))));
        let movie = decode::<Movie<'_>>("{}");
        assert!(movie.movie_file.is_none());
        let episode = decode::<Episode<'_>>(r#"{"episodeFile": {"id": "5", "path": " /a.mkv "}}"#);
        let file = episode
            .episode_file
            .and_then(OptionalObject::into_inner)
            .expect("an object");
        assert_eq!(positive_id(&file.id), Some(5));
        assert_eq!(trimmed_string(&file.path), Some("/a.mkv".to_string()));
    }

    #[test]
    fn a_language_is_read_by_name_then_lower_name_then_id() {
        let name = |json: &str| decode::<LanguageField<'_>>(json).name();
        assert_eq!(name(r#"" English ""#), Some("English".to_string()));
        assert_eq!(name(r#""  ""#), None);
        assert_eq!(
            name(r#"{"name": "German", "nameLower": "german", "id": 4}"#),
            Some("German".to_string())
        );
        assert_eq!(
            name(r#"{"name": " ", "nameLower": "german", "id": 4}"#),
            Some("german".to_string())
        );
        assert_eq!(name(r#"{"name": 3, "id": " fr "}"#), Some("fr".to_string()));
        assert_eq!(name(r#"{"id": 4}"#), Some("4".to_string()));
        assert_eq!(name(r#"{"id": 4.5}"#), Some("4.5".to_string()));
        assert_eq!(name(r#"{"id": true}"#), None);
        assert_eq!(name("7"), None);
        assert_eq!(name("null"), None);
        assert_eq!(name("[\"en\"]"), None);
    }

    #[test]
    fn a_quality_key_replaces_the_model_even_when_it_is_not_an_object() {
        fn model(json: &str) -> QualityModel<'_> {
            decode(json)
        }
        let nested = model(r#"{"quality": {"source": "bluray"}, "source": "tv"}"#);
        assert_eq!(
            nested.view().source.and_then(Scalar::as_str),
            Some("bluray")
        );
        let flat = model(r#"{"source": "tv"}"#);
        assert_eq!(flat.view().source.and_then(Scalar::as_str), Some("tv"));
        for replaced in [
            r#"{"quality": null, "source": "tv"}"#,
            r#"{"quality": 5, "source": "tv"}"#,
        ] {
            assert!(model(replaced).view().source.is_none(), "{replaced}");
        }
    }

    #[test]
    fn series_statistics_fall_back_to_episode_count() {
        let series = decode::<Series<'_>>(
            r#"{"seasons": [{"seasonNumber": 1, "monitored": true},
                            {"seasonNumber": 99999999999}, {"monitored": true}],
                "statistics": {"episodeCount": 10, "monitoredEpisodeCount": 4}}"#,
        );
        let seasons = objects(series.seasons)
            .filter_map(|season| {
                Some((
                    i32_field(&season.season_number)?,
                    bool_field(&season.monitored),
                ))
            })
            .collect::<Vec<_>>();
        assert_eq!(seasons, vec![(1, Some(true))]);
        let statistics = series
            .statistics
            .and_then(OptionalObject::into_inner)
            .expect("statistics");
        assert_eq!(
            i32_field(&statistics.total_episode_count)
                .or_else(|| i32_field(&statistics.episode_count)),
            Some(10)
        );
        assert_eq!(i32_field(&statistics.monitored_episode_count), Some(4));
    }
}
