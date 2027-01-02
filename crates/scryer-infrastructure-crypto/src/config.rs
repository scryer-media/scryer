use std::sync::{Arc, RwLock};

use scryer_application::{AppError, AppResult};
use std::fmt;

use serde::de::{self, Deserialize, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

use crate::{
    EncryptionKey, decrypt_value as decrypt_at_rest_value, encrypt_value as encrypt_at_rest_value,
    is_encrypted,
};

pub fn current_encryption_key(
    state: &Arc<RwLock<Option<EncryptionKey>>>,
) -> AppResult<Option<EncryptionKey>> {
    state
        .read()
        .map(|value| value.clone())
        .map_err(|_| AppError::Repository("encryption key lock poisoned".to_string()))
}

pub fn maybe_encrypt_optional(
    key: Option<&EncryptionKey>,
    value: Option<&String>,
) -> AppResult<Option<String>> {
    encrypt_optional_value(key, value, "config_json", false)
}

pub fn maybe_encrypt_value(key: Option<&EncryptionKey>, value: &str) -> AppResult<String> {
    encrypt_value(key, value, "config_json", false)
}

pub fn encrypt_optional_value(
    key: Option<&EncryptionKey>,
    value: Option<&String>,
    label: &str,
    require_key: bool,
) -> AppResult<Option<String>> {
    value
        .map(|value| encrypt_value(key, value, label, require_key))
        .transpose()
}

pub fn encrypt_value(
    key: Option<&EncryptionKey>,
    value: &str,
    label: &str,
    require_key: bool,
) -> AppResult<String> {
    let Some(key) = key else {
        if require_key {
            return Err(AppError::Repository(format!(
                "{label} encryption requires encryption key"
            )));
        }
        return Ok(value.to_string());
    };
    encrypt_at_rest_value(key, value)
        .map_err(|error| AppError::Repository(format!("failed to encrypt {label}: {error}")))
}

pub fn decrypt_optional_value(
    key: Option<&EncryptionKey>,
    value: Option<String>,
    label: &str,
    require_key: bool,
) -> AppResult<Option<String>> {
    value
        .map(|value| decrypt_value(key, value, label, require_key))
        .transpose()
}

pub fn decrypt_value(
    key: Option<&EncryptionKey>,
    value: String,
    label: &str,
    require_key: bool,
) -> AppResult<String> {
    if !is_encrypted(&value) {
        return Ok(value);
    }

    let Some(key) = key else {
        if require_key {
            return Err(AppError::Repository(format!(
                "encrypted {label} requires encryption key"
            )));
        }
        return Ok(value);
    };

    decrypt_at_rest_value(key, &value)
        .map_err(|error| AppError::Repository(format!("failed to decrypt {label}: {error}")))
}

/// A stored `enabled_facets` column: a JSON array whose string entries are
/// kept in order and whose other entries are skipped. Anything but an array
/// is refused.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StoredEnabledFacets(pub Vec<String>);

impl<'de> Deserialize<'de> for StoredEnabledFacets {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ListVisitor;

        impl<'de> Visitor<'de> for ListVisitor {
            type Value = StoredEnabledFacets;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("enabled_facets as a JSON array")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut facets = Vec::new();
                while let Some(entry) = seq.next_element::<FacetEntry>()? {
                    if let FacetEntry(Some(facet)) = entry {
                        facets.push(facet);
                    }
                }
                Ok(StoredEnabledFacets(facets))
            }
        }

        deserializer.deserialize_seq(ListVisitor)
    }
}

/// One array entry: its text when it is a string, nothing otherwise.
struct FacetEntry(Option<String>);

impl<'de> Deserialize<'de> for FacetEntry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct EntryVisitor;

        impl<'de> Visitor<'de> for EntryVisitor {
            type Value = FacetEntry;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(FacetEntry(Some(value.to_owned())))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(FacetEntry(Some(value)))
            }

            fn visit_bool<E: de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(FacetEntry(None))
            }

            fn visit_i64<E: de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(FacetEntry(None))
            }

            fn visit_u64<E: de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(FacetEntry(None))
            }

            fn visit_f64<E: de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(FacetEntry(None))
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(FacetEntry(None))
            }

            fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(FacetEntry(None))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(FacetEntry(None))
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(FacetEntry(None))
            }
        }

        deserializer.deserialize_any(EntryVisitor)
    }
}

#[cfg(test)]
mod enabled_facets_tests {
    use super::StoredEnabledFacets;

    fn decode(text: &str) -> Option<Vec<String>> {
        scryer_codec::json::from_str::<StoredEnabledFacets>(text)
            .ok()
            .map(|facets| facets.0)
    }

    #[test]
    fn stored_enabled_facets_keep_strings_in_order_and_skip_other_entries() {
        assert_eq!(
            decode(r#"["series", 1, null, true, 2.5, ["movie"], {"a": "anime"}, "anime"]"#),
            Some(vec!["series".to_string(), "anime".to_string()])
        );
        assert_eq!(decode("[]"), Some(Vec::new()));
    }

    #[test]
    fn stored_enabled_facets_refuse_anything_but_an_array() {
        for text in [
            r#""series""#,
            r#"{"facets": ["series"]}"#,
            "null",
            "1",
            "[",
            "not json",
        ] {
            assert_eq!(decode(text), None, "{text}");
        }
    }
}
