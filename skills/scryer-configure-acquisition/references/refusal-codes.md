# Refusal codes

Refused write = GraphQL error. Branch on `extensions.reason` (and
`extensions.code`); show the sentence only as context. `code` usually
`VALIDATION_ERROR`; `NOT_FOUND` and `UNAUTHORIZED` also occur. `UNAUTHORIZED`
= key's user lacks the permission named in the area's reference.

## Config values (any provider)

- `INTERFACE_CONFIG_KEY_REQUIRED`: an entry has an empty `key`.
- `INTERFACE_CONFIG_VALUE_AMBIGUOUS`: an entry carries more than one value
  field.
- `INTERFACE_CONFIG_JSON_INVALID`: stored or sent config invalid; rebuild
  from `config-to-input.sh`.
- `INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY`: masked
  placeholder sent as a secret; ask operator for the real value via a file.
- `INTEGRATION_BASE_URL_INVALID`, `INTEGRATION_BASE_URL_HOST_REQUIRED`: fix
  the URL.
- `INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN`: URL contains `user:pass@`;
  move credentials to their own fields.

## Indexers

- `INTEGRATION_INDEXER_NAME_REQUIRED`, `INTEGRATION_PROVIDER_TYPE_REQUIRED`:
  supply it.
- `INTEGRATION_INDEXER_FIELD_REQUIRED`: required provider field missing;
  re-read the fields.
- `INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED`: CONNECTION_URL field empty.
- `INTEGRATION_INDEXER_CONFIG_ID_REQUIRED`, `INTEGRATION_INDEXER_ID_REQUIRED`:
  input lacks the indexer id.
- `INTEGRATION_INDEXER_CONFIG_NOT_FOUND`: stale id; re-read the list.
- `INTEGRATION_INDEXER_CONFIG_INVALID`, `INTEGRATION_INDEXER_CONFIG_JSON_INVALID`:
  config rejected; compare with the provider's fields.
- `INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE`,
  `INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE`: provider plugin not installed
  or enabled.
- `INTEGRATION_INDEXER_CONNECTION_TEST_FAILED`: indexer answered with a
  failure; check key and URL with the operator.
- `INTEGRATION_INDEXER_CONNECTION_UNREACHABLE`: network, DNS, TLS or proxy;
  check from the Scryer host.
- `INTEGRATION_INDEXER_REQUEST_REJECTED`: indexer refused the request (key,
  account, limits).
- `INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT`:
  URL does not point at a newznab API; check the path.
- `INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION`: someone else
  saved meanwhile; re-read and retry.
- `INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY`:
  edit it in the indexer manager instead.
- `INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY`: remove the proxy from the
  input.
- `INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS`: not supported
  for that indexer.
- `INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID`: a monthly limit below 1;
  send at least 1, or `null` for no limit.
- `INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED`,
  `INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED`: indexer's
  `maxRequestsPerMonth` or `maxGrabsPerMonth` used up for this UTC month;
  resets on the 1st, or operator can change the limit.
- `INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE`: usage against a monthly
  limit could not be recorded, so the request was refused; retry later.
- `INDEXER_DAILY_QUOTA_CONFIGURATION_INVALID`: a daily limit below 1; send
  at least 1, or `null` for no limit.
- `INDEXER_DAILY_QUOTA_REQUEST_LIMIT_REACHED`,
  `INDEXER_DAILY_QUOTA_GRAB_LIMIT_REACHED`: indexer's `maxRequestsPerDay`
  or `maxGrabsPerDay` used up for this UTC day; resets at 00:00 UTC, or
  operator can change the limit.
- `INDEXER_DAILY_QUOTA_ACCOUNTING_UNAVAILABLE`: usage against a daily limit
  could not be recorded, so the request was refused; retry later.
- `INDEXER_CATEGORY_MISMATCH`: categories do not fit the indexer's
  capabilities.
- `INDEXER_CAPS_REFRESH_FAILED`, `INDEXER_CAPS_REFRESH_DEFERRED`:
  capabilities could not be refreshed now; retry later.
- `TEMPORARY_UNAVAILABLE` code (with `retryAfterSeconds`): wait that long;
  tell the operator the time in their local zone.

## Proxies (when referenced)

- `INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND`,
  `INTEGRATION_PROXY_CONFIG_NOT_FOUND`: stale proxy id.
