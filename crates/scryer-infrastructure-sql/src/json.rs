//! Stored JSON columns, read and written through the one codec.
//!
//! Typed values go straight to text ([`json_arg`], [`canonical_json_text`])
//! and straight back ([`SqlRow::json_as`](super::runtime::SqlRow::json_as),
//! [`decode_compressed_json`]) without a `serde_json::Value` in between.
//! On Postgres a JSON or JSONB column is bound and read as its raw text
//! ([`JsonbText`], [`JsonbRaw`]), so the codec, not `sqlx`'s `serde_json`
//! adapter, does the parsing.

use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value as JsonValue;
use sqlx::Row;
use sqlx::postgres::{PgArgumentBuffer, PgTypeInfo, PgValueFormat, PgValueRef};
use sqlx::types::Json;
use sqlx::{Decode, Encode, Postgres, Type, TypeInfo as _, ValueRef as _};

use scryer_application::AppResult;

use super::compressed_blob::{compress_with_thread_context, decompress_with_thread_context};
use super::runtime::{SqlArg, SqlRow, repo_err};

const COMPRESSED_JSON_MAX_BYTES: usize = 1024 * 1024;
const COMPRESSED_JSON_LEVEL: i32 = 3;

/// Bound for one stored JSON column read back from the database. Scryer wrote
/// every such value itself; the largest (media analysis, release
/// explanations, settings catalogues) are well under a few MiB. Generous by
/// design: it only stops a corrupt row from being parsed without end.
pub const STORED_JSON_LIMITS: scryer_codec::json::Limits = scryer_codec::json::Limits {
    max_bytes: 64 * 1024 * 1024,
    max_depth: 128,
    ..scryer_codec::json::Limits::DEFAULT
};

pub fn canonical_json_text<T: Serialize + ?Sized>(value: &T) -> AppResult<String> {
    scryer_codec::json::to_string(value).map_err(repo_err)
}

pub fn canonical_json_arg<T: Serialize + ?Sized>(value: &T) -> AppResult<SqlArg> {
    canonical_json_text(value).map(SqlArg::Text)
}

/// A JSON column argument serialized from the typed value: text on SQLite,
/// JSONB on Postgres. Replaces `SqlArg::Json(serde_json::to_value(..))`.
pub fn json_arg<T: Serialize + ?Sized>(value: &T) -> AppResult<SqlArg> {
    canonical_json_text(value).map(SqlArg::JsonText)
}

/// [`json_arg`] for a list column whose writers stored `[]` when the value
/// failed to serialize. Lists of plain data always serialize; the fallback
/// only keeps that released behaviour.
pub fn json_list_arg<T: Serialize + ?Sized>(value: &T) -> SqlArg {
    SqlArg::JsonText(canonical_json_text(value).unwrap_or_else(|_| "[]".to_string()))
}

/// [`json_arg`] for an optional value; `None` binds SQL NULL.
pub fn opt_json_arg<T: Serialize>(value: Option<&T>) -> AppResult<SqlArg> {
    value
        .map(canonical_json_text)
        .transpose()
        .map(SqlArg::OptJsonText)
}

/// Decode a stored JSON column value into `T` through the codec.
pub fn decode_stored_json<T: DeserializeOwned>(text: &str) -> AppResult<T> {
    scryer_codec::json::from_str_bounded(text, STORED_JSON_LIMITS).map_err(repo_err)
}

pub fn encode_compressed_json<T: Serialize + ?Sized>(value: &T) -> AppResult<Vec<u8>> {
    let json = scryer_codec::json::to_vec(value).map_err(repo_err)?;
    if json.len() > COMPRESSED_JSON_MAX_BYTES {
        return Err(scryer_application::AppError::Repository(format!(
            "JSON payload is {} bytes, exceeding the {}-byte limit",
            json.len(),
            COMPRESSED_JSON_MAX_BYTES
        )));
    }
    compress_with_thread_context(&json, COMPRESSED_JSON_LEVEL, false).map_err(repo_err)
}

pub fn decode_compressed_json<T: DeserializeOwned>(encoded: &[u8]) -> AppResult<T> {
    let json =
        decompress_with_thread_context(encoded, COMPRESSED_JSON_MAX_BYTES).map_err(repo_err)?;
    // The decompressor stops at COMPRESSED_JSON_MAX_BYTES, which bounds the
    // decode below.
    scryer_codec::json::from_slice_bounded(
        &json,
        scryer_codec::json::Limits {
            max_bytes: COMPRESSED_JSON_MAX_BYTES,
            ..STORED_JSON_LIMITS
        },
    )
    .map_err(repo_err)
}

