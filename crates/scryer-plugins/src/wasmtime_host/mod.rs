//! Native wasmtime hosts for Scryer's plugin components.
//!
//! A process-wide engine with epoch cancellation and the full wasm feature
//! surface ([`engine`]), per-invocation sandboxes with a memory cap
//! ([`sandbox`]), the frozen crypto/CRC cores ([`crypto_host`]), the service
//! layer behind the guests' imports ([`host_services`], [`services_host`]),
//! the WASI generations the components import ([`wasi`]), and the typed
//! failures and their one conversion to `AppError` ([`error`]).
//!
//! Every plugin family runs on one host, [`family_host`], and describes itself
//! to it in a file of its own: archive extractors
//! ([`archive_component_host`]), download clients
//! ([`download_client_component_host`]), indexers ([`component_host`]), list
//! providers ([`list_component_host`]), notification channels
//! ([`notification_component_host`]) and subtitle providers
//! ([`subtitle_component_host`]).
//!
//! Everything else in the archive pipeline (path sandboxing, native PAR2,
//! providers, SDK shapes) is owned above this layer.

pub(crate) mod archive_component_host;
mod archive_filesystem_limits;
mod component_facts;
pub(crate) mod component_host;
mod crypto_host;
mod deadline;
pub(crate) mod download_client_component_host;
pub(crate) mod engine;
pub(crate) mod error;
mod family_host;
mod guest_http;
pub(crate) mod held_payload;
pub(crate) mod held_payload_host;
mod host_call_wire;
pub(crate) mod host_services;
pub(crate) mod list_component_host;
pub(crate) mod module_cache;
pub(crate) mod notification_component_host;
pub(crate) mod row_stream;
mod sandbox;
mod services_host;
pub(crate) mod subtitle_component_host;
pub(crate) mod wasi;

pub(crate) use archive_component_host::{
    ArchiveInvocation, archive_component_describe, validate_archive_component,
};
pub(crate) use component_host::validate_indexer_component;
pub(crate) use download_client_component_host::{
    DownloadClientComponentInvocation, download_client_component_describe,
    process_download_client_component, validate_download_client_component,
};
pub(crate) use list_component_host::{
    ListComponentInvocation, list_component_describe, process_list_component,
    validate_list_component,
};
pub(crate) use notification_component_host::{
    NotificationComponentInvocation, notification_component_describe,
    process_notification_component, validate_notification_component,
};
pub(crate) use sandbox::{
    SCRATCH_GUEST_PATH, client_folder_inside_writable, client_folder_unreachable,
};
pub(crate) use subtitle_component_host::{
    SubtitleComponentInvocation, process_subtitle_component, subtitle_component_describe,
    validate_subtitle_component,
};
