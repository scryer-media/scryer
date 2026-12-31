use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use argon2::{Algorithm, Argon2, Params, Version};
use aws_lc_rs::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use aws_lc_rs::rand::{SystemRandom, generate};
use serde::{Deserialize, Serialize};

use crate::disk::{
    Access, Disk, EntryKind, Open, Parents, PathReading, Remove, Replace, ScratchDir, Staged,
};
use crate::{AppError, AppResult};

pub const BACKUP_FORMAT_VERSION: &str = "scryer-backup-bundle-v2";
pub const BACKUP_PLAINTEXT_EXTENSION: &str = ".tar.zst";
pub const BACKUP_ENCRYPTED_EXTENSION: &str = ".enc";
pub const LEGACY_BACKUP_PLAINTEXT_EXTENSION: &str = ".scryer-backup.tar.zst";
pub const LEGACY_BACKUP_ENCRYPTED_EXTENSION: &str = ".scryer-backup.enc";

const INSTANCE_SECRETS_FILENAME: &str = "instance-secrets.json";
const MANIFEST_FILENAME: &str = "manifest.json";
const TABLES_DIRNAME: &str = "tables";
pub const BLOB_MARKER_TYPE: &str = "__scryer_type";
pub const BLOB_MARKER_BASE64: &str = "base64";
pub const EXPORT_BATCH_SIZE: i64 = 1_000;
const ENCRYPTED_BUNDLE_MAGIC: [u8; 8] = [0x53, 0x42, 0x45, 0x5f, 0x96, 0x31, 0xc4, 0x2a];
const BACKUP_ENCRYPTION_VERSION_1: u8 = 1;
const BACKUP_ENCRYPTION_CHUNK_SIZE: usize = 1024 * 1024;
#[cfg(any(feature = "runtime-backups", test))]
const BACKUP_ENCRYPTION_TAG_LEN: usize = 16;
#[cfg(any(feature = "runtime-backups", test))]
const BACKUP_ENCRYPTION_MAX_CIPHERTEXT_CHUNK_LEN: usize =
    BACKUP_ENCRYPTION_CHUNK_SIZE + BACKUP_ENCRYPTION_TAG_LEN;
const BACKUP_ENCRYPTION_SALT_LEN: usize = 16;
const BACKUP_ENCRYPTION_NONCE_PREFIX_LEN: usize = 4;
const BACKUP_ENCRYPTION_METADATA_V1_LEN: usize =
    BACKUP_ENCRYPTION_SALT_LEN + BACKUP_ENCRYPTION_NONCE_PREFIX_LEN;
const BACKUP_ENCRYPTION_KEY_LEN: usize = 32;
const BACKUP_ENCRYPTION_ARGON2_M_COST_KIB: u32 = 65_536;
const BACKUP_ENCRYPTION_ARGON2_T_COST: u32 = 3;
const BACKUP_ENCRYPTION_ARGON2_P_COST: u32 = 1;

pub fn backup_table_part_filename(table: &str) -> String {
    format!("{table}.ndjson")
}

pub fn backup_table_part_relative_path(table: &str) -> String {
    format!("{TABLES_DIRNAME}/{}", backup_table_part_filename(table))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackupTableClassification {
    Export,
    ResetOnRestore,
    Rebuild,
    Ignore,
}

#[derive(Clone, Copy, Debug)]
pub struct BackupTableCatalogEntry {
    pub table: &'static str,
    pub classification: BackupTableClassification,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct BackupEncryptionMetadataV1 {
    salt: [u8; BACKUP_ENCRYPTION_SALT_LEN],
    nonce_prefix: [u8; BACKUP_ENCRYPTION_NONCE_PREFIX_LEN],
}

impl BackupEncryptionMetadataV1 {
    fn generate() -> AppResult<Self> {
        let rng = SystemRandom::new();
        let salt = generate::<[u8; BACKUP_ENCRYPTION_SALT_LEN]>(&rng)
            .map_err(|error| {
                AppError::Repository(format!(
                    "failed to generate backup encryption salt: {error}"
                ))
            })?
            .expose();
        let nonce_prefix = generate::<[u8; BACKUP_ENCRYPTION_NONCE_PREFIX_LEN]>(&rng)
            .map_err(|error| {
                AppError::Repository(format!(
                    "failed to generate backup encryption nonce prefix: {error}"
                ))
            })?
            .expose();
        Ok(Self { salt, nonce_prefix })
    }

    fn to_bytes(self) -> [u8; BACKUP_ENCRYPTION_METADATA_V1_LEN] {
        let mut bytes = [0_u8; BACKUP_ENCRYPTION_METADATA_V1_LEN];
        bytes[..BACKUP_ENCRYPTION_SALT_LEN].copy_from_slice(&self.salt);
        bytes[BACKUP_ENCRYPTION_SALT_LEN..].copy_from_slice(&self.nonce_prefix);
        bytes
    }

    #[cfg(any(feature = "runtime-backups", test))]
    fn from_bytes(bytes: &[u8]) -> AppResult<Self> {
        if bytes.len() != BACKUP_ENCRYPTION_METADATA_V1_LEN {
            return Err(AppError::validation_refused(
                crate::SecurityReason::BackupEncryptionMetadataInvalid,
                "backup encryption metadata is invalid",
            ));
        }

        let mut salt = [0_u8; BACKUP_ENCRYPTION_SALT_LEN];
        salt.copy_from_slice(&bytes[..BACKUP_ENCRYPTION_SALT_LEN]);
        let mut nonce_prefix = [0_u8; BACKUP_ENCRYPTION_NONCE_PREFIX_LEN];
        nonce_prefix.copy_from_slice(&bytes[BACKUP_ENCRYPTION_SALT_LEN..]);
        Ok(Self { salt, nonce_prefix })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct EncryptedBundleHeaderV1 {
    metadata: BackupEncryptionMetadataV1,
}

/// A backup written beside its destination and renamed into place by
/// [`Self::finish`]; dropped unfinished, it leaves the destination as it was.
struct AtomicOutputWriter {
    writer: BufWriter<Staged>,
}

impl AtomicOutputWriter {
    fn new(path: &Path) -> AppResult<Self> {
        let staged = Disk::process()
            .stage_blocking(path, Parents::Create, Access::OwnerOnly)
            .map_err(|error| {
                AppError::Repository(format!("failed to create staged backup output: {error}"))
            })?;
        Ok(Self {
            writer: BufWriter::new(staged),
        })
    }

    fn finish(self) -> AppResult<()> {
        let staged = self.writer.into_inner().map_err(|error| {
            AppError::Repository(format!(
                "failed to flush staged backup output: {}",
                error.error()
            ))
        })?;
        staged
            .commit_durable_blocking(Replace::Allowed)
            .map_err(|error| {
                AppError::Repository(format!("failed to persist staged backup output: {error}"))
            })?;
        Ok(())
    }
}

impl Write for AtomicOutputWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.writer.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

struct AeadChunkWriter<W> {
    writer: W,
    key: LessSafeKey,
    version: u8,
    metadata_bytes: [u8; BACKUP_ENCRYPTION_METADATA_V1_LEN],
    nonce_prefix: [u8; BACKUP_ENCRYPTION_NONCE_PREFIX_LEN],
    chunk_index: u64,
    buffer: Vec<u8>,
}

impl<W: Write> AeadChunkWriter<W> {
    fn new(mut writer: W, passphrase: &str) -> AppResult<Self> {
        let header = EncryptedBundleHeaderV1 {
            metadata: BackupEncryptionMetadataV1::generate()?,
        };
        let version = BACKUP_ENCRYPTION_VERSION_1;
        let metadata_bytes = header.metadata.to_bytes();
        let key_bytes = derive_backup_encryption_key(passphrase, &header.metadata.salt)?;
        let key = make_backup_aead_key(&key_bytes)?;

        writer.write_all(&ENCRYPTED_BUNDLE_MAGIC).map_err(|error| {
            AppError::Repository(format!("failed to write encrypted backup header: {error}"))
        })?;
        writer.write_all(&[version]).map_err(|error| {
            AppError::Repository(format!("failed to write encrypted backup version: {error}"))
        })?;
        writer
            .write_all(&(metadata_bytes.len() as u32).to_be_bytes())
            .map_err(|error| {
                AppError::Repository(format!(
                    "failed to write encrypted backup metadata length: {error}"
                ))
            })?;
        writer.write_all(&metadata_bytes).map_err(|error| {
            AppError::Repository(format!(
                "failed to write encrypted backup metadata: {error}"
            ))
        })?;

        Ok(Self {
            writer,
            key,
            version,
            metadata_bytes,
            nonce_prefix: header.metadata.nonce_prefix,
            chunk_index: 0,
            buffer: Vec::with_capacity(BACKUP_ENCRYPTION_CHUNK_SIZE),
        })
    }

    fn write_chunk(&mut self, plaintext: &[u8]) -> AppResult<()> {
        if plaintext.is_empty() {
            return Ok(());
        }

        let mut in_out = plaintext.to_vec();
        let nonce = chunk_nonce(self.nonce_prefix, self.chunk_index);
        let aad = chunk_aad(self.version, &self.metadata_bytes, self.chunk_index);
        self.key
            .seal_in_place_append_tag(nonce, Aad::from(aad.as_slice()), &mut in_out)
            .map_err(|error| {
                AppError::Repository(format!(
                    "failed to encrypt backup chunk {}: {error}",
                    self.chunk_index
                ))
            })?;

        let chunk_len = u32::try_from(in_out.len()).map_err(|_| {
            AppError::Repository("encrypted backup chunk length exceeds u32".into())
        })?;
        self.writer
            .write_all(&chunk_len.to_be_bytes())
            .and_then(|_| self.writer.write_all(&in_out))
            .map_err(|error| {
                AppError::Repository(format!(
                    "failed to write encrypted backup chunk {}: {error}",
                    self.chunk_index
                ))
            })?;
        self.chunk_index = self
            .chunk_index
            .checked_add(1)
            .ok_or_else(|| AppError::Repository("backup chunk index overflowed".into()))?;
        Ok(())
    }

    fn flush_buffer(&mut self) -> AppResult<()> {
        if self.buffer.is_empty() {
            return Ok(());
        }

        let buffer = std::mem::take(&mut self.buffer);
        self.write_chunk(&buffer)
    }

    fn finish(mut self) -> AppResult<W> {
        self.flush_buffer()?;
        self.writer.flush().map_err(|error| {
            AppError::Repository(format!("failed to finalize encrypted bundle: {error}"))
        })?;
        Ok(self.writer)
    }
}

impl<W: Write> Write for AeadChunkWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut consumed = 0_usize;
        while consumed < buf.len() {
            let remaining = BACKUP_ENCRYPTION_CHUNK_SIZE - self.buffer.len();
            let to_copy = remaining.min(buf.len() - consumed);
            self.buffer
                .extend_from_slice(&buf[consumed..consumed + to_copy]);
            consumed += to_copy;
            if self.buffer.len() == BACKUP_ENCRYPTION_CHUNK_SIZE {
                self.flush_buffer().map_err(app_error_to_io_error)?;
            }
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flush_buffer().map_err(app_error_to_io_error)?;
        self.writer.flush()
    }
}

#[cfg(any(feature = "runtime-backups", test))]
struct AeadChunkReader<R> {
    reader: R,
    key: LessSafeKey,
    metadata_bytes: [u8; BACKUP_ENCRYPTION_METADATA_V1_LEN],
    nonce_prefix: [u8; BACKUP_ENCRYPTION_NONCE_PREFIX_LEN],
    chunk_index: u64,
    plaintext: Vec<u8>,
    plaintext_offset: usize,
    finished: bool,
}

#[cfg(any(feature = "runtime-backups", test))]
impl<R: Read> AeadChunkReader<R> {
    fn new(reader: R, header: EncryptedBundleHeaderV1, passphrase: &str) -> AppResult<Self> {
        let metadata_bytes = header.metadata.to_bytes();
        let key_bytes = derive_backup_encryption_key(passphrase, &header.metadata.salt)?;
        let key = make_backup_aead_key(&key_bytes)?;
        Ok(Self {
            reader,
            key,
            metadata_bytes,
            nonce_prefix: header.metadata.nonce_prefix,
            chunk_index: 0,
            plaintext: Vec::new(),
            plaintext_offset: 0,
            finished: false,
        })
    }

    fn fill_plaintext(&mut self) -> AppResult<()> {
        crate::check_restore_deadline()?;
        if self.finished {
            return Ok(());
        }

        let Some(ciphertext_len) = read_encrypted_chunk_len(&mut self.reader)? else {
            self.finished = true;
            self.plaintext.clear();
            self.plaintext_offset = 0;
            return Ok(());
        };

        let mut in_out = vec![0_u8; ciphertext_len];
        self.reader.read_exact(&mut in_out).map_err(|error| {
            AppError::validation_refused(
                crate::SecurityReason::EncryptedBackupPayloadTruncatedInvalid,
                format!("encrypted backup payload is truncated or invalid: {error}"),
            )
        })?;

        let nonce = chunk_nonce(self.nonce_prefix, self.chunk_index);
        let aad = chunk_aad(
            BACKUP_ENCRYPTION_VERSION_1,
            &self.metadata_bytes,
            self.chunk_index,
        );
        let plaintext = self
            .key
            .open_in_place(nonce, Aad::from(aad.as_slice()), &mut in_out)
            .map_err(|_| {
                AppError::validation_refused(
                    crate::SecurityReason::FailedDecryptBackupBundle,
                    "failed to decrypt backup bundle: wrong password or corrupted data",
                )
            })?;
        let plaintext_len = plaintext.len();
        in_out.truncate(plaintext_len);
        self.plaintext = in_out;
        self.plaintext_offset = 0;
        self.chunk_index = self
            .chunk_index
            .checked_add(1)
            .ok_or_else(|| AppError::Repository("backup chunk index overflowed".into()))?;
        Ok(())
    }
}

#[cfg(any(feature = "runtime-backups", test))]
impl<R: Read> Read for AeadChunkReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }

        while self.plaintext_offset >= self.plaintext.len() && !self.finished {
            self.fill_plaintext().map_err(app_error_to_io_error)?;
        }

        if self.plaintext_offset >= self.plaintext.len() {
            return Ok(0);
        }

        let remaining = &self.plaintext[self.plaintext_offset..];
        let to_copy = remaining.len().min(buf.len());
        buf[..to_copy].copy_from_slice(&remaining[..to_copy]);
        self.plaintext_offset += to_copy;
        Ok(to_copy)
    }
}

