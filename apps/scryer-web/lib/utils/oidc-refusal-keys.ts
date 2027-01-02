/** Refusals about single sign-on, independent of server wording. */
export const OIDC_REFUSAL_KEYS: Readonly<Record<string, string>> = {
  OIDC_PROVIDER_NOT_CONFIGURED: "error.reason.OIDC_PROVIDER_NOT_CONFIGURED",
  OIDC_PUBLIC_URL_REQUIRED: "error.reason.OIDC_PUBLIC_URL_REQUIRED",
  OIDC_DISPLAY_NAME_INVALID: "error.reason.OIDC_DISPLAY_NAME_INVALID",
  OIDC_CLIENT_SECRET_REQUIRED: "error.reason.OIDC_CLIENT_SECRET_REQUIRED",
  OIDC_REQUIRED_GROUP_INVALID: "error.reason.OIDC_REQUIRED_GROUP_INVALID",
  OIDC_GROUP_MAPPING_INVALID: "error.reason.OIDC_GROUP_MAPPING_INVALID",
  OIDC_SIGN_IN_EXPIRED: "error.reason.OIDC_SIGN_IN_EXPIRED",
  OIDC_SIGN_IN_BUSY: "error.reason.OIDC_SIGN_IN_BUSY",
  OIDC_RETURN_PATH_INVALID: "error.reason.OIDC_RETURN_PATH_INVALID",
  OIDC_ACCOUNT_NOT_LINKED: "error.reason.OIDC_ACCOUNT_NOT_LINKED",
  OIDC_ACCOUNT_DISABLED: "error.reason.OIDC_ACCOUNT_DISABLED",
  OIDC_REQUIRED_GROUP_MISSING: "error.reason.OIDC_REQUIRED_GROUP_MISSING",
  OIDC_GROUPS_CLAIM_TOO_MANY: "error.reason.OIDC_GROUPS_CLAIM_TOO_MANY",
  OIDC_CLAIM_LINK_INVALID: "error.reason.OIDC_CLAIM_LINK_INVALID",
  OIDC_IDENTITY_ALREADY_LINKED: "error.reason.OIDC_IDENTITY_ALREADY_LINKED",
  OIDC_USER_ALREADY_LINKED: "error.reason.OIDC_USER_ALREADY_LINKED",
  OIDC_STEP_UP_SUBJECT_MISMATCH: "error.reason.OIDC_STEP_UP_SUBJECT_MISMATCH",
  OIDC_AUTH_TIME_REQUIRED: "error.reason.OIDC_AUTH_TIME_REQUIRED",
  OIDC_CODE_INVALID: "error.reason.OIDC_CODE_INVALID",
  OIDC_NOT_LINKED_FOR_STEP_UP: "error.reason.OIDC_NOT_LINKED_FOR_STEP_UP",
  OIDC_STEP_UP_NOT_ALLOWED: "error.reason.OIDC_STEP_UP_NOT_ALLOWED",
  OIDC_SIGN_IN_OTHER_BROWSER: "error.reason.OIDC_SIGN_IN_OTHER_BROWSER",
};

/** The coarse code each single sign-on refusal arrives with. */
export const OIDC_REFUSAL_CODES: Readonly<Record<string, string>> = {
  OIDC_PROVIDER_NOT_CONFIGURED: "VALIDATION_ERROR",
  OIDC_PUBLIC_URL_REQUIRED: "VALIDATION_ERROR",
  OIDC_DISPLAY_NAME_INVALID: "VALIDATION_ERROR",
  OIDC_CLIENT_SECRET_REQUIRED: "VALIDATION_ERROR",
  OIDC_REQUIRED_GROUP_INVALID: "VALIDATION_ERROR",
  OIDC_GROUP_MAPPING_INVALID: "VALIDATION_ERROR",
  OIDC_SIGN_IN_EXPIRED: "VALIDATION_ERROR",
  OIDC_SIGN_IN_BUSY: "VALIDATION_ERROR",
  OIDC_RETURN_PATH_INVALID: "VALIDATION_ERROR",
  OIDC_ACCOUNT_NOT_LINKED: "UNAUTHORIZED",
  OIDC_ACCOUNT_DISABLED: "UNAUTHORIZED",
  OIDC_REQUIRED_GROUP_MISSING: "UNAUTHORIZED",
  OIDC_GROUPS_CLAIM_TOO_MANY: "VALIDATION_ERROR",
  OIDC_CLAIM_LINK_INVALID: "VALIDATION_ERROR",
  OIDC_IDENTITY_ALREADY_LINKED: "VALIDATION_ERROR",
  OIDC_USER_ALREADY_LINKED: "VALIDATION_ERROR",
  OIDC_STEP_UP_SUBJECT_MISMATCH: "UNAUTHORIZED",
  OIDC_AUTH_TIME_REQUIRED: "VALIDATION_ERROR",
  OIDC_CODE_INVALID: "UNAUTHORIZED",
  OIDC_NOT_LINKED_FOR_STEP_UP: "VALIDATION_ERROR",
  OIDC_STEP_UP_NOT_ALLOWED: "VALIDATION_ERROR",
  OIDC_SIGN_IN_OTHER_BROWSER: "UNAUTHORIZED",
};

