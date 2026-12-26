//! Stable reasons for conditions raised at this infrastructure boundary. They
//! are the notification reasons the application defines.

pub(crate) use scryer_application::NotificationReason;

#[cfg(test)]
mod tests {
    use super::NotificationReason;

    /// Released codes are kept byte for byte.
    #[test]
    fn released_codes_are_unchanged() {
        assert_eq!(
            [
                NotificationReason::ChannelNotFound,
                NotificationReason::SubscriptionNotFound,
            ]
            .map(NotificationReason::code),
            [
                "NOTIFICATION_CHANNEL_NOT_FOUND",
                "NOTIFICATION_SUBSCRIPTION_NOT_FOUND",
            ]
        );
    }

    #[test]
    fn reason_codes_are_distinct_and_stable_format() {
        let mut seen = std::collections::HashSet::new();
        for code in NotificationReason::CODES {
            assert!(seen.insert(*code), "duplicate reason: {code}");
            assert!(code.starts_with("NOTIFICATION_"), "{code}");
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_'),
                "{code}"
            );
        }
    }
}