pub const BACKUP_TABLE_CATALOG: &[BackupTableCatalogEntry] = &[
    BackupTableCatalogEntry {
        table: "_sqlx_migrations",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "application_migrations",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "application_compatibility_journal",
        classification: BackupTableClassification::Export,
    },
    // Legacy: no current migration creates this table, but installs that
    // upgraded through the pre-0122 schema may still carry it. The entry is
    // deliberately retained — an `Ignore` entry for an absent table costs
    // nothing, whereas removing it would make validate_backup_catalog reject
    // the schema of any install that still has the table, failing every backup
    // they take. Keep until a migration explicitly DROPs it everywhere.
    BackupTableCatalogEntry {
        table: "subtitle_providers",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "external_import_setup_secret_drafts",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "external_import_setup_instance_api_keys",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "external_import_setup_download_client_api_key_overrides",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "external_import_setup_download_client_password_overrides",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "external_import_setup_indexer_api_key_overrides",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "upstream_scheduler_states",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "upstream_destination_cooldowns",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "upstream_scheduler_rss_cadence",
        classification: BackupTableClassification::Ignore,
    },
    // Convergence coverage records durable observations of external
    // indexer searches. Internal state transitions must not erase that evidence.
    BackupTableCatalogEntry {
        table: "scope_indexer_coverage",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "settings_definitions",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "user_list_accounts",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "list_subscriptions",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "list_subscription_routes",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "list_memberships",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "list_exclusions",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "list_exclusion_external_ids",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "user_list_policies",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "list_sync_runs",
        classification: BackupTableClassification::Export,
    },
    // Gateway-owned vocabulary is fetched again on demand after restore.
    BackupTableCatalogEntry {
        table: "canonical_tag_vocabulary_cache",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // The gateway's reference bundle. A restore clears it together with the
    // hash it was applied from, so the next check fetches it again.
    BackupTableCatalogEntry {
        table: "reference_bundle_state",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "scene_numbering_shows",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "scene_numbering_ranges",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "scene_numbering_names",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "known_release_groups",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "season_names",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_presentation_selection",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // A cache-validity token. A restore clears it, and the restored rows it
    // covers create a fresh one; an exported token could repeat one in use.
    BackupTableCatalogEntry {
        table: "discovery_affinity_revision",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "title_search_terms",
        classification: BackupTableClassification::Rebuild,
    },
    // The fuzzy lane's catch-up queue. Rebuild rather than export: an
    // imported queue would name titles of the exporting library.
    BackupTableCatalogEntry {
        table: "title_search_index_queue",
        classification: BackupTableClassification::Rebuild,
    },
    // ICU sort keys for the projection rows above. They are only comparable
    // within one collation-data version, so exporting them would carry the
    // exporting build's collation into an importing build that may disagree.
    BackupTableCatalogEntry {
        table: "title_search_collation_keys",
        classification: BackupTableClassification::Rebuild,
    },
    // Holds the collation-data fingerprint the projection rows were written
    // with. The rebuild restamps it with the running build's fingerprint.
    BackupTableCatalogEntry {
        table: "title_search_meta",
        classification: BackupTableClassification::Rebuild,
    },
    // Derived from three `titles` columns by triggers on `titles`. Clearing
    // `titles` empties it through the cascade and importing the title rows
    // refills it, so exporting it as well would write every row twice.
    BackupTableCatalogEntry {
        table: "title_release_days",
        classification: BackupTableClassification::Rebuild,
    },
    BackupTableCatalogEntry {
        table: "blocklist",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "collection_external_ids",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "collections",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_metadata_tags",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_metadata_tag_sources",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_metadata_tag_source_keys",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_metadata_rating_summaries",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_metadata_rating_sources",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_metadata_external_ratings",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_credits",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_production_companies",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_content_ratings",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_content_certifications",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_awards",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_metadata_tags",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_metadata_tag_sources",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_metadata_tag_source_keys",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_metadata_rating_summaries",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_metadata_rating_sources",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_metadata_external_ratings",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_content_ratings",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_content_certifications",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_facets",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_item_library_provenance",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_item_rank_blobs",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_item_rank_components",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_item_subject_links",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_items",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_library_graph_payloads",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_library_graph_runs",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_neighbor_cache",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_pending_context_changes",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_section_items",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_sections",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_submitted_subjects",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_sync_runs",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_sync_state",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_external_ids",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_source_tag_values",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_source_tags",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_title_terms",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "discovery_titles",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "delay_profiles",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "delay_profile_facets",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "delay_profile_tags",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "delay_profile_libraries",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "domain_events",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "download_clients",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "download_client_bindings",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "download_cleanup",
        classification: BackupTableClassification::Export,
    },
    // Cleanup seeding progress. Clearing it on restore makes the next seed a
    // full pass over the restored downloads.
    BackupTableCatalogEntry {
        table: "download_cleanup_seed_state",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "downloads",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "download_import_artifacts",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "download_identity_states",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "download_queue_commands",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "download_submission_episode_links",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "download_submissions",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "episode_external_ids",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "episodes",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "event_subscriber_offsets",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "external_import_monitor_snapshot_chunks",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "external_subtitle_probe_cache",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "file_episode_map",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "history_events",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "image_proxy_cache_entries",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "image_proxy_sources",
        classification: BackupTableClassification::Export,
    },
    // Disk-space import blocks: the open incidents, their blocked members and
    // the notification receipts and retry counts for their events. Exported
    // with `domain_events` and `event_subscriber_offsets` so a restore keeps
    // the incident, its events and their delivery state consistent.
    BackupTableCatalogEntry {
        table: "import_space_incident_lock",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "import_space_incidents",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "import_space_members",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "import_space_notification_attempts",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "import_space_notification_receipts",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "imports",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "indexer_api_clients",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "indexer_api_client_grants",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "indexer_api_quotas",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "indexer_errors",
        classification: BackupTableClassification::Export,
    },
    // Short-lived learned emptiness per indexer and facet; a restored
    // instance relearns it within a few background searches.
    BackupTableCatalogEntry {
        table: "indexer_facet_learning",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "indexer_facet_learning_titles",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "indexer_monthly_usage",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "indexer_search_candidates",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "indexer_search_candidate_source_values",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "indexer_search_candidate_sources",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "indexer_search_run_candidate_sources",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "indexer_search_learning",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "indexer_search_runs",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // Listing cursors and reader ownership describe in-flight searches,
    // just like the search runs above. They are rebuilt after restoration.
    BackupTableCatalogEntry {
        table: "indexer_search_listings",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "indexer_search_listing_runs",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "indexer_search_listing_readers",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "indexer_system_backoffs",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "download_client_status",
        classification: BackupTableClassification::Export,
    },
    // Weaver replaces a link's refresh token on every use and ends the link
    // when an old one comes back. A restored token is an old one: using it
    // would also end the link of the instance the backup came from.
    BackupTableCatalogEntry {
        table: "weaver_links",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // Each row names scratch on this host's library roots; a restored
    // instance starts with no extraction it did not make itself.
    BackupTableCatalogEntry {
        table: "archive_extractions",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "proxy_configs",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "network_shares",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "indexers",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "libraries",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "library_probe_signatures",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "library_roots",
        classification: BackupTableClassification::Export,
    },
    // Root-id remaps are the durable audit and compatibility bridge for ids
    // held outside the database; rebuilding them would lose that history.
    // The quality profiles a library adds beside its main one: operator
    // configuration, restored with the library.
    BackupTableCatalogEntry {
        table: "library_quality_profile_slots",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "library_root_id_remaps",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "library_scan_unmatched_items",
        classification: BackupTableClassification::Export,
    },
    // Location operations are resumable, user-visible Activity records. Their
    // checkpoints, verification proofs, and ownership history are part of the
    // same durable operation record.
    BackupTableCatalogEntry {
        table: "location_operations",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "location_operation_plans",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "location_operation_title_checkpoints",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "location_operation_verifications",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "location_operation_owned_entities",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "location_file_resolutions",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "location_recovery_staging",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "location_transfer_progress",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "location_transfer_titles",
        classification: BackupTableClassification::Export,
    },
    // Stream generations belong to the target instance. Keep its seeded row
    // and never restore an older generation from another instance's backup.
    BackupTableCatalogEntry {
        table: "location_transfer_runtime",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "login_verification_challenges",
        classification: BackupTableClassification::Ignore,
    },
    // Lifecycle rules and exclusions are user intent. Evaluation,
    // candidate, and action rows preserve grace periods and the audit trail,
    // so they cannot be regenerated without changing lifecycle semantics.
    BackupTableCatalogEntry {
        table: "lifecycle_rule_sets",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "lifecycle_rule_set_libraries",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "lifecycle_rule_revisions",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "lifecycle_rule_exclusions",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "lifecycle_evaluation_runs",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "lifecycle_candidates",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "lifecycle_action_runs",
        classification: BackupTableClassification::Export,
    },
    // Sequence steps, immutable attempts, and Search receipts preserve both
    // mutation attribution and durable deduplication across a restore. The
    // terminal membership is the once-per-match latch, so every part of this
    // sequence safety state must remain with its candidate history.
    BackupTableCatalogEntry {
        table: "lifecycle_action_steps",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "lifecycle_action_step_attempts",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "lifecycle_action_job_receipts",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "lifecycle_sequence_terminal_memberships",
        classification: BackupTableClassification::Export,
    },
    // Request rules are user intent in exactly the way lifecycle rules are,
    // and their revisions are what a stored decision points at: dropping them
    // would leave every trace naming a rule revision that no longer exists.
    BackupTableCatalogEntry {
        table: "request_rule_sets",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "request_rule_set_libraries",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "request_rule_revisions",
        classification: BackupTableClassification::Export,
    },
    // The decision trace is the audit record of why a request resolved the way
    // it did; it cannot be recomputed, because the metadata it was judged on
    // has moved on.
    BackupTableCatalogEntry {
        table: "request_rule_decisions",
        classification: BackupTableClassification::Export,
    },
    // Staged request metadata is a short-lived copy of an SMG read; a
    // request row carries its own, and a restored instance stages again.
    BackupTableCatalogEntry {
        table: "media_request_staged_metadata",
        classification: BackupTableClassification::Rebuild,
    },
    // Which rule sets voted on each decision, written with the decision and
    // read for a rule set's decision count; it goes with the trace.
    BackupTableCatalogEntry {
        table: "request_rule_decision_rule_sets",
        classification: BackupTableClassification::Export,
    },
    // A lifecycle claim is what holds media against deletion. Losing one on a
    // restore would silently expose a leased title to the next lifecycle
    // pass, so it is exported like the candidates and action runs above.
    BackupTableCatalogEntry {
        table: "lifecycle_claims",
        classification: BackupTableClassification::Export,
    },
    // The admin-defined tag registry is user intent: every title and delay
    // profile tag points at one of its rows, and a restore without it would
    // refuse the very labels the restored titles carry.
    BackupTableCatalogEntry {
        table: "title_tag_definitions",
        classification: BackupTableClassification::Export,
    },
    // A title's labels and search overrides are operator intent, kept as
    // ordered rows beside the title.
    BackupTableCatalogEntry {
        table: "title_tags",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "series_movie_link_tags",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_search_languages",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_search_aliases",
        classification: BackupTableClassification::Export,
    },
    // A manual-import selection is deliberate user intent — the files a user
    // picked and the targets they mapped them to — held until the import
    // executes, so it is backed up like every other download/import lifecycle
    // table (download_submissions, download_identity_states, imports). Rows
    // reference a download-client item that may not exist after a restore, but
    // that is already self-healing: the tracked-download prune calls
    // delete_manual_import_selections_for_source once the download is observed
    // to be gone.
    BackupTableCatalogEntry {
        table: "manual_import_selection_candidates",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "manual_import_selections",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "media_files",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "media_issues",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "media_file_analyses",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "media_file_analysis_attempts",
        classification: BackupTableClassification::Export,
    },
    // What an encode was made from is acquisition provenance: the file is
    // judged by it, so a restore without it would re-judge every encode by
    // what it is now.
    BackupTableCatalogEntry {
        table: "media_file_sources",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "movie_entities",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "series_movie_links",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "file_series_movie_link_map",
        classification: BackupTableClassification::Export,
    },
    // Arr compatibility ids travel with the records they name, so a client
    // that stored an id keeps reaching the same record after a restore.
    BackupTableCatalogEntry {
        table: "arr_compat_ids",
        classification: BackupTableClassification::Export,
    },
    // Commands travel with the job runs they report, and keep their ids from
    // being issued again after a restore.
    BackupTableCatalogEntry {
        table: "arr_compat_commands",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "arr_compat_command_runs",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "media_server_connections",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "media_server_playback_items",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "media_server_default_library_grants",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "media_server_path_mappings",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "jellyfin_media_server_details",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "plex_media_server_details",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "emby_media_server_details",
        classification: BackupTableClassification::Export,
    },
    // Normalized watch observations are durable user data. Sync health is a
    // local snapshot that the next provider sweep can regenerate.
    BackupTableCatalogEntry {
        table: "media_server_user_media_signals",
        classification: BackupTableClassification::Export,
    },
    // Holds titles the server no longer does, so no sweep can rebuild it.
    BackupTableCatalogEntry {
        table: "media_server_watched_identities",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "media_server_signal_sync_state",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // Which links a sweep read is sweep bookkeeping like the sync state: a
    // restored instance observes nobody until its next sweep reads them again.
    BackupTableCatalogEntry {
        table: "media_server_signal_roster",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // Audience plays are re-read from the server every sweep, and their read
    // marker says when; a restored instance answers "anyone watched it" only
    // after its own next read.
    BackupTableCatalogEntry {
        table: "media_server_audience_plays",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "media_server_audience_reads",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // Audience favourites are re-read the same way, with a read state per
    // account; a restored instance answers the favourite facts only after
    // its own next read.
    BackupTableCatalogEntry {
        table: "media_server_audience_favorites",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "media_server_audience_favorite_reads",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "media_request_external_ids",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "media_request_requesters",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "media_requests",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "monitor_selections",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "notification_channels",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "notification_subscriptions",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "api_keys",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "oauth_client_redirect_uris",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "oauth_client_registrations",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "oauth_authorization_codes",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "oauth_refresh_grants",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "oauth_refresh_tokens",
        classification: BackupTableClassification::Export,
    },
    // Single-use links are short-lived credentials; a restore drops them.
    BackupTableCatalogEntry {
        table: "oidc_claim_links",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "oidc_group_mappings",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "oidc_provider_starting_groups",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "oidc_providers",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "pending_releases",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "permission_group_members",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "permission_groups",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "permission_set_libraries",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "permission_sets",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "plugin_catalog_sources",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "plugin_catalog_status",
        classification: BackupTableClassification::Export,
    },
    // Plex collections from lists: which lists are mirrored is operator
    // configuration; which items were added is reset, so the first pass after
    // a restore adds them again.
    BackupTableCatalogEntry {
        table: "plex_collection_lists",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "plex_collection_members",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // Each provider's block of collection sort numbers is configuration;
    // which sort title was pushed to which collection is reset.
    BackupTableCatalogEntry {
        table: "plex_collection_providers",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "plex_collection_titles",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "plugin_installations",
        classification: BackupTableClassification::Export,
    },
    // Poster overlays: operator configuration is exported; render state is
    // reset because the originals and outputs it points at live on disk
    // outside the bundle and are rebuilt by the next reconcile.
    // Episode masters and what was rendered from them: reset, so the next
    // pass fetches each episode's image again.
    BackupTableCatalogEntry {
        table: "poster_overlay_episode_masters",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // Season and episode badges pushed to a media server: exported, because
    // Scryer has no source image of its own for these items. The row holds
    // the uploaded digest that recognises Scryer's image without its marker
    // and points at the server's own image kept before the first push; when
    // the data directory comes back with the restore, the badge can still be
    // taken off. Reset would leave every badged item stuck.
    BackupTableCatalogEntry {
        table: "poster_overlay_item_state",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "poster_overlay_libraries",
        classification: BackupTableClassification::Export,
    },
    // Which media-server connections receive rendered posters is operator
    // configuration, with the image format each server last took.
    BackupTableCatalogEntry {
        table: "poster_overlay_push_connections",
        classification: BackupTableClassification::Export,
    },
    // Which overlay was pushed to which media-server item: reset, so the
    // first pass after a restore uploads each poster again.
    BackupTableCatalogEntry {
        table: "poster_overlay_push_state",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "poster_overlay_settings",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "poster_overlay_state",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "poster_overlay_templates",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "post_processing_script_runs",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "post_processing_scripts",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "quality_profile_audio_codec_allowlist",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "quality_profile_audio_codec_blocklist",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "quality_profile_quality_tiers",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "quality_profile_source_allowlist",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "quality_profile_source_blocklist",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "quality_profile_video_codec_allowlist",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "quality_profile_video_codec_blocklist",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "quality_profile_transcoding",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "quality_profiles",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "release_decisions",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "release_download_attempts",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "rule_set_history",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "rule_set_history_sources",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "paired_devices",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "rule_pack_dismissals",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "rule_pack_installations",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "rule_pack_members",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "rule_sets",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "seeding_profiles",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "settings_values",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "subtitle_blocklist",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "subtitle_downloads",
        classification: BackupTableClassification::Export,
    },
    // Subtitle language profiles and the profile each library and title
    // names: operator configuration, restored with them.
    BackupTableCatalogEntry {
        table: "subtitle_language_profiles",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "library_subtitle_profiles",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_subtitle_profiles",
        classification: BackupTableClassification::Export,
    },
    // Subtitles Scryer chose below a full match and still searches a better
    // one for. The score and the hash of the file as Scryer left it cannot
    // be worked out again, so the rows travel with their downloads.
    BackupTableCatalogEntry {
        table: "subtitle_upgrades",
        classification: BackupTableClassification::Export,
    },
    // The list of files missing a wanted subtitle is worked out from the
    // restored titles, files and profiles. A restore clears the list and
    // the work queued against the old catalog, then asks for one full
    // rebuild.
    BackupTableCatalogEntry {
        table: "subtitle_missing",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "subtitle_missing_marks",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "subtitle_missing_rebuilds",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // Automatic-search delays only; a restore starts every file fresh.
    BackupTableCatalogEntry {
        table: "subtitle_search_backoffs",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "subtitle_provider_configs",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_external_ids",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_image_blobs",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "title_image_variants",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "title_images",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // The artwork the metadata gateway lists for a title; the next hydration
    // lists it again.
    BackupTableCatalogEntry {
        table: "title_artworks",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // The artwork a user picked for a title: their choice, restored with the
    // title. A pick whose artwork the gateway no longer lists after the
    // restore falls back to the automatic artwork.
    BackupTableCatalogEntry {
        table: "title_artwork_choices",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_more_like_this_items",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "title_anime_numbering_bridges",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // A title's own choices for its library's added quality profiles:
    // operator configuration, restored with the title.
    BackupTableCatalogEntry {
        table: "title_quality_profile_slots",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "title_recommendation_cards",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // Frozen community season numbers: a restore must keep them, or the next
    // hydration could lay an existing library out under different seasons.
    BackupTableCatalogEntry {
        table: "title_library_layout_assignments",
        classification: BackupTableClassification::Export,
    },
    // Pending cleanup work, like `download_cleanup`: the deletes it records
    // are already in the exported catalog, and only these rows lead
    // housekeeping to their recycle-bin entries.
    BackupTableCatalogEntry {
        table: "title_recycle_purges",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "titles",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "totp_credentials",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "totp_enrollment_challenges",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "totp_failed_attempts",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "totp_recovery_codes",
        classification: BackupTableClassification::Export,
    },
    // Dropped by 0389, which copies it into `permission_sets`. The entry
    // stays so a schema that still has the table is not rejected.
    BackupTableCatalogEntry {
        table: "user_app_permission_masks",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "user_discovery_dismissals",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "user_external_accounts",
        classification: BackupTableClassification::Export,
    },
    // Dropped by 0389, which copies it into `permission_sets`. The entry
    // stays so a schema that still has the table is not rejected.
    BackupTableCatalogEntry {
        table: "user_library_permission_masks",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "user_saved_filter_defaults",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "user_saved_filters",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "user_ui_catalog_views",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "user_ui_dashboard_layout_items",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "user_ui_dashboard_layouts",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "user_ui_settings",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "user_ui_table_columns",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "user_ui_tours",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "users",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "wanted_items",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "webauthn_challenges",
        classification: BackupTableClassification::Ignore,
    },
    BackupTableCatalogEntry {
        table: "webauthn_credentials",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "workflow_operations",
        classification: BackupTableClassification::Export,
    },
    // Short-lived encrypted source credentials; the configurations an import
    // saved carry their own copies, so a backup never needs these.
    BackupTableCatalogEntry {
        table: "workflow_private_inputs",
        classification: BackupTableClassification::Ignore,
    },
    // Transcoding: operator configuration, the workers and hosts and what
    // they reported, and each job with its history. A job open at the backup
    // is settled as one interrupted by a restart.
    BackupTableCatalogEntry {
        table: "transcode_jobs",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "transcode_link_identity",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "transcode_profiles",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "transcode_ssh_hosts",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "transcode_storage_mappings",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "transcode_worker_capabilities",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "transcode_worker_schedules",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "transcode_worker_parked_jobs",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "transcode_workers",
        classification: BackupTableClassification::Export,
    },
    // One-time secrets with a short life; a new one is issued by registering
    // the worker again.
    BackupTableCatalogEntry {
        table: "transcode_worker_enrolment_tokens",
        classification: BackupTableClassification::Ignore,
    },
    // Disc imports go with the import records and the jobs that read and
    // transcode them. A restore checks at start-up that the disc copy each
    // one names is still there.
    BackupTableCatalogEntry {
        table: "disc_import_titles",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "optical_imports",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "optical_draft_titles",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "optical_draft_episodes",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "optical_draft_pieces",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "optical_unreadable_files",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "optical_read_evidence",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "optical_title_evidence",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "optical_title_checks",
        classification: BackupTableClassification::Export,
    },
    BackupTableCatalogEntry {
        table: "optical_title_faults",
        classification: BackupTableClassification::Export,
    },
    // The operator's disc key files by name, size and digest. Their bytes are
    // never in the database, so no backup holds a key.
    BackupTableCatalogEntry {
        table: "optical_key_files",
        classification: BackupTableClassification::Export,
    },
    // Previews waiting, running or failed for a disc copy on this host; the
    // operator asks for one again.
    BackupTableCatalogEntry {
        table: "optical_previews",
        classification: BackupTableClassification::ResetOnRestore,
    },
    // Stills a disc's worker made ahead of its read: their files are in this
    // host's scratch, and an inspection of the disc makes them again.
    BackupTableCatalogEntry {
        table: "optical_early_previews",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "optical_early_preview_misses",
        classification: BackupTableClassification::ResetOnRestore,
    },
    BackupTableCatalogEntry {
        table: "optical_early_preview_ends",
        classification: BackupTableClassification::ResetOnRestore,
    },
];

/// A `ResetOnRestore` table whose rows only title metadata hydration writes.
#[derive(Clone, Copy, Debug)]
pub struct BackupHydrationDerivedTable {
    pub table: &'static str,
    /// Facets whose hydration populates the table; `None` is every facet.
    pub facets: Option<&'static [scryer_domain::MediaFacet]>,
}

/// `ResetOnRestore` tables that nothing but title metadata hydration rebuilds.
///
/// `titles` is exported with `metadata_fetched_at`, so a restored title reads
/// as freshly hydrated: neither background hydration nor a user refresh
/// re-fetches it before its metadata refresh interval lapses. A restore
/// therefore schedules hydration for every previously hydrated title of a
/// listed facet.
///
/// The other title-scoped reset tables rebuild without hydration and are
/// deliberately absent: the title image cache refills from each title's source
/// URLs, and more-like-this recommendations (with their cards) refresh
/// whenever a title has none. A new reset table that only hydration writes
/// belongs here.
pub const BACKUP_RESTORE_HYDRATION_DERIVED_TABLES: &[BackupHydrationDerivedTable] = &[
    BackupHydrationDerivedTable {
        table: "title_anime_numbering_bridges",
        facets: Some(&[scryer_domain::MediaFacet::Anime]),
    },
    // The artwork picker reads only the stored catalog.
    BackupHydrationDerivedTable {
        table: "title_artworks",
        facets: None,
    },
];

/// Whether a restore drops state for titles of `facet` that only hydration
/// can rebuild.
pub fn restore_resets_hydration_derived_state(facet: &scryer_domain::MediaFacet) -> bool {
    BACKUP_RESTORE_HYDRATION_DERIVED_TABLES
        .iter()
        .any(|entry| entry.facets.is_none_or(|facets| facets.contains(facet)))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupBundleInspectSummary {
    pub format_version: String,
    pub created_at: String,
    pub source_scryer_version: String,
    pub source_engine: String,
    pub source_migration_key: Option<String>,
    pub encrypted: bool,
    pub row_counts: BTreeMap<String, u64>,
}

impl BackupBundleInspectSummary {
    pub fn total_rows(&self) -> u64 {
        self.row_counts.values().copied().sum()
    }
}

/// Tables this build expects to find in a restorable bundle.
///
/// The set is a property of the catalog above, not of any live connection, so
/// inspect-time validation can reach the same answer the apply path reaches
/// without opening a datastore.
pub fn backup_export_table_names() -> Vec<String> {
    BACKUP_TABLE_CATALOG
        .iter()
        .filter(|entry| entry.classification == BackupTableClassification::Export)
        .map(|entry| entry.table.to_string())
        .collect()
}

/// Guidance appended to every table-set rejection.
///
/// A bundle restores only into the Scryer version that wrote it; cross-version
/// restore is not a supported operation. Stating the supported rollback path
/// here keeps the advice with the only error an operator sees.
pub const RESTORE_VERSION_CONTRACT_HINT: &str = "A backup restores only into the same Scryer version that created it. To roll back, start a fresh container on the previous version and apply this backup on its first boot.";

pub fn validate_restore_manifest_table_set(
    row_counts: &BTreeMap<String, u64>,
    export_tables: &[String],
) -> AppResult<()> {
    let expected_tables = export_tables.iter().cloned().collect::<BTreeSet<_>>();
    let manifest_tables = row_counts.keys().cloned().collect::<BTreeSet<_>>();
    if manifest_tables == expected_tables {
        return Ok(());
    }

    let missing = expected_tables
        .difference(&manifest_tables)
        .cloned()
        .collect::<Vec<_>>();
    let unexpected = manifest_tables
        .difference(&expected_tables)
        .cloned()
        .collect::<Vec<_>>();
    Err(AppError::validation_refused(
        crate::SecurityReason::BackupBundleTableSetDoesNotMatchCurrentRestoreCatalog,
        format!(
            "backup bundle table set does not match the current restore catalog: missing [{}], unexpected [{}]. {}",
            missing.join(", "),
            unexpected.join(", "),
            RESTORE_VERSION_CONTRACT_HINT
        ),
    ))
}

/// Apply the restore gate to an inspected bundle before the operator commits to it.
///
/// `applyRestoreBundle` runs the same check against a freshly migrated schema.
/// Running it at inspect time costs nothing and turns a late, destructive-looking
/// failure into an answer the operator gets while they can still act on it.
pub fn validate_inspected_bundle_is_restorable(
    summary: &BackupBundleInspectSummary,
) -> AppResult<()> {
    validate_restore_manifest_table_set(&summary.row_counts, &backup_export_table_names())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupBundleManifest {
    pub format_version: String,
    pub created_at: String,
    pub source_scryer_version: String,
    pub source_engine: String,
    pub source_migration_key: Option<String>,
    pub encrypted: bool,
    pub row_counts: BTreeMap<String, u64>,
    pub part_checksums: BTreeMap<String, String>,
}

impl BackupBundleManifest {
    pub fn summary(&self) -> BackupBundleInspectSummary {
        BackupBundleInspectSummary {
            format_version: self.format_version.clone(),
            created_at: self.created_at.clone(),
            source_scryer_version: self.source_scryer_version.clone(),
            source_engine: self.source_engine.clone(),
            source_migration_key: self.source_migration_key.clone(),
            encrypted: self.encrypted,
            row_counts: self.row_counts.clone(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BackupInstanceSecrets {
    encryption_master_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    jwt_signing_secret: Option<String>,
    smg_registration_secret: Option<String>,
    smg_gateway_url: Option<String>,
}

impl BackupInstanceSecrets {
    pub fn from_export_secrets(secrets: BackupExportSecrets) -> Self {
        Self {
            encryption_master_key: secrets.encryption_master_key,
            jwt_signing_secret: secrets.jwt_signing_secret,
            smg_registration_secret: secrets.smg_registration_secret,
            smg_gateway_url: secrets.smg_gateway_url,
        }
    }

    pub fn to_env_file(&self) -> String {
        let mut output = String::new();
        push_env_assignment(
            &mut output,
            "SCRYER_ENCRYPTION_KEY",
            &self.encryption_master_key,
        );
        if let Some(value) = self.jwt_signing_secret.as_deref() {
            push_env_assignment(&mut output, "SCRYER_JWT_SIGNING_SECRET", value);
        }
        if let Some(value) = self.smg_registration_secret.as_deref() {
            push_env_assignment(&mut output, "SCRYER_SMG_REGISTRATION_SECRET", value);
        }
        if let Some(value) = self.smg_gateway_url.as_deref() {
            push_env_assignment(&mut output, "SCRYER_METADATA_GATEWAY_GRAPHQL_URL", value);
        }
        output
    }
}

#[derive(Clone, Debug)]
pub struct BackupExportSecrets {
    pub encryption_master_key: String,
    /// The stored-credential salt, carried only when the restored instance
    /// could not rebuild it from the registration secret the bundle also
    /// carries. Writing it would pin the restore to it for sessions too.
    pub jwt_signing_secret: Option<String>,
    pub smg_registration_secret: Option<String>,
    pub smg_gateway_url: Option<String>,
}

#[derive(Clone, Debug)]
pub struct BackupBundleExportRequest {
    pub output_path: PathBuf,
    pub passphrase: String,
    pub source_migration_key: Option<String>,
    pub source_scryer_version: String,
    pub source_engine: String,
    pub secrets: BackupExportSecrets,
}

#[derive(Clone, Debug)]
pub struct BackupExportOutcome {
    pub summary: BackupBundleInspectSummary,
}

pub struct BackupBundleStaging {
    staging: Arc<ScratchDir>,
    row_counts: BTreeMap<String, u64>,
    part_checksums: BTreeMap<String, String>,
}

/// The tables directory of a staged export, for blocking work that writes
/// into it. Every clone keeps the whole staging directory on disk, so it is
/// removed only once the last holder is gone: an export dropped while a
/// blocking write is still running never leaves that write's file behind.
#[derive(Clone)]
pub struct BackupStagingTablesDir {
    staging: Arc<ScratchDir>,
}

impl BackupStagingTablesDir {
    pub fn path(&self) -> PathBuf {
        self.staging.path().join(TABLES_DIRNAME)
    }
}

#[derive(Clone, Debug)]
pub struct BackupRestorePreparedBundle {
    summary: BackupBundleInspectSummary,
    instance_secrets_env: String,
}

#[derive(Clone, Debug)]
pub struct PreparedBackupBundleDirectory {
    root: PathBuf,
    manifest: BackupBundleManifest,
}

impl BackupRestorePreparedBundle {
    pub fn from_summary_and_instance_secrets_env(
        summary: BackupBundleInspectSummary,
        instance_secrets_env: String,
    ) -> Self {
        Self {
            summary,
            instance_secrets_env,
        }
    }

    pub fn summary(&self) -> &BackupBundleInspectSummary {
        &self.summary
    }

    pub fn instance_secrets_env(&self) -> String {
        self.instance_secrets_env.clone()
    }
}

impl PreparedBackupBundleDirectory {
    pub fn load(root: &Path) -> AppResult<Self> {
        let manifest = load_manifest(root)?;
        validate_extracted_bundle(root, &manifest)?;
        Ok(Self {
            root: root.to_path_buf(),
            manifest,
        })
    }

    pub fn tables_dir(&self) -> PathBuf {
        self.root.join(TABLES_DIRNAME)
    }

    pub fn manifest(&self) -> &BackupBundleManifest {
        &self.manifest
    }

    pub fn summary(&self) -> BackupBundleInspectSummary {
        self.manifest.summary()
    }

    pub fn instance_secrets_env(&self) -> AppResult<String> {
        Ok(load_instance_secrets(&self.root)?.to_env_file())
    }
}

impl BackupBundleStaging {
    pub fn new() -> AppResult<Self> {
        let disk = Disk::process();
        let staging = disk.scratch_dir_blocking("scry-bs-").map_err(|error| {
            AppError::Repository(format!("failed to create backup staging dir: {error}"))
        })?;
        disk.create_dir_blocking(&staging.path().join(TABLES_DIRNAME), Parents::Create)
            .map_err(|error| {
                AppError::Repository(format!("failed to create tables staging dir: {error}"))
            })?;

        Ok(Self {
            staging: Arc::new(staging),
            row_counts: BTreeMap::new(),
            part_checksums: BTreeMap::new(),
        })
    }

    pub fn tables_dir(&self) -> PathBuf {
        self.staging.path().join(TABLES_DIRNAME)
    }

    /// A handle on the tables directory that keeps the staging directory
    /// alive for as long as it is held; see [`BackupStagingTablesDir`].
    pub fn shared_tables_dir(&self) -> BackupStagingTablesDir {
        BackupStagingTablesDir {
            staging: Arc::clone(&self.staging),
        }
    }

    pub fn record_table_part(
        &mut self,
        table: &str,
        row_count: u64,
        checksum: String,
    ) -> AppResult<()> {
        self.row_counts.insert(table.to_string(), row_count);
        let rel_path = backup_table_part_relative_path(table);
        self.part_checksums.insert(rel_path, checksum);
        Ok(())
    }

    pub fn finish(self, request: BackupBundleExportRequest) -> AppResult<BackupExportOutcome> {
        self.finish_unless_abandoned(request, &FinishGate::default())
    }

    /// [`Self::finish`] on the blocking pool, so compressing and encrypting
    /// the bundle never holds an async worker. When the caller stops waiting
    /// (a timeout drops this future), the bundle is not committed to its
    /// output path; a commit already under way completes before the drop
    /// returns, so the caller's failure handling always sees the final state.
    pub async fn finish_off_runtime(
        self,
        request: BackupBundleExportRequest,
    ) -> AppResult<BackupExportOutcome> {
        let gate = Arc::new(FinishGate::default());
        let abandon_on_drop = AbandonFinishOnDrop(Some(Arc::clone(&gate)));
        let joined =
            tokio::task::spawn_blocking(move || self.finish_unless_abandoned(request, &gate)).await;
        abandon_on_drop.disarm();
        match joined {
            Ok(result) => result,
            Err(error) if error.is_panic() => std::panic::resume_unwind(error.into_panic()),
            Err(error) => Err(AppError::Repository(format!(
                "backup bundle export task failed: {error}"
            ))),
        }
    }

    fn finish_unless_abandoned(
        mut self,
        request: BackupBundleExportRequest,
        gate: &FinishGate,
    ) -> AppResult<BackupExportOutcome> {
        if request.passphrase.trim().is_empty() {
            return Err(AppError::validation_refused(
                crate::SecurityReason::BackupExportRequiresNonEmptyPassword,
                "backup export requires a non-empty password",
            ));
        }

        let instance_secrets = BackupInstanceSecrets::from_export_secrets(request.secrets);
        let instance_secrets_path = self.staging.path().join(INSTANCE_SECRETS_FILENAME);
        write_json_file(&instance_secrets_path, &instance_secrets)?;
        self.part_checksums.insert(
            INSTANCE_SECRETS_FILENAME.to_string(),
            checksum_hex(&instance_secrets_path)?,
        );

        let manifest = BackupBundleManifest {
            format_version: BACKUP_FORMAT_VERSION.to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            source_scryer_version: request.source_scryer_version,
            source_engine: request.source_engine,
            source_migration_key: request.source_migration_key,
            encrypted: true,
            row_counts: self.row_counts,
            part_checksums: self.part_checksums,
        };
        let manifest_path = self.staging.path().join(MANIFEST_FILENAME);
        write_json_file(&manifest_path, &manifest)?;

        let writer = AtomicOutputWriter::new(&request.output_path)?;
        let writer = AeadChunkWriter::new(writer, &request.passphrase)?;
        let writer = write_bundle_payload(self.staging.path(), writer)?.finish()?;
        let abandoned = gate
            .abandoned
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if *abandoned {
            return Err(AppError::Repository(
                "backup bundle export was abandoned before it was committed".into(),
            ));
        }
        writer.finish()?;
        drop(abandoned);

        Ok(BackupExportOutcome {
            summary: manifest.summary(),
        })
    }
}

/// Whether the caller of [`BackupBundleStaging::finish_off_runtime`] stopped
/// waiting. The commit holds the lock, so abandoning waits for a commit that
/// has already started instead of racing it.
#[derive(Default)]
struct FinishGate {
    abandoned: std::sync::Mutex<bool>,
}

struct AbandonFinishOnDrop(Option<Arc<FinishGate>>);

impl AbandonFinishOnDrop {
    fn disarm(mut self) {
        self.0 = None;
    }
}

impl Drop for AbandonFinishOnDrop {
    fn drop(&mut self) {
        if let Some(gate) = self.0.take() {
            *gate
                .abandoned
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = true;
        }
    }
}

pub fn inspect_backup_bundle(
    bundle_path: &Path,
    passphrase: Option<&str>,
) -> AppResult<BackupBundleInspectSummary> {
    crate::check_restore_deadline()?;
    let extracted = extract_bundle_to_tempdir(bundle_path, passphrase)?;
    crate::check_restore_deadline()?;
    let manifest = load_manifest(extracted.path())?;
    validate_extracted_bundle(extracted.path(), &manifest)?;
    Ok(manifest.summary())
}

pub struct BackupBundleRestorePayload {
    extracted: ScratchDir,
    manifest: BackupBundleManifest,
}

impl BackupBundleRestorePayload {
    pub fn tables_dir(&self) -> PathBuf {
        self.extracted.path().join(TABLES_DIRNAME)
    }

    pub fn manifest(&self) -> &BackupBundleManifest {
        &self.manifest
    }

    pub fn summary(&self) -> BackupBundleInspectSummary {
        self.manifest.summary()
    }

    pub fn instance_secrets_env(&self) -> AppResult<String> {
        Ok(load_instance_secrets(self.extracted.path())?.to_env_file())
    }

    pub fn persist_extracted_dir(&self, target_root: &Path) -> AppResult<()> {
        let disk = Disk::process();
        // Only a path that resolves to something is cleared; a dangling link
        // or a path that cannot be read is left alone.
        if disk.follow_blocking(target_root).exists() == Some(true) {
            disk.remove_blocking(target_root, Remove::Tree)
                .map_err(|error| {
                    AppError::Repository(format!(
                        "failed to clear prepared backup directory {}: {error}",
                        target_root.display()
                    ))
                })?;
        }
        copy_directory_contents(self.extracted.path(), target_root)
    }
}

pub fn prepare_backup_restore_payload(
    bundle_path: &Path,
    passphrase: Option<&str>,
) -> AppResult<BackupBundleRestorePayload> {
    crate::check_restore_deadline()?;
    let extracted = extract_bundle_to_tempdir(bundle_path, passphrase)?;
    crate::check_restore_deadline()?;
    let manifest = load_manifest(extracted.path())?;
    validate_extracted_bundle(extracted.path(), &manifest)?;

    Ok(BackupBundleRestorePayload {
        extracted,
        manifest,
    })
}

fn push_env_assignment(output: &mut String, key: &str, value: &str) {
    output.push_str(key);
    output.push('=');
    output.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => output.push_str("\\\\"),
            '"' => output.push_str("\\\""),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            _ => output.push(ch),
        }
    }
    output.push_str("\"\n");
}

fn write_json_file(path: &Path, value: &impl Serialize) -> AppResult<()> {
    let file = Disk::process()
        .open_blocking(path, Open::create())
        .map_err(|error| {
            AppError::Repository(format!("failed to create {}: {error}", path.display()))
        })?;
    let writer = BufWriter::new(file);
    scryer_codec::json::to_writer_pretty(writer, value).map_err(|error| {
        AppError::Repository(format!("failed to serialize {}: {error}", path.display()))
    })
}

fn checksum_hex(path: impl AsRef<Path>) -> AppResult<String> {
    let file = Disk::process()
        .open_blocking(path.as_ref(), Open::read())
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to open {} for checksum: {error}",
                path.as_ref().display()
            ))
        })?;
    let mut file = crate::RestoreReader::new(file);
    let mut hasher = blake3::Hasher::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|error| {
            AppError::Repository(format!(
                "failed to read {} for checksum: {error}",
                path.as_ref().display()
            ))
        })?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().to_hex().to_string())
}

#[cfg(feature = "runtime-backups")]
fn write_bundle_payload<W: Write>(stage_dir: &Path, writer: W) -> AppResult<W> {
    let encoder = zstd::Encoder::new(writer, 3)
        .map_err(|error| AppError::Repository(format!("failed to start zstd encoder: {error}")))?;
    let mut tar = tar::Builder::new(encoder);
    tar.append_path_with_name(stage_dir.join(MANIFEST_FILENAME), MANIFEST_FILENAME)
        .map_err(|error| {
            AppError::Repository(format!("failed to append manifest to tar: {error}"))
        })?;
    tar.append_path_with_name(
        stage_dir.join(INSTANCE_SECRETS_FILENAME),
        INSTANCE_SECRETS_FILENAME,
    )
    .map_err(|error| AppError::Repository(format!("failed to append secrets to tar: {error}")))?;
    tar.append_dir_all(TABLES_DIRNAME, stage_dir.join(TABLES_DIRNAME))
        .map_err(|error| {
            AppError::Repository(format!("failed to append tables to tar: {error}"))
        })?;
    let encoder = tar.into_inner().map_err(|error| {
        AppError::Repository(format!("failed to finalize tar payload: {error}"))
    })?;
    encoder
        .finish()
        .map_err(|error| AppError::Repository(format!("failed to finalize zstd payload: {error}")))
}

#[cfg(not(feature = "runtime-backups"))]
fn write_bundle_payload<W: Write>(_stage_dir: &Path, _writer: W) -> AppResult<W> {
    Err(AppError::Repository(
        "backup bundle payload support is not compiled into this target".into(),
    ))
}

#[cfg(feature = "runtime-backups")]
fn extract_bundle_to_tempdir(
    bundle_path: &Path,
    passphrase: Option<&str>,
) -> AppResult<ScratchDir> {
    let tempdir = Disk::process()
        .scratch_dir_blocking("scry-rs-")
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to create restore staging directory: {error}"
            ))
        })?;

    let payload_reader = open_bundle_payload_reader(bundle_path, passphrase)?;
    let decoder = zstd::Decoder::new(crate::RestoreReader::new(payload_reader))
        .map_err(|error| map_streaming_bundle_error(error, "backup payload is not valid zstd"))?;
    let archive = tar::Archive::new(crate::RestoreReader::new(decoder));
    let capacity = crate::disk::capacity::StorageCapacity::process();
    unpack_bundle_entries(archive, tempdir.path(), |path| {
        capacity.refresh_blocking(path)
    })?;

    Ok(tempdir)
}

/// Entries a backup payload may hold. A bundle carries the manifest, the
/// instance secrets, the tables directory and one file per restorable table,
/// a few hundred in all.
#[cfg(feature = "runtime-backups")]
const MAX_BUNDLE_ENTRIES: u64 = 4_000;

/// Payload bytes written between two free-space checks of the scratch volume.
#[cfg(feature = "runtime-backups")]
const SCRATCH_SPACE_CHECK_EVERY_BYTES: u64 = 16 * 1024 * 1024;

/// Free space a restore leaves on the scratch volume: 5% of it, at most 1 GiB.
#[cfg(feature = "runtime-backups")]
fn scratch_reserve_bytes(total_bytes: u64) -> u64 {
    (total_bytes / 20).min(1024 * 1024 * 1024)
}

/// Unpacks a backup payload into `dst` the way `tar::Archive::unpack` does,
/// directories last and every entry through `unpack_in` so nothing lands
/// outside `dst`, while refusing a payload that has more entries than a
/// bundle holds, holds anything but regular files and directories, or would
/// leave the scratch volume short of its reserve. `scratch_space` reads the
/// free space of the volume holding `dst`.
#[cfg(feature = "runtime-backups")]
// disk-guard: the payload is unpacked into the owner's scratch directory; the
// owner has no archive extraction.
#[allow(clippy::disallowed_methods)]
fn unpack_bundle_entries<R: Read>(
    mut archive: tar::Archive<R>,
    dst: &Path,
    mut scratch_space: impl FnMut(&Path) -> io::Result<crate::helpers::FilesystemSpace>,
) -> AppResult<()> {
    use crate::SecurityReason;
    let invalid = |error: io::Error| {
        map_streaming_bundle_error(error, "backup payload is not a valid tar archive")
    };
    // As tar does: a canonical root keeps long Windows paths creatable.
    let dst = dst.canonicalize().unwrap_or_else(|_| dst.to_path_buf());
    let mut entries_seen: u64 = 0;
    let mut written_since_check: Option<u64> = None;
    let mut directories = Vec::new();
    for entry in archive.entries().map_err(invalid)? {
        let mut entry = entry.map_err(invalid)?;
        entries_seen += 1;
        if entries_seen > MAX_BUNDLE_ENTRIES {
            return Err(AppError::validation_refused_with_facts(
                SecurityReason::BackupBundleTooManyEntries,
                format!("backup payload has more than {MAX_BUNDLE_ENTRIES} entries"),
                vec![crate::RefusalFact::new(
                    "maxEntries",
                    MAX_BUNDLE_ENTRIES.to_string(),
                )],
            ));
        }
        match entry.header().entry_type() {
            tar::EntryType::Directory => {
                directories.push(entry);
                continue;
            }
            tar::EntryType::Regular => {}
            _ => {
                return Err(AppError::validation_refused(
                    SecurityReason::BackupBundleEntryTypeUnsupported,
                    "backup payload holds an entry that is not a regular file or directory",
                ));
            }
        }
        let size = entry.size();
        if written_since_check
            .is_none_or(|written| written.saturating_add(size) >= SCRATCH_SPACE_CHECK_EVERY_BYTES)
        {
            ensure_scratch_room(&dst, size, &mut scratch_space)?;
            written_since_check = Some(0);
        }
        entry.unpack_in(&dst).map_err(invalid)?;
        written_since_check = written_since_check.map(|written| written.saturating_add(size));
    }
    directories.sort_by(|a, b| b.path_bytes().cmp(&a.path_bytes()));
    for mut directory in directories {
        directory.unpack_in(&dst).map_err(invalid)?;
    }
    Ok(())
}

/// Refuses when writing `pending` more bytes would leave the scratch volume
/// below its reserve. A free-space call that fails does not stop the restore:
/// it goes ahead as it did before this check existed.
#[cfg(feature = "runtime-backups")]
fn ensure_scratch_room(
    dst: &Path,
    pending: u64,
    scratch_space: &mut impl FnMut(&Path) -> io::Result<crate::helpers::FilesystemSpace>,
) -> AppResult<()> {
    let space = match scratch_space(dst) {
        Ok(space) => space,
        Err(error) => {
            tracing::warn!(
                error = %error,
                "restore scratch free-space check failed; unpacking without it"
            );
            return Ok(());
        }
    };
    let reserve = scratch_reserve_bytes(space.total_bytes);
    if space.available_bytes.saturating_sub(pending) < reserve {
        return Err(AppError::validation_refused_with_facts(
            crate::SecurityReason::BackupBundleScratchSpaceLow,
            format!(
                "unpacking this backup would leave less than {reserve} bytes free for restore scratch space"
            ),
            vec![
                crate::RefusalFact::new("reserveBytes", reserve.to_string()),
                crate::RefusalFact::new("availableBytes", space.available_bytes.to_string()),
            ],
        ));
    }
    Ok(())
}

#[cfg(not(feature = "runtime-backups"))]
fn extract_bundle_to_tempdir(
    _bundle_path: &Path,
    _passphrase: Option<&str>,
) -> AppResult<ScratchDir> {
    Err(AppError::Repository(
        "backup bundle payload support is not compiled into this target".into(),
    ))
}

#[cfg(feature = "runtime-backups")]
fn open_bundle_payload_reader(
    bundle_path: &Path,
    passphrase: Option<&str>,
) -> AppResult<Box<dyn Read>> {
    let input = Disk::process()
        .open_blocking(bundle_path, Open::read())
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to open bundle {}: {error}",
                bundle_path.display()
            ))
        })?;
    let mut reader = BufReader::new(input);
    let mut prefix = [0_u8; ENCRYPTED_BUNDLE_MAGIC.len()];
    let read = reader.read(&mut prefix).map_err(|error| {
        AppError::Repository(format!("failed to read backup bundle header: {error}"))
    })?;
    if read == ENCRYPTED_BUNDLE_MAGIC.len() && prefix == ENCRYPTED_BUNDLE_MAGIC {
        let passphrase = passphrase.ok_or_else(|| {
            AppError::validation_refused(
                crate::SecurityReason::BackupBundleEncryptedRequiresPassword,
                "this backup bundle is encrypted and requires a password",
            )
        })?;
        let header = parse_encrypted_bundle_header_after_magic(&mut reader)?;
        let reader = AeadChunkReader::new(reader, header, passphrase)?;
        Ok(Box::new(reader))
    } else {
        Err(AppError::validation_refused(
            crate::SecurityReason::BackupBundleInvalid,
            "restore requires an encrypted backup bundle",
        ))
    }
}

#[cfg(test)]
fn parse_encrypted_bundle_header_from_reader(
    reader: &mut impl Read,
) -> AppResult<Option<EncryptedBundleHeaderV1>> {
    let mut magic = [0_u8; ENCRYPTED_BUNDLE_MAGIC.len()];
    let read = reader.read(&mut magic).map_err(|error| {
        AppError::Repository(format!("failed to read encrypted backup header: {error}"))
    })?;
    if read != ENCRYPTED_BUNDLE_MAGIC.len() || magic != ENCRYPTED_BUNDLE_MAGIC {
        return Ok(None);
    }

    parse_encrypted_bundle_header_after_magic(reader).map(Some)
}

#[cfg(any(feature = "runtime-backups", test))]
fn parse_encrypted_bundle_header_after_magic(
    reader: &mut impl Read,
) -> AppResult<EncryptedBundleHeaderV1> {
    let mut version = [0_u8; 1];
    reader.read_exact(&mut version).map_err(|error| {
        AppError::validation_refused(
            crate::SecurityReason::EncryptedBackupHeaderTruncated,
            format!("encrypted backup header is truncated: {error}"),
        )
    })?;
    if version[0] != BACKUP_ENCRYPTION_VERSION_1 {
        return Err(AppError::validation_refused(
            crate::SecurityReason::EncryptedBackupVersionUnsupported,
            format!("unsupported encrypted backup version {}", version[0]),
        ));
    }

    let mut metadata_len = [0_u8; 4];
    reader.read_exact(&mut metadata_len).map_err(|error| {
        AppError::validation_refused(
            crate::SecurityReason::EncryptedBackupMetadataHeaderTruncated,
            format!("encrypted backup metadata header is truncated: {error}"),
        )
    })?;
    let metadata_len = u32::from_be_bytes(metadata_len) as usize;
    if metadata_len != BACKUP_ENCRYPTION_METADATA_V1_LEN {
        return Err(AppError::validation_refused(
            crate::SecurityReason::BackupEncryptionMetadataInvalid,
            "backup encryption metadata is invalid",
        ));
    }

    let mut metadata_bytes = [0_u8; BACKUP_ENCRYPTION_METADATA_V1_LEN];
    reader.read_exact(&mut metadata_bytes).map_err(|error| {
        AppError::validation_refused(
            crate::SecurityReason::EncryptedBackupMetadataTruncated,
            format!("encrypted backup metadata is truncated: {error}"),
        )
    })?;

    Ok(EncryptedBundleHeaderV1 {
        metadata: BackupEncryptionMetadataV1::from_bytes(&metadata_bytes)?,
    })
}

fn derive_backup_encryption_key(
    passphrase: &str,
    salt: &[u8; BACKUP_ENCRYPTION_SALT_LEN],
) -> AppResult<[u8; BACKUP_ENCRYPTION_KEY_LEN]> {
    let params = Params::new(
        BACKUP_ENCRYPTION_ARGON2_M_COST_KIB,
        BACKUP_ENCRYPTION_ARGON2_T_COST,
        BACKUP_ENCRYPTION_ARGON2_P_COST,
        Some(BACKUP_ENCRYPTION_KEY_LEN),
    )
    .map_err(|error| {
        AppError::Repository(format!(
            "failed to configure backup encryption KDF parameters: {error}"
        ))
    })?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = [0_u8; BACKUP_ENCRYPTION_KEY_LEN];
    argon2
        .hash_password_into(passphrase.as_bytes(), salt, &mut key)
        .map_err(|error| {
            AppError::validation_refused(
                crate::SecurityReason::FailedDeriveBackupEncryptionKeyPassword,
                format!("failed to derive backup encryption key from password: {error}"),
            )
        })?;
    Ok(key)
}

fn make_backup_aead_key(key_bytes: &[u8; BACKUP_ENCRYPTION_KEY_LEN]) -> AppResult<LessSafeKey> {
    let unbound = UnboundKey::new(&AES_256_GCM, key_bytes).map_err(|error| {
        AppError::Repository(format!(
            "failed to construct backup encryption key: {error}"
        ))
    })?;
    Ok(LessSafeKey::new(unbound))
}

fn chunk_nonce(nonce_prefix: [u8; BACKUP_ENCRYPTION_NONCE_PREFIX_LEN], chunk_index: u64) -> Nonce {
    let mut nonce = [0_u8; 12];
    nonce[..BACKUP_ENCRYPTION_NONCE_PREFIX_LEN].copy_from_slice(&nonce_prefix);
    nonce[BACKUP_ENCRYPTION_NONCE_PREFIX_LEN..].copy_from_slice(&chunk_index.to_be_bytes());
    Nonce::assume_unique_for_key(nonce)
}

fn chunk_aad(version: u8, metadata_bytes: &[u8], chunk_index: u64) -> Vec<u8> {
    let mut aad = Vec::with_capacity(ENCRYPTED_BUNDLE_MAGIC.len() + 1 + metadata_bytes.len() + 8);
    aad.extend_from_slice(&ENCRYPTED_BUNDLE_MAGIC);
    aad.push(version);
    aad.extend_from_slice(metadata_bytes);
    aad.extend_from_slice(&chunk_index.to_be_bytes());
    aad
}

#[cfg(any(feature = "runtime-backups", test))]
fn read_encrypted_chunk_len(reader: &mut impl Read) -> AppResult<Option<usize>> {
    let mut len = [0_u8; 4];
    let read = reader.read(&mut len[..1]).map_err(|error| {
        AppError::validation_refused(
            crate::SecurityReason::EncryptedBackupPayloadLengthInvalid,
            format!("encrypted backup payload length is invalid: {error}"),
        )
    })?;
    if read == 0 {
        return Ok(None);
    }

    reader.read_exact(&mut len[1..]).map_err(|error| {
        AppError::validation_refused(
            crate::SecurityReason::EncryptedBackupPayloadLengthTruncated,
            format!("encrypted backup payload length is truncated: {error}"),
        )
    })?;
    let chunk_len = u32::from_be_bytes(len) as usize;
    if !(BACKUP_ENCRYPTION_TAG_LEN..=BACKUP_ENCRYPTION_MAX_CIPHERTEXT_CHUNK_LEN)
        .contains(&chunk_len)
    {
        return Err(AppError::validation_refused(
            crate::SecurityReason::EncryptedBackupPayloadLengthInvalid,
            "encrypted backup payload length is invalid",
        ));
    }
    Ok(Some(chunk_len))
}

fn app_error_to_io_error(error: AppError) -> io::Error {
    io::Error::other(error)
}

#[cfg(feature = "runtime-backups")]
fn map_streaming_bundle_error<E>(error: E, fallback: &str) -> AppError
where
    E: std::error::Error + 'static,
{
    let mut current: Option<&(dyn std::error::Error + 'static)> = Some(&error);
    while let Some(source) = current {
        if let Some(app_error) = source.downcast_ref::<AppError>() {
            return app_error.clone();
        }
        // io::Error::source skips its immediate custom payload. Walk that
        // payload explicitly so AEAD errors survive nested IO and tar wrappers.
        current = if let Some(io_error) = source.downcast_ref::<io::Error>() {
            io_error
                .get_ref()
                .map(|inner| inner as &(dyn std::error::Error + 'static))
                .or_else(|| source.source())
        } else {
            source.source()
        };
    }
    // Unknown streaming-library diagnostics are relayed without interpreting prose.
    AppError::Validation(format!("{fallback}: {error}"))
}

#[expect(
    clippy::disallowed_methods,
    reason = "streams the manifest from its file; the codec decodes only text held in memory"
)]
fn load_manifest(root: &Path) -> AppResult<BackupBundleManifest> {
    let path = root.join(MANIFEST_FILENAME);
    let file = Disk::process()
        .open_blocking(&path, Open::read())
        .map_err(|error| {
            AppError::validation_refused(
                crate::SecurityReason::BackupManifestMissing,
                format!("backup manifest missing: {error}"),
            )
        })?;
    serde_json::from_reader(BufReader::new(file)).map_err(|error| {
        AppError::validation_refused(
            crate::SecurityReason::BackupManifestInvalid,
            format!("backup manifest is invalid: {error}"),
        )
    })
}

#[expect(
    clippy::disallowed_methods,
    reason = "streams the secrets payload from its file; the codec decodes only text held in memory"
)]
fn load_instance_secrets(root: &Path) -> AppResult<BackupInstanceSecrets> {
    let path = root.join(INSTANCE_SECRETS_FILENAME);
    let file = Disk::process()
        .open_blocking(&path, Open::read())
        .map_err(|error| {
            AppError::validation_refused(
                crate::SecurityReason::BackupSecretsPayloadMissing,
                format!("backup secrets payload missing: {error}"),
            )
        })?;
    serde_json::from_reader(BufReader::new(file)).map_err(|error| {
        AppError::validation_refused(
            crate::SecurityReason::BackupSecretsPayloadInvalid,
            format!("backup secrets payload is invalid: {error}"),
        )
    })
}

fn expected_bundle_parts(manifest: &BackupBundleManifest) -> BTreeSet<String> {
    manifest
        .row_counts
        .keys()
        .map(|table| backup_table_part_relative_path(table))
        .chain(std::iter::once(INSTANCE_SECRETS_FILENAME.to_string()))
        .collect()
}

fn copy_directory_contents(source: &Path, target: &Path) -> AppResult<()> {
    crate::check_restore_deadline()?;
    let disk = Disk::process();
    disk.create_dir_blocking(target, Parents::Create)
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to create prepared backup directory {}: {error}",
                target.display()
            ))
        })?;

    for entry in disk.list_blocking(source).map_err(|error| {
        AppError::Repository(format!(
            "failed to read prepared backup directory {}: {error}",
            source.display()
        ))
    })? {
        let Some(kind) = entry.reading.kind() else {
            return Err(AppError::Repository(format!(
                "failed to inspect prepared backup entry {}",
                entry.path.display()
            )));
        };
        crate::check_restore_deadline()?;
        let Some(name) = entry.path.file_name() else {
            continue;
        };
        let destination = target.join(name);
        if kind == EntryKind::Directory {
            copy_directory_contents(&entry.path, &destination)?;
        } else if kind == EntryKind::File {
            let copy = (|| -> std::io::Result<()> {
                let source = disk.open_blocking(&entry.path, Open::read())?;
                let permissions = source.permissions()?;
                let mut source = crate::RestoreReader::new(source);
                let mut target = disk.open_blocking(&destination, Open::create())?;
                std::io::copy(&mut source, &mut target)?;
                permissions.map_or(Ok(()), |permissions| target.set_permissions(permissions))
            })();
            copy.map_err(|error| {
                AppError::Repository(format!(
                    "failed to stage prepared backup file {}: {error}",
                    destination.display()
                ))
            })?;
        } else {
            return Err(AppError::validation_refused(
                crate::SecurityReason::PreparedBackupDirectoryContainsUnsupportedEntry,
                format!(
                    "prepared backup directory contains unsupported entry {}",
                    entry.path.display()
                ),
            ));
        }
    }

    Ok(())
}