/** What a check of the provider's settings, discovery document and keys can
 *  answer with. All arrive as validation errors, or as the reason of a test. */
export const OIDC_PROVIDER_CHECK_KEYS: Readonly<Record<string, string>> = {
  OIDC_ISSUER_INVALID: "error.reason.OIDC_ISSUER_INVALID",
  OAUTH_CLIENT_ID_INVALID: "error.reason.OAUTH_CLIENT_ID_INVALID",
  OAUTH_CLIENT_SECRET_INVALID: "error.reason.OAUTH_CLIENT_SECRET_INVALID",
  OAUTH_ENDPOINT_INVALID: "error.reason.OAUTH_ENDPOINT_INVALID",
  OAUTH_CA_CERTIFICATE_INVALID: "error.reason.OAUTH_CA_CERTIFICATE_INVALID",
  OAUTH_PROVIDER_UNREACHABLE: "error.reason.OAUTH_PROVIDER_UNREACHABLE",
  OAUTH_PROVIDER_TIMEOUT: "error.reason.OAUTH_PROVIDER_TIMEOUT",
  OAUTH_PROVIDER_TLS: "error.reason.OAUTH_PROVIDER_TLS",
  OAUTH_PROVIDER_ADDRESS_REFUSED: "error.reason.OAUTH_PROVIDER_ADDRESS_REFUSED",
  OAUTH_PROVIDER_UNAVAILABLE: "error.reason.OAUTH_PROVIDER_UNAVAILABLE",
  OAUTH_PROVIDER_HTTP_STATUS: "error.reason.OAUTH_PROVIDER_HTTP_STATUS",
  OAUTH_RESPONSE_TOO_LARGE: "error.reason.OAUTH_RESPONSE_TOO_LARGE",
  OAUTH_RESPONSE_MALFORMED: "error.reason.OAUTH_RESPONSE_MALFORMED",
  OIDC_DISCOVERY_INVALID: "error.reason.OIDC_DISCOVERY_INVALID",
  OIDC_DISCOVERY_ISSUER_MISMATCH: "error.reason.OIDC_DISCOVERY_ISSUER_MISMATCH",
  OIDC_DISCOVERY_UNSUPPORTED: "error.reason.OIDC_DISCOVERY_UNSUPPORTED",
  OIDC_JWKS_INVALID: "error.reason.OIDC_JWKS_INVALID",
};

/** The message for a failed provider test, or null for a reason this client
 *  does not know. */
export function oidcProviderCheckKey(reason: string): string | null {
  return OIDC_PROVIDER_CHECK_KEYS[reason] ?? OIDC_REFUSAL_KEYS[reason] ?? null;
}

/** The sign-in page's message for a refusal in its `oidc_error` address
 *  parameter; a code this client does not know gets a general message. */
export function oidcRefusalKey(reason: string): string {
  return OIDC_REFUSAL_KEYS[reason] ?? "sso.signInFailed";
}

/** The reason the server named for a failed request, when it named one. */
export function oidcRefusalReason(error: unknown): string | null {
  const errors = (
    error as {
      graphQLErrors?: Array<{ extensions?: { reason?: unknown } }>;
    } | null
  )?.graphQLErrors;
  const reason = errors?.find(
    (entry) => typeof entry.extensions?.reason === "string",
  )?.extensions?.reason;
  return typeof reason === "string" ? reason : null;
}
