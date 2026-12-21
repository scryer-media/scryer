// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![cfg_attr(test, allow(clippy::disallowed_methods))]
mod conversions;
pub mod grab_results;
pub mod mappers;
pub mod types;

mod complex;
pub use complex::{from_film_file_link, same_film_pairing_payloads};
