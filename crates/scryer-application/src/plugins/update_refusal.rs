//! Why an installed plugin takes no catalog update.
//!
//! The reason travels on [`AppError::ValidationRefused`], so a client gets
//! `VALIDATION_ERROR` with the reason beside it. The sentence is for people
//! only.

use crate::AppError;

/// Why a catalog release cannot replace an installed plugin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PluginUpdateRefusalReason {
    /// The plugin runs on the engine built into this host, which is updated
    /// with the host and never from the catalog.
    BuiltIntoHost,
}

impl PluginUpdateRefusalReason {
    /// Every reason, in declaration order.
    pub const ALL: &[Self] = &[Self::BuiltIntoHost];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BuiltIntoHost => "PLUGIN_BUILT_INTO_HOST",
        }
    }

    /// The reason a wire string names, or `None` for any other string.
    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|reason| reason.as_str() == value)
    }

    /// The reason `error` carries, or `None` when it is not a refused update.
    pub fn of(error: &AppError) -> Option<Self> {
        error.reason().and_then(Self::parse)
    }

    pub(crate) fn into_error(self, plugin_id: &str) -> AppError {
        let message = match self {
            Self::BuiltIntoHost => {
                format!("plugin '{plugin_id}' is built into Scryer and is updated with it")
            }
        };
        AppError::validation_refused(self.as_str(), message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_strings_are_fixed_and_read_back() {
        assert_eq!(
            PluginUpdateRefusalReason::BuiltIntoHost.as_str(),
            "PLUGIN_BUILT_INTO_HOST"
        );
        for reason in PluginUpdateRefusalReason::ALL {
            assert_eq!(
                PluginUpdateRefusalReason::parse(reason.as_str()),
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