pub fn opt_json_text(row: &SqlRow, column: &str) -> AppResult<Option<String>> {
    match row {
        SqlRow::Sqlite(row) => {
            let raw: Option<String> = row.try_get(column).map_err(repo_err)?;
            Ok(raw.filter(|value| !value.trim().is_empty()))
        }
        SqlRow::Postgres(row) => {
            if let Ok(raw) = row.try_get::<Option<String>, _>(column) {
                return Ok(raw.filter(|value| !value.trim().is_empty()));
            }
            // Value kept: released versions returned the compact text a
            // `serde_json::Value` prints, not Postgres's own JSONB spacing,
            // and callers may show or store this text.
            let raw: Option<Json<JsonValue>> = row.try_get(column).map_err(repo_err)?;
            Ok(raw.map(|value| value.0.to_string()))
        }
    }
}

pub fn json_text_or(row: &SqlRow, column: &str, default: &str) -> AppResult<String> {
    Ok(opt_json_text(row, column)?.unwrap_or_else(|| default.to_string()))
}

/// Pre-serialized JSON bound to a Postgres JSON or JSONB parameter as is.
#[derive(Clone, Copy, Debug)]
pub struct JsonbText<'a>(pub &'a str);

impl Type<Postgres> for JsonbText<'_> {
    fn type_info() -> PgTypeInfo {
        <Json<()> as Type<Postgres>>::type_info()
    }

    fn compatible(ty: &PgTypeInfo) -> bool {
        <Json<()> as Type<Postgres>>::compatible(ty)
    }
}

impl Encode<'_, Postgres> for JsonbText<'_> {
    fn encode_by_ref(
        &self,
        buf: &mut PgArgumentBuffer,
    ) -> Result<sqlx::encode::IsNull, sqlx::error::BoxDynError> {
        // The parameter is declared JSONB (see `type_info`), whose binary
        // form is the version byte 1 followed by the JSON text.
        buf.push(1);
        buf.extend_from_slice(self.0.as_bytes());
        Ok(sqlx::encode::IsNull::No)
    }
}

/// The text of a Postgres JSON or JSONB value, borrowed from the row.
#[derive(Clone, Copy, Debug)]
pub struct JsonbRaw<'r>(pub &'r [u8]);

impl Type<Postgres> for JsonbRaw<'_> {
    fn type_info() -> PgTypeInfo {
        <Json<()> as Type<Postgres>>::type_info()
    }

    fn compatible(ty: &PgTypeInfo) -> bool {
        <Json<()> as Type<Postgres>>::compatible(ty)
    }
}

impl<'r> Decode<'r, Postgres> for JsonbRaw<'r> {
    fn decode(value: PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let binary_jsonb =
            value.format() == PgValueFormat::Binary && value.type_info().name() == "JSONB";
        let bytes = value.as_bytes()?;
        if !binary_jsonb {
            return Ok(Self(bytes));
        }
        match bytes.split_first() {
            Some((1, text)) => Ok(Self(text)),
            Some((version, _)) => {
                Err(format!("unsupported JSONB format version {version} (expected 1)").into())
            }
            None => Err("empty JSONB value".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Sample {
        name: String,
        count: u32,
        tags: Vec<String>,
    }

    #[test]
    fn json_list_arg_serializes_lists_compactly() {
        let ids = vec!["synthetic-1".to_string(), "synthetic-\"2\"".to_string()];
        match json_list_arg(&ids) {
            SqlArg::JsonText(text) => assert_eq!(text, r#"["synthetic-1","synthetic-\"2\""]"#),
            _ => panic!("expected JSON text"),
        }
        match json_list_arg(&[3_i64, -4]) {
            SqlArg::JsonText(text) => assert_eq!(text, "[3,-4]"),
            _ => panic!("expected JSON text"),
        }
    }

    #[test]
    fn json_arg_serializes_the_typed_value_compactly() {
        let sample = Sample {
            name: "synthetic".into(),
            count: 3,
            tags: vec!["a".into(), "b".into()],
        };
        let SqlArg::JsonText(text) = json_arg(&sample).unwrap() else {
            panic!("expected a JSON text argument");
        };
        assert_eq!(text, r#"{"name":"synthetic","count":3,"tags":["a","b"]}"#);
        assert_eq!(decode_stored_json::<Sample>(&text).unwrap(), sample);
    }

    #[test]
    fn opt_json_arg_binds_null_for_none() {
        assert!(matches!(
            opt_json_arg::<Sample>(None).unwrap(),
            SqlArg::OptJsonText(None)
        ));
    }

    #[test]
    fn compressed_json_round_trips_typed() {
        let sample = Sample {
            name: "x".repeat(4096),
            count: 7,
            tags: Vec::new(),
        };
        let encoded = encode_compressed_json(&sample).unwrap();
        assert_eq!(decode_compressed_json::<Sample>(&encoded).unwrap(), sample);
    }

    #[test]
    fn stored_json_rejects_malformed_text() {
        assert!(decode_stored_json::<Sample>("{\"name\":").is_err());
    }
}
