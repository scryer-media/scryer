//! The code stored beside an indexer's last error.

use scryer_application::IndexerCapsReason;

/// A stored `last_error_code`, read once into a variant. The strings are the
/// released codes; any other stored value is [`Self::Unknown`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IndexerLastErrorCode {
    /// Capability discovery failed; the previous snapshot remains usable.
    CapsRefreshFailed,
    /// Discovery gave no usable replacement for missing or stale caps.
    CapsRefreshDeferred,
    /// A code this layer does not act on, or one a newer release wrote.
    Unknown,
}

impl IndexerLastErrorCode {
    const KNOWN: [Self; 2] = [Self::CapsRefreshFailed, Self::CapsRefreshDeferred];

    pub(crate) fn from_stored(code: &str) -> Self {
        Self::KNOWN
            .into_iter()
            .find(|known| known.as_stored() == Some(code))
            .unwrap_or(Self::Unknown)
    }

    /// The stored string; `None` for [`Self::Unknown`], which has none of its own.
    pub(crate) fn as_stored(self) -> Option<&'static str> {
        match self {
            Self::CapsRefreshFailed => Some(IndexerCapsReason::RefreshFailed.code()),
            Self::CapsRefreshDeferred => Some(IndexerCapsReason::RefreshDeferred.code()),
            Self::Unknown => None,
        }
    }

    /// The code an indexer config carries, if any.
    pub(crate) fn of(config: &scryer_domain::IndexerConfig) -> Option<Self> {
        config.last_error_code.as_deref().map(Self::from_stored)
    }
}

#[cfg(test)]
mod tests {
    use super::IndexerLastErrorCode;

    #[test]
    fn released_codes_keep_their_strings() {
        for (code, stored) in [
            (
                IndexerLastErrorCode::CapsRefreshFailed,
                "INDEXER_CAPS_REFRESH_FAILED",
            ),
            (
                IndexerLastErrorCode::CapsRefreshDeferred,
                "INDEXER_CAPS_REFRESH_DEFERRED",
            ),
        ] {
            assert_eq!(code.as_stored(), Some(stored));
            assert_eq!(IndexerLastErrorCode::from_stored(stored), code);
        }
        assert_eq!(IndexerLastErrorCode::Unknown.as_stored(), None);
        assert_eq!(
            IndexerLastErrorCode::from_stored("INDEXER_SOMETHING_NEW"),
            IndexerLastErrorCode::Unknown
        );
        assert_eq!(
            IndexerLastErrorCode::from_stored("indexer_caps_refresh_failed"),
            IndexerLastErrorCode::Unknown
        );
    }
}