- `INTEGRATION_PROXY_DISABLED_INDEXER`,
  `INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT`: proxy disabled; enable it in
  the UI or pick another.

## Download clients

- `INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED`,
  `INTEGRATION_CLIENT_NAME_REQUIRED`: supply a name.
- `INTEGRATION_CLIENT_TYPE_REQUIRED`: supply `clientType`.
- `INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED`: provider not installed or
  enabled.
- `INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED`: required field missing.
- `INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID`: config rejected.
- `INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND`,
  `INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND`: stale id.
- `INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH`: test's `clientType` differs
  from the saved client's.
- `INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED`: client unreachable or
  credentials wrong; check from the Scryer host or container.
- `INTEGRATION_DOWNLOAD_CLIENT_FOLDER_UNREACHABLE`: a folder setting of a
  folder-based client (facts `fieldKey`, `folder`) is not an absolute path, or
  does not exist or cannot be opened from the Scryer host or container; fix
  the path or its permissions.
- `INTEGRATION_DOWNLOAD_CLIENT_READ_ONLY_FOLDER_INSIDE_WRITABLE`: a folder
  setting the client may only read (facts `fieldKey`, `folder`) lies inside
  another of its folder settings that it may change; pick folders that do not
  overlap.
- `INTEGRATION_DOWNLOAD_CLIENT_WRITABLE_FOLDER_INSIDE_WRITABLE`: a folder
  setting the client may change (facts `fieldKey`, `folder`) lies inside
  another of its folder settings that it may change; pick folders that do not
  overlap.
- `INTEGRATION_DOWNLOAD_CLIENT_FOLDER_BEHIND_LINK`: a folder setting of a
  folder-based client (facts `fieldKey`, `folder`) is a link, or a folder on
  the way to it is (fact `link`); save the folder's real path instead (fact
  `realPath`, absent when the link leads nowhere).
- `INTEGRATION_ACTION_PERMISSION_DENIED`: user lacks the permission.

Remote path mappings (`remote_path_mappings`), all prefixed
`DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_`; suffix: fix:

- `INVALID`, `LINE_INVALID`: each line must be `REMOTE => LOCAL`.
- `LINE_REQUIRES_REMOTE_PATH`, `LINE_REQUIRES_LOCAL_PATH`: a side is empty.
- `LINE_LOCAL_PATH_INVALID`: local side must be absolute.
- `LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT`: two lines share a remote root.
- `LINE_REMOTE_PATH_CANNOT_START_WHITESPACE`,
  `LINE_REMOTE_PATH_CANNOT_END_WHITESPACE`: trim the remote path.

`DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID`: stored config
unreadable; rebuild it.

## Routing

- `SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID`: an entry lacks
  `indexerId`.
- `SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID`: an entry lacks
  `clientId`.

## Quality profiles

- `SETTINGS_QUALITY_PROFILE_ID_REQUIRED`: a profile lacks `id`.
- `SETTINGS_QUALITY_PROFILE_UNKNOWN`, `SETTINGS_QUALITY_PROFILE_NOT_FOUND`:
  id does not exist.
- `SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE`,
  `SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE`:
  two ids differ only by case; pick a distinct id.
- `SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE`: a selection with
  `inheritGlobal: false` needs `profileId`.
- `SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_*`: profile still in use (global
  default, library, requests, titles); this skill never removes profiles.

## Delay profiles

- `SETTINGS_DELAY_PROFILE_ID_REQUIRED`: supply `id`.
- `SETTINGS_DELAY_PROFILE_NOT_FOUND`: stale id.
- `SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY`: a `libraryIds` entry does
  not exist.
- `SETTINGS_DELAY_PROFILE_FACET_INVALID`: an `appliesToFacets` entry is not a
  facet Scryer knows; send MOVIE, SERIES or ANIME.
- `SETTINGS_DELAY_PROFILE_FACETS_UNREADABLE`: none of the facets stored for
  this profile can be read, so it applies to no title and reads as
  `enabled: false`, `facetsUnreadable: true` and an empty `appliesToFacets`.
  Other edits are saved while it stays `enabled: false`. To repair it, ask
  which media types it is for and send them with `enabled: true`.
- `SETTINGS_DELAY_PROFILE_CATALOG_INVALID`: stored set of profiles invalid;
  stop and report it.
