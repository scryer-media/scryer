//! Sonarr and Radarr custom-format documents, decoded in one pass.
//!
//! Every shape decodes: a field of an unexpected type reads as unusable and
//! inspection reports it, so the only decode failure is invalid JSON. A
//! repeated key keeps its last value. Specification field values are kept
//! as sent, because what each one means depends on the specification.

use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;

use serde::Deserialize;
use serde::de::{self, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

use scryer_codec::json::lenient::{Array, OptionalObject, Scalar, Str, present, present_entry};
use scryer_codec::lenient_record;

/// A field read leniently: `None` when absent or `null`.
pub(super) type Field<'a> = Option<Scalar<'a>>;

/// One custom format as exported or as `GET /api/v3/customformat` lists it.
#[derive(Debug, Clone, Default)]
pub(super) struct FormatDocument<'a> {
    pub(super) id: Field<'a>,
    pub(super) trash_id: Field<'a>,
    pub(super) uuid: Field<'a>,
    pub(super) name: Field<'a>,
    pub(super) description: Field<'a>,
    pub(super) specifications: Option<Array<OptionalObject<SpecificationDocument<'a>>>>,
    pub(super) trash_scores: Option<ScoreTable<'a>>,
    pub(super) trash_scores_camel: Option<ScoreTable<'a>>,
    pub(super) scores: Option<ScoreTable<'a>>,
    pub(super) score: Field<'a>,
}

lenient_record!(FormatDocument {
    "id" => id,
    "trash_id" => trash_id,
    "uuid" => uuid,
    "name" => name,
    "description" => description,
    "specifications" => specifications,
    "trash_scores" => trash_scores,
    "trashScores" => trash_scores_camel,
    "scores" => scores,
    "score" => score,
});

impl FormatDocument<'_> {
    pub(super) fn into_owned(self) -> FormatDocument<'static> {
        FormatDocument {
            id: owned(self.id),
            trash_id: owned(self.trash_id),
            uuid: owned(self.uuid),
            name: owned(self.name),
            description: owned(self.description),
            specifications: self.specifications.map(|list| match list {
                Array::Items(items) => Array::Items(
                    items
                        .into_iter()
                        .map(|item| OptionalObject(item.0.map(SpecificationDocument::into_owned)))
                        .collect(),
                ),
                Array::Absent => Array::Absent,
                Array::Other => Array::Other,
            }),
            trash_scores: self.trash_scores.map(ScoreTable::into_owned),
            trash_scores_camel: self.trash_scores_camel.map(ScoreTable::into_owned),
            scores: self.scores.map(ScoreTable::into_owned),
            score: owned(self.score),
        }
    }
}

fn owned(field: Field<'_>) -> Field<'static> {
    field.map(Scalar::into_owned)
}

/// One specification of a format.
#[derive(Debug, Clone, Default)]
pub(super) struct SpecificationDocument<'a> {
    pub(super) implementation: Field<'a>,
    pub(super) name: Field<'a>,
    /// Present (`null` included) or absent.
    pub(super) negate: Option<Field<'a>>,
    /// Present (`null` included) or absent.
    pub(super) required: Option<Field<'a>>,
    pub(super) fields: Option<FieldsDocument<'a>>,
}

lenient_record!(SpecificationDocument {
    "implementation" => implementation,
    "name" => name,
    "negate" => negate via present,
    "required" => required via present,
    "fields" => fields,
});

impl SpecificationDocument<'_> {
    fn into_owned(self) -> SpecificationDocument<'static> {
        SpecificationDocument {
            implementation: owned(self.implementation),
            name: owned(self.name),
            negate: self.negate.map(owned),
            required: self.required.map(owned),
            fields: self.fields.map(FieldsDocument::into_owned),
        }
    }
}

/// A specification's `fields`: an object of values, a list of
/// `{ "name" | "key", "value" }` entries, or anything else.
#[derive(Debug, Clone)]
pub(super) enum FieldsDocument<'a> {
    /// Every entry in document order, a repeated key included.
    Object(Vec<(Cow<'a, str>, Value)>),
    List(Vec<OptionalObject<FieldEntry<'a>>>),
    Other,
}

impl FieldsDocument<'_> {
    fn into_owned(self) -> FieldsDocument<'static> {
        match self {
            Self::Object(entries) => FieldsDocument::Object(
                entries
                    .into_iter()
                    .map(|(key, value)| (Cow::Owned(key.into_owned()), value))
                    .collect(),
            ),
            Self::List(entries) => FieldsDocument::List(
                entries
                    .into_iter()
                    .map(|entry| {
                        OptionalObject(entry.0.map(|entry| FieldEntry {
                            name: owned(entry.name),
                            key: owned(entry.key),
                            value: entry.value,
                        }))
                    })
                    .collect(),
            ),
            Self::Other => FieldsDocument::Other,
        }
    }
}

