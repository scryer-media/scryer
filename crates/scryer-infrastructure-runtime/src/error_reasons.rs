//! Stable reasons for conditions raised at this infrastructure boundary.

scryer_application::reason_codes! {
    /// Why a backup could not be read or imported.
    pub enum BackupReason {
        /// backup blob payload is invalid base64
        BlobBase64Invalid => "DATASTORE_BACKUP_BLOB_BASE64_INVALID",
        /// backup blob payload is missing base64 bytes
        BlobBytesMissing => "DATASTORE_BACKUP_BLOB_BYTES_MISSING",
        /// backup bundle table set does not match the current restore catalog: missing [{}], unexpected []
        TableSetMismatch => "DATASTORE_BACKUP_TABLE_SET_MISMATCH",
        /// backup row for {table}:{line_number} is not an object
        RowNotObject => "DATASTORE_BACKUP_ROW_NOT_OBJECT",
        /// backup row contains an integer outside SQLite i64 range
        IntegerOutOfRange => "DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE",
        /// backup row contains an unsupported numeric value
        NumberUnsupported => "DATASTORE_BACKUP_NUMBER_UNSUPPORTED",
        /// backup row contains an unsupported PostgreSQL bytea value
        ByteaUnsupported => "DATASTORE_BACKUP_BYTEA_UNSUPPORTED",
        /// backup table payload missing for {table}: {error}
        TableMissing => "DATASTORE_BACKUP_TABLE_MISSING",
        /// failed to import backup row for {table}:{line_number}: {error}
        RowImportFailed => "DATASTORE_BACKUP_ROW_IMPORT_FAILED",
        /// failed to read backup row {table}:{line_number}: {error}
        RowUnreadable => "DATASTORE_BACKUP_ROW_UNREADABLE",
        /// invalid backup row for {table}:{line_number}: {error}
        RowInvalid => "DATASTORE_BACKUP_ROW_INVALID",
        /// restored database failed foreign key validation: {}
        ForeignKeyInvalid => "DATASTORE_BACKUP_FOREIGN_KEY_INVALID",
        /// The backup row is missing a required column.
        RequiredColumnMissing => "DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING",
        /// The backup row contains a blank required timestamp.
        TimestampBlank => "DATASTORE_BACKUP_TIMESTAMP_BLANK",
        /// The backup row contains null in a required column.
        RequiredColumnNull => "DATASTORE_BACKUP_REQUIRED_COLUMN_NULL",
    }
}

scryer_application::reason_codes! {
    /// Why restored data was refused.
    pub enum RestoreReason {
        /// failed to compact restored release explanation: {error}
        ExplanationCompactionFailed => "DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED",
        /// failed to encode restored domain event payload: {error}
        EventInvalid => "DATASTORE_RESTORED_EVENT_INVALID",
        /// failed to encode restored release explanation: {error}
        ExplanationInvalid => "DATASTORE_RESTORED_EXPLANATION_INVALID",
        /// prepared backup directory restore is only supported for PostgreSQL
        DirectoryEngineUnsupported => "DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED",
        /// present restored release explanation encoded as null
        ExplanationNull => "DATASTORE_RESTORED_EXPLANATION_NULL",
        /// restored {field} is invalid JSON: {error}
        JsonInvalid => "DATASTORE_RESTORED_JSON_INVALID",
        /// restored table {table} row count mismatch: expected {expected_rows}, got {actual_rows}
        TableRowCountMismatch => "DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH",
        /// restored {field} is unexpectedly null
        RequiredValueNull => "DATASTORE_RESTORED_REQUIRED_VALUE_NULL",
    }
}

