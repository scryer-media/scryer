//! Stable reasons for conditions raised at the HTTP boundary.

scryer_application::reason_codes! {
    /// Why an HTTP route outside GraphQL refused a request.
    pub enum HttpReason {
        /// API explorer is disabled
        ApiExplorerDisabled => "HTTP_API_EXPLORER_DISABLED",
        /// API explorer requires a web session
        ApiExplorerWebSessionRequired => "HTTP_API_EXPLORER_WEB_SESSION_REQUIRED",
        /// API explorer session changed
        ApiExplorerSessionChanged => "HTTP_API_EXPLORER_SESSION_CHANGED",
        /// invalid authorization header
        AuthorizationHeaderInvalid => "HTTP_AUTHORIZATION_HEADER_INVALID",
        /// backup bundle not found: {error}
        BackupBundleNotFound => "HTTP_BACKUP_BUNDLE_NOT_FOUND",
        /// backup download authorization is invalid
        BackupDownloadAuthorizationInvalid => "HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID",
        /// backup download authorization is required
        BackupDownloadAuthorizationRequired => "HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED",
        /// backup download ticket query is not accepted
        BackupTicketQueryForbidden => "HTTP_BACKUP_TICKET_QUERY_FORBIDDEN",
        /// backup metadata not found: {error}
        BackupMetadataNotFound => "HTTP_BACKUP_METADATA_NOT_FOUND",
        /// Downloading diagnostics needs a signed-in, fully authenticated session or an API key.
        DiagnosticsAuthenticationRequired => "HTTP_DIAGNOSTICS_AUTHENTICATION_REQUIRED",
        /// Downloading diagnostics needs the system settings permission.
        DiagnosticsPermissionDenied => "HTTP_DIAGNOSTICS_PERMISSION_DENIED",
        /// The diagnostics bundle could not be built.
        DiagnosticsBundleFailed => "HTTP_DIAGNOSTICS_BUNDLE_FAILED",
        /// Uploading a disc key file needs a signed-in, fully authenticated session or an API key.
        OpticalKeyFileAuthenticationRequired => "HTTP_OPTICAL_KEY_FILE_AUTHENTICATION_REQUIRED",
        /// Uploading a disc key file needs the system settings permission.
        OpticalKeyFilePermissionDenied => "HTTP_OPTICAL_KEY_FILE_PERMISSION_DENIED",
        /// A disc key file could not be kept for a reason other than a refusal.
        OpticalKeyFileFailed => "HTTP_OPTICAL_KEY_FILE_FAILED",
        /// A transcode worker's pairing call failed for a reason other than a refusal.
        TranscodePairingFailed => "HTTP_TRANSCODE_PAIRING_FAILED",
        /// A worker opening the link over the web server did not offer the link's subprotocol.
        TranscodeLinkSubprotocolRequired => "HTTP_TRANSCODE_LINK_SUBPROTOCOL_REQUIRED",
        /// An import's menu pictures and preview files need a signed-in, fully authenticated session or an API key.
        OpticalPreviewAuthenticationRequired => "HTTP_OPTICAL_PREVIEW_AUTHENTICATION_REQUIRED",
        /// An import's menu pictures and preview files need access to the import.
        OpticalPreviewPermissionDenied => "HTTP_OPTICAL_PREVIEW_PERMISSION_DENIED",
        /// The route names no picture or preview file: a page, button, state or file number it does not read.
        OpticalPreviewNotFound => "HTTP_OPTICAL_PREVIEW_NOT_FOUND",
        /// A menu picture or preview file could not be served for a reason other than a refusal.
        OpticalPreviewFailed => "HTTP_OPTICAL_PREVIEW_FAILED",
        /// Duplicate API explorer access mode
        ApiExplorerModeDuplicate => "HTTP_API_EXPLORER_MODE_DUPLICATE",
        /// Invalid API explorer access mode
        ApiExplorerModeInvalid => "HTTP_API_EXPLORER_MODE_INVALID",
        /// invalid backup filename
        BackupFilenameInvalid => "HTTP_BACKUP_FILENAME_INVALID",
        /// invalid release download request: {error}
        ReleaseDownloadRequestInvalid => "HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID",
        /// API keys are not supported for WebSocket connections.
        WebsocketApiKeyUnsupported => "HTTP_WEBSOCKET_API_KEY_UNSUPPORTED",
        /// Scryer web client proof is required for unauthenticated WebSocket access.
        WebsocketClientProofRequired => "HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED",
        /// A request that would be served without a login named a host outside the
        /// local-trust allowed-host list.
        LocalTrustHostNotAllowed => "HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED",
    }
}

