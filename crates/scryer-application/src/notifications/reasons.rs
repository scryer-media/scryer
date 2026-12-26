//! Reasons of managing notification channels and subscriptions.

crate::reason_codes! {
    /// Why a notification channel, subscription or test was refused.
    pub enum NotificationReason {
        /// Unknown notification event type.
        EventTypeUnknown => "NOTIFICATION_EVENT_TYPE_UNKNOWN",
        /// Notification event type is not subscribable.
        EventTypeNotSubscribable => "NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE",
        /// Channel name must not be empty.
        ChannelNameRequired => "NOTIFICATION_CHANNEL_NAME_REQUIRED",
        /// Invalid channel type.
        ChannelTypeInvalid => "NOTIFICATION_CHANNEL_TYPE_INVALID",
        /// Media server notification targets must be managed in Media Servers.
        MediaServerNotificationTargetsInvalid => "NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID",
        /// Notification channels cannot reference media server connections.
        ChannelsCannotReferenceMediaServerConnections => "NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS",
        /// Notification channel was not found.
        ChannelNotFound => "NOTIFICATION_CHANNEL_NOT_FOUND",
        /// This notification provider does not support test notifications.
        ProviderDoesNotSupportTestNotifications => "NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS",
        /// No notification plugin for channel type was not found.
        PluginChannelTypeNotFound => "NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND",
        /// Notification subscription was not found.
        SubscriptionNotFound => "NOTIFICATION_SUBSCRIPTION_NOT_FOUND",
        /// Notification channel is disabled.
        ChannelDisabled => "NOTIFICATION_CHANNEL_DISABLED",
        /// Media server notification providers must be targeted through media server connections.
        MediaServerNotificationProvidersInvalid => "NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID",
        /// Media server connection was not found.
        MediaServerConnectionNotFound => "NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND",
        /// Media server connection is disabled.
        MediaServerConnectionDisabled => "NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED",
        /// This notification provider is not available.
        ProviderUnavailable => "NOTIFICATION_PROVIDER_UNAVAILABLE",
        /// This notification provider does not support one of the selected events.
        ProviderDoesNotSupportEvent => "NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT",
        /// The media server provider is invalid.
        MediaServerProviderInvalid => "NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID",
        /// Notification channel media server connection provider does not match channel type.
        ChannelMediaServerConnectionProviderDoesNotMatchChannelType => "NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE",
        /// The Plex media server base URL is invalid.
        PlexMediaServerBaseUrlInvalid => "NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID",
        /// Notification configuration must be a JSON object.
        ConfigurationInvalid => "NOTIFICATION_CONFIGURATION_INVALID",
        /// This notification provider is missing a required setting.
        ProviderRequires => "NOTIFICATION_PROVIDER_REQUIRES",
        /// Invalid notification target kind.
        TargetKindInvalid => "NOTIFICATION_TARGET_KIND_INVALID",
        /// A notification target id is required for this target kind.
        TargetIdRequiredTargetKind => "NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND",
        /// Notification target kind is required when target id is provided.
        TargetKindRequiredWhenTargetIdProvided => "NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED",
        /// Notification subscription target is required.
        SubscriptionTargetRequired => "NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED",
    }
}