fn validate_extracted_bundle(root: &Path, manifest: &BackupBundleManifest) -> AppResult<()> {
    if manifest.format_version != BACKUP_FORMAT_VERSION {
        return Err(AppError::validation_refused(
            crate::SecurityReason::BackupFormatVersionUnsupported,
            format!(
                "unsupported backup format version {}",
                manifest.format_version
            ),
        ));
    }

    let disk = Disk::process();
    let canonical_root = disk.canonicalize_blocking(root).map_err(|error| {
        AppError::Repository(format!(
            "failed to resolve extracted backup root {}: {error}",
            root.display()
        ))
    })?;

    for (part, expected_checksum) in &manifest.part_checksums {
        let part_path = Path::new(part);
        if part_path.is_absolute() {
            return Err(AppError::validation_refused(
                crate::SecurityReason::BackupPartPathInvalid,
                format!("backup part path must be relative: {part}"),
            ));
        }
        if part_path
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
        {
            return Err(AppError::validation_refused(
                crate::SecurityReason::BackupPartPathEscapesBundleRoot,
                format!("backup part path escapes the bundle root: {part}"),
            ));
        }

        let canonical_part =
            disk.canonicalize_blocking(&root.join(part_path))
                .map_err(|error| {
                    AppError::validation_refused(
                        crate::SecurityReason::BackupPartPathInvalid,
                        format!("backup part path is invalid: {part}: {error}"),
                    )
                })?;
        if !canonical_part.starts_with(&canonical_root) {
            return Err(AppError::validation_refused(
                crate::SecurityReason::BackupPartPathEscapesBundleRoot,
                format!("backup part path escapes the bundle root: {part}"),
            ));
        }
        match disk.follow_blocking(&canonical_part) {
            PathReading::Known {
                kind: EntryKind::File,
                ..
            } => {}
            PathReading::Known { .. } => {
                return Err(AppError::validation_refused(
                    crate::SecurityReason::BackupPartPathInvalid,
                    format!("backup part path must be a regular file: {part}"),
                ));
            }
            _ => {
                return Err(AppError::validation_refused(
                    crate::SecurityReason::BackupPartPathUnreadable,
                    format!("backup part path is unreadable: {part}"),
                ));
            }
        }

        let actual_checksum = checksum_hex(&canonical_part)?;
        if &actual_checksum != expected_checksum {
            return Err(AppError::validation_refused(
                crate::SecurityReason::BackupChecksumMismatch,
                format!("backup checksum mismatch for {part}"),
            ));
        }
    }

    let expected_parts = expected_bundle_parts(manifest);
    let actual_parts = manifest
        .part_checksums
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    if actual_parts != expected_parts {
        let missing = expected_parts
            .difference(&actual_parts)
            .cloned()
            .collect::<Vec<_>>();
        let unexpected = actual_parts
            .difference(&expected_parts)
            .cloned()
            .collect::<Vec<_>>();
        return Err(AppError::validation_refused(
            crate::SecurityReason::BackupChecksumManifestIncomplete,
            format!(
                "backup checksum manifest is incomplete: missing [{}], unexpected [{}]",
                missing.join(", "),
                unexpected.join(", ")
            ),
        ));
    }

    Ok(())
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;
    use std::assert_matches;
    use std::collections::BTreeMap;
    use std::io::{Cursor, Seek, SeekFrom, Write};

    fn manifest_with_part(part: &str, checksum: &str) -> BackupBundleManifest {
        manifest_with_parts(
            BTreeMap::new(),
            BTreeMap::from([(part.to_string(), checksum.to_string())]),
        )
    }

    fn manifest_with_parts(
        row_counts: BTreeMap<String, u64>,
        part_checksums: BTreeMap<String, String>,
    ) -> BackupBundleManifest {
        BackupBundleManifest {
            format_version: BACKUP_FORMAT_VERSION.to_string(),
            created_at: "2026-05-15T00:00:00Z".to_string(),
            source_scryer_version: "0.15.0".to_string(),
            source_engine: "sqlite".to_string(),
            source_migration_key: None,
            encrypted: false,
            row_counts,
            part_checksums,
        }
    }

    #[test]
    fn backup_table_catalog_resets_canonical_vocabulary_without_scheduling_hydration() {
        let classification = BACKUP_TABLE_CATALOG
            .iter()
            .find(|entry| entry.table == "canonical_tag_vocabulary_cache")
            .map(|entry| entry.classification);
        assert_eq!(
            classification,
            Some(BackupTableClassification::ResetOnRestore)
        );
        assert!(
            !BACKUP_RESTORE_HYDRATION_DERIVED_TABLES
                .iter()
                .any(|entry| entry.table == "canonical_tag_vocabulary_cache")
        );
        assert!(
            !backup_export_table_names()
                .iter()
                .any(|table| table == "canonical_tag_vocabulary_cache")
        );
    }

    #[test]
    fn backup_table_catalog_exports_download_identity_states() {
        let classification = BACKUP_TABLE_CATALOG
            .iter()
            .find(|entry| entry.table == "download_identity_states")
            .map(|entry| entry.classification);

        assert_eq!(classification, Some(BackupTableClassification::Export));
    }

    /// A hydration-derived entry that is not actually reset would schedule
    /// needless re-hydration; one missing from the catalog names nothing.
    #[test]
    fn restore_hydration_derived_tables_are_reset_on_restore() {
        for entry in BACKUP_RESTORE_HYDRATION_DERIVED_TABLES {
            let classification = BACKUP_TABLE_CATALOG
                .iter()
                .find(|catalog| catalog.table == entry.table)
                .map(|catalog| catalog.classification);
            assert_eq!(
                classification,
                Some(BackupTableClassification::ResetOnRestore),
                "{}",
                entry.table
            );
            assert!(
                entry.facets.is_none_or(|facets| !facets.is_empty()),
                "{}",
                entry.table
            );
        }
    }

    #[test]
    fn background_restore_classifies_transient_listing_ownership() {
        for table in [
            "indexer_search_listings",
            "indexer_search_listing_runs",
            "indexer_search_listing_readers",
        ] {
            assert_eq!(
                BACKUP_TABLE_CATALOG
                    .iter()
                    .find(|entry| entry.table == table)
                    .map(|entry| entry.classification),
                Some(BackupTableClassification::ResetOnRestore),
                "{table}"
            );
        }
    }

    #[test]
    fn backup_table_catalog_preserves_image_proxy_sources_but_resets_cached_bytes() {
        for (table, expected) in [
            ("image_proxy_sources", BackupTableClassification::Export),
            (
                "image_proxy_cache_entries",
                BackupTableClassification::ResetOnRestore,
            ),
        ] {
            let classification = BACKUP_TABLE_CATALOG
                .iter()
                .find(|entry| entry.table == table)
                .map(|entry| entry.classification);

            assert_eq!(classification, Some(expected), "{table}");
        }
    }

    #[test]
    fn backup_table_catalog_never_exports_source_import_credentials() {
        let classification = BACKUP_TABLE_CATALOG
            .iter()
            .find(|entry| entry.table == "workflow_private_inputs")
            .map(|entry| entry.classification);
        assert_eq!(classification, Some(BackupTableClassification::Ignore));
    }

    #[test]
    fn backup_table_catalog_preserves_oauth_grants_but_not_codes() {
        for (table, expected) in [
            ("api_keys", BackupTableClassification::Export),
            (
                "oauth_authorization_codes",
                BackupTableClassification::Ignore,
            ),
            ("oauth_refresh_grants", BackupTableClassification::Export),
            ("oauth_refresh_tokens", BackupTableClassification::Export),
            // A refresh token is spent on use, so a restored one would end
            // the link at Weaver.
            ("weaver_links", BackupTableClassification::ResetOnRestore),
        ] {
            let classification = BACKUP_TABLE_CATALOG
                .iter()
                .find(|entry| entry.table == table)
                .map(|entry| entry.classification);

            assert_eq!(
                classification,
                Some(expected),
                "{table} should have the intended backup classification"
            );
        }
    }

    #[test]
    fn backup_table_catalog_exports_manual_import_selection_tables() {
        // Migration 0151 shipped these tables without catalog entries, which
        // failed EVERY backup at the catalog-completeness check — the feature
        // was entirely broken, not merely missing this data.
        for table in [
            "manual_import_selections",
            "manual_import_selection_candidates",
        ] {
            let classification = BACKUP_TABLE_CATALOG
                .iter()
                .find(|entry| entry.table == table)
                .map(|entry| entry.classification);

            assert_eq!(
                classification,
                Some(BackupTableClassification::Export),
                "{table} should be exported in logical backups"
            );
        }
    }

    #[test]
    fn backup_preserves_recovery_staging_ownership() {
        assert!(
            backup_export_table_names()
                .iter()
                .any(|table| table == "location_recovery_staging"),
            "restored recovery operations must retain their staging ownership records"
        );
    }

    #[test]
    fn backup_table_catalog_has_no_duplicate_entries() {
        // A duplicate would let two classifications disagree for one table,
        // with the winner decided by iteration order.
        let mut seen = std::collections::BTreeSet::new();
        for entry in BACKUP_TABLE_CATALOG {
            assert!(
                seen.insert(entry.table),
                "{} appears twice in BACKUP_TABLE_CATALOG",
                entry.table
            );
        }
    }

    #[test]
    fn backup_table_catalog_preserves_application_migration_successes() {
        let entry = BACKUP_TABLE_CATALOG
            .iter()
            .find(|entry| entry.table == "application_migrations")
            .expect("application migration ledger should be classified");
        assert_eq!(entry.classification, BackupTableClassification::Export);
    }

    #[test]
    fn backup_table_catalog_exports_series_movie_tables() {
        for table in [
            "movie_entities",
            "series_movie_links",
            "file_series_movie_link_map",
        ] {
            let classification = BACKUP_TABLE_CATALOG
                .iter()
                .find(|entry| entry.table == table)
                .map(|entry| entry.classification);

            assert_eq!(
                classification,
                Some(BackupTableClassification::Export),
                "{table} should be exported in logical backups"
            );
        }
    }

    #[test]
    fn backup_table_catalog_exports_owner_scoped_metadata_tables() {
        for table in [
            "title_metadata_tags",
            "title_metadata_tag_sources",
            "title_metadata_tag_source_keys",
            "title_metadata_rating_summaries",
            "title_metadata_rating_sources",
            "title_metadata_external_ratings",
            "title_credits",
            "title_production_companies",
            "title_content_ratings",
            "title_content_certifications",
            "title_awards",
        ] {
            let classification = BACKUP_TABLE_CATALOG
                .iter()
                .find(|entry| entry.table == table)
                .map(|entry| entry.classification);

            assert_eq!(
                classification,
                Some(BackupTableClassification::Export),
                "{table} should be exported in logical backups"
            );
        }

        assert!(
            BACKUP_TABLE_CATALOG
                .iter()
                .all(|entry| !entry.table.starts_with("canonical_media_"))
        );
    }

    #[test]
    fn env_file_writer_escapes_multiline_values() {
        let secrets = BackupInstanceSecrets {
            encryption_master_key: "enc".into(),
            jwt_signing_secret: Some("jwt".into()),
            smg_registration_secret: Some("reg".into()),
            smg_gateway_url: Some("https://smg.example/graphql".into()),
        };

        let env_file = secrets.to_env_file();
        assert!(env_file.contains("SCRYER_ENCRYPTION_KEY=\"enc\""));
        assert!(env_file.contains("SCRYER_JWT_SIGNING_SECRET=\"jwt\""));
    }

    #[test]
    fn env_file_leaves_out_an_absent_signing_secret() {
        let secrets = BackupInstanceSecrets {
            encryption_master_key: "enc".into(),
            jwt_signing_secret: None,
            smg_registration_secret: Some("reg".into()),
            smg_gateway_url: None,
        };

        let env_file = secrets.to_env_file();
        assert!(!env_file.contains("SCRYER_JWT_SIGNING_SECRET"));
        assert!(env_file.contains("SCRYER_SMG_REGISTRATION_SECRET=\"reg\""));

        let encoded = serde_json::to_string(&secrets).expect("encode secrets");
        assert!(!encoded.contains("jwt_signing_secret"));
        let older: BackupInstanceSecrets = scryer_codec::json::from_str(
            r#"{"encryption_master_key":"enc","jwt_signing_secret":"jwt","smg_registration_secret":null,"smg_gateway_url":null}"#,
        )
        .expect("decode older secrets");
        assert_eq!(older.jwt_signing_secret.as_deref(), Some("jwt"));
    }

    #[test]
    fn validate_extracted_bundle_accepts_relative_regular_files() {
        let temp = tempfile::tempdir().expect("tempdir");
        let tables_dir = temp.path().join(TABLES_DIRNAME);
        std::fs::create_dir_all(&tables_dir).expect("tables dir");
        let table_path = tables_dir.join("titles.ndjson");
        let secrets_path = temp.path().join(INSTANCE_SECRETS_FILENAME);
        std::fs::write(&table_path, b"[]").expect("table payload");
        std::fs::write(&secrets_path, b"{}").expect("secrets");
        let table_checksum = checksum_hex(&table_path).expect("checksum");
        let secrets_checksum = checksum_hex(&secrets_path).expect("checksum");

        validate_extracted_bundle(
            temp.path(),
            &manifest_with_parts(
                BTreeMap::from([("titles".to_string(), 0)]),
                BTreeMap::from([
                    (backup_table_part_relative_path("titles"), table_checksum),
                    (INSTANCE_SECRETS_FILENAME.to_string(), secrets_checksum),
                ]),
            ),
        )
        .expect("bundle should validate");
    }

    #[test]
    fn validate_extracted_bundle_rejects_absolute_paths() {
        let temp = tempfile::tempdir().expect("tempdir");
        let payload = temp.path().join("payload.txt");
        std::fs::write(&payload, b"ok").expect("payload");
        let checksum = checksum_hex(&payload).expect("checksum");

        let error = validate_extracted_bundle(
            temp.path(),
            &manifest_with_part(payload.to_string_lossy().as_ref(), &checksum),
        )
        .expect_err("absolute path should fail");

        assert_matches!(
            error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("must be relative")
        );
    }

    #[test]
    fn validate_extracted_bundle_rejects_traversal_paths() {
        let temp = tempfile::tempdir().expect("tempdir");
        let payload = temp.path().join("payload.txt");
        std::fs::write(&payload, b"ok").expect("payload");
        let checksum = checksum_hex(&payload).expect("checksum");

        let error = validate_extracted_bundle(
            temp.path(),
            &manifest_with_part("../payload.txt", &checksum),
        )
        .expect_err("traversal path should fail");

        assert_matches!(
            error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("escapes the bundle root")
        );
    }

    #[test]
    fn validate_extracted_bundle_rejects_non_regular_files() {
        let temp = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir(temp.path().join("nested")).expect("nested dir");

        let error =
            validate_extracted_bundle(temp.path(), &manifest_with_part("nested", "ignored"))
                .expect_err("directories should fail");

        assert_matches!(
            error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("regular file")
        );
    }

    #[test]
    fn validate_extracted_bundle_requires_secrets_checksum() {
        let temp = tempfile::tempdir().expect("tempdir");
        let table_path = temp.path().join(TABLES_DIRNAME).join("titles.ndjson");
        std::fs::create_dir_all(table_path.parent().expect("tables dir")).expect("tables dir");
        std::fs::write(&table_path, b"[]").expect("table payload");
        std::fs::write(temp.path().join(INSTANCE_SECRETS_FILENAME), b"{}").expect("secrets");

        let checksum = checksum_hex(&table_path).expect("checksum");
        let manifest = manifest_with_parts(
            BTreeMap::from([("titles".to_string(), 0)]),
            BTreeMap::from([(backup_table_part_relative_path("titles"), checksum)]),
        );

        let error = validate_extracted_bundle(temp.path(), &manifest)
            .expect_err("missing secrets checksum should fail");

        assert_matches!(
            error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains(INSTANCE_SECRETS_FILENAME)
        );
    }

    #[test]
    fn validate_extracted_bundle_requires_table_checksums_for_all_manifest_tables() {
        let temp = tempfile::tempdir().expect("tempdir");
        std::fs::write(temp.path().join(INSTANCE_SECRETS_FILENAME), b"{}").expect("secrets");
        let secrets_checksum =
            checksum_hex(temp.path().join(INSTANCE_SECRETS_FILENAME)).expect("checksum");

        let manifest = manifest_with_parts(
            BTreeMap::from([("titles".to_string(), 0)]),
            BTreeMap::from([(INSTANCE_SECRETS_FILENAME.to_string(), secrets_checksum)]),
        );

        let error = validate_extracted_bundle(temp.path(), &manifest)
            .expect_err("missing table checksum should fail");

        assert_matches!(
            error, AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. } if message.contains("tables/titles.ndjson")
        );
    }

    /// Finishing on the blocking pool writes a bundle that restores exactly as
    /// the inline finish does.
    #[cfg(feature = "runtime-backups")]
    #[tokio::test]
    async fn finishing_off_the_runtime_writes_the_same_restorable_bundle() {
        let temp = tempfile::tempdir().expect("tempdir");
        let inline_path = temp.path().join("inline.scryer-backup.enc");
        let blocking_path = temp.path().join("blocking.scryer-backup.enc");
        test_bundle_staging(4096)
            .expect("staging")
            .finish(test_export_request(&inline_path, "backup-passphrase"))
            .expect("inline finish");
        test_bundle_staging(4096)
            .expect("staging")
            .finish_off_runtime(test_export_request(&blocking_path, "backup-passphrase"))
            .await
            .expect("blocking finish");

        let inline = prepare_backup_restore_payload(&inline_path, Some("backup-passphrase"))
            .expect("inline bundle restores");
        let blocking = prepare_backup_restore_payload(&blocking_path, Some("backup-passphrase"))
            .expect("blocking bundle restores");
        assert_eq!(blocking.manifest().row_counts, inline.manifest().row_counts);
        assert_eq!(
            blocking.manifest().part_checksums,
            inline.manifest().part_checksums
        );
    }

    /// A finish whose caller has stopped waiting never commits the bundle.
    #[cfg(feature = "runtime-backups")]
    #[test]
    fn an_abandoned_finish_does_not_commit_the_bundle() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bundle_path = temp.path().join("abandoned.scryer-backup.enc");
        let gate = FinishGate::default();
        *gate.abandoned.lock().unwrap() = true;

        test_bundle_staging(64)
            .expect("staging")
            .finish_unless_abandoned(
                test_export_request(&bundle_path, "backup-passphrase"),
                &gate,
            )
            .expect_err("an abandoned finish must fail");

        assert!(!bundle_path.exists());
        assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
    }

    #[cfg(feature = "runtime-backups")]
    fn payload_tar(
        build: impl FnOnce(&mut tar::Builder<Vec<u8>>),
    ) -> tar::Archive<Cursor<Vec<u8>>> {
        let mut builder = tar::Builder::new(Vec::new());
        build(&mut builder);
        tar::Archive::new(Cursor::new(builder.into_inner().expect("finish tar")))
    }

    #[cfg(feature = "runtime-backups")]
    fn append_entry(
        builder: &mut tar::Builder<Vec<u8>>,
        kind: tar::EntryType,
        path: &str,
        len: u64,
    ) {
        let mut header = tar::Header::new_gnu();
        header.set_entry_type(kind);
        header.set_size(len);
        header.set_mode(if kind == tar::EntryType::Directory {
            0o755
        } else {
            0o644
        });
        if matches!(kind, tar::EntryType::Symlink | tar::EntryType::Link) {
            header.set_link_name("manifest.json").expect("link name");
        }
        header.set_cksum();
        builder
            .append_data(&mut header, path, io::repeat(b'x').take(len))
            .expect("append entry");
    }

    #[cfg(feature = "runtime-backups")]
    fn fresh_dir(temp: &tempfile::TempDir, name: &str) -> PathBuf {
        let dir = temp.path().join(name);
        std::fs::create_dir(&dir).expect("create scratch dir");
        dir
    }

    #[cfg(feature = "runtime-backups")]
    fn roomy_scratch(_: &Path) -> io::Result<crate::helpers::FilesystemSpace> {
        Ok(crate::helpers::FilesystemSpace {
            total_bytes: 1 << 40,
            available_bytes: 1 << 39,
        })
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn a_backup_payload_unpacks_its_files_and_directories() {
        let temp = tempfile::tempdir().expect("tempdir");
        let archive = payload_tar(|builder| {
            append_entry(builder, tar::EntryType::Regular, MANIFEST_FILENAME, 12);
            append_entry(builder, tar::EntryType::Directory, TABLES_DIRNAME, 0);
            append_entry(builder, tar::EntryType::Regular, "tables/titles.ndjson", 7);
        });

        unpack_bundle_entries(archive, temp.path(), roomy_scratch).expect("unpack payload");

        assert_eq!(
            std::fs::read(temp.path().join(MANIFEST_FILENAME)).expect("manifest"),
            vec![b'x'; 12]
        );
        assert_eq!(
            std::fs::read(temp.path().join("tables/titles.ndjson")).expect("table"),
            vec![b'x'; 7]
        );
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn a_backup_payload_past_the_entry_limit_is_refused() {
        let temp = tempfile::tempdir().expect("tempdir");
        let at_limit = payload_tar(|builder| {
            for index in 0..MAX_BUNDLE_ENTRIES {
                append_entry(builder, tar::EntryType::Directory, &format!("d{index}"), 0);
            }
        });
        unpack_bundle_entries(at_limit, &fresh_dir(&temp, "at-limit"), roomy_scratch)
            .expect("a payload at the limit unpacks");

        let past_limit = payload_tar(|builder| {
            for index in 0..=MAX_BUNDLE_ENTRIES {
                append_entry(builder, tar::EntryType::Directory, &format!("d{index}"), 0);
            }
        });
        let error = unpack_bundle_entries(past_limit, &fresh_dir(&temp, "past"), roomy_scratch)
            .expect_err("a payload past the limit is refused");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SecurityReason::parse),
            Some(crate::SecurityReason::BackupBundleTooManyEntries)
        );
        assert_eq!(
            error.refusal_facts(),
            &[crate::RefusalFact::new("maxEntries", "4000")]
        );
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn a_backup_payload_with_links_is_refused() {
        for kind in [tar::EntryType::Symlink, tar::EntryType::Link] {
            let temp = tempfile::tempdir().expect("tempdir");
            let archive = payload_tar(|builder| {
                append_entry(builder, tar::EntryType::Regular, MANIFEST_FILENAME, 4);
                append_entry(builder, kind, "linked.json", 0);
            });
            let error = unpack_bundle_entries(archive, temp.path(), roomy_scratch)
                .expect_err("a link entry is refused");
            assert_eq!(
                error
                    .validation_reason()
                    .and_then(crate::SecurityReason::parse),
                Some(crate::SecurityReason::BackupBundleEntryTypeUnsupported),
                "{kind:?}"
            );
            assert!(temp.path().join("linked.json").symlink_metadata().is_err());
        }
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn a_backup_payload_entry_outside_the_scratch_directory_is_not_written() {
        let temp = tempfile::tempdir().expect("tempdir");
        let dst = temp.path().join("scratch");
        std::fs::create_dir(&dst).expect("scratch dir");
        let mut builder = tar::Builder::new(Vec::new());
        let mut header = tar::Header::new_old();
        let name = b"../escaped.json";
        header.as_old_mut().name[..name.len()].copy_from_slice(name);
        header.set_entry_type(tar::EntryType::Regular);
        header.set_size(3);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append(&header, &b"abc"[..])
            .expect("append raw entry");
        let archive = tar::Archive::new(Cursor::new(builder.into_inner().expect("finish tar")));

        unpack_bundle_entries(archive, &dst, roomy_scratch).expect("unpack skips the entry");

        assert!(temp.path().join("escaped.json").symlink_metadata().is_err());
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn a_backup_payload_stops_before_the_scratch_reserve_and_checks_every_16_mib() {
        let gib = 1024 * 1024 * 1024_u64;
        let tight = |_: &Path| {
            Ok(crate::helpers::FilesystemSpace {
                total_bytes: 100 * gib,
                available_bytes: gib + 100,
            })
        };
        let temp = tempfile::tempdir().expect("tempdir");
        let fits = payload_tar(|builder| {
            append_entry(builder, tar::EntryType::Regular, MANIFEST_FILENAME, 50);
        });
        unpack_bundle_entries(fits, &fresh_dir(&temp, "fits"), tight)
            .expect("an entry that keeps the reserve unpacks");

        let too_big = payload_tar(|builder| {
            append_entry(builder, tar::EntryType::Regular, MANIFEST_FILENAME, 200);
        });
        let error = unpack_bundle_entries(too_big, &fresh_dir(&temp, "too-big"), tight)
            .expect_err("an entry that eats into the reserve is refused");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SecurityReason::parse),
            Some(crate::SecurityReason::BackupBundleScratchSpaceLow)
        );
        assert!(
            error
                .refusal_facts()
                .contains(&crate::RefusalFact::new("reserveBytes", gib.to_string()))
        );
        assert!(
            temp.path()
                .join("too-big")
                .join(MANIFEST_FILENAME)
                .symlink_metadata()
                .is_err()
        );

        let mut checks = 0;
        let twenty_mib = payload_tar(|builder| {
            for index in 0..20 {
                append_entry(
                    builder,
                    tar::EntryType::Regular,
                    &format!("part{index}"),
                    1 << 20,
                );
            }
        });
        unpack_bundle_entries(twenty_mib, &fresh_dir(&temp, "cadence"), |path| {
            checks += 1;
            roomy_scratch(path)
        })
        .expect("unpack twenty mebibytes");
        assert_eq!(checks, 2);

        let failing = payload_tar(|builder| {
            append_entry(builder, tar::EntryType::Regular, MANIFEST_FILENAME, 5);
        });
        unpack_bundle_entries(failing, &fresh_dir(&temp, "unprobed"), |_| {
            Err(io::Error::other("synthetic capacity failure"))
        })
        .expect("a failed free-space call does not stop the restore");
        assert!(
            temp.path()
                .join("unprobed")
                .join(MANIFEST_FILENAME)
                .is_file()
        );
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn prepared_backup_directory_round_trip_preserves_restore_inputs() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bundle_path = temp.path().join("roundtrip.scryer-backup.enc");
        write_test_bundle(&bundle_path, "backup-passphrase").expect("write bundle");

        let prepared = prepare_backup_restore_payload(&bundle_path, Some("backup-passphrase"))
            .expect("prepare restore payload");
        let prepared_dir = temp.path().join("prepared");
        prepared
            .persist_extracted_dir(&prepared_dir)
            .expect("persist extracted dir");

        let staged =
            PreparedBackupBundleDirectory::load(&prepared_dir).expect("load prepared backup dir");
        assert_eq!(staged.manifest().row_counts.get("titles"), Some(&1));
        assert_eq!(staged.summary().source_scryer_version, "test");
        assert!(
            staged
                .instance_secrets_env()
                .expect("instance secrets env")
                .contains("SCRYER_ENCRYPTION_KEY=\"master-key\"")
        );
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn encrypted_backup_round_trip_uses_versioned_header() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bundle_path = temp.path().join("roundtrip.scryer-backup.enc");
        let passphrase = "backup-passphrase";
        write_test_bundle(&bundle_path, passphrase).expect("write bundle");

        let summary = inspect_backup_bundle(&bundle_path, Some(passphrase)).expect("inspect");
        assert!(summary.encrypted);

        let bytes = std::fs::read(&bundle_path).expect("read bundle");
        assert_eq!(
            &bytes[..ENCRYPTED_BUNDLE_MAGIC.len()],
            &ENCRYPTED_BUNDLE_MAGIC
        );
        assert_eq!(
            bytes[ENCRYPTED_BUNDLE_MAGIC.len()],
            BACKUP_ENCRYPTION_VERSION_1
        );
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn streaming_backup_errors_preserve_typed_reasons_through_nested_io() {
        for reason in [
            crate::SecurityReason::FailedDecryptBackupBundle,
            crate::SecurityReason::EncryptedBackupPayloadTruncatedInvalid,
            crate::SecurityReason::EncryptedBackupPayloadLengthInvalid,
        ] {
            let original = AppError::validation_refused(reason, "rewritten diagnostic");
            let wrapped = io::Error::other(app_error_to_io_error(original.clone()));
            let recovered = map_streaming_bundle_error(wrapped, "outer diagnostic");
            assert_eq!(
                recovered
                    .validation_reason()
                    .and_then(crate::SecurityReason::parse),
                Some(reason)
            );
            assert_eq!(recovered.to_string(), original.to_string());
        }
        let repository = AppError::repository_failure(
            crate::RepositoryErrorKind::StartupWindowExhausted,
            "rewritten repository diagnostic",
        );
        let recovered =
            map_streaming_bundle_error(app_error_to_io_error(repository), "outer diagnostic");
        assert_eq!(
            recovered.repository_kind(),
            Some(crate::RepositoryErrorKind::StartupWindowExhausted)
        );

        let untyped = io::Error::other("validation: untyped provider diagnostic");
        let recovered = map_streaming_bundle_error(untyped, "outer diagnostic");
        assert_matches!(recovered, AppError::Validation(_));
        assert_eq!(recovered.reason(), None);
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn encrypted_backup_rejects_wrong_passphrase() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bundle_path = temp.path().join("wrong-pass.scryer-backup.enc");
        write_test_bundle(&bundle_path, "correct").expect("write bundle");

        let error = inspect_backup_bundle(&bundle_path, Some("wrong"))
            .expect_err("wrong password should fail");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SecurityReason::parse),
            Some(crate::SecurityReason::FailedDecryptBackupBundle)
        );
        assert!(
            error
                .to_string()
                .contains("failed to decrypt backup bundle")
        );
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn encrypted_backup_rejects_unknown_version() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bundle_path = temp.path().join("unknown-version.scryer-backup.enc");
        write_test_bundle(&bundle_path, "correct").expect("write bundle");

        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&bundle_path)
            .expect("open bundle");
        file.seek(SeekFrom::Start(ENCRYPTED_BUNDLE_MAGIC.len() as u64))
            .expect("seek");
        file.write_all(&[BACKUP_ENCRYPTION_VERSION_1 + 1])
            .expect("write version");

        let error = inspect_backup_bundle(&bundle_path, Some("correct"))
            .expect_err("unknown version should fail");
        assert!(
            error
                .to_string()
                .contains("unsupported encrypted backup version")
        );
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn encrypted_backup_rejects_truncated_metadata() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bundle_path = temp.path().join("truncated-metadata.scryer-backup.enc");
        write_test_bundle(&bundle_path, "correct").expect("write bundle");

        let mut bytes = std::fs::read(&bundle_path).expect("read bundle");
        bytes.truncate(ENCRYPTED_BUNDLE_MAGIC.len() + 1 + 4 + 3);
        std::fs::write(&bundle_path, bytes).expect("rewrite bundle");

        let error = inspect_backup_bundle(&bundle_path, Some("correct"))
            .expect_err("truncated metadata should fail");
        assert!(error.to_string().contains("metadata is truncated"));
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn encrypted_backup_rejects_invalid_metadata_length() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bundle_path = temp
            .path()
            .join("invalid-metadata-length.scryer-backup.enc");
        write_test_bundle(&bundle_path, "correct").expect("write bundle");

        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&bundle_path)
            .expect("open bundle");
        file.seek(SeekFrom::Start((ENCRYPTED_BUNDLE_MAGIC.len() + 1) as u64))
            .expect("seek");
        file.write_all(&(0_u32).to_be_bytes())
            .expect("write metadata length");

        let error = inspect_backup_bundle(&bundle_path, Some("correct"))
            .expect_err("invalid metadata length should fail");
        assert!(error.to_string().contains("metadata is invalid"));
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn encrypted_backup_rejects_truncated_chunk() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bundle_path = temp.path().join("truncated-chunk.scryer-backup.enc");
        write_test_bundle(&bundle_path, "correct").expect("write bundle");

        let mut bytes = std::fs::read(&bundle_path).expect("read bundle");
        bytes.pop();
        std::fs::write(&bundle_path, bytes).expect("rewrite bundle");

        let error = inspect_backup_bundle(&bundle_path, Some("correct"))
            .expect_err("truncated chunk should fail");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SecurityReason::parse),
            Some(crate::SecurityReason::EncryptedBackupPayloadTruncatedInvalid)
        );
        assert!(
            error
                .to_string()
                .contains("payload is truncated or invalid")
        );
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn plaintext_backup_is_rejected_even_with_encrypted_extension() {
        let temp = tempfile::tempdir().expect("tempdir");
        for name in ["plain.tar.zst", "renamed.enc"] {
            let bundle_path = temp.path().join(name);
            write_legacy_plaintext_test_bundle(&bundle_path).expect("write bundle");
            for password in [None, Some("password")] {
                let error =
                    inspect_backup_bundle(&bundle_path, password).expect_err("plaintext refused");
                assert_eq!(
                    error
                        .validation_reason()
                        .and_then(crate::SecurityReason::parse),
                    Some(crate::SecurityReason::BackupBundleInvalid)
                );
                assert!(extract_bundle_to_tempdir(&bundle_path, password).is_err());
            }
            assert!(bundle_path.is_file(), "rejection must preserve the input");
        }
    }

    #[test]
    fn atomic_output_writer_preserves_existing_file_until_finish() {
        let temp = tempfile::tempdir().expect("tempdir");
        let output_path = temp.path().join("existing.scryer-backup.tar.zst");
        std::fs::write(&output_path, b"known-good").expect("seed output");

        let mut writer = AtomicOutputWriter::new(&output_path).expect("create atomic writer");
        let staged_path = writer.writer.get_ref().path().to_path_buf();
        let staged = staged_path.file_name().unwrap().to_string_lossy();
        assert!(staged.starts_with('.'), "{staged}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            let mode = std::fs::metadata(&staged_path)
                .expect("temp metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
        writer.write_all(b"partial").expect("write partial");
        assert_eq!(
            std::fs::read(&output_path).expect("read existing output"),
            b"known-good"
        );
        drop(writer);

        assert_eq!(
            std::fs::read(&output_path).expect("read preserved output"),
            b"known-good"
        );
        assert!(!staged_path.exists(), "unfinished output is removed");
    }

    #[test]
    fn atomic_output_writer_replaces_existing_file_on_finish() {
        let temp = tempfile::tempdir().expect("tempdir");
        let output_path = temp.path().join("replace.scryer-backup.tar.zst");
        std::fs::write(&output_path, b"old-backup").expect("seed output");

        let mut writer = AtomicOutputWriter::new(&output_path).expect("create atomic writer");
        writer
            .write_all(b"new-backup")
            .expect("write staged output");
        writer.finish().expect("finish output");

        assert_eq!(
            std::fs::read(&output_path).expect("read replaced output"),
            b"new-backup"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            let mode = std::fs::metadata(&output_path)
                .expect("output metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
    }

    #[test]
    fn backup_table_catalog_resets_ephemeral_table_families() {
        for entry in BACKUP_TABLE_CATALOG.iter().filter(|entry| {
            entry.table.starts_with("discovery_")
                || matches!(
                    entry.table,
                    "title_more_like_this_items"
                        | "title_images"
                        | "title_artworks"
                        | "title_image_variants"
                        | "title_image_blobs"
                        | "indexer_search_candidates"
                        | "indexer_search_runs"
                )
        }) {
            assert_eq!(
                entry.classification,
                BackupTableClassification::ResetOnRestore,
                "{} should be reset instead of exported",
                entry.table
            );
        }
    }

    #[test]
    fn backup_table_catalog_exports_convergence_coverage() {
        let classification = BACKUP_TABLE_CATALOG
            .iter()
            .find(|entry| entry.table == "scope_indexer_coverage")
            .map(|entry| entry.classification);

        assert_eq!(classification, Some(BackupTableClassification::Export));
    }

    #[test]
    fn encrypted_chunk_writer_round_trip_handles_exact_chunk_boundary() {
        let passphrase = "exact-boundary-pass";
        let payload = deterministic_payload_bytes(BACKUP_ENCRYPTION_CHUNK_SIZE);
        let round_trip = round_trip_aead_payload(&payload, passphrase).expect("round trip");
        assert_eq!(round_trip, payload);
    }

    #[test]
    fn encrypted_chunk_writer_round_trip_spans_multiple_chunks() {
        let passphrase = "multi-chunk-pass";
        let payload = deterministic_payload_bytes(BACKUP_ENCRYPTION_CHUNK_SIZE + 1);
        let round_trip = round_trip_aead_payload(&payload, passphrase).expect("round trip");
        assert_eq!(round_trip, payload);
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn inspect_rejects_legacy_bundle_format_version() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bundle_path = temp.path().join("legacy-format.scryer-backup.enc");
        write_test_bundle(&bundle_path, "password").expect("write bundle");

        let extracted = extract_bundle_to_tempdir(&bundle_path, Some("password")).expect("extract");
        let mut manifest = load_manifest(extracted.path()).expect("manifest");
        manifest.format_version = "scryer-backup-bundle-v1".to_string();
        write_json_file(&extracted.path().join(MANIFEST_FILENAME), &manifest).expect("rewrite");

        let rebuilt_path = temp.path().join("legacy-rebuilt.scryer-backup.enc");
        let writer = write_bundle_payload(
            extracted.path(),
            AeadChunkWriter::new(
                AtomicOutputWriter::new(&rebuilt_path).expect("create output"),
                "password",
            )
            .expect("encrypt output"),
        )
        .expect("rebuild bundle");
        writer
            .finish()
            .expect("finish encryption")
            .finish()
            .expect("persist rebuilt bundle");

        let error =
            inspect_backup_bundle(&rebuilt_path, Some("password")).expect_err("legacy format");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SecurityReason::parse),
            Some(crate::SecurityReason::BackupFormatVersionUnsupported)
        );
    }

    #[cfg(feature = "runtime-backups")]
    #[test]
    fn encrypted_backup_rejects_oversized_chunk_length() {
        let temp = tempfile::tempdir().expect("tempdir");
        let bundle_path = temp.path().join("oversized-chunk.scryer-backup.enc");
        write_test_bundle(&bundle_path, "correct").expect("write bundle");

        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&bundle_path)
            .expect("open bundle");
        let chunk_len_offset =
            (ENCRYPTED_BUNDLE_MAGIC.len() + 1 + 4 + BACKUP_ENCRYPTION_METADATA_V1_LEN) as u64;
        file.seek(SeekFrom::Start(chunk_len_offset)).expect("seek");
        file.write_all(
            &(u32::try_from(BACKUP_ENCRYPTION_MAX_CIPHERTEXT_CHUNK_LEN).unwrap() + 1).to_be_bytes(),
        )
        .expect("write chunk length");

        let error = inspect_backup_bundle(&bundle_path, Some("correct"))
            .expect_err("oversized chunk should fail");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SecurityReason::parse),
            Some(crate::SecurityReason::EncryptedBackupPayloadLengthInvalid)
        );
        assert!(error.to_string().contains("payload length is invalid"));
    }

    #[cfg(feature = "runtime-backups")]
    fn write_test_bundle(output_path: &Path, passphrase: &str) -> AppResult<()> {
        write_test_bundle_with_payload_size(output_path, passphrase, 64)
    }

    #[cfg(feature = "runtime-backups")]
    fn write_test_bundle_with_payload_size(
        output_path: &Path,
        passphrase: &str,
        payload_size: usize,
    ) -> AppResult<()> {
        let staging = test_bundle_staging(payload_size)?;
        staging.finish(test_export_request(output_path, passphrase))?;
        Ok(())
    }

    #[cfg(feature = "runtime-backups")]
    fn write_legacy_plaintext_test_bundle(output_path: &Path) -> AppResult<()> {
        let mut staging = test_bundle_staging(64)?;
        let instance_secrets = BackupInstanceSecrets::from_export_secrets(test_export_secrets());
        let instance_secrets_path = staging.staging.path().join(INSTANCE_SECRETS_FILENAME);
        write_json_file(&instance_secrets_path, &instance_secrets)?;
        staging.part_checksums.insert(
            INSTANCE_SECRETS_FILENAME.to_string(),
            checksum_hex(&instance_secrets_path)?,
        );

        let manifest = BackupBundleManifest {
            format_version: BACKUP_FORMAT_VERSION.to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            source_migration_key: Some("0112".to_string()),
            source_scryer_version: "test".to_string(),
            source_engine: "sqlite".to_string(),
            encrypted: false,
            row_counts: staging.row_counts,
            part_checksums: staging.part_checksums,
        };
        write_json_file(&staging.staging.path().join(MANIFEST_FILENAME), &manifest)?;

        let writer = write_bundle_payload(
            staging.staging.path(),
            AtomicOutputWriter::new(output_path)?,
        )?;
        writer.finish()?;
        Ok(())
    }

    #[cfg(feature = "runtime-backups")]
    fn test_bundle_staging(payload_size: usize) -> AppResult<BackupBundleStaging> {
        let mut staging = BackupBundleStaging::new()?;
        let table_path = staging
            .tables_dir()
            .join(backup_table_part_filename("titles"));
        write_test_payload(&table_path, payload_size)?;
        let checksum = checksum_hex(&table_path)?;
        staging.record_table_part("titles", 1, checksum)?;

        Ok(staging)
    }

    #[cfg(feature = "runtime-backups")]
    fn test_export_request(output_path: &Path, passphrase: &str) -> BackupBundleExportRequest {
        BackupBundleExportRequest {
            output_path: output_path.to_path_buf(),
            passphrase: passphrase.to_string(),
            source_migration_key: Some("0112".to_string()),
            source_scryer_version: "test".to_string(),
            source_engine: "sqlite".to_string(),
            secrets: test_export_secrets(),
        }
    }

    #[cfg(feature = "runtime-backups")]
    fn test_export_secrets() -> BackupExportSecrets {
        BackupExportSecrets {
            encryption_master_key: "master-key".to_string(),
            jwt_signing_secret: Some("jwt-secret".to_string()),
            smg_registration_secret: Some("smg-secret".to_string()),
            smg_gateway_url: None,
        }
    }

    #[cfg(feature = "runtime-backups")]
    fn write_test_payload(path: &Path, payload_size: usize) -> AppResult<()> {
        let file = std::fs::File::create(path).map_err(|error| {
            AppError::Repository(format!("failed to create test payload: {error}"))
        })?;
        let mut writer = BufWriter::new(file);
        let payload = deterministic_payload_bytes(payload_size);
        writer.write_all(&payload).map_err(|error| {
            AppError::Repository(format!("failed to write test payload: {error}"))
        })?;
        writer.flush().map_err(|error| {
            AppError::Repository(format!("failed to flush test payload: {error}"))
        })?;
        Ok(())
    }

    fn deterministic_payload_bytes(payload_size: usize) -> Vec<u8> {
        let mut payload = Vec::with_capacity(payload_size);
        let mut state = 0x0123_4567_89ab_cdef_u64;
        for _ in 0..payload_size {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            payload.push((state & 0xff) as u8);
        }
        payload
    }

    fn round_trip_aead_payload(payload: &[u8], passphrase: &str) -> AppResult<Vec<u8>> {
        let writer = AeadChunkWriter::new(Cursor::new(Vec::new()), passphrase)?;
        let mut writer = writer;
        for chunk in payload.chunks(7919) {
            writer.write_all(chunk).map_err(|error| {
                AppError::Repository(format!("failed to write chunked test payload: {error}"))
            })?;
        }
        let mut encrypted = writer.finish()?;
        encrypted.seek(SeekFrom::Start(0)).map_err(|error| {
            AppError::Repository(format!("failed to seek test payload: {error}"))
        })?;

        let mut encrypted_reader = BufReader::new(encrypted);
        let header =
            parse_encrypted_bundle_header_from_reader(&mut encrypted_reader)?.ok_or_else(|| {
                AppError::Validation("missing encrypted bundle header in test payload".into())
            })?;
        let mut reader = AeadChunkReader::new(encrypted_reader, header, passphrase)?;
        let mut plaintext = Vec::new();
        let mut buffer = [0_u8; 4093];
        loop {
            let read = reader.read(&mut buffer).map_err(|error| {
                AppError::Repository(format!("failed to read chunked test payload: {error}"))
            })?;
            if read == 0 {
                break;
            }
            plaintext.extend_from_slice(&buffer[..read]);
        }
        Ok(plaintext)
    }
}