scryer_application::reason_codes! {
    /// Why the MCP endpoint refused a request or a tool call.
    pub enum HttpMcpReason {
        /// The MCP endpoint was sent an Origin it does not accept.
        OriginNotAllowed => "HTTP_MCP_ORIGIN_NOT_ALLOWED",
        /// The MCP endpoint is turned off in the security settings.
        Disabled => "HTTP_MCP_DISABLED",
        /// The API key's owner did not allow it to use the MCP endpoint.
        ApiKeyNotAllowed => "HTTP_MCP_API_KEY_NOT_ALLOWED",
        /// The MCP endpoint accepts only an API key, and none was offered: no
        /// credentials, a session token or an OAuth access token.
        ApiKeyRequired => "HTTP_MCP_API_KEY_REQUIRED",
        /// The API key offered to the MCP endpoint is unknown, expired or revoked.
        ApiKeyInvalid => "HTTP_MCP_API_KEY_INVALID",
        /// The MCP request body is larger than the endpoint accepts.
        RequestTooLarge => "HTTP_MCP_REQUEST_TOO_LARGE",
        /// The MCP request body could not be read.
        RequestBodyUnreadable => "HTTP_MCP_REQUEST_BODY_UNREADABLE",
        /// A GraphQL error behind a tool carried no code of its own, such as a parse
        /// or validation failure.
        GraphqlError => "HTTP_MCP_GRAPHQL_ERROR",
        /// A tool call named a tool the endpoint does not serve.
        ToolUnknown => "HTTP_MCP_TOOL_UNKNOWN",
        /// A tool call's arguments are unknown, of the wrong type or out of range.
        ArgumentsInvalid => "HTTP_MCP_ARGUMENTS_INVALID",
        /// A log search pattern is not a valid regular expression, or compiles past
        /// the size limits.
        LogPatternInvalid => "HTTP_MCP_LOG_PATTERN_INVALID",
        /// A diagnostics tool could not gather what it reports.
        DiagnosticsFailed => "HTTP_MCP_DIAGNOSTICS_FAILED",
        /// A run tool named an operation the catalog does not hold.
        OperationUnknown => "HTTP_MCP_OPERATION_UNKNOWN",
        /// An operation name differs between skills and the call named no skill.
        OperationAmbiguous => "HTTP_MCP_OPERATION_AMBIGUOUS",
        /// A query was sent to the mutation tool, or a mutation to the query tool.
        OperationKindMismatch => "HTTP_MCP_OPERATION_KIND_MISMATCH",
        /// An operation's result is larger than one tool result may carry.
        ResultTooLarge => "HTTP_MCP_RESULT_TOO_LARGE",
        /// `describe_operation` named a root field the served schema does not have,
        /// or one MCP clients may not see.
        FieldUnknown => "HTTP_MCP_FIELD_UNKNOWN",
        /// The served schema could not be read to describe an operation.
        SchemaUnreadable => "HTTP_MCP_SCHEMA_UNREADABLE",
        /// The operation list was filtered by a skill that has no served operation.
        SkillUnknown => "HTTP_MCP_SKILL_UNKNOWN",
        /// A mutation's `confirm_token` is not one this key holds: never issued,
        /// expired, already used or another key's.
        ConfirmationUnknown => "HTTP_MCP_CONFIRMATION_UNKNOWN",
        /// A mutation's `confirm_token` was issued for a different operation or
        /// variables; it is spent.
        ConfirmationMismatch => "HTTP_MCP_CONFIRMATION_MISMATCH",
    }
}

#[cfg(test)]
mod tests {
    use super::{HttpMcpReason, HttpReason};

