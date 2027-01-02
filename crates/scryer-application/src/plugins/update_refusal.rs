//! Why an installed plugin takes no catalog update.
//!
//! The reason travels on [`AppError::ValidationRefused`], so a client gets
//! `VALIDATION_ERROR` with the reason beside it. The sentence is for people
//! only.

use crate::AppError;

crate::reason_codes! {
    /// Why a catalog release cannot replace an installed plugin.
    pub enum PluginUpdateRefusalReason {
        /// The plugin runs on the engine built into this host, which is updated
        /// with the host and never from the catalog.
        BuiltIntoHost => "PLUGIN_BUILT_INTO_HOST",
    }
}

impl PluginUpdateRefusalReason {
    pub(crate) fn into_error(self, plugin_id: &str) -> AppError {
        let message = match self {
            Self::BuiltIntoHost => {
                format!("plugin '{plugin_id}' is built into Scryer and is updated with it")
            }
        };
        AppError::validation_refused(self, message)
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;

    #[test]
    fn wire_strings_are_fixed_and_read_back() {
        assert_eq!(
            PluginUpdateRefusalReason::BuiltIntoHost.code(),
            "PLUGIN_BUILT_INTO_HOST"
        );
        for reason in PluginUpdateRefusalReason::ALL {
            assert_eq!(
                PluginUpdateRefusalReason::parse(reason.code()),
                Some(*reason)
            );
            assert_eq!(
                PluginUpdateRefusalReason::of(&reason.into_error("alpha")),
                Some(*reason)
            );
        }
        assert_eq!(PluginUpdateRefusalReason::parse("PLUGIN_BUILT"), None);
    }
}