#[cfg(all(test, unit_test_group = "7"))]
mod restore_gate_tests {
    use super::*;

    fn summary_with(
        row_counts: BTreeMap<String, u64>,
        source_migration_key: Option<&str>,
    ) -> BackupBundleInspectSummary {
        BackupBundleInspectSummary {
            format_version: BACKUP_FORMAT_VERSION.to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            source_scryer_version: "0.19.16".to_string(),
            source_engine: "sqlite".to_string(),
            source_migration_key: source_migration_key.map(str::to_string),
            encrypted: true,
            row_counts,
        }
    }

    #[test]
    fn export_table_names_match_the_catalog_export_entries() {
        let names = backup_export_table_names();
        assert!(names.contains(&"plugin_installations".to_string()));
        assert!(
            !names.contains(&"_sqlx_migrations".to_string()),
            "ignored catalog entries must not be treated as expected bundle tables"
        );
        assert_eq!(
            names.len(),
            BACKUP_TABLE_CATALOG
                .iter()
                .filter(|entry| entry.classification == BackupTableClassification::Export)
                .count()
        );
    }

    #[test]
    fn inspect_accepts_a_bundle_this_build_can_restore() {
        let row_counts = backup_export_table_names()
            .into_iter()
            .map(|table| (table, 0))
            .collect::<BTreeMap<_, _>>();
        validate_inspected_bundle_is_restorable(&summary_with(row_counts, Some("0233_fixture")))
            .expect("a bundle carrying exactly this build's export tables must inspect clean");
    }

