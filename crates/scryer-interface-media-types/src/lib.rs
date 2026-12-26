// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![cfg_attr(test, allow(clippy::disallowed_methods))]
#![cfg_attr(not(feature = "resolvers"), allow(unused))]

#[cfg(feature = "resolvers")]
mod resolve;
/// Stands in for the resolvers in the export.
#[cfg(not(feature = "resolvers"))]
mod resolve {
    pub(crate) type RuleImportFactDetails = ();
}
mod types;
pub use types::*;
