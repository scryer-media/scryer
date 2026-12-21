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

/// One JSON value read as a scalar. Arrays and objects are skipped and read
/// as [`Scalar::Other`]; `null` is absent (`Option::None`).
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Scalar<'a> {
    Str(Cow<'a, str>),
    I64(i64),
    U64(u64),
    F64(f64),
    Bool(bool),
    Other,
}

impl<'a> Scalar<'a> {
    pub(super) fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(text) => Some(text),
            Self::I64(_) | Self::U64(_) | Self::F64(_) | Self::Bool(_) | Self::Other => None,
        }
    }

    /// An integer that fits `i64`; floats are not integers.
    pub(super) fn as_i64(&self) -> Option<i64> {
        match self {
            Self::I64(value) => Some(*value),
            Self::U64(value) => i64::try_from(*value).ok(),
            Self::Str(_) | Self::F64(_) | Self::Bool(_) | Self::Other => None,
        }
    }

    pub(super) fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            Self::Str(_) | Self::I64(_) | Self::U64(_) | Self::F64(_) | Self::Other => None,
        }
    }

    /// A number written the way `serde_json` writes it.
    pub(super) fn number_text(&self) -> Option<String> {
        match self {
            Self::I64(value) => Some(value.to_string()),
            Self::U64(value) => Some(value.to_string()),
            Self::F64(value) => {
                serde_json::Number::from_f64(*value).map(|number| number.to_string())
            }
            Self::Str(_) | Self::Bool(_) | Self::Other => None,
        }
    }
}

impl<'de: 'a, 'a> Deserialize<'de> for Scalar<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ScalarVisitor<'a>(PhantomData<Scalar<'a>>);

        impl<'de: 'a, 'a> Visitor<'de> for ScalarVisitor<'a> {
            type Value = Scalar<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_bool<E: de::Error>(self, value: bool) -> Result<Self::Value, E> {
                Ok(Scalar::Bool(value))
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
                Ok(Scalar::I64(value))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
                Ok(Scalar::U64(value))
            }

            fn visit_f64<E: de::Error>(self, value: f64) -> Result<Self::Value, E> {
                Ok(Scalar::F64(value))
            }

            fn visit_borrowed_str<E: de::Error>(self, value: &'de str) -> Result<Self::Value, E> {
                Ok(Scalar::Str(Cow::Borrowed(value)))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(Scalar::Str(Cow::Owned(value.to_owned())))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(Scalar::Str(Cow::Owned(value)))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(Scalar::Other)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(Scalar::Other)
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(Scalar::Other)
            }
        }

        deserializer.deserialize_any(ScalarVisitor(PhantomData))
    }
}

/// An object decoded as `T`, or `None` for any other JSON value (skipped).
#[derive(Debug)]
pub(super) struct ObjectOr<T>(pub(super) Option<T>);

impl<T> ObjectOr<T> {
    pub(super) fn into_inner(self) -> Option<T> {
        self.0
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for ObjectOr<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
            type Value = ObjectOr<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                T::deserialize(de::value::MapAccessDeserializer::new(map))
                    .map(|v| ObjectOr(Some(v)))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(ObjectOr(None))
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(ObjectOr(None))
            }
        }

        deserializer.deserialize_any(ObjectVisitor(PhantomData))
    }
}

/// An array whose elements decode as `T` (each one lenient on its own), or
/// `None` when the value is not an array.
#[derive(Debug)]
pub(super) struct ArrayOr<T>(pub(super) Option<Vec<T>>);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for ArrayOr<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ArrayVisitor<T>(PhantomData<T>);

        impl<'de, T: Deserialize<'de>> Visitor<'de> for ArrayVisitor<T> {
            type Value = ArrayOr<T>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                // Grows with the elements actually present, never from a hint.
                let mut items = Vec::new();
                while let Some(item) = seq.next_element::<T>()? {
                    items.push(item);
                }
                Ok(ArrayOr(Some(items)))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(ArrayOr(None))
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(ArrayOr(None))
            }
        }

        deserializer.deserialize_any(ArrayVisitor(PhantomData))
    }
}

/// A field that is present, `null` included, as its JSON value. Paired with
/// `#[serde(default)]`, a missing field stays `None` while `null` is kept.
pub(super) fn present_value<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<Value>, D::Error> {
    Value::deserialize(deserializer).map(Some)
}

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

impl<'de: 'a, 'a> Deserialize<'de> for LanguageField<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Named<'a> {
            #[serde(default, borrow)]
            name: Field<'a>,
            #[serde(default, borrow)]
            name_lower: Field<'a>,
            #[serde(default, borrow)]
            id: Field<'a>,
        }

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

#[derive(Debug, Deserialize)]
pub(super) struct RootFolder<'a> {
    #[serde(default, borrow)]
    pub(super) id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) path: Field<'a>,
}

/// One `{ "name": ..., "value": ... }` entry of a provider's settings.
#[derive(Debug, Deserialize)]
pub(super) struct SettingField<'a> {
    #[serde(default, borrow)]
    pub(super) name: Field<'a>,
    /// Present (`null` included) or absent. The settings of a download
    /// client or indexer take any JSON type, so the value stays generic; the
    /// list is a few dozen entries.
    #[serde(default, deserialize_with = "present_value")]
    pub(super) value: Option<Value>,
}

