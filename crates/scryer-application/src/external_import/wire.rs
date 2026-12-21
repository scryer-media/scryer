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
use serde_json::Value;

pub(super) use crate::json_lenient::{ArrayOr, ObjectOr, Scalar};
use crate::json_lenient::{lenient_record, present_entry};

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
        number @ (Scalar::I64(_) | Scalar::U64(_) | Scalar::F64(_)) => number.number_text(),
        Scalar::Str(_) | Scalar::Bool(_) | Scalar::Other => None,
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
        number @ (Scalar::I64(_) | Scalar::U64(_)) => match number.as_i64() {
            Some(1) => Some(true),
            Some(0) => Some(false),
            _ => None,
        },
        Scalar::F64(_) | Scalar::Other => None,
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
pub(super) fn i64_list(values: &Option<ArrayOr<Field<'_>>>) -> Vec<i64> {
    let Some(ArrayOr(Some(values))) = values else {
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
        match Scalar::deserialize_language(deserializer)? {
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

impl Scalar<'_> {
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
                T::deserialize(de::value::MapAccessDeserializer::new(map))
                    .map(LanguageShape::Object)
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
}

/// A positive id given as an integer or an integer string.
pub(super) fn positive_id(value: &Field<'_>) -> Option<i64> {
    match value.as_ref()? {
        Scalar::Str(text) => text.parse().ok(),
        number => number.as_i64(),
    }
    .filter(|id| *id > 0)
}

pub(super) type List<T> = Option<ArrayOr<ObjectOr<T>>>;

/// The objects of a lenient list, non-objects skipped.
pub(super) fn objects<T>(list: Option<ArrayOr<ObjectOr<T>>>) -> impl Iterator<Item = T> {
    list.and_then(|list| list.0)
        .into_iter()
        .flatten()
        .filter_map(ObjectOr::into_inner)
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
    /// Present (`null` included) or absent. The settings of a download
    /// client or indexer take any JSON type, so the value stays generic; the
    /// list is a few dozen entries.
    pub(super) value: Option<Value>,
}

lenient_record!(SettingField {
    "name" => name,
    "value" => value via present_entry,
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
    pub(super) root_folder_path: Field<'a>,
    pub(super) path: Field<'a>,
    /// The embedded file record, read by the file-facts decoder.
    pub(super) movie_file: Option<Value>,
    pub(super) movie_file_id: Field<'a>,
    pub(super) tmdb_id: Field<'a>,
    pub(super) imdb_id: Field<'a>,
    pub(super) monitored: Field<'a>,
    pub(super) quality_profile_id: Field<'a>,
    pub(super) minimum_availability: Field<'a>,
    pub(super) original_language: Option<LanguageField<'a>>,
    pub(super) tags: Option<ArrayOr<Field<'a>>>,
}

lenient_record!(Movie {
    "id" => id,
    "rootFolderPath" => root_folder_path,
    "path" => path,
    "movieFile" => movie_file,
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
    pub(super) root_folder_path: Field<'a>,
    pub(super) path: Field<'a>,
    pub(super) tvdb_id: Field<'a>,
    pub(super) monitored: Field<'a>,
    pub(super) quality_profile_id: Field<'a>,
    pub(super) series_type: Field<'a>,
    pub(super) season_folder: Field<'a>,
    pub(super) monitor_new_items: Field<'a>,
    pub(super) original_language: Option<LanguageField<'a>>,
    pub(super) tags: Option<ArrayOr<Field<'a>>>,
    pub(super) seasons: List<Season<'a>>,
    pub(super) statistics: Option<ObjectOr<SeriesStatistics<'a>>>,
}

lenient_record!(Series {
    "id" => id,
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
    /// The embedded file record, read by the file-facts decoder.
    pub(super) episode_file: Option<Value>,
    pub(super) episode_file_id: Field<'a>,
    pub(super) monitored: Field<'a>,
}

lenient_record!(Episode {
    "id" => id,
    "seasonNumber" => season_number,
    "episodeNumber" => episode_number,
    "tvdbId" => tvdb_id,
    "episodeFile" => episode_file,
    "episodeFileId" => episode_file_id,
    "monitored" => monitored,
});

#[cfg(test)]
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
        let movies = decode::<ArrayOr<ObjectOr<Movie<'_>>>>(body)
            .0
            .expect("an array");
        assert_eq!(movies.len(), 4);
        let objects = movies
            .into_iter()
            .filter_map(ObjectOr::into_inner)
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
        assert_eq!(field.value, Some(Value::Null));
    }

    #[test]
    fn a_body_that_is_not_an_array_reads_as_none() {
        assert!(
            decode::<ArrayOr<ObjectOr<RootFolder<'_>>>>(r#"{"id": 1}"#)
                .0
                .is_none()
        );
        assert!(
            decode::<ArrayOr<ObjectOr<RootFolder<'_>>>>("null")
                .0
                .is_none()
        );
        assert!(decode::<ObjectOr<SystemStatus<'_>>>("[1]").0.is_none());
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
                    Value::String("example.invalid".to_string())
                ),
                ("apiKey".to_string(), Value::Null),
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
            .and_then(ObjectOr::into_inner)
            .expect("statistics");
        assert_eq!(
            i32_field(&statistics.total_episode_count)
                .or_else(|| i32_field(&statistics.episode_count)),
            Some(10)
        );
        assert_eq!(i32_field(&statistics.monitored_episode_count), Some(4));
    }
}