scryer_application::reason_codes! {
    /// Why the configured datastore URL or its credentials were refused.
    pub enum DatastoreConnectionReason {
        /// failed to read SCRYER_DB_PASSWORD_FILE {}: {error}
        PasswordFileUnreadable => "DATASTORE_PASSWORD_FILE_UNREADABLE",
        /// failed to set PostgreSQL password on datastore URL
        PostgresPasswordInvalid => "DATASTORE_POSTGRES_PASSWORD_INVALID",
        /// failed to set PostgreSQL username on datastore URL
        PostgresUsernameInvalid => "DATASTORE_POSTGRES_USERNAME_INVALID",
        /// invalid SCRYER_DB_URL: {error}
        UrlInvalid => "DATASTORE_URL_INVALID",
        /// PostgreSQL datastore requires SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE, or a URL password
        PostgresPasswordRequired => "DATASTORE_POSTGRES_PASSWORD_REQUIRED",
        /// PostgreSQL datastore requires SCRYER_DB_USER or a URL username
        PostgresUsernameRequired => "DATASTORE_POSTGRES_USERNAME_REQUIRED",
        /// PostgreSQL datastore URL must include a database name
        PostgresDatabaseRequired => "DATASTORE_POSTGRES_DATABASE_REQUIRED",
        /// PostgreSQL datastore URL must include an explicit sslmode
        PostgresSslmodeRequired => "DATASTORE_POSTGRES_SSLMODE_REQUIRED",
        /// PostgreSQL datastore URL must include a host
        PostgresHostRequired => "DATASTORE_POSTGRES_HOST_REQUIRED",
        /// SCRYER_DB_PASSWORD_FILE did not contain a password
        PasswordFileEmpty => "DATASTORE_PASSWORD_FILE_EMPTY",
        /// unsupported datastore URL scheme '{scheme}'; expected sqlite, postgres, or postgresql
        UrlSchemeUnsupported => "DATASTORE_URL_SCHEME_UNSUPPORTED",
        /// unsupported PostgreSQL sslmode '{sslmode}'; expected disable, prefer, require, verify-ca, or verify-full
        PostgresSslmodeUnsupported => "DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED",
    }
}

#[cfg(test)]
mod tests {
    /// Every enum's codes beside the codes clients know, in order.
    const PINNED: &[(&[&str], &[&str])] = &[
        (
            super::BackupReason::CODES,
            &[
                "DATASTORE_BACKUP_BLOB_BASE64_INVALID",
                "DATASTORE_BACKUP_BLOB_BYTES_MISSING",
                "DATASTORE_BACKUP_TABLE_SET_MISMATCH",
                "DATASTORE_BACKUP_ROW_NOT_OBJECT",
                "DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE",
                "DATASTORE_BACKUP_NUMBER_UNSUPPORTED",
                "DATASTORE_BACKUP_BYTEA_UNSUPPORTED",
                "DATASTORE_BACKUP_TABLE_MISSING",
                "DATASTORE_BACKUP_ROW_IMPORT_FAILED",
                "DATASTORE_BACKUP_ROW_UNREADABLE",
                "DATASTORE_BACKUP_ROW_INVALID",
                "DATASTORE_BACKUP_FOREIGN_KEY_INVALID",
                "DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING",
                "DATASTORE_BACKUP_TIMESTAMP_BLANK",
                "DATASTORE_BACKUP_REQUIRED_COLUMN_NULL",
            ],
        ),
        (
            super::RestoreReason::CODES,
            &[
                "DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED",
                "DATASTORE_RESTORED_EVENT_INVALID",
                "DATASTORE_RESTORED_EXPLANATION_INVALID",
                "DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED",
                "DATASTORE_RESTORED_EXPLANATION_NULL",
                "DATASTORE_RESTORED_JSON_INVALID",
                "DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH",
                "DATASTORE_RESTORED_REQUIRED_VALUE_NULL",
            ],
        ),
        (
            super::DatastoreConnectionReason::CODES,
            &[
                "DATASTORE_PASSWORD_FILE_UNREADABLE",
                "DATASTORE_POSTGRES_PASSWORD_INVALID",
                "DATASTORE_POSTGRES_USERNAME_INVALID",
                "DATASTORE_URL_INVALID",
                "DATASTORE_POSTGRES_PASSWORD_REQUIRED",
                "DATASTORE_POSTGRES_USERNAME_REQUIRED",
                "DATASTORE_POSTGRES_DATABASE_REQUIRED",
                "DATASTORE_POSTGRES_SSLMODE_REQUIRED",
                "DATASTORE_POSTGRES_HOST_REQUIRED",
                "DATASTORE_PASSWORD_FILE_EMPTY",
                "DATASTORE_URL_SCHEME_UNSUPPORTED",
                "DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED",
            ],
        ),
    ];

    #[test]
    fn every_reason_keeps_its_code() {
        for (codes, pinned) in PINNED {
            assert_eq!(codes, pinned);
        }
    }

    #[test]
    fn every_declared_reason_is_listed() {
        let declared = include_str!("error_reasons.rs")
            .lines()
            .filter(|line| line.contains(" => \""))
            .count();
        let listed: usize = PINNED.iter().map(|(_, pinned)| pinned.len()).sum();
        assert_eq!(declared, listed);
    }

    #[test]
    fn reason_codes_are_distinct_and_stable_format() {
        let mut seen = std::collections::HashSet::new();
        for code in PINNED.iter().flat_map(|(codes, _)| codes.iter()) {
            assert!(seen.insert(*code), "duplicate reason: {code}");
            assert!(["DATASTORE_"].iter().any(|prefix| code.starts_with(prefix)));
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
            );
        }
    }
}
