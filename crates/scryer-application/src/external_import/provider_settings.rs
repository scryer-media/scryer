//! The settings of a Sonarr or Radarr download client, indexer or metadata
//! provider, read once from its `fields` list.

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;

use serde::Deserialize;
use serde::de::{self, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};

/// Supported Sonarr v4+ / Radarr v6+ builds replace sensitive field values
/// with this placeholder in all API responses (both list and individual GET
/// endpoints).
const ARR_MASKED_VALUE: &str = "********";

/// One setting's value. The importer reads text, numbers and switches;
/// lists and objects are kept only as present.
#[derive(Debug, Clone, PartialEq)]
pub enum ArrSettingValue {
    Null,
    Bool(bool),
    Integer(i64),
    Unsigned(u64),
    Float(f64),
    Text(String),
    /// A list or object.
    Other,
}

impl ArrSettingValue {
    /// A number written the way the source's JSON writer writes it.
    fn number_text(&self) -> Option<String> {
        match self {
            Self::Integer(value) => Some(value.to_string()),
            Self::Unsigned(value) => Some(value.to_string()),
            Self::Float(value) => {
                serde_json::Number::from_f64(*value).map(|number| number.to_string())
            }
            Self::Null | Self::Bool(_) | Self::Text(_) | Self::Other => None,
        }
    }

    fn non_empty_text(&self) -> Option<&str> {
        match self {
            Self::Text(text) if !text.is_empty() => Some(text),
            Self::Text(_)
            | Self::Null
            | Self::Bool(_)
            | Self::Integer(_)
            | Self::Unsigned(_)
            | Self::Float(_)
            | Self::Other => None,
        }
    }
}

impl<'de> Deserialize<'de> for ArrSettingValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ValueVisitor;

        impl<'de> Visitor<'de> for ValueVisitor {
            type Value = ArrSettingValue;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("any JSON value")
            }

            fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
                Ok(ArrSettingValue::Null)
            }

            fn visit_bool<E: de::Error>(self, value: bool) -> Result<Self::Value, E> {
                Ok(ArrSettingValue::Bool(value))
            }

            fn visit_i64<E: de::Error>(self, value: i64) -> Result<Self::Value, E> {
                Ok(ArrSettingValue::Integer(value))
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<Self::Value, E> {
                Ok(ArrSettingValue::Unsigned(value))
            }

            fn visit_f64<E: de::Error>(self, value: f64) -> Result<Self::Value, E> {
                Ok(ArrSettingValue::Float(value))
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(ArrSettingValue::Text(value.to_owned()))
            }

            fn visit_string<E: de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(ArrSettingValue::Text(value))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                while seq.next_element::<IgnoredAny>()?.is_some() {}
                Ok(ArrSettingValue::Other)
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                while map.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(ArrSettingValue::Other)
            }
        }

        deserializer.deserialize_any(ValueVisitor)
    }
}

/// A provider's settings by name. A repeated name keeps its last value.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProviderSettings(HashMap<String, ArrSettingValue>);

impl ProviderSettings {
    pub fn get(&self, key: &str) -> Option<&ArrSettingValue> {
        self.0.get(key)
    }

    /// Every setting, in no particular order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &ArrSettingValue)> {
        self.0.iter().map(|(name, value)| (name.as_str(), value))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// A non-empty text value, as sent (not trimmed).
    pub fn text(&self, key: &str) -> Option<String> {
        self.get(key)?.non_empty_text().map(str::to_owned)
    }

    /// Like [`Self::text`], but a value the source masked (`"********"`)
    /// is absent. For sensitive settings such as `apiKey` and `password`,
    /// so callers can tell when the real value was not returned.
    pub fn secret_text(&self, key: &str) -> Option<String> {
        self.get(key)?
            .non_empty_text()
            .filter(|text| *text != ARR_MASKED_VALUE)
            .map(str::to_owned)
    }

    /// A non-empty text value, or a number written as its JSON text.
    pub fn text_or_number(&self, key: &str) -> Option<String> {
        let value = self.get(key)?;
        value
            .non_empty_text()
            .map(str::to_owned)
            .or_else(|| value.number_text())
    }

