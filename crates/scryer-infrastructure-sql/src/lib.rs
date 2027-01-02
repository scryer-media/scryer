// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![cfg_attr(test, allow(clippy::disallowed_methods))]
pub mod common;
pub mod compressed_blob;
pub mod domain_event_payload;
pub mod json;
pub mod json_shape;
pub mod migration;
pub mod runtime;
pub mod sanitized_corpus;
pub mod script_output;
pub mod timestamp;
pub mod types;
pub mod warning_throttle;
pub mod writer_gate;
