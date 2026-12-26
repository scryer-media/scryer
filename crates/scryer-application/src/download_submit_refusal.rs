//! Why a download client could not be handed a release it was selected for.
//!
//! A refusal here is a statement about one client and one payload, never about
//! the release: the next client in the routing order may take it. It travels in
//! the coded-refusal form of [`AppError`], and callers decide on the enum.

use crate::{AppError, RefusalFact};

/// The conditions, each with its released code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadSubmitRefusal {
    /// The request the client's plugin built around the torrent or NZB is
    /// larger than Scryer sends for that plugin.
    PayloadTooLargeForClient,
}

impl DownloadSubmitRefusal {
    pub const ALL: [Self; 1] = [Self::PayloadTooLargeForClient];

    /// The code the refusal travels with.
    pub const fn reason(self) -> &'static str {
        match self {
            Self::PayloadTooLargeForClient => "DOWNLOAD_SUBMIT_PAYLOAD_TOO_LARGE_FOR_CLIENT",
        }
    }

    /// The refusal a code names, if it names one.
    pub fn from_reason(reason: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|refusal| refusal.reason() == reason)
    }

    /// The refusal `error` carries, if it carries one.
    pub fn of(error: &AppError) -> Option<Self> {
        error.validation_reason().and_then(Self::from_reason)
    }

    /// `client_name` cannot be sent a payload that needs a request of
    /// `request_bytes`, where `limit_bytes` is the most Scryer sends for it.
    pub fn payload_too_large_for_client(
        client_name: &str,
        request_bytes: u64,
        limit_bytes: u64,
    ) -> AppError {
        AppError::validation_refused_with_facts(
            Self::PayloadTooLargeForClient.reason(),
            format!(
                "The download client {client_name} cannot take this release: it needs a request \
                 of {request_bytes} bytes, and the limit for this client is {limit_bytes} bytes."
            ),
            vec![
                RefusalFact::new("clientName", client_name),
                RefusalFact::new("requestBytes", request_bytes.to_string()),
                RefusalFact::new("limitBytes", limit_bytes.to_string()),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_distinct_prefixed_and_read_back() {
        let mut seen = std::collections::HashSet::new();
        for refusal in DownloadSubmitRefusal::ALL {
            let reason = refusal.reason();
            assert!(reason.starts_with("DOWNLOAD_SUBMIT_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(seen.insert(reason), "{reason}");
            assert_eq!(DownloadSubmitRefusal::from_reason(reason), Some(refusal));
        }
        assert_eq!(DownloadSubmitRefusal::from_reason("SOMETHING_ELSE"), None);
    }

    #[test]
    fn a_payload_refusal_keeps_its_code_and_sizes_and_is_not_retried() {
        let error = DownloadSubmitRefusal::payload_too_large_for_client("Seedbox", 20, 17)
            .into_download_submit_unavailable();
        assert_eq!(
            DownloadSubmitRefusal::of(&error),
            Some(DownloadSubmitRefusal::PayloadTooLargeForClient)
        );
        assert_eq!(
            error.refusal_facts(),
            [
                RefusalFact::new("clientName", "Seedbox"),
                RefusalFact::new("requestBytes", "20"),
                RefusalFact::new("limitBytes", "17"),
            ]
        );
        assert!(!error.is_retryable_download_submit_failure());
    }
}