/// A download client, indexer or metadata provider.
#[derive(Debug, Deserialize)]
pub(super) struct Provider<'a> {
    #[serde(default, borrow)]
    pub(super) id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) name: Field<'a>,
    #[serde(default, borrow)]
    pub(super) implementation: Field<'a>,
    #[serde(default, borrow)]
    pub(super) enable: Field<'a>,
    #[serde(default, borrow)]
    pub(super) fields: List<SettingField<'a>>,
}

#[derive(Debug, Deserialize)]
pub(super) struct ProviderFields<'a> {
    #[serde(default, borrow)]
    pub(super) fields: List<SettingField<'a>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SystemStatus<'a> {
    #[serde(default, borrow)]
    pub(super) app_name: Field<'a>,
    #[serde(default, borrow)]
    pub(super) version: Field<'a>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct NamingConfig<'a> {
    #[serde(default, borrow)]
    pub(super) rename_episodes: Field<'a>,
    #[serde(default, borrow)]
    pub(super) rename_movies: Field<'a>,
    #[serde(default, borrow)]
    pub(super) replace_illegal_characters: Field<'a>,
    #[serde(default, borrow)]
    pub(super) colon_replacement_format: Field<'a>,
    #[serde(default, borrow)]
    pub(super) standard_episode_format: Field<'a>,
    #[serde(default, borrow)]
    pub(super) standard_movie_format: Field<'a>,
    #[serde(default, borrow)]
    pub(super) series_folder_format: Field<'a>,
    #[serde(default, borrow)]
    pub(super) movie_folder_format: Field<'a>,
    #[serde(default, borrow)]
    pub(super) season_folder_format: Field<'a>,
    #[serde(default, borrow)]
    pub(super) specials_folder_format: Field<'a>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MediaManagementConfig<'a> {
    #[serde(default, borrow)]
    pub(super) set_permissions_linux: Field<'a>,
    #[serde(default, borrow)]
    pub(super) chmod_folder: Field<'a>,
    #[serde(default, borrow)]
    pub(super) chown_group: Field<'a>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct QualityProfile<'a> {
    #[serde(default, borrow)]
    pub(super) id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) name: Field<'a>,
    #[serde(default, borrow)]
    pub(super) language: Option<LanguageField<'a>>,
    #[serde(default, borrow)]
    pub(super) format_items: List<FormatItem<'a>>,
}

#[derive(Debug, Deserialize)]
pub(super) struct FormatItem<'a> {
    #[serde(default, borrow)]
    pub(super) format: Field<'a>,
    #[serde(default, borrow)]
    pub(super) name: Field<'a>,
    #[serde(default, borrow)]
    pub(super) score: Field<'a>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Movie<'a> {
    #[serde(default, borrow)]
    pub(super) id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) root_folder_path: Field<'a>,
    #[serde(default, borrow)]
    pub(super) path: Field<'a>,
    /// The embedded file record, read by the file-facts decoder.
    #[serde(default)]
    pub(super) movie_file: Option<Value>,
    #[serde(default, borrow)]
    pub(super) movie_file_id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) tmdb_id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) imdb_id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) monitored: Field<'a>,
    #[serde(default, borrow)]
    pub(super) quality_profile_id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) minimum_availability: Field<'a>,
    #[serde(default, borrow)]
    pub(super) original_language: Option<LanguageField<'a>>,
    #[serde(default, borrow)]
    pub(super) tags: Option<ArrayOr<Field<'a>>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Season<'a> {
    #[serde(default, borrow)]
    pub(super) season_number: Field<'a>,
    #[serde(default, borrow)]
    pub(super) monitored: Field<'a>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SeriesStatistics<'a> {
    #[serde(default, borrow)]
    pub(super) total_episode_count: Field<'a>,
    #[serde(default, borrow)]
    pub(super) episode_count: Field<'a>,
    #[serde(default, borrow)]
    pub(super) monitored_episode_count: Field<'a>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Series<'a> {
    #[serde(default, borrow)]
    pub(super) id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) root_folder_path: Field<'a>,
    #[serde(default, borrow)]
    pub(super) path: Field<'a>,
    #[serde(default, borrow)]
    pub(super) tvdb_id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) monitored: Field<'a>,
    #[serde(default, borrow)]
    pub(super) quality_profile_id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) series_type: Field<'a>,
    #[serde(default, borrow)]
    pub(super) season_folder: Field<'a>,
    #[serde(default, borrow)]
    pub(super) monitor_new_items: Field<'a>,
    #[serde(default, borrow)]
    pub(super) original_language: Option<LanguageField<'a>>,
    #[serde(default, borrow)]
    pub(super) tags: Option<ArrayOr<Field<'a>>>,
    #[serde(default, borrow)]
    pub(super) seasons: List<Season<'a>>,
    #[serde(default, borrow)]
    pub(super) statistics: Option<ObjectOr<SeriesStatistics<'a>>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Episode<'a> {
    #[serde(default, borrow)]
    pub(super) id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) season_number: Field<'a>,
    #[serde(default, borrow)]
    pub(super) episode_number: Field<'a>,
    #[serde(default, borrow)]
    pub(super) tvdb_id: Field<'a>,
    /// The embedded file record, read by the file-facts decoder.
    #[serde(default)]
    pub(super) episode_file: Option<Value>,
    #[serde(default, borrow)]
    pub(super) episode_file_id: Field<'a>,
    #[serde(default, borrow)]
    pub(super) monitored: Field<'a>,
}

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