    /// A bool, or the text `true`/`1` or `false`/`0` in any ASCII case
    /// (not trimmed).
    pub fn switch(&self, key: &str) -> Option<bool> {
        match self.get(key)? {
            ArrSettingValue::Bool(value) => Some(*value),
            ArrSettingValue::Text(text) => {
                let text: Cow<'_, str> = if text.bytes().any(|byte| byte.is_ascii_uppercase()) {
                    Cow::Owned(text.to_ascii_lowercase())
                } else {
                    Cow::Borrowed(text)
                };
                match text.as_ref() {
                    "true" | "1" => Some(true),
                    "false" | "0" => Some(false),
                    _ => None,
                }
            }
            ArrSettingValue::Null
            | ArrSettingValue::Integer(_)
            | ArrSettingValue::Unsigned(_)
            | ArrSettingValue::Float(_)
            | ArrSettingValue::Other => None,
        }
    }
}

impl FromIterator<(String, ArrSettingValue)> for ProviderSettings {
    fn from_iter<I: IntoIterator<Item = (String, ArrSettingValue)>>(entries: I) -> Self {
        Self(entries.into_iter().collect())
    }
}

impl<const N: usize> From<[(String, ArrSettingValue); N]> for ProviderSettings {
    fn from(entries: [(String, ArrSettingValue); N]) -> Self {
        entries.into_iter().collect()
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod tests {
    use super::{ArrSettingValue, ProviderSettings};

    fn settings(json: &str) -> ProviderSettings {
        let entries: Vec<(String, ArrSettingValue)> =
            scryer_codec::json::from_str(json).expect("valid JSON");
        entries.into_iter().collect()
    }

    #[test]
    fn text_is_a_non_empty_string_as_sent() {
        let settings = settings(
            r#"[["host", " example.invalid "], ["empty", ""], ["port", 8080],
                ["on", true], ["none", null], ["list", [1]], ["object", {"a": 1}]]"#,
        );
        assert_eq!(settings.text("host").as_deref(), Some(" example.invalid "));
        for key in ["empty", "port", "on", "none", "list", "object", "missing"] {
            assert_eq!(settings.text(key), None, "{key}");
        }
    }

    #[test]
    fn a_masked_secret_is_absent() {
        let settings = settings(
            r#"[["apiKey", "********"], ["password", "hunter"], ["blank", ""],
                ["spaced", " ******** "], ["number", 5]]"#,
        );
        assert_eq!(settings.secret_text("apiKey"), None);
        assert_eq!(settings.text("apiKey").as_deref(), Some("********"));
        assert_eq!(settings.secret_text("password").as_deref(), Some("hunter"));
        assert_eq!(settings.secret_text("blank"), None);
        assert_eq!(
            settings.secret_text("spaced").as_deref(),
            Some(" ******** ")
        );
        assert_eq!(settings.secret_text("number"), None);
    }

    #[test]
    fn a_number_reads_as_its_json_text() {
        let settings = settings(
            r#"[["port", 8080], ["negative", -1], ["big", 18446744073709551615],
                ["float", 1.5], ["whole_float", 2.0], ["text", "9090"], ["empty", ""],
                ["on", true]]"#,
        );
        let read = |key: &str| settings.text_or_number(key);
        assert_eq!(read("port").as_deref(), Some("8080"));
        assert_eq!(read("negative").as_deref(), Some("-1"));
        assert_eq!(read("big").as_deref(), Some("18446744073709551615"));
        assert_eq!(read("float").as_deref(), Some("1.5"));
        assert_eq!(read("whole_float").as_deref(), Some("2.0"));
        assert_eq!(read("text").as_deref(), Some("9090"));
        assert_eq!(read("empty"), None);
        assert_eq!(read("on"), None);
    }

    #[test]
    fn a_switch_is_a_bool_or_a_named_string_in_any_case() {
        let settings = settings(
            r#"[["a", true], ["b", false], ["c", "TRUE"], ["d", "1"], ["e", "False"],
                ["f", "0"], ["g", " true"], ["h", "yes"], ["i", 1], ["j", null]]"#,
        );
        let read = |key: &str| settings.switch(key);
        assert_eq!(
            ["a", "b", "c", "d", "e", "f"].map(read),
            [
                Some(true),
                Some(false),
                Some(true),
                Some(true),
                Some(false),
                Some(false)
            ]
        );
        for key in ["g", "h", "i", "j", "missing"] {
            assert_eq!(read(key), None, "{key}");
        }
    }

    #[test]
    fn a_repeated_name_keeps_its_last_value() {
        let settings = settings(r#"[["host", "first"], ["host", "last"]]"#);
        assert_eq!(settings.text("host").as_deref(), Some("last"));
        assert_eq!(settings.len(), 1);
    }
}
