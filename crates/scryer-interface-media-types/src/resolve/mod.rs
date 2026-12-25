//! What only the resolvers need: their helpers, and the names their bodies use.
//! Built with the `resolvers` feature; the export of the schema leaves it out.

mod acquisition;
mod analysis;
mod identity;
mod jobs;
mod library;
mod lists;
mod overlays;
mod plugins;
mod post_processing;
mod quality_profiles;
mod request_rules;
mod rules;
mod schema_values;
mod settings;
mod subtitles;

pub(crate) use scryer_application::rule_import::RuleImportFactDetails;