impl<'de: 'a, 'a> Deserialize<'de> for FieldsDocument<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FieldsVisitor<'a>(PhantomData<FieldsDocument<'a>>);

        impl<'de: 'a, 'a> Visitor<'de> for FieldsVisitor<'a> {
            type Value = FieldsDocument<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                // Grows with the entries actually present, never from a hint.
                let mut entries = Vec::new();
                while let Some(key) = map.next_key::<Str<'de>>()? {
                    entries.push((key.0, map.next_value::<Value>()?));
                }
                Ok(FieldsDocument::Object(entries))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut entries = Vec::new();
                while let Some(entry) = seq.next_element::<OptionalObject<FieldEntry<'a>>>()? {
                    entries.push(entry);
                }
                Ok(FieldsDocument::List(entries))
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(FieldsDocument::Other)
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(FieldsDocument::Other)
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(FieldsDocument::Other)
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(FieldsDocument::Other)
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(FieldsDocument::Other)
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(FieldsDocument::Other)
            }
        }

        deserializer.deserialize_any(FieldsVisitor(PhantomData))
    }
}

/// One `{ "name" | "key", "value" }` entry of a field list.
#[derive(Debug, Clone, Default)]
pub(super) struct FieldEntry<'a> {
    pub(super) name: Field<'a>,
    pub(super) key: Field<'a>,
    /// Present (`null` included) or absent, kept as sent.
    pub(super) value: Option<Value>,
}

lenient_record!(FieldEntry {
    "name" => name,
    "key" => key,
    "value" => value via present_entry,
});

/// A format's suggested scores: an object of named scores, or anything else.
#[derive(Debug, Clone)]
pub(super) enum ScoreTable<'a> {
    /// Every entry in document order, a repeated key included.
    Object(Vec<(Cow<'a, str>, Field<'a>)>),
    Other,
}

impl ScoreTable<'_> {
    fn into_owned(self) -> ScoreTable<'static> {
        match self {
            Self::Object(entries) => ScoreTable::Object(
                entries
                    .into_iter()
                    .map(|(key, value)| (Cow::Owned(key.into_owned()), owned(value)))
                    .collect(),
            ),
            Self::Other => ScoreTable::Other,
        }
    }
}

impl<'de: 'a, 'a> Deserialize<'de> for ScoreTable<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ScoresVisitor<'a>(PhantomData<ScoreTable<'a>>);

        impl<'de: 'a, 'a> Visitor<'de> for ScoresVisitor<'a> {
            type Value = ScoreTable<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut entries = Vec::new();
                while let Some(key) = map.next_key::<Str<'de>>()? {
                    entries.push((key.0, map.next_value::<Field<'a>>()?));
                }
                Ok(ScoreTable::Object(entries))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(ScoreTable::Other)
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(ScoreTable::Other)
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(ScoreTable::Other)
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(ScoreTable::Other)
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(ScoreTable::Other)
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(ScoreTable::Other)
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(ScoreTable::Other)
            }
        }

        deserializer.deserialize_any(ScoresVisitor(PhantomData))
    }
}

/// A pasted export: a list of formats, or one format (any other value
/// reads as one format that is not an object).
pub(super) enum PastedDocument<'a> {
    List(Vec<OptionalObject<FormatDocument<'a>>>),
    One(Box<OptionalObject<FormatDocument<'a>>>),
}

impl<'de: 'a, 'a> Deserialize<'de> for PastedDocument<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct PastedVisitor<'a>(PhantomData<PastedDocument<'a>>);

        impl<'de: 'a, 'a> Visitor<'de> for PastedVisitor<'a> {
            type Value = PastedDocument<'a>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut formats = Vec::new();
                while let Some(format) = seq.next_element::<OptionalObject<FormatDocument<'a>>>()? {
                    formats.push(format);
                }
                Ok(PastedDocument::List(formats))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                FormatDocument::deserialize(de::value::MapAccessDeserializer::new(map))
                    .map(|format| PastedDocument::One(Box::new(OptionalObject(Some(format)))))
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(PastedDocument::One(Box::new(OptionalObject(None))))
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(PastedDocument::One(Box::new(OptionalObject(None))))
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(PastedDocument::One(Box::new(OptionalObject(None))))
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(PastedDocument::One(Box::new(OptionalObject(None))))
            }

            fn visit_str<E: de::Error>(self, _: &str) -> Result<Self::Value, E> {
                Ok(PastedDocument::One(Box::new(OptionalObject(None))))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(PastedDocument::One(Box::new(OptionalObject(None))))
            }
        }

        deserializer.deserialize_any(PastedVisitor(PhantomData))
    }
}