    #[test]
    fn inspect_rejects_a_bundle_whose_table_set_apply_would_refuse() {
        // A bundle from an older line: it lacks tables this build exports and
        // carries one this build renamed away.
        let mut row_counts = backup_export_table_names()
            .into_iter()
            .map(|table| (table, 0))
            .collect::<BTreeMap<_, _>>();
        row_counts.remove("application_compatibility_journal");
        row_counts.insert("indexer_proxy_configs".to_string(), 0);

        let error = validate_inspected_bundle_is_restorable(&summary_with(
            row_counts,
            Some("0211_fixture"),
        ))
        .expect_err("inspect must refuse what apply would refuse");
        let message = error.to_string();
        assert!(
            message.contains("application_compatibility_journal"),
            "{message}"
        );
        assert!(message.contains("indexer_proxy_configs"), "{message}");
        assert!(
            message.contains(RESTORE_VERSION_CONTRACT_HINT),
            "the refusal must state the supported rollback path: {message}"
        );
    }

    #[test]
    fn a_bundle_missing_an_export_table_is_refused_whatever_its_age() {
        let mut row_counts = backup_export_table_names()
            .into_iter()
            .map(|table| (table, 0))
            .collect::<BTreeMap<_, _>>();
        row_counts.remove("title_artwork_choices");

        for source_migration_key in [Some("0224_prior_change"), Some("0381_prior_change"), None] {
            let error = validate_inspected_bundle_is_restorable(&summary_with(
                row_counts.clone(),
                source_migration_key,
            ))
            .expect_err("a bundle from another schema version does not restore");
            assert!(matches!(
                &error,
                AppError::ValidationRefused { reason, .. }
                    if crate::SecurityReason::parse(reason) == Some(crate::SecurityReason::BackupBundleTableSetDoesNotMatchCurrentRestoreCatalog)
            ));
        }
    }
}