    /// Released codes are kept byte for byte.
    #[test]
    fn released_codes_are_unchanged() {
        assert_eq!(
            HttpReason::CODES,
            [
                "HTTP_API_EXPLORER_DISABLED",
                "HTTP_API_EXPLORER_WEB_SESSION_REQUIRED",
                "HTTP_API_EXPLORER_SESSION_CHANGED",
                "HTTP_AUTHORIZATION_HEADER_INVALID",
                "HTTP_BACKUP_BUNDLE_NOT_FOUND",
                "HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID",
                "HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED",
                "HTTP_BACKUP_TICKET_QUERY_FORBIDDEN",
                "HTTP_BACKUP_METADATA_NOT_FOUND",
                "HTTP_DIAGNOSTICS_AUTHENTICATION_REQUIRED",
                "HTTP_DIAGNOSTICS_PERMISSION_DENIED",
                "HTTP_DIAGNOSTICS_BUNDLE_FAILED",
                "HTTP_OPTICAL_KEY_FILE_AUTHENTICATION_REQUIRED",
                "HTTP_OPTICAL_KEY_FILE_PERMISSION_DENIED",
                "HTTP_OPTICAL_KEY_FILE_FAILED",
                "HTTP_TRANSCODE_PAIRING_FAILED",
                "HTTP_TRANSCODE_LINK_SUBPROTOCOL_REQUIRED",
                "HTTP_OPTICAL_PREVIEW_AUTHENTICATION_REQUIRED",
                "HTTP_OPTICAL_PREVIEW_PERMISSION_DENIED",
                "HTTP_OPTICAL_PREVIEW_NOT_FOUND",
                "HTTP_OPTICAL_PREVIEW_FAILED",
                "HTTP_API_EXPLORER_MODE_DUPLICATE",
                "HTTP_API_EXPLORER_MODE_INVALID",
                "HTTP_BACKUP_FILENAME_INVALID",
                "HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID",
                "HTTP_WEBSOCKET_API_KEY_UNSUPPORTED",
                "HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED",
                "HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED",
            ]
        );
        assert_eq!(
            HttpMcpReason::CODES,
            [
                "HTTP_MCP_ORIGIN_NOT_ALLOWED",
                "HTTP_MCP_DISABLED",
                "HTTP_MCP_API_KEY_NOT_ALLOWED",
                "HTTP_MCP_API_KEY_REQUIRED",
                "HTTP_MCP_API_KEY_INVALID",
                "HTTP_MCP_REQUEST_TOO_LARGE",
                "HTTP_MCP_REQUEST_BODY_UNREADABLE",
                "HTTP_MCP_GRAPHQL_ERROR",
                "HTTP_MCP_TOOL_UNKNOWN",
                "HTTP_MCP_ARGUMENTS_INVALID",
                "HTTP_MCP_LOG_PATTERN_INVALID",
                "HTTP_MCP_DIAGNOSTICS_FAILED",
                "HTTP_MCP_OPERATION_UNKNOWN",
                "HTTP_MCP_OPERATION_AMBIGUOUS",
                "HTTP_MCP_OPERATION_KIND_MISMATCH",
                "HTTP_MCP_RESULT_TOO_LARGE",
                "HTTP_MCP_FIELD_UNKNOWN",
                "HTTP_MCP_SCHEMA_UNREADABLE",
                "HTTP_MCP_SKILL_UNKNOWN",
                "HTTP_MCP_CONFIRMATION_UNKNOWN",
                "HTTP_MCP_CONFIRMATION_MISMATCH",
            ]
        );
    }

    #[test]
    fn reason_codes_are_distinct_and_stable_format() {
        let mut seen = std::collections::HashSet::new();
        for code in HttpReason::CODES.iter().chain(HttpMcpReason::CODES) {
            assert!(seen.insert(*code), "duplicate reason code: {code}");
            assert!(code.starts_with("HTTP_"), "{code}");
            assert!(
                code.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "{code}"
            );
            assert_eq!(
                HttpReason::parse(code)
                    .map(HttpReason::code)
                    .or_else(|| HttpMcpReason::parse(code).map(HttpMcpReason::code)),
                Some(*code)
            );
        }
    }
}
