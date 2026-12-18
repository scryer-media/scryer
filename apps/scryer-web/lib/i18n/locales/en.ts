import type { LocaleDictionary } from "../types";

const en: LocaleDictionary = {
  "settings.defaultMonitorType": "Default monitoring for new titles",
  "settings.defaultMonitorTypeHelp":
    "Initial selection when adding or requesting a title. Existing titles and list subscriptions are unchanged.",
  "settings.libraryDefaultTitleTags": "Tags for new titles",
  "settings.libraryDefaultTitleTagsHelp":
    "Added to every title added to this library, by hand, from a list or by approving a request. Titles found by a library scan and titles already here are unchanged.",
  "settings.oauthJellyfinCallbackCopied": "Jellyfin callback URL copied.",
  "settings.oauthClientIdCopied": "OAuth client ID copied.",
  "status.copyFailedSelected":
    "Could not copy. The text is selected; press Ctrl+C or ⌘C.",
  "status.copyFailed": "Could not copy: the browser refused clipboard access.",
  "pendingImports.conflict.returnToConflicts": "Return to folder conflicts",
  "error.reason.LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED":
    "This folder rename would leave an additional movie file outside the title folder. Keep the folder name or move the title with its additional files before renaming.",
  "pendingImports.conflict.taskMissing":
    "This resolution task is no longer available. Check Activity for its location operations or dismiss this progress panel.",
  "pendingImports.conflict.hideProgress": "Hide progress",
  "pendingImports.conflict.showFiles": "Show files",
  "pendingImports.conflict.sampledFiles":
    "Only a sample of paths is shown; the counts include all files.",
  "pendingImports.conflict.ownershipHelp":
    "This title already owns {{folder}}. Preview Adopt all or Keep one to settle its folders, or use Fix Match if this folder belongs to a different title.",
  "error.reason.LOCATION_CONFLICT_SELECTION_INVALID":
    "Select pending folder conflicts to resolve.",
  "error.reason.LOCATION_CONFLICT_NOT_FOUND":
    "A selected conflict no longer exists. Refresh the page.",
  "error.reason.LOCATION_CONFLICT_UNSUPPORTED":
    "This conflict cannot be resolved with this workflow.",
  "error.reason.LOCATION_CONFLICT_PATH_MISSING":
    "A conflict file or folder no longer exists. Restore access or scan the library again.",
  "error.reason.LOCATION_CONFLICT_PATH_NOT_DIRECTORY":
    "A conflict folder path points to a file instead of a directory.",
  "error.reason.LOCATION_CONFLICT_PATH_PERMISSION_DENIED":
    "Scryer does not have permission to read a conflict file or folder.",
  "error.reason.LOCATION_CONFLICT_PATH_IO_FAILED":
    "A conflict file or folder could not be read. Check storage access and refresh the preview.",
  "error.reason.LOCATION_CONFLICT_PLAN_FAILED":
    "The conflict preview could not be prepared. Refresh the preview and check the server logs if it still fails.",
  "pendingImports.conflict.actionableCount":
    "{{failed}} cannot be resolved and will be skipped.",
  "error.reason.LOCATION_CONFLICT_FOLDER_UNSAFE":
    "A folder is outside the permitted roots or cannot be safely accessed.",
  "error.reason.LOCATION_CONFLICT_OWNERSHIP_CHANGED":
    "Folder ownership changed. Refresh the preview.",
  "error.reason.LOCATION_CONFLICT_MEDIA_MISSING":
    "The media needed to resolve this conflict is missing.",
  "error.reason.LOCATION_CONFLICT_PLAN_CHANGED":
    "Files or folder ownership changed. Refresh the preview before applying.",
  "error.reason.LOCATION_CONFLICT_PERMANENT_CONFIRMATION_REQUIRED":
    "Confirm the listed permanent deletions before continuing.",
  "error.reason.LOCATION_CONFLICT_FILE_CHANGED":
    "A file changed since the preview. Refresh the preview.",
  "error.reason.LOCATION_CONFLICT_RECYCLE_UNAVAILABLE":
    "The recycle destination is unavailable. Restore access and try again.",
  "error.reason.LOCATION_CONFLICT_FOLDER_HOLDS_OTHER_WORKS":
    "A conflict folder holds a film that names a different title. Move each film into its own folder, then refresh the preview.",
  "error.reason.LOCATION_CONFLICT_MULTI_PART_MEDIA":
    "This title is split into parts, so keeping one file would remove the others. Use Adopt all instead.",
  "pendingImports.conflict.select": "Select conflict",
  "pendingImports.conflict.adoptAll": "Adopt all",
  "pendingImports.conflict.keepOne": "Keep one",
  "pendingImports.conflict.title": "Resolve folder conflicts",
  "pendingImports.conflict.policy": "Media policy",
  "pendingImports.conflict.leftovers": "Remaining files",
  "pendingImports.conflict.preserveAll": "Preserve all files",
  "pendingImports.conflict.mediaOnly": "Preserve media files only",
  "pendingImports.conflict.preview": "Refresh preview",
  "pendingImports.conflict.sampled":
    "This is a sample. Counts include the entire selection.",
  "pendingImports.conflict.titleColumn": "Title",
  "pendingImports.conflict.primary": "Primary file",
  "pendingImports.conflict.moveBytes": "To move",
  "pendingImports.conflict.recycleBytes": "To recycle",
  "pendingImports.conflict.leftoverFiles": "Remaining files",
  "pendingImports.conflict.renamedFiles": "{{count}} renamed",
  "pendingImports.conflict.filesBytes": "{{count}} files · {{bytes}}",
  "pendingImports.conflict.apply": "Apply resolution",
  "pendingImports.conflict.permanentTitle": "Delete files permanently?",
  "pendingImports.conflict.permanentDescription":
    "No recycle bin is configured. The {{count}} previewed files ({{bytes}}) will be deleted permanently. This cannot be undone.",
  "pendingImports.conflict.permanentConfirm": "Delete permanently",
  "pendingImports.conflict.previewFailed":
    "Could not preview these conflicts. Try again.",
  "pendingImports.conflict.applyFailed":
    "Could not start conflict resolution. Refresh the preview and try again.",
  "pendingImports.conflict.progress":
    "Settled {{settled}} of {{total}} conflicts; {{failed}} failed.",
  "pendingImports.conflict.completed":
    "Resolution finished: {{settled}} of {{total}} settled; {{failed}} failed.",
  "pendingImports.conflict.progressUnavailable":
    "Progress is temporarily unavailable. The background task can continue; check Activity.",
  "pendingImports.conflict.operation": "View operation {{id}}",
  "pendingImports.conflict.selectPage": "Select conflicts on this page",
  "pendingImports.conflict.selected": "{{count}} selected",
  "pendingImports.conflict.selectedConflicts": "{{count}} are folder conflicts",
  "pendingImports.conflict.resolveSelected": "Resolve selected",
  "move.operationType.FOLDER_CONSOLIDATION": "Folder consolidation",
  "move.operationType.FOLDER_KEEP_ONE": "Keep one folder",
  "settings.copyVerificationTitle": "Copy verification",
  "settings.copyVerificationScope":
    "Applies to download-client imports and library and root moves. Quick is the default. Choose Full when moving off a disk you plan to erase.",
  "error.reason.MEDIA_UNVERIFIED_REPLACEMENT":
    "Media could not be verified, so it cannot replace an existing library file.",
  "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW":
    "This playlist or companion needs review because it may depend on other files.",
  "error.reason.MEDIA_PROBE_IO_FAILED":
    "Media could not be read. Check access to the source and retry.",
  "error.reason.MEDIA_PROBE_MALFORMED":
    "The media structure is malformed. Review the source file before importing.",
  "error.reason.MEDIA_PROBE_ENCRYPTED":
    "The media is encrypted and could not be verified.",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED":
    "The file is shorter than its container declares, so part of it is missing. The import waits for review.",
  "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED_DETAIL":
    "The container ({{structure}}) declares {{declaredEnd}}, but the file is {{fileLength}}, so {{missingBytes}} are missing. The import waits for review.",
  "media.extentStructure.matroskaSegment": "Matroska segment",
  "media.extentStructure.matroskaSeekEntry": "Matroska seek entry",
  "media.extentStructure.mp4TopLevelBox": "MP4 top-level box",
  "media.extentStructure.mp4SampleTable": "MP4 sample table",
  "media.extentStructure.riffSize": "RIFF header size",
  "media.extentStructure.aviMovi": "AVI movi list",
  "media.extentStructure.aviIndex": "AVI index",
  "media.extentStructure.unknown": "unknown structure",
  "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE":
    "This file is marked bad for the title, so it was not imported.",
  "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED":
    "The title’s bad files could not be checked, so the import waits for review.",
  "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE":
    "This would replace a file marked bad for the title, so it waits for review.",
  "error.reason.MEDIA_REMEDIATION_NOT_AVAILABLE":
    "This report is not eligible for the selected action.",
  "error.reason.MEDIA_RECYCLE_FAILED": "The file could not be deleted.",
  "error.reason.MEDIA_DETAILS_TOO_LONG":
    "The details are too long. Use at most 4096 characters.",
  "error.reason.MEDIA_REASON_REQUIRES_DETAILS":
    "Describe the problem when the reason is Something else.",
  "error.reason.MEDIA_REASON_UNKNOWN": "That report reason is not recognized.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE":
    "This file has other hard links, so deleting it would not free it. Mark it bad instead.",
  "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY":
    "This file is hard-linked to its download copy. Delete both names, or cancel.",
  "error.reason.MEDIA_RECYCLE_UNSUPPORTED_PLATFORM":
    "Deleting a reported file is not supported on this platform. Mark it bad instead.",
  "error.reason.MEDIA_RESTORE_MATCHES_BAD_FILE":
    "This item is a file marked bad for its title. Confirm to restore it and unmark it.",
  "error.reason.METADATA_GATEWAY_CLOCK_SKEW":
    "Scryer cannot connect to the metadata gateway because your system clock is off by more than 5 minutes. Synchronize your system clock and restart Scryer.",
  "initialAuth.title": "Set up access to Scryer",
  "initialAuth.description":
    "Before continuing, choose whether this instance requires sign-in.",
  "initialAuth.choose": "How should people access Scryer?",
  "initialAuth.passwordMode": "Require an administrator password",
  "initialAuth.noAuthMode": "Continue without authentication",
  "initialAuth.environment":
    "Your startup environment restricts the available authentication mode.",
  "initialAuth.admin":
    "Set the password for admin. Use at least {{minLength}} characters.",
  "initialAuth.password": "New password",
  "initialAuth.confirm": "Confirm password",
  "initialAuth.mismatch": "The passwords do not match.",
  "initialAuth.acknowledge":
    "I understand that anyone allowed to reach this unauthenticated instance can act as administrator. Existing network restrictions still apply.",
  "initialAuth.networkHeading": "Who can reach Scryer?",
  "initialAuth.networkLocal": "Only this computer",
  "initialAuth.networkLocalBody": "Reachable at localhost.",
  "initialAuth.networkOther": "Other computers can talk to Scryer",
  "initialAuth.networkOtherBody":
    "Other devices on your network can reach Scryer. Takes effect after a restart.",
  "initialAuth.networkContainer":
    "Network access is decided by the ports your container publishes.",
  "initialAuth.networkEnvironment":
    "This install pins Scryer's address with SCRYER_BIND.",
  "initialAuth.noAuthNetworkWarning":
    "Without authentication, anyone on your network who can reach Scryer gets full administrator access, and unauthenticated access from other computers is deprecated. If other computers should use Scryer, choose “Require an administrator password” instead.",
  "initialAuth.restartTitle": "Restart Scryer",
  "initialAuth.restartBody":
    "Setup is saved. Other computers can reach Scryer after it restarts.",
  "initialAuth.restartNow": "Restart now",
  "initialAuth.restartLater": "Restart later",
  "initialAuth.restarting": "Restarting Scryer…",
  "initialAuth.restartUnreachable":
    "Scryer has not answered for 45 seconds. Check the server output, then reload this page.",
  "initialAuth.code": "Setup code",
  "initialAuth.codeHelp":
    "Find the one-time code in the server console or container/service output. On desktop, open logs/console.log in Scryer’s data folder. Restarting Scryer replaces the code.",
  "initialAuth.continue": "Save password and continue",
  "initialAuth.continueWithout": "Confirm no authentication and continue",
  "initialAuth.saving": "Saving…",
  "initialAuth.loadFailed":
    "Authentication setup status could not be loaded. Retry to continue.",
  "initialAuth.retry": "Retry",
  "initialAuth.saveFailed": "Authentication setup could not be saved.",
  "initialAuth.required": "Complete authentication setup before continuing.",
  "initialAuth.alreadyCompleted":
    "Authentication setup has already been completed. Refresh to continue.",
  "initialAuth.replaceRequired":
    "Sign in with the temporary administrator password and replace it.",
  "initialAuth.invalidCode":
    "Enter the setup code from the server console or, on desktop, logs/console.log in Scryer’s data folder.",
  "initialAuth.rateLimited":
    "Too many incorrect setup codes. Wait one minute and try again.",
  "initialAuth.modeConflict":
    "This choice conflicts with the startup environment or the supplied password.",
  "initialAuth.acknowledgeRequired":
    "Confirm that you want to continue without authentication.",
  "initialAuth.sessionExpired":
    "This temporary session has expired. Sign in again to continue.",
  "initialAuth.replacementTitle": "Choose a new password",
  "initialAuth.replacementDescription":
    "Sign-in used a temporary administrator password. Replace it with a different password that only you know.",
  "initialAuth.showPasswords": "Show passwords",
  "initialAuth.signOut": "Sign out",
  "error.reason.EXTERNAL_ACCOUNT_LINK_FAILED":
    "The external account could not be linked.",
  "error.reason.CATALOG_TAG_INVALID": "The title tag is invalid.",
  "error.reason.NETWORK_BIND_HOST_INVALID":
    "Enter an IP address, such as 127.0.0.1 or 192.168.1.20, without a port.",
  "error.reason.NETWORK_BIND_ENV_PINNED":
    "SCRYER_BIND sets Scryer's address on this install, so it cannot be changed here.",
  "error.reason.NETWORK_BIND_SAVE_AND_RESET":
    "Choose an address or the default, not both.",
  "error.reason.NETWORK_RESTART_NOT_REQUIRED":
    "Scryer is already using this network setting, so no restart is needed.",
  "error.reason.NETWORK_RESTART_UNAVAILABLE":
    "Scryer cannot restart itself here. Restart it the way you started it.",
  "error.reason.SETTINGS_DELAY_PROFILE_CATALOG_INVALID":
    "The delay profile catalog is invalid.",
  "error.reason.SETTINGS_TRUSTED_PROXY_POLICY_INVALID":
    "The trusted proxy policy is invalid.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_INVALID":
    "The seeding profile is invalid.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_DELETE_UNSUPPORTED":
    "This download client cannot delete a download's files.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_IN_USE":
    "An import is still using this download's files. Remove it without them, or try again later.",
  "error.reason.INTEGRATION_DOWNLOAD_FILES_MAY_BE_LIBRARY_FILES":
    "This download's files are or may be library files, so they cannot be deleted with it.",
  "error.reason.PLUGIN_DESCRIPTOR_SDK_INCOMPATIBLE":
    "The plugin descriptor is incompatible with this SDK.",
  "error.reason.PLUGIN_DESCRIPTOR_HOST_PERMISSIONS_INVALID":
    "The plugin descriptor requests invalid host permissions.",
  "error.reason.HTTP_WEBSOCKET_API_KEY_UNSUPPORTED":
    "API keys are not supported for WebSocket connections.",
  "error.reason.HTTP_WEBSOCKET_CLIENT_PROOF_REQUIRED":
    "Scryer web client proof is required for unauthenticated WebSocket access.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOST_INVALID":
    "An allowed host name is invalid. Enter up to 64 host names without a scheme, port or path.",
  "error.reason.SETTINGS_LOCAL_TRUST_HOSTS_WOULD_LOCK_OUT":
    "This list leaves out the host name this page is using, so saving it would lock this page out. Add that name first.",
  "error.reason.SETTINGS_LOCAL_TRUST_PROXY_LIST_EMPTY":
    "Add a trusted proxy before trusting forwarded addresses only from trusted proxies.",
  "error.reason.HTTP_LOCAL_TRUST_HOST_NOT_ALLOWED":
    "Scryer was reached through a host name that is not on its allowed host names list.",
  "error.reason.PLUGIN_ARTIFACT_DESTINATION_FORBIDDEN":
    "The artifact URL resolves to a private or otherwise forbidden destination.",
  "error.reason.PLUGIN_ARTIFACT_HOST_UNAVAILABLE":
    "The artifact host could not be resolved.",
  "error.reason.INDEXER_CATEGORY_MISMATCH":
    "The indexer category does not match the release subject.",
  "importHistory.skipReason.SCENE_SUBTITLE_PENDING":
    "Scene subtitles are still being prepared",
  "importHistory.skipReason.ALREADY_IMPORTED": "Already imported",
  "importHistory.skipReason.DUPLICATE_FILE": "Duplicate file",
  "importHistory.skipReason.POST_DOWNLOAD_RULE_BLOCKED":
    "Blocked by a post-download rule",
  "importHistory.skipReason.POLICY_MISMATCH":
    "Does not match the import policy",
  "importHistory.skipReason.UNRESOLVED_IDENTITY":
    "Title identity could not be resolved",
  "importHistory.skipReason.UNPARSEABLE_EPISODE":
    "Episode could not be identified",
  "importHistory.skipReason.NO_VIDEO_FILES": "No video files found",
  "importHistory.skipReason.UNWANTED_EXECUTABLES":
    "Download contains unwanted executables",
  "importHistory.skipReason.DOWNLOAD_IN_PROGRESS":
    "Download is still in progress",
  "importHistory.skipReason.SOURCE_CHANGED": "Source changed after inspection",
  "importHistory.skipReason.SOURCE_UNAVAILABLE":
    "Source is temporarily unavailable",
  "importHistory.skipReason.DISK_FULL": "Insufficient disk space",
  "importHistory.skipReason.PERMISSION_DENIED": "Permission denied",
  "importHistory.skipReason.PASSWORD_REQUIRED": "Archive password required",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_PLUGIN_REQUIRED":
    "Archive extractor required",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Archive extraction timed out",
  "importHistory.skipReason.ARCHIVE_EXTRACTION_BLOCKED":
    "Archive extraction is blocked until you retry",
  "importHistory.skipReason.TITLE_FOLDER_CONFLICT":
    "Title folder needs attention",
  "error.reason.LIST_SOURCE_RATE_LIMITED":
    "The list provider asked for fewer requests.",
  "error.reason.LIST_SOURCE_UNAVAILABLE":
    "The list provider could not be reached.",
  "error.reason.LIST_SOURCE_FAILED":
    "The provider did not return a readable list.",
  "error.fallback.accountSecurityVerificationFailed":
    "Account security verification failed.",
  "error.fallback.connectedAppCouldNotBeRevoked":
    "Connected app could not be revoked.",
  "error.fallback.connectedAppsCouldNotBeLoaded":
    "Connected apps could not be loaded.",
  "error.fallback.connectionFailed": "Connection failed",
  "error.fallback.connectionSucceededButProwlarrDiscoveryCouldNotStart":
    "Connection succeeded, but Prowlarr discovery could not start",
  "error.fallback.connectionTestFailed": "Connection test failed",
  "error.fallback.embyConnectTestFailed": "Emby Connect test failed",
  "error.fallback.failedToCompleteSetup": "Failed to complete setup",
  "error.fallback.failedToCreateLibrary": "Failed to create library",
  "error.fallback.failedToFinalizeImport": "Failed to finalize import",
  "error.fallback.failedToLoadImportActivity":
    "Failed to load import activity.",
  "error.fallback.failedToLoadImportProgress": "Failed to load import progress",
  "error.fallback.failedToLoadPreview": "Failed to load preview",
  "error.fallback.failedToLoadProwlarrDiscoveryStatus":
    "Failed to load Prowlarr discovery status",
  "error.fallback.failedToLoadQueue": "Failed to load queue.",
  "error.fallback.failedToLoadWarmupProgress": "Failed to load warmup progress",
  "error.fallback.failedToRestartProwlarrDiscovery":
    "Failed to restart Prowlarr discovery",
  "error.fallback.failedToSave": "Failed to save",
  "error.fallback.failedToUpdateFacetVisibility":
    "Failed to update which media types are shown.",
  "error.fallback.failedToUpdateSponsorPreference":
    "Failed to update Sponsor preference.",
  "error.fallback.importFailed": "Import failed",
  "error.fallback.theCreateResultIsUncertainReloadOAuthApplicationsBeforeTryingAgain":
    "The create result is uncertain. Reload OAuth applications before trying again.",
  "error.fallback.thisOAuthRequestHasAnInvalidClientOrRedirectURI":
    "This OAuth request has an invalid client or redirect URI.",
  "error.fallback.unableToAuthorizeThisIntegration":
    "Unable to authorize this integration.",
  "error.fallback.unableToCancelImport": "Unable to cancel import.",
  "error.fallback.unableToCreateAPIKey": "Unable to create API key.",
  "error.fallback.unableToDeleteOAuthApplication":
    "Unable to delete OAuth application.",
  "error.fallback.unableToLoadAPIKeys": "Unable to load API keys.",
  "error.fallback.unableToLoadOAuthApplications":
    "Unable to load OAuth applications.",
  "error.fallback.unableToRevokeAPIKey": "Unable to revoke API key.",
  "error.fallback.unableToSaveOAuthApplication":
    "Unable to save OAuth application.",
  "error.reason.ACQUISITION_ANOTHER_SEARCH_RUNNING":
    "Another search is running. Wait for it to finish or cancel it before starting this search.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_BUDGET_EXHAUSTED":
    "The download artifact redirect loop was exhausted.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "The download artifact exceeded the redirect limit.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_LOOP":
    "The download artifact redirect looped.",
  "error.reason.ACQUISITION_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Download artifact redirects must use HTTP(S) or magnet URLs.",
  "error.reason.ACQUISITION_ARTIFACT_RESOLVER_UNAVAILABLE":
    "Artifact download is not supported: no indexer artifact resolver is wired.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE":
    "Automatic search requires a title.",
  "error.reason.ACQUISITION_AUTOMATIC_SEARCH_REQUIRES_TITLE_CANNOT_SELECT_WANTED_ITEM":
    "Automatic search requires a title and cannot select a Wanted item.",
  "error.reason.ACQUISITION_BANDWIDTH_LIMIT_NEGATIVE":
    "The bandwidth limit must be zero or greater.",
  "error.reason.ACQUISITION_CANONICAL_DOWNLOAD_SUBMISSION_REQUIRES_DOWNLOAD_ID":
    "Canonical download submission requires a download id.",
  "error.reason.ACQUISITION_CLIENT_ID_REQUIRED": "Client id is required.",
  "error.reason.ACQUISITION_CONNECTION_TEST_UNSUPPORTED":
    "Connection testing is not supported for this download client type.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_LOCATION_INVALID":
    "Download artifact redirect location was invalid.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REDIRECT_MISSING_LOCATION":
    "Download artifact redirect was missing a location.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_REQUIRED":
    "Release has no download artifact to fetch.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_TYPE_UNSUPPORTED":
    "Resolved the download URL, but the result was not an NZB, magnet URI, or torrent file.",
  "error.reason.ACQUISITION_DOWNLOAD_ARTIFACT_URL_INVALID":
    "Download artifact URL is invalid.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_BASE_URL_INVALID":
    "Download client has no valid base URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "Invalid download client config JSON.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "The download client config could not be found.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_CREDENTIALS_REQUIRED":
    "SABnzbd needs an API key or a username and password.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_DISABLED":
    "Download client is disabled.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_HOST_REQUIRED":
    "Cannot compute base URL from config - host is required.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_ITEM_NOT_FOUND":
    "The download client item could not be found.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_NOT_FOUND":
    "The download client could not be found.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_NOT_FOUND":
    "No download client is configured for this type.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "This download client type is not supported.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Download client is missing or disabled.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_UPDATE_EMPTY":
    "At least one download client config field must be provided.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_CREDENTIALS_FORBIDDEN":
    "URL must not include embedded credentials.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_HOST_REQUIRED":
    "URL must include a host.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_INVALID": "Invalid URL.",
  "error.reason.ACQUISITION_DOWNLOAD_CLIENT_URL_SCHEME_UNSUPPORTED":
    "URL must use http or https.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_ABSOLUTE":
    "The HTTP downloader requires an absolute download directory path.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_DIRECTORY":
    "The download directory is not a directory.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_NOT_WRITABLE":
    "The download directory is not writable.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_REQUIRED":
    "The HTTP downloader needs a download directory.",
  "error.reason.ACQUISITION_DOWNLOAD_DIRECTORY_UNREACHABLE":
    "The download directory is not reachable.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_PAUSABLE":
    "A download cannot be paused.",
  "error.reason.ACQUISITION_DOWNLOAD_NOT_RESUMABLE":
    "A download cannot be resumed.",
  "error.reason.ACQUISITION_DOWNLOAD_ORIGIN_MISMATCH":
    "Proxied download URL does not match the assigned indexer origin.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_DISABLED":
    "The assigned download client proxy is disabled.",
  "error.reason.ACQUISITION_DOWNLOAD_PROXY_NOT_FOUND":
    "The download proxy could not be found.",
  "error.reason.ACQUISITION_DOWNLOAD_ROUTING_STALE":
    "Selected download client is no longer eligible. Refresh routing and retry.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_NOT_NZB_URL":
    "The download source must be an NZB URL.",
  "error.reason.ACQUISITION_DOWNLOAD_SOURCE_REQUIRED":
    "Source hint is required to queue a download.",
  "error.reason.ACQUISITION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Download submission was not found.",
  "error.reason.ACQUISITION_EPISODE_VALUE_INVALID": "Invalid episode value.",
  "error.reason.ACQUISITION_HTTP_ARTIFACT_REDIRECT_SCHEME_UNSUPPORTED":
    "Download artifact redirects must use HTTP(S) URLs.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_ALREADY_SUBMITTED":
    "This download was already submitted to the HTTP downloader.",
  "error.reason.ACQUISITION_HTTP_DOWNLOAD_NOT_FOUND":
    "The HTTP download could not be found.",
  "error.reason.ACQUISITION_HTTP_QUEUE_NOT_WRITABLE":
    "The HTTP downloader queue is not writable.",
  "error.reason.ACQUISITION_HTTP_QUEUE_UNREADABLE":
    "The HTTP downloader queue cannot be inspected.",
  "error.reason.ACQUISITION_HTTP_SETTING_OUT_OF_RANGE":
    "An HTTP downloader setting is outside its allowed range.",
  "error.reason.ACQUISITION_ID_SEARCH_FACET_UNSUPPORTED":
    "Unsupported ID search facet.",
  "error.reason.ACQUISITION_INDEXER_ARTIFACT_SOURCE_REQUIRED":
    "An indexer artifact source is required.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_INVALID":
    "The indexer base URL is not valid.",
  "error.reason.ACQUISITION_INDEXER_CAPS_BASE_URL_REQUIRED":
    "Refreshing the indexer's capabilities needs its base URL.",
  "error.reason.ACQUISITION_INDEXER_CAPS_PROXY_REQUIRED":
    "Caps refresh for indexer was not given its assigned proxy; refusing to send it directly.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_JSON_INVALID":
    "The indexer settings are not valid.",
  "error.reason.ACQUISITION_INDEXER_CONFIG_NOT_FOUND":
    "The indexer config could not be found.",
  "error.reason.ACQUISITION_INDEXER_ERROR_CURSOR_INVALID":
    "Invalid indexer error cursor.",
  "error.reason.ACQUISITION_INDEXER_MAPPING_CHANGED":
    "Indexer mapping changed; refresh routing and retry.",
  "error.reason.ACQUISITION_INDEXER_NOT_FOUND":
    "The indexer could not be found.",
  "error.reason.ACQUISITION_INDEXER_PROVIDER_UNSUPPORTED":
    "This indexer provider is not supported.",
  "error.reason.ACQUISITION_INDEXER_PROXY_DISABLED":
    "Proxy is disabled for this indexer.",
  "error.reason.ACQUISITION_INDEXER_PROXY_NOT_FOUND":
    "The indexer proxy could not be found.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_ITEM":
    "The indexer resolved a different item; refusing to submit.",
  "error.reason.ACQUISITION_INDEXER_RESOLVED_DIFFERENT_PAGE":
    "The indexer resolved a different page; refusing to submit.",
  "error.reason.ACQUISITION_INDEXER_ROUTING_UNAVAILABLE":
    "Indexer routing is unavailable.",
  "error.reason.ACQUISITION_INDEXER_SETTINGS_STALE":
    "Indexer settings changed during validation; reload and try again.",
  "error.reason.ACQUISITION_INDEXER_UPDATE_EMPTY":
    "At least one indexer config field must be provided.",
  "error.reason.ACQUISITION_MAGNET_REQUIRES_TORRENT_PROTOCOL":
    "A magnet requires the torrent protocol.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_ACCEPTED_RECEIPT_INTENT":
    "Lifecycle Search dispatch requires an accepted receipt intent.",
  "error.reason.ACQUISITION_LIFECYCLE_SEARCH_DISPATCH_REQUIRES_PREALLOCATED_JOB_RUN_ID":
    "Lifecycle Search dispatch requires a preallocated job run id.",
  "error.reason.ACQUISITION_MATCHED_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "Matched title was not found.",
  "error.reason.ACQUISITION_MATCHING_EPISODES_PAUSED_ALREADY_DOWNLOADING":
    "The matching episodes are paused or already downloading. Resume paused acquisition or wait for the download to finish.",
  "error.reason.ACQUISITION_NO_ROUTABLE_DOWNLOAD_CLIENT":
    "No enabled compatible download client is allowed by routing.",
  "error.reason.ACQUISITION_NZBGET_JOB_ID_INVALID":
    "The NZBGet job ID is not valid.",
  "error.reason.ACQUISITION_NZBGET_KEEP_HISTORY_DISABLED":
    "NZBGet's KeepHistory setting is 0, so finished downloads are removed before Scryer can import them. Set KeepHistory to at least 1 in NZBGet.",
  "error.reason.ACQUISITION_NZBGET_METHOD_UNAVAILABLE":
    "NZBGet does not support this request signature.",
  "error.reason.ACQUISITION_NZBGET_QUEUE_ID_INVALID":
    "The NZBGet queue ID is not valid.",
  "error.reason.ACQUISITION_NZBGET_VERSION_UNSUPPORTED":
    "This NZBGet version is too old. Scryer needs NZBGet 12.0 or newer.",
  "error.reason.ACQUISITION_NZB_ARTIFACT_TOO_LARGE":
    "The resolved NZB artifact exceeds the size limit.",
  "error.reason.ACQUISITION_NZB_COMPRESSION_UNSUPPORTED":
    "NZB download payload is a file; only plain, gzip, zlib or zstd NZBs can be staged.",
  "error.reason.ACQUISITION_NZB_DECOMPRESSION_FAILED":
    "The compressed NZB payload could not be decompressed.",
  "error.reason.ACQUISITION_NZB_PAYLOAD_NOT_XML":
    "NZB download payload did not look like xml.",
  "error.reason.ACQUISITION_NZB_ROOT_INVALID":
    "NZB download payload root element must be <nzb>.",
  "error.reason.ACQUISITION_NZB_TEXT_DECODE_FAILED":
    "NZB XML text decode failed.",
  "error.reason.ACQUISITION_NZB_TRAILING_CONTENT":
    "NZB download payload contains content outside its root element.",
  "error.reason.ACQUISITION_NZB_XML_INVALID":
    "NZB download payload was not valid xml: unexpected end of file.",
  "error.reason.ACQUISITION_OUTPUT_FILENAME_INVALID":
    "The output name is not a plain file name.",
  "error.reason.ACQUISITION_PASSWORD_RETRY_INPUT_REQUIRED":
    "Job ID and replacement password are required.",
  "error.reason.ACQUISITION_PAUSED_CONTENT_COVERED_RELEASE":
    "Acquisition is paused for content covered by this release. Resume it before searching.",
  "error.reason.ACQUISITION_PAUSED_WHILE_SEARCH_WAITING":
    "Acquisition was paused while this search was waiting. Resume it before searching.",
  "error.reason.ACQUISITION_PROWLARR_AUTH_FAILED":
    "Prowlarr rejected the configured credentials.",
  "error.reason.ACQUISITION_PROWLARR_CONFIG_INVALID":
    "The Prowlarr configuration is invalid.",
  "error.reason.ACQUISITION_PROWLARR_PARENT_SEARCH_UNSUPPORTED":
    "Prowlarr parent configs are management-only; search through synced child indexers.",
  "error.reason.ACQUISITION_PROWLARR_VERSION_UNSUPPORTED":
    "This Prowlarr version is not supported. Upgrade Prowlarr to 2.0 or newer.",
  "error.reason.ACQUISITION_PROXY_CONFIG_NOT_FOUND":
    "The proxy config could not be found.",
  "error.reason.ACQUISITION_PROXY_REPOSITORY_UNAVAILABLE":
    "Download client is assigned a proxy but the proxy repository is not wired.",
  "error.reason.ACQUISITION_RECOVERY_SEARCH_JOB_NOT_FOUND":
    "Recovery search job was not found.",
  "error.reason.ACQUISITION_RELEASE_DOWNLOAD_URL_INVALID":
    "Release download URL is invalid.",
  "error.reason.ACQUISITION_RELEASE_FLAG_UNSUPPORTED":
    "Unsupported release flag.",
  "error.reason.ACQUISITION_RELEASE_NAME_SOURCE_REQUIRED_INVALID":
    "Release name and source are required and must be bounded.",
  "error.reason.ACQUISITION_RELEASE_PROTOCOL_REQUIRED":
    "A selected client requires a release protocol.",
  "error.reason.ACQUISITION_RELEASE_SIZE_OUT_OF_RANGE":
    "Release size must not be negative.",
  "error.reason.ACQUISITION_RELEASE_URL_FLAG_LIST_EXCEEDS_INPUT_LIMIT":
    "Release URL or flag list exceeds the input limit.",
  "error.reason.ACQUISITION_RELEASE_URL_INVALID":
    "Release URL must use HTTP, HTTPS, or a valid magnet.",
  "error.reason.ACQUISITION_REPLACEMENT_PASSWORD_REQUIRED":
    "Replacement password is required.",
  "error.reason.ACQUISITION_RESOLVED_NZB_INVALID":
    "Resolved invalid NZB bytes.",
  "error.reason.ACQUISITION_ROUTED_DOWNLOAD_CLIENT_NOT_FOUND":
    "The routed download client could not be found.",
  "error.reason.ACQUISITION_SABNZBD_CREDENTIALS_REQUIRED":
    "SABnzbd requires an API key or username/password.",
  "error.reason.ACQUISITION_SCOPE_NOT_FOUND":
    "This wanted item could not be found. Refresh the page.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_DISABLED": "Search actor is disabled.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_NO_LONGER_EXISTS":
    "Search actor no longer exists.",
  "error.reason.ACQUISITION_SEARCH_ACTOR_UNAVAILABLE":
    "Search actor is unavailable.",
  "error.reason.ACQUISITION_SEARCH_FACET_INVALID":
    "Invalid saved search facet.",
  "error.reason.ACQUISITION_SEARCH_FACET_REQUIRED": "Search facet is required.",
  "error.reason.ACQUISITION_SEARCH_FACET_UNSUPPORTED":
    "Unsupported search facet.",
  "error.reason.ACQUISITION_SEARCH_RUNNING":
    "An acquisition search is already running.",
  "error.reason.ACQUISITION_SEARCH_VERSION_UNSUPPORTED":
    "Unsupported saved search version.",
  "error.reason.ACQUISITION_SEASON_EPISODE_INVALID":
    "Season and episode must include numeric values.",
  "error.reason.ACQUISITION_SEASON_EPISODE_REQUIRED":
    "Season and episode are required.",
  "error.reason.ACQUISITION_SEASON_INVALID": "Season must be a whole number.",
  "error.reason.ACQUISITION_SEASON_PACK_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE_EXTERNAL_IDS":
    "Season pack search subject has no searchable title or external IDs.",
  "error.reason.ACQUISITION_SEASON_VALUE_INVALID": "Invalid season value.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NAME_CONFLICT":
    "A seeding profile with this name already exists.",
  "error.reason.ACQUISITION_SEEDING_PROFILE_NOT_FOUND":
    "The seeding profile could not be found.",
  "error.reason.ACQUISITION_SELECTED_LIBRARY_UNAVAILABLE_INCOMPATIBLE_ENDPOINT":
    "The selected library is unavailable or incompatible with this endpoint.",
  "error.reason.ACQUISITION_SELECTED_SEASON_NO_LONGER_MATCHES_TITLE":
    "The selected season no longer matches this title. Refresh the title and try again.",
  "error.reason.ACQUISITION_SERIES_MOVIE_SEARCH_SUBJECT_NO_SEARCHABLE_TITLE":
    "Series movie search subject has no searchable title.",
  "error.reason.ACQUISITION_STAGED_PAYLOAD_TOO_LARGE":
    "The payload exceeds the staging size limit.",
  "error.reason.ACQUISITION_TITLE_BEING_MOVED_SEARCH_UNAVAILABLE":
    "This title is being moved. Search is available when the move finishes.",
  "error.reason.ACQUISITION_TITLE_NOT_FOUND": "Title was not found.",
  "error.reason.ACQUISITION_TITLE_NO_LONGER_EXISTS_NOT_FOUND":
    "The selected title was not found.",
  "error.reason.ACQUISITION_TITLE_NO_NAME_EXTERNAL_IDS":
    "Title has no name or external IDs.",
  "error.reason.ACQUISITION_TRANSPORT_PROXY_INVALID":
    "The assigned transport proxy configuration is invalid.",
  "error.reason.ACQUISITION_WANTED_ITEM_NOT_FOUND":
    "Wanted item was not found.",
  "error.reason.ACQUISITION_WANTED_KIND_INVALID": "Invalid saved wanted kind.",
  "error.reason.ACQUISITION_WEAVER_JOB_IDENTITY_INVALID":
    "Invalid Weaver job identity.",
  "error.reason.ACQUISITION_WEAVER_JOB_ID_INVALID": "Invalid Weaver job id.",
  "error.reason.ACQUISITION_WEAVER_VERSION_UNSUPPORTED":
    "This Weaver is too old for torrents. Update Weaver to use it for torrents.",
  "error.reason.API_KEY_API_KEYS_RESTRICTED_USERS_WHO_MANAGE_SYSTEM_SETTINGS":
    "API keys are restricted to users who manage system settings.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATIONS_INVALID":
    "Development API key declarations must have unique lookup IDs.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_DECLARATION_INVALID":
    "Invalid development API key declaration.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_COLLIDES_USER_MANAGED_KEY":
    "Development API key lookup ID collides with a user-managed key.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_LOOKUP_ID_DIFFERENT_SECRET":
    "Development API key lookup ID has a different secret.",
  "error.reason.API_KEY_DEVELOPMENT_API_KEY_OWNER_DOES_NOT_EXIST":
    "Development API key owner does not exist.",
  "error.reason.API_KEY_ENVIRONMENT_SEEDED_API_KEYS_MANAGED_SCRYER_DEV_API_KEYS":
    "Environment-seeded API keys are managed by SCRYER_DEV_API_KEYS.",
  "error.reason.API_KEY_EXPIRED_REVOKED": "API key is expired or revoked.",
  "error.reason.API_KEY_LABEL_CONTROL_CHARACTER":
    "API key label must not contain control characters.",
  "error.reason.API_KEY_LABEL_REQUIRED": "API key label is required.",
  "error.reason.API_KEY_LABEL_TOO_LONG":
    "API key label must not exceed 120 characters.",
  "error.reason.API_KEY_OWNER_DISABLED": "API key owner is disabled.",
  "error.reason.API_KEY_OWNER_NO_LONGER_EXISTS":
    "API key owner no longer exists.",
  "error.reason.API_KEY_VALUE_INVALID": "Invalid API key.",
  "error.reason.APPLICATION_UPGRADE_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "The application update notice is not available.",
  "error.reason.APPLICATION_UPGRADE_BACKUP_ALREADY_EXISTS":
    "Refusing to overwrite an existing application backup.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedTag does not match the current application update notice.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDTAG_REQUIRED":
    "ExpectedTag must not be empty.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_DOES_NOT_MATCH_CURRENT_APPLICATION_UPDATE_NOTICE":
    "ExpectedVersion does not match the current application update notice.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_INVALID":
    "ExpectedVersion must be strictly newer than the running version.",
  "error.reason.APPLICATION_UPGRADE_EXPECTEDVERSION_REQUIRED":
    "ExpectedVersion must not be empty.",
  "error.reason.APPLICATION_UPGRADE_INSTALLATION_UNAVAILABLE":
    "Application upgrade installation is not eligible.",
  "error.reason.APPLICATION_UPGRADE_INSTALLER_DIGEST_INVALID":
    "Invalid installer digest.",
  "error.reason.APPLICATION_UPGRADE_INSUFFICIENT_FREE_SPACE_APPLICATION_UPGRADE":
    "There is not enough free space for the application upgrade.",
  "error.reason.APPLICATION_UPGRADE_JOB_ALREADY_RUNNING":
    "An application upgrade job is already running.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_PHASE_UNSUPPORTED":
    "The application upgrade journal records an unsupported phase.",
  "error.reason.APPLICATION_UPGRADE_JOURNAL_SCHEMA_UNSUPPORTED":
    "The application upgrade journal uses an unsupported schema.",
  "error.reason.APPLICATION_UPGRADE_NO_APPLICATION_UPDATE_NOTICE_UNAVAILABLE":
    "No application update notice is available.",
  "error.reason.APPLICATION_UPGRADE_RUNNING_EXECUTABLE_NO_PARENT_DIRECTORY":
    "Running executable has no parent directory.",
  "error.reason.APPLICATION_UPGRADE_RUN_NOT_FOUND":
    "Application upgrade run was not found.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_TAG_DOES_NOT_MATCH_EXPECTEDTAG":
    "Upgrade manifest tag does not match expectedTag.",
  "error.reason.APPLICATION_UPGRADE_UPGRADE_MANIFEST_VERSION_DOES_NOT_MATCH_EXPECTEDVERSION":
    "Upgrade manifest version does not match expectedVersion.",
  "error.reason.AUTHORIZATION_ACTION_PERMISSION_DENIED":
    "You do not have permission to perform this action.",
  "error.reason.AUTHORIZATION_LIBRARY_ACCESS_DENIED":
    "You do not have access to this library.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_CANNOT_REPLACE_EXISTING_MEDIA":
    "Additional-file queueing cannot replace existing media.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_DOES_NOT_SUPPORT_COLLECTION_SCOPES_YET":
    "Additional-file queueing does not support collection scopes yet.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_REQUIRES_TITLE_EPISODE_SCOPE":
    "Additional-file queueing requires a title or episode scope.",
  "error.reason.CATALOG_ADDITIONAL_FILE_QUEUEING_SUPPORTS_ONLY_TITLE_SINGLE_EPISODE_SCOPES":
    "Additional-file queueing supports only title and single-episode scopes.",
  "error.reason.CATALOG_ADDITIONAL_FILE_TITLE_QUEUEING_SUPPORTS_ONLY_MOVIE_TITLES":
    "Additional-file title queueing supports only movie titles.",
  "error.reason.CATALOG_BEST_RELEASE_SEARCH_UNSUPPORTED":
    "Best-release search is not supported for collection scopes.",
  "error.reason.CATALOG_BLOCKLIST_ENTRY_NOT_FOUND":
    "Blocklist entry was not found.",
  "error.reason.CATALOG_CHANGING_TITLE_FACET_UNSUPPORTED":
    "Changing a title facet is not supported because titles cannot move between libraries.",
  "error.reason.CATALOG_COLLECTION_FIELD_REQUIRED":
    "At least one collection field must be provided.",
  "error.reason.CATALOG_COLLECTION_INDEX_REQUIRED":
    "Collection index is required.",
  "error.reason.CATALOG_COLLECTION_NOT_FOUND": "Collection was not found.",
  "error.reason.CATALOG_COLLECTION_TYPE_REQUIRED":
    "Collection type is required.",
  "error.reason.CATALOG_COLLECTION_TYPE_UNKNOWN": "Unknown collection type.",
  "error.reason.CATALOG_CONFIGURED_QUALITY_PROFILE_MISSING_CATALOG":
    "A configured quality profile is missing from the catalog.",
  "error.reason.CATALOG_DELETE_PREVIEW_CONFIRMATION_REQUIRED_BEFORE_DELETING_FILES_DISK":
    "Delete preview confirmation is required before deleting files on disk.",
  "error.reason.CATALOG_DOWNLOAD_ALREADY_QUEUED_TITLE":
    "A download is already queued for this title.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DISABLED":
    "The selected download client is disabled.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_DOES_NOT_EXIST":
    "The selected download client does not exist.",
  "error.reason.CATALOG_DOWNLOAD_CLIENT_UNAVAILABLE":
    "Selected download client is not eligible.",
  "error.reason.CATALOG_EPISODE_FIELD_REQUIRED":
    "At least one episode field must be provided.",
  "error.reason.CATALOG_EPISODE_MISSING_EPISODE_NUMBER":
    "Episode is missing episode number.",
  "error.reason.CATALOG_EPISODE_MISSING_SEASON_NUMBER":
    "Episode is missing season number.",
  "error.reason.CATALOG_EPISODE_NOT_FOUND": "Episode was not found.",
  "error.reason.CATALOG_EPISODE_SEARCHES_REQUIRE_SEASON":
    "Episode searches require a season.",
  "error.reason.CATALOG_EPISODE_TYPE_REQUIRED": "Episode type is required.",
  "error.reason.CATALOG_EPISODE_TYPE_UNKNOWN": "Unknown episode type.",
  "error.reason.CATALOG_EXISTING_DOWNLOAD_NO_LONGER_SAFE_REPLACE":
    "The existing download is no longer safe to replace.",
  "error.reason.CATALOG_ID_ALREADY_ASSIGNED_TITLE":
    "This external id is already assigned to another title.",
  "error.reason.CATALOG_INDEXER_UNKNOWN":
    "One of the selected indexers is unknown.",
  "error.reason.CATALOG_INTERACTIVE_RELEASE_SEARCH_NOT_FOUND":
    "Interactive release search was not found.",
  "error.reason.CATALOG_LIBRARY_NOT_FOUND": "Library was not found.",
  "error.reason.CATALOG_LISTED_BOTH_ADD_REMOVE":
    "A tag is listed both to add and to remove; choose one.",
  "error.reason.CATALOG_MAGNET_LINK_NO_FILE_DOWNLOAD":
    "This release is a magnet link and has no file to download.",
  "error.reason.CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING":
    "A deletion is already running for this media file.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_FOUND": "Media file was not found.",
  "error.reason.CATALOG_MEDIA_FILE_NOT_LINKED_TO_EPISODE":
    "This file does not hold that episode.",
  "error.reason.CATALOG_METADATA_LANGUAGE_INVALID":
    "Metadata language must be one of eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces, or rus.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_INVALID":
    "Minimum availability must be one of announced, in_cinemas or released.",
  "error.reason.CATALOG_MINIMUM_AVAILABILITY_ONLY_VALID_MOVIE_TITLES":
    "Minimum availability is only valid for movie titles.",
  "error.reason.CATALOG_MOST_RELEASES_DOWNLOADED_ONCE":
    "At most 50 releases can be downloaded at once.",
  "error.reason.CATALOG_MOVIE_ENTITY_NOT_FOUND": "Movie entity was not found.",
  "error.reason.CATALOG_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG returned no metadata for this movie.",
  "error.reason.CATALOG_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Movie searches cannot include season or episode.",
  "error.reason.CATALOG_MOVIE_TITLE_DOES_NOT_CANONICAL_FOLDER_PATH":
    "Movie title does not have a canonical folder path.",
  "error.reason.CATALOG_NOT_DEFINED_TAG":
    "This is not a defined tag; an administrator has to add it in Settings before it can be applied.",
  "error.reason.CATALOG_NO_QUALITY_PROFILE_NOT_CONFIGURED":
    "No quality profile is configured; choose a global, category, library, or title profile.",
  "error.reason.CATALOG_NO_USABLE_DOWNLOAD_SOURCE":
    "This release has no usable download source.",
  "error.reason.CATALOG_PENDING_RENAME_REFERS_MISSING_TITLE_TAG":
    "A pending rename refers to a title tag that no longer exists.",
  "error.reason.CATALOG_PRIMARY_MOVIE_FILE_ONLY_SET_MOVIE_TITLES_SERIES_MOVIE_FILES_EPISODE_FILES":
    "Primary movie file can only be set for movie titles, series movie files, or episode files.",
  "error.reason.CATALOG_PROVIDE_EXACTLY_ONE_TITLE_ID_QUERY":
    "Provide exactly one of title id or query.",
  "error.reason.CATALOG_RELEASE_DOWNLOAD_REQUIRED":
    "Select at least one release to download.",
  "error.reason.CATALOG_RELEASE_NO_LONGER_SEARCH_NOT_FOUND":
    "This release is no longer in the search results. Run the search again.",
  "error.reason.CATALOG_RELEASE_NO_PROTOCOL": "Release has no protocol.",
  "error.reason.CATALOG_RELEASE_NO_USABLE_DOWNLOAD_SOURCE":
    "Release has no usable download source.",
  "error.reason.CATALOG_RELEASE_SIZE_DOES_NOT_MATCH_SIGNED_CANDIDATE":
    "Release size does not match the signed candidate.",
  "error.reason.CATALOG_ROOTFOLDERID_MUST_REFERENCE_ROOT_TITLE_LIBRARY":
    "RootFolderId must reference a root on the title library.",
  "error.reason.CATALOG_ROOT_REQUIRED":
    "Title library must have at least one root folder.",
  "error.reason.CATALOG_SEARCH_QUERY_REQUIRED": "Search query is required.",
  "error.reason.CATALOG_SELECTED_FILE_OUTSIDE_TITLE_S_CANONICAL_MOVIE_FOLDER":
    "Selected file is outside the title's canonical movie folder.",
  "error.reason.CATALOG_SELECTED_RELEASE_FILES_EXCEED_64_MIB_DOWNLOAD_BUNDLE_LIMIT":
    "Selected release files exceed the 64 MiB download bundle limit.",
  "error.reason.CATALOG_SERIES_MOVIE_DOES_NOT_BELONG_TITLE":
    "Series movie does not belong to title.",
  "error.reason.CATALOG_SERIES_MOVIE_LINK_NOT_FOUND":
    "Series movie link was not found.",
  "error.reason.CATALOG_SERIES_MOVIE_NOT_FOUND": "Series movie was not found.",
  "error.reason.CATALOG_SERIES_MOVIE_REQUIRED":
    "At least one series movie must be provided.",
  "error.reason.CATALOG_SERIES_MOVIE_SEARCHES_CANNOT_INCLUDE_SEASON_EPISODE":
    "Series movie searches cannot include season or episode.",
  "error.reason.CATALOG_SMG_ID_OUT_OF_RANGE":
    "The SMG ID must be a positive number.",
  "error.reason.CATALOG_SMG_NO_SERIES_NOT_FOUND":
    "SMG has no series for this title.",
  "error.reason.CATALOG_SNAPSHOT_JSON_COLUMN_INVALID": "Invalid snapshot JSON.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_MISSING_AMBIGUOUS":
    "Snapshot title is missing or ambiguous.",
  "error.reason.CATALOG_SNAPSHOT_TITLE_NO_LONGER_EXISTS":
    "Snapshot title no longer exists.",
  "error.reason.CATALOG_TAG_ADD_REMOVE_REQUIRED":
    "At least one tag to add or remove must be provided.",
  "error.reason.CATALOG_TITLES_NO_SERIES_METADATA":
    "Titles of this type have no series metadata.",
  "error.reason.CATALOG_TITLE_CARRY_MOST_TAGS":
    "A title can carry at most 50 tags; this change would leave it with more.",
  "error.reason.CATALOG_TITLE_FACET_UNSUPPORTED": "Unsupported title facet.",
  "error.reason.CATALOG_TITLE_FIELD_REQUIRED":
    "At least one title field must be provided.",
  "error.reason.CATALOG_TITLE_IDENTITY_REQUIRED":
    "A title identity is required.",
  "error.reason.CATALOG_TITLE_NAME_REQUIRED": "Title name is required.",
  "error.reason.CATALOG_TITLE_REQUIRED": "At least one title must be provided.",
  "error.reason.CATALOG_TITLE_TAG_CHANGED_WHILE_RENAME_PENDING":
    "A title tag changed while its rename was pending.",
  "error.reason.CATALOG_TOO_MANY_CONCURRENT_INTERACTIVE_SEARCHES":
    "Too many concurrent interactive searches.",
  "error.reason.CATALOG_TVDB_ID_INVALID": "The TVDB ID must be a number.",
  "error.reason.CONFIGURATION_CANDIDATE_EXPECTED_STATES_REQUIRED":
    "A candidate transition must name the states it expects.",
  "error.reason.CONFIGURATION_LIFECYCLE_ATTEMPT_RESULT_REQUIRED":
    "A lifecycle action step finish must carry an attempt result.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_ALREADY_ACTIVE":
    "Lifecycle rule already has an active candidate for title.",
  "error.reason.CONFIGURATION_LIFECYCLE_CANDIDATE_PAGE_TOO_LARGE":
    "Lifecycle sequence progress accepts at most 100 candidates per page.",
  "error.reason.CONFIGURATION_LIFECYCLE_DISPATCH_STATE_INVALID":
    "A generic lifecycle job dispatch must begin in dispatching state.",
  "error.reason.CONFIGURATION_LIFECYCLE_FAILED_STEP_ID_REQUIRED":
    "Failed lifecycle sequence marker lacks its failed step id.",
  "error.reason.CONFIGURATION_LIFECYCLE_JOB_RUN_ID_REQUIRED":
    "Accepted lifecycle job receipts require a real job run id.",
  "error.reason.CONFIGURATION_LIFECYCLE_MEMBERSHIP_TERMINAL":
    "Lifecycle sequence membership is terminal until a confirmed no-match.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_EXPECTED_STATES_REQUIRED":
    "A lifecycle job receipt transition must name expected states.",
  "error.reason.CONFIGURATION_LIFECYCLE_RECEIPT_PAGE_TOO_LARGE":
    "Lifecycle sequence receipt projection accepts at most 700 steps.",
  "error.reason.CONFIGURATION_LIFECYCLE_RETRY_ATTEMPT_NOT_ADVANCED":
    "A retried lifecycle action step must advance its attempt.",
  "error.reason.CONFIGURATION_LIFECYCLE_RULE_HAS_HISTORY":
    "This lifecycle rule has action history; disable it instead.",
  "error.reason.CONFIGURATION_LIFECYCLE_SEQUENCE_IDENTITY_MISMATCH":
    "Lifecycle action step does not match its persisted sequence identity.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_ATTEMPT_INVALID":
    "A lifecycle action step claim must start a non-negative running attempt.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_PREFIX_MISMATCH":
    "Failed lifecycle sequence marker does not preserve its step prefix.",
  "error.reason.CONFIGURATION_LIFECYCLE_STEP_TARGET_INVALID":
    "A lifecycle action step claim has an invalid target identity.",
  "error.reason.CONFIGURATION_LIFECYCLE_SUCCESS_EVIDENCE_INCOMPLETE":
    "Successful lifecycle sequence marker lacks complete step evidence.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_EVIDENCE_MISMATCH":
    "Lifecycle terminal marker does not match persisted step evidence.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STATE_MISMATCH":
    "Lifecycle sequence terminal marker and candidate terminal state disagree.",
  "error.reason.CONFIGURATION_LIFECYCLE_TERMINAL_STEP_IDS_INVALID":
    "Lifecycle sequence terminal marker has invalid expected step ids.",
  "error.reason.CONFIGURATION_PLUGIN_NOT_INSTALLED":
    "Plugin is no longer installed.",
  "error.reason.CONFIGURATION_PLUGIN_SETTINGS_PLUGIN_REQUIRED":
    "Plugin settings require an installed plugin.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_REPLACEMENT_SCOPE_REQUIRED":
    "Scope is required to replace quality profiles.",
  "error.reason.CONFIGURATION_QUALITY_PROFILE_SCOPE_REQUIRED":
    "Scope is required to list quality profiles.",
  "error.reason.CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE":
    "Copied rule sets must be ordinary user rules.",
  "error.reason.CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH":
    "Rule set is not owned by the requested pack.",
  "error.reason.CONFIGURATION_SETTING_DELETE_IDENTITY_REQUIRED":
    "A setting scope and key are required to delete a setting override.",
  "error.reason.CONFIGURATION_SETTING_KEY_AMBIGUOUS":
    "This setting key exists in more than one category.",
  "error.reason.CONFIGURATION_SETTING_READ_IDENTITY_REQUIRED":
    "A setting scope and key are required to read a setting.",
  "error.reason.CONFIGURATION_SETTING_UPDATE_IDENTITY_REQUIRED":
    "A setting scope and key are required to update a setting.",
  "error.reason.CONFIGURATION_SETTING_VALUE_EMPTY":
    "Setting value cannot be empty.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "The subtitle provider config could not be found.",
  "error.reason.CONFIGURATION_SUBTITLE_PROVIDER_UPDATE_EMPTY":
    "At least one subtitle provider config field must be provided.",
  "error.reason.CONFIGURATION_UNKNOWN_SETTING_KEY": "Unknown setting key.",
  "error.reason.DATASTORE_BACKUP_BLOB_BASE64_INVALID":
    "Backup blob payload is invalid base64.",
  "error.reason.DATASTORE_BACKUP_BLOB_BYTES_MISSING":
    "Backup blob payload is missing base64 bytes.",
  "error.reason.DATASTORE_BACKUP_BYTEA_UNSUPPORTED":
    "Backup row contains an unsupported PostgreSQL bytea value.",
  "error.reason.DATASTORE_BACKUP_FOREIGN_KEY_INVALID":
    "Restored database failed foreign key validation.",
  "error.reason.DATASTORE_BACKUP_INTEGER_OUT_OF_RANGE":
    "Backup row contains an integer outside SQLite i64 range.",
  "error.reason.DATASTORE_BACKUP_NUMBER_UNSUPPORTED":
    "Backup row contains an unsupported numeric value.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_MISSING":
    "The backup row is missing a required column.",
  "error.reason.DATASTORE_BACKUP_REQUIRED_COLUMN_NULL":
    "The backup row contains null in a required column.",
  "error.reason.DATASTORE_BACKUP_ROW_IMPORT_FAILED":
    "Failed to import backup row for.",
  "error.reason.DATASTORE_BACKUP_ROW_INVALID": "Invalid backup row for.",
  "error.reason.DATASTORE_BACKUP_ROW_NOT_OBJECT":
    "The backup row must be an object.",
  "error.reason.DATASTORE_BACKUP_ROW_UNREADABLE": "Failed to read backup row.",
  "error.reason.DATASTORE_BACKUP_TABLE_MISSING":
    "Backup table payload missing for.",
  "error.reason.DATASTORE_BACKUP_TABLE_SET_MISMATCH":
    "The backup table set does not match the current restore catalog.",
  "error.reason.DATASTORE_BACKUP_TIMESTAMP_BLANK":
    "The backup row contains a blank required timestamp.",
  "error.reason.DATASTORE_DATABASE_MIGRATION_CHECK_FAILED":
    "Database migration check failed; pending migrations.",
  "error.reason.DATASTORE_DIRECTORY_RESTORE_ENGINE_UNSUPPORTED":
    "Prepared backup directory restore is only supported for PostgreSQL.",
  "error.reason.DATASTORE_PASSWORD_FILE_EMPTY":
    "SCRYER_DB_PASSWORD_FILE did not contain a password.",
  "error.reason.DATASTORE_PASSWORD_FILE_UNREADABLE":
    "Failed to read SCRYER_DB_PASSWORD_FILE.",
  "error.reason.DATASTORE_POSTGRES_DATABASE_REQUIRED":
    "PostgreSQL datastore URL must include a database name.",
  "error.reason.DATASTORE_POSTGRES_HOST_REQUIRED":
    "PostgreSQL datastore URL must include a host.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_INVALID":
    "Failed to set PostgreSQL password on datastore URL.",
  "error.reason.DATASTORE_POSTGRES_PASSWORD_REQUIRED":
    "PostgreSQL datastore requires SCRYER_DB_PASSWORD, SCRYER_DB_PASSWORD_FILE, or a URL password.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_REQUIRED":
    "PostgreSQL datastore URL must include an explicit sslmode.",
  "error.reason.DATASTORE_POSTGRES_SSLMODE_UNSUPPORTED":
    "The PostgreSQL SSL mode is not supported.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_INVALID":
    "Failed to set PostgreSQL username on datastore URL.",
  "error.reason.DATASTORE_POSTGRES_USERNAME_REQUIRED":
    "PostgreSQL datastore requires SCRYER_DB_USER or a URL username.",
  "error.reason.DATASTORE_RESTORED_EVENT_INVALID":
    "Failed to encode restored domain event payload.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_COMPACTION_FAILED":
    "Failed to compact restored release explanation.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_INVALID":
    "Failed to encode restored release explanation.",
  "error.reason.DATASTORE_RESTORED_EXPLANATION_NULL":
    "Present restored release explanation encoded as null.",
  "error.reason.DATASTORE_RESTORED_JSON_INVALID":
    "The restored value contains invalid JSON.",
  "error.reason.DATASTORE_RESTORED_REQUIRED_VALUE_NULL":
    "A required restored value is null.",
  "error.reason.DATASTORE_RESTORED_TABLE_ROW_COUNT_MISMATCH":
    "The restored table row count does not match the backup.",
  "error.reason.DATASTORE_URL_INVALID": "Invalid SCRYER_DB_URL.",
  "error.reason.DATASTORE_URL_SCHEME_UNSUPPORTED":
    "The datastore URL must use SQLite or PostgreSQL.",
  "error.reason.DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED":
    "A discovery context change type is not supported.",
  "error.reason.DISCOVERY_HOME_HERO_NOT_FOUND":
    "Discovery home hero was not found.",
  "error.reason.DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT":
    "The discovery incremental reload resolves to more than 250 changed subjects, above the SMG limit.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON":
    "A pending discovery change has invalid previous subject JSON.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON":
    "A pending discovery change has invalid raw subject JSON.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON":
    "A pending discovery change is missing its raw subject JSON.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY":
    "A pending discovery change is missing its subject key.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY":
    "A pending discovery rematch is missing its previous subject key.",
  "error.reason.DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY":
    "A pending discovery removal is missing its subject key.",
  "error.reason.DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Invalid download client config JSON.",
  "error.reason.DOWNLOAD_PATH_MAPPING_DOWNLOAD_CLIENT_CONFIG_JSON_INVALID":
    "Invalid download client config JSON.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_INVALID":
    "The saved remote path mappings are not valid.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_DUPLICATES_EXISTING_REMOTE_PATH_ROOT":
    "A remote path mapping line repeats a remote path that is already mapped.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_INVALID":
    "Each remote path mapping line must use the REMOTE => LOCAL format.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_LOCAL_PATH_INVALID":
    "A remote path mapping's local path must be absolute.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_END_WHITESPACE":
    "A remote path mapping's remote path cannot end with whitespace.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REMOTE_PATH_CANNOT_START_WHITESPACE":
    "A remote path mapping's remote path cannot start with whitespace.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_LOCAL_PATH":
    "A remote path mapping line is missing its local path.",
  "error.reason.DOWNLOAD_PATH_MAPPING_REMOTE_PATH_MAPPINGS_LINE_REQUIRES_REMOTE_PATH":
    "A remote path mapping line is missing its remote path.",
  "error.reason.EVENTS_ACTIVE_PLUGIN_INSTALL_PROGRESS_NOT_FOUND":
    "This plugin has no installation in progress.",
  "error.reason.EVENTS_EPISODE_NOT_FOUND": "Episode was not found.",
  "error.reason.EVENTS_LIBRARY_ACCESS_DENIED":
    "You do not have access to this library.",
  "error.reason.EXTERNAL_ACCOUNT_IDENTITY_MISMATCH":
    "External account is already linked to a different provider identity.",
  "error.reason.EXTERNAL_ACCOUNT_LINKED_ELSEWHERE":
    "This account is already linked to another user.",
  "error.reason.EXTERNAL_IMPORT_API_VERSION_EXPECTED_ONE_UNSUPPORTED":
    "The external application's API version is not supported.",
  "error.reason.EXTERNAL_IMPORT_COULD_NOT_DETERMINE_VERSION":
    "Could not determine the version of the external application.",
  "error.reason.EXTERNAL_IMPORT_DID_NOT_REPORT_API_VERSION":
    "The external application did not report an API version.",
  "error.reason.EXTERNAL_IMPORT_INVALID_HOST":
    "The source URL has an invalid host.",
  "error.reason.EXTERNAL_IMPORT_SESSION_GONE":
    "The import session no longer exists. Connect again.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_APPLICATION_MISMATCH":
    "The source URL belongs to a different application.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_INVALID":
    "The source URL is invalid.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_URL_QUERY_OR_FRAGMENT":
    "The source URL must not include a query string or fragment.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNREACHABLE":
    "Could not reach the source application. Check the URL and that it is running.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNAUTHORIZED":
    "The source application rejected the API key.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RATE_LIMITED":
    "Too many requests to the source application. Try again shortly.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_ENDPOINT_MISSING":
    "The source application does not offer the expected API. Check the URL and its base path.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_UNEXPECTED_RESPONSE":
    "The source application returned a response Scryer could not read.",
  "error.reason.EXTERNAL_IMPORT_SOURCE_RESPONSE_TOO_LARGE":
    "The source application returned more data than Scryer accepts.",
  "error.reason.RULE_IMPORT_INVALID_REQUEST":
    "This rule import request is not valid.",
  "error.reason.RULE_IMPORT_REQUEST_CHANGED":
    "This import was already started with a different source. Start a new import.",
  "error.reason.RULE_IMPORT_NOT_OWNED":
    "This rule import does not exist or belongs to another user.",
  "error.reason.RULE_IMPORT_QUEUE_FULL":
    "Too many rule imports are running. Wait for one to finish.",
  "error.reason.RULE_IMPORT_API_KEY_REQUIRED":
    "An API key is required for this source.",
  "error.reason.RULE_IMPORT_TRANSLATOR_UNAVAILABLE":
    "Scryer cannot convert rules from this source yet.",
  "error.reason.RULE_IMPORT_FETCH_FAILED":
    "Could not read the rules from the source application.",
  "error.reason.RULE_IMPORT_TOO_MANY_ITEMS":
    "The source has more rules than one import accepts.",
  "error.reason.RULE_IMPORT_INTERRUPTED":
    "The rule import was interrupted before it finished.",
  "error.reason.RULE_IMPORT_ALREADY_EXISTS":
    "A rule with this name already exists, so it was skipped.",
  "error.reason.RULE_IMPORT_ITEM_FAILED": "This rule could not be imported.",
  "error.reason.RULE_IMPORT_PROFILES_UNAVAILABLE":
    "Some quality profiles could not be read from the source.",
  "error.reason.RULE_IMPORT_TOO_MANY_PROFILE_SOURCES":
    "The source refers to more connected applications than one import reads.",
  "error.reason.RULE_IMPORT_FORMAT_UNTRANSLATABLE":
    "This custom format uses conditions Scryer cannot convert, so no rule was saved.",
  "error.reason.RULE_IMPORT_FORMAT_UNREADABLE":
    "This custom format could not be read, so no rule was saved.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_UNMATCHED":
    "Quality profiles score this format differently and Scryer cannot match some of them to one Scryer quality profile. The rule scores 0 until you review it.",
  "error.reason.RULE_IMPORT_PLAN_FAILED":
    "Scryer could not prepare the import from its own settings. No rules were saved.",
  "error.reason.RULE_IMPORT_PROFILE_SCORES_APPLIED":
    "The score follows the Scryer quality profile with the same name.",
  "error.reason.RULE_IMPORT_FORMAT_UNSCORED":
    "Every quality profile scores this format 0, so the rule scores 0.",
  "error.reason.RULE_IMPORT_GROUP_UNTRANSLATABLE":
    "This rule group could not be translated, so it was saved as a starter rule to finish by hand.",
  "error.reason.MAINTAINERR_IMPORT_JSON_TOO_LARGE":
    "Maintainerr returned more data than one import reads.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_JSON_INVALID":
    "Maintainerr's rule groups could not be read.",
  "error.reason.MAINTAINERR_IMPORT_CONSTANTS_JSON_INVALID":
    "Maintainerr's rule catalogue could not be read.",
  "error.reason.MAINTAINERR_IMPORT_GROUPS_TOO_MANY":
    "Maintainerr holds more rule groups than one import accepts.",
  "error.reason.MAINTAINERR_IMPORT_PROFILES_JSON_INVALID":
    "The Sonarr or Radarr quality profiles Maintainerr returned could not be read.",
  "error.reason.EXTERNAL_IMPORT_VERSION_EXPECTED_MAJOR_NEWER_UNSUPPORTED":
    "This version of the external application is not supported; a newer major version is required.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_CLAIM_LIBRARY_ROOT_TITLE_FOLDER":
    "Cannot claim a library root as a title folder.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_COMPARE_FOLDER_FOLDER_OWNED_TITLE":
    "Cannot compare the folder with a folder owned by another title.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_FOLDER_OWNED_ANOTHER_TITLE":
    "Cannot inspect a folder owned by another title.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_INSPECT_TITLE_FOLDER":
    "Cannot inspect the title folder.",
  "error.reason.FOLDER_OWNERSHIP_CANNOT_RESOLVE_TITLE_FOLDER":
    "Cannot resolve the title folder.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_ALREADY_OWNED_TITLE":
    "The folder is already owned by another title.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_NOT_TITLE_BOUNDARY":
    "The title's recorded folder is a library root, not a title folder; correct the title's folder first.",
  "error.reason.FOLDER_OWNERSHIP_FOLDER_OVERLAPS_FOLDER_OWNED_TITLE":
    "The folder overlaps a folder owned by another title.",
  "error.reason.FOLDER_OWNERSHIP_PATH_OUTSIDE_LIBRARY_ROOT":
    "Cannot claim a title folder outside its library roots.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_DESTINATION_OVERLAPS_ANOTHER_TITLE_S_OWNED_FOLDER":
    "Recycle restore destination overlaps another title's owned folder; recycled files were preserved.",
  "error.reason.FOLDER_OWNERSHIP_RECYCLE_RESTORE_PATH_OUTSIDE_TITLE_S_CURRENT_OWNED_FOLDER":
    "Recycle restore path is outside the title's current owned folder; resolve the folder change before restoring.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_ALREADY_OWNS_ANOTHER_FOLDER":
    "This title already owns another folder.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_CHANGED":
    "The title's folder changed while this was being saved. Reload and try again.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_INVALID":
    "Title folder must be an absolute path without parent traversal.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_NO_EXISTING_ANCESTOR":
    "The drive or volume of the title folder is missing.",
  "error.missingDriveNamed":
    "Title folder {{titleFolder}} cannot be reached: drive or volume {{missingDrive}} is missing.",
  "error.downloadClientFolderUnreachableNamed":
    "The folder {{folder}} in the download client's settings cannot be used. Check that it is the full path of an existing folder that Scryer can access.",
  "error.weaverVersionUnsupportedNamed":
    "Torrents need Weaver {{requiredVersion}} or newer; this Weaver reports version {{reportedVersion}}.",
  "error.unprovenLinkLeftBehindNamed":
    "A link made at the destination could not be proven to be the source and could not be removed, so it is still at {{leftBehindPath}}. The source was preserved; check that path before trying again.",
  "error.reason.FOLDER_OWNERSHIP_TITLE_FOLDER_PATH_REQUIRED":
    "Title folder path is required.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_EMPTY":
    "A configured media root is empty.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_NOT_DIRECTORY":
    "A configured media root is not a directory.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_SYMLINK":
    "A configured media root is a symlink.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNAVAILABLE":
    "A configured media root is unavailable.",
  "error.reason.FS_SAFETY_CONFIGURED_MEDIA_ROOT_UNREADABLE":
    "A configured media root is unreadable.",
  "error.reason.HTTP_API_EXPLORER_DISABLED": "API explorer is disabled.",
  "error.reason.HTTP_API_EXPLORER_MODE_DUPLICATE":
    "Duplicate API explorer access mode.",
  "error.reason.HTTP_API_EXPLORER_MODE_INVALID":
    "Invalid API explorer access mode.",
  "error.reason.HTTP_API_EXPLORER_SESSION_CHANGED":
    "API explorer session changed.",
  "error.reason.HTTP_API_EXPLORER_WEB_SESSION_REQUIRED":
    "API explorer requires a web session.",
  "error.reason.HTTP_AUTHORIZATION_HEADER_INVALID":
    "Invalid authorization header.",
  "error.reason.HTTP_BACKUP_BUNDLE_NOT_FOUND":
    "The backup bundle could not be found.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_INVALID":
    "Backup download authorization is invalid.",
  "error.reason.HTTP_BACKUP_DOWNLOAD_AUTHORIZATION_REQUIRED":
    "Backup download authorization is required.",
  "error.reason.HTTP_BACKUP_FILENAME_INVALID": "Invalid backup filename.",
  "error.reason.HTTP_BACKUP_METADATA_NOT_FOUND":
    "The backup metadata could not be found.",
  "error.reason.HTTP_BACKUP_TICKET_QUERY_FORBIDDEN":
    "Backup download ticket query is not accepted.",
  "error.reason.HTTP_RELEASE_DOWNLOAD_REQUEST_INVALID":
    "Invalid release download request.",
  "error.reason.IDENTITY_ADMINISTRATOR_BOOTSTRAP_SEED_STALE":
    "Default administrator seed changed during bootstrap.",
  "error.reason.IDENTITY_API_KEY_NOT_ENVIRONMENT_MANAGED":
    "An API key with this lookup ID is not environment-managed.",
  "error.reason.IDENTITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Authentication session was invalidated.",
  "error.reason.IDENTITY_EMBY_ACCOUNT_DISABLED": "Emby account is disabled.",
  "error.reason.IDENTITY_EMBY_API_KEY_LIST_ACCESS_DENIED":
    "Emby administrator cannot list API keys.",
  "error.reason.IDENTITY_EMBY_AVATAR_ID_INVALID":
    "Invalid Emby avatar identifier.",
  "error.reason.IDENTITY_EMBY_BASE_URL_INVALID": "Emby base URL is invalid.",
  "error.reason.IDENTITY_EMBY_BASE_URL_PATH_FORBIDDEN":
    "Emby base URL cannot contain path segments.",
  "error.reason.IDENTITY_EMBY_BASE_URL_UNSAFE":
    "Emby base URL must be an absolute HTTP(S) URL without credentials, query, or fragment.",
  "error.reason.IDENTITY_EMBY_CONNECT_CREDENTIALS_INVALID":
    "Invalid Emby Connect credentials.",
  "error.reason.IDENTITY_EMBY_CONNECT_SERVER_ACCESS_DENIED":
    "Emby Connect account cannot access the configured server.",
  "error.reason.IDENTITY_EMBY_CONNECT_SIGN_IN_FAILED":
    "Emby Connect sign-in failed.",
  "error.reason.IDENTITY_EMBY_CREDENTIALS_INVALID": "Invalid Emby credentials.",
  "error.reason.IDENTITY_EMBY_CREDENTIAL_INVALID":
    "Emby credential is invalid.",
  "error.reason.IDENTITY_EMBY_ENDPOINT_URL_INVALID":
    "Emby endpoint URL is invalid.",
  "error.reason.IDENTITY_EMBY_LOCAL_ADMINISTRATOR_REQUIRED":
    "Emby account must be a local administrator.",
  "error.reason.IDENTITY_EMBY_SERVER_IDENTITY_MISMATCH":
    "Emby server identity does not match the saved connection.",
  "error.reason.IDENTITY_EMBY_SERVER_NOT_RECOGNIZED":
    "The supplied URL is not an Emby server.",
  "error.reason.IDENTITY_EMBY_USER_LIST_ACCESS_DENIED":
    "Emby API key is invalid or cannot list users.",
  "error.reason.IDENTITY_EMBY_USER_VERIFICATION_FAILED":
    "Emby user verification failed.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_IDENTITY_REQUIRED":
    "External account identity must be present when claiming.",
  "error.reason.IDENTITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "The external account could not be found.",
  "error.reason.IDENTITY_JELLYFIN_ADMINISTRATOR_REQUIRED":
    "Jellyfin account must be an administrator to create a Scryer API key.",
  "error.reason.IDENTITY_JELLYFIN_ADMIN_CREDENTIALS_INVALID":
    "Invalid Jellyfin admin credentials.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_LIST_ACCESS_DENIED":
    "Jellyfin admin token cannot list API keys.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_UNAVAILABLE":
    "Jellyfin API key is unavailable.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_URL_INVALID":
    "Jellyfin API key URL is invalid.",
  "error.reason.IDENTITY_JELLYFIN_API_KEY_USER_LIST_ACCESS_DENIED":
    "Jellyfin API key is invalid or does not have user-list access.",
  "error.reason.IDENTITY_JELLYFIN_AUTHENTICATION_URL_INVALID":
    "Jellyfin authentication URL is invalid.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_INVALID":
    "Jellyfin base URL is invalid.",
  "error.reason.IDENTITY_JELLYFIN_BASE_URL_QUERY_FRAGMENT_FORBIDDEN":
    "Jellyfin connection base URL must not include a query or fragment.",
  "error.reason.IDENTITY_JELLYFIN_CREDENTIALS_INVALID":
    "Invalid Jellyfin credentials.",
  "error.reason.IDENTITY_JELLYFIN_SERVER_NOT_RECOGNIZED":
    "The supplied URL did not identify itself as a Jellyfin server.",
  "error.reason.IDENTITY_JELLYFIN_SYSTEM_INFO_URL_INVALID":
    "Jellyfin system info URL is invalid.",
  "error.reason.IDENTITY_JELLYFIN_USERS_URL_INVALID":
    "Jellyfin users URL is invalid.",
  "error.reason.IDENTITY_JELLYFIN_USER_ID_INVALID":
    "Jellyfin user ID is invalid.",
  "error.reason.IDENTITY_JELLYFIN_USER_LIST_ACCESS_DENIED":
    "Jellyfin API key is invalid or cannot list users.",
  "error.reason.IDENTITY_JELLYFIN_USER_URL_INVALID":
    "Jellyfin user URL is invalid.",
  "error.reason.IDENTITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin user verification failed.",
  "error.reason.IDENTITY_LAST_SIGN_IN_METHOD_REQUIRED":
    "Cannot remove the last available sign-in method.",
  "error.reason.IDENTITY_LOGIN_VERIFICATION_CHALLENGE_NOT_FOUND":
    "The login verification challenge could not be found.",
  "error.reason.IDENTITY_MEDIA_SERVER_BASE_URL_INVALID":
    "Media server base URL is invalid.",
  "error.reason.IDENTITY_MEDIA_SERVER_REFRESH_API_KEY_REQUIRED":
    "Media server refresh requires an API key.",
  "error.reason.IDENTITY_MEDIA_SERVER_SCAN_API_KEY_REQUIRED":
    "Media server catalog scan requires an API key.",
  "error.reason.IDENTITY_MEDIA_SERVER_SIGNAL_USER_ID_REQUIRED":
    "A media-server signal read needs a provider user id.",
  "error.reason.IDENTITY_OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth client is disabled or unavailable.",
  "error.reason.IDENTITY_OAUTH_GRANT_NOT_FOUND":
    "The OAuth grant could not be found.",
  "error.reason.IDENTITY_PASSKEY_DELETION_SESSION_STALE":
    "Passkey deletion session is no longer current.",
  "error.reason.IDENTITY_PASSKEY_ENROLLMENT_SESSION_STALE":
    "Passkey enrollment session is no longer current.",
  "error.reason.IDENTITY_PASSWORD_CHANGE_NOT_REQUIRED":
    "Password change is no longer required.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_INVALID": "Invalid Plex auth token.",
  "error.reason.IDENTITY_PLEX_AUTH_TOKEN_REQUIRED":
    "Plex auth token is required.",
  "error.reason.IDENTITY_PLEX_REFRESH_SERVER_REQUIRED":
    "Plex refresh requires a selected server.",
  "error.reason.IDENTITY_PLEX_SCAN_SERVER_REQUIRED":
    "Plex catalog scan requires a selected server.",
  "error.reason.IDENTITY_PLEX_SERVER_ACCESS_DENIED":
    "Plex account does not have access to the configured server.",
  "error.reason.IDENTITY_PLEX_USER_LIST_ACCESS_DENIED":
    "Plex token is invalid or cannot list users.",
  "error.reason.IDENTITY_RECOVERY_CODE_SESSION_STALE":
    "Recovery-code replacement session is no longer current.",
  "error.reason.IDENTITY_TOTP_CHALLENGE_NOT_FOUND":
    "The TOTP challenge could not be found.",
  "error.reason.IDENTITY_TOTP_CREDENTIAL_NOT_FOUND":
    "The TOTP credential could not be found.",
  "error.reason.IDENTITY_TOTP_DISABLEMENT_SESSION_STALE":
    "TOTP disablement session is no longer current.",
  "error.reason.IDENTITY_TOTP_ENROLLMENT_SESSION_STALE":
    "TOTP enrollment session is no longer current.",
  "error.reason.IDENTITY_USER_NOT_FOUND": "The user could not be found.",
  "error.reason.IDENTITY_USER_UI_SETTINGS_NOT_FOUND":
    "The user UI settings could not be found.",
  "error.reason.IDENTITY_WEBAUTHN_CHALLENGE_NOT_FOUND":
    "The WebAuthn challenge could not be found.",
  "error.reason.IDENTITY_WEBAUTHN_CREDENTIAL_NOT_FOUND":
    "The WebAuthn credential could not be found.",
  "error.reason.IMPORT_ACTIVE_IMPORT_STREAM_NOT_FOUND":
    "Active import stream was not found.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_DIRECTORY_DEPTH_LIMIT_EXCEEDED":
    "Archive discovery directory or depth limit exceeded.",
  "error.reason.IMPORT_ARCHIVE_DISCOVERY_ENTRY_LIMIT_EXCEEDED":
    "Archive discovery entry limit exceeded.",
  "error.reason.IMPORT_ARCHIVE_ENTRY_ESCAPES_EXTRACTION_DIRECTORY":
    "Archive entry escapes extraction directory.",
  "error.reason.ARCHIVE_EXTRACTION_IN_PROGRESS":
    "The download's archives are being extracted; the import waits for them.",
  "error.reason.ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED":
    "The download's extraction folder holds something Scryer did not create for it; it is left in place. Clear it, then retry the import.",
  "error.reason.ARCHIVE_EXTRACTION_WAITING":
    "An earlier extraction of the download's archives failed; the next attempt is not due yet.",
  "error.reason.ARCHIVE_EXTRACTION_FAILED":
    "The download's archives failed to extract; the import tries again later.",
  "error.reason.ARCHIVE_EXTRACTION_TIMED_OUT":
    "Extracting the download's archives took too long; the import tries again later.",
  "error.reason.ARCHIVE_EXTRACTION_BLOCKED":
    "The download's archives failed to extract on every attempt; retry the import to try again.",
  "error.reason.ARCHIVE_EXTRACTION_HELD":
    "The download's archive extraction was blocked earlier; retry the import to try again.",
  "error.reason.BLOCKLIST_IMPORT_NOT_AN_UPGRADE":
    "Downloaded, but the file was no better than the one already in the library. Blocked on every indexer so it is not downloaded again.",
  "error.reason.IMPORT_ARCHIVE_EXTRACTION_REQUIRES_RESOLVED_IMPORT_DESTINATION_BEFORE_STAGING_OUTPUT":
    "Archive extraction requires a resolved import destination before staging output.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_ARCHIVES_NESTED_MORE_LEVELS_DEEP":
    "The archive holds archives nested more than 2 levels deep.",
  "error.reason.IMPORT_ARCHIVE_HOLDS_MORE_NESTED_ARCHIVES":
    "The archive holds more than 16 nested archives.",
  "error.reason.IMPORT_ARCHIVE_MATCHED_TITLE_BUT_EXTRACTED_WORKSPACE_COULD_NOT_MOVED_WITHOUT_COPYING":
    "The archive matched a title, but its extracted files could not be moved to the title's destination without copying.",
  "error.reason.IMPORT_ARCHIVE_OUTPUT_DIRECTORY_NOT_INSIDE_STAGING_WORKSPACE":
    "The archive output directory is not inside the staging workspace.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_EXTRACTION":
    "The archive plugin does not support extracting this archive format.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_OUTPUT_NOT_REGULAR_FILE":
    "Archive plugin manifest output is not a regular file.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_MANIFEST_SIZE_MISMATCH":
    "The archive plugin's manifest lists a different size for an extracted file.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_SYMLINK":
    "Archive plugin output contains a symlink.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_DIRECTORIES":
    "Archive plugin output contains too many directories.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_ENTRIES":
    "Archive plugin output contains too many entries.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_CONTAINS_TOO_MANY_FILES":
    "Archive plugin output contains too many files.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_EXCEEDS_BYTES":
    "The archive plugin's output exceeds the 2 TiB limit.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_NOT_REGULAR_FILE":
    "Archive plugin output is not a regular file.",
  "error.reason.IMPORT_ARCHIVE_PLUGIN_OUTPUT_TOO_LARGE":
    "Archive plugin output is too large.",
  "error.reason.IMPORT_ARCHIVE_REEXTRACTION_FAILED":
    "The archive matched a title but could not be extracted again under the title's destination.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_LIES_INSIDE_OWN_EXTRACTION_OUTPUT":
    "The archive source lies inside its own extraction output.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_ESCAPES_SOURCE_DIRECTORY":
    "Archive source metadata escapes its source directory.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_EXCEEDS_ENTRY_LIMIT":
    "Archive source metadata exceeds entry limit.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_METADATA_MUST_IDENTIFY_REGULAR_FILE":
    "Archive source metadata must identify a regular file.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_NOT_REGULAR_DIRECTORY":
    "Archive source is not a regular directory.",
  "error.reason.IMPORT_ARCHIVE_SOURCE_SYMLINK_FORBIDDEN":
    "Archive source must not be a symlink.",
  "error.reason.IMPORT_ARCHIVE_STAGING_OUTPUT_DIRECTORY_NOT_EMPTY":
    "The archive staging output directory is not empty.",
  "error.reason.IMPORT_ARR_SOURCE_WARMUP_RESULT_NOT_FOUND":
    "The Sonarr or Radarr import check results are no longer available. Start the check again.",
  "error.reason.IMPORT_CHANGED_WHILE_RETRY_REQUESTED":
    "The import changed while retry was requested; refresh its history.",
  "error.reason.IMPORT_CLEANUP_ATTRIBUTION_MISSING":
    "The recorded cleanup has no valid routing attribution.",
  "error.reason.IMPORT_CLEANUP_LOCATOR_REUSED_IDENTITY_AMBIGUOUS":
    "Cleanup locator is reused or identity is ambiguous.",
  "error.reason.IMPORT_CLEANUP_STATE_INVALID":
    "The recorded cleanup state is invalid.",
  "error.reason.IMPORT_CLEANUP_TARGET_IS_OUTPUT_ROOT":
    "Refusing to delete the download client's output root.",
  "error.reason.IMPORT_CLEANUP_TARGET_OVERLAPS_LIBRARY_ROOT":
    "Refusing to delete the download client payload because it overlaps a configured library root.",
  "error.reason.IMPORT_CLIENT_DOES_NOT_REPORT_COMPLETED_DOWNLOAD":
    "The client does not report a completed download; import retry cannot restart a failed or active download.",
  "error.reason.IMPORT_CLIENT_JOB_ID_NOW_BELONGS_DIFFERENT_DOWNLOAD":
    "The client job ID now belongs to a different download; use manual import for the retained files.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_NOT_REGULAR_FILE":
    "Client-reported subtitle is not a regular file.",
  "error.reason.IMPORT_CLIENT_REPORTED_SUBTITLE_REPARSE_POINT":
    "Client-reported subtitle is a reparse point.",
  "error.reason.IMPORT_CLIENT_RETURNED_DIFFERENT_DOWNLOAD_IDENTITY":
    "The client returned a different download identity; refresh and retry.",
  "error.reason.IMPORT_COMPLETED_DOWNLOAD_NOT_OBSERVED_YET":
    "The completed download has not been observed yet; release again once it has.",
  "error.reason.IMPORT_COMPLETED_SOURCE_NO_TRUSTWORTHY_DOWNLOAD_IDENTITY":
    "The completed source has no trustworthy download identity; use manual import.",
  "error.reason.IMPORT_COPY_KEPT_SOURCE_GONE":
    "The copy was kept at its destination because the source no longer holds the file.",
  "error.reason.IMPORT_DESTINATION_ALIAS_UNKNOWN":
    "Could not tell whether the existing destination is the source file itself. Nothing was removed. If a kept path is shown, the source is there instead of at its own name.",
  "error.reason.IMPORT_DESTINATION_CONTENT_DIFFERS":
    "A file this import did not place already holds the destination name, and its content differs from the source's. Both files were kept.",
  "error.reason.IMPORT_DESTINATION_IS_SOURCE":
    "The existing destination is the source file itself, so removing the source would remove the only copy. Nothing was removed.",
  "error.reason.IMPORT_DESTINATION_OCCUPIED":
    "A file this import did not place is already at the destination. Nothing there was replaced.",
  "error.reason.IMPORT_DISC_IMPORT_TARGETS_INVALID":
    "Disc import targets must exactly match its explicit episode mappings.",
  "error.reason.IMPORT_DISC_SELECTION_CANNOT_INCLUDE_SEPARATE_EPISODE_SERIES_MOVIE_TARGET":
    "Disc selection cannot include a separate episode or series-movie target.",
  "error.reason.IMPORT_DISC_SELECTION_MAPPING_LIMIT_EXCEEDED_INVALID":
    "Invalid disc selection or mapping limit exceeded.",
  "error.reason.IMPORT_DISC_TITLES_REQUIRE_DISTINCT_EXPLICIT_SINGLE_EPISODE_MAPPINGS":
    "Disc titles require distinct, explicit single-episode mappings.",
  "error.reason.IMPORT_DISK_FULL":
    "There is not enough disk space to import the file.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED":
    "This download is already being imported.",
  "error.reason.IMPORT_DOWNLOAD_ALREADY_SETTLED":
    "The download is already settled; refresh its history.",
  "error.reason.IMPORT_DOWNLOAD_AWAITING_IMPORT_RETRY_RECONCILIATION":
    "This download is awaiting import retry reconciliation.",
  "error.reason.IMPORT_DOWNLOAD_BUSY_IMPORT_CHANGED":
    "The download is busy or the import changed; refresh and retry.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_COMPLETED_DOWNLOAD_NOT_FOUND":
    "The download client's completed download is unavailable for payload cleanup.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_CONFIGURATION_NO_LONGER_MATCHES_SOURCE":
    "The download client configuration no longer matches this source; use manual import.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_NOT_FOUND":
    "Download client was not found.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PATH_MAPPING_UNUSABLE_LOCAL_ROOT":
    "Download client path mapping has an unusable local root.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_CHECKPOINT_NOT_DIRECTORY":
    "The download client payload cleanup checkpoint is not a directory.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_CLEANUP_REQUIRES_CONFIGURED_CLIENT_ID":
    "Download client payload cleanup requires a configured client id.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_INVALID":
    "Download client payload path must be absolute.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_NOT_FILE_DIRECTORY_SYMLINK":
    "The download client payload path is not a file, directory, or symlink.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_OUTSIDE_OUTPUT_ROOT":
    "The download client payload path is outside the client's output root.",
  "error.reason.IMPORT_DOWNLOAD_CLIENT_PAYLOAD_PATH_TRAVERSES_SYMLINK":
    "The download client payload path passes through a symlink.",
  "error.reason.IMPORT_DOWNLOAD_FAILED":
    "The download failed; retry the download before importing.",
  "error.reason.IMPORT_DOWNLOAD_HOLDS_MORE_ARCHIVE_SETS":
    "The download holds more than 256 archive sets.",
  "error.reason.IMPORT_DOWNLOAD_NO_STABLE_IDENTITY_YET":
    "This download has no stable identity yet; its sources stay held.",
  "error.reason.IMPORT_DOWNLOAD_NO_TITLE_AUTHORIZE_RELEASE_AGAINST":
    "An import of this download has no title to authorize its release against.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_NO_LONGER_REAL_DIRECTORY":
    "The download payload directory is no longer a real directory.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_DIRECTORY_TOO_MANY_ENTRIES_INVENTORY_SAFELY":
    "The download payload directory has too many entries to inventory safely.",
  "error.reason.IMPORT_DOWNLOAD_PAYLOAD_INVENTORY_ENTRY_NOT_SAFE_RELATIVE_PATH":
    "A download payload inventory entry is not a safe relative path.",
  "error.reason.IMPORT_DOWNLOAD_STATE_UNAVAILABLE":
    "The client's current download state could not be established; try again when its history is available.",
  "error.reason.IMPORT_DOWNLOAD_STILL_BEING_IMPORTED":
    "This download is still being imported; release its sources once that finishes.",
  "error.reason.IMPORT_DO_NOT_ACCESS_ANY_LIBRARIES":
    "You do not have access to any libraries.",
  "error.reason.IMPORT_EPISODE_LOOKUP_FAILED":
    "The episode could not be loaded.",
  "error.reason.IMPORT_EPISODE_NOT_FOUND": "The episode was not found.",
  "error.reason.IMPORT_EPISODIC_DISCS_REQUIRE_PLAYBACK_TITLE_MAPPINGS":
    "Episodic discs require playback-title mappings; movie discs cannot map episodes.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_DEDUPKEY_DUPLICATED":
    "The external import setup lists the same entry more than once.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_INSTANCEID_DUPLICATED":
    "Duplicate external import setup instanceId.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_CANNOT_EMPTY":
    "External import setup secret draft cannot be empty; clear the draft instead.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_OUT_OF_RANGE":
    "An external import setup secret is too long.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_REQUIRED":
    "An external import setup secret cannot be empty.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST":
    "The external import setup supports at most 500 overrides of each kind.",
  "error.reason.IMPORT_EXTERNAL_IMPORT_SETUP_SECRET_DRAFT_SUPPORTS_MOST_INSTANCE_API_KEYS":
    "The external import setup supports at most 25 instance API keys.",
  "error.reason.IMPORT_EXTRACTED_ARCHIVE_WORKSPACE_UNAVAILABLE":
    "Extracted archive workspace is not accessible.",
  "error.reason.IMPORT_FILE_NOT_FOUND": "The source file was not found.",
  "error.reason.IMPORT_FILE_PAYLOAD_CHANGED_SINCE_IMPORT":
    "File payload changed since import; retaining source and client entry.",
  "error.reason.IMPORT_FILE_PAYLOAD_CLEANUP_REQUIRES_DURABLE_JOB_OWNERSHIP":
    "File payload cleanup requires durable job ownership.",
  "error.reason.IMPORT_FILE_PAYLOAD_OWNERSHIP_UNVERIFIED":
    "File payload ownership is unverified; retaining source and client entry.",
  "error.reason.IMPORT_GRAB_DOWNLOAD_CAME_COULD_NOT_RESOLVED":
    "The grab this download came from could not be resolved; release again once it can.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_FILENAME_STEM":
    "Imported video has no filename stem.",
  "error.reason.IMPORT_IMPORTED_VIDEO_NO_PARENT_DIRECTORY":
    "Imported video has no parent directory.",
  "error.reason.IMPORT_INSUFFICIENT_DISK_ALLOWANCE_SCENE_SUBTITLES":
    "Insufficient disk allowance for scene subtitles; workspace preserved.",
  "error.reason.IMPORT_IO_FAILED": "The filesystem operation failed.",
  "error.reason.IMPORT_LIBRARY_ACCESS_DENIED":
    "You do not have access to this library.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_IDS_INVALID":
    "Manual import candidate ids must be unique.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_ID_REQUIRED":
    "Manual import candidate id is required.",
  "error.reason.IMPORT_MANUAL_IMPORT_CANDIDATE_REQUIRED":
    "At least one manual import candidate is required.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_DOES_NOT_BELONG_TITLE":
    "A manual import episode target does not belong to this title.",
  "error.reason.IMPORT_MANUAL_IMPORT_EPISODE_TARGET_UNAVAILABLE":
    "Manual import episode target is unavailable.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_INVALID":
    "Manual import file must have a file name.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Manual import file is outside the trusted source root.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_PATH_OUTSIDE_TRUSTED_SOURCE_ROOT":
    "Manual import file path is outside the trusted source root.",
  "error.reason.IMPORT_MANUAL_IMPORT_FILE_UNAVAILABLE":
    "Manual import file is not accessible.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_CANNOT_INCLUDE_BOTH_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "A manual import mapping can target an episode or a linked movie, not both.",
  "error.reason.IMPORT_MANUAL_IMPORT_MAPPING_REQUIRES_EPISODE_ID_SERIES_MOVIE_LINK_ID":
    "A manual import mapping must target an episode or a linked movie.",
  "error.reason.IMPORT_MANUAL_IMPORT_PATH_UNAVAILABLE":
    "Manual import path is not accessible.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_ACTOR_NO_LONGER_EXISTS":
    "Manual import request actor no longer exists.",
  "error.reason.IMPORT_MANUAL_IMPORT_REQUEST_MISSING_ACTOR":
    "Manual import request is missing an actor.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_DOES_NOT_BELONG_TITLE":
    "A manual import series movie target does not belong to this title.",
  "error.reason.IMPORT_MANUAL_IMPORT_SERIES_MOVIE_TARGET_UNAVAILABLE":
    "Manual import series movie target is unavailable.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_CONFLICTING_CANONICAL_DOWNLOAD_IDENTITY":
    "Manual import source has a conflicting canonical download identity.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_NOT_FILE":
    "Manual import source is not a file.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_NOT_FILE_DIRECTORY":
    "Manual import source root is not a file or directory.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_REQUIRED":
    "Manual import source root is required.",
  "error.reason.IMPORT_MANUAL_IMPORT_SOURCE_ROOT_UNAVAILABLE":
    "Manual import source root is not accessible.",
  "error.reason.IMPORT_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Manual import title does not match the Scryer submission that grabbed this download.",
  "error.reason.IMPORT_MANUAL_TITLE_OUTSIDE_DURABLE_SCRYER_SUBMISSION_TITLE":
    "The manually chosen title is not the title this download was submitted for.",
  "error.reason.IMPORT_MAPPED_DISC_EPISODE_NO_LONGER_BELONGS_IMPORT_TITLE":
    "A mapped disc episode no longer belongs to the import title.",
  "error.reason.IMPORT_MEDIA_FILE_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Media file changed before import metadata was published.",
  "error.reason.IMPORT_MEDIA_FILE_NOT_FOUND": "Media file was not found.",
  "error.reason.IMPORT_MEDIA_ROOT_REQUIRED":
    "Cannot safely upgrade this file because no configured media root could be resolved.",
  "error.reason.IMPORT_MULTIPLE_SCENE_SUBTITLES_MAP_SAME_DESTINATION":
    "Multiple scene subtitles map to the same destination; sources preserved.",
  "error.reason.IMPORT_NEWER_IMPORT_ATTEMPT_OWNS_DOWNLOAD":
    "A newer import attempt owns this download; refresh its history.",
  "error.reason.IMPORT_NOT_HOLDING_SOURCES":
    "This import is not holding its sources.",
  "error.reason.IMPORT_NO_COMPLETED_IMPORT_ATTEMPT_UNAVAILABLE":
    "No completed import attempt is available to retry; use manual import.",
  "error.reason.IMPORT_NZBGET_CLEANUP_IDENTITY_CHANGED":
    "NZBGet cleanup identity changed.",
  "error.reason.IMPORT_NZBGET_HISTORY_REMOVAL_WOULD_DELETE_RETAINED_UNVERIFIED_DATA":
    "NZBGet history removal would delete retained or unverified data.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PARENT_UNAVAILABLE":
    "NZBGet native deletion parent is unavailable.",
  "error.reason.IMPORT_NZBGET_NATIVE_DELETION_PATH_UNVERIFIED":
    "NZBGet native deletion path is unverified.",
  "error.reason.IMPORT_NZBGET_TERMINAL_CLEANUP_METADATA_NOT_FOUND":
    "The NZBGet cleanup details for this download are no longer available.",
  "error.reason.IMPORT_PATH_OUTSIDE_LIBRARY_ROOT":
    "Refusing to upgrade because the old file is outside the current media roots; keep the old root configured until existing files are moved, replaced, or deleted.",
  "error.reason.IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED":
    "Payload directory ownership is unverified; refusing shared-directory deletion.",
  "error.reason.IMPORT_PAYLOAD_OVERLAPS_RECYCLE_ROOT":
    "Payload overlaps a recycle root.",
  "error.reason.IMPORT_PAYLOAD_PATH_UNSAFE":
    "Download client payload path must not be a filesystem root or contain traversal.",
  "error.reason.IMPORT_PERMISSION_DENIED":
    "The filesystem denied access to the import.",
  "error.reason.IMPORT_PROWLARR_WARMUP_RESULT_NOT_FOUND":
    "The Prowlarr import check results are no longer available. Start the check again.",
  "error.reason.IMPORT_RECORD_CONFLICTS_COMPLETED_SOURCE_IDENTITY":
    "The import record conflicts with its completed source identity; use manual import.",
  "error.reason.IMPORT_RECYCLE_BIN_CONFIG_REQUIRED":
    "Refusing to upgrade because no recycle bin settings could be resolved for the old file's root.",
  "error.reason.IMPORT_REGULAR_FILE_REQUIRED":
    "Refusing to replace the old file during the upgrade because it is not a regular file.",
  "error.reason.IMPORT_RELEASING_THESE_SOURCES_ALSO_RELEASES_IMPORT_TITLE_MAY_NOT_RESOLVE_IMPORTS":
    "Releasing these sources also releases an import for a title you may not resolve imports for.",
  "error.reason.IMPORT_RESOURCE_NOT_FOUND": "Import was not found.",
  "error.reason.IMPORT_RETRY_ALREADY_RUNNING_AWAITING_RECONCILIATION":
    "This import retry is already running or awaiting reconciliation.",
  "error.reason.IMPORT_RETRY_IMPORT_RECORD_NOT_FOUND":
    "Retry import record was not found.",
  "error.reason.IMPORT_RETRY_LIMIT_REACHED":
    "Automatic import retries stopped: repeated attempts made no progress. Retry the import once the cause is fixed.",
  "error.reason.IMPORT_SAVED_DISC_SELECTION_CHANGED_BEFORE_IMPORT_METADATA_PUBLISHED":
    "Saved disc selection changed before import metadata was published.",
  "error.reason.IMPORT_SCENE_SUBTITLE_AGGREGATE_SIZE_LIMIT_EXCEEDED":
    "Scene subtitle aggregate size limit exceeded; workspace preserved.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DELIVERY_CONTEXT_UNAVAILABLE":
    "Scene subtitle delivery context is unavailable.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DESTINATION_ALREADY_EXISTS_DIFFERENT_CONTENTS":
    "Scene subtitle destination already exists with different contents; source preserved.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_ENTRY_LIMIT_EXCEEDED":
    "Scene subtitle directory entry limit exceeded.",
  "error.reason.IMPORT_SCENE_SUBTITLE_DIRECTORY_NESTING_LIMIT_EXCEEDED":
    "Scene subtitle directory nesting limit exceeded.",
  "error.reason.IMPORT_SCENE_SUBTITLE_FILE_COUNT_LIMIT_EXCEEDED":
    "Scene subtitle file count limit exceeded; workspace preserved.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_LIES_OUTSIDE_OWNED_WORKSPACE_REPARSE_POINT":
    "Scene subtitle handle lies outside its owned workspace or is a reparse point.",
  "error.reason.IMPORT_SCENE_SUBTITLE_HANDLE_PATH_INVALID_UTF_16":
    "Scene subtitle handle path is invalid UTF-16.",
  "error.reason.IMPORT_SCENE_SUBTITLE_LIES_OUTSIDE_OWNED_WORKSPACE":
    "Scene subtitle lies outside its owned workspace.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_BOUNDED_REGULAR_FILE":
    "Scene subtitle is not a bounded regular file.",
  "error.reason.IMPORT_SCENE_SUBTITLE_NOT_REGULAR_FILE":
    "Scene subtitle is not a regular file.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_COMPONENT_INVALID":
    "Invalid scene subtitle path component.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_CONTAINS_SYMLINK":
    "Scene subtitle path contains a symlink.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_INVALID":
    "Invalid scene subtitle path.",
  "error.reason.IMPORT_SCENE_SUBTITLE_PATH_NO_FILENAME":
    "Scene subtitle path has no filename.",
  "error.reason.IMPORT_SCENE_SUBTITLE_SIZE_LIMIT_EXCEEDED":
    "Scene subtitle size limit exceeded.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_REQUIRES_OWNED_ARCHIVE_WORKSPACE":
    "Scene subtitle staging requires an owned archive workspace.",
  "error.reason.IMPORT_SCENE_SUBTITLE_STAGING_WORKSPACE_UNAVAILABLE":
    "Scene subtitle staging workspace is unavailable.",
  "error.reason.IMPORT_SCENE_SUBTITLE_WORKSPACE_IDENTITY_CHANGED":
    "Scene subtitle workspace identity changed.",
  "error.reason.IMPORT_SCHEDULED_SCRIPTS_REQUIRE_SCHEDULE":
    "Scheduled scripts require a schedule.",
  "error.reason.IMPORT_SCRIPT_NOT_FOUND": "Script was not found.",
  "error.reason.IMPORT_SCRIPT_S_TRIGGER_CANNOT_CHANGED_AFTER_CREATED":
    "A script's trigger cannot be changed after it is created.",
  "error.reason.IMPORT_SOURCE_JOB_FAILED": "The source download failed.",
  "error.reason.IMPORT_SOURCE_UNAVAILABLE":
    "The manual import source is unavailable.",
  "error.reason.IMPORT_STATUS_ONLY_FAILED_SKIPPED_IMPORTS_RETRIED":
    "Only failed or skipped imports can be retried.",
  "error.reason.IMPORT_SYMLINK_REFUSED":
    "Refusing to replace the old file during the upgrade because it is a symlink.",
  "error.reason.IMPORT_UNAVAILABLE": "The import is no longer cancellable.",
  "error.reason.IMPORT_UNSAFE_ARCHIVE_ENTRY_PATH": "Unsafe archive entry path.",
  "error.reason.IMPORT_UPGRADE_PREPARATION_FAILED":
    "The existing file was kept because preparing its replacement failed.",
  "error.reason.IMPORT_UPGRADE_RECYCLE_BIN_PATH_UNSAFE":
    "Refusing to upgrade because the recycle bin path is unsafe.",
  "error.reason.INTEGRATION_ACTION_PERMISSION_DENIED":
    "You do not have permission to perform this action.",
  "error.reason.INTEGRATION_API_KEY_APPEARS_MASKED_PLACEHOLDER_ENTER_REAL_KEY":
    "API key appears to be a masked placeholder — enter the real key.",
  "error.reason.INTEGRATION_ASSIGN_INDEXER_TEST_HTTP_3_CONNECT_THROUGH_DESTINATION":
    "Assign an indexer to test HTTP/3 CONNECT through its destination.",
  "error.reason.INTEGRATION_BASE_URL_CREDENTIALS_FORBIDDEN":
    "Base URL must not include embedded credentials.",
  "error.reason.INTEGRATION_BASE_URL_HOST_REQUIRED":
    "Base URL must include a host.",
  "error.reason.INTEGRATION_BASE_URL_INVALID":
    "Base URL must use http or https.",
  "error.reason.INTEGRATION_CHALLENGE_SOLVER_PROXIES_DO_NOT_ACCEPT_USERNAME_PASSWORD":
    "Challenge-solver proxies do not accept a username or password.",
  "error.reason.INTEGRATION_CLIENT_ID_REQUIRED": "Client id is required.",
  "error.reason.INTEGRATION_CLIENT_NAME_REQUIRED":
    "Client name cannot be empty.",
  "error.reason.INTEGRATION_CLIENT_TYPE_REQUIRED": "Client type is required.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_BEING_PROCESSED":
    "This download is already being processed.",
  "error.reason.INTEGRATION_DOWNLOAD_ALREADY_RESOLVED":
    "The download is already resolved; nothing to ignore.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_INVALID":
    "The download client configuration is invalid.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONFIG_NOT_FOUND":
    "Download client config was not found.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_ALL_PROTOCOL_FAMILIES_REQUIRED_INDEXER":
    "The download client does not support every protocol family the indexer requires.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_DOES_NOT_SUPPORT_PASSWORD_RETRIES":
    "This download client does not support password retries.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FIELD_REQUIRED":
    "At least one download client field must be provided.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "Download client item id is required.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_NAME_REQUIRED":
    "Download client name is required.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_TYPE_UNSUPPORTED":
    "This download client type is not supported.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_STATE_IMPORTED_HAND_RIGHT_NOW":
    "This download is not in a state that can be imported by hand right now.",
  "error.reason.INTEGRATION_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "Download submission was not found.",
  "error.reason.INTEGRATION_DOWNLOAD_UNAVAILABLE":
    "Download is no longer available for manual import.",
  "error.reason.INTEGRATION_ENABLE_PROXY_BEFORE_TESTING_OUTBOUND_ROUTE":
    "Enable this proxy before testing its outbound route.",
  "error.reason.INTEGRATION_FIELD_REQUIRED": "A required field is empty.",
  "error.reason.INTEGRATION_HELD_SOURCES_COULD_NOT_SETTLED":
    "Held sources could not be settled.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_ENDPOINT_INVALID":
    "HTTP/3 CONNECT endpoint must be https://host[:port] without a path, query or fragment.",
  "error.reason.INTEGRATION_HTTP_3_CONNECT_REQUIRES_HTTPS_ENDPOINT":
    "HTTP/3 CONNECT requires an https endpoint.",
  "error.reason.INTEGRATION_HTTP_PROXY_BASE_URL_INVALID":
    "HTTP proxy base URL must use http or https.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_ID_REQUIRED":
    "Indexer config id is required.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_INVALID":
    "The indexer configuration is invalid.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_JSON_INVALID":
    "The indexer settings must be a JSON object.",
  "error.reason.INTEGRATION_INDEXER_CONFIG_NOT_FOUND":
    "Indexer config was not found.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_DID_NOT_RETURN_VALID_NEWZNAB_CAPS_DOCUMENT":
    "Indexer connection test did not return a valid Newznab caps document.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_TEST_FAILED":
    "Indexer connection test failed.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_CONNECTION_TEST_FAILED":
    "Download client connection test failed.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_FOLDER_UNREACHABLE":
    "A folder in the download client's settings cannot be used. Check that it is the full path of an existing folder that Scryer can access.",
  "error.reason.INTEGRATION_DOWNLOAD_CLIENT_READ_ONLY_FOLDER_INSIDE_WRITABLE":
    "A read-only folder in the download client's settings lies inside a folder the client may change. Choose folders that do not overlap.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_UNREACHABLE":
    "The indexer could not be reached.",
  "error.reason.INTEGRATION_INDEXER_CONNECTION_URL_REQUIRED":
    "Indexer connection URL is required.",
  "error.reason.INTEGRATION_INDEXER_DOES_NOT_SUPPORT_TORRENTS_SO_SEEDING_PROFILE_CANNOT_ASSIGNED":
    "This indexer does not support torrents, so a seeding profile cannot be assigned to it.",
  "error.reason.INTEGRATION_INDEXER_FIELD_REQUIRED":
    "At least one indexer field must be provided.",
  "error.reason.INTEGRATION_INDEXER_ID_REQUIRED": "Indexer id is required.",
  "error.reason.INTEGRATION_INDEXER_NAME_REQUIRED":
    "Indexer name cannot be empty.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DECLARES_MULTIPLE_CONNECTION_URL_CONFIG_FIELDS":
    "The indexer plugin declares more than one connection URL field.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_DOES_NOT_DECLARE_SUPPORTED_PROTOCOL_FAMILY":
    "The indexer provider does not declare a supported protocol family.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_TYPE_UNSUPPORTED":
    "This indexer provider type is not supported.",
  "error.reason.INTEGRATION_INDEXER_PROVIDER_UNAVAILABLE":
    "Indexer provider is unavailable.",
  "error.reason.INTEGRATION_INDEXER_REQUEST_REJECTED":
    "The indexer rejected the request.",
  "error.reason.INTEGRATION_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Indexer settings changed during validation; reload and test again.",
  "error.reason.INTEGRATION_LIBRARY_ACCESS_DENIED":
    "You do not have access to this library.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CANNOT_SYNCED_DIRECTLY":
    "Managed child indexers cannot be synced directly.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC":
    "Managed child indexers are controlled by their parent sync.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXERS_CONTROLLED_THEIR_PARENT_SYNC_CANNOT_EDITED_DIRECTLY":
    "Managed child indexers are controlled by their parent sync and cannot be edited directly.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_CHILD_KEY":
    "Managed child indexer requires a child key.",
  "error.reason.INTEGRATION_MANAGED_CHILD_INDEXER_REQUIRES_PARENT":
    "Managed child indexer requires a parent.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_CONTAINS_DUPLICATE_CHILD_KEY":
    "The managed child plan lists the same child key more than once.",
  "error.reason.INTEGRATION_MANAGED_CHILD_PLAN_ENTRIES_REQUIRE_CHILD_KEY":
    "Every managed child indexer entry needs a child key.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_NAME":
    "A managed child requires a name.",
  "error.reason.INTEGRATION_MANAGED_CHILD_REQUIRES_PROVIDER_TYPE":
    "A managed child requires a provider type.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_CONTAINS_DUPLICATE_SCOPE":
    "Managed child routing lists the same scope more than once.",
  "error.reason.INTEGRATION_MANAGED_CHILD_ROUTING_SCOPE_UNSUPPORTED":
    "A managed child routing scope is not supported.",
  "error.reason.INTEGRATION_MANAGED_INDEXERS_CANNOT_USE_PROXY":
    "Managed indexers cannot use a proxy; the managing application owns challenge solving.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_CANDIDATE_UNAVAILABLE":
    "Manual import candidate is unavailable.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_FILES_UNAVAILABLE":
    "Manual import files are no longer available.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_OTHER_PICK_QUEUED":
    "Another manual import of this download is already queued or running with other choices. This one was not used: wait for that import to finish, then import again.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_CHANGED":
    "Manual import selection changed; reopen the import dialog.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_TITLE_UNAVAILABLE":
    "Manual import selection title is unavailable.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_SELECTION_UNAVAILABLE":
    "Manual import selection is unavailable; reopen the import dialog.",
  "error.reason.INTEGRATION_MANUAL_IMPORT_TITLE_DOES_NOT_MATCH_SCRYER_SUBMISSION_GRABBED_DOWNLOAD":
    "Manual import title does not match the Scryer submission that grabbed this download.",
  "error.reason.INTEGRATION_MAPPED_DOWNLOAD_CLIENT_NO_LONGER_EXISTS":
    "A mapped download client no longer exists.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_OUT_OF_RANGE":
    "Max queries per minute must be at least 1, or empty for no budget.",
  "error.reason.INTEGRATION_MAX_QUERIES_PER_MINUTE_SET_EACH_MANAGED_INDEXER_NOT_INDEXER_SYNCS_THEM":
    "Max queries per minute is set on each managed indexer, not on the indexer that syncs them.",
  "error.reason.INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED":
    "This indexer's locally configured monthly request limit has been reached.",
  "error.reason.INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED":
    "This indexer's locally configured monthly grab limit has been reached.",
  "error.reason.INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "Monthly indexer usage could not be durably checked; the request was refused.",
  "error.reason.INDEXER_MONTHLY_QUOTA_CONFIGURATION_INVALID":
    "Monthly request and grab limits must be positive whole numbers, or empty for no limit.",
  "error.reason.INDEXER_DAILY_QUOTA_REQUEST_LIMIT_REACHED":
    "This indexer's locally configured daily request limit has been reached.",
  "error.reason.INDEXER_DAILY_QUOTA_GRAB_LIMIT_REACHED":
    "This indexer's locally configured daily grab limit has been reached.",
  "error.reason.INDEXER_DAILY_QUOTA_ACCOUNTING_UNAVAILABLE":
    "Daily indexer usage could not be durably checked; the request was refused.",
  "error.reason.INDEXER_DAILY_QUOTA_CONFIGURATION_INVALID":
    "Daily request and grab limits must be positive whole numbers, or empty for no limit.",
  "error.reason.INTEGRATION_MINIMUM_SEEDERS_FLOOR_CANNOT_NEGATIVE":
    "Minimum seeders floor cannot be negative.",
  "error.reason.INTEGRATION_NOT_DNS_SERVER_ADDRESS":
    "A DNS entry is not a DNS server address; the `DNS` line takes IP addresses.",
  "error.reason.INTEGRATION_NO_INDEXER_MANAGEMENT_CLIENT_AVAILABLE_PROVIDER_TYPE":
    "No indexer management client is available for this provider type.",
  "error.reason.INTEGRATION_NO_INDEXER_PROVIDER_AVAILABLE_PROVIDER_TYPE":
    "No indexer provider is available for this provider type.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNELS_TAKE_PRIVATE_KEY_PASSPHRASE":
    "Only SSH tunnels take a private key passphrase.",
  "error.reason.INTEGRATION_ONLY_SSH_TUNNEL_PROXIES_PIN_HOST_KEY":
    "Only SSH tunnel proxies pin a host key.",
  "error.reason.INTEGRATION_ONLY_TUNNELS_TAKE_PRIVATE_KEY":
    "Only tunnels take a private key.",
  "error.reason.INTEGRATION_PASSWORD_RETRY_REQUIRES_EXACT_DOWNLOAD_CLIENT":
    "Password retry requires an exact download client.",
  "error.reason.INTEGRATION_PLUGIN_RETURNED_INVALID_CONFIG_FIELDS":
    "Plugin returned invalid config fields.",
  "error.reason.INTEGRATION_PRIVATE_KEY_INVALID":
    "Private key must be a PEM block beginning with -----BEGIN and ending with -----.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_DOES_NOT_SUPPORT_MANAGED_CHILD_SYNC":
    "This provider type does not support managed child sync.",
  "error.reason.INTEGRATION_PROVIDER_TYPE_REQUIRED":
    "Provider type cannot be empty.",
  "error.reason.INTEGRATION_PROWLARR_INDEXERS_CANNOT_USE_CHALLENGE_SOLVERS":
    "Prowlarr indexers cannot use challenge solvers; Prowlarr owns challenge handling.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_ASSIGNED_SEEDING_PROFILE":
    "Prowlarr management parents cannot be assigned a seeding profile.",
  "error.reason.INTEGRATION_PROWLARR_MANAGEMENT_PARENTS_CANNOT_MAPPED_DOWNLOAD_CLIENT":
    "Prowlarr management parents cannot be mapped to a download client.",
  "error.reason.INTEGRATION_PROXIES_DO_NOT_USE_CHALLENGE_SOLVER_PROTOCOL":
    "Proxies of this type do not use a challenge-solver protocol.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_HOST_REQUIRED":
    "Proxy base URL must include a host.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_INVALID":
    "The proxy base URL is not valid. Enter a full URL with a supported scheme, a host and a port.",
  "error.reason.INTEGRATION_PROXY_BASE_URL_REQUIRED":
    "Proxy base URL is required.",
  "error.reason.INTEGRATION_PROXY_CONFIGURATION_NOT_FOUND":
    "Proxy configuration was not found.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_DOWNLOAD_CLIENT_S":
    "The proxy is assigned to enabled download clients.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ENABLED_INDEXER_S":
    "The proxy is assigned to enabled indexers.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_DOWNLOAD_CLIENTS":
    "Proxy config is assigned to one or more download clients.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ASSIGNED_ONE_MORE_INDEXERS":
    "Proxy config is assigned to one or more indexers.",
  "error.reason.INTEGRATION_PROXY_CONFIG_ID_REQUIRED":
    "Proxy config id is required.",
  "error.reason.INTEGRATION_PROXY_CONFIG_NOT_FOUND":
    "Proxy config was not found.",
  "error.reason.INTEGRATION_PROXY_CREDENTIALS_INVALID":
    "The proxy credentials are invalid.",
  "error.reason.INTEGRATION_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Proxy is disabled for this download client.",
  "error.reason.INTEGRATION_PROXY_DISABLED_INDEXER":
    "Proxy is disabled for this indexer.",
  "error.reason.INTEGRATION_PROXY_FIELD_REQUIRED":
    "At least one proxy field must be provided.",
  "error.reason.INTEGRATION_PROXY_NAME_REQUIRED": "Proxy name is required.",
  "error.reason.INTEGRATION_PROXY_PASSWORD_REQUIRES_USERNAME":
    "Proxy password requires a username.",
  "error.reason.INTEGRATION_PROXY_TIMEOUT_OUT_OF_RANGE":
    "Proxy timeout must be between 1 and 120 seconds.",
  "error.reason.INTEGRATION_PROXY_URL_CREDENTIALS_FORBIDDEN":
    "Proxy base URL must not embed credentials; use the username and password fields.",
  "error.reason.INTEGRATION_REMOTE_DNS_APPLIES_ONLY_SOCKS_PROXIES":
    "Remote DNS applies only to SOCKS proxies.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_FIELD_REQUIRED":
    "At least one seeding profile field must be provided.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_ID_REQUIRED":
    "Seeding profile id is required.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_NOT_FOUND":
    "Seeding profile was not found.",
  "error.reason.INTEGRATION_SEEDING_PROFILE_STILL_ASSIGNED":
    "The seeding profile is still assigned to an indexer or download client.",
  "error.reason.INTEGRATION_SOCKS4_PROXIES_DO_NOT_CARRY_CREDENTIALS":
    "SOCKS4 proxies do not carry credentials; use SOCKS5 for an authenticated proxy.",
  "error.reason.INTEGRATION_SOCKS4_PROXY_BASE_URL_INVALID":
    "SOCKS4 proxy base URL must use socks4 or socks4a.",
  "error.reason.INTEGRATION_SOCKS5H_SOCKS4A_RESOLVE_NAMES_PROXY":
    "The socks5h:// and socks4a:// schemes resolve names at the proxy. Use socks5:// or socks4:// to resolve them locally.",
  "error.reason.INTEGRATION_SOCKS5_PROXY_BASE_URL_INVALID":
    "SOCKS5 proxy base URL must use socks5 or socks5h.",
  "error.reason.INTEGRATION_SSH_PRIVATE_KEY_INVALID":
    "The SSH private key could not be read.",
  "error.reason.INTEGRATION_SSH_TUNNELS_DO_NOT_ACCEPT_PASSWORDS":
    "SSH tunnels do not accept passwords; use an Ed25519 or ML-DSA private key.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_ED25519_PRIVATE_KEY":
    "SSH tunnels require an Ed25519 or ML-DSA private key.",
  "error.reason.INTEGRATION_SSH_TUNNELS_REQUIRE_USERNAME":
    "SSH tunnels require a username.",
  "error.reason.INTEGRATION_SSH_TUNNEL_BASE_URL_INVALID":
    "SSH tunnel base URL must use ssh.",
  "error.reason.INTEGRATION_STORED_PROXY_PROTOCOL_DOES_NOT_MATCH_PROVIDER":
    "Stored proxy protocol does not match its provider.",
  "error.reason.INTEGRATION_TEST_URL_INVALID":
    "Test URL must use HTTP or HTTPS and contain no credentials.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_BUSY_PROCESSING":
    "This tracked download is busy processing.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_FOUND":
    "Tracked download was not found.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_IGNORABLE":
    "Only a download whose import is blocked or failed can be ignored.",
  "error.reason.INTEGRATION_TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY":
    "Only an import waiting to retry can be retried now.",
  "error.reason.INTEGRATION_TUNNEL_MTU_OUT_OF_RANGE":
    "The tunnel MTU is outside the allowed range.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_INVALID":
    "The WireGuard interface address is invalid.",
  "error.reason.INTEGRATION_WIREGUARD_ADDRESS_REQUIRED":
    "WireGuard tunnels require at least one interface address; copy the `Address` line from the WireGuard configuration (for example `10.6.0.2/32`).",
  "error.reason.INTEGRATION_WIREGUARD_BASE_URL_INVALID":
    "WireGuard base URL must use wireguard.",
  "error.reason.INTEGRATION_WIREGUARD_FIELDS_WRONG_TUNNEL_KIND":
    "Only WireGuard tunnels take a peer public key, preshared key, tunnel addresses, DNS servers, MTU or keepalive.",
  "error.reason.INTEGRATION_WIREGUARD_KEYS_INVALID":
    "The WireGuard keys are invalid.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_AUTHENTICATE_KEYS_NOT_USERNAME_PASSWORD":
    "WireGuard tunnels authenticate with keys, not a username or password.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_NO_HOST_KEY_RESET":
    "WireGuard tunnels have no host key to reset.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PEER_S_PUBLIC_KEY_PEER_SECTION":
    "WireGuard tunnels require the peer's public key from the `[Peer]` section.",
  "error.reason.INTEGRATION_WIREGUARD_TUNNELS_REQUIRE_PRIVATE_KEY":
    "WireGuard tunnels require a private key; WireGuard keys are 32 bytes of base64, exactly as `wg genkey` prints them (44 characters ending in `=`).",
  "error.reason.JOB_RELEASE_GRAB_JOBS_INVALID":
    "Release grab jobs must be started from the grab mutation.",
  "error.reason.JOB_TASK_FAILED": "The requested background task failed.",
  "error.reason.JOB_ACQUISITION_SEARCH_JOBS_INVALID":
    "Acquisition search jobs must be started from the acquisition search mutation.",
  "error.reason.JOB_ACTION_PERMISSION_DENIED":
    "You do not have permission to perform this action.",
  "error.reason.JOB_ALREADY_RUNNING": "This job is already running.",
  "error.reason.JOB_APPLICATION_UPGRADE_JOBS_INVALID":
    "Application upgrade jobs must be started from the application upgrade mutation.",
  "error.reason.JOB_ARTWORK_ENCODING_SHUTTING_DOWN":
    "Artwork encoding is shutting down.",
  "error.reason.JOB_BACKGROUND_LIBRARY_REFRESH_TEMPORARILY_DISABLED":
    "Background library refresh is temporarily disabled.",
  "error.reason.JOB_CUSTOM_JOB_RUN_DOES_NOT_NAME_SCRIPT":
    "Custom job run does not name a script.",
  "error.reason.JOB_CUSTOM_JOB_RUN_NEEDS_ID_SCHEDULED_SCRIPT_RUN":
    "A custom job run needs the id of the scheduled script to run.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_ACTIVE_GENERATION":
    "Discovery incremental requires an active generation.",
  "error.reason.JOB_DISCOVERY_INCREMENTAL_REQUIRES_PREVIOUS_FINGERPRINT":
    "Discovery incremental requires a previous fingerprint.",
  "error.reason.JOB_EMPTYING_RECYCLE_BIN_ALREADY_RUNNING":
    "Emptying the recycle bin is already running.",
  "error.reason.JOB_FULL_HASH_BACKFILL_SHUTTING_DOWN":
    "Full-hash backfill is shutting down.",
  "error.reason.JOB_LIBRARY_ACCESS_DENIED":
    "You do not have access to this library.",
  "error.reason.JOB_LIBRARY_DELETION_JOBS_INVALID":
    "Library deletion jobs must be started by deleting the library.",
  "error.reason.JOB_LOCATION_OPERATIONS_INVALID":
    "Location operations must be started from the location operation mutation.",
  "error.reason.JOB_IMPORT_JOBS_INVALID":
    "Imports start when a download completes or a manual import is queued.",
  "error.reason.JOB_SERVICE_PASS_JOBS_INVALID":
    "This pass starts when its background service runs it.",
  "error.reason.JOB_OWN_FLOW_JOBS_INVALID":
    "This job starts from its own screen, not from the job list.",
  "error.reason.JOB_MEDIA_FILE_DELETION_JOBS_INVALID":
    "Media file deletion jobs must be started from the media file deletion mutation.",
  "error.reason.JOB_NO_LIBRARIES": "This job has no libraries to run on.",
  "error.reason.JOB_ONLY_RUN_CONFIGURED_SCHEDULE":
    "This job can only run on its configured schedule.",
  "error.reason.JOB_PATH_OUTSIDE_LIBRARY_ROOT":
    "Refusing to restore this recycle bin entry because its original path is outside the library roots.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_CANNOT_INCLUDE_SAME_ITEM_MORE_ONCE":
    "Recycle-bin batches cannot include the same item more than once.",
  "error.reason.JOB_RECYCLE_BIN_BATCHES_LIMITED_ITEMS":
    "Recycle bin batches are limited to 250 items.",
  "error.reason.JOB_RECYCLE_BIN_ITEM_REQUIRED":
    "Select at least one recycle-bin item.",
  "error.reason.JOB_RECYCLE_ENTRY_NOT_FOUND": "Recycle entry was not found.",
  "error.reason.JOB_RECYCLE_OPERATION_ALREADY_RUNNING":
    "An operation is already running for this recycle bin entry.",
  "error.reason.JOB_RECYCLE_PURGE_JOBS_INVALID":
    "Recycle purge jobs must be started from the recycle bin mutation.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING":
    "A restore is already running for this recycle bin entry.",
  "error.reason.JOB_RECYCLE_RESTORE_ALREADY_RUNNING_ONE_SELECTED_DESTINATIONS":
    "A recycle restore is already running for one of the selected destinations.",
  "error.reason.JOB_RECYCLE_RESTORE_JOBS_INVALID":
    "Recycle restore jobs must be started from the recycle restore mutation.",
  "error.reason.JOB_RECYCLE_RESTORE_PREVIEW_STALE":
    "Recycle restore preview is stale; review the conflict choice again.",
  "error.reason.JOB_REGULAR_FILE_REQUIRED":
    "Refusing to replace the restore destination because it is not a regular file.",
  "error.reason.JOB_REPLACE_RECYCLE_BIN_UNAVAILABLE":
    "Refusing to replace the file because the recycle bin is unavailable.",
  "error.reason.JOB_RESTORE_DESTINATION_CHANGED_AFTER_CONFIRMATION":
    "Restore destination changed after confirmation; preview and retry this item.",
  "error.reason.JOB_SCHEDULED_SCRIPT_ALREADY_RUNNING":
    "This scheduled script is already running.",
  "error.reason.JOB_SCHEDULED_SCRIPT_DISABLED":
    "This scheduled script is disabled.",
  "error.reason.JOB_SCHEDULED_SCRIPT_NO_LONGER_EXISTS":
    "This scheduled script no longer exists.",
  "error.reason.JOB_SCRIPT_NOT_FOUND": "Script was not found.",
  "error.reason.JOB_SCRIPT_NOT_SCHEDULED_SCRIPT":
    "This script is not a scheduled script.",
  "error.reason.JOB_SELECTED_RECYCLE_ENTRIES_CANNOT_SHARE_SAME_RESTORE_DESTINATION":
    "Selected recycle entries cannot share the same restore destination.",
  "error.reason.JOB_SELECT_FILES_SEASONS_TITLES_REFRESH_SCORES":
    "Select files, seasons, or titles to refresh scores.",
  "error.reason.JOB_SYMLINK_REFUSED":
    "Refusing to replace the restore destination because it is a symlink.",
  "error.reason.JOB_TITLE_DELETION_JOBS_INVALID":
    "Title deletion jobs must be started from the title deletion mutation.",
  "error.reason.JOB_TITLE_RENAME_JOBS_INVALID":
    "Title rename jobs must be started from the rename mutation.",
  "error.reason.JOB_VIEW_RECYCLE_BIN_PERMISSION_DENIED":
    "You do not have permission to view the recycle bin.",
  "error.reason.LIBRARY_AUTOMATIC_TITLE_DISCOVERY_DEPTH_LIMIT_REACHED":
    "Automatic title discovery depth limit reached.",
  "error.reason.LIBRARY_BATCH_SIZE_OUT_OF_RANGE":
    "Batch size must be positive.",
  "error.reason.LIBRARY_COLLECTION_DOES_NOT_BELONG_TITLE":
    "The collection does not belong to this title.",
  "error.reason.LIBRARY_CONFIGURED_ROOT_FOLDER_INVALID":
    "A configured root folder is invalid.",
  "error.reason.LIBRARY_DEFAULT_LIBRARIES_CANNOT_DELETED":
    "Default libraries cannot be deleted.",
  "error.reason.LIBRARY_DEFAULT_LIBRARY_NOT_FOUND":
    "This media type has no default library.",
  "error.reason.LIBRARY_DEFAULT_MONITOR_TYPE_INVALID":
    "Choose a monitoring default supported by this library.",
  "error.reason.LIBRARY_DELETE_TARGET_NOT_FILE":
    "Refusing to delete a directory from a single-file delete.",
  "error.reason.LIBRARY_DELETE_TARGET_OUTSIDE_ROOTS":
    "Refusing to delete this path because it is outside the configured root folders.",
  "error.reason.LIBRARY_DELETE_TARGET_PARENT_REQUIRED":
    "Refusing to delete this path because it has no parent directory.",
  "error.reason.LIBRARY_DELETION_ALREADY_RUNNING":
    "This library is already being deleted.",
  "error.reason.LIBRARY_DESTINATION_FOLDER_CONTAINS_INDEPENDENT_UNRESOLVED_TITLE_BOUNDARY":
    "Destination folder contains an independent or unresolved title boundary.",
  "error.reason.LIBRARY_DESTINATION_OCCUPIED":
    "Refusing to restore this recycled file because its destination is occupied.",
  "error.reason.LIBRARY_EPISODE_FOLDER_OPTIONAL_GROUP_INVALID":
    "Invalid episode folder optional group.",
  "error.reason.LIBRARY_EPISODE_FOLDER_PATTERN_INVALID":
    "Invalid episode folder pattern.",
  "error.reason.LIBRARY_EPISODE_ID_REQUIRED":
    "At least one episode id is required.",
  "error.reason.LIBRARY_EPISODE_SELECTION_REQUIRED":
    "At least one episode must be selected.",
  "error.reason.LIBRARY_EXTERNAL_SUBTITLE_NOT_FOUND":
    "External subtitle was not found.",
  "error.reason.LIBRARY_FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE":
    "Failed to attach pending import file to selected movie.",
  "error.reason.LIBRARY_FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES":
    "Failed to bind pending import file to selected episodes.",
  "error.reason.LIBRARY_FOLDER_NOT_TITLE_BOUNDARY":
    "Destination folder already contains other title folders; it is an organizing folder, not a title folder.",
  "error.reason.LIBRARY_FOLDER_OWNERSHIP_CONFLICT":
    "Folder ownership conflicts cannot be bound or adopted.",
  "error.reason.LIBRARY_LINKED_FOLDER_REQUIRES_EXPLICIT_OWNERSHIP_RESOLUTION_BEFORE_SCANNING":
    "Linked folder requires explicit ownership resolution before scanning.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_LIBRARY":
    "The linked folder points into a library folder, so it was not converted.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_IN_TITLE_FOLDER":
    "The linked folder points into another title's folder, so it was not converted.",
  "error.reason.LIBRARY_LINKED_FOLDER_TARGET_UNAVAILABLE":
    "The linked folder's target cannot be read, so it was not converted.",
  "error.reason.LIBRARY_LINKED_FOLDER_LINKS_NOT_SUPPORTED":
    "This library's storage cannot hold links, so the linked folder was not converted.",
  "error.reason.LIBRARY_LINKED_FOLDER_CONVERSION_FAILED":
    "The linked folder could not be converted into a folder of links.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED":
    "Lifecycle deletion file changed; re-evaluation required.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_FINGERPRINT_CHANGED":
    "Lifecycle deletion fingerprint changed.",
  "error.reason.LIBRARY_LIFECYCLE_DELETION_TARGETS_CHANGED":
    "Lifecycle deletion targets changed; re-evaluation required.",
  "error.reason.LIBRARY_MEDIA_FILE_NOT_FOUND": "Media file was not found.",
  "error.reason.LIBRARY_MEDIA_IDENTITY_CONFLICTS_PROPOSED_TITLE_FOLDER":
    "Media identity conflicts with the proposed title folder.",
  "error.reason.LIBRARY_MEDIA_ROOT_REQUIRED":
    "Refusing to delete or restore this file because no configured media roots are available.",
  "error.reason.LIBRARY_NAME_REQUIRED": "Library name is required.",
  "error.reason.LIBRARY_NO_ROOT_FOLDERS_UNAVAILABLE":
    "No configured root folders are available for safe deletion.",
  "error.reason.LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME":
    "This title has files, so its library numbering changes only together with the rename that moves them.",
  "error.reason.LIBRARY_NUMBERING_CHOICE_NOT_PENDING":
    "This pending import is not waiting for a library numbering choice.",
  "error.reason.LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED":
    "Some files cannot be moved to the new numbering, so it was not changed.",
  "error.reason.LIBRARY_LAYOUT_NOT_WRITTEN":
    "The episode layout for this numbering could not be saved, so the numbering and the files were left as they are.",
  "error.reason.LIBRARY_NUMBERING_RESTORE_FAILED":
    "The numbering was changed, but its episode layout could not be saved and the previous numbering could not be put back. No files were moved.",
  "error.reason.LIBRARY_ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE":
    "One or more selected episodes do not belong to the target title.",
  "error.reason.LIBRARY_ONLY_PROVIDER_BACKED_DOWNLOADED_SUBTITLES_BLOCKLISTED":
    "Only provider-backed downloaded subtitles can be blocklisted.",
  "error.reason.LIBRARY_OWNED_FOLDER_UNAVAILABLE":
    "Owned folder is unavailable.",
  "error.reason.LIBRARY_PATH_CANNOT_ESCAPE_ROOT":
    "Path cannot escape its root.",
  "error.reason.LIBRARY_PATH_COMPONENT_INVALID":
    "The path or naming template contains an invalid path component; use only relative, non-empty components other than . and ..",
  "error.reason.LIBRARY_PATH_INVALID": "Path must be absolute.",
  "error.reason.LIBRARY_PATH_NOT_DIRECTORY": "Library path is not a directory.",
  "error.reason.LIBRARY_PATH_OUTSIDE_LIBRARY_ROOT":
    "Refusing to delete or restore this path because it is outside the configured media roots.",
  "error.reason.LIBRARY_PENDING_IMPORT_ALREADY_BEING_RESOLVED":
    "This pending import is already being resolved.",
  "error.reason.LIBRARY_PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH":
    "Pending import directory contains no files to attach.",
  "error.reason.LIBRARY_PENDING_IMPORT_DOES_NOT_KNOWN_TITLE":
    "Pending import does not have a known title.",
  "error.reason.LIBRARY_PENDING_IMPORT_FILE_UNAVAILABLE":
    "Pending import file is unavailable.",
  "error.reason.LIBRARY_PENDING_IMPORT_ID_REQUIRED":
    "Pending import id is required.",
  "error.reason.LIBRARY_PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE":
    "Too many pending imports to ignore at once.",
  "error.reason.LIBRARY_PENDING_IMPORT_NOT_FOUND":
    "Pending import was not found.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES":
    "Pending import path is a folder, not a file, so it cannot be bound to episodes; its stale title link was cleared, so reload pending imports and attach the folder to a title again.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_INVALID":
    "Pending import path is missing or invalid.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE":
    "Pending import path is not a file.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY":
    "Pending import path is not a file or directory.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_NO_PARENT_FOLDER":
    "Pending import path has no parent folder.",
  "error.reason.LIBRARY_PENDING_IMPORT_PATH_UNAVAILABLE":
    "Pending import path is unavailable.",
  "error.reason.LIBRARY_PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING":
    "Pending import requires explicit episode binding.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_NO_FOLDER":
    "Recorded media path has no folder.",
  "error.reason.LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Recorded media path is outside its title's owned folder.",
  "error.reason.LIBRARY_RECORDED_SUBTITLE_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER":
    "Recorded subtitle path is outside its title's owned folder.",
  "error.reason.LIBRARY_RECYCLE_BIN_PATH_UNSAFE":
    "Refusing to recycle this file because the recycle bin path is unsafe.",
  "error.reason.LIBRARY_RECYCLE_ENTRY_ID_NOT_VALID_OPAQUE_ID":
    "Recycle entry id is not a valid opaque id.",
  "error.reason.LIBRARY_REGULAR_FILE_REQUIRED":
    "Refusing to delete or restore this file because it is not a regular file.",
  "error.reason.LIBRARY_RENAMER_DISABLED":
    "Renaming is turned off for this media type.",
  "error.reason.LIBRARY_RENAME_ALREADY_RUNNING":
    "A rename is already running for this title.",
  "error.reason.LIBRARY_RENAME_FOLDERS_OVERLAP":
    "The selected title folders overlap.",
  "error.reason.LIBRARY_RENAME_PATH_OUTSIDE_ROOT":
    "The proposed rename path lies outside its library root.",
  "error.reason.LIBRARY_RENAME_STALE_PLAN":
    "The files changed after this rename was previewed. Preview the rename again.",
  "error.reason.LIBRARY_REQUESTED_FACET_DOES_NOT_MATCH_TITLE_FACET":
    "Requested facet does not match title facet.",
  "error.reason.LIBRARY_RESOURCE_NOT_FOUND": "Library was not found.",
  "error.reason.LIBRARY_ROOTS_NOT_CONFIGURED":
    "No library roots are configured for this media type.",
  "error.reason.LIBRARY_ROOT_ALREADY_ASSIGNED":
    "This library root is already used by another library.",
  "error.reason.LIBRARY_ROOT_CANNOT_USED": "This library root cannot be used.",
  "error.reason.LIBRARY_ROOT_DUPLICATED":
    "Library roots must be unique within a library.",
  "error.reason.LIBRARY_ROOT_ID_DUPLICATED":
    "The same root is listed twice. Keep one entry for each root.",
  "error.reason.LIBRARY_ROOT_REMOVAL_MISMATCH":
    "The roots confirmed for removal no longer match the save. Reload the library and try again.",
  "error.reason.LIBRARY_ROOT_REMOVAL_NOT_ACKNOWLEDGED":
    "This save would remove roots that were not confirmed. Reload the library and review the roots before saving.",
  "error.reason.LIBRARY_ROOT_ID_REQUIRED":
    "That folder is already a root of this library. Keep the existing root instead of adding it again.",
  "error.reason.LIBRARY_ROOT_REQUIRED":
    "Libraries require at least one root folder.",
  "error.reason.LIBRARY_ROOT_TITLES_BUSY":
    "A title under a root being removed is busy with a move or a deletion. Try again when it finishes.",
  "error.reason.LIBRARY_SCAN_ALREADY_RUNNING":
    "A library scan is already running.",
  "error.reason.LIBRARY_SCAN_CANCEL_UNAVAILABLE":
    "Library scan session is not cancelable.",
  "error.reason.LIBRARY_SCAN_FOLDER_BOUNDARY_INVALID":
    "The folder is not a valid title boundary for scanning.",
  "error.reason.LIBRARY_SCAN_SESSION_NOT_FOUND":
    "Library scan session was not found.",
  "error.reason.LIBRARY_SCAN_UNSUPPORTED":
    "Library scan is not supported for this facet.",
  "error.reason.LIBRARY_SCOPED_POLICY_DELETION_CANNOT_REMOVE_DIRECTORIES":
    "Scoped policy deletion cannot remove directories.",
  "error.reason.LIBRARY_SELECTED_FOLDER_ORGANIZING_FOLDER_MIXED_TITLE_LAYOUT":
    "Selected folder is an organizing folder or mixed title layout; select the title folder containing its media.",
  "error.reason.LIBRARY_SYMLINK_REFUSED":
    "Refusing to delete or restore this file because it is a symlink.",
  "error.reason.LIBRARY_TEMPLATE_BRACES_UNBALANCED":
    "The naming template contains an unmatched brace.",
  "error.reason.LIBRARY_TEMPLATE_IDENTITY_TOKEN_REQUIRED":
    "The naming template must include an identity token.",
  "error.reason.LIBRARY_TEMPLATE_OPTIONAL_GROUP_INVALID":
    "The template optional group is invalid.",
  "error.reason.LIBRARY_TEMPLATE_REQUIRED": "Rename template is required.",
  "error.reason.LIBRARY_TEMPLATE_TOKEN_UNSUPPORTED":
    "The naming template uses an unsupported token.",
  "error.reason.LIBRARY_TITLE_ALREADY_EXISTS_LIBRARY":
    "Title already exists in this library.",
  "error.reason.LIBRARY_TITLE_DIRECTORY_NOT_DIRECTORY":
    "Title directory is not a directory.",
  "error.reason.LIBRARY_TITLE_FOLDER_OVERLAPS_ANOTHER_TITLE":
    "Title folder overlaps another title; refusing media deletion.",
  "error.reason.LIBRARY_TITLE_IDENTITY_REQUIRED":
    "A title identity is required.",
  "error.reason.LIBRARY_TITLE_ID_RENAME_REQUEST_DUPLICATED":
    "Duplicate title id in rename request.",
  "error.reason.LIBRARY_TITLE_LIBRARY_SCAN_ONLY_SUPPORTED_EPISODIC_TITLES":
    "Title library scan is only supported for episodic titles.",
  "error.reason.LIBRARY_TITLE_NO_OWNED_FOLDER": "Title has no owned folder.",
  "error.reason.LIBRARY_TITLE_NO_RECORDED_MEDIA":
    "Title has no recorded media.",
  "error.reason.LIBRARY_TITLE_REQUIRED":
    "At least one title is required for renaming.",
  "error.reason.LIBRARY_UNCLOSED_EPISODE_FOLDER_TOKEN":
    "Unclosed episode folder token.",
  "error.reason.LIST_ACCOUNT_DISABLED": "Account is disabled.",
  "error.reason.LIST_ACCOUNT_LINK_NOT_FOUND":
    "List account link was not found.",
  "error.reason.LIST_ACCOUNT_NOT_FOUND": "List account was not found.",
  "error.reason.LIST_ADD_SEARCH_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Add and search need title management permission.",
  "error.reason.LIST_COULD_NOT_START_ACCOUNT_LINK":
    "Could not start account link.",
  "error.reason.LIST_DEPARTURE_CHANGES_NEED_TITLE_MANAGEMENT_PERMISSION":
    "Departure changes need title management permission.",
  "error.reason.LIST_EXCLUSION_NOT_FOUND": "List exclusion was not found.",
  "error.reason.LIST_OWNER_DISABLED": "List owner is disabled.",
  "error.reason.LIST_OWNER_NOT_FOUND": "List owner was not found.",
  "error.reason.LIST_PERSONAL_LISTS_NOT_ALLOWED_MEMBER":
    "Personal lists are not allowed for this member.",
  "error.reason.LIST_PROVIDER_NOT_FOUND": "List provider was not found.",
  "error.reason.LIST_SUBSCRIPTION_CHANGED_NOT_FOUND":
    "This list's account changed while the request ran. Refresh the page and try again.",
  "error.reason.LIST_SUBSCRIPTION_NOT_FOUND":
    "List subscription was not found.",
  "error.reason.LIST_TITLE_NOT_FOUND": "Title was not found.",
  "error.reason.LIST_USER_NOT_FOUND": "User was not found.",
  "error.reason.LOCATION_CATALOG_CANNOT_MAP_FILE_OUTSIDE_RECORDED_FOLDER":
    "The catalog cannot map a file outside the title's recorded folder. Correct its folder mapping first.",
  "error.reason.LOCATION_CATALOG_PATH_AMBIGUOUS":
    "The catalog path for this title is ambiguous. Correct its folder mapping before moving it.",
  "error.reason.LOCATION_CONFIRMED_PLAN_NO_INSTRUCTIONS_TITLE":
    "The confirmed plan has no instructions for this title.",
  "error.reason.LOCATION_COULD_NOT_COMPARE":
    "Could not compare the files. Check that they are readable and try again; the source was preserved.",
  "error.reason.LOCATION_DESTINATION_CHANGED_DURING_COMPARISON":
    "The destination changed during comparison. The source was preserved; try again when the files are no longer changing.",
  "error.reason.LOCATION_DESTINATION_COPY_NO_LONGER_HOLDS_CONTENT_MOVE_PROVED_IDENTICAL_SOURCE":
    "The destination copy no longer holds the content this move proved identical to the source. The source was preserved; retry to compare the files again.",
  "error.reason.LOCATION_DESTINATION_NO_SPACE":
    "The destination does not have enough free space for this file. The source was preserved; free space there and try again.",
  "error.reason.LOCATION_DESTINATION_OCCUPIED":
    "The destination staging path is occupied by a file this move did not write. Both files were preserved; move or remove that file and try again.",
  "error.reason.LOCATION_DESTINATION_PERMISSION_DENIED":
    "Scryer is not allowed to write this file at the destination. The source was preserved; check the folder's permissions and try again.",
  "error.reason.LOCATION_DESTINATION_REQUIRED":
    "Choose a destination library or root.",
  "error.reason.LOCATION_DESTINATION_TITLE_NOT_FOUND":
    "Destination title was not found.",
  "error.reason.LOCATION_EXISTING_PATH_NOT_REGULAR_FILE":
    "An existing path is not a regular file. Resolve the conflicting path and try again; the source was preserved.",
  "error.reason.LOCATION_FILE_CHANGED_BEFORE_SOURCE_CLEANUP":
    "A file changed before source cleanup. The source was preserved; retry to compare it again.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_BEING_COMPARED":
    "A file changed while it was being compared. The source was preserved; try again when the files are no longer changing.",
  "error.reason.LOCATION_FILE_CHANGED_WHILE_HASHING":
    "File changed while hashing.",
  "error.reason.LOCATION_FOLDER_ALREADY_OWNED_TITLE":
    "The folder is already owned by another title; choose swap or take over.",
  "error.reason.LOCATION_FOLDER_NOT_INSIDE_ROOT_LIBRARY":
    "The folder is not inside a root of this library.",
  "error.reason.LOCATION_FOLDER_NOT_OWNED_ANOTHER_TITLE":
    "The folder is not owned by another title, so this resolution does not apply.",
  "error.reason.LOCATION_FOLDER_NOT_TITLE_BOUNDARY":
    "The folder is a library root, not a title folder.",
  "error.reason.LOCATION_FOLDER_PATH_REQUIRED": "Folder path is required.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_ALREADY_RUNNING":
    "Full-hash backfill is already running.",
  "error.reason.LOCATION_FULL_HASH_BACKFILL_CANCELLED":
    "Full-hash backfill cancelled.",
  "error.reason.LOCATION_LIBRARY_NOT_FOUND": "Library was not found.",
  "error.reason.LOCATION_LIBRARY_ROOT_NOT_FOUND": "Library root was not found.",
  "error.reason.LOCATION_MERGE_TITLE_INTO_BLOCKED":
    "Merging these titles is blocked.",
  "error.reason.LOCATION_MERGE_UNAVAILABLE":
    "The merge has no valid identity mapping.",
  "error.reason.LOCATION_MORE_ONE_CATALOG_RECORD_WOULD_POINT":
    "More than one catalog record would point at the same path. Resolve that catalog conflict before confirming the manual move.",
  "error.reason.LOCATION_OPERATION_NOT_FOUND":
    "Location operation was not found.",
  "error.reason.LOCATION_OPERATION_SOURCE_LIBRARIES_UNAVAILABLE":
    "Location operation source libraries are unavailable.",
  "error.reason.LOCATION_OPERATION_STILL_RUNNING":
    "This location operation is still running; cancel it or wait for it to stop first.",
  "error.reason.LOCATION_OWNERSHIP_BUSY":
    "A location operation currently owns these items.",
  "error.reason.LOCATION_PATH_COMPONENT_INVALID":
    "The folder must not contain . or .. components.",
  "error.reason.LOCATION_PATH_NOT_FOUND": "Path was not found.",
  "error.reason.LOCATION_PATH_OUTSIDE_LIBRARY_ROOT":
    "Selected folder resolves outside its library root.",
  "error.reason.LOCATION_RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP":
    "The title's recorded folder is a library root, not a folder to swap; take over the folder instead.",
  "error.reason.LOCATION_RECOVERY_ALREADY_RUNNING":
    "Recovery is already running.",
  "error.reason.LOCATION_RECOVERY_COMMIT_RECEIPT_REQUIRED":
    "Recovery already committed; a missing receipt cannot authorize another copy.",
  "error.reason.LOCATION_RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED":
    "Content discovery limit reached.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ANCESTOR_NOT_FOUND":
    "None of the recovery destination's parent folders exist.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_BOUNDARY_INVALID":
    "Recovery destination is not a valid title folder.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CHANGED":
    "Destination changed during content discovery.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CLAIM_FAILED":
    "Destination could not be claimed; original and staged files preserved.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_CONTENT_MISMATCH":
    "Destination content does not match; both files preserved.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_AMBIGUOUS":
    "Multiple destination files match the missing source hash.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_HASH_NOT_FOUND":
    "No destination file matches the missing source's full-content hash.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS":
    "More than one destination file has the missing source's name and size.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND":
    "No destination file has the missing source's name and size.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED":
    "Generated destination inventory limit exceeded.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_NOT_FOUND":
    "The recovery plan has no destination.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OUTSIDE_LIBRARY":
    "Destination is outside the title library.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_OWNERSHIP_CONFLICT":
    "Another title owns an overlapping destination folder.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_NOT_DIRECTORY":
    "Recovery destination parent is not a directory.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PARENT_REQUIRED":
    "Destination has no parent.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_PATH_INVALID":
    "Recovery file destinations collide or escape the title folder.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_RECORD_CONFLICT":
    "A destination is already associated with another media record.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_ROOT_UNPROVEN":
    "No proven destination root.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNPROVEN":
    "No proven destination.",
  "error.reason.LOCATION_RECOVERY_DESTINATION_UNRELATED_CONTENT":
    "Generated destination contains unrelated content; ownership remains unresolved.",
  "error.reason.LOCATION_RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN":
    "Recovery does not follow dot-segment paths.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNAVAILABLE":
    "Filesystem identity is unavailable.",
  "error.reason.LOCATION_RECOVERY_FILE_IDENTITY_UNSUPPORTED":
    "Filesystem identity is unsupported.",
  "error.reason.LOCATION_RECOVERY_FILE_NOT_IN_PLAN":
    "Recovery file is not in the persisted plan.",
  "error.reason.LOCATION_RECOVERY_FILE_OWNERSHIP_CONFLICT":
    "Another title tracks a source or destination file.",
  "error.reason.LOCATION_RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED":
    "Folder discovery limit reached; no automatic repair.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_AMBIGUOUS":
    "Multiple folders identify this title.",
  "error.reason.LOCATION_RECOVERY_FOLDER_IDENTITY_CHANGED":
    "Exact folder identity changed; ownership remains unresolved.",
  "error.reason.LOCATION_RECOVERY_FOLDER_OWNERSHIP_UNPROVEN":
    "No media or exact-ID folder establishes ownership.",
  "error.reason.LOCATION_RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH":
    "Tracked folder identity contradicts the title.",
  "error.reason.LOCATION_RECOVERY_FULL_HASH_REQUIRED": "Missing full hash.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH":
    "Generated destination is not this recovery's recorded folder.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY":
    "Generated destination is not a directory.",
  "error.reason.LOCATION_RECOVERY_GENERATED_DESTINATION_UNCLAIMED":
    "Generated destination already exists without ownership evidence.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_EVIDENCE_CONFLICT":
    "Folder identity evidence conflicts.",
  "error.reason.LOCATION_RECOVERY_IDENTITY_SIDECAR_INVALID":
    "Identity sidecar is unsupported or too large.",
  "error.reason.LOCATION_RECOVERY_INDEPENDENT_COPY_REQUIRED":
    "Recovery requires an independent destination copy, not a hardlink.",
  "error.reason.LOCATION_RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR":
    "Media is not loose at the corrupt ancestor.",
  "error.reason.LOCATION_RECOVERY_MEDIA_PARENT_REQUIRED":
    "Media has no parent folder.",
  "error.reason.LOCATION_RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED":
    "Recovery requires an absolute native filesystem path.",
  "error.reason.LOCATION_RECOVERY_OWNERSHIP_CHANGED":
    "Title ownership changed; originals are preserved.",
  "error.reason.LOCATION_RECOVERY_PATH_UNAVAILABLE":
    "Recovery path is unavailable.",
  "error.reason.LOCATION_RECOVERY_PLAN_NOT_FOUND":
    "Recovery plan was not found.",
  "error.reason.LOCATION_RECOVERY_PLAN_UNSUPPORTED":
    "Unsupported recovery plan.",
  "error.reason.LOCATION_RECOVERY_RECYCLE_STORAGE_OVERLAP":
    "Recovery destination overlaps configured recycle storage.",
  "error.reason.LOCATION_RECOVERY_REGULAR_FILE_REQUIRED":
    "Recovery requires a regular file.",
  "error.reason.LOCATION_RECOVERY_REPARSE_POINT_FORBIDDEN":
    "Recovery does not follow reparse points.",
  "error.reason.LOCATION_RECOVERY_ROOTS_CHANGED":
    "Library roots changed; recovery needs a new plan.",
  "error.reason.LOCATION_RECOVERY_ROOTS_REQUIRED":
    "Title library has no configured roots.",
  "error.reason.LOCATION_RECOVERY_ROOT_CORRUPTION_REQUIRED":
    "Title ownership is not a root corruption case.",
  "error.reason.LOCATION_RECOVERY_ROOT_NOT_FOUND":
    "The library root for this recovery is no longer configured.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_NOT_FOUND":
    "Selected root was not found.",
  "error.reason.LOCATION_RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR":
    "Selected root is not below the corrupt ancestor.",
  "error.reason.LOCATION_RECOVERY_SOURCE_AND_DESTINATION_NOT_FOUND":
    "Both the source and the destination are missing.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CHANGED":
    "Source changed while verifying.",
  "error.reason.LOCATION_RECOVERY_SOURCE_CONTENT_PROOF_REQUIRED":
    "Missing source has no full-content proof.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FILENAME_REQUIRED":
    "Source filename is unavailable.",
  "error.reason.LOCATION_RECOVERY_SOURCE_FULL_HASH_REQUIRED":
    "Missing source has no attested full hash.",
  "error.reason.LOCATION_RECOVERY_SOURCE_LOCATION_UNPROVEN":
    "Tracked source is neither in the proven folder nor loose at the corrupt ancestor.",
  "error.reason.LOCATION_RECOVERY_SOURCE_PARENT_UNAVAILABLE":
    "Source parent is unavailable.",
  "error.reason.LOCATION_RECOVERY_SYMLINK_FORBIDDEN":
    "Recovery does not follow symbolic links.",
  "error.reason.LOCATION_RECOVERY_TITLE_CHANGED":
    "Title changed during recovery; original mappings preserved.",
  "error.reason.LOCATION_RECOVERY_TITLE_NOT_FOUND": "Title was not found.",
  "error.reason.LOCATION_RECOVERY_TRACKED_MEDIA_CHANGED":
    "Tracked media changed; originals are preserved.",
  "error.reason.LOCATION_RELATED_MEDIA_FILE_COULD_NOT_TRANSFERRED":
    "The related media file could not be transferred. Its companion files were preserved.",
  "error.reason.LOCATION_RELATED_MEDIA_TRANSFER_INTERRUPTED":
    "The related media transfer was interrupted. The source was preserved.",
  "error.reason.LOCATION_ROOT_MOVE_SPANS_ONE_LIBRARY":
    "A root move spans one library; choose a destination library for a selection that spans several.",
  "error.reason.LOCATION_ROOT_NEW_PATH_REQUIRED":
    "Choose a new path for this root.",
  "error.reason.LOCATION_ROOT_NOT_FOUND":
    "This root folder is not a configured root of the library.",
  "error.reason.LOCATION_SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER":
    "Selected folder overlaps another title's folder; no ownership was changed.",
  "error.reason.LOCATION_SELECTION_NOTHING_MOVE":
    "This selection has nothing to move.",
  "error.reason.LOCATION_SET_ASIDE_SOURCE_NOT_PUT_BACK":
    "A cleanup set the source aside to tell it from its copy, and it could not be put back at its own name. It is kept where it was set aside, and nothing was removed.",
  "error.setAsideSourceKeptNamed":
    "A cleanup set the source aside to tell it from its copy, and it could not be put back at its own name. It is kept at {{leftBehindPath}}, and nothing was removed.",
  "error.reason.LOCATION_SOURCE_CHANGED_BEFORE_CLEANUP":
    "Source changed before cleanup; preserved it.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_FILE_PLACEMENT":
    "Source changed during file placement.",
  "error.reason.LOCATION_SOURCE_CHANGED_DURING_TRANSFER":
    "The source changed during transfer. It was preserved; try again when the file is no longer changing.",
  "error.reason.LOCATION_SOURCE_DESTINATION_CHANGED_BEFORE_CLEANUP":
    "Source or destination changed before cleanup.",
  "error.reason.LOCATION_SOURCE_DESTINATION_SAME_PATH":
    "Source and destination are the same path.",
  "error.reason.LOCATION_STALE_PLAN": "The plan changed. Preview it again.",
  "error.reason.LOCATION_TITLE_OWNS_NO_FOLDER_SWAP":
    "This title owns no folder to swap; take over the folder instead.",
  "error.reason.LOCATION_TITLE_SELECTION_REQUIRED":
    "Select at least one title to move.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NEEDS_VERIFIED_AGAIN_BEFORE_CATALOG_ENTRY_UPDATED":
    "The transferred file needs to be verified again before its catalog entry can be updated.",
  "error.reason.LOCATION_TRANSFERRED_FILE_NOT_FINISHED_VERIFICATION":
    "The transferred file has not finished verification. Its catalog entry was left unchanged.",
  "error.reason.LOCATION_UNPROVEN_LINK_NOT_REMOVED":
    "A link made at the destination could not be proven to be the source and could not be removed, so it is still there. The source was preserved; check that path before trying again.",
  "error.reason.LOCATION_VERIFICATION_FAILED":
    "Verification of the transferred file failed.",
  "error.reason.LOCATION_VERIFICATION_MISMATCH":
    "The destination did not pass verification.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY":
    "This rule has already run actions on your library, and deleting it would erase the record of what it did. Set it to Disabled instead: the rule stops immediately and its history is kept.",
  "error.reason.LIFECYCLE_FILE_COVERAGE_AMBIGUOUS":
    "Ambiguous lifecycle file coverage.",
  "error.reason.LIFECYCLE_ARM_COUNT_MISMATCH":
    "The candidate count changed. Review the current count before arming.",
  "error.reason.LIFECYCLE_CHILD_DELETION_SUBJECT_REQUIRED":
    "Child deletion requires an episode or season.",
  "error.reason.LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES":
    "This rule is acting on a title right now. Set it to Disabled, then delete it once that action finishes.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH":
    "DeleteFiles has an incompatible Unmonitor prerequisite.",
  "error.reason.LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING":
    "DeleteFiles requires an earlier Unmonitor step.",
  "error.reason.LIFECYCLE_EXCLUSION_NOT_FOUND":
    "Lifecycle exclusion was not found.",
  "error.reason.LIFECYCLE_FIELD_REQUIRED": "A required field is empty.",
  "error.reason.LIFECYCLE_FILE_OWNERSHIP_CHANGED":
    "Lifecycle file ownership changed.",
  "error.reason.LIFECYCLE_FILE_TARGETS_CHANGED":
    "Lifecycle file targets changed; another evaluation is required.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_INVALID":
    "Grace period must be zero or more days.",
  "error.reason.LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE":
    "Grace period must be at most 3650 days (ten years).",
  "error.reason.LIFECYCLE_MOVIE_HAS_NO_EPISODES":
    "Movie titles do not have an episode inventory.",
  "error.reason.LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "This rule reads facts about specific people, so saving it needs permission to manage permissions. Ask an administrator to save it, or rewrite the rule without those facts.",
  "error.reason.LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED":
    "Preview accepts at most 50 titles.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE":
    "Preview requires between one and fifty subjects.",
  "error.reason.LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES":
    "Preview subject is missing, outside the rule libraries, or does not belong to the selected titles and scope.",
  "error.reason.LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING":
    "The rule changed while confirming; review it again before arming deletion.",
  "error.reason.LIFECYCLE_ARM_CONFIRMATION_STALE":
    "The rule configuration must be reviewed again before arming deletion; reopen the confirmation.",
  "error.reason.LIFECYCLE_RULE_EVALUATION_FAILED": "Rule evaluation failed.",
  "error.reason.LIFECYCLE_RULE_COMPILE_FAILED":
    "The lifecycle rule failed to compile.",
  "error.reason.LIFECYCLE_RULE_SET_NOT_FOUND":
    "Lifecycle rule set was not found.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_READ_ONLY":
    "This rule ships with Scryer and cannot be edited. It can be viewed, and its state changed.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED":
    "This rule ships with Scryer and cannot be deleted. Set it to Disabled instead.",
  "error.reason.LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED":
    "This rule ships with Scryer and cannot be renamed.",
  "error.reason.LIFECYCLE_RULE_SOURCE_INVALID":
    "The lifecycle rule source is invalid.",
  "error.reason.LIFECYCLE_RULE_HAS_NO_EFFECT":
    "This rule's action never changes anything, so it can only run as a dry run.",
  "error.reason.LIFECYCLE_RULE_VALIDATION_FAILED": "Rule validation failed.",
  "error.reason.LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID":
    "Lifecycle sequence step parameters are invalid.",
  "error.reason.LIFECYCLE_SUBJECT_ID_REQUIRED":
    "Lifecycle subject ID is required.",
  "error.reason.LIFECYCLE_SUBJECT_KIND_INVALID":
    "Invalid lifecycle subject kind.",
  "error.reason.LIFECYCLE_SUBJECT_NOT_FOUND":
    "The lifecycle subject was not found, or no longer belongs to this title.",
  "error.reason.LIFECYCLE_CANDIDATE_TITLE_MISMATCH":
    "Lifecycle unmonitoring candidate identity does not match its title.",
  "error.reason.MEDIA_ANALYSIS_INVALID":
    "The media analysis result is invalid.",
  "error.reason.MEDIA_ARTWORK_WORKER_COUNT_INVALID":
    "Artwork worker count must be two or four.",
  "error.reason.MEDIA_CACHED_AVIF_INVALID":
    "Cached JPEG encoder returned invalid AVIF.",
  "error.reason.MEDIA_CACHED_WEBP_INVALID":
    "Cached JPEG encoder returned invalid WebP.",
  "error.reason.MEDIA_CACHED_IMAGE_NOT_JPEG": "Cached image is not a JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DECODE_FAILED":
    "Failed to decode cached JPEG.",
  "error.reason.MEDIA_CACHED_JPEG_DIMENSIONS_INVALID":
    "Invalid cached JPEG size or target width.",
  "error.reason.MEDIA_CACHED_JPEG_KIND_UNSUPPORTED":
    "Unsupported cached JPEG kind.",
  "error.reason.MEDIA_CACHED_JPEG_TOO_LARGE":
    "Cached JPEG exceeds source size limit.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_FUTURE":
    "Claim extension must be in the future.",
  "error.reason.MEDIA_CLAIM_EXTENSION_NOT_LONGER":
    "Claim extension must lengthen a live finite lease.",
  "error.reason.MEDIA_COLLECTION_NOT_FOUND":
    "The collection could not be found.",
  "error.reason.MEDIA_COLLECTION_UPDATE_EMPTY":
    "At least one collection field must be provided.",
  "error.reason.MEDIA_DESTINATION_LIBRARY_NOT_FOUND":
    "The destination library could not be found.",
  "error.reason.MEDIA_DISC_ANALYSIS_REQUIRES_REVIEW_BEFORE_EPISODES_MADE_AVAILABLE":
    "Disc analysis requires review before episodes can be made available.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPINGS_REQUIRE_ISO_IMAGE":
    "Disc episode mappings require an ISO image.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_DUPLICATE":
    "Duplicate disc episode mapping.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_INVALID":
    "Invalid or incomplete disc episode mapping.",
  "error.reason.MEDIA_DISC_EPISODE_MAPPING_LIMIT_EXCEEDED":
    "Disc episode mapping limit exceeded.",
  "error.reason.MEDIA_DISC_EPISODE_TITLE_MISMATCH":
    "Disc episode belongs to a different title or no longer exists.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_DISC":
    "A disc title can only be chosen for an ISO image or a Blu-ray folder.",
  "error.reason.MEDIA_DISC_SELECTION_REQUIRES_ISO_IMAGE":
    "Disc selection requires an ISO image.",
  "error.reason.MEDIA_DISC_TITLE_RUNTIME_SECONDS_IMPLAUSIBLE_EPISODE":
    "A disc title's runtime is implausible for the episode it is mapped to.",
  "error.reason.MEDIA_EACH_EPISODE_DISTINCT_PLAYBACK_TITLE_OCCUR_ONLY_ONE_MAPPING":
    "Each episode and distinct playback title can occur in only one mapping.",
  "error.reason.MEDIA_EPISODE_MAPPINGS_REQUIRE_SERIES_TITLE":
    "Episode mappings require a series title.",
  "error.reason.MEDIA_EPISODE_NOT_FOUND": "The episode could not be found.",
  "error.reason.MEDIA_EPISODE_UPDATE_EMPTY":
    "At least one episode field must be provided.",
  "error.reason.MEDIA_EXTERNAL_ID_AMBIGUOUS":
    "External ids already map to multiple titles.",
  "error.reason.MEDIA_FACET_LIBRARY_NOT_FOUND":
    "The facet library could not be found.",
  "error.reason.MEDIA_FILE_NOT_FOUND": "Media file was not found.",
  "error.reason.MEDIA_FILE_OWNERSHIP_CHANGED": "Media file ownership changed.",
  "error.reason.MEDIA_IMAGE_DECODE_FAILED": "Failed to decode image.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_EMPTY":
    "Image dimensions must be non-zero.",
  "error.reason.MEDIA_IMAGE_DIMENSIONS_TOO_LARGE":
    "This image has more pixels than artwork may have.",
  "error.reason.MEDIA_IMAGE_FORMAT_DETECTION_FAILED":
    "Failed to detect image format.",
  "error.reason.MEDIA_IMAGE_FORMAT_UNSUPPORTED": "Unsupported image format.",
  "error.reason.MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED":
    "This progressive JPEG uses a color subsampling layout Scryer cannot decode.",
  "error.reason.MEDIA_IMAGE_NO_RECOGNIZED_DISC_TITLES":
    "Image has no recognized disc titles.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_MISMATCH":
    "Image proxy response bytes do not match its image content type.",
  "error.reason.MEDIA_IMAGE_PROXY_CONTENT_TYPE_UNSUPPORTED":
    "Unsupported image proxy content type.",
  "error.reason.MEDIA_IMAGE_PROXY_RESPONSE_TOO_LARGE":
    "Image proxy response is too large.",
  "error.reason.MEDIA_IMAGE_PROXY_SOURCE_UNAPPROVED":
    "Unapproved image proxy source.",
  "error.reason.MEDIA_IMAGE_SOURCE_REJECTED":
    "The image source failed public HTTP URL validation.",
  "error.reason.MEDIA_IMAGE_TRUNCATED":
    "The image file is incomplete: its data ends before the last pixel.",
  "error.reason.MEDIA_LIBRARY_NOT_FOUND": "The library could not be found.",
  "error.reason.MEDIA_LIBRARY_PATH_NOT_DIRECTORY":
    "Library path must be a directory.",
  "error.reason.MEDIA_LIBRARY_PATH_UNAVAILABLE": "Library path error.",
  "error.reason.MEDIA_LIBRARY_ROOT_ALREADY_CONFIGURED":
    "This library root is already configured.",
  "error.reason.MEDIA_LIBRARY_ROOT_NOT_FOUND":
    "The library root could not be found.",
  "error.reason.MEDIA_LIBRARY_ROOT_ID_REQUIRED":
    "That folder is already a root of this library. Keep the existing root instead of adding it again.",
  "error.reason.MEDIA_LIBRARY_ROOT_PATH_EMPTY":
    "A library root path cannot be empty.",
  "error.reason.MEDIA_LIBRARY_ROOT_REFERENCED":
    "Library root cannot be removed while titles reference it.",
  "error.reason.MEDIA_LIFECYCLE_CLAIM_NOT_LIVE":
    "Lifecycle claim is no longer live.",
  "error.reason.MEDIA_LIST_ACCOUNT_NOT_FOUND":
    "The list account could not be found.",
  "error.reason.MEDIA_LIST_EXCLUSION_NOT_FOUND":
    "The list exclusion could not be found.",
  "error.reason.MEDIA_LIST_MOVIE_SELECTION_MISSING":
    "List movie selection is missing.",
  "error.reason.MEDIA_LIST_SUBSCRIPTION_NOT_FOUND":
    "The list subscription could not be found.",
  "error.reason.MEDIA_LOCATION_OPERATION_NOT_FOUND":
    "The location operation could not be found.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_INCOMPLETE_UNSUPPORTED_ANALYSIS":
    "A mapped disc title has incomplete or unsupported analysis.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_ESTABLISHED_RUNTIME":
    "A mapped disc title has no established runtime.",
  "error.reason.MEDIA_MAPPED_DISC_TITLE_NO_LONGER_EXISTS":
    "A mapped disc title no longer exists; review the mapping.",
  "error.reason.MEDIA_MAPPED_EPISODE_DOES_NOT_BELONG_TITLE":
    "Mapped episode does not belong to this title.",
  "error.reason.MEDIA_MAP_EACH_COMPLETE_DISC_TITLE_ONE_EPISODE":
    "Map each complete disc title to one episode; combined episodes require separate authored playback titles.",
  "error.reason.MEDIA_MOST_SEARCH_LANGUAGES_ALLOWED":
    "At most 16 search languages are allowed.",
  "error.reason.MEDIA_MOVIE_IDENTITY_UNSUPPORTED":
    "Selected movie has no supported identity.",
  "error.reason.MEDIA_NATIVE_DIAGNOSTICS_NOT_COMPILED_INTO_TARGET":
    "Native diagnostics are not compiled into this target.",
  "error.reason.MEDIA_NUMERIC_DISC_TITLE_IDENTITY_INVALID":
    "Invalid numeric disc title identity.",
  "error.reason.MEDIA_PENDING_IMPORT_UNRESOLVED":
    "Pending import could not be resolved for title.",
  "error.reason.MEDIA_PLAYBACK_CONNECTION_MISMATCH":
    "Playback mapping connection ID does not match persistence target.",
  "error.reason.MEDIA_RECOVERY_CANCELED_BEFORE_COMMIT":
    "Recovery canceled before catalog commit; original mappings preserved.",
  "error.reason.MEDIA_RECOVERY_CATALOG_EVIDENCE_LIMIT_EXCEEDED":
    "Recovery catalog evidence limit exceeded; no changes made.",
  "error.reason.MEDIA_RECOVERY_IDENTITY_CHANGED": "Recovery identity changed.",
  "error.reason.MEDIA_RECOVERY_MEDIA_CHANGED": "Media changed during recovery.",
  "error.reason.MEDIA_RECOVERY_NOT_REPLANNABLE":
    "Recovery cannot be replanned in its current state.",
  "error.reason.MEDIA_RECOVERY_OPERATION_INVALID":
    "Invalid recovery operation.",
  "error.reason.MEDIA_RECOVERY_OPERATION_NOT_FOUND":
    "The recovery operation could not be found.",
  "error.reason.MEDIA_RECOVERY_PLAN_UNRESOLVED":
    "Recovery plan changed or remains unresolved.",
  "error.reason.MEDIA_RECOVERY_ROOT_MISSING": "Missing recovery root.",
  "error.reason.MEDIA_RECOVERY_STAGING_EVIDENCE_LIMIT_EXCEEDED":
    "Recovery staging evidence limit exceeded.",
  "error.reason.MEDIA_RECOVERY_TITLE_NOT_FOUND":
    "The recovery title could not be found.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_MISMATCH":
    "Recovery requires matching full verification receipts.",
  "error.reason.MEDIA_RECOVERY_VERIFICATION_RECEIPT_REQUIRED":
    "Recovery file has no durable verification receipt.",
  "error.reason.MEDIA_REGISTERED_MEDIA_PATH_CHANGED_BEFORE_INSPECTION":
    "Registered media path changed before inspection.",
  "error.reason.MEDIA_RENAME_TARGET_PATH_REQUIRED":
    "Rename target path is required for move actions.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_COULD_NOT_ESTABLISHED":
    "The requested disc title could not be established; review its inspection status.",
  "error.reason.MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST":
    "The requested disc title does not exist.",
  "error.reason.MEDIA_REQUEST_ADVANCED_MONITORING_ONLY_VALID_SERIES_ANIME_TITLES":
    "Advanced monitoring is only valid for series and anime titles.",
  "error.reason.MEDIA_REQUEST_APPROVAL_TITLE_CHANGED":
    "Request title changed during approval; retry.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_NAME_REQUIRED":
    "Approved quality profile name is required.",
  "error.reason.MEDIA_REQUEST_APPROVED_QUALITY_PROFILE_REQUIRED":
    "Approved quality profile is required.",
  "error.reason.MEDIA_REQUEST_CLAIM_EXTENSION_MUST_LENGTHEN_FINITE_LEASE_INTO_FUTURE":
    "Claim extension must lengthen a finite lease into the future.",
  "error.reason.MEDIA_REQUEST_DO_NOT_OWN_MEDIA_REQUEST":
    "You do not own this media request.",
  "error.reason.MEDIA_REQUEST_EXTERNAL_IDS_MAP_MULTIPLE_TITLES":
    "External ids map to multiple titles.",
  "error.reason.MEDIA_REQUEST_ID_REQUIRED": "Media request id is required.",
  "error.reason.MEDIA_REQUEST_LIBRARY_FACET_DOES_NOT_MATCH_REQUESTED_MEDIA_FACET":
    "Library facet does not match requested media facet.",
  "error.reason.MEDIA_REQUEST_LIBRARY_NOT_FOUND": "Library was not found.",
  "error.reason.MEDIA_REQUEST_LIFECYCLE_CLAIM_NOT_FOUND":
    "Lifecycle claim was not found.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_APPROVAL_MUST_RETAIN_SELECTED_MOVIE":
    "A list movie approval must retain its selected movie.",
  "error.reason.MEDIA_REQUEST_LIST_MOVIE_REQUEST_MUST_RETAIN_SELECTED_MOVIE":
    "A list movie request must retain its selected movie.",
  "error.reason.MEDIA_REQUEST_MEDIA_REQUESTS_INVALID":
    "Media requests must include a searchable SMG identifier.",
  "error.reason.MEDIA_REQUEST_MONITORING_TARGET_REQUIRED":
    "Advanced monitoring requires at least one season or series movie.",
  "error.reason.MEDIA_REQUEST_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG returned no metadata for this movie.",
  "error.reason.MEDIA_REQUEST_NOT_DISMISSED":
    "Only a dismissed media request can be reopened.",
  "error.reason.MEDIA_REQUEST_NOT_FOUND": "The request could not be found.",
  "error.reason.MEDIA_REQUEST_NOT_PENDING": "Request is no longer pending.",
  "error.reason.MEDIA_REQUEST_NO_LONGER_PENDING":
    "Media request is no longer pending.",
  "error.reason.MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED":
    "Only a dismissed media request can be reopened.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_ID_REQUIRED":
    "Quality profile id is required.",
  "error.reason.MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "The selected quality profile is unknown.",
  "error.reason.MEDIA_REQUEST_RELEASE_REASON_REQUIRED":
    "A release reason is required.",
  "error.reason.MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY":
    "Requested quality profile is not allowed for this library.",
  "error.reason.MEDIA_REQUEST_REQUEST_MONITOR_TYPE_UNSUPPORTED":
    "The request monitor type is not supported.",
  "error.reason.MEDIA_REQUEST_REQUEST_TITLE_REQUIRED":
    "Request title is required.",
  "error.reason.MEDIA_REQUEST_RESOURCE_NOT_FOUND":
    "Media request was not found.",
  "error.reason.MEDIA_REQUEST_STATE_NOT_PENDING":
    "Media request is no longer pending.",
  "error.reason.MEDIA_REQUEST_TITLE_ALREADY_EXISTS_TARGET_LIBRARY":
    "Title already exists in the target library.",
  "error.reason.MEDIA_REQUEST_TITLE_BEING_MODIFIED":
    "Title is being modified; retry approval.",
  "error.reason.MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL":
    "Title changed during approval; retry.",
  "error.reason.MEDIA_REQUEST_TITLE_NOT_FOUND": "Title was not found.",
  "error.reason.MEDIA_SCAN_BATCH_SIZE_INVALID":
    "Batch size must be greater than 0.",
  "error.reason.MEDIA_SEARCH_LANGUAGE_CHOOSE_LANGUAGE_OFFERED_SEARCH_LANGUAGE_PICKER_UNKNOWN":
    "A search language is unknown; choose a language offered by the search language picker.",
  "error.reason.MEDIA_SELECTED_ROOT_CHANGED": "Selected root changed.",
  "error.reason.MEDIA_SERIES_MOVIE_LINK_NOT_FOUND":
    "The series movie link could not be found.",
  "error.reason.MEDIA_SERVER_ACCOUNT_LISTING_REQUIRES_JELLYFIN_OR_EMBY_CONNECTION":
    "Accounts can only be chosen from a Jellyfin or Emby server; Plex accounts are linked by signing in with Plex.",
  "error.reason.MEDIA_SERVER_BASE_URL_INVALID":
    "Media server base URL must be an HTTP or HTTPS URL.",
  "error.reason.MEDIA_SERVER_BASE_URL_QUERY_OR_FRAGMENT":
    "Media server base URL must not include a query or fragment.",
  "error.reason.MEDIA_SERVER_BASE_URL_REQUIRED":
    "Media server base URL is required.",
  "error.reason.MEDIA_SERVER_BOTH_EMBY_ADMINISTRATOR_USERNAME_PASSWORD_REQUIRED":
    "Both Emby administrator username and password are required.",
  "error.reason.MEDIA_SERVER_BOTH_JELLYFIN_ADMIN_USERNAME_PASSWORD_REQUIRED":
    "Both Jellyfin admin username and password are required.",
  "error.reason.MEDIA_SERVER_CANNOT_CHANGE_PROVIDER_CONNECTION_LINKED_ACCOUNTS":
    "Cannot change provider for a connection with linked accounts.",
  "error.reason.MEDIA_SERVER_CHANGING_EMBY_SERVER_URL_REQUIRES_STORED_API_KEY":
    "Changing an Emby server URL requires a stored API key.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_EMBY_API_KEY_LOCAL_ADMINISTRATOR_CREDENTIALS_NOT_BOTH":
    "Choose either an Emby API key or local administrator credentials, not both.",
  "error.reason.MEDIA_SERVER_CHOOSE_EITHER_JELLYFIN_API_KEY_JELLYFIN_ADMIN_LOGIN_CREDENTIALS_NOT_BOTH":
    "Choose either a Jellyfin API key or Jellyfin admin login credentials, not both.",
  "error.reason.MEDIA_SERVER_CONNECTION_ID_REQUIRED":
    "Media server connection id is required.",
  "error.reason.MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "The server connection could not be found.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_LINKED_ACCOUNTS":
    "Media server connection is referenced by linked accounts; disable it instead.",
  "error.reason.MEDIA_SERVER_CONNECTION_REFERENCED_NOTIFICATION_CHANNELS":
    "Media server connection is referenced by notification channels; disable it instead.",
  "error.reason.MEDIA_SERVER_DISCOVER_SELECT_PLEX_SERVER_BEFORE_ENABLING_LOGIN_LINKING_AUTO_ADD":
    "Discover and select a Plex server before enabling login, linking, or auto-add.",
  "error.reason.MEDIA_SERVER_EMBY_API_KEY_REQUIRED":
    "Emby API key is required.",
  "error.reason.MEDIA_SERVER_EMBY_AVATAR_NOT_FOUND":
    "Emby avatar was not found.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby connection has no verified server identity.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_REQUIRES_VERIFIED_INTEGRATION_API_KEY":
    "Emby connection requires a verified integration API key.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECTION_TEST_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Emby connection test requires a saved integration API key.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOCAL_CREDENTIALS_FORBIDDEN":
    "Emby Connect setup does not accept a pasted API key or local administrator credentials.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_LOGIN_REQUIRES_VERIFIED_SERVER_IDENTITY":
    "Emby Connect login requires a verified server identity.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_PASSWORD_REQUIRED":
    "Emby Connect password is required.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Emby Connect sign-in is disabled for this connection.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_TEST_REQUIRES_EMBY_CONNECTION":
    "Emby Connect test requires an Emby connection.",
  "error.reason.MEDIA_SERVER_EMBY_CONNECT_USERNAME_EMAIL_REQUIRED":
    "Emby Connect username or email is required.",
  "error.reason.MEDIA_SERVER_EMBY_SERVER_IDENTITY_DOES_NOT_MATCH_SAVED_CONNECTION":
    "Emby server identity does not match the saved connection.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_EMBY_CONNECTION":
    "Emby user listing requires an Emby connection.",
  "error.reason.MEDIA_SERVER_EMBY_USER_LISTING_REQUIRES_SAVED_INTEGRATION_API_KEY":
    "Emby user listing requires a saved integration API key.",
  "error.reason.MEDIA_SERVER_ENABLED_EMBY_CONNECTION_MUST_RETAIN_VERIFIED_API_KEY":
    "An enabled Emby connection must retain a verified API key.",
  "error.reason.MEDIA_SERVER_EPISODE_NOT_FOUND": "Episode was not found.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_CREDENTIALS_FORBIDDEN":
    "Media server external URL must not include credentials.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_INVALID":
    "Media server external URL must be an HTTP or HTTPS URL.",
  "error.reason.MEDIA_SERVER_EXTERNAL_URL_QUERY_OR_FRAGMENT":
    "Media server external URL must not include a query or fragment.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_JELLYFIN_CONNECTION":
    "Jellyfin user listing requires a Jellyfin connection.",
  "error.reason.MEDIA_SERVER_JELLYFIN_USER_LISTING_REQUIRES_SAVED_API_KEY":
    "Jellyfin user listing requires a saved API key; save an API key to load Jellyfin users.",
  "error.reason.MEDIA_SERVER_LOCAL_EMBY_SETUP_DOES_NOT_ACCEPT_EMBY_CONNECT_CREDENTIALS":
    "Local Emby setup does not accept Emby Connect credentials.",
  "error.reason.MEDIA_SERVER_PATH_MAPPINGS_INVALID":
    "Media server path mappings must have unique source paths.",
  "error.reason.MEDIA_SERVER_PLEX_ACCOUNT_DOES_NOT_ACCESS_SELECTED_SERVER":
    "Plex account does not have access to the selected server.",
  "error.reason.MEDIA_SERVER_PLEX_DID_NOT_RETURN_ANY_ACCESSIBLE_SERVERS_ACCOUNT":
    "Plex did not return any accessible servers for that account.",
  "error.reason.MEDIA_SERVER_SELECTED_EMBY_CONNECT_SERVER_IDENTITY_DOES_NOT_MATCH_REACHABLE_SERVER":
    "Selected Emby Connect server identity does not match the reachable server.",
  "error.reason.MEDIA_SERVER_SELECTED_PLEX_SERVER_NOT_RETURNED_PLEX_DISCOVERY":
    "The selected Plex server was not returned by Plex discovery.",
  "error.reason.MEDIA_SERVER_SELECT_EMBY_CONNECT_SERVER":
    "Select an Emby Connect server.",
  "error.reason.MEDIA_SERVER_SELECT_PLEX_SERVER_BEFORE_SAVING_CONNECTION":
    "Select a Plex server before saving this connection.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_BEFORE_SELECTING_PLEX_SERVER":
    "Sign in with Plex before selecting a Plex server.",
  "error.reason.MEDIA_SERVER_SIGN_PLEX_TEST_CONNECTION":
    "Sign in with Plex to test this connection.",
  "error.reason.MEDIA_SERVER_SILO_API_URL_INVALID":
    "The Silo API address must be an HTTP or HTTPS URL without credentials, query or fragment.",
  "error.reason.MEDIA_SERVER_SILO_NOT_DETECTED":
    "The Silo API address did not answer as Silo.",
  "error.reason.MEDIA_SOURCE_CHANGED_DURING_INSPECTION":
    "Media source changed during inspection.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_INSPECTION":
    "Media source or selection changed during inspection; refresh and retry.",
  "error.reason.MEDIA_SOURCE_SELECTION_CHANGED_DURING_MAPPING":
    "Media source or selection changed during mapping; refresh and retry.",
  "error.reason.MEDIA_TITLE_FACET_CHANGE_UNSUPPORTED":
    "Changing a title facet is not supported because titles cannot move between libraries.",
  "error.reason.MEDIA_TITLE_IMAGE_CONTENT_TYPE_UNSUPPORTED":
    "Unsupported title image content type.",
  "error.reason.MEDIA_TITLE_IMAGE_HOST_UNAPPROVED":
    "The title image host is not an approved artwork provider.",
  "error.reason.MEDIA_TITLE_IMAGE_REDIRECT_FORBIDDEN":
    "Title image redirects are not allowed.",
  "error.reason.MEDIA_TITLE_IMAGE_TOO_LARGE":
    "The title image is larger than the maximum allowed size.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_CREDENTIALS_FORBIDDEN":
    "Title image URL must not include credentials.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_EMPTY":
    "Title image URL must not be empty.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_HOST_REQUIRED":
    "Title image URL must include a host.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_INVALID": "Invalid title image URL.",
  "error.reason.MEDIA_TITLE_IMAGE_URL_SCHEME_UNSUPPORTED":
    "Title image URL must use http or https.",
  "error.reason.MEDIA_TITLE_MERGE_BLOCKED":
    "The selected titles cannot be merged.",
  "error.reason.MEDIA_TITLE_NAME_EMPTY": "Title name cannot be empty.",
  "error.reason.MEDIA_TITLE_SLUG_AMBIGUOUS":
    "The title slug maps to multiple titles.",
  "error.reason.MEDIA_TITLE_TAG_LIMIT_EXCEEDED":
    "The title has reached its tag limit.",
  "error.reason.MEDIA_TITLE_TAG_NOT_FOUND": "The title tag could not be found.",
  "error.reason.MEDIA_TITLE_UPDATE_EMPTY":
    "At least one title field must be provided.",
  "error.reason.MEDIA_TRANSFER_DESTINATION_REQUIRED":
    "A transfer needs both a destination library and a destination root.",
  "error.reason.MEDIA_VIDEO_NOT_FOUND":
    "No video stream was found in the selected media.",
  "error.reason.NOTIFICATION_CHANNELS_CANNOT_REFERENCE_MEDIA_SERVER_CONNECTIONS":
    "Notification channels cannot reference media server connections.",
  "error.reason.NOTIFICATION_CHANNEL_DISABLED":
    "Notification channel is disabled.",
  "error.reason.NOTIFICATION_CHANNEL_MEDIA_SERVER_CONNECTION_PROVIDER_DOES_NOT_MATCH_CHANNEL_TYPE":
    "Notification channel media server connection provider does not match channel type.",
  "error.reason.NOTIFICATION_CHANNEL_NAME_REQUIRED":
    "Channel name must not be empty.",
  "error.reason.NOTIFICATION_CHANNEL_NOT_FOUND":
    "The channel could not be found.",
  "error.reason.NOTIFICATION_CHANNEL_TYPE_INVALID": "Invalid channel type.",
  "error.reason.NOTIFICATION_CONFIGURATION_INVALID":
    "Notification configuration must be a JSON object.",
  "error.reason.NOTIFICATION_EVENT_TYPE_NOT_SUBSCRIBABLE":
    "Notification event type is not subscribable.",
  "error.reason.NOTIFICATION_EVENT_TYPE_UNKNOWN":
    "Unknown notification event type.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_DISABLED":
    "Media server connection is disabled.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_CONNECTION_NOT_FOUND":
    "Media server connection was not found.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_PROVIDERS_INVALID":
    "Media server notification providers must be targeted through media server connections.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_NOTIFICATION_TARGETS_INVALID":
    "Media server notification targets must be managed in Media Servers.",
  "error.reason.NOTIFICATION_MEDIA_SERVER_PROVIDER_INVALID":
    "The media server provider is invalid.",
  "error.reason.NOTIFICATION_PLEX_MEDIA_SERVER_BASE_URL_INVALID":
    "The Plex media server base URL is invalid.",
  "error.reason.NOTIFICATION_PLUGIN_CHANNEL_TYPE_NOT_FOUND":
    "No installed notification plugin handles this channel type.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_EVENT":
    "This notification provider does not support one of the selected events.",
  "error.reason.NOTIFICATION_PROVIDER_DOES_NOT_SUPPORT_TEST_NOTIFICATIONS":
    "This notification provider does not support test notifications.",
  "error.reason.NOTIFICATION_PROVIDER_REQUIRES":
    "This notification provider is missing a required setting.",
  "error.reason.NOTIFICATION_PROVIDER_UNAVAILABLE":
    "This notification provider is not available.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_NOT_FOUND":
    "The subscription could not be found.",
  "error.reason.NOTIFICATION_SUBSCRIPTION_TARGET_REQUIRED":
    "Notification subscription target is required.",
  "error.reason.NOTIFICATION_TARGET_ID_REQUIRED_TARGET_KIND":
    "A notification target id is required for this target kind.",
  "error.reason.NOTIFICATION_TARGET_KIND_INVALID":
    "Invalid notification target kind.",
  "error.reason.NOTIFICATION_TARGET_KIND_REQUIRED_WHEN_TARGET_ID_PROVIDED":
    "Notification target kind is required when target id is provided.",
  "error.reason.OAUTH_AUTHLESS_AUTHORIZATION_CODE_NO_LONGER_ALLOWED":
    "Authless authorization code is no longer allowed.",
  "error.reason.OAUTH_AUTHLESS_REFRESH_GRANT_NO_LONGER_ALLOWED":
    "Authless refresh grant is no longer allowed.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_BINDING_MISMATCH":
    "Authorization code binding mismatch.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_EXPIRED_ALREADY_USED":
    "Authorization code is expired or already used.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_INVALID":
    "Authorization code is invalid.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_SESSION_UNAVAILABLE":
    "Authorization code session is no longer valid.",
  "error.reason.OAUTH_AUTHORIZATION_CODE_UNAVAILABLE":
    "Authorization code is no longer valid.",
  "error.reason.OAUTH_CLIENT_DISABLED_UNAVAILABLE":
    "OAuth client is disabled or unavailable.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_REQUIRED":
    "OAuth client display name is required.",
  "error.reason.OAUTH_CLIENT_DISPLAY_NAME_TOO_LONG":
    "OAuth client display name must not exceed 120 characters.",
  "error.reason.OAUTH_CLIENT_NOT_FOUND": "The OAuth client could not be found.",
  "error.reason.OAUTH_CLIENT_UNKNOWN": "Unknown OAuth client.",
  "error.reason.OAUTH_CODE_CHALLENGE_INVALID":
    "The code_challenge must be a valid S256 base64url value.",
  "error.reason.OAUTH_CODE_CHALLENGE_METHOD_INVALID":
    "The code_challenge_method must be S256.",
  "error.reason.OAUTH_CODE_VERIFIER_INVALID":
    "The code_verifier must be 43 to 128 RFC 7636 unreserved characters.",
  "error.reason.OAUTH_CUSTOM_OAUTH_REDIRECT_URIS_INVALID":
    "Custom OAuth redirect URIs must be absolute HTTPS URLs without credentials.",
  "error.reason.OAUTH_GRANT_REVOKED_UNAVAILABLE":
    "OAuth grant is revoked or unavailable.",
  "error.reason.OAUTH_INVALID_SCOPE":
    "The requested authorization scope is not supported.",
  "error.reason.OAUTH_JELLYFIN_CONNECTION_AMBIGUOUS":
    "More than one Jellyfin connection matches. Choose a connection.",
  "error.reason.OAUTH_PKCE_VERIFICATION_FAILED": "PKCE verification failed.",
  "error.reason.OAUTH_REDIRECT_URIS_INVALID":
    "OAuth redirect URIs must be unique.",
  "error.reason.OAUTH_REDIRECT_URI_FRAGMENT_FORBIDDEN":
    "The redirect_uri must not contain a fragment.",
  "error.reason.OAUTH_REDIRECT_URI_INVALID": "Invalid OAuth redirect URI.",
  "error.reason.OAUTH_REDIRECT_URI_NOT_ALLOWED_OAUTH_CLIENT":
    "The redirect_uri is not allowed for this OAuth client.",
  "error.reason.OAUTH_REDIRECT_URI_REQUIRED":
    "At least one OAuth redirect URI is required.",
  "error.reason.OAUTH_REFRESH_TOKEN_CLIENT_MISMATCH":
    "Refresh token client mismatch.",
  "error.reason.OAUTH_REFRESH_TOKEN_INVALID": "Refresh token is invalid.",
  "error.reason.OAUTH_REFRESH_TOKEN_REUSED": "Refresh token was reused.",
  "error.reason.OAUTH_REFRESH_TOKEN_REVOKED": "Refresh token is revoked.",
  "error.reason.OAUTH_REFRESH_TOKEN_SESSION_UNAVAILABLE":
    "Refresh token session is no longer valid.",
  "error.reason.OAUTH_TOKEN_MALFORMED": "OAuth token is malformed.",
  "error.reason.OAUTH_USER_NO_LONGER_EXISTS": "OAuth user no longer exists.",
  "error.reason.PLUGIN_ALREADY_INSTALLED": "This plugin is already installed.",
  "error.reason.PLUGIN_ALREADY_VERSION_SELECTED_RELEASE":
    "The plugin is already at the selected release's version.",
  "error.reason.PLUGIN_ARCHIVE_EXTRACTOR_CONFLICT":
    "Multiple enabled archive extraction plugins support this format. Disable one in Settings → Plugins.",
  "error.reason.PLUGIN_ARCHIVE_PATH_OUTSIDE_ROOT":
    "The archive plugin path is outside the allowed root.",
  "error.reason.PLUGIN_ARCHIVE_PATH_UNSAFE":
    "The archive plugin path is not a safe relative path.",
  "error.reason.PLUGIN_ARTIFACT_DIGEST_REQUIRED":
    "The plugin artifact must include at least one digest.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECTS_NOT_ALLOWED":
    "Redirects are not allowed for this plugin artifact.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_DID_NOT_INCLUDE_LOCATION_HEADER":
    "A plugin artifact redirect did not include a Location header.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_HEADER":
    "A plugin artifact redirect included an invalid Location header.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_INCLUDED_INVALID_LOCATION_URL":
    "A plugin artifact redirect included an invalid Location URL.",
  "error.reason.PLUGIN_ARTIFACT_REDIRECT_LIMIT_EXCEEDED":
    "The plugin artifact download was redirected too many times.",
  "error.reason.PLUGIN_ARTIFACT_UNTRUSTED":
    "The plugin artifact could not be trusted.",
  "error.reason.PLUGIN_BLOCKED_VERSION_SCRYER_SO_CANNOT_TESTED":
    "This plugin is blocked on this version of Scryer, so it cannot be tested.",
  "error.reason.PLUGIN_BROTLI_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Plugin brotli decompression is not compiled into this target.",
  "error.reason.PLUGIN_BUNDLED_PLUGIN":
    "This is a bundled plugin; uninstall any downloaded override before uploading a local build.",
  "error.reason.PLUGIN_CANNOT_REVERT_BUILT_PLUGIN_NO_BUNDLED_DEFINITION_UNAVAILABLE":
    "Cannot revert this built-in plugin because no bundled definition is available.",
  "error.reason.PLUGIN_CANNOT_UNINSTALL_BUILT_PLUGINS":
    "Cannot uninstall built-in plugins; disable them instead.",
  "error.reason.PLUGIN_CATALOG_ARTIFACTS_MISSING":
    "Plugin catalog redirect did not contain any artifacts.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_CATALOG_VERSION_OUT_OF_RANGE":
    "A plugin catalog redirect's catalog_version must be greater than zero.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_DID_NOT_YIELD_USABLE_CATALOG":
    "Plugin catalog redirect did not yield a usable catalog.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_JSON_INVALID":
    "Invalid plugin catalog redirect JSON.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_OUT_OF_RANGE":
    "Plugin catalog redirect must include at least one artifact.",
  "error.reason.PLUGIN_CATALOG_REDIRECT_SCHEMA_UNSUPPORTED":
    "The plugin catalog redirect uses an unsupported schema.",
  "error.reason.PLUGIN_CATALOG_SCHEMA_UNSUPPORTED":
    "The plugin catalog uses an unsupported schema.",
  "error.reason.PLUGIN_CATALOG_V3_JSON_INVALID":
    "Invalid plugin catalog v3 JSON.",
  "error.reason.PLUGIN_CATALOG_VERSION_INVALID":
    "The catalog version is invalid.",
  "error.reason.PLUGIN_CATALOG_VERSION_OUT_OF_RANGE":
    "Plugin catalog version must be greater than zero.",
  "error.reason.PLUGIN_CHANGED_WHILE_RUNTIME_BEING_PREPARED":
    "Plugin changed while its runtime was being prepared.",
  "error.reason.PLUGIN_CLIENT_CONFIG_JSON_INVALID":
    "The download client settings are not valid.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_APPROVED_TIER_INVALID":
    "A community catalog source's approved tier must be verified_community.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_MUST_PUBLISH_EXACTLY_ONE_PLUGIN":
    "A community catalog source must publish exactly one plugin.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_PUBLISHED_PLUGIN":
    "The community catalog source published a plugin other than the one it was approved for.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SIGNER_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "The community catalog source's signer repository does not match its approved repository.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SOURCE_REPO_DOES_NOT_MATCH_APPROVED_REPO":
    "The community catalog source's source repository does not match its approved repository.",
  "error.reason.PLUGIN_COMMUNITY_CATALOG_SOURCE_SUPPORT_TIER_DOES_NOT_MATCH_APPROVED_TIER":
    "The community catalog source's support tier does not match its approved tier.",
  "error.reason.PLUGIN_COMMUNITY_RULE_PACK_PUBLISH_FORBIDDEN":
    "A community catalog source must not publish rule packs.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_ID_PLUGIN_CATALOG_DUPLICATED":
    "The plugin catalog lists the same community source id more than once.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_NESTING_FORBIDDEN":
    "A community catalog source must not publish nested community sources.",
  "error.reason.PLUGIN_COMMUNITY_SOURCE_SUPPORT_TIER_INVALID":
    "A community source's support tier must be verified_community.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_DIFFERS_PERSISTED_METADATA":
    "Component descriptor differs from its persisted metadata.",
  "error.reason.PLUGIN_COMPONENT_DESCRIPTOR_MISMATCH":
    "Initialized component descriptor differs from embedded metadata.",
  "error.reason.PLUGIN_COMPONENT_REPLACEMENT_CHANGED_PLUGIN_IDENTITY":
    "Component replacement changed plugin identity.",
  "error.reason.PLUGIN_COMPONENT_UPGRADE_BLOCKED":
    "The plugin upgrade is blocked by installed components.",
  "error.reason.PLUGIN_DECOMPRESSED_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "The decompressed payload exceeds its maximum size.",
  "error.reason.PLUGIN_DECOMPRESSED_SIZE_LIMIT_EXCEEDS_PLATFORM_S_MAXIMUM_BUFFER_SIZE":
    "The decompressed size limit exceeds this platform's maximum buffer size.",
  "error.reason.PLUGIN_DESCRIPTOR_ID_MISMATCH":
    "The downloaded plugin's descriptor id does not match the registry id.",
  "error.reason.PLUGIN_DIGEST_ALGORITHM_REQUIRED":
    "Digest algorithm is missing.",
  "error.reason.PLUGIN_DIGEST_MISMATCH":
    "The plugin artifact's blake3 digest does not match.",
  "error.reason.PLUGIN_DIGEST_STRING_INVALID": "The digest string is invalid.",
  "error.reason.PLUGIN_DIGEST_VALUE_INVALID":
    "The digest value must be hexadecimal.",
  "error.reason.PLUGIN_DIGEST_VALUE_REQUIRED": "Digest value is missing.",
  "error.reason.PLUGIN_DOES_NOT_INCLUDE_BLAKE3_DIGEST":
    "The plugin artifact does not include a blake3 digest.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PLUGIN_TYPE_BUT_REGISTRY_EXPECTS":
    "The downloaded plugin's plugin type does not match what the registry expects.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_PROVIDER_TYPE_BUT_REGISTRY_EXPECTS":
    "The downloaded plugin's provider type does not match what the registry expects.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_SDK_VERSION_BUT_SELECTED_RELEASE":
    "The downloaded plugin's SDK version does not match the selected release.",
  "error.reason.PLUGIN_DOWNLOADED_PLUGIN_VERSION_BUT_SELECTED_RELEASE":
    "The downloaded plugin's version does not match the selected release.",
  "error.reason.PLUGIN_FIELD_REQUIRED": "A required field is empty.",
  "error.reason.PLUGIN_GITHUB_OWNER_REQUIRED": "GitHub owner is missing.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_INVALID":
    "GitHub repository must include owner and repo.",
  "error.reason.PLUGIN_GITHUB_REPOSITORY_URL_INVALID":
    "Invalid GitHub repository URL.",
  "error.reason.PLUGIN_GITHUB_REPO_NAME_REQUIRED":
    "GitHub repo name is missing.",
  "error.reason.PLUGIN_ID_PLUGIN_CATALOG_DUPLICATED":
    "The plugin catalog lists the same plugin id more than once.",
  "error.reason.PLUGIN_INDEXER_HOST_FORBIDDEN":
    "The indexer host is not allowed for this instance.",
  "error.reason.PLUGIN_INSTALLED_PACK_VERSION_INVALID":
    "Invalid installed pack version.",
  "error.reason.PLUGIN_INSTALLED_PLUGIN_SETTINGS_DESCRIPTOR_UNAVAILABLE":
    "Installed plugin settings descriptor is unavailable.",
  "error.reason.PLUGIN_INSTALLED_VERSION_INVALID":
    "The installed version is invalid.",
  "error.reason.PLUGIN_INVALID_PERSISTED_DESCRIPTOR_JSON":
    "The plugin's stored descriptor is invalid.",
  "error.reason.PLUGIN_LIST_LINKED_ACCOUNT_REQUIRED":
    "List provider reads only a member's own lists and needs that member's linked account.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_NOT_UTF_8":
    "Manual plugin catalog is not UTF-8.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_CATALOG_SOURCE_MISSING_GITHUB_REPO":
    "The manual plugin catalog source is missing its GitHub repository.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_MISSING_SOURCE_REPO":
    "The manual plugin is missing its source repository.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPOSITORIES_INVALID":
    "Manual plugin repositories must be hosted on github.com.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_MUST_PUBLISH_EXACTLY_ONE_PLUGIN_ENTRY":
    "A manual plugin repository must publish exactly one plugin entry.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_NO_SDK_COMPATIBLE_RELEASE":
    "The manual plugin repository has no SDK-compatible release.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_REPO_PUBLISHED_PLUGIN_SOURCE_REPO":
    "The manual plugin repository published a plugin from a different source repository.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_FILE_NAME_REQUIRED":
    "Manual plugin upload file name is required.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_INVALID":
    "Manual plugin upload must be a .wasm or .wasm.zst file.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_PAYLOAD_INVALID":
    "Manual plugin upload payload is not valid base64.",
  "error.reason.PLUGIN_MANUAL_PLUGIN_UPLOAD_REQUIRES_EXPLICIT_RISK_ACKNOWLEDGEMENT":
    "Manual plugin upload requires explicit risk acknowledgement.",
  "error.reason.PLUGIN_MISSING_PERSISTED_DESCRIPTOR_JSON":
    "The plugin is missing its stored descriptor.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_ALGORITHM":
    "The plugin is missing its stored WASM digest algorithm.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_DIGEST_VALUE":
    "The plugin is missing its stored WASM digest value.",
  "error.reason.PLUGIN_MISSING_PERSISTED_WASM_PAYLOAD":
    "The plugin is missing its stored WASM payload.",
  "error.reason.PLUGIN_MISSING_USABLE_BLAKE3_DIGEST":
    "The plugin artifact is missing a usable blake3 digest.",
  "error.reason.PLUGIN_MUST_USE_SUPPORTED_ALGORITHM_HEX_DIGEST":
    "A digest must use a supported <algorithm>:<hex> format.",
  "error.reason.PLUGIN_NETWORK_ENDPOINT_RESOLUTION_FAILED":
    "The indexer's configured endpoints could not be resolved.",
  "error.reason.PLUGIN_NEWZNAB_PROFILE_INVALID":
    "The selected Newznab provider profile is invalid.",
  "error.reason.PLUGIN_NOT_AVAILABLE_PLUGIN_CATALOG_NOT_FOUND":
    "This plugin is not available from the plugin catalog.",
  "error.reason.PLUGIN_NO_LONGER_HOST_COMPATIBLE_RELEASE_SCRYER_VERSION":
    "The plugin no longer has a release compatible with this Scryer version.",
  "error.reason.PLUGIN_NO_LONGER_INSTALLED_NOT_FOUND":
    "This plugin is no longer installed.",
  "error.reason.PLUGIN_OFFICIAL_NZBGEEK_PLUGIN_NOT_AVAILABLE_BUILTIN_MIGRATION_NOT_FOUND":
    "The official NZBgeek plugin is not available for the migration from the built-in indexer.",
  "error.reason.PLUGIN_PAYLOAD_EXCEEDS_MAXIMUM_SIZE_BYTES":
    "The payload exceeds its maximum size.",
  "error.reason.PLUGIN_PAYLOAD_TOO_LARGE_VALIDATE_DECOMPRESSED_SIZE":
    "The payload is too large to validate its decompressed size.",
  "error.reason.PLUGIN_PROVIDER_TYPE_RESERVED_FIRST_PARTY_CODE":
    "This provider type is reserved for first-party code.",
  "error.reason.PLUGIN_PROXY_CONFIGURATION_NOT_FOUND":
    "Proxy configuration was not found.",
  "error.reason.PLUGIN_PROXY_DISABLED_DOWNLOAD_CLIENT":
    "Proxy is disabled for this download client.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_BYTES_OUT_OF_RANGE":
    "A plugin release artifact's size must be greater than zero.",
  "error.reason.PLUGIN_RELEASE_ARTIFACT_INVALID":
    "A plugin release artifact must include wasm_digests.",
  "error.reason.PLUGIN_RELEASE_DUPLICATE_ARTIFACT_VARIANT_ENCODING_ROWS":
    "A plugin release has duplicate artifact variant and encoding rows.",
  "error.reason.PLUGIN_RELEASE_INVALID_MAX_SCRYER_VERSION":
    "A plugin release has an invalid max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_INVALID_MIN_SCRYER_VERSION":
    "A plugin release has an invalid min_scryer_version.",
  "error.reason.PLUGIN_RELEASE_MIN_SCRYER_VERSION_GREATER_MAX_SCRYER_VERSION":
    "A plugin release has a min_scryer_version greater than its max_scryer_version.",
  "error.reason.PLUGIN_RELEASE_OUT_OF_RANGE":
    "A release must include at least one artifact.",
  "error.reason.PLUGIN_RELEASE_VERSION_INVALID":
    "The plugin release version is invalid.",
  "error.reason.PLUGIN_RELEASE_VERSION_PLUGIN_DUPLICATED":
    "A plugin lists the same release version more than once.",
  "error.reason.PLUGIN_REQUESTS_HOST_PROCESS_CAPABILITY_WHICH_RESERVED_OFFICIAL_PLUGINS":
    "The plugin requests the host-process capability, which is reserved for official plugins.",
  "error.reason.PLUGIN_REQUIRED_PLUGIN_SETTING_REQUIRED":
    "Required plugin setting is missing.",
  "error.reason.PLUGIN_RESOURCE_NOT_FOUND": "This plugin is not installed.",
  "error.reason.PLUGIN_RULE_PACK_CATALOG_CHANGED_DURING_DOWNLOAD":
    "Rule pack catalog changed during download.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_DUPLICATE_RULE_ID":
    "The rule pack contains a duplicate rule id.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_NO_RULES":
    "The rule pack contains no rules.",
  "error.reason.PLUGIN_RULE_PACK_CONTAINS_RULE_REQUIRED_FIELDS_MISSING":
    "The rule pack contains a rule with required fields missing.",
  "error.reason.PLUGIN_RULE_PACK_DOES_NOT_MATCH_CATALOG_ID_VERSION":
    "The rule pack does not match the catalog id and version.",
  "error.reason.PLUGIN_RULE_PACK_EMPTY":
    "The rule pack has an empty required field.",
  "error.reason.PLUGIN_RULE_PACK_ID_PLUGIN_CATALOG_DUPLICATED":
    "The plugin catalog lists the same rule pack id more than once.",
  "error.reason.PLUGIN_RULE_PACK_INVALID_MIN_SCRYER_VERSION":
    "A rule pack has an invalid min_scryer_version.",
  "error.reason.PLUGIN_RULE_PACK_NOT_FOUND": "Rule pack was not found.",
  "error.reason.PLUGIN_RULE_PACK_NO_COMPATIBLE_ARTIFACT":
    "The rule pack has no compatible artifact.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_INVALID":
    "A rule pack release must include rule_pack_digests.",
  "error.reason.PLUGIN_RULE_PACK_RELEASE_VERSION_DUPLICATED":
    "A rule pack lists the same release version more than once.",
  "error.reason.PLUGIN_RULE_PACK_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "The rule pack's selected artifact has an unsupported encoding.",
  "error.reason.PLUGIN_RULE_PACK_USES_UNSUPPORTED_SCHEMA_VERSION":
    "The rule pack uses an unsupported schema version.",
  "error.reason.PLUGIN_SDK_CONSTRAINT_PLUGIN_INVALID":
    "A plugin has an invalid sdk_constraint.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_BYTES_MISMATCH":
    "The plugin's selected artifact is not the size the catalog lists.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_TOO_LARGE_VALIDATE_BYTES":
    "The plugin's selected artifact is too large to validate.",
  "error.reason.PLUGIN_SELECTED_ARTIFACT_UNSUPPORTED_ENCODING":
    "The plugin's selected artifact has an unsupported encoding.",
  "error.reason.PLUGIN_SETTING_UNKNOWN": "Unknown plugin setting.",
  "error.reason.PLUGIN_SETTING_VALUE_INVALID": "Invalid plugin setting value.",
  "error.reason.PLUGIN_SIGNATURE_VERIFICATION_NOT_COMPILED_INTO_TARGET":
    "Plugin signature verification is not compiled into this target.",
  "error.reason.PLUGIN_SIGNER_REPO_DOES_NOT_MATCH_SOURCE_REPO":
    "The plugin's signer repository does not match its source repository.",
  "error.reason.PLUGIN_SUBTITLE_CONFIG_NOT_OBJECT":
    "The subtitle provider settings must be a JSON object.",
  "error.reason.PLUGIN_SUBTITLE_HOST_BINDING_REQUIRED":
    "The subtitle provider is missing a required host binding.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_FILENAME_REQUIRED":
    "The subtitle input path must name a file.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LARGE":
    "The subtitle input exceeds the size limit.",
  "error.reason.PLUGIN_SUBTITLE_INPUT_TOO_LONG":
    "The subtitle input exceeds the duration limit.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_FILENAME_REQUIRED":
    "The subtitle sync path must name a file.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_NOT_FILE":
    "Subtitle sync plugin output is not a regular file.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_OUTSIDE_DIRECTORY":
    "Subtitle sync plugin output escapes the output directory.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_PATH_MISMATCH":
    "The subtitle sync plugin returned an unexpected output path.",
  "error.reason.PLUGIN_SUBTITLE_SYNC_OUTPUT_TOO_LARGE":
    "The subtitle sync output exceeds the size limit.",
  "error.reason.PLUGIN_TEST_CONNECTION_UNSUPPORTED":
    "Test connection is not supported for this client type.",
  "error.reason.PLUGIN_TYPE_BUILT_PREPARATION_UNSUPPORTED":
    "This plugin type is not supported for built-in preparation.",
  "error.reason.PLUGIN_TYPE_BUILT_RESTORE_UNSUPPORTED":
    "This plugin type is not supported for built-in restore.",
  "error.reason.PLUGIN_TYPE_RUNTIME_REMOVAL_UNSUPPORTED":
    "This plugin type is not supported for runtime removal.",
  "error.reason.PLUGIN_TYPE_RUNTIME_UPSERT_UNSUPPORTED":
    "This plugin type is not supported for runtime install or update.",
  "error.reason.PLUGIN_URL_INVALID":
    "The URL is invalid; it must use http or https.",
  "error.reason.PLUGIN_USES_UNSUPPORTED_DIGEST_ALGORITHM":
    "The digest uses an unsupported algorithm.",
  "error.reason.PLUGIN_WASM_ARTIFACT_TOO_LARGE":
    "The plugin's WASM artifact is larger than the 128 MiB limit.",
  "error.reason.PLUGIN_ZSTD_COMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Plugin zstd compression is not compiled into this target.",
  "error.reason.PLUGIN_ZSTD_DECOMPRESSION_NOT_COMPILED_INTO_TARGET":
    "Plugin zstd decompression is not compiled into this target.",
  "error.reason.PORTS_ARTIFACT_DOWNLOAD_UNSUPPORTED":
    "Artifact download is not supported by this client.",
  "error.reason.PORTS_CACHED_JPEG_ENCODING_UNAVAILABLE":
    "Cached JPEG encoding is unavailable.",
  "error.reason.PORTS_CATEGORY_OUT_OF_RANGE":
    "Category must be at most 255 bytes without control characters.",
  "error.reason.PORTS_CLIENT_ROUTING_DISCOVERY_UNSUPPORTED":
    "Client routing discovery is unsupported.",
  "error.reason.PORTS_DISC_TITLE_SELECTION_UNSUPPORTED_ANALYZER":
    "Disc title selection is unsupported by this analyzer.",
  "error.reason.PORTS_INDEXER_CONFIGURATION_NOT_FOUND":
    "Indexer configuration was not found.",
  "error.reason.PORTS_INDEXER_SETTINGS_CHANGED_DURING_VALIDATION":
    "Indexer settings changed during validation; reload and try again.",
  "error.reason.PORTS_MULTIPLE_TITLES_FOUND_SLUG_LOOKUP":
    "Multiple titles found for slug lookup.",
  "error.reason.PORTS_SELECT_DOWNLOAD_CLIENT": "Select a download client.",
  "error.reason.PORTS_STRUCTURAL_DIAGNOSTICS_UNSUPPORTED_ANALYZER":
    "Structural diagnostics are unsupported by this analyzer.",
  "error.reason.QUALITY_FILE_NOT_FOUND": "Selected file was not found.",
  "error.reason.QUALITY_FILE_SCORE_EVALUATION_FAILED":
    "File score evaluation failed; previous evaluation retained.",
  "error.reason.QUALITY_FILE_SCORING_INPUTS_CHANGED":
    "File scoring inputs changed; refresh again.",
  "error.reason.QUALITY_MEDIA_FILE_NOT_FOUND": "Media file was not found.",
  "error.reason.QUALITY_MEDIA_TITLE_NOT_FOUND": "Media title was not found.",
  "error.reason.QUALITY_SCORE_REFRESH_BELONGS_ANOTHER_USER":
    "Score refresh belongs to another user.",
  "error.reason.QUALITY_SCORE_REFRESH_QUEUE_FULL":
    "Score refresh queue is full.",
  "error.reason.QUALITY_SCORE_REFRESH_USER_NO_LONGER_EXISTS":
    "Score refresh user no longer exists.",
  "error.reason.QUALITY_SEASON_NOT_FOUND": "Selected season was not found.",
  "error.reason.QUALITY_SELECT_BETWEEN_1_1000_FILES_SEASONS_TITLES":
    "Select between 1 and 1000 files, seasons, or titles.",
  "error.reason.QUALITY_TITLE_NOT_FOUND": "Selected title was not found.",
  "error.reason.RELEASE_TOKEN_EXPIRED":
    "The search results expired. Search again.",
  "error.reason.RELEASE_TOKEN_INVALID":
    "The release selection could not be verified. Search again.",
  "error.reason.REQUEST_RULE_ENGINE_BUILD_FAILED":
    "Failed to build the request rules engine.",
  "error.reason.REQUEST_RULE_FIELD_REQUIRED": "A required field is empty.",
  "error.reason.REQUEST_RULE_LEASE_OUT_OF_RANGE":
    "A lease must be from 1 to 3650 days (ten years), or forever.",
  "error.reason.REQUEST_RULE_LIBRARY_FACET_MISMATCH":
    "Library facet does not match requested media facet.",
  "error.reason.REQUEST_RULE_LIBRARY_NOT_FOUND": "Library was not found.",
  "error.reason.REQUEST_RULE_DECISION_READ_FORBIDDEN":
    "You may not read this request's decision.",
  "error.reason.REQUEST_RULE_MEDIA_REQUESTS_INVALID":
    "Media requests must include SMG external identifiers.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_ID_REQUIRED":
    "Media request id is required.",
  "error.reason.REQUEST_RULE_MEDIA_REQUEST_NOT_FOUND":
    "Media request was not found.",
  "error.reason.REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED":
    "This rule reads facts about specific people, so saving it needs permission to manage permissions. Ask an administrator to save it, or rewrite the rule without those facts.",
  "error.reason.REQUEST_RULE_TAG_LIMIT_EXCEEDED":
    "A request may carry at most 16 tags.",
  "error.reason.REQUEST_RULE_RULE_EVALUATION_FAILED": "Rule evaluation failed.",
  "error.reason.REQUEST_RULE_COMPILE_FAILED": "Rule failed to compile.",
  "error.reason.REQUEST_RULE_RULE_VALIDATION_FAILED": "Rule validation failed.",
  "error.reason.REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND":
    "Sample library was not found.",
  "error.reason.REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND":
    "Sample requester was not found.",
  "error.reason.REQUEST_RULE_SET_NOT_FOUND": "Request rule set was not found.",
  "error.reason.REQUEST_RULE_TAG_TOO_LONG":
    "A tag may be at most 64 characters long.",
  "error.reason.REQUEST_RULE_TAG_CONTAINS_UNSUPPORTED_CHARACTER":
    "A tag contains an unsupported character; use letters, digits, '.', '_', '-', or spaces.",
  "error.reason.REQUEST_RULE_TAG_REQUIRED": "Tag must not be empty.",
  "error.reason.REQUEST_RULE_TAG_USES_RESERVED_PREFIX":
    "A tag may not start with the reserved prefix 'scryer:'.",
  "error.reason.RULE_AUTOMATIC_RULE_PACK_UPDATES_REQUIRE_STABLE_PATCH_INSTALLED_MAJOR_MINOR":
    "Automatic rule pack updates require a stable patch on the installed major/minor.",
  "error.reason.RULE_BUNDLED_RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Bundled rule pack installation conflicted with another change.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_CONTAINS_NO_TEMPLATES":
    "Bundled TRaSH pack contains no templates.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_INVALID": "Invalid bundled TRaSH pack.",
  "error.reason.RULE_BUNDLED_TRASH_PACK_UNSUPPORTED_IDENTITY_SCHEMA":
    "Bundled TRaSH pack has an unsupported identity or schema.",
  "error.reason.RULE_CANNOT_ADOPT_DUPLICATE_LEGACY_LOCALE_RULES":
    "Cannot adopt duplicate legacy locale rules for this template.",
  "error.reason.RULE_COPYING_TRACKED_RULE_REQUIRES_DISABLING_SOURCE":
    "Copying a tracked rule requires disabling its source.",
  "error.reason.RULE_COPY_DISABLES_SOURCE_REQUIRES_COPY_SOURCE_RULE_SET":
    "Turning off the original rule needs a rule to copy from.",
  "error.reason.RULE_ENABLED_TEMPLATES_INVALID":
    "Enabled templates must be unique members of the selected pack.",
  "error.reason.RULE_EPISODE_CANNOT_SELECTED_WHEN_TESTING_MOVIE_RULE":
    "An episode cannot be selected when testing a movie rule.",
  "error.reason.RULE_EPISODE_DOES_NOT_BELONG_TITLE":
    "The episode does not belong to this title.",
  "error.reason.RULE_EPISODE_NOT_FOUND": "Episode was not found.",
  "error.reason.RULE_EPISODE_REQUIRED_WHEN_TESTING_SERIES_ANIME_RULE":
    "An episode is required when testing a series or anime rule.",
  "error.reason.RULE_FAILED_BUILD_RULES_ENGINE":
    "Failed to build rules engine.",
  "error.reason.RULE_INDEXER_LANGUAGES_TOO_LARGE_SCORING_PREVIEW":
    "Indexer languages are too large for a scoring preview.",
  "error.reason.RULE_INPUT_RETIRED": "The rule uses a retired input field.",
  "error.reason.RULE_MANAGED_CONVENIENCE_SETTING":
    "This rule is managed by a convenience setting. Change the setting instead of editing the rule directly.",
  "error.reason.RULE_MANAGED_LOCALE_FILTER_FORBIDDEN":
    "Managed TRaSH Guides locale packs use their predefined locale policy and cannot be filtered.",
  "error.reason.RULE_MANAGED_TRACKED_RULES_INVALID":
    "Managed or tracked rules must be copied before editing.",
  "error.reason.RULE_MEDIA_FILE_DOES_NOT_COVER_EPISODE":
    "The media file does not cover this episode.",
  "error.reason.RULE_MEDIA_FILE_NOT_FOUND":
    "This media file was not found on the title.",
  "error.reason.RULE_ONLY_ONE_ENABLED_RULE_MAY_USE_EXCLUSIVE_GROUP":
    "Only one enabled rule may use an exclusive group.",
  "error.reason.RULE_PACK_ALREADY_INSTALLED":
    "This rule pack is already installed.",
  "error.reason.RULE_PACK_FACET_INVALID": "The rule pack facet is invalid.",
  "error.reason.RULE_PACK_INSTALLATION_CONFLICTED_ANOTHER_CHANGE":
    "Rule pack installation conflicted with another change.",
  "error.reason.RULE_PACK_PRIORITY_TEMPLATE_ID_DUPLICATED":
    "Duplicate rule pack priority template ID.",
  "error.reason.RULE_PACK_SETTINGS_REFERENCE_UNKNOWN_REMOVED_TEMPLATE":
    "Rule pack settings reference an unknown or removed template.",
  "error.reason.RULE_PACK_TEMPLATE_ID_DUPLICATED":
    "Duplicate rule pack template ID.",
  "error.reason.RULE_PACK_UPDATE_INVALID":
    "Rule pack update must be a newer version.",
  "error.reason.RULE_PACK_UP_TO_DATE": "The rule pack is already up to date.",
  "error.reason.RULE_PACK_VERSION_DIGEST_DID_NOT_MATCH_VERIFIED_CATALOG_RELEASE":
    "Rule pack version or digest did not match the verified catalog release.",
  "error.reason.RULE_PREVIEW_CANNOT_EDIT_COPY_RULE_SAME_TIME":
    "A preview cannot edit and copy a rule at the same time.",
  "error.reason.RULE_PREVIEW_REQUIRES_EITHER_DRAFT_SAVED_RULE_SET":
    "A preview requires either a draft or a saved rule set.",
  "error.reason.RULE_PUBLISHED_INVALID":
    "Published at must be an RFC 2822 or RFC 3339 timestamp.",
  "error.reason.RULE_RELEASE_NAME_TOO_LARGE_SCORING_PREVIEW":
    "Release name is too large for a scoring preview.",
  "error.reason.RULE_RULES_PACK_CANNOT_COPIED":
    "Rules from this pack cannot be copied.",
  "error.reason.RULE_SET_FIELD_REQUIRED":
    "At least one rule set field must be provided.",
  "error.reason.RULE_SET_NOT_FOUND": "Rule set was not found.",
  "error.reason.RULE_SET_NOT_TRACKED_RULE_PACK":
    "Rule set is not tracked by a rule pack.",
  "error.reason.RULE_SIZE_BYTES_CANNOT_NEGATIVE":
    "Size bytes cannot be negative.",
  "error.reason.RULE_SOURCE_INVALID": "The rule source is invalid.",
  "error.reason.RULE_SOURCE_USES_RETIRED_FIELDS":
    "Rule source uses retired fields.",
  "error.reason.RULE_STORED_MEDIA_FILE_SCORED_OWN_SIZE_LISTING_FACTS":
    "A stored media file is scored from its own size and listing facts; size and listing inputs apply only to a release name.",
  "error.reason.RULE_TAG_FILTER_ONLY_APPLIES_MANAGED_RULE_SETS":
    "A tag filter only applies to managed rule sets.",
  "error.reason.RULE_TARGETS_PERSON": "Request rules cannot target a person.",
  "error.reason.RULE_TESTING_SAVED_RULE_CANNOT_INCLUDE_DRAFT_EDIT_COPY_CONTEXT":
    "Testing a saved rule cannot include a draft, edit, or copy context.",
  "error.reason.RULE_TEST_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_NOT_BOTH":
    "Test either a release name or a stored media file, not both.",
  "error.reason.RULE_TITLE_EITHER_RELEASE_NAME_STORED_MEDIA_FILE_REQUIRED":
    "Title and either a release name or a stored media file are required.",
  "error.reason.RULE_TITLE_REQUIRED": "A title is required.",
  "error.reason.RULE_TRACKED_COMMUNITY_PACK":
    "This rule is tracked by a community pack. Change its settings through the tracked pack so membership revisions remain atomic, or copy it to customize its content.",
  "error.reason.RULE_TRACKED_RULE_PACK_AUTOMATIC_UPDATES_DISABLED":
    "Tracked rule pack automatic updates are disabled.",
  "error.reason.RULE_TRACKED_RULE_PACK_CHANGED":
    "Tracked rule pack changed; reload and retry.",
  "error.reason.RULE_TRACKED_RULE_PACK_NOT_FOUND":
    "Tracked rule pack was not found.",
  "error.reason.RULE_TRACKED_RULE_REQUIRED": "A tracked rule is missing.",
  "error.reason.RULE_VALIDATION_ERROR": "Rule validation error.",
  "error.reason.RULE_VALIDATION_FAILED": "Rule validation failed.",
  "error.reason.RULE_VERSION_INVALID":
    "The version is not a valid semantic version.",
  "error.reason.RULE_VOTES_CANNOT_NEGATIVE": "Votes cannot be negative.",
  "error.reason.SCRIPTS_SCHEDULE_INVALID": "The script schedule is invalid.",
  "error.reason.STANDBY_NOT_FOUND": "This saved candidate no longer exists.",
  "error.reason.STANDBY_NOT_AVAILABLE":
    "This saved candidate is no longer available. Refresh the list and try again.",
  "error.reason.STANDBY_NOT_QUEUEABLE":
    "The saved release could not be queued. It remains available to retry.",
  "error.reason.STANDBY_RELEASE_BLOCKLISTED":
    "This release is on the title's blocklist. Remove it from the blocklist to queue it.",
  "error.reason.STANDBY_ALREADY_ACTIVE":
    "This release is already in the download queue.",
  "error.reason.STANDBY_TITLE_BUSY":
    "Another search or queue action on this title is running. Try again when it finishes.",
  "error.reason.SECURITY_ACCOUNT_NO_PASSWORD_SET":
    "Account has no password set.",
  "error.reason.SECURITY_ACTOR_CAPABILITY_CLAIM_UNKNOWN":
    "Unknown actor capability claim.",
  "error.reason.SECURITY_ADMIN_DISABLED_SCRYER_DISABLE_DEFAULT_ADMIN":
    "Admin is disabled by SCRYER_DISABLE_DEFAULT_ADMIN; remove that setting and restart before using the default administrator.",
  "error.reason.SECURITY_ADMIN_PASSWORD_REQUIRED":
    "Admin password is required.",
  "error.reason.SECURITY_ADMIN_RESET_PASSWORD_REQUIRED":
    "SCRYER_ADMIN_PASSWORD_RESET requires SCRYER_ADMIN_PASSWORD or SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_ADMIN_USERNAME_REQUIRED":
    "Admin username is required.",
  "error.reason.SECURITY_ALTERNATIVE_LOCAL_ADMIN_REQUIRED":
    "SCRYER_DISABLE_DEFAULT_ADMIN requires another enabled local full administrator with a usable password.",
  "error.reason.SECURITY_ANONYMOUS_RESERVED_AUTHLESS_AUDIT_ATTRIBUTION":
    "Anonymous is reserved for authless audit attribution.",
  "error.reason.SECURITY_AUTHENTICATION_SESSION_INVALIDATED":
    "Authentication session was invalidated.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENCRYPTED_REQUIRES_PASSWORD":
    "This backup bundle is encrypted and requires a password.",
  "error.reason.SECURITY_BACKUP_BUNDLE_ENTRY_TYPE_UNSUPPORTED":
    "This backup holds something other than files and folders, so it cannot be restored.",
  "error.reason.SECURITY_BACKUP_BUNDLE_INVALID":
    "The backup bundle is invalid.",
  "error.reason.SECURITY_BACKUP_BUNDLE_NOT_FOUND":
    "Backup bundle was not found.",
  "error.reason.SECURITY_BACKUP_BUNDLE_SCRATCH_SPACE_LOW":
    "There is not enough free disk space to unpack this backup for restore.",
  "error.reason.SECURITY_BACKUP_BUNDLE_STILL_BEING_CREATED":
    "Backup bundle is still being created.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TABLE_SET_DOES_NOT_MATCH_CURRENT_RESTORE_CATALOG":
    "The backup's tables do not match what this version of Scryer can restore.",
  "error.reason.SECURITY_BACKUP_BUNDLE_TOO_MANY_ENTRIES":
    "This backup holds more entries than a Scryer backup has, so it cannot be restored.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MANIFEST_INCOMPLETE":
    "The backup checksum manifest is incomplete.",
  "error.reason.SECURITY_BACKUP_CHECKSUM_MISMATCH":
    "A backup checksum does not match.",
  "error.reason.SECURITY_BACKUP_CREATION_FAILED":
    "The backup could not be created.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_SUBJECT_UNKNOWN":
    "Unknown backup download subject.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_FILENAME_DOES_NOT_MATCH_REQUEST":
    "Backup download token filename does not match request.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_INVALID":
    "Invalid backup download token.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_KIND_INVALID":
    "Invalid backup download token kind.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Backup download token subject does not match actor.",
  "error.reason.SECURITY_BACKUP_DOWNLOAD_TOKEN_SUBJECT_EMPTY":
    "Backup download token subject is empty.",
  "error.reason.SECURITY_BACKUP_ENCRYPTION_METADATA_INVALID":
    "Backup encryption metadata is invalid.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_CONFIGURED_ENCRYPTION_MASTER_KEY":
    "Backup export requires a configured encryption master key.",
  "error.reason.SECURITY_BACKUP_EXPORT_REQUIRES_NON_EMPTY_PASSWORD":
    "Backup export requires a non-empty password.",
  "error.reason.SECURITY_BACKUP_FILENAME_INVALID": "Invalid backup filename.",
  "error.reason.SECURITY_BACKUP_FORMAT_VERSION_UNSUPPORTED":
    "This backup format version is not supported.",
  "error.reason.SECURITY_BACKUP_MANIFEST_INVALID":
    "Backup manifest is invalid.",
  "error.reason.SECURITY_BACKUP_MANIFEST_MISSING": "Backup manifest missing.",
  "error.reason.SECURITY_BACKUP_METADATA_NOT_FOUND":
    "Backup metadata was not found.",
  "error.reason.SECURITY_BACKUP_PART_PATH_ESCAPES_BUNDLE_ROOT":
    "Backup part path escapes the bundle root.",
  "error.reason.SECURITY_BACKUP_PART_PATH_INVALID":
    "Backup part path must be a regular file.",
  "error.reason.SECURITY_BACKUP_PART_PATH_UNREADABLE":
    "Backup part path is unreadable.",
  "error.reason.SECURITY_BACKUP_PASSWORD_REQUIRED_FULL_BACKUPS":
    "Backup password is required for full backups.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_INVALID":
    "Backup secrets payload is invalid.",
  "error.reason.SECURITY_BACKUP_SECRETS_PAYLOAD_MISSING":
    "Backup secrets payload missing.",
  "error.reason.SECURITY_BOOTSTRAP_ADMINISTRATOR_NO_USABLE_CREDENTIALS":
    "Bootstrap administrator has no usable credentials.",
  "error.reason.SECURITY_BOOTSTRAP_ADMIN_PASSWORD_REQUIRED":
    "New bootstrap administrator requires SCRYER_ADMIN_PASSWORD or SCRYER_ADMIN_PASSWORD_FILE.",
  "error.reason.SECURITY_CANNOT_CHANGE_LOGIN_STATUS_CURRENT_USER":
    "Cannot change login status for the current user.",
  "error.reason.SECURITY_CANNOT_CREATE_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Cannot create admin while SCRYER_DISABLE_DEFAULT_ADMIN is true.",
  "error.reason.SECURITY_CANNOT_DELETE_CURRENT_USER":
    "Cannot delete current user.",
  "error.reason.SECURITY_CANNOT_DELETE_DEFAULT_ADMIN":
    "Cannot delete the default admin; disable its login instead.",
  "error.reason.SECURITY_CANNOT_DELETE_LAST_FULL_ADMINISTRATOR":
    "Cannot delete the last full administrator.",
  "error.reason.SECURITY_CANNOT_DEMOTE_LAST_FULL_ADMINISTRATOR":
    "Cannot demote the last full administrator.",
  "error.reason.SECURITY_CANNOT_DISABLE_ADMIN_WITHOUT_ANOTHER_USABLE_ADMINISTRATOR":
    "Cannot disable admin without another usable administrator.",
  "error.reason.SECURITY_CANNOT_DISABLE_LAST_USABLE_FULL_ADMINISTRATOR":
    "Cannot disable the last usable full administrator.",
  "error.reason.SECURITY_CANNOT_PROVISION_SELECT_ADMIN_WHILE_SCRYER_DISABLE_DEFAULT_ADMIN_TRUE":
    "Cannot provision or select admin while SCRYER_DISABLE_DEFAULT_ADMIN is true.",
  "error.reason.SECURITY_CANNOT_REMOVE_OWN_USER_MANAGEMENT_PERMISSION_MANAGEMENT_ACCESS":
    "Cannot remove your own user-management or permission-management access.",
  "error.reason.SECURITY_CANNOT_RESET_OWN_AUTHENTICATION_FACTORS":
    "Cannot reset your own authentication factors.",
  "error.reason.SECURITY_CANNOT_RESOLVE_BACKUP_DOWNLOAD_SIGNING_KEY_ACTOR":
    "Cannot resolve the backup download signing key for this user.",
  "error.reason.SECURITY_CANNOT_RESOLVE_RELEASE_CANDIDATE_SIGNING_KEY_ACTOR":
    "Cannot resolve the release candidate signing key for this user.",
  "error.reason.SECURITY_CONNECTION_DISABLED":
    "This sign-in connection is disabled.",
  "error.reason.SECURITY_CONNECTION_NOT_CONFIGURED":
    "This sign-in connection is not configured for external sign-in.",
  "error.reason.SECURITY_COULD_NOT_ALLOCATE_SCRYER_USERNAME_EXTERNAL_ACCOUNT":
    "Could not allocate a Scryer username for the external account.",
  "error.reason.SECURITY_CREDENTIALS_INVALID": "Invalid credentials.",
  "error.reason.SECURITY_CREDENTIALS_UNAVAILABLE": "Credentials unavailable.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INCORRECT":
    "Current password is incorrect.",
  "error.reason.SECURITY_CURRENT_PASSWORD_INVALID": "Invalid current password.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED":
    "Current password is required.",
  "error.reason.SECURITY_CURRENT_PASSWORD_REQUIRED_REAUTHENTICATION":
    "Current password is required for reauthentication.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Discoverable passkey credential changed during authentication.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_RESOLVED_USER":
    "Discoverable passkey credential does not belong to the resolved user.",
  "error.reason.SECURITY_DISCOVERABLE_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Discoverable passkey credential was not found.",
  "error.reason.SECURITY_EMBY_ACCOUNT_ALREADY_LINKED_INVITED":
    "Emby account is already linked or invited.",
  "error.reason.SECURITY_EMBY_CONNECTION_NO_VERIFIED_SERVER_IDENTITY":
    "Emby connection has no verified server identity.",
  "error.reason.SECURITY_EMBY_CONNECT_SIGN_DISABLED_CONNECTION":
    "Emby Connect sign-in is disabled for this connection.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SAVED_INTEGRATION_API_KEY":
    "Emby invites require a saved integration API key.",
  "error.reason.SECURITY_EMBY_INVITES_REQUIRE_SELECTING_EMBY_USER_PICKER":
    "Emby invites require selecting an Emby user from the picker.",
  "error.reason.SECURITY_EMBY_SIGN_FAILED": "Emby sign-in failed.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_HEADER_TRUNCATED":
    "Encrypted backup header is truncated.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_HEADER_TRUNCATED":
    "Encrypted backup metadata header is truncated.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_METADATA_TRUNCATED":
    "Encrypted backup metadata is truncated.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_INVALID":
    "Encrypted backup payload length is invalid.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_LENGTH_TRUNCATED":
    "Encrypted backup payload length is truncated.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_PAYLOAD_TRUNCATED_INVALID":
    "Encrypted backup payload is truncated or invalid.",
  "error.reason.SECURITY_ENCRYPTED_BACKUP_VERSION_UNSUPPORTED":
    "This encrypted backup version is not supported.",
  "error.reason.SECURITY_EXTERNALLY_MANAGED_USERS_CANNOT_SET_SCRYER_PASSWORD":
    "Externally managed users cannot set a Scryer password.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED":
    "External account is disabled.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_DISABLED_INVALID":
    "External account is disabled and must be repaired by an administrator.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_FOUND":
    "External account was not found.",
  "error.reason.SECURITY_EXTERNAL_ACCOUNT_NOT_INVITED":
    "External account is not invited.",
  "error.reason.SECURITY_FAILED_COMPUTE_NEXT_BACKUP_DAY":
    "Failed to compute next backup day.",
  "error.reason.SECURITY_FAILED_DECRYPT_BACKUP_BUNDLE":
    "Failed to decrypt backup bundle: wrong password or corrupted data.",
  "error.reason.SECURITY_FAILED_DERIVE_BACKUP_ENCRYPTION_KEY_PASSWORD":
    "Failed to derive backup encryption key from password.",
  "error.reason.SECURITY_FAILED_FINISH_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Failed to finish discoverable passkey authentication.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_AUTHENTICATION":
    "Failed to finish passkey authentication.",
  "error.reason.SECURITY_FAILED_FINISH_PASSKEY_REGISTRATION":
    "Failed to finish passkey registration.",
  "error.reason.SECURITY_FAILED_IDENTIFY_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Failed to identify discoverable passkey authentication.",
  "error.reason.SECURITY_FAILED_RESOLVE_CONFIGURED_LOCAL_BACKUP_TIME":
    "Failed to resolve the configured local backup time.",
  "error.reason.SECURITY_FAILED_START_DISCOVERABLE_PASSKEY_AUTHENTICATION":
    "Failed to start discoverable passkey authentication.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_AUTHENTICATION":
    "Failed to start passkey authentication.",
  "error.reason.SECURITY_FAILED_START_PASSKEY_REGISTRATION":
    "Failed to start passkey registration.",
  "error.reason.SECURITY_JELLYFIN_ACCOUNT_ALREADY_LINKED_INVITED":
    "Jellyfin account is already linked or invited.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_AUTHORIZATION_CHANGED":
    "Jellyfin connection authorization changed.",
  "error.reason.SECURITY_JELLYFIN_CONNECTION_UNAVAILABLE":
    "Jellyfin connection is unavailable.",
  "error.reason.SECURITY_JELLYFIN_CREDENTIALS_INVALID":
    "Invalid Jellyfin credentials.",
  "error.reason.SECURITY_JELLYFIN_INVITES_REQUIRE_SELECTING_JELLYFIN_USER_PICKER":
    "Jellyfin invites require selecting a Jellyfin user from the picker.",
  "error.reason.SECURITY_JELLYFIN_INVITE_API_KEY_REQUIRED":
    "Jellyfin invites require a saved Jellyfin API key so Scryer can resolve the immutable user id.",
  "error.reason.SECURITY_JELLYFIN_LINK_AUTHORIZATION_CHANGED":
    "Jellyfin link authorization changed.",
  "error.reason.SECURITY_JELLYFIN_USER_ID_INVALID":
    "Jellyfin user ID is invalid.",
  "error.reason.SECURITY_JELLYFIN_USER_VERIFICATION_FAILED":
    "Jellyfin user verification failed.",
  "error.reason.SECURITY_LAST_EXTERNAL_LOGIN_REMOVAL_FORBIDDEN":
    "Cannot unlink the last external login without a local password or passkey.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_ALREADY_USED":
    "Login verification challenge was already used.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_EXPIRED":
    "Login verification challenge has expired.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_INVALIDATED":
    "Login verification challenge was invalidated.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_CHALLENGE_UNAVAILABLE":
    "Login verification challenge is unavailable.",
  "error.reason.SECURITY_LOGIN_VERIFICATION_USER_UNAVAILABLE":
    "Login verification user is unavailable.",
  "error.reason.SECURITY_MALFORMED_BACKUP_DOWNLOAD_TOKEN":
    "Malformed backup download token.",
  "error.reason.SECURITY_MALFORMED_TOKEN": "Malformed token.",
  "error.reason.SECURITY_MANUAL_BACKUP_ALREADY_RUNNING":
    "A manual backup is already running.",
  "error.reason.SECURITY_NEW_PASSWORD_MUST_DIFFER_TEMPORARY_PASSWORD":
    "New password must differ from the temporary password.",
  "error.reason.SECURITY_NOT_ENABLED":
    "This sign-in provider is not enabled for this use.",
  "error.reason.SECURITY_OAUTH_CLIENT_UNAVAILABLE":
    "OAuth client is unavailable.",
  "error.reason.SECURITY_OAUTH_GRANT_UNAVAILABLE":
    "OAuth grant is not eligible for Jellyfin linking.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "OAuth tokens cannot carry actor capabilities.",
  "error.reason.SECURITY_OAUTH_TOKENS_CANNOT_CARRY_APP_PERMISSIONS":
    "OAuth tokens cannot carry app permissions.",
  "error.reason.SECURITY_OAUTH_TOKEN_CLAIMS_INVALID":
    "Invalid OAuth token claims.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_NOT_CONFIGURED":
    "Passkey authentication is not configured.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_RESPONSE_PAYLOAD_INVALID":
    "Invalid passkey authentication response payload.",
  "error.reason.SECURITY_PASSKEY_AUTHENTICATION_UNAVAILABLE_WHILE_FORM_LOGIN_DISABLED":
    "Passkey authentication is unavailable while form login is disabled.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_CURRENT_USER":
    "Passkey challenge does not belong to the current user.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Passkey challenge does not belong to this login verification.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_EXPIRED":
    "Passkey challenge has expired.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_ACTOR_BOUND":
    "Passkey challenge is not actor-bound.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_AUTHENTICATION_CEREMONY":
    "Passkey challenge is not an authentication ceremony.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_FOUND":
    "Passkey challenge was not found.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_NOT_REGISTRATION_CEREMONY":
    "Passkey challenge is not a registration ceremony.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_SESSION_INVALIDATED":
    "Passkey challenge session has been invalidated.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_AUTHENTICATION_CEREMONY":
    "Passkey challenge stored an authentication ceremony.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_STORED_REGISTRATION_CEREMONY":
    "Passkey challenge stored a registration ceremony.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_AUTHENTICATION_PURPOSE":
    "Passkey challenge has an unexpected authentication purpose.",
  "error.reason.SECURITY_PASSKEY_CHALLENGE_UNEXPECTED_REGISTRATION_PURPOSE":
    "Passkey challenge has an unexpected registration purpose.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_CHANGED_DURING_AUTHENTICATION":
    "Passkey credential changed during authentication.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_CHALLENGE_USER":
    "Passkey credential does not belong to the challenge user.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_DOES_NOT_BELONG_LOGIN_VERIFICATION":
    "Passkey credential does not belong to this login verification.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_ID_ALREADY_REGISTERED":
    "A passkey with this credential id is already registered.",
  "error.reason.SECURITY_PASSKEY_CREDENTIAL_NOT_FOUND":
    "Passkey credential was not found.",
  "error.reason.SECURITY_PASSKEY_FACTOR_UNAVAILABLE":
    "Passkey factor is no longer available.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_CHALLENGE_BELONGS_ANOTHER_USER":
    "Passkey reauthentication challenge belongs to another user.",
  "error.reason.SECURITY_PASSKEY_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Passkey reauthentication is unavailable for this account.",
  "error.reason.SECURITY_PASSKEY_REGISTRATION_RESPONSE_PAYLOAD_INVALID":
    "Invalid passkey registration response payload.",
  "error.reason.SECURITY_PASSWORD_CHANGE_ENROLLMENT_TOKEN_CLAIMS_INVALID":
    "Invalid password-change enrollment token claims.",
  "error.reason.SECURITY_PASSWORD_HASH_VERSION_UNSUPPORTED":
    "Unsupported password hash version.",
  "error.reason.SECURITY_PASSWORD_OUT_OF_RANGE":
    "Password must be at least {{minLength}} characters.",
  "error.passwordLengthRequirement":
    "Password does not meet the configured length requirement.",
  "error.reason.SECURITY_PASSWORD_REAUTHENTICATION_UNAVAILABLE_ACCOUNT":
    "Password reauthentication is unavailable for this account.",
  "error.reason.SECURITY_PASSWORD_REQUIRED": "Password is required.",
  "error.reason.SECURITY_PLEX_ACCOUNT_ALREADY_LINKED_INVITED":
    "Plex account is already linked or invited.",
  "error.reason.SECURITY_PLEX_INVITES_REQUIRE_SELECTING_PLEX_USER_PICKER":
    "Plex invites require selecting a Plex user from the picker.",
  "error.reason.SECURITY_PLEX_INVITE_TOKEN_REQUIRED":
    "Plex invites require a saved Plex token so Scryer can resolve the immutable user id.",
  "error.reason.SECURITY_PLEX_SERVER_DISCOVERY_REQUIRED_BEFORE_USING_PLEX_AUTH":
    "Plex server discovery is required before using Plex for auth.",
  "error.reason.SECURITY_PREPARED_BACKUP_DIRECTORY_CONTAINS_UNSUPPORTED_ENTRY":
    "The prepared backup directory contains an unsupported entry.",
  "error.reason.SECURITY_RECOVERY_ADMIN_LOGIN_MANAGED_ENVIRONMENT":
    "Recovery-admin login is managed by the environment.",
  "error.reason.SECURITY_RECOVERY_ADMIN_USER_EXTERNALLY_MANAGED_CANNOT_REPAIRED_LOCAL_LOGIN":
    "Recovery admin user is externally managed and cannot be repaired for local login.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_EXPIRED":
    "Release candidate expired; search again.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_EMPTY_EPISODE_SET_SCOPE":
    "Release candidate token has empty episode-set scope.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_KIND_INVALID":
    "Invalid release candidate token kind.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_COLLECTION_SCOPE_ID":
    "Release candidate token missing collection scope id.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SCOPE_ID":
    "Release candidate token missing episode scope id.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_EPISODE_SET_SCOPE_ID":
    "Release candidate token missing episode-set scope id.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_MISSING_SERIES_MOVIE_SCOPE_ID":
    "Release candidate token missing series movie scope id.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_HINT":
    "Release candidate token requires a source hint.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_REQUIRES_SOURCE_TITLE":
    "Release candidate token requires a source title.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SCOPE_DOES_NOT_MATCH_REQUEST":
    "Release candidate token scope does not match request.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_SUBJECT_DOES_NOT_MATCH_ACTOR":
    "Release candidate token subject does not match actor.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_TITLE_DOES_NOT_MATCH_REQUEST":
    "Release candidate token title does not match request.",
  "error.reason.SECURITY_RELEASE_CANDIDATE_TOKEN_UNKNOWN_SCOPE":
    "Release candidate token has unknown scope.",
  "error.reason.SECURITY_RELEASE_REPORTS_SEEDERS_BELOW_MINIMUM_INDEXER":
    "The release reports fewer seeders than the minimum for this indexer.",
  "error.reason.SECURITY_REQUESTED_LOGIN_VERIFICATION_FACTOR_UNAVAILABLE":
    "Requested login verification factor is unavailable.",
  "error.reason.SECURITY_RESERVED_INSTANCE_RECOVERY":
    "The username recovery-admin is reserved for instance recovery.",
  "error.reason.SECURITY_RESTRICTED_AUTHENTICATION_TOKENS_CANNOT_CARRY_ACTOR_CAPABILITIES":
    "Restricted authentication tokens cannot carry actor capabilities.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_CONFLICTS_EXISTING_USERNAME":
    "SCRYER_ADMIN_USERNAME conflicts with an existing username; use its exact stored spelling.",
  "error.reason.SECURITY_SCRYER_ADMIN_USERNAME_MUST_NAME_NON_RESERVED_LOCAL_ADMINISTRATOR":
    "SCRYER_ADMIN_USERNAME must name a non-reserved local administrator.",
  "error.reason.SECURITY_SELECTED_BOOTSTRAP_ACCOUNT_MUST_ALREADY_ENABLED_LOCAL_FULL_ADMINISTRATOR":
    "Selected bootstrap account must already be an enabled local full administrator; use recovery for lockouts.",
  "error.reason.SECURITY_SELECTED_EMBY_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Selected Emby user was not found on the configured server.",
  "error.reason.SECURITY_SELECTED_JELLYFIN_USER_NOT_FOUND_CONFIGURED_SERVER":
    "Selected Jellyfin user was not found on the configured server.",
  "error.reason.SECURITY_SELECTED_PLEX_USER_NOT_FOUND_CONFIGURED_ACCOUNT":
    "Selected Plex user was not found on the configured account.",
  "error.reason.SECURITY_SESSION_DURATION_OUT_OF_RANGE":
    "Session duration must be between 1 and 365 days.",
  "error.reason.SECURITY_TOKEN_INVALID": "Invalid token.",
  "error.reason.SECURITY_TOKEN_SUBJECT_NO_LONGER_EXISTS":
    "Token subject no longer exists.",
  "error.reason.SECURITY_TOKEN_SUBJECT_UNKNOWN": "Unknown token subject.",
  "error.reason.SECURITY_TOTP_ALREADY_ENABLED": "TOTP is already enabled.",
  "error.reason.SECURITY_TOTP_CHALLENGE_NOT_FOUND":
    "The TOTP challenge has expired or does not exist. Sign in again.",
  "error.reason.SECURITY_TOTP_ENROLLMENT_CHALLENGE_EXPIRED":
    "TOTP enrollment challenge has expired.",
  "error.reason.SECURITY_USERNAME_REQUIRED": "Username is required.",
  "error.reason.SECURITY_USER_ALREADY_EXISTS": "This user already exists.",
  "error.reason.SECURITY_USER_NOT_FOUND": "User was not found.",
  "error.reason.SECURITY_USE_CHANGE_OWN_PASSWORD_UPDATE_OWN_PASSWORD":
    "Change your own password from your profile, not from user management.",
  "error.reason.SECURITY_V2_PASSWORD_HASH_INVALID": "Invalid v2 password hash.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_CONNECTION_DID_NOT_MATCH_REQUESTED_CONNECTION":
    "Verified external identity connection did not match the requested connection.",
  "error.reason.SECURITY_VERIFIED_EXTERNAL_IDENTITY_PROVIDER_DID_NOT_MATCH_REQUESTED_PROVIDER":
    "Verified external identity provider did not match the requested provider.",
  "error.reason.SERVICES_ACTION_PERMISSION_DENIED":
    "You do not have permission to perform this action.",
  "error.reason.SERVICES_COMPLETED_DOWNLOAD_NOT_FOUND":
    "Completed download was not found.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ASSIGNED_PROXY_WHICH_DISABLED":
    "The download client is assigned a proxy that is disabled.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_ITEM_ID_REQUIRED":
    "Download client item id is required.",
  "error.reason.SERVICES_DOWNLOAD_CLIENT_REFERENCES_PROXY_CONFIGURATION_WHICH_NOT_FOUND":
    "This download client uses a proxy that no longer exists. Choose another proxy for it.",
  "error.reason.SERVICES_LIBRARY_ACCESS_DENIED":
    "You do not have access to this library.",
  "error.reason.SERVICES_MAINTENANCE_OPERATION_PROGRESS":
    "Maintenance operation in progress.",
  "error.reason.SERVICES_MOVIE_METADATA_RESPONSE_MISSING_TITLE_NOT_FOUND":
    "SMG returned no metadata for this movie.",
  "error.reason.SERVICES_TITLE_IDENTITY_REQUIRED":
    "A title identity is required.",
  "error.reason.SERVICES_TITLE_IDS_OUT_OF_RANGE": "Title ids must be positive.",
  "error.reason.SETTINGS_ACQUISITION_POLL_INTERVAL_OUT_OF_RANGE":
    "Acquisition poll interval must be at least 1 second.",
  "error.reason.SETTINGS_ACQUISITION_THRESHOLDS_CANNOT_NEGATIVE":
    "Acquisition thresholds cannot be negative.",
  "error.reason.SETTINGS_ACQUISITION_WALK_INTERVAL_OUT_OF_RANGE":
    "Acquisition walk interval must be at least 1 second.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_ANIME_LIBRARY":
    "Anime-specific settings require an anime library.",
  "error.reason.SETTINGS_ANIME_SPECIFIC_SETTINGS_REQUIRE_SCOPE_ANIME":
    "Anime-specific settings require scope anime.",
  "error.reason.SETTINGS_AUDIO_LANGUAGE_UNKNOWN":
    "That audio language is not one Scryer recognizes.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUPS_REQUIRE_BACKUP_KEY":
    "Automatic backups require a backup key.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_CLEARED_WHILE_AUTOMATIC_BACKUPS_DISABLED":
    "The automatic backup key cannot be cleared while automatic backups are on. Turn off automatic backups first.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_CANNOT_REPLACED_CLEARED_SAME_REQUEST":
    "Automatic backup key cannot be replaced and cleared in the same request.",
  "error.reason.SETTINGS_AUTOMATIC_BACKUP_KEY_OUT_OF_RANGE":
    "Automatic backup key must be at least 8 non-whitespace characters.",
  "error.reason.SETTINGS_BACKUP_PATH_INVALID":
    "Backup path must be a directory.",
  "error.reason.SETTINGS_BACKUP_PATH_NOT_WRITABLE":
    "Backup path is not writable.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_GLOBAL_DEFAULT":
    "Cannot remove this quality profile because it is the global default.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_ALLOWS_REQUESTS":
    "Cannot remove this quality profile because a library allows it for requests.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_LIBRARY_REFERENCES":
    "Cannot remove this quality profile because a library uses it.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_NOT_CONFIGURED":
    "Cannot remove this quality profile because it is the configured profile for a media type.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_PENDING_MEDIA_REQUEST_S_REFERENCE":
    "Cannot remove this quality profile because pending media requests use it.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_TITLE_S_REFERENCE":
    "Cannot remove this quality profile because titles use it.",
  "error.reason.SETTINGS_CANNOT_SAVE_RESET_TRUSTED_PROXIES_TOGETHER":
    "Cannot save and reset trusted proxies together.",
  "error.reason.SETTINGS_CATALOG_VIEW_COLUMNS_INVALID":
    "Catalog view columns must match the saved device class and facet.",
  "error.reason.SETTINGS_CERTIFICATE_BUNDLE_EMPTY":
    "Trusted certificate bundle did not contain a readable X.509 certificate.",
  "error.reason.SETTINGS_CHANGE_DEFAULT_ADMIN_PASSWORD_BEFORE_ENABLING_FORM_LOGIN":
    "Change the default admin password before enabling form login.",
  "error.reason.SETTINGS_CONFIGURE_ENABLED_FULL_ADMINISTRATOR_LOGIN_BEFORE_ENABLING_FORM_LOGIN":
    "Configure an enabled full administrator login before enabling form login.",
  "error.reason.SETTINGS_CONVERGENCE_PER_CYCLE_SCOPE_CEILING_OUT_OF_RANGE":
    "Convergence per-cycle scope ceiling must be at least 1.",
  "error.reason.SETTINGS_DEFAULT_LIBRARY_NOT_FOUND":
    "This media type has no default library.",
  "error.reason.SETTINGS_DEFAULT_MOVIE_AVAILABILITY_INVALID":
    "Default movie availability must be one of announced, in_cinemas or released.",
  "error.reason.SETTINGS_DELAY_PROFILE_ID_REQUIRED":
    "Delay profile id is required.",
  "error.reason.SETTINGS_DELAY_PROFILE_NAMES_UNKNOWN_LIBRARY":
    "A delay profile names an unknown library.",
  "error.reason.SETTINGS_DELAY_PROFILE_NOT_FOUND":
    "Delay profile was not found.",
  "error.reason.SETTINGS_DOWNLOAD_CLIENT_ROUTING_ENTRY_REQUIRES_CLIENT_ID":
    "Each download client routing entry must name a download client.",
  "error.reason.SETTINGS_EACH_TRUSTED_CERTIFICATE_ENTRY_INVALID":
    "Each trusted certificate entry must contain exactly one X.509 certificate.",
  "error.reason.SETTINGS_FAILED_CREATE_BACKUP_DIRECTORY":
    "Failed to create backup directory.",
  "error.reason.SETTINGS_FAILED_PARSE_TRAILING_PEM_CONTENT_TRUSTED_CERTIFICATE":
    "Failed to parse trailing PEM content for trusted certificate.",
  "error.reason.SETTINGS_FAILED_PARSE_TRUSTED_CERTIFICATE_PEM_BLOCK":
    "Failed to parse trusted certificate PEM block.",
  "error.reason.SETTINGS_FAILED_REMOVE_BACKUP_PATH_PROBE":
    "Failed to remove backup path probe.",
  "error.reason.SETTINGS_FORM_LOGIN_REQUIRED_DEFAULT_ADMIN_DISABLED":
    "Form login cannot be turned off while SCRYER_DISABLE_DEFAULT_ADMIN is true, because running without login uses the default admin account; remove that setting and restart first.",
  "error.reason.SETTINGS_HISTORY_RETENTION_DAYS_OUT_OF_RANGE":
    "History retention days must be at least 1.",
  "error.reason.SETTINGS_IMAGE_CACHE_MAXIMUM_SIZE_OUT_OF_RANGE":
    "Image cache maximum size must be at least 1 MiB.",
  "error.reason.SETTINGS_INDEXER_ROUTING_ENTRY_REQUIRES_INDEXER_ID":
    "Each indexer routing entry must name an indexer.",
  "error.reason.SETTINGS_LANGUAGE_OUT_OF_RANGE":
    "Language must be a language code of at most 16 letters, digits or hyphens.",
  "error.reason.SETTINGS_LIBRARY_ACCESS_DENIED":
    "You do not have access to this library.",
  "error.reason.SETTINGS_LIBRARY_NOT_FOUND": "Library was not found.",
  "error.reason.SETTINGS_LIMIT_REQUIRED_OUT_OF_RANGE":
    "Limit is required and must be greater than zero.",
  "error.reason.SETTINGS_MEDIA_SETTING_CHANGE_REQUIRED":
    "At least one media setting change is required.",
  "error.reason.SETTINGS_METADATA_LANGUAGE_INVALID":
    "Metadata language must be one of eng, spa, fra, deu, ita, por, kor, zho, jpn, nld, ces, or rus.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_ONLY_VALID_ANIME_LIBRARIES":
    "Monitor Specials & OVAs is only available for anime libraries.",
  "error.reason.SETTINGS_MONITOR_SPECIALS_NOT_VALID_FOR_MOVIES":
    "Monitor Specials is not available for movies.",
  "error.reason.SETTINGS_MOVIES_TABLE_SETTINGS_CANNOT_INCLUDE_EPISODES_COLUMN":
    "Movies table settings cannot include the episodes column.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_MOVIE_LIBRARY":
    "Movie availability settings require a movie library.",
  "error.reason.SETTINGS_MOVIE_AVAILABILITY_SETTINGS_REQUIRE_SCOPE_MOVIE":
    "Movie availability settings require scope movie.",
  "error.reason.SETTINGS_MOVIE_RELEASE_MARKET_INVALID":
    "Movie release market must be a two-letter ISO-3166 country code.",
  "error.reason.SETTINGS_MUST_ABSOLUTE_PATH_COMMAND_NAME_WITHOUT_PATH_SEPARATORS":
    "The interpreter must be an absolute path or a command name without path separators.",
  "error.reason.SETTINGS_MUST_RRGGBB_HEX_COLOR":
    "The color must be a #RRGGBB hex color.",
  "error.reason.SETTINGS_PASSWORD_MINIMUM_LENGTH_OUT_OF_RANGE":
    "Password minimum length must be at least 8.",
  "error.reason.SETTINGS_PERMISSIONS_CHOWN_GROUP_SETTING_VALUE_INVALID":
    "The permissions group is invalid: its numeric group id is out of range.",
  "error.reason.SETTINGS_PERSONA_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Choose a persona when this setting does not inherit from global.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME":
    "Write .plexmatch on Import is only available for series and anime.",
  "error.reason.SETTINGS_PLEXMATCH_WRITE_IMPORT_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Write .plexmatch on Import is only available for series and anime libraries.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED": "A quality profile is required.",
  "error.reason.SETTINGS_PROFILE_ID_REQUIRED_WHEN_INHERIT_GLOBAL_FALSE":
    "Choose a quality profile when this setting does not inherit from global.",
  "error.reason.SETTINGS_QUALITY_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "Two quality profile ids differ only by letter case.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_AMBIGUOUS_PROFILE_IDS_DIFFER_ONLY_ASCII_CASE":
    "This quality profile id is ambiguous because profile ids differ only by letter case.",
  "error.reason.SETTINGS_QUALITY_PROFILE_ID_REQUIRED":
    "Quality profile id is required.",
  "error.reason.SETTINGS_QUALITY_PROFILE_NOT_FOUND":
    "Quality profile was not found.",
  "error.reason.SETTINGS_QUALITY_PROFILE_UNKNOWN":
    "The quality profile is unknown.",
  "error.reason.SETTINGS_RECYCLE_BIN_FREE_SPACE_THRESHOLD_OUT_OF_RANGE":
    "The recycle bin's free space threshold is out of range.",
  "error.reason.SETTINGS_RECYCLE_BIN_PATH_UNSAFE":
    "The recycle bin path is unsafe or overlaps managed media.",
  "error.reason.SETTINGS_RECYCLE_BIN_RETENTION_OUT_OF_RANGE":
    "Recycle bin retention must be between 1 and 3650 days.",
  "error.reason.SETTINGS_REQUEST_QUALITY_PROFILE_UNKNOWN":
    "A request quality profile is unknown.",
  "error.reason.SETTINGS_RE_CONVERGE_BACKSTOP_CANNOT_NEGATIVE":
    "Re-converge backstop cannot be negative.",
  "error.reason.SETTINGS_ROOT_FOLDER_PATH_REQUIRED":
    "Root folder path is required.",
  "error.reason.SETTINGS_ROOT_REQUIRED":
    "At least one root folder is required.",
  "error.reason.SETTINGS_SEASON_FOLDERS_ONLY_VALID_SERIES_ANIME_LIBRARIES":
    "Season folders are only valid for series and anime libraries.",
  "error.reason.SETTINGS_SEASON_FOLDER_TEMPLATES_ONLY_SUPPORTED_SERIES_ANIME":
    "Season folder templates are only supported for series and anime.",
  "error.reason.SETTINGS_SESSION_DURATION_OUT_OF_RANGE":
    "Session duration must be between 1 and 365 days.",
  "error.reason.SETTINGS_SETTING_VALUE_INVALID":
    "This setting value is invalid. A permissions mask takes a 3 or 4 digit octal number.",
  "error.reason.SETTINGS_SOURCE_REQUIRED": "Source is required.",
  "error.reason.SETTINGS_SUBTITLE_MINIMUM_SCORE_PERCENTAGES_OUT_OF_RANGE":
    "Subtitle minimum score percentages must be between 0 and 100.",
  "error.reason.SETTINGS_SUBTITLE_SEARCH_INTERVAL_OUT_OF_RANGE":
    "Subtitle search interval must be at least 1 hour.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_MAX_OFFSET_CANNOT_NEGATIVE":
    "Subtitle sync max offset cannot be negative.",
  "error.reason.SETTINGS_SUBTITLE_SYNC_THRESHOLD_PERCENTAGES_OUT_OF_RANGE":
    "Subtitle sync threshold percentages must be between 0 and 100.",
  "error.reason.SETTINGS_TABLE_COLUMN_ORDER_OUT_OF_RANGE":
    "Table column order must be greater than or equal to 0.",
  "error.reason.SETTINGS_TABLE_COLUMN_UNSUPPORTED":
    "A table column is not supported.",
  "error.reason.SETTINGS_TITLE_IMAGE_CACHE_REFRESH_ALREADY_RUNNING":
    "Title image cache refresh is already running.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_INVALID":
    "Trusted certificate bundle must contain PEM-encoded X.509 certificates.",
  "error.reason.SETTINGS_TRUSTED_CERTIFICATE_BUNDLE_MAY_ONLY_CONTAIN_X_509_CERTIFICATE_PEM_BLOCKS":
    "Trusted certificate bundle may only contain X.509 certificate PEM blocks.",
  "error.reason.SETTINGS_UI_ALL_FACETS_HIDDEN":
    "At least one media type must stay visible.",
  "error.reason.SETTINGS_ALL_FACETS_DISABLED":
    "At least one media type must stay on.",
  "error.reason.SETTINGS_FACET_DISABLED":
    "This media type is turned off for this instance.",
  "error.reason.SETTINGS_UI_TABLE_COLUMN_SETTING_COLUMN_DUPLICATED":
    "A table's column settings list the same column more than once.",
  "error.reason.SETTINGS_VIEW_QUALITY_PROFILES_PERMISSION_DENIED":
    "You do not have permission to view quality profiles.",
  "error.reason.SETTINGS_VIEW_RECYCLE_BIN_SETTINGS_PERMISSION_DENIED":
    "You do not have permission to view recycle bin settings.",
  "error.reason.SETTINGS_VIEW_VERIFICATION_SETTINGS_PERMISSION_DENIED":
    "You do not have permission to view verification settings.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_DOES_NOT_SUPPORT_SUBTITLE_ARCHIVE_FORMAT":
    "Archive plugin does not support this subtitle archive format.",
  "error.reason.SUBTITLES_ARCHIVE_PLUGIN_OUTPUT_ESCAPED_OUTPUT_ROOT":
    "Archive plugin output escaped output root.",
  "error.reason.SUBTITLES_ARCHIVE_SUBTITLE_NOT_FOUND":
    "Subtitle archive did not contain a supported subtitle file.",
  "error.reason.SUBTITLES_EXISTING_SUBTITLE_NOT_DOWNLOADED":
    "A subtitle Scryer did not download is already at that path. It was left in place.",
  "error.reason.SUBTITLES_FILE_TOO_SMALL_SUBTITLE_FILE_HASH":
    "File too small for subtitle file hash.",
  "error.reason.SUBTITLES_MEDIA_FILE_NOT_FOUND": "Media file was not found.",
  "error.reason.SUBTITLES_NO_ENABLED_SUBTITLE_PROVIDERS_NOT_CONFIGURED":
    "No enabled subtitle providers are configured.",
  "error.reason.SUBTITLES_PROFILE_CUTOFF_NOT_IN_PROFILE":
    "The cutoff must be one of the profile's languages.",
  "error.reason.SUBTITLES_PROFILE_DEFAULT_NOT_DELETABLE":
    "The default subtitle profile cannot be deleted.",
  "error.reason.SUBTITLES_PROFILE_IN_USE":
    "This subtitle profile is still assigned to a library or title.",
  "error.reason.SUBTITLES_PROFILE_NAME_REQUIRED":
    "A subtitle profile needs a name.",
  "error.reason.SUBTITLES_PROFILE_NAME_TAKEN":
    "Another subtitle profile already has this name.",
  "error.reason.SUBTITLES_PROFILE_NOT_FOUND": "Subtitle profile was not found.",
  "error.reason.SUBTITLES_SIDECAR_SYMLINK_FORBIDDEN":
    "Subtitle sidecar must not be a symlink.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_CONTAINS_TOO_MANY_FILES":
    "Subtitle archive contains too many files.",
  "error.reason.SUBTITLES_SUBTITLE_ARCHIVE_MULTIPLE_EQUALLY_RANKED_SUBTITLE_FILES":
    "Subtitle archive has multiple equally ranked subtitle files.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACTS_CONTAIN_TOO_MANY_FILES":
    "Subtitle artifacts contain too many files.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXCEEDS_NESTING_INPUT_LIMITS":
    "Subtitle artifact exceeds nesting or input limits.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_EXPANDS_BEYOND_BYTE_LIMIT":
    "The subtitle artifact expands beyond the 128 MiB limit.",
  "error.reason.SUBTITLES_SUBTITLE_ARTIFACT_FORMAT_UNSUPPORTED":
    "Unsupported subtitle artifact format.",
  "error.reason.SUBTITLES_SUBTITLE_FORMAT_UNSUPPORTED":
    "Unsupported subtitle format.",
  "error.reason.SUBTITLES_SUBTITLE_LANGUAGE_CODE_INVALID":
    "Invalid subtitle language code.",
  "error.reason.SUBTITLES_SUBTITLE_PLUGIN_PROVIDER_TYPE_NOT_FOUND":
    "No installed subtitle plugin handles this provider type.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_FIELD_REQUIRED":
    "At least one subtitle provider config field must be provided.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_JSON_INVALID":
    "The subtitle provider settings must be a valid JSON object.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NAME_REQUIRED":
    "Subtitle provider config name must not be empty.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_CONFIG_NOT_FOUND":
    "Subtitle provider config was not found.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_NOT_NOT_FOUND":
    "This subtitle provider is not configured.",
  "error.reason.SUBTITLES_SUBTITLE_PROVIDER_TYPE_REQUIRED":
    "Subtitle provider type must not be empty.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_CHANGED_DURING_CONTENT_PROBE":
    "Subtitle sidecar changed during content probe.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_EXCEEDS_CONTENT_PROBE_SIZE_LIMIT":
    "Subtitle sidecar exceeds content probe size limit.",
  "error.reason.SUBTITLES_SUBTITLE_SIDECAR_INVALID":
    "Subtitle sidecar must be a regular file.",
  "error.reason.SUBTITLES_TITLE_NOT_FOUND": "Title was not found.",
  "error.reason.TITLE_NOT_FOUND": "The title could not be found.",
  "error.reason.WORKFLOW_ACQUISITION_RECEIPT_REQUIRED":
    "Lifecycle Search requires an accepted receipt for its acquisition job run.",
  "error.reason.WORKFLOW_CLEANUP_IDENTITY_REQUIRED":
    "Manual cleanup requires title and facet.",
  "error.reason.WORKFLOW_DOWNLOAD_AWAITING_RETRY_RECONCILIATION":
    "Download is awaiting retry reconciliation.",
  "error.reason.WORKFLOW_DOWNLOAD_BINDING_CHANGED_DURING_RETRY":
    "Download binding changed during retry; reconciliation required.",
  "error.reason.WORKFLOW_DOWNLOAD_IDENTITY_UNRESOLVED":
    "This download has no stable identity yet; its sources stay held.",
  "error.reason.WORKFLOW_DOWNLOAD_RETRY_OWNERSHIP_LOST":
    "Download retry no longer owns this job.",
  "error.reason.WORKFLOW_DOWNLOAD_SUBMISSION_NOT_FOUND":
    "The download submission could not be found.",
  "error.reason.WORKFLOW_IMPORT_NOT_FOUND": "The import could not be found.",
  "error.reason.WORKFLOW_IMPORT_RELEASE_STALE":
    "The import changed while its release was requested; refresh the queue.",
  "error.reason.WORKFLOW_IMPORT_RETRY_DOWNLOAD_NOT_FOUND":
    "The import retry download could not be found.",
  "error.reason.WORKFLOW_IMPORT_RUNNING":
    "This download is still being imported; release its sources once that finishes.",
  "error.reason.WORKFLOW_IMPORT_SOURCES_HELD":
    "Another import of this download holds its sources; refresh the queue.",
  "error.reason.WORKFLOW_OPERATION_NOT_FOUND":
    "The operation could not be found.",
  "error.reason.WORKFLOW_PASSWORD_RETRY_AWAITING_RECONCILIATION":
    "Password retry is awaiting reconciliation; binding preserved.",
  "error.reason.WORKFLOW_RETRY_DOWNLOAD_MISMATCH":
    "Retry response belongs to another download; reconciliation required.",
  "error.reason.WORKFLOW_RETRY_PROGRESS_CONFLICT":
    "Retry response conflicts with observed progress; reconciliation required.",
  "error.reason.WORKFLOW_SOURCE_CLEANUP_ALREADY_CLAIMED":
    "Source cleanup already owns this download.",
  "error.ruleUnknownInputPath":
    "Unknown rule input path: {{path}}. Choose a documented field.",
  "error.ruleDynamicInputPath":
    "This rule input path cannot be resolved statically: {{path}}. Name the field directly.",
  "error.rulePackageRequired": "The rule must declare its assigned package.",
  "error.ruleInputImportUnsupported":
    "Reference rule input directly instead of importing it under another name.",
  "error.ruleActionValueNotLiteral":
    "Assign this head a plain literal: a quoted string, a whole number for set_lease_days, or a list of quoted strings for tag and audio language heads.",
  "error.ruleActionValueInvalid":
    "This head's value is not valid: a name cannot be empty, tags have to be valid tag labels, a lease is 0 to 3650 days, and monitoring and language values have to be ones Scryer offers.",
  "error.ruleActionUnknownQualityProfile":
    "No quality profile has this name, so the rule cannot apply it.",
  "error.ruleActionUndefinedTag":
    "This tag is not defined in Settings › Tags, so it is dropped when the rule applies.",
  "settings.regoSnippet.shapeRequest":
    "Set the lease an approval writes when a fact holds.",
  "settings.regoSnippet.tagRequest":
    "Tag the requested title when a fact holds.",
  "error.ruleHostHelperRedefined":
    "days_since is provided by Scryer and cannot be redefined. Give your own helper another name.",
  "error.ruleUnreferencedRule":
    "This rule is not an action and nothing else in the source uses it. Check the spelling if it was meant to be an action.",
  "error.ruleMatchRequired":
    "Define a boolean match rule for this lifecycle matcher.",
  "error.ruleVoteRequired":
    "Define a vote (approve, deny or manual), a value that shapes the approval, or add_tags for this request rule.",
  "error.reason.INTERFACE_ACTION_DEFINITION_CONFLICT":
    "Choose an action or an action sequence, not both.",
  "error.reason.INTERFACE_ACTION_DEFINITION_REQUIRED":
    "Choose an action or an action sequence.",
  "error.reason.INTERFACE_ACTION_SEQUENCE_INPUT_REQUIRED":
    "Use an action sequence input to create a sequence.",
  "error.reason.INTERFACE_ACTION_SCHEMA_VERSION_INVALID":
    "The action sequence schema version cannot be negative.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_PARAMETERS_INVALID":
    "An unmonitor step only accepts the descendant option.",
  "error.reason.INTERFACE_ACTION_UNMONITOR_DESCENDANTS_REQUIRED":
    "Choose whether the unmonitor step includes descendants.",
  "error.reason.INTERFACE_ACTION_QUALITY_PARAMETERS_INVALID":
    "A quality profile step only accepts a target profile.",
  "error.reason.INTERFACE_ACTION_QUALITY_PROFILE_REQUIRED":
    "Choose a target quality profile for the step.",
  "error.reason.INTERFACE_ACTION_SEARCH_PARAMETERS_INVALID":
    "A search step only accepts a search condition.",
  "error.reason.INTERFACE_ACTION_SEARCH_CONDITION_REQUIRED":
    "Choose a search condition for the step.",
  "error.reason.INTERFACE_ACTION_TAG_PARAMETERS_INVALID":
    "A tag step only accepts tags.",
  "error.reason.INTERFACE_ACTION_TAGS_REQUIRED": "Choose tags for the step.",
  "error.reason.INTERFACE_ACTION_PARAMETERS_UNEXPECTED":
    "This action step does not accept parameters.",
  "error.reason.INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT":
    "Choose a preview lease duration or an unlimited lease, not both.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_INVALID":
    "Choose an announced, cinema, or released availability.",
  "error.reason.INTERFACE_MINIMUM_AVAILABILITY_FACET_UNSUPPORTED":
    "Minimum availability can only be set on a movie.",
  "error.reason.INTERFACE_SEASON_FOLDERS_FACET_UNSUPPORTED":
    "Season folders can only be set for series or anime.",
  "error.reason.INTERFACE_RELEASE_NUMBERING_FACET_UNSUPPORTED":
    "Release numbering can only be set for series or anime.",
  "error.reason.INTERFACE_LIBRARY_NUMBERING_FACET_UNSUPPORTED":
    "Library numbering can only be set for series or anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_FACET_UNSUPPORTED":
    "Advanced monitoring can only be set for series or anime.",
  "error.reason.INTERFACE_MONITOR_SELECTION_REQUIRED":
    "Choose at least one season or series movie for advanced monitoring.",
  "error.reason.INTERFACE_MONITOR_SELECTION_MODE_INVALID":
    "Use advanced monitoring to choose seasons or series movies.",
  "error.reason.INTERFACE_METADATA_LANGUAGE_UNSUPPORTED":
    "Choose a supported metadata language.",
  "error.reason.INTERFACE_SEARCH_OPTIONS_LIMIT_EXCEEDED":
    "Choose at most 32 search options.",
  "error.reason.INTERFACE_SEARCH_ALIAS_INVALID":
    "Search aliases must contain between 1 and 200 characters without control characters.",
  "error.reason.INTERFACE_ROOT_FOLDER_NOT_FOUND":
    "Choose a configured library root.",
  "error.reason.INTERFACE_ROOT_FOLDER_LIBRARY_MISMATCH":
    "Choose a root on the title library.",
  "error.reason.INTERFACE_TITLE_LIBRARY_UNAVAILABLE":
    "The title library is unavailable.",
  "error.reason.INTERFACE_SEARCH_LANGUAGE_UNSUPPORTED":
    "Choose a supported search language.",
  "error.reason.INTERFACE_CONFIG_JSON_INVALID":
    "The configuration must be valid JSON.",
  "error.reason.INTERFACE_NOTIFICATION_JSON_INVALID":
    "The notification configuration must be valid JSON.",
  "error.reason.INTERFACE_LOGIN_FORM_REQUIRED":
    "Enable form login before enabling media server login.",
  "error.reason.INTERFACE_OAUTH_SESSION_REQUIRED":
    "Use an OAuth session for this operation.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_MISSING":
    "The directory does not exist.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNREADABLE":
    "The directory cannot be read.",
  "error.reason.INTERFACE_BROWSE_DIRECTORY_UNAVAILABLE":
    "The directory cannot be opened.",
  "error.reason.INTERFACE_RULE_ACTION_INVALID":
    "The lifecycle action definition is invalid.",
  "error.reason.INTERFACE_REQUEST_RULE_SAMPLE_INVALID":
    "The request rule sample is invalid.",
  "error.reason.INTERFACE_ACQUISITION_SCOPE_INVALID":
    "Automatic search requires a title and optional season without Wanted filters.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_ABSOLUTE":
    "Choose an absolute directory path.",
  "error.reason.INTERFACE_BROWSE_PATH_NOT_DIRECTORY": "Choose a directory.",
  "error.reason.FOLDER_CREATE_NAME_REQUIRED": "Enter a folder name.",
  "error.reason.FOLDER_CREATE_NAME_RESERVED":
    "That name is reserved and can't be used for a folder.",
  "error.reason.FOLDER_CREATE_NAME_INVALID_CHARACTERS":
    "Folder names can't contain / \\ : * ? \" < > | or control characters.",
  "error.reason.FOLDER_CREATE_NAME_TRAILING_DOT":
    "Folder names can't end with a dot.",
  "error.reason.FOLDER_CREATE_NAME_HIDDEN":
    "Folder names can't start with a dot, because the folder would be hidden.",
  "error.reason.FOLDER_CREATE_NAME_TOO_LONG":
    "That name is too long for this drive.",
  "error.reason.FOLDER_CREATE_NAME_NOT_ALLOWED":
    "This drive doesn't accept that name. Try a simpler one.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_ABSOLUTE":
    "Choose an absolute folder path.",
  "error.reason.FOLDER_CREATE_PARENT_MISSING":
    "The folder you're in no longer exists or can't be reached.",
  "error.reason.FOLDER_CREATE_PARENT_NOT_DIRECTORY":
    "The path you're in is a file, not a folder.",
  "error.reason.FOLDER_CREATE_ALREADY_EXISTS":
    "A file or folder with that name is already here. Some drives treat upper- and lower-case names as the same.",
  "error.reason.FOLDER_CREATE_PERMISSION_DENIED":
    "Scryer isn't allowed to create folders here. Check the folder's permissions for the user Scryer runs as (PUID and PGID in Docker).",
  "error.reason.FOLDER_CREATE_READ_ONLY":
    "This drive is read-only. If Scryer runs in Docker, check the volume isn't mounted read-only (:ro).",
  "error.reason.FOLDER_CREATE_DISK_FULL":
    "The drive is full, or its storage quota is used up.",
  "error.reason.FOLDER_CREATE_FOLDER_FULL":
    "This folder already holds as many subfolders as its drive allows.",
  "error.reason.FOLDER_CREATE_NOT_SUPPORTED":
    "This location doesn't support creating folders.",
  "error.reason.FOLDER_CREATE_DRIVE_UNAVAILABLE":
    "The drive or network share isn't responding. Check that it's connected and mounted.",
  "error.reason.FOLDER_CREATE_FAILED":
    "Scryer couldn't create the folder. The server log has the details.",
  "error.reason.INTERFACE_CATALOG_FILTER_BLANK":
    "Catalog filter entries cannot be blank.",
  "error.reason.INTERFACE_CATALOG_RATING_INVALID":
    "Choose a minimum rating between 0 and 10.",
  "error.reason.INTERFACE_CATALOG_TAG_FILTER_INVALID":
    "Choose valid catalog tags.",
  "error.reason.INTERFACE_CATALOG_YEARS_INVALID":
    "The minimum year cannot exceed the maximum year.",
  "error.reason.INTERFACE_CONFIG_KEY_REQUIRED": "Enter a configuration key.",
  "error.reason.INTERFACE_CONFIG_NUMBER_INVALID":
    "Enter a valid finite number.",
  "error.reason.INTERFACE_CONFIG_VALUE_AMBIGUOUS":
    "Provide exactly one configuration value.",
  "error.reason.INTERFACE_CONFIG_VALUE_OUT_OF_RANGE":
    "The configuration value is outside its allowed range.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_REQUIRED":
    "Choose the custom job to run.",
  "error.reason.INTERFACE_CUSTOM_JOB_ID_UNEXPECTED":
    "A custom job identifier can only be used with a custom job.",
  "error.reason.INTERFACE_DISCOVERY_FACET_UNSUPPORTED":
    "Choose a supported media type.",
  "error.reason.INTERFACE_DISCOVERY_FILTER_BLANK":
    "Discovery filter entries cannot be blank.",
  "error.reason.INTERFACE_DISCOVERY_LIMIT_INVALID":
    "Choose a valid number of results per section.",
  "error.reason.INTERFACE_DISCOVERY_SECTION_BLANK":
    "Choose a discovery section to open.",
  "error.reason.INTERFACE_DISCOVERY_RATING_INVALID":
    "Choose a minimum rating between 0 and 10.",
  "error.reason.INTERFACE_DISCOVERY_SURFACE_UNSUPPORTED":
    "Choose a supported discovery surface.",
  "error.reason.INTERFACE_DISCOVERY_YEARS_INVALID":
    "The minimum year cannot exceed the maximum year.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_NOT_FOUND":
    "The download client could not be found.",
  "error.reason.INTERFACE_DOWNLOAD_CLIENT_PROVIDER_MISMATCH":
    "The selected download client uses a different provider type.",
  "error.reason.INTERFACE_DOWNLOAD_ID_INVALID":
    "The download identifier is invalid.",
  "error.reason.INTERFACE_HISTORY_EVENT_TYPE_INVALID":
    "Choose a supported title history event type.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_DUPLICATE":
    "Each request must have a unique idempotency key.",
  "error.reason.INTERFACE_IDEMPOTENCY_KEY_REQUIRED":
    "An idempotency key is required.",
  "error.reason.INTERFACE_IMPORT_LIBRARY_FACET_MISMATCH":
    "The selected library has a different media type.",
  "error.reason.INTERFACE_IMPORT_MAPPING_DUPLICATE":
    "Each source root can only be mapped once.",
  "error.reason.INTERFACE_IMPORT_MAPPING_FACET_MISMATCH":
    "The mapping has an incompatible media type.",
  "error.reason.INTERFACE_IMPORT_MAPPING_INCOMPLETE":
    "Map every source root before continuing.",
  "error.reason.INTERFACE_IMPORT_MAPPING_REQUIRED":
    "Connect a source or add a mapping.",
  "error.reason.INTERFACE_IMPORT_MAPPING_ROOT_UNKNOWN":
    "Reconnect to discover the source root before mapping it.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_INCOMPLETE":
    "The source mapping requires a source key and type.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_MISMATCH":
    "The mapping does not match the connected source.",
  "error.reason.INTERFACE_IMPORT_MAPPING_SOURCE_UNSELECTED":
    "The mapping refers to a source that was not selected.",
  "error.reason.INTERFACE_IMPORT_PROWLARR_SOURCE_CONFLICT":
    "Choose one Prowlarr source.",
  "error.reason.INTERFACE_IMPORT_ROOT_LIBRARY_MISMATCH":
    "Choose a root belonging to the selected library.",
  "error.reason.INTERFACE_IMPORT_SOURCE_NOT_READY":
    "Wait for source discovery to finish before continuing.",
  "error.reason.INTERFACE_IMPORT_SOURCE_REQUIRED":
    "Connect at least one Arr or Prowlarr source.",
  "error.reason.INTERFACE_IMPORT_URL_REQUIRED":
    "Enter the Arr instance base URL.",
  "error.reason.INTERFACE_INDEXER_ERROR_LIMIT_INVALID":
    "Choose between 1 and 100 indexer errors.",
  "error.reason.INTERFACE_INTERACTIVE_SESSION_REQUIRED":
    "Sign in with an interactive session to continue.",
  "error.reason.INTERFACE_LIST_EPISODE_POLICY_INVALID":
    "Choose one episode policy for a series or anime list.",
  "error.reason.INTERFACE_LIST_EXCLUSIONS_INVALID":
    "Choose valid canonical exclusions.",
  "error.reason.INTERFACE_LIST_EXCLUSION_TARGET_REQUIRED":
    "Choose the list to exclude.",
  "error.reason.INTERFACE_LIST_FACET_REQUIRED":
    "Choose a media type for this list filter.",
  "error.reason.INTERFACE_LIST_LANGUAGE_UNSUPPORTED":
    "Choose a supported original language.",
  "error.reason.INTERFACE_LIST_NOT_PUBLIC":
    "Only public lists can be followed here.",
  "error.reason.INTERFACE_LIST_RATING_LIMIT_EXCEEDED":
    "Reduce the number of minimum rating filters.",
  "error.reason.INTERFACE_LIST_RATING_OUT_OF_RANGE":
    "Choose a minimum rating within the source scale.",
  "error.reason.INTERFACE_LIST_RATING_SCALE_REQUIRED":
    "Choose a scale for the rating filter.",
  "error.reason.INTERFACE_LIST_RATING_SOURCE_UNSUPPORTED":
    "Choose a supported rating source.",
  "error.reason.INTERFACE_LIST_RATING_VALUE_REQUIRED":
    "Enter a value for the rating filter.",
  "error.reason.INTERFACE_LOCATION_DESTINATION_INVALID":
    "Choose a destination path or root, not both.",
  "error.reason.INTERFACE_LOCATION_TARGET_INVALID":
    "Choose either titles or a library root.",
  "error.reason.INTERFACE_LOGIN_MFA_CONFLICT":
    "Choose consistent MFA requirements for this login method.",
  "error.reason.INTERFACE_LOGIN_MFA_REQUIRED":
    "Choose an MFA requirement for Jellyfin login.",
  "error.reason.INTERFACE_LIFECYCLE_RULE_NOT_FOUND":
    "The lifecycle rule could not be found.",
  "error.reason.INTERFACE_METADATA_DATE_INVALID":
    "Enter a valid metadata date.",
  "error.reason.INTERFACE_METADATA_ID_INVALID":
    "Enter a valid metadata identifier.",
  "error.reason.INTERFACE_NOTIFICATION_CHANNEL_NOT_FOUND":
    "The notification channel could not be found.",
  "error.reason.INTERFACE_PROXY_PROTOCOL_UNSUPPORTED":
    "Choose a supported proxy protocol.",
  "error.reason.INTERFACE_PROXY_PROVIDER_UNSUPPORTED":
    "Choose a supported proxy provider.",
  "error.reason.INTERFACE_PROXY_TIMEOUT_INVALID":
    "The request timeout must be positive.",
  "error.reason.INTERFACE_QUALITY_PROFILE_ID_REQUIRED":
    "Enter a quality profile identifier.",
  "error.reason.INTERFACE_QUALITY_PROFILE_NAME_REQUIRED":
    "Enter a quality profile name.",
  "error.reason.INTERFACE_QUALITY_PROFILE_PACK_MIN_MISSING_EPISODES_INVALID":
    "Enter at least 1 for the minimum missing episodes for a pack.",
  "error.reason.INTERFACE_QUALITY_PROFILE_SERIES_PACK_MIN_MISSING_PERCENT_INVALID":
    "Enter a percentage from 0 to 100 for multi-season packs.",
  "error.reason.INTERFACE_QUALITY_PROFILE_TIERS_REQUIRED":
    "Add at least one quality tier.",
  "error.reason.INTERFACE_QUALITY_PROFILE_VALUE_INVALID":
    "Enter a valid quality profile value.",
  "error.reason.INTERFACE_RELEASE_EXTRA_INVALID":
    "Release extra data must be a JSON object.",
  "error.reason.INTERFACE_RELEASE_SEARCH_EPISODE_INCOMPLETE":
    "Choose both a season and episode.",
  "error.reason.INTERFACE_RELEASE_SEARCH_MOVIE_SCOPE_INVALID":
    "A series movie search cannot include a season or episode.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED":
    "This search takes a title, not free text. Run a free-text search as an interactive search instead.",
  "error.reason.INTERFACE_RELEASE_SEARCH_TITLE_REQUIRED":
    "Choose a title to search for releases.",
  "error.reason.INTERFACE_REQUEST_LEASE_CONFLICT":
    "Choose a lease duration or an unlimited lease, not both.",
  "error.reason.INTERFACE_RESERVED_TAG":
    "Use title options to change reserved tags.",
  "error.reason.INTERFACE_RESTORE_SETUP_REQUIRED":
    "Restore is only available before setup is complete.",
  "error.reason.INTERFACE_RESTORE_UNAVAILABLE":
    "Restore is not available for this installation.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_ID_INVALID":
    "Inspect the restore bundle again before continuing.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_INVALID":
    "The uploaded restore bundle is invalid.",
  "error.reason.INTERFACE_RESTORE_UPLOAD_NOT_FOUND":
    "The restore upload could not be found. Inspect the bundle again.",
  "error.reason.INTERFACE_ROOT_FOLDER_REQUIRED": "Choose a root folder.",
  "error.reason.INTERFACE_RULE_EXCLUSION_SUBJECT_REQUIRED":
    "Choose a subject for episode or season exclusions.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_CONFLICT":
    "Choose a saved rule or an unsaved matcher, not both.",
  "error.reason.INTERFACE_RULE_PREVIEW_TARGET_REQUIRED":
    "Choose a saved rule or provide a draft with its action.",
  "error.reason.INTERFACE_RULE_SCOPE_CONFLICT":
    "Choose titles or a library, not both.",
  "error.reason.INTERFACE_RULE_SCOPE_REQUIRED":
    "Choose titles or a library to preview.",
  "error.reason.INTERFACE_RULE_SOURCE_REQUIRED":
    "Enter rule source to preview this matcher.",
  "error.reason.INTERFACE_RULE_SUBJECT_SELECTION_INVALID":
    "Select titles when selecting subjects, without a library selection.",
  "error.reason.INTERFACE_SCRIPT_ACKNOWLEDGEMENT_REQUIRED":
    "Acknowledge running the inline shell script.",
  "error.reason.INTERFACE_SCRIPT_NOT_FOUND": "The script could not be found.",
  "error.reason.INTERFACE_SCRIPT_PATH_NOT_ABSOLUTE":
    "The script path must be absolute.",
  "error.reason.INTERFACE_SCRIPT_PATH_REQUIRED": "Enter a script file path.",
  "error.reason.INTERFACE_SCRIPT_SCHEDULE_INCOMPLETE":
    "Complete the fields required for this schedule.",
  "error.reason.INTERFACE_SCRIPT_TRIGGER_IMMUTABLE":
    "Create a new script to use a different trigger.",
  "error.reason.INTERFACE_SCRIPT_TYPE_INVALID":
    "Choose a supported post-processing script type.",
  "error.reason.INTERFACE_SUBTITLE_DELETE_CONFIRMATION_REQUIRED":
    "Preview and confirm the subtitle files before deleting them.",
  "error.reason.INTERFACE_TAG_NOT_FOUND": "The title tag could not be found.",
  "error.reason.INTERFACE_TIMESTAMP_INVALID": "Enter a valid timestamp.",
  "error.reason.INTERFACE_UPGRADE_INELIGIBLE":
    "This installation is not eligible for the requested upgrade.",
  "error.libraryScanAlreadyRunning": "A library scan is already running.",
  "error.externalImportSessionGone":
    "This import session has expired. Reconnect to continue.",
  "error.tagAlreadyExists": "A tag with this name already exists.",
  "error.ruleTargetsPerson":
    "Managing permissions is required to use requester fields in a rule.",
  "error.rulePackUpToDate": "This rule pack is already up to date.",
  "error.lifecycleArmCountMismatch":
    "The candidate count changed. Review and acknowledge the current count again.",
  "error.mfaStepUpRequired":
    "Settings verification expired. Enter an authenticator code to continue.",
  "error.reauthenticationRequired": "Verify your identity to continue.",
  "error.rateLimited": "Too many requests. Try again shortly.",
  "error.authenticationRequired": "Sign in to continue.",
  "error.internal": "Internal server error",
  "error.internalReference": "Internal server error. Reference ID: {{id}}",
  "error.disconnected": "Disconnected",
  "httpRelease.refusal.detailsUnavailable":
    "This release's details are no longer available. Search again to grab it.",
  "httpRelease.refusal.live":
    "This release is a live stream, which cannot be downloaded.",
  "httpRelease.refusal.upcoming": "This release has not been published yet.",
  "httpRelease.refusal.removed":
    "This release has been removed by its provider.",
  "httpRelease.refusal.unsupportedTransport":
    "This release is not offered in a form the HTTP downloader can fetch.",
  "httpRelease.refusal.separateTracks":
    "This release is offered only as separate audio and video tracks, which cannot be combined.",
  "httpRelease.refusal.noMediaResource":
    "This release has no media file to download.",
  "httpRelease.refusal.noSubtitleResource":
    "No subtitles in a wanted language are offered for this release.",
  "httpRelease.refusal.noAudioResource":
    "No media resource satisfies the required audio languages.",
  "httpRelease.refusal.unsupportedAuth":
    "This resource needs provider sign-in that the HTTP downloader cannot supply.",
  "httpRelease.refusal.unknownContainer":
    "The downloaded payload could not be identified as a supported video container. The partial file was preserved.",
  "httpRelease.refusal.destinationExists":
    "The destination already exists. Existing files were left untouched.",
  "httpRelease.refusal.publicationFailed":
    "The download could not be published safely on this filesystem. The partial file was preserved.",
  "httpRelease.refusal.recoveryUnverified":
    "The existing output could not be verified against this download. It was preserved for inspection.",
  "palette.title": "Color palette",
  "palette.description":
    "Choose an appearance for your account on every device.",
  "palette.scryerDefault": "Scryer Default",
  "palette.slate": "Slate",
  "palette.ocean": "Ocean",
  "palette.forest": "Forest",
  "palette.plum": "Plum",
  "palette.ember": "Ember",
  "palette.graphite": "Graphite",
  "palette.papyrus": "Papyrus",
  "palette.terminal": "Terminal",
  "palette.arctic": "Arctic",
  "palette.highContrast": "High contrast",
  "palette.dune": "Dune",
  "palette.sequoia": "Sequoia",
  "palette.dusk": "Dusk",
  "palette.lagoon": "Lagoon",
  "palette.psychosis": "Psychosis",
  "palette.neon": "Neon",
  "palette.reactor": "Reactor",
  "palette.acid": "Acid",
  "palette.synthwave": "Synthwave",
  "palette.style": "Style",
  "palette.styleStandard": "Standard",
  "palette.styleSquare": "Square",
  "palette.styleGlass": "Glass",
  "palette.choose": "Choose color palette",
  "palette.saveFailed":
    "Could not save your appearance. Your previous selection has been restored.",
  "titleDelete.refusal.selection": "Select titles without duplicates.",
  "titleDelete.refusal.busy": "A deletion is already running.",
  "titleDelete.refusal.preview": "Refresh the deletion preview and confirm it.",
  "titleDelete.refusal.confirmation": "Type DELETE to confirm deletion.",
  "titleDelete.refusal.boundary":
    "The title folder must be inside a library root, not the root itself.",
  "titleDelete.refusal.ownership":
    "Folder ownership could not be verified. Files were preserved.",
  "titleDelete.refusal.layout":
    "The folder or its contents are not safe to delete as one title.",
  "titleDelete.refusal.unavailable":
    "A library root is unavailable. Restore access and preview again.",
  "titleDelete.refusal.outsideRoots":
    "The file path is outside every configured library root. Fix the library roots or the title folder and preview again.",
  "queue.attention.downloadPasswordRetry":
    "A download password retry is awaiting reconciliation. Remove this download if the client no longer has the job.",
  "titleDelete.refusal.recycle":
    "The title was deleted, but some recycle entries could not be purged.",
  "titleDelete.refusal.retry":
    "Catalog cleanup failed. Get a fresh preview before retrying.",
  "settings.downloadClientHttpDownloadDir": "Download folder",
  "settings.downloadClientHttpDownloadDirHelp":
    "Where finished files and their partials are written, as seen by Scryer. Scryer keeps this downloader's queue in a .scryer-http folder inside it.",
  "settings.downloadClientHttpMaxConcurrentDownloads": "Concurrent downloads",
  "settings.downloadClientHttpMaxConcurrentDownloadsHelp":
    "How many releases download at once (1 to 8).",
  "settings.downloadClientHttpMaxConnectionsPerHost": "Connections per host",
  "settings.downloadClientHttpMaxConnectionsPerHostHelp":
    "How many downloads may fetch from the same server at once (1 to 8).",
  "settings.downloadClientHttpBandwidthLimit": "Bandwidth limit (KiB/s)",
  "settings.downloadClientHttpBandwidthLimitHelp":
    "Limits the download to this machine, shared by all downloads of this client. Empty or 0 means unlimited.",
  "settings.downloadClientTorboxApiKey": "API token",
  "settings.downloadClientTorboxApiKeyHelp":
    "The API token of the TorBox account.",
  "settings.downloadClientTorboxCachedOnly": "Cached only",
  "settings.downloadClientTorboxCachedOnlyHelp":
    "Refuse downloads that TorBox does not already have cached.",
  "httpRelease.refusal.filePathInvalid":
    "A file in this download has a path that cannot be saved inside its download folder.",
  "httpRelease.refusal.tooManyFiles":
    "This download has more files than one download may hold.",
  "httpRelease.refusal.linkKeyInvalid":
    "A file in this download has no usable link reference.",
  "httpRelease.refusal.linkSourceUnavailable":
    "A file in this download needs a link that this downloader cannot obtain.",
  "httpRelease.refusal.linkRefused":
    "The server kept refusing the download links for a file.",
  "httpRelease.refusal.linkUnavailable":
    "No download link became available for a file.",
  "httpRelease.refusal.diskFull":
    "The disk ran out of space while a file was being downloaded.",
  "error.reason.TORBOX_TOKEN_REJECTED": "TorBox rejected the API token.",
  "error.reason.TORBOX_PLAN_RESTRICTED":
    "The TorBox plan does not include this feature.",
  "error.reason.TORBOX_ACTIVE_LIMIT":
    "The TorBox account has reached its limit of active downloads.",
  "error.reason.TORBOX_COOLDOWN_LIMIT":
    "The TorBox account is in a cooldown period and accepts no new downloads yet.",
  "error.reason.TORBOX_MONTHLY_LIMIT":
    "The TorBox account has reached its monthly download limit.",
  "error.reason.TORBOX_HOURLY_LIMIT":
    "The hourly limit of new TorBox downloads has been reached.",
  "error.reason.TORBOX_DOWNLOAD_TOO_LARGE":
    "This download is larger than the TorBox plan allows.",
  "error.reason.TORBOX_NOT_CACHED":
    "TorBox does not have this download cached, and this client accepts only cached downloads.",
  "error.reason.TORBOX_INVALID_TORRENT": "TorBox could not read the torrent.",
  "error.reason.TORBOX_INVALID_NZB": "The NZB could not be read.",
  "error.reason.TORBOX_DUPLICATE_ITEM":
    "This download is already in the TorBox account.",
  "error.reason.TORBOX_ITEM_NOT_FOUND": "TorBox does not hold this item.",
  "error.reason.TORBOX_LINK_OFFLINE": "The TorBox download link is offline.",
  "error.reason.TORBOX_RATE_LIMITED":
    "TorBox is limiting how often it accepts requests.",
  "error.reason.TORBOX_UNAVAILABLE": "TorBox is unavailable.",
  "error.reason.TORBOX_FILE_INFECTED":
    "TorBox flagged a file in this download as infected.",
  "error.reason.TORBOX_FILE_ZIPPED":
    "TorBox offers a file in this download only as a zip archive.",
  "error.reason.TORBOX_NO_VIDEO_FILE":
    "This TorBox download has no video file.",
  "error.reason.TORBOX_REMOTE_FAILED":
    "TorBox reports that this download failed.",
  "error.reason.TORBOX_ITEM_MISSING": "TorBox no longer holds this download.",
  "error.reason.TORBOX_STALLED": "This download is stalled on TorBox.",
  "error.reason.TORBOX_FILE_PATHS_UNUSABLE":
    "The file names in this TorBox download cannot be saved on this system.",
  "error.reason.TORBOX_SOURCE_MISSING":
    "This release has no magnet link, torrent file or NZB to send to TorBox.",
  "error.reason.TORBOX_ACTION_UNSUPPORTED":
    "TorBox does not support this action for this download.",
  "error.reason.TORBOX_JOB_NOT_FOUND":
    "This TorBox client has no such download.",
  "error.reason.TORBOX_TOKEN_REQUIRED": "The TorBox client has no API token.",
  "error.reason.TORBOX_ACCOUNT_TOO_LARGE":
    "The TorBox account holds more items than Scryer checks a new download against. Remove some items in TorBox.",
  "settings.publicUrlTitle": "Public URL",
  "settings.publicUrlHelp":
    "The address people and services use to reach Scryer, such as https://scryer.example.com. Account linking and OAuth use a change immediately; passkeys use it after Scryer restarts.",
  "settings.publicUrlLabel": "Public URL",
  "settings.publicUrlEnvironmentLocked":
    "Set by SCRYER_PUBLIC_URL. Change the environment variable to edit it.",
  "settings.publicUrlInvalid":
    "The configured public URL is invalid and is not used: {{error}}",
  "settings.publicUrlError.invalid_url":
    "Enter an absolute http or https URL, such as https://scryer.example.com.",
  "settings.publicUrlError.wildcard_host":
    "The public URL must name a single host, not a wildcard.",
  "settings.publicUrlError.credentials":
    "The public URL must not include a username or password.",
  "settings.publicUrlError.query_or_fragment":
    "The public URL must not include a query string or fragment.",
  "settings.publicUrlError.path_not_allowed":
    "Scryer is served at the root, so the public URL must not include a path.",
  "settings.publicUrlError.path_mismatch":
    "The public URL path must be empty or match the base path Scryer is served under.",
  "settings.publicUrlError.environment_locked":
    "The public URL is set by SCRYER_PUBLIC_URL and cannot be changed here.",
  "settings.publicUrlError.save_and_reset":
    "Save a public URL or clear it, not both.",
  "settings.publicUrlError.passkey_acknowledgement_required":
    "This change stops registered passkeys from working. Confirm it to save.",
  "settings.publicUrlPasskeyRestart":
    "Passkeys pick up a public URL change after Scryer restarts.",
  "settings.publicUrlClear": "Clear public URL",
  "settings.publicUrlSaved": "Public URL saved.",
  "settings.publicUrlLoadError": "Unable to load the public URL.",
  "settings.publicUrlSaveError": "Unable to save the public URL.",
  "settings.publicUrlEffectiveValues": "Effective values",
  "settings.publicUrlColumnSetting": "Setting",
  "settings.publicUrlColumnValue": "Value",
  "settings.publicUrlColumnSource": "Source",
  "settings.publicUrlEffective": "Public URL",
  "settings.publicUrlBasePath": "Base path",
  "settings.publicUrlBindAddress": "Listening address",
  "settings.publicUrlBindPending": "Listening address after restart",
  "settings.networkGroupTitle": "Network",
  "settings.networkTitle": "Who can reach Scryer",
  "settings.networkHelp":
    "Choose whether only this computer or other computers on your network can open Scryer. Changes take effect after Scryer restarts.",
  "settings.networkAdvanced": "Advanced",
  "settings.networkCustom": "A specific address on this computer",
  "settings.networkCustomLabel": "IP address",
  "settings.networkCustomHelp":
    "Enter an IP address that belongs to this computer, such as its address on your network. Scryer keeps its current port.",
  "settings.networkPinnedEnvironment":
    "These controls are disabled because SCRYER_BIND in Scryer's launch configuration overrides this setting. Development runs started with cargo xtask serve set it automatically. Change the address in your launch configuration and restart Scryer, or remove the override to manage it here.",
  "settings.networkPinnedContainer":
    "Network access is decided by the ports your container publishes, so it cannot be changed here.",
  "settings.networkClear": "Use the default",
  "settings.networkSaved": "Network access saved.",
  "settings.networkLoadError": "Unable to load network access.",
  "settings.networkSaveError": "Unable to save network access.",
  "settings.networkPendingSource": "After restart",
  "settings.networkRestartPending":
    "Scryer will listen on {{address}} after it restarts.",
  "settings.networkRestartNow": "Restart now",
  "settings.networkRestarting": "Restarting Scryer…",
  "settings.networkRestartUnreachable":
    "Scryer has not answered for 45 seconds. If you changed who can reach it, open it at its new address ({{address}}), or check the server output.",
  "settings.networkRestartFailed": "Unable to restart Scryer.",
  "settings.networkFallbackTitle":
    "Scryer is listening on {{address}} instead of the configured address.",
  "settings.networkFallback.unbindable":
    "Scryer could not use {{address}}, so it stayed reachable from this computer only. Check that the address belongs to this computer, then choose again.",
  "settings.networkFallback.storedInvalid":
    "The saved network address is not valid, so Scryer used its default. Choose again to replace it.",
  "settings.networkFallback.storedUnreadable":
    "The saved network address could not be read, so Scryer used its default. Choose again to replace it.",
  "settings.publicUrlTrustedProxies": "Trusted proxies",
  "settings.publicUrlPasskeyRpId": "Passkey relying party ID",
  "settings.publicUrlPasskeyRpOrigin": "Passkey origin",
  "settings.publicUrlNotSet": "Not set",
  "settings.publicUrlSourceEnvironment": "Environment",
  "settings.publicUrlSourceSettings": "Saved settings",
  "settings.publicUrlSourceDefault": "Default",
  "settings.publicUrlSourcePublicUrl": "Public URL",
  "settings.publicUrlPasskeyWarningTitle":
    "Existing passkeys will stop working",
  "settings.publicUrlPasskeyWarningChanged":
    "Passkeys are registered for {{rpId}}. After the next restart, passkeys move to {{nextRpId}} and every existing passkey stops signing in.",
  "settings.publicUrlPasskeyWarningDisabled":
    "Passkeys are registered for {{rpId}}. This public URL cannot carry passkeys (they need an https domain name, or localhost), so after the next restart passkeys turn off and every existing passkey stops signing in.",
  "settings.publicUrlPasskeyWarningCounts":
    "Users with passkeys: {{users}}. Without an authenticator app as a second factor: {{passkeyOnly}}. Those users will be locked out: they cannot sign in at all until their factors are reset.",
  "settings.publicUrlPasskeyWarningCountsUnknown":
    "Scryer could not count registered passkeys; assume some users will be locked out.",
  "settings.publicUrlPasskeyWarningRecovery":
    "To restore access, an administrator who can still sign in can open {{users}} and use {{reset}} for each locked-out user; or revert the public URL and restart Scryer; or start Scryer with SCRYER_RECOVERY_ADMIN_PASSWORD to sign in as the recovery administrator.",
  "settings.publicUrlPasskeyWarningConfirm": "Save anyway",
  "settings.pluginSettings": "Plugin settings",
  "settings.pluginSettingsLoadFailed": "Could not load plugin settings.",
  "settings.pluginSettingsLoading": "Loading plugin settings…",
  "settings.additionalArchivePasswords": "Additional passwords",
  "settings.additionalArchivePasswordsHelp":
    "One password per line. Tried only when an archive requires a password.",
  "settings.pluginSecretSaved":
    "A value is saved. Enter a replacement or clear it.",
  "settings.showEnteredPasswords": "Show entered passwords",
  "settings.hideEnteredPasswords": "Hide entered passwords",
  "settings.pluginSettingsSaveFailed": "Could not save plugin settings.",
  "settings.regoValidationUnavailable":
    "Validation unavailable. Check your connection and try saving again.",
  "settings.regoValidationFailed": "Rule validation failed. Show errors.",
  "settings.regoFileAvailability":
    "Available only when scoring an imported file with media information. During release searches input.file is null; guard it before reading fields.",
  "settings.regoExtraAvailability":
    "Indexer-provided attributes. Keys vary by indexer and are not suggested.",
  "settings.regoSnippetLabel": "Snippet",
  "settings.regoHelper.blockScore":
    "Return the standard blocking penalty (-10000). Other scoring entries can still offset this penalty.",
  "settings.regoHelper.sizeGib": "Convert a byte count to gibibytes (GiB).",
  "settings.regoHelper.langMatches":
    "Compare a language code with another code or a supported language alias.",
  "settings.regoHelper.normalizeSource":
    "Normalize a source label, such as webdl to WEB-DL.",
  "settings.regoHelper.normalizeCodec":
    "Normalize a codec label, such as x265 to H.265.",
  "settings.regoHelper.lower": "Convert a string to lowercase.",
  "settings.regoHelper.upper": "Convert a string to uppercase.",
  "settings.regoHelper.count":
    "Count items in an array, set or object, or characters in a string.",
  "settings.regoHelper.objectGet":
    "Read an object key, returning the default when absent. Use a named input fact in request and lifecycle rules.",
  "settings.regoHelper.startsWith":
    "Return whether a string begins with a prefix.",
  "settings.regoSnippet.scoreEntry":
    "Add a named scoring adjustment when a release condition matches.",
  "settings.regoSnippet.tagScore":
    "Add a scoring adjustment for a title tag. Replace the tag and score placeholders.",
  "settings.regoSnippet.nullableField":
    "Check for a release group before comparing its lowercase name.",
  "settings.regoSnippet.denyRequest":
    "Deny a request when its adult-content fact is true.",
  "settings.regoSnippet.manualRequest":
    "Require manual review when the recent approval count reaches a threshold.",
  "settings.regoHelper.daysSince":
    "Whole days between an RFC3339 timestamp and the evaluation time. Lifecycle rules only.",
  "settings.regoSnippet.unmonitorTagged":
    "Unmonitor a subject that carries a tag.",
  "settings.regoSnippet.tagAfterDays":
    "Tag a subject added more than a number of days ago.",
  "settings.regoSnippet.setProfile":
    "Move large titles onto a named quality profile.",
  "settings.trustedProxiesTitle": "Trusted proxies for rate limiting",
  "settings.trustedProxiesHelp":
    "Trust X-Forwarded-For only from these proxy addresses when identifying clients for rate limiting. This does not change login rules, local access, or rate-limit bypasses. Changes apply immediately.",
  "settings.trustedProxiesAddresses":
    "IPv4, IPv6, or CIDR addresses (one per line or comma-separated)",
  "settings.trustedProxiesEmptyHelp":
    "Saving an empty list trusts no proxies. Saved settings override SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS.",
  "settings.trustedProxiesSavedSource": "Source: saved settings",
  "settings.trustedProxiesEnvironmentSource":
    "Source: environment (defaults to no trusted proxies)",
  "settings.trustedProxiesReset": "Use environment/default",
  "settings.trustedProxiesSaved": "Trusted proxy policy applied.",
  "settings.trustedProxiesLoadError": "Unable to load trusted proxy settings.",
  "settings.trustedProxiesSaveError": "Unable to save trusted proxy settings.",
  "mediaInfo.discIntactImport":
    "The disc image is imported as one file. Map each authored title explicitly for episodes.",
  "mediaInfo.discReviewRequired": "Disc analysis needs review",
  "mediaInfo.discImportMovie": "Import movie",
  "mediaInfo.discSkip": "Skip (unassigned)",
  "mediaInfo.discAutomaticChoice": "Automatic longest title",
  "mediaInfo.discFolderImport":
    "Choose which title of this Blu-ray folder is the film. Only that title is imported.",
  "mediaInfo.discFolderTranscodingOff":
    "Transcoding is not available on this server, so a disc title cannot be picked here.",
  "mediaInfo.discFolderHeld": "Automatic import holds this disc: {{reason}}",
  "mediaInfo.discFolderAutomatic": "Automatic choice",
  "mediaInfo.discFolderMoreTitles":
    "{{shown}} of the disc's {{count}} titles are long enough to be the film; the rest are not listed.",
  "mediaInfo.discFolderTitleFacts":
    "Chapters {{chapters}} · Clips {{clips}} · Angles {{angles}}",
  "mediaInfo.discFolderAudio": "Audio: {{tracks}}",
  "mediaInfo.discFolderSubtitles": "Subtitles: {{languages}}",
  "mediaInfo.discFolderDolbyVision": "Dolby Vision",
  "mediaInfo.discFolderSameClips": "Plays the same clips as {{titles}}",
  "mediaInfo.discFolderFullestStreams":
    "Fullest stream list, copied by automatic import",
  "mediaInfo.discAudioOtherCodec": "Other codec",
  "mediaInfo.discAudioLayout.MONO": "Mono",
  "mediaInfo.discAudioLayout.STEREO": "Stereo",
  "mediaInfo.discAudioLayout.MULTI_CHANNEL": "Multichannel",
  "mediaInfo.discAudioLayout.STEREO_AND_MULTI_CHANNEL": "Stereo + multichannel",
  "mediaInfo.discNoTitles":
    "No supported disc titles were found. The source will remain in place.",
  "scoring.mandatoryRejection": "Mandatory requirement failed",
  "scoring.finalScoreRejection": "Final score rejected",
  "label.ready": "Ready",
  "label.moreInfo": "More information",
  "label.search": "Search",
  "label.autoSearch": "Auto Search",
  "label.interactiveSearch": "Interactive Search",
  "label.interactive": "Interactive",
  "label.searching": "Searching",
  "help.autoSearchTooltip":
    "Auto search and queue the latest matching release for this item.",
  "help.interactiveSearchTooltip":
    "Search now for this item and open the release picker to choose what to queue.",
  "series.searchSeason": "Search for season pack",
  "help.seasonSearchTooltip":
    "Search indexers for a season pack release for this season.",
  "series.interactiveSearchSeason": "Search season",
  "help.seasonInteractiveSearchTooltip":
    "Search now for this whole season and choose which release to queue.",
  "label.refresh": "Refresh",
  "label.loadMore": "Load more",
  "label.refreshing": "Refreshing…",
  "label.retry": "Retry",
  "label.save": "Save",
  "label.saving": "Saving…",
  "label.loading": "Loading…",
  "label.moveUp": "Move up",
  "label.moveDown": "Move down",
  "label.update": "Update",
  "label.name": "Name",
  "label.load": "Load",
  "label.edit": "Edit",
  "label.delete": "Delete",
  "label.account": "Account",
  "label.actions": "Actions",
  "label.advanced": "Advanced",
  "label.custom": "Custom",
  "label.create": "Create",
  "label.cancel": "Cancel",
  "folderBrowser.selectPath": "Select path",
  "folderBrowser.go": "Go",
  "folderBrowser.descriptionFileOrFolder":
    "Browse paths on the Scryer host and select a file or folder.",
  "folderBrowser.descriptionFile":
    "Browse paths on the Scryer host and select a file.",
  "folderBrowser.descriptionFolder":
    "Browse paths on the Scryer host and select a folder.",
  "folderBrowser.loading": "Loading folders",
  "folderBrowser.emptyFilesAndFolders": "No files or subdirectories",
  "folderBrowser.emptyFolders": "No subdirectories",
  "folderBrowser.error": "Unable to browse path.",
  "folderBrowser.browseRoot": "Browse /",
  "folderBrowser.selectFolder": "Select folder",
  "folderBrowser.newFolder": "New folder",
  "folderBrowser.newFolderName": "Folder name",
  "folderBrowser.create": "Create",
  "folderBrowser.newFolderFailed": "Couldn't create the folder.",
  "label.discard": "Discard changes",
  "label.clear": "Clear",
  "label.add": "Add",
  "label.remove": "Remove",
  "label.yes": "Yes",
  "label.no": "No",
  "label.filter": "Filter",
  "label.filterOptions": "Filter options",
  "label.noMatchingOptions": "No matching options",
  "label.filters": "Filters",
  "label.enabled": "Enabled",
  "label.disabled": "Disabled",
  "label.createEnabled": "Create Enabled",
  "label.createDisabled": "Create Disabled",
  "unit.seconds": "seconds",
  "unit.days": "days",
  "label.enable": "Enable",
  "label.disable": "Disable",
  "label.version": "Version",
  "label.type": "Type",
  "label.title": "Title",
  "label.status": "Status",
  "label.duration": "Duration",
  "label.output": "Output",
  "label.testConnection": "Test connection",
  "external.openOn": "Open on {{site}}",
  "label.unknown": "Unknown",
  "label.multiEpisodePack": "Multi-episode pack",
  "label.multiEpisodePackHint":
    "This release covers more than the episode you searched for.",
  "label.unchanged": "Unchanged",
  "label.deleting": "Deleting…",
  "label.default": "default",
  "label.language": "Language",
  "label.movies": "Movies",
  "label.series": "Series",
  "label.anime": "Anime",
  "label.unknownType": "unknown type",
  "label.yearUnknown": "year unknown",
  "label.noArt": "no art",
  "label.none": "None",
  "nav.dashboard": "Dashboard",
  "nav.movies": "Movies",
  "nav.series": "Series",
  "nav.anime": "Anime",
  "nav.discovery": "Discovery",
  "nav.activity": "Activity",
  "nav.calendar": "Calendar",
  "nav.settings": "Settings",
  "nav.library": "Library",
  "nav.catalog": "Catalog",
  "nav.import": "Import",
  "nav.logs": "Logs",
  "nav.serviceLogs": "Service Logs",
  "nav.auditLogs": "Audit Logs",
  "nav.users": "Users",
  "nav.securityAccess": "Security & Access",
  "nav.mobileTitle": "Scryer navigation",
  "nav.mobileDescription": "Primary Scryer navigation",
  "nav.mobileTrigger": "Open navigation",
  "nav.group.overview": "Overview",
  "nav.group.catalogs": "Catalogs",
  "nav.group.discover": "Discover",
  "nav.group.requests": "Requests",
  "nav.group.automation": "Automation",
  "nav.group.integrations": "Integrations",
  "nav.group.system": "System",
  "nav.group.more": "More",
  "dashboard.commandDescription": "Operations overview",
  "dashboard.greetingMorning": "Good morning, {{name}}",
  "dashboard.greetingAfternoon": "Good afternoon, {{name}}",
  "dashboard.greetingEvening": "Good evening, {{name}}",
  "dashboard.attentionCount": "{{count}} items need attention",
  "dashboard.attentionCountOne": "1 item needs attention",
  "dashboard.allClear": "Everything is running clean.",
  "dashboard.sourceRequests": "requests",
  "dashboard.sourceImports": "imports",
  "dashboard.sourcePlugins": "plugins",
  "dashboard.sourceIndexers": "indexers",
  "dashboard.pluginUpdateCount": "{{count}} plugin updates",
  "dashboard.pluginUpdateCountOne": "1 plugin update",
  "dashboard.pluginBreaking": "Breaking",
  "dashboard.pluginUpdateAll": "Update all",
  "dashboard.pluginManage": "Manage",
  "dashboard.statLibrary": "Library",
  "dashboard.statWindow": "24h",
  "dashboard.metricMovies": "movies",
  "dashboard.metricSeries": "series",
  "dashboard.metricAnime": "anime",
  "dashboard.metricQueued": "queued",
  "dashboard.metricUpgrades": "upgrades",
  "dashboard.metricImported": "imported",
  "dashboard.metricFailed": "failed",
  "dashboard.deltaHint": "Change from the previous 24 hours",
  "dashboard.manualImports": "Manual Imports",
  "dashboard.recentlyImported": "Recently Imported",
  "dashboard.storage": "Storage",
  "dashboard.activeQueue": "Active Queue",
  "dashboard.viewAll": "All",
  "dashboard.approveRequest": "Approve {{name}}",
  "dashboard.dismissRequest": "Dismiss {{name}}",
  "dashboard.upgradeBadge": "Upgrade",
  "dashboard.newImportBadge": "New import",
  "dashboard.emptyRequests": "No requests are waiting.",
  "dashboard.emptyImports": "No imports need attention.",
  "dashboard.emptyImported": "Nothing has been imported yet.",
  "dashboard.emptyIndexers": "No indexers are configured.",
  "dashboard.emptyClients": "No download clients are configured.",
  "dashboard.emptyStorage": "No root folders are configured.",
  "dashboard.emptyQueue": "Nothing is downloading.",
  "dashboard.columnIndexer": "Indexer",
  "dashboard.columnSearch": "Search",
  "dashboard.columnGrab": "Grab",
  "dashboard.columnFail": "Fail",
  "dashboard.columnQuota": "Quota",
  "dashboard.columnStatus": "Status",
  "dashboard.columnClient": "Client",
  "dashboard.columnActive": "Active",
  "dashboard.columnQueue": "Queue",
  "dashboard.healthCount": "{{healthy}}/{{total}} healthy",
  "dashboard.erroringCount": "{{count}} erroring",
  "dashboard.erroringCountOne": "1 erroring",
  "dashboard.downCount": "{{count}} down",
  "dashboard.downCountOne": "1 down",
  "dashboard.unmetered": "Unmetered",
  "dashboard.statusOk": "OK",
  "dashboard.statusError": "Error",
  "dashboard.rootCount": "{{count}} roots",
  "dashboard.rootCountOne": "1 root",
  "dashboard.storageFree": "{{size}} free",
  "dashboard.storageCaveatDockerDesktop":
    "Docker Desktop reports the Mac's main disk for this folder. Its real free space may differ.",
  "dashboard.storageUnavailable": "Usage unavailable",
  "dashboard.storageUsage": "{{used}}/{{total}} TiB",
  "dashboard.storageLibrarySize": "{{size}} in this library",
  "dashboard.storageRootSize": "{{size}} here",
  "dashboard.storageRingHint":
    "This folder holds {{folder}}% of the disk. The disk is {{disk}}% full.",
  "dashboard.tagLow": "LOW",
  "dashboard.tagCrit": "CRIT",
  "dashboard.queueCount": "{{count}} active",
  "dashboard.queueCountOne": "1 active",
  "dashboard.columnType": "Type",
  "dashboard.requestedBy": "Requested by {{names}}",
  "dashboard.panel.stats": "At a glance",
  "dashboard.panel.statsDescription":
    "Library size and the last 24 hours of grabs and imports.",
  "dashboard.panel.requestsDescription":
    "Requests waiting for approval, oldest first.",
  "dashboard.panel.manualImportsDescription":
    "Downloads that could not import on their own.",
  "dashboard.panel.recentlyImportedDescription":
    "The latest titles and episodes added to the library.",
  "dashboard.panel.indexersDescription":
    "Indexer health, searches, grabs and API quota.",
  "dashboard.panel.downloadClientsDescription":
    "Download client health and live activity.",
  "dashboard.panel.storageDescription": "Space used on each root folder.",
  "dashboard.panel.activeQueueDescription":
    "What is downloading now and how long is left.",
  "dashboard.recycleBin": "Pending deletion",
  "dashboard.panel.recycleBinDescription":
    "Recycle-bin files due for permanent deletion in the next 72 hours, including overdue items.",
  "dashboard.recycleBinEmpty":
    "No recycle-bin items are due for deletion in the next 72 hours.",
  "dashboard.recycleBinWindow": "Next 72 hours",
  "dashboard.recycleBinDueNow": "Due now",
  "dashboard.recycleBinDueIn": "In {{hours}}h",
  "dashboard.lifecycleUpcoming": "Upcoming lifecycle actions",
  "dashboard.panel.lifecycleUpcomingDescription":
    "Actions enabled lifecycle rules are about to take, soonest first. Add it more than once to follow different actions.",
  "dashboard.lifecycleUpcomingEmpty":
    "No enabled lifecycle rule has an action coming up.",
  "dashboard.lifecycleUpcomingEmptyFiltered":
    "No enabled lifecycle rule has one of these actions coming up.",
  "dashboard.lifecycleUpcomingOff":
    "Lifecycle rules are switched off for this instance, so no actions are coming up.",
  "dashboard.lifecycleUpcomingPaused": "Actions paused",
  "dashboard.lifecycleUpcomingSettingsDescription":
    "Choose which actions this panel follows and what it is called.",
  "dashboard.lifecycleUpcomingName": "Panel name",
  "dashboard.lifecycleUpcomingAllActions": "All actions",
  "dashboard.layout.edit": "Edit dashboard",
  "dashboard.layout.editing": "Editing dashboard",
  "dashboard.layout.editHint":
    "Drag panels to move them and drag an edge or corner to resize.",
  "dashboard.layout.editHintStacked": "Drag panels to reorder them.",
  "dashboard.layout.panels": "Panels",
  "dashboard.layout.reset": "Reset to default",
  "dashboard.layout.resetConfirmTitle": "Reset the dashboard?",
  "dashboard.layout.resetConfirmDescription":
    "Every screen size goes back to the default layout. Your saved arrangement is removed.",
  "dashboard.layout.unsavedTitle": "Unsaved dashboard changes",
  "dashboard.layout.unsavedDescription":
    "You have rearranged the dashboard without saving. Leave and discard those changes?",
  "dashboard.layout.trayTitle": "Dashboard panels",
  "dashboard.layout.trayDescription":
    "Drag a panel onto the dashboard, or add it to the end.",
  "dashboard.layout.placed": "On dashboard",
  "dashboard.layout.addPanel": "Add {{name}}",
  "dashboard.layout.dragPanel": "Drag {{name}} onto the dashboard",
  "dashboard.layout.movePanel": "Move {{name}}",
  "dashboard.layout.removePanel": "Remove {{name}}",
  "dashboard.layout.configurePanel": "Configure {{name}}",
  "dashboard.layout.applyPanelSettings": "Apply",
  "dashboard.layout.empty":
    "No panels are on the dashboard. Open Panels to add some.",
  "dashboard.layout.saved": "Dashboard layout saved.",
  "dashboard.layout.saveFailed": "The dashboard layout could not be saved.",
  "dashboard.layout.resetDone": "Dashboard reset to the default layout.",
  "dashboard.layout.resetFailed": "The dashboard layout could not be reset.",
  "dashboard.layout.refusal.columnsOutOfRange":
    "This layout uses a column count the server does not accept.",
  "dashboard.layout.refusal.tooManyPanels":
    "This layout has more panels than the server allows.",
  "dashboard.layout.refusal.panelIdInvalid":
    "This layout names a panel the server does not recognize.",
  "dashboard.layout.refusal.panelIdDuplicate":
    "This layout places the same panel twice.",
  "dashboard.layout.refusal.outsideGrid":
    "A panel in this layout sits outside the grid.",
  "dashboard.layout.refusal.sizeInvalid":
    "A panel in this layout has no width or height.",
  "dashboard.layout.refusal.panelSettingsInvalid":
    "A panel in this layout has settings the server cannot store.",
  "discovery.failedToLoad": "Failed to load discovery",
  "discovery.featured": "Featured",
  "discovery.add": "Add",
  "discovery.request": "Request",
  "discovery.requested": "Requested",
  "discovery.openFilters": "Open filters",
  "discovery.closeFilters": "Close filters",
  "discovery.filters": "Filters",
  "discovery.contentType": "Content Type",
  "discovery.type.movies": "Movies",
  "discovery.type.series": "Series",
  "discovery.type.anime": "Anime",
  "discovery.genres": "Genres",
  "discovery.selectGenres": "Select genres...",
  "discovery.tags": "Tags",
  "discovery.selectTags": "Select tags...",
  "discovery.emptyTitle": "No discovery items yet",
  "discovery.emptyDescription":
    "Discovery feeds will appear here once the sync has data.",
  "discovery.clearAll": "Clear all",
  "discovery.releaseYear": "Release Year",
  "discovery.studio": "Studio",
  "discovery.section.newOnStreaming": "New to Streaming",
  "discovery.section.newOnPhysical": "New on Blu-ray",
  "discovery.section.allTimeFavorites": "All-Time Favorites",
  "discovery.section.rightNow": "Right Now",
  "discovery.section.fromYourTaste": "From Your Taste",
  "discovery.section.fromYourWatchlist": "From Your Watchlist",
  "discovery.section.almostComplete": "Almost Complete",
  "discovery.section.nextAnimeSeason": "Next Anime Season",
  "discovery.section.popularInAnime": "Popular in Anime",
  "discovery.section.thisSeasonInAnime": "This Season in Anime",
  "discovery.section.comingSoonMovies": "Coming Soon: Movies",
  "discovery.section.comingSoonSeries": "Coming Soon: Series",
  "discovery.section.topRatedForYou": "Top Rated for You",
  "discovery.section.topRated": "Top Rated",
  "discovery.section.recommended": "Recommended",
  "discovery.notInterested": "Not interested",
  "discovery.hiddenTitles": "Hidden titles",
  "discovery.showHidden": "Show hidden",
  "discovery.updatePending": "Update pending",
  "discovery.updatePendingHint":
    "New library changes will appear after the next sync.",
  "settings.profile": "Profile",
  "settings.general": "General",
  "settings.backups": "Backups",
  "settings.enableFormLogin": "Enable login",
  "settings.securityLoginSettings": "Login settings",
  "settings.securityPasswordMinLength": "Minimum password length",
  "settings.securitySessionDuration": "Login valid for",
  "settings.securitySessionDurationInvalid":
    "Session duration must be a whole number from 1 to 365 days.",
  "settings.securityPasswordMinLengthInvalid":
    "Minimum password length must be at least {{min}}.",
  "settings.openMediaServers": "Open Media Servers",
  "settings.securitySkipLocalIps": "Skip for local IPs",
  "settings.securitySkipLocalIpsHelp":
    "When enabled, callers from 10.0.0.0/8, 172.16.0.0/12, or 192.168.0.0/16 can access Scryer without signing in.",
  "settings.securityMcpEnabled": "Allow the MCP server",
  "settings.securityMcpEnabledHelp":
    "Lets coding agents use Scryer's skills over MCP at /mcp with an API key. When off, every MCP request is refused; API keys keep working with the GraphQL API.",
  "settings.securityMcpEnvOverride":
    "SCRYER_MCP_ENABLED is set and decides whether the MCP server answers. The saved choice applies after the variable is removed.",
  "settings.securityLocalTrust": "Local network trust",
  "settings.securityLocalTrustHelp":
    "Open admin mode and Skip for local IPs trust a request because of the address it comes from. These settings narrow that trust.",
  "settings.securityLocalTrustProxyWarning":
    "Unsafe behind a reverse proxy that does not forward client addresses. Every request then arrives from the proxy's local address and skips login.",
  "settings.securityAuthlessProxyWarning":
    "Without login, Scryer admits any caller from a local address. Behind a reverse proxy that does not forward client addresses, every visitor arrives from the proxy's local address and gets full access.",
  "settings.securityRestrictLocalTrustToProxies":
    "Trust forwarded addresses only from trusted proxies",
  "settings.securityRestrictLocalTrustToProxiesHelp":
    "When on, a listed trusted proxy counts as local only when it forwards a local client address, and forwarding headers from any other caller are not trusted. Local callers that connect directly still count as local. Needs at least one trusted proxy.",
  "settings.securityLocalTrustAllowedHosts": "Allowed host names",
  "settings.securityLocalTrustAllowedHostsHelp":
    "Requests trusted by their address must name an IP address, localhost, the public URL host or one of these host names. This blocks DNS rebinding. One name per line; leave empty to turn the check off.",
  "settings.securityMfaConfigStepUp":
    "Require MFA step-up for configuration changes",
  "settings.securityMfaConfigStepUpHelp":
    "When enabled, system and facet configuration changes require a recent MFA verification.",
  "settings.securityMfaPasswordLogin": "Require MFA for password login",
  "settings.securityMfaPasswordLoginHelp":
    "When enabled, Scryer username and password sign-in requires a one-time code. Passkeys are unchanged.",
  "settings.securityTotpJellyfinLogin": "Require MFA for Jellyfin login",
  "settings.securityTotpJellyfinLoginHelp":
    "When enabled, Jellyfin password passthrough sign-in requires the user's enrolled Scryer passkey or authenticator factor.",
  "settings.securityTotpEmbyLoginHelp":
    "When enabled, Emby sign-in, through a local Emby account or Emby Connect, requires the user's enrolled Scryer passkey or authenticator factor.",
  "settings.securitySavedPreference": "Saved preference",
  "settings.securityEffectiveMode": "Effective runtime mode",
  "settings.securityOverrideTitle": "Deployment override active",
  "settings.securityOverrideDescription":
    "Environment configuration is currently overriding the saved preference. Change the deployment config and restart Scryer for a different runtime mode.",
  "settings.securityOverrideReason": "Override source: {{override}}",
  "settings.securityModeEnabled": "Form login enabled",
  "settings.securityModeDisabled": "Open admin mode",
  "settings.securityConfirmTitle": "Enable form login?",
  "settings.securityConfirmDescription":
    "Enter your password before Scryer starts requiring login.",
  "settings.securityConfirmPassword": "Password",
  "settings.securityConfirmAction": "Enable",
  "settings.securitySetAdminPasswordTitle": "Set the admin password",
  "settings.securitySetAdminPasswordDescription":
    "Your account has no password yet. Choose one now and Scryer will enable login with it.",
  "settings.securitySetAdminPasswordAction": "Set password and enable",
  "settings.securitySetAdminPasswordMinLength":
    "At least {{count}} characters.",
  "settings.securityPasswordTooShort":
    "Password must be at least {{count}} characters.",
  "settings.securityDisableConfirmTitle": "Disable form login?",
  "settings.securityDisableConfirmDescription":
    "Scryer will return to open admin mode after reload.",
  "settings.securityDisableConfirmAction": "Disable",
  "settings.securityCredentialsInvalid": "Invalid password.",
  "settings.securityCredentialsInsufficient":
    "That account cannot manage settings.",
  "settings.mfaStepUpTitle": "Verify to open settings",
  "settings.securityAccessControl": "Access control",
  "profile.apiKeyMfaTitle": "Verify to create an API key",
  "profile.apiKeyMfaDescription":
    "Enter an authenticator or recovery code to continue creating your API key.",
  "profile.apiKeyMfaCode": "Authenticator or recovery code",
  "settings.mfaStepUpDescription":
    "Enter an authenticator code before viewing or changing configuration settings.",
  "settings.mfaStepUpSubmit": "Continue",
  "settings.mfaStepUpVerifying": "Verifying...",
  "settings.mfaStepUpVerified": "Settings access verified.",
  "settings.mfaStepUpFailed": "Could not verify that code. Try again.",
  "settings.mfaStepUpRequiredAgain":
    "Your settings verification expired. Enter a new authenticator code to continue.",
  "settings.mfaStepUpPolicyLoadFailed":
    "Settings verification status could not be loaded",
  "settings.mfaStepUpPolicyLoadFailedDescription":
    "Retry before viewing or changing configuration settings.",
  "settings.mfaStepUpPolicyRetry": "Retry",
  "settings.securityEnabledSuccess": "Form login enabled.",
  "settings.securityDisabledSuccess":
    "Form login disabled. Reloading into open admin mode…",
  "settings.securityPreferenceSaved": "Security preference saved.",
  "settings.securityLoadFailed": "Failed to load security settings.",
  "settings.securitySaveFailed": "Failed to save security settings.",
  "settings.externalAuthLoginEnabled": "Login enabled",
  "settings.mediaServerLoginRequiresFormLogin":
    "Enable form login before enabling media-server login.",
  "settings.openSecuritySettings": "Open security settings",
  "settings.externalAuthLinkingEnabled": "Linking enabled",
  "settings.externalAccountInvites": "External account invites",
  "settings.externalAccountInviteRequired":
    "Choose a user and media server account.",
  "settings.externalAccountInviteCreated": "External account invite created.",
  "settings.externalAccountInviteFailed":
    "Failed to create external account invite.",
  "settings.mediaServerUser": "Media server user",
  "settings.mediaServerUserSearchPlaceholder": "Search media server users",
  "settings.mediaServerUserSearchFailed": "Media server user search failed.",
  "settings.mediaServerUserPickerEmpty": "No media server users found.",
  "settings.mediaServerUserPickerServerEmpty": "No users found on this server.",
  "settings.previousExternalAccountInvites": "Previous invites",
  "settings.noExternalAccountInvites": "No external account invites yet.",
  "settings.externalAccountInviteStatusDisabled": "Disabled",
  "settings.externalAccountInviteStatusLoggedIn": "Logged in",
  "settings.externalAccountInviteStatusPending": "Pending",
  "settings.externalAccountInviteStatusActive": "Active",
  "settings.externalAccountInviteProviderUser": "Provider user",
  "settings.externalAccountInviteCreatedAt": "Created",
  "settings.externalAccountInviteLastLogin": "Last login",
  "settings.provider": "Provider",
  "settings.createInvite": "Create invite",
  "settings.users": "Users",
  "settings.indexers": "Indexers",
  "settings.indexerSearch": "Indexer Search",
  "settings.indexerClients": "Client management",
  "indexerClients.endpoints": "Endpoints",
  "indexerClients.existing": "Indexer clients",
  "indexerClients.none": "No indexer clients yet.",
  "indexerClients.key": "Key",
  "indexerClients.protocol.newznab": "Newznab",
  "indexerClients.protocol.torznab": "Torznab",
  "indexerClients.rotateConfirmTitle": "Rotate the key for {{name}}?",
  "indexerClients.revokeConfirmTitle": "Revoke the key for {{name}}?",
  "indexerClients.mfaTitle": "Verify to change indexer clients",
  "indexerClients.mfaDescription":
    "Enter an authenticator or recovery code to continue changing indexer clients.",
  "indexerClients.secretOnce": "Save this key now. It will not be shown again.",
  "indexerClients.apiKey": "API key",
  "indexerClients.keyActive": "Key active",
  "indexerClients.keyRevoked": "Key revoked",
  "indexerClients.lastUsed": "Last used",
  "indexerClients.never": "Never",
  "indexerClients.outcome.caps": "Capabilities response prepared",
  "indexerClients.outcome.search": "Search response prepared",
  "indexerClients.outcome.partial": "Partial search response prepared",
  "indexerClients.outcome.artifact": "Download fetched",
  "indexerClients.outcome.refused": "Request refused",
  "indexerClients.outcome.unavailable": "Request temporarily unavailable",
  "indexerClients.outcome.failed": "Request failed",
  "indexerClients.outcome.unknown": "Outcome unavailable",
  "indexerClients.edit": "Edit client",
  "indexerClients.rotate": "Rotate key",
  "indexerClients.revoke": "Revoke key",
  "indexerClients.create": "Create client",
  "indexerClients.name": "Client name",
  "indexerClients.protocols": "Allowed protocols",
  "indexerClients.grants": "Granted indexers",
  "indexerClients.allCategories": "Allow all categories on this indexer",
  "indexerClients.grantAll": "Grant every indexer",
  "indexerClients.grantIndexer": "Indexer",
  "indexerClients.granted": "Granted",
  "indexerClients.grantAllCategories": "All categories",
  "indexerClients.enableRequiresKey":
    "Rotate the key before enabling this client.",
  "indexerClients.error.enableRequiresKey":
    "This client's key was revoked. Rotate the key before enabling it.",
  "indexerClients.categories": "Allowed categories",
  "indexerClients.noCategories":
    "No categories selected: this indexer will return no results to the client.",
  "indexerClients.save": "Save client",
  "indexerClients.keyChangeWarning":
    "The current key and its retrieval links will stop working immediately. Update the tool with a new key to restore access.",
  "indexerClients.error.session":
    "Sign in with your account to manage indexer clients. Skipping login for local IPs does not cover client keys.",
  "indexerClients.error.permissions":
    "Every application permission is required to manage indexer clients.",
  "indexerClients.error.key":
    "The client key is invalid, revoked, or disabled.",
  "indexerClients.error.unavailable":
    "Indexer client management is unavailable.",
  "indexerClients.error.missing":
    "This client no longer exists. Refresh the client list.",
  "indexerClients.error.changed":
    "This client changed. Refresh the client list and reopen it before saving.",
  "indexerClients.error.name":
    "Enter a client name of 1 to 120 bytes without control characters.",
  "indexerClients.error.grant":
    "Select existing individual indexers once each, with valid category restrictions.",
  "indexerClients.error.revision":
    "This client's revision capacity is exhausted.",
  "settings.proxies": "Proxies",
  "settings.proxyUsername": "Username",
  "settings.proxyPassword": "Password",
  "settings.proxyCredentialsStored": "Credentials set",
  "settings.proxyCredentialUnchanged": "Unchanged",
  "settings.proxyClearCredentials": "Clear stored credentials",
  "settings.proxyCredentialsHelp":
    "Credentials are stored encrypted and never shown again. Leave both empty if the proxy needs none.",
  "settings.proxyCredentialsStoredHelp":
    "Credentials are stored for this proxy. Leave the fields empty to keep them, or type new values to replace them.",
  "settings.proxyRemoteDns": "Resolve DNS at proxy",
  "settings.proxyRemoteDnsHelp":
    "Resolving DNS at the proxy is the socks5h behaviour: the proxy looks up destination hostnames instead of this machine.",
  "settings.proxiesHelp":
    "Proxies carry traffic for the indexers and download clients you assign them to. A solver answers browser challenges, a standard proxy is an HTTP or SOCKS hop, and a tunnel dials its own transport.",
  "settings.proxyFamilySolver": "Solver",
  "settings.proxyFamilyStandard": "Standard",
  "settings.proxyFamilyTunnel": "Tunnel",
  "settings.proxyFamilyOther": "Other",
  "settings.proxyHealth": "Health",
  "settings.proxyLastError": "Last error",
  "settings.proxyHealthHealthy": "Healthy",
  "settings.proxyHealthUnhealthy": "Unhealthy",
  "settings.proxyEmpty": "No proxies configured.",
  "settings.proxyTest": "Test",
  "settings.proxyTestTitle": "Test {{name}}",
  "settings.proxyTestUrl": "Test URL",
  "settings.proxyTestDescription":
    "Fetch this URL through the saved proxy and show the public IP reported by the endpoint.",
  "settings.proxyTestSolverDescription":
    "Ask the solver to fetch this URL and show its outbound IP. This checks fetching, but does not verify challenge solving or the route used by other Scryer traffic.",
  "settings.proxyTestRunning": "Testing the outbound connection…",
  "settings.proxyTestExitIp": "Proxy exit IP",
  "settings.proxyTestSolverIp": "Solver exit IP",
  "settings.proxyTestNoIp": "Response did not contain a recognizable IP.",
  "settings.proxyTimeout": "Timeout",
  "settings.proxyCreateNew": "Connect proxy",
  "settings.proxyCreate": "Create proxy",
  "settings.proxyUpdate": "Update proxy",
  "settings.proxyDeleteConfirmDescription": "Delete proxy {{name}}?",
  "settings.proxyValidation": "A name and a base URL are required.",
  "settings.proxyEndpoint": "Endpoint",
  "settings.proxyEndpointHelp":
    "ssh://host:port. Port 22 is used when you leave it out.",
  "settings.proxyAssignment": "Proxy",
  "settings.proxyDirect": "Direct (no proxy)",
  "settings.proxyMissing": "Missing proxy",
  "settings.proxyMissingHelp": "The assigned proxy was not found.",
  "settings.proxyDisabledHelp": "The assigned proxy is disabled.",
  "settings.proxyDisabledSuffix": "(disabled)",
  "settings.proxyClearPassword": "Clear stored password",
  "settings.proxyTunnelAuthHelp":
    "SSH requires a username and an Ed25519 or ML-DSA private key. Password authentication is not supported.",
  "settings.proxyPrivateKey": "Private key",
  "settings.proxyPrivateKeyHelp":
    "Ed25519 and ML-DSA (ssh-mldsa44-ed25519) private keys are supported; generate one with `ssh-keygen -t mldsa44-ed25519` (OpenSSH 10.6 or newer) or `ssh-keygen -t ed25519` and paste the OpenSSH private key",
  "settings.proxyPrivateKeyStored": "Private key set",
  "settings.proxyPrivateKeyUnchanged":
    "A private key is stored. Paste a new one to replace it.",
  "settings.proxyClearPrivateKey": "Clear stored private key",
  "settings.proxyPrivateKeyPassphrase": "Key passphrase",
  "settings.proxyPrivateKeyPassphraseHelp":
    "Only needed when the private key is passphrase protected.",
  "settings.proxyHostKey": "Host key",
  "settings.proxyHostKeyPinnedAt": "Pinned {{time}}.",
  "settings.proxyHostKeyUnpinned":
    "Not pinned yet. The first successful connection pins the server's host key.",
  "settings.proxyHostKeyReset": "Reset host key",
  "settings.proxyHostKeyResetDescription":
    "Forget the pinned host key. The next connection trusts and pins whatever the server offers, so do this only when you know the server's key really changed.",
  "settings.proxyValidationTunnelUsername": "A tunnel needs a username.",
  "settings.proxyValidationTunnelAuth":
    "An SSH tunnel needs an Ed25519 or ML-DSA private key.",
  "settings.downloadClientProxyHelp":
    "Any proxy kind may be assigned. A challenge solver has no effect on a native client, whose requests are not made by a plugin guest.",
  "status.proxyCreated": "Proxy created.",
  "status.proxyUpdated": "Proxy updated.",
  "status.proxyDeleted": "Deleted proxy {{name}}.",
  "status.proxyTestPassed": "Proxy test passed.",
  "status.proxyTestFailed": "Proxy test failed.",
  "status.editingProxy": "Editing proxy {{name}}.",
  "status.proxyHostKeyReset":
    "Host key reset for {{name}}. The next connection pins the server again.",
  "settings.proxyEndpointHelpWireguard":
    "wireguard://host:port. Port 51820 is used when you leave it out.",
  "settings.proxyPrivateKeyHelpWireguard":
    "WireGuard keys are 32 bytes of base64, exactly as `wg genkey` prints them (44 characters ending in `=`)",
  "settings.proxyPeerPublicKey": "Peer public key",
  "settings.proxyPeerPublicKeyHelp":
    "The `PublicKey` line from the server's `[Peer]` section. A public key is public, so it is shown in full.",
  "settings.proxyPresharedKey": "Preshared key",
  "settings.proxyPresharedKeyHelp":
    "Optional. The `PresharedKey` line, when the server uses one.",
  "settings.proxyPresharedKeyStored": "Preshared key set",
  "settings.proxyPresharedKeyUnchanged":
    "A preshared key is stored. Paste a new one to replace it.",
  "settings.proxyClearPresharedKey": "Clear stored preshared key",
  "settings.proxyTunnelAddresses": "Addresses",
  "settings.proxyTunnelAddressesHelp":
    "The `Address` line from the `[Interface]` section, for example 10.6.0.2/32. One per line, or comma separated.",
  "settings.proxyTunnelDnsServers": "DNS servers",
  "settings.proxyTunnelDnsServersHelp":
    "Optional resolvers reached through the tunnel, one per line or comma separated. Without one, destinations must be addressed by IP.",
  "settings.proxyTunnelMtu": "MTU",
  "settings.proxyTunnelMtuHelp":
    "Optional, between {{min}} and {{max}}. Leave it empty for the default of {{default}}.",
  "settings.proxyTunnelKeepalive": "Keepalive",
  "settings.proxyTunnelKeepaliveHelp":
    "Optional, in seconds. Leave it empty for the default of {{default}}, or set 0 to switch keepalive off.",
  "settings.proxyTunnelPublicKey": "This tunnel's public key",
  "settings.proxyTunnelPublicKeyHelp":
    "Paste this into the server's `[Peer]` section as its `PublicKey` line.",
  "settings.proxyTunnelPublicKeyPending":
    "Saved after the private key is stored.",
  "settings.proxyTunnelPublicKeyCopy": "Copy",
  "settings.proxyImportConfig": "Import a WireGuard configuration",
  "settings.proxyImportConfigHelp":
    "Paste the whole configuration your VPN provider gave you, or choose the .conf file, and the fields below are filled from it. Every field also takes a single line pasted on its own.",
  "settings.proxyImportConfigApply": "Fill the form",
  "settings.proxyImportConfigFile": "Choose a file",
  "status.proxyImportConfigFilled":
    "Filled the form from the WireGuard configuration.",
  "status.proxyImportConfigUnreadable":
    "That does not look like a WireGuard configuration.",
  "status.proxyImportConfigFirstPeer":
    "It has {{count}} peers; only the first was imported.",
  "status.proxyImportConfigIgnored":
    "Ignored {{keys}}, which a tunnel proxy does not use.",
  "settings.proxyValidationWireguardPrivateKey":
    "WireGuard needs a private key.",
  "settings.proxyValidationWireguardPeerPublicKey":
    "WireGuard needs the peer's public key.",
  "settings.proxyValidationWireguardAddresses":
    "WireGuard needs at least one interface address, for example 10.6.0.2/32.",
  "settings.proxyValidationWireguardKeyShape":
    "{{field}} does not look like a WireGuard key: they are 32 bytes of base64, exactly as `wg genkey` prints them (44 characters ending in `=`).",
  "settings.proxyValidationWireguardMtu":
    "The tunnel MTU must be between {{min}} and {{max}}.",
  "settings.proxyValidationWireguardKeepalive":
    "Keepalive is a whole number of seconds, and 0 switches it off.",
  "status.proxyTunnelPublicKeyCopied": "Public key copied.",
  "settings.qualityProfiles": "Quality Profiles",
  "settings.downloadClients": "Download Clients",
  "settings.mediaServers": "Media Servers",
  "settings.downloadClientRouting": "Download Client Routing",
  "settings.indexerRouting": "Indexer Routing",
  "settings.moviesSettings": "Movie Settings",
  "settings.seriesSettings": "Series Settings",
  "settings.animeSettings": "Anime settings",
  "facetSettings.general": "General",
  "facetSettings.quality": "Quality",
  "facetSettings.renaming": "Renaming",
  "facetSettings.routing": "Routing",
  "facetSettings.scoringPersona": "Scoring persona",
  "facetSettings.scoringPersonaOverrideLabel": "Persona override",
  "facetSettings.scoringPersonaUseDefault": "Use profile default",
  "facetSettings.scoringBehavior": "Scoring behavior",
  "facetSettings.scoringBehaviorHint":
    "How releases are scored at search time. Determined by the persona. Edit the quality profile for fine-grained control.",
  "persona.trait.balanced.source":
    "Source: standard preferences (BluRay > WEB-DL > WeRip)",
  "persona.trait.balanced.audio": "Audio: balanced codec weighting",
  "persona.trait.balanced.x265": "x265: penalized below 4K",
  "persona.trait.balanced.size": "File size: oversized files are penalized",
  "persona.trait.balanced.remux": "Remux: not prioritized by default",
  "persona.trait.balanced.hdr": "HDR: Dolby Vision and HDR10 rewarded",
  "persona.trait.audiophile.source": "Source: BluRay strongly preferred",
  "persona.trait.audiophile.audio":
    "Audio: lossless codecs heavily weighted (TrueHD, DTS-X, FLAC)",
  "persona.trait.audiophile.x265": "x265: strongly penalized below 4K",
  "persona.trait.audiophile.size": "File size: larger files preferred",
  "persona.trait.audiophile.remux": "Remux: very high bonus",
  "persona.trait.audiophile.hdr": "HDR: Dolby Vision highly rewarded",
  "persona.trait.efficient.source": "Source: WEB-DL and WEB-Rip preferred",
  "persona.trait.efficient.audio":
    "Audio: lossy codecs acceptable (DDP preferred)",
  "persona.trait.efficient.x265": "x265: rewarded at all resolutions",
  "persona.trait.efficient.size":
    "File size: compact encodes preferred, oversized files strongly penalized",
  "persona.trait.efficient.remux": "Remux: not prioritized",
  "persona.trait.efficient.hdr": "HDR: standard",
  "persona.trait.compatible.source": "Source: WEB-DL preferred",
  "persona.trait.compatible.audio":
    "Audio: DDP and AAC prioritized for broad device support",
  "persona.trait.compatible.x265": "x265: H.264 preferred over H.265",
  "persona.trait.compatible.size": "File size: oversized files are penalized",
  "persona.trait.compatible.remux": "Remux: not prioritized",
  "persona.trait.compatible.hdr":
    "HDR: Dolby Vision penalized (compatibility risk)",
  "settings.moviesLibrarySettings": "Movie media settings",
  "settings.seriesLibrarySettings": "Series media settings",
  "libraryFilter.all": "All Libraries",
  "libraryFilter.selectedCount": "{{count}} libraries",
  "settings.librariesLabel": "Libraries",
  "settings.libraryNameLabel": "Library name",
  "settings.libraryNamePlaceholder": "Kids",
  "settings.libraryNewButton": "New library",
  "settings.librarySaveAndScanButton": "Save & Scan",
  "settings.librarySaveOnlyButton": "Save only",
  "settings.libraryDeleteButton": "Delete library",
  "settings.libraryDeleteConfirm":
    "Delete {{name}}? Media files on disk will not be removed.",
  "settings.libraryRemoveRootsTitle": "Remove root folders",
  "settings.libraryRemoveRootsConfirm":
    "Removing {{paths}} also removes every title under it from the catalog. Media files on disk will not be removed.",
  "settings.libraryRemoveRootsEntry": "{{path}} ({{count}} titles)",
  "settings.libraryRemoveRootsEntry.one": "{{path}} ({{count}} title)",
  "settings.libraryRootsRemovedTitles":
    "Library saved. Titles removed from the catalog: {{count}}.",
  "settings.libraryEmpty": "No libraries available.",
  "settings.libraryCreated": "Library created.",
  "settings.librarySaved": "Library saved.",
  "settings.libraryDeleted": "Library deleted.",
  "settings.librarySaveFailed": "Failed to save library.",
  "settings.libraryDeleteFailed": "Failed to delete library.",
  "settings.libraryDeleteQueued":
    "Deleting the library. It stays listed until its titles are removed.",
  "settings.libraryDeleteProgressClearing":
    "Clearing title records: {{processed}} of {{total}}",
  "settings.libraryDeleteProgressDeleting":
    "Removing titles: {{processed}} of {{total}}",
  "settings.librarySettingsLoadFailed": "Failed to load library settings.",
  "settings.libraryRequiredAudioLabel": "Required audio",
  "settings.libraryEffectiveAudio": "Effective: {{value}}",
  "settings.libraryEffectiveValue": "Effective: {{value}}",
  "settings.searchLanguages": "Release search languages",
  "settings.searchLanguagesHelp":
    "Release names to also search, in order. Automatic searches fall back to them; interactive searches try them all.",
  "settings.searchAliases": "Custom release names",
  "settings.searchAliasesHelp": "Separate names with semicolons",
  "settings.libraryMetadataLanguageLabel": "Metadata language",
  "settings.libraryEffectiveMetadataLanguage": "Effective: {{value}}",
  "settings.librarySeasonFoldersLabel": "Season folders",
  "settings.libraryEffectiveSeasonFolders": "Effective: {{value}}",
  "settings.libraryInheritGlobal": "Inherit global default",
  "settings.useSeasonFoldersLabel": "Use season folders",
  "settings.useSeasonFoldersHelp":
    "Place episodic files in their season or specials folder.",
  "settings.libraryQualityProfileLabel": "Quality profile",
  "settings.libraryRequestQualityProfilesLabel": "Request profiles",
  "settings.libraryRequestQualityProfilesHelp":
    "Leave empty to let requests use the library quality profile.",
  "settings.libraryInheritFacet": "Inherit catalog default",
  "settings.libraryCustomRouting": "Custom library routing",
  "settings.libraryEffectiveProfile": "Effective: {{value}}",
  "settings.libraryScoringPersonaLabel": "Scoring persona",
  "settings.libraryEffectivePersona": "Effective: {{value}}",
  "settings.rootFoldersLabel": "Root folders",
  "settings.rootFoldersEmpty":
    "No root folders configured. Add at least one path.",
  "settings.rootFoldersHelp":
    "Root folders are the top-level directories where media is stored. The default folder is used for new titles.",
  "settings.rootFolderAdd": "Add root folder",
  "settings.rootFolderEdit": "Edit root folder",
  "settings.rootFolderConflict":
    "This root folder is already used by {{libraries}}.",
  "settings.rootFolderSetDefault": "Set as default",
  "settings.rootFolderInvalid": "Invalid",
  "settings.rootFolderInvalidTooltip":
    "Scryer could not browse this root folder from the host.",
  "settings.rootFolderValidationUnavailable":
    "Root folder validation is temporarily unavailable. Saved paths have not been marked invalid.",
  "settings.unsavedLibraryChangesTitle": "Unsaved library changes",
  "settings.unsavedLibraryChangesConfirm":
    "Discard your unsaved library changes and leave this page?",
  "settings.libraryScanTitle": "Library scan",
  "settings.libraryScanButton": "Scan library",
  "settings.libraryScanRunning": "Scanning library…",
  "settings.libraryScanSummary":
    "{{imported}} imported, {{skipped}} skipped, {{unmatched}} unmatched.",
  "settings.libraryScanFailed": "Library scan failed.",
  "settings.libraryScanCancel": "Cancel",
  "settings.libraryScanRunInBackground": "Run in background",
  "settings.libraryScanCancelFailed": "Failed to cancel library scan.",
  "settings.libraryScanCanceledSummary":
    "Library scan canceled. {{imported}} imported, {{skipped}} skipped, {{unmatched}} unmatched.",
  "settings.libraryScanToastTitle": "{{facet}} library scan",
  "settings.libraryScanDiscovering": "Discovering titles…",
  "settings.libraryScanProgressPending": "Waiting for discovery…",
  "settings.libraryScanProgressCalculatingTotal": "Calculating total…",
  "settings.libraryScanProgressScannedCount": "{{count}} scanned",
  "settings.libraryScanTitleMatch": "Title Match",
  "settings.libraryScanFilesScanned": "Media Analysis",
  "settings.libraryScanNoTitleMatchNeeded": "No title matching needed",
  "settings.libraryScanNoFilesToScan": "No media analysis needed",
  "settings.libraryScanAlreadyRunning":
    "{{facet}} library scan is already running.",
  "settings.libraryScanProgressCount": "{{current}} / {{total}}",
  "settings.libraryScanScanningSubtitle":
    "Found {{count}} titles · analyzing media…",
  "settings.libraryScanDoneSubtitle": "Scan complete · {{count}} titles",
  "settings.libraryScanIssuesSubtitle":
    "Completed with issues · {{count}} titles",
  "settings.libraryScanFailedSubtitle": "Scan failed",
  "settings.libraryScanCanceledSubtitle": "Scan canceled",
  "settings.libraryScanBadgeDone": "Done",
  "settings.libraryScanBadgeReview": "Review",
  "settings.libraryScanBadgeFailed": "Failed",
  "settings.libraryScanBadgeCanceled": "Canceled",
  "settings.libraryScanViewTitles": "View {{count}} titles",
  "settings.libraryScanReviewUnmatched": "Review {{count}} unmatched",
  "jobs.title": "Jobs",
  "jobs.schedule": "Schedule",
  "jobs.never": "Never",
  "jobs.runSummaryCompleted": "Completed",
  "jobs.runSummaryRunning": "Running",
  "jobs.recentRuns": "Recent runs",
  "jobs.loadingRecentRuns": "Loading recent runs…",
  "jobs.noRunsYet": "No runs recorded yet.",
  "jobs.healthCheckIssues": "Health check issues",
  "jobs.fullHashBackfillFailures": "Files that could not be hashed",
  "jobs.fullHashBackfillFailuresMore": "…and {{count}} more not listed",
  "jobs.nextRunPrefix": "Next run: {{value}}",
  "jobs.nothingToDo": "Nothing to do, checked {{value}}",
  "jobs.startedAt": "Started {{value}}",
  "activity.jobs.queuedAt": "Queued {{value}}",
  "jobs.completedAt": "Completed {{value}}",
  "jobs.failedToTrigger": "Failed to trigger job",
  "jobs.column.name": "Name",
  "jobs.column.schedule": "Schedule",
  "jobs.column.nextRun": "Next run",
  "jobs.column.lastRun": "Last run",
  "jobs.column.status": "Status",
  "jobs.action.run": "Run",
  "jobs.scheduleReason.SCRIPTS_SCHEDULE_INVALID":
    "This schedule is no longer valid, so the script will not run on it. Edit the script to choose a new schedule.",
  "jobs.scheduleReason.unknown":
    "This schedule cannot be evaluated, so the script will not run on it.",
  "jobs.action.runNow": "Run now",
  "jobs.cancelSearchRequested":
    "Cancellation requested. The current search step will finish before the remaining steps stop.",
  "jobs.cancelSearchNotRunning": "This search is no longer running.",
  "jobs.cancelSearchFailed": "Could not cancel the search.",
  "jobs.action.runArtworkNow": "Run now (override schedule)",
  "jobs.status.idle": "Idle",
  "jobs.status.queued": "Queued",
  "jobs.status.discovering": "Discovering",
  "jobs.status.running": "Running",
  "jobs.status.completed": "Completed",
  "jobs.status.warning": "Warning",
  "jobs.status.failed": "Failed",
  "jobs.status.paused": "Paused",
  "jobs.status.cancelling": "Cancelling",
  "jobs.status.cancelled": "Cancelled",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_SCRATCH_IN_USE":
    "{{workspaces}} download workspace(s) hold {{bytes}} bytes of extracted archives",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED":
    "{{blocked}} download(s) failed to extract on every attempt; retry their import to try again",
  "jobs.healthCheckReason.ARCHIVE_WORKSPACE_UNMARKED_ENTRIES":
    "{{unmarked}} item(s) in the .scry-ex folders of library roots were not made by Scryer and are left in place",
  "jobs.triggerSource.manual": "Manual",
  "jobs.triggerSource.scheduledStartup": "Scheduled startup",
  "jobs.triggerSource.scheduledInterval": "Scheduled interval",
  "jobs.triggerSource.scheduledDaily": "Scheduled daily",
  "jobs.triggerSource.systemInternal": "System internal",
  "jobs.triggerSource.rule": "Rule",
  "jobs.triggerSource.qualityProfile": "Quality profile",
  "jobs.builtin.title": "Job schedule",
  "jobs.custom.title": "Your jobs",
  "jobs.custom.description": "Scripts you run on a schedule or on demand.",
  "jobs.custom.add": "Add job",
  "jobs.custom.addTitle": "Add job",
  "jobs.custom.editTitle": "Edit job",
  "jobs.custom.editorDescription":
    "Write a script or point to one on disk, then choose when it runs.",
  "jobs.custom.empty": "No jobs yet. Add a script to run it on a schedule.",
  "jobs.custom.edit": "Edit job",
  "jobs.custom.enable": "Enable job",
  "jobs.custom.disable": "Disable job",
  "jobs.custom.disabled": "Disabled",
  "jobs.custom.delete": "Delete job",
  "jobs.custom.capturedOutput": "Captured output",
  "jobs.custom.noOutput": "No runs with captured output yet.",
  "jobs.custom.started": "Started",
  "jobs.custom.duration": "Duration",
  "jobs.custom.exitCode": "Exit code",
  "deletePreview.counting": "Counting files to delete...",
  "deletePreview.error": "Unable to prepare delete preview.",
  "deletePreview.folderUnknown":
    "Scryer can't tell which folder holds this title's files, so it won't delete anything from disk.",
  "deletePreview.removeFromCatalogOnly": "Remove from catalog only",
  "deletePreview.files": "Files",
  "deletePreview.media": "Media",
  "deletePreview.subtitles": "Subtitles",
  "deletePreview.images": "Images",
  "deletePreview.other": "Other",
  "deletePreview.folders": "Folders",
  "deletePreview.samplePaths": "Sample paths",
  "deletePreview.confirmPrompt": "Type DELETE to confirm this delete.",
  "settings.movieSettingsSaved": "Movie settings saved.",
  "settings.seriesSettingsSaved": "Series settings saved.",
  "settings.qualityProfileSection": "Quality profile",
  "settings.qualityProfileGlobalLabel": "Default quality profile (global)",
  "settings.qualityProfileNameRequired": "Quality profile name is required.",
  "settings.qualityProfileNameDuplicate":
    "Quality profile names must be unique.",
  "settings.qualityProfileGlobalHelp":
    "Used when a category does not override it.",
  "settings.qualityProfileOverrideLabel": "{{category}} quality override",
  "settings.qualityProfileOverridesLabel": "Category quality profile overrides",
  "settings.qualityProfileOverrideHelp":
    "Use inherit to fall back to the global default for this content category.",
  "settings.qualityProfileInheritLabel": "Inherit from global",
  "settings.qualityProfileInheritNamed": "Inherit from global ({{name}})",
  "settings.qualityProfileCatalogInvalid":
    "Quality profile catalog is not valid JSON.",
  "settings.qualityProfileUnknown": 'Unknown quality profile id "{{id}}".',
  "settings.qualitySettingsSaved": "Quality settings saved.",
  "settings.audioLanguagePreferences": "Audio Language Preferences",
  "settings.audioLanguagePreferencesInfo":
    "Rank releases by audio language without rejecting any. Unlike required languages, a release without these languages is still taken when nothing better exists, and replaced once a better one appears.",
  "settings.libraryAudioLanguagePreferencesHelp":
    "Overrides for this library. An empty list or an inherit choice uses the catalog default.",
  "settings.audioPreferredLanguages": "Preferred languages",
  "settings.audioPreferredLanguagesHint":
    "In order of preference. A release carrying the first language ranks above one carrying only the second, and so on. A file without any of them stays an upgrade target.",
  "settings.audioPreferredMoveUp": "Move {{language}} up",
  "settings.audioPreferredMoveDown": "Move {{language}} down",
  "settings.audioOptionalLanguages": "Optional languages",
  "settings.audioOptionalLanguagesHint":
    "Nice to have. Among releases of the same quality, the one carrying more of these languages wins.",
  "settings.audioOptionalKeepSearching":
    "Keep searching for optional languages",
  "settings.audioOptionalKeepSearchingHint":
    "When on, a file missing optional languages stays an upgrade target. When off, such releases still replace it when found, but none are searched for.",
  "settings.downloadClientRoutingSaved": "Download client routing saved.",
  "settings.downloadClientRoutingSavedFor":
    'Download client routing saved for "{{name}}".',
  "settings.delayProfiles": "Delay Profiles",
  "settings.acquisition": "Acquisition",
  "settings.acquisitionSaved": "Acquisition settings saved.",
  "settings.acquisitionEnabled": "Automatic acquisition",
  "settings.acquisitionEnabledHelp":
    "Searches indexers for missing and upgradable items, follows RSS feeds and handles failed downloads. When off, Scryer searches only when you ask it to.",
  "qualityProfile.minUpgradeScoreDelta": "Same-tier minimum score delta",
  "qualityProfile.minUpgradeScoreDeltaInfo":
    "A release in the same quality tier must beat the current file's score by at least this much.",
  "qualityProfile.minMissingEpisodesForPack":
    "Minimum missing episodes for a pack",
  "qualityProfile.minMissingEpisodesForPackInfo":
    "A season pack is searched only when at least this many episodes of the season are missing. Default 2. At 1, an automatic search for one missing episode can also take a pack, which can download episodes you already have.",
  "qualityProfile.minMissingPercentForSeriesPack":
    "Minimum missing episodes for a multi-season pack (%)",
  "qualityProfile.minMissingPercentForSeriesPackInfo":
    "A multi-season pack is considered only when more than this percentage of the series' episodes is missing. Default 30. At 0, any missing episode qualifies; at 100, multi-season packs are never taken.",
  "settings.acquisitionConvergence": "Search schedule",
  "settings.acquisitionPollIntervalSeconds": "Download check interval",
  "settings.acquisitionPollIntervalSecondsHelp":
    "How often download clients are checked for failed downloads. A change takes effect after Scryer restarts.",
  "settings.acquisitionWalkIntervalSeconds": "Library search interval",
  "settings.acquisitionWalkIntervalSecondsHelp":
    "How often Scryer looks for missing and upgradable items and searches for some of them. Adding a title or changing a quality profile starts a search right away.",
  "settings.acquisitionWalkIntensity": "Search intensity",
  "settings.acquisitionWalkIntensityHelp":
    "How much of the machine library searches may use. Normal drops to Quiet once more than 10,000 items are wanted. Eager never does.",
  "settings.acquisitionWalkIntensity.QUIET":
    "Quiet: about a tenth of the time, one title at a time",
  "settings.acquisitionWalkIntensity.NORMAL":
    "Normal: about a fifth of the time, two titles at a time",
  "settings.acquisitionWalkIntensity.EAGER":
    "Eager: about half the time, four titles at a time",
  "settings.acquisitionMaxScopesPerCycle": "Items checked per search",
  "settings.acquisitionMaxScopesPerCycleHelp":
    "The most wanted items one library search looks at. Indexer rate limits decide how many searches are actually sent.",
  "settings.acquisitionReconvergeDays": "Search again after",
  "settings.acquisitionReconvergeDaysHelp":
    "Once an item has been searched on every indexer, RSS feeds watch for new releases. Set a number of days to search it again anyway, in case a feed misses something. 0 turns this off.",
  "settings.movieAvailability": "Movie availability",
  "settings.libraryMovieAvailabilityDescription":
    "Override the Movie facet's availability settings for this library. Each movie can still set its own minimum availability.",
  "settings.movieAvailabilityFacetDescription":
    "When automatic search starts looking for a movie. Each movie library can override these settings, and each movie can set its own minimum availability.",
  "settings.movieDefaultAvailability": "Default minimum availability",
  "settings.movieDefaultAvailabilityHelp":
    "Applies to every movie that does not set its own minimum availability.",
  "settings.movieReleaseMarket": "Release market",
  "settings.movieReleaseMarketHelp":
    "Two-letter ISO-3166 country code used to select theatrical, digital, and physical dates.",
  "settings.movieAvailabilityDelay": "Availability offset (days)",
  "settings.movieAvailabilityDelayHelp":
    "Negative values allow early acquisition; positive values delay it. Zero starts on the release date.",
  "settings.movieAvailabilityStatus.available": "Available",
  "settings.movieAvailabilityStatus.waiting": "Waiting",
  "settings.movieAvailabilityStatus.unknown": "Unknown",
  "settings.movieAvailability.known": "Known date",
  "settings.movieAvailability.estimated": "Estimated date",
  "settings.movieAvailability.reason.available":
    "The selected threshold has been met.",
  "settings.movieAvailability.reason.release_dates_unknown":
    "Release dates are not known yet.",
  "settings.movieAvailability.reason.release_market_refresh_pending":
    "Refreshing dates for selected market.",
  "settings.movieAvailability.reason.theatrical_release_date_unknown":
    "Theatrical release date is unknown.",
  "settings.movieAvailability.reason.home_release_date_unknown":
    "Digital or physical release date is unknown.",
  "settings.movieAvailability.reason.home_release_date_unusable":
    "Known home-release date could not be read.",
  "settings.movieAvailability.reason.home_release_date_estimated_worldwide":
    "Estimated from the earliest digital or physical release in any market.",
  "settings.movieAvailability.reason.home_release_date_estimated_from_worldwide_theatrical":
    "Estimated 90 days after the earliest theatrical release in any market.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_worldwide":
    "Estimated from the earliest theatrical release in any market.",
  "settings.movieAvailability.reason.theatrical_release_date_estimated_from_worldwide_home":
    "Estimated from the earliest home release in any market.",
  "settings.movieAvailability.reason.waiting_for_release_date":
    "Waiting for release date.",
  "settings.movieAvailability.reason.effective_release_date_out_of_range":
    "Effective release date is out of range.",
  "settings.delayProfileExisting": "Existing delay profiles",
  "settings.delayProfileNone":
    "No delay profiles configured. Releases will be grabbed immediately.",
  "settings.delayProfileCreate": "Create profile",
  "settings.delayProfileCreateNew": "Create new delay profile",
  "settings.delayProfileEdit": "Edit Profile",
  "settings.delayProfileConfirmDiscardTitle":
    "Discard current delay profile edits?",
  "settings.delayProfileConfirmDiscardDescription":
    "Your current delay profile edits will be lost.",
  "settings.delayProfileDeleteConfirm": "Delete this delay profile?",
  "settings.delayProfileNameLabel": "Name",
  "settings.delayProfileNamePlaceholder": "e.g. Wait for better quality",
  "settings.delayProfileNameRequired": "Delay profile name is required.",
  "settings.delayProfileUsenetDelay": "Usenet delay (minutes)",
  "settings.delayProfileUsenetDelayHelp":
    "How long to hold usenet releases before grabbing. 0 = grab immediately.",
  "settings.delayProfileTorrentDelay": "Torrent delay (minutes)",
  "settings.delayProfileTorrentDelayHelp":
    "How long to hold torrent releases before grabbing. 0 = grab immediately.",
  "settings.delayProfileProtocolModeLabel": "Protocol mode",
  "settings.delayProfileProtocolModeHelp":
    "Delays are measured from the time your indexer published the release. Preferred protocol selects between otherwise equivalent releases and controls bypass eligibility.",
  "settings.delayProfileProtocolMode.preferUsenet": "Prefer Usenet",
  "settings.delayProfileProtocolMode.preferTorrent": "Prefer Torrent",
  "settings.delayProfileProtocolMode.onlyUsenet": "Only Usenet",
  "settings.delayProfileProtocolMode.onlyTorrent": "Only Torrent",
  "settings.delayProfileMinAge": "Minimum age (minutes)",
  "settings.delayProfileMinAgeHelp":
    "Usenet only. Hard gate — releases younger than this are held regardless of score. Prevents grabbing incomplete NZBs. 0 = disabled.",
  "settings.delayProfileBypassLabel": "Bypass score threshold",
  "settings.delayProfileBypassPlaceholder": "Leave empty to never bypass",
  "settings.delayProfileBypassHelp":
    "If a release on the preferred protocol scores at or above this threshold, grab it immediately regardless of the delay.",
  "settings.delayProfileBypassHighestQualityLabel":
    "Bypass delay for highest quality",
  "settings.delayProfileBypassHighestQualityHelp":
    "Grab the highest-quality eligible release immediately when it is on the preferred protocol.",
  "settings.delayProfileFacetsLabel": "Applies to",
  "settings.delayProfileFacetsHelp":
    "Which content types this profile applies to. Leave all unchecked for all types.",
  "settings.delayProfileLibrariesLabel": "Libraries",
  "settings.delayProfileLibrariesHelp":
    "Libraries this profile applies to. Leave all selected to apply to every library. Deleting a profile's last library disables the profile.",
  "settings.delayProfileUnknownLibrary": "Unknown library",
  "settings.delayProfileAllFacets": "All",
  "settings.delayProfileTagsLabel": "Tags",
  "settings.delayProfileTagsPlaceholder":
    "Comma-separated tags (empty = default catch-all)",
  "settings.delayProfileTagsHelp":
    "Match titles by tag. Empty means this profile is the default catch-all.",
  "settings.delayProfilePriorityLabel": "Priority",
  "settings.delayProfilePriorityHelp":
    "Lower number = higher priority. First matching profile wins.",
  "settings.delayProfileEnabledLabel": "Enabled",
  "settings.delayProfilesSaved": "Delay profiles saved.",
  "settings.delayProfileSaveError": "Failed to save delay profiles.",
  "settings.seedingProfiles": "Seeding Profiles",
  "settings.seedingProfileExisting": "Existing seeding profiles",
  "settings.seedingProfileNone":
    "No seeding profiles configured. Torrents are grabbed without Scryer seed goals and follow your download client's own limits.",
  "settings.seedingProfileCreate": "Create profile",
  "settings.seedingProfileCreateNew": "Create new seeding profile",
  "settings.seedingProfileEdit": "Edit Profile",
  "settings.seedingProfileConfirmDiscardTitle":
    "Discard current seeding profile edits?",
  "settings.seedingProfileConfirmDiscardDescription":
    "Your current seeding profile edits will be lost.",
  "settings.seedingProfileDeleteConfirm": "Delete this seeding profile?",
  "settings.seedingProfileNameLabel": "Name",
  "settings.seedingProfileNamePlaceholder": "e.g. Private tracker — 1.0 ratio",
  "settings.seedingProfileGoalPlaceholder":
    "Leave empty to use the client's own limit",
  "settings.seedingProfileRatioLabel": "Ratio",
  "settings.seedingProfileRatioHelp":
    "Stop seeding once this share ratio is reached. Enter 0.00 for no seeding obligation; honored tracker minimums can raise it. Empty defers to the download client's own limit.",
  "settings.seedingProfileNameRequired": "Enter a name for this profile.",
  "settings.seedingProfileRatioInvalid":
    "Enter a number of zero or more, or leave empty.",
  "settings.seedingProfileDurationInvalid":
    "Enter a duration like 90m, 36h, 1d 12h or 2w, or leave empty.",
  "settings.seedingProfileMinimumSeedersInvalid":
    "Enter a whole number of 0 or more, or leave empty.",
  "settings.seedingProfileSeedTimeFormatHint":
    "Duration such as 90m, 36h, 1d 12h or 2w. A plain number is minutes.",
  "settings.seedingProfileSeedTimeLabel": "Seed time",
  "settings.seedingProfileMinimumSeedersLabel": "Minimum seeders",
  "settings.seedingProfileMinimumSeedersHelp":
    "Releases from an indexer using this profile need at least this many seeders to be grabbed. Leave empty to use the system default; enter 0 to turn the check off.",
  "settings.seedingProfileMinimumSeedersUnknownHelp":
    "Indexers that do not report a seeder count are always eligible.",
  "settings.seedingProfileMinimumSeedersRoutingHelp":
    "A profile that is only assigned through a download client routing entry does not apply its minimum: the check runs before a client is picked, so it looks at the indexer's profile, then a profile imported from Prowlarr, then the default profile.",
  "settings.seedingProfileMinimumSeedersInheritHelp":
    "An empty field inherits the Default minimum seeders setting, not a value imported from Prowlarr — assigning this profile to a Prowlarr-managed indexer replaces that imported minimum.",
  "settings.seedingProfileMinimumSeedersPlaceholder":
    "Leave empty to use the system default",
  "settings.seedingProfileMinimumSeedersOffBadge": "Seeders check off",
  "settings.seedingProfileMinimumSeedersBadge": "≥ {{value}} seeders",
  "settings.seedingMinimumSeedersFloorLabel": "Default minimum seeders",
  "settings.seedingMinimumSeedersFloorHelp":
    "Applied when no seeding profile covers the indexer a release came from. Enter 0 to allow releases with no seeders anywhere.",
  "settings.seedingMinimumSeedersFloorSaved": "Default minimum seeders saved.",
  "settings.seedingProfileSeedTimeHelp":
    "Stop seeding once the torrent has seeded this long. Empty defers to the download client's own limit.",
  "settings.seedingProfileSeedTimeTransmissionHelp":
    "Transmission has no total seed-time limit, so this maps to its idle limit there.",
  "settings.seedingProfileBehaviorColumn": "Behavior",
  "settings.seedingProfileSeasonPackSummary": "Season packs: {{value}}",
  "settings.seedingProfileIgnoresMinimums": "Ignores tracker minimums",
  "settings.seedingProfileNoneAvailable":
    "No profiles yet — create one under Settings → Seeding Profiles",
  "settings.seedingProfileSeasonPackAdvanced":
    "Season pack overrides (Advanced)",
  "settings.seedingProfileSeasonPackModeLabel": "Season pack goals",
  "settings.seedingProfileSeasonPackModeHelp":
    "Inherit uses the goals above for season packs too. Override applies the season-pack goals instead.",
  "settings.seedingProfileSeasonPackInherit": "Inherit",
  "settings.seedingProfileSeasonPackOverride": "Override",
  "settings.seedingProfileSeasonPackRatioLabel": "Season pack ratio",
  "settings.seedingProfileSeasonPackSeedTimeLabel": "Season pack seed time",
  "settings.seedingProfileSeasonPackGoalsHelp":
    "Only used in override mode. A ratio of 0.00 has no seeding obligation; honored tracker minimums can raise it. An empty field defers that goal to the download client.",
  "settings.seedingProfileHonorTrackerMinimumsLabel": "Honor tracker minimums",
  "settings.seedingProfileHonorTrackerMinimumsHelp":
    "Raise the resolved goals to the minimum ratio and seed time a release declares, so private trackers do not record a hit and run.",
  "settings.seedingProfilePostImportTrackingLabel": "After import",
  "settings.seedingProfilePostImportTrackingHelp":
    "Whether Scryer keeps managing the torrent once the files have been imported.",
  "settings.seedingProfilePostImportTrackingPark":
    "Keep managing until goals are met",
  "settings.seedingProfilePostImportTrackingHandOff":
    "Hand off to the download client",
  "settings.seedingProfilePostImportTrackingHandOffBadge": "Handed off",
  "settings.seedingProfilePostImportTrackingHandOffHelp":
    "After import, Scryer stops managing this torrent: the entry stays in the client, is never auto-removed, and leaves the queue. Seed goals and the goal-met action no longer apply — your client's own limits take over. Files are still imported by hardlink or copy while the torrent is seeding.",
  "settings.seedingProfileGoalMetActionLabel": "When the goal is met",
  "settings.seedingProfileGoalMetActionHelp":
    "What happens to the torrent once its seed goal is reached.",
  "settings.seedingProfileGoalMetRemoveEntry": "Remove entry",
  "settings.seedingProfileGoalMetStopSeeding": "Stop seeding",
  "settings.seedingProfileGoalMetKeep": "Keep seeding",
  "settings.seedingProfileNeverRemoveLabel": "Never remove",
  "settings.seedingProfileNeverRemoveHelp":
    "Blocks all automatic removal for torrents grabbed under this profile, even after the goal is met. You have to remove them yourself.",
  "settings.seedingProfileNeverRemoveBadge": "Never removed",
  "settings.seedingProfileDefaultTitle": "Default seeding profile",
  "settings.seedingProfileDefaultLabel":
    "Applies when nothing more specific matches",
  "settings.seedingProfileDefaultHelp":
    "Used for torrent grabs when neither the indexer nor the download-client routing entry names a profile.",
  "settings.seedingProfileDefaultNone":
    "No default — use the client's own limits",
  "settings.seedingProfileDefaultBadge": "Default",
  "settings.seedingProfileMissing": 'Missing profile "{{id}}"',
  "settings.seedingProfileSaved": "Seeding profile saved.",
  "settings.seedingProfileSaveError": "Failed to save the seeding profile.",
  "settings.seedingProfileDeleted": "Seeding profile deleted.",
  "settings.seedingProfileDeleteError": "Failed to delete the seeding profile.",
  "settings.seedingProfileDefaultSaved": "Default seeding profile saved.",
  "settings.seedingProfileProwlarrManaged": "Managed by Prowlarr",
  "settings.seedingProfileProwlarrManagedMinimum":
    "Managed by Prowlarr · minimum {{count}} seeders",
  "settings.seedingProfileProwlarrManagedMinimumOne":
    "Managed by Prowlarr · minimum 1 seeder",
  "settings.seedingProfileProwlarrManagedMinimumOff":
    "Managed by Prowlarr · seeder check off",
  "settings.seedingProfileInherit": "Inherit default",
  "settings.seedingProfileInheritProwlarrMinimum":
    "Inherit default · Prowlarr minimum {{count}} seeders",
  "settings.seedingProfileInheritProwlarrMinimumOne":
    "Inherit default · Prowlarr minimum 1 seeder",
  "settings.seedingProfileInheritProwlarrMinimumOff":
    "Inherit default · Prowlarr seeder check off",
  "settings.seedingProfileRoutingInherit": "Inherit global default",
  "settings.seedingProfileColumn": "Seeding profile",
  "settings.seedingProfileIndexerLabel": "Seeding profile for {{name}}",
  "settings.seedingProfileRoutingLabel": "Seeding profile for {{name}}",
  "settings.seedingProfileNotApplicable": "Torrent indexers only",
  "status.indexerSeedingProfileSaving": "Saving seeding profile…",
  "status.indexerSeedingProfileSaved": 'Seeding profile saved for "{{name}}".',
  "settings.mediaServersSection": "Media server connections",
  "settings.mediaServerCreate": "Save Media Server",
  "settings.mediaServerCreateNew": "Connect a new media server",
  "settings.mediaServerUpdate": "Update Media Server",
  "settings.mediaServerConfirmDiscardTitle":
    "Discard current media server edits?",
  "settings.mediaServerConfirmDiscardDescription":
    "Your current media server edits will be lost.",
  "settings.mediaServerAuthCapabilities": "Permissions",
  "settings.mediaServerAutoAddEnabled": "Auto-add new verified users",
  "settings.mediaServerRefreshOffer":
    "Refresh this server's library when Scryer imports, renames, deletes or moves media",
  "settings.mediaServerRefreshOfferHelp":
    "Subscribes this connection under Notifications to: {{events}}. You can change or remove it there.",
  "settings.mediaServerRefreshPluginMissing":
    "Library refresh after imports needs this server's notification plugin, which is not installed. To install it, open",
  "settings.mediaServerSiloApiUrl": "Silo API address",
  "settings.mediaServerSiloApiUrlHelp":
    "For a Jellyfin connection served by Silo: Silo's own API address, which Scryer uses for what Jellyfin's API cannot do, such as pushing overlays. Leave empty for Jellyfin.",
  "settings.mediaServerSiloDetected": "Silo detected",
  "settings.mediaServerPathMappings": "Path Mappings",
  "settings.mediaServerPathMappingsHelp":
    "Each rule is saved as server path => Scryer path.",
  "settings.mediaServerValidation": "Name and base URL are required.",
  "settings.noMediaServersFound": "No media server connections found.",
  "settings.capabilities": "Capabilities",
  "settings.credentials": "Credentials",
  "settings.watchHistory": "Watch history",
  "settings.watchHistoryNotRead": "Not read yet",
  "settings.watchHistoryLastFullRead": "Last full read {{time}}",
  "settings.watchHistoryIncomplete": "Last read incomplete",
  "settings.watchHistoryIncompleteHelp":
    "Lifecycle rules treat watch history as unknown until every enabled media server is read in full. Reason: {{reason}}",
  "settings.watchHistorySignalCount":
    "{{count}} watched items from {{accounts}} linked accounts",
  "settings.watchHistoryDisabled": "Not read while disabled",
  "settings.watchHistoryStale": "Out of date",
  "settings.watchHistoryStaleHelp":
    "Lifecycle rules treat watch history as unknown until every enabled media server has been read in full recently.",
  "settings.watchSyncReason.credentialMissing":
    "No API key is saved for this connection.",
  "settings.watchSyncReason.providerUnsupported":
    "This media server type does not support reading watch history.",
  "settings.watchSyncReason.baseUrlInvalid":
    "The connection's base URL is not a usable address.",
  "settings.watchSyncReason.plexServerNotSelected":
    "No Plex server is selected for this connection.",
  "settings.watchSyncReason.plexServerUnreachable":
    "The selected Plex server is not listed on the account, or lists no address to reach it at.",
  "settings.watchSyncReason.plexAccountIdInvalid":
    "A linked Plex account has an id the server cannot look up.",
  "settings.watchSyncReason.participantIdMissing":
    "A linked account has no media server user id.",
  "settings.watchSyncReason.accessDenied": "The media server refused access.",
  "settings.watchSyncReason.requestRejected":
    "The media server refused the request.",
  "settings.watchSyncReason.requestFailed":
    "The media server could not be reached.",
  "settings.watchSyncReason.responseUnreadable":
    "The media server sent an answer Scryer could not read.",
  "settings.watchSyncReason.itemsUnreadable":
    "Some watched items could not be read.",
  "settings.watchSyncReason.pagingNotHonoured":
    "The media server did not return its watch history page by page as asked.",
  "settings.watchSyncReason.filterNotHonoured":
    "The media server returned unwatched items when asked for watched ones.",
  "settings.watchSyncReason.unmappedPlayedMovies":
    "Some watched movies could not be matched to a library title.",
  "settings.watchSyncReason.unplacedFavorites":
    "Some favorites could not be matched to library media, so that account's favorites are not counted as known.",
  "settings.watchSyncReason.storeFailed":
    "Scryer could not save the watch history it read.",
  "settings.watchSyncReason.sourceUnavailable":
    "Watch history reading is not available in this build.",
  "settings.apiKeyConfigured": "API key saved",
  "settings.apiKeyMissing": "API key missing",
  "settings.plexServerSelected": "Plex server selected",
  "settings.plexServerMissing": "Plex server not selected",
  "settings.discoverPlexServers": "Sign in with Plex to find servers",
  "settings.plexServer": "Plex server",
  "settings.plexServerDiscoveryEmpty":
    "Plex did not return any accessible servers.",
  "settings.plexServerDiscoveryRequired":
    "Sign in with Plex and select a server before enabling Plex login, linking, or auto-add.",
  "settings.setupViaApiKey": "Setup via API key",
  "settings.loginAsAdmin": "Login as an admin",
  "settings.clearSavedApiKey": "Clear saved API key",
  "settings.adminUsername": "Admin username",
  "settings.adminPassword": "Admin password",
  "settings.downloadClientCreate": "Connect a download client",
  "settings.downloadClientCreateNew": "Connect a download client",
  "settings.downloadClientUpdate": "Update Download Client",
  "settings.downloadClientConfirmDiscardTitle":
    "Discard current download client edits?",
  "settings.downloadClientConfirmDiscardDescription":
    "Your current download client edits will be lost.",
  "settings.downloadClientUseSsl": "Use SSL",
  "settings.downloadClientUrlBase": "URL Base",
  "settings.downloadClientUrlPreview": "Computed base URL",
  "settings.downloadClientCategory": "Category",
  "settings.downloadClientRecentPriority": "Recent Queue Priority",
  "settings.downloadClientOlderPriority": "Older Queue Priority",
  "settings.downloadClientPriorityForce": "Force",
  "settings.downloadClientPriorityVeryHigh": "Very high",
  "settings.downloadClientPriorityHigh": "High",
  "settings.downloadClientPriorityNormal": "Normal",
  "settings.downloadClientPriorityLow": "Low",
  "settings.downloadClientPriorityVeryLow": "Very low",
  "settings.downloadClientPriority": "Priority",
  "settings.downloadClientRemoveCompleted": "Remove Completed",
  "settings.downloadClientRemoveFailed": "Remove Failed",
  "settings.downloadClientRemoveFailedTorrentHelp":
    "Remove Failed covers downloads that failed in the client. A torrent whose import Scryer refused is always cleaned up like an imported one: it seeds to its goal, then the client removes it.",
  "settings.downloadClientUseSslInfo":
    "Use SSL/TLS when connecting to this download client.",
  "settings.downloadClientFilesystemPathMapping":
    "Filesystem Path Mapping (Advanced)",
  "settings.downloadClientFilesystemPathMappingHelp":
    "Remote path mappings are rarely needed. Use them only when Scryer and this download client see the same download folder at different filesystem paths.",
  "settings.downloadClientRemotePathMappings": "Remote Path Mappings",
  "settings.downloadClientRemotePathMappingsHelp":
    "Each rule is saved as REMOTE => LOCAL.",
  "settings.downloadClientRemotePathMappingsRemoteLabel": "Remote Path",
  "settings.downloadClientRemotePathMappingsRemoteHelp":
    "Path reported by the download client.",
  "settings.downloadClientRemotePathMappingsLocalLabel": "Local Path",
  "settings.downloadClientRemotePathMappingsLocalHelp":
    "Path Scryer should use on this machine.",
  "settings.downloadClientRemotePathMappingsAdd": "Add Mapping",
  "settings.downloadClientRemotePathMappingsEmptyState":
    "No path mappings configured yet. Add one only if Scryer cannot read the path reported by the download client.",
  "settings.downloadClientRemotePathMappingsExampleLabel": "Example",
  "settings.downloadClientRemotePathMappingsRemoteRequired":
    "Remote Path is required when a mapping row is present.",
  "settings.downloadClientRemotePathMappingsLocalRequired":
    "Local Path is required when a mapping row is present.",
  "settings.downloadClientRemotePathMappingsLocalAbsolute":
    "Local Path must be an absolute path.",
  "settings.downloadClientRemotePathMappingsRemoteDuplicate":
    "Remote Path duplicates another mapping in this client.",
  "settings.downloadClientSabnzbdAuthHelp":
    "SABnzbd supports either an API key or username/password. For Decypharr, this is typically host :8282, URL base /sabnzbd, username = your Arr URL, password = your Arr token.",
  "settings.downloadClientSabnzbdNzbdavHelp":
    "For NzbDav, point SAB-compatible completed downloads at the mounted completed-symlinks path, make sure Scryer can read that mount locally, and add remote path mappings if NzbDav reports a different visible path.",
  "settings.downloadClientQbittorrentDecypharrHelp":
    "For Decypharr-backed qBittorrent, use your Arr URL as the username and your Arr token as the password. Set the matching Arr name, like radarr or sonarr, in Download Client Routing for that facet.",
  "settings.downloadClientDecypharrFilesystemHelp":
    "Completed-download import only works from paths Scryer can read locally. For Decypharr and NzbDav, Scryer imports from the completed symlink folder reported by the client, so mount that path into Scryer and add remote path mappings when the reported paths differ.",
  "settings.downloadClientNamePlaceholder": "My Download Client",
  "settings.downloadClientHostPlaceholder": "download.example.com",
  "settings.downloadClientUrlBasePlaceholder": "e.g. api",
  "settings.downloadClientPortPlaceholder": "8080",
  "settings.downloadClientCategoryPlaceholder": "series",
  "settings.downloadClientStatus": "Status",
  "settings.downloadClientLastError": "Error",
  "settings.downloadClientLastSeen": "Seen {{time}}",
  "settings.downloadClientNoActivity": "No activity",
  "settings.downloadClientRoutingScope":
    "Download client metadata for {{scope}}",
  "settings.downloadClientRoutingGloballyEnabled": "Globally Enabled",
  "settings.downloadClientRoutingEnabled": "Enabled",
  "settings.noDownloadClientsFound": "No download clients found.",
  "settings.indexerRoutingScope": "Indexer metadata for {{scope}}",
  "settings.indexerRoutingCategories": "Categories",
  "settings.indexerRoutingGloballyEnabled": "Globally Enabled",
  "settings.indexerRoutingEnabled": "Enabled",
  "settings.indexerRoutingCategoriesPlaceholder": "Select categories",
  "settings.indexerRoutingNoIndexers": "No indexers found.",
  "settings.indexerRoutingCustomCategories": "Custom codes",
  "settings.indexerRoutingCustomCategoryPlaceholder":
    "Numeric id from the indexer caps",
  "settings.indexerRoutingCustomCategoryAdd": "Add",
  "settings.indexerRoutingIndexerCategories": "Also on this indexer",
  "settings.indexerCategorySeries": "Series",
  "settings.indexerCategoryMovies": "Movies",
  "settings.indexerCategoryOther": "Other",
  "settings.indexerCategoryForeign": "Foreign",
  "settings.indexerCategorySd": "SD",
  "settings.indexerCategoryHd": "HD",
  "settings.indexerCategoryUhd": "UHD",
  "settings.indexerCategorySport": "Sport",
  "settings.indexerCategoryAnime": "Anime",
  "settings.indexerCategoryDocumentary": "Documentary",
  "settings.indexerCategoryBluRay": "Blu-ray",
  "settings.indexerCategoryThreeD": "3D",
  "settings.indexerCategoryMisc": "Misc",
  "indexerCategory.labelCategory": "Category",
  "settings.downloadClientValidation": "Name and host are required.",
  "settings.downloadClientBaseUrlRequired":
    "A valid host and port are required.",
  "settings.folderTemplateLabel": "Folder template",
  "settings.folderTemplatePlaceholder": "Placeholder",
  "settings.folderTemplateRequired": "Folder template is required.",
  "settings.seasonFolderTemplateLabel": "Season folder template",
  "settings.seasonFolderTemplatePlaceholder": "Season {season}",
  "settings.seasonFolderTemplateRequired":
    "Season folder template is required.",
  "settings.specialsFolderTemplateLabel": "Specials folder template",
  "settings.specialsFolderTemplatePlaceholder": "Specials",
  "settings.specialsFolderTemplateRequired":
    "Specials folder template is required.",
  "settings.seasonFolderTemplateMustContainSeason":
    "Season folder template must include {season}.",
  "settings.seasonFolderValidationUnknownToken":
    "Season folder templates support {season}, title, year, and external ID tokens. Invalid token: {{token}}",
  "settings.folderRenameSectionTitle": "Folder Renaming",
  "settings.folderValidationUnknownToken":
    "Folder templates support {title}, {year}, and external ID tokens. Invalid token: {{token}}",
  "settings.folderValidationEmpty": "Folder template cannot be empty",
  "settings.folderValidationLeafTitleToken":
    "The last folder in the template must include a title or external ID token",
  "settings.folderValidationIllegalCharacter":
    "Folder template contains an illegal filesystem character: {{character}}",
  "settings.renameTemplateLabel": "Rename template",
  "settings.renameTemplateNoExtensionTitle": "Save without {ext}?",
  "settings.renameTemplateNoExtensionDescription":
    "This rename template has no {ext} token. Scryer will add each file's extension to the end of the name.",
  "settings.renameTemplateNoExtensionConfirm": "Save anyway",
  "settings.renameTemplatePlaceholder": "Placeholder",
  "settings.renameTemplateRequired": "Rename template is required.",
  "settings.renameCollisionPolicyLabel": "Collision policy",
  "settings.renameCollisionPolicySkip": "Skip",
  "settings.renameCollisionPolicyError": "Error",
  "settings.renameCollisionPolicyReplaceIfBetter": "Replace if better",
  "settings.renameMissingMetadataPolicyLabel": "Missing metadata policy",
  "settings.renameMissingMetadataPolicyFallbackTitle": "Fallback to title",
  "settings.renameMissingMetadataPolicySkip": "Skip",
  "settings.renameSectionTitle": "File Renaming",
  "settings.renameReferenceTitle": "Reference",
  "settings.renameReferenceTokens": "Tokens",
  "settings.renameReferenceFunctions": "Functions",
  "settings.renameReferenceFiles": "Add to the file template",
  "settings.renameReferenceFolders": "Add to the folder template",
  "settings.renameLiteralBracesLabel": "Literal braces",
  "settings.renameFunctionTruncateTitle": "Length",
  "settings.renameFunctionOptionalGroupTitle": "Optional group",
  "settings.renameOptionalGroupDescription":
    "Render the group only when its guard token has a value. Optional groups cannot be nested.",
  "settings.renameFunctionWhitespaceTitle": "Whitespace",
  "settings.renameFunctionWhitespaceDescription":
    "Use one space filter to choose the separator for token text.",
  "settings.renameFunctionPaddingTitle": "Number padding",
  "settings.renameFunctionChainTitle": "Chaining",
  "settings.renameFunctionBracesTitle": "Braces",
  "settings.renameTruncateFilterLabel":
    "Limit a token to the first N characters.",
  "settings.renameNumberPaddingLabel": "Pad numeric tokens to N digits.",
  "settings.renameSpaceUnderscoreFilterLabel":
    "Replace whitespace with underscores.",
  "settings.renameSpaceDotFilterLabel": "Replace whitespace with dots.",
  "settings.renameSpaceDashFilterLabel": "Replace whitespace with dashes.",
  "settings.renameSpaceRemoveFilterLabel":
    "Remove whitespace from the token value.",
  "settings.renameFilterChainLabel": "Run filters from left to right.",
  "settings.renameTokenTitle": "Title name",
  "settings.renameTokenYear": "Release year",
  "settings.renameTokenTitleWithYear":
    "Title name followed by the year, added only when the name does not already end with it",
  "settings.renameTokenTitleWithoutYear":
    "Title name with any year at the end removed",
  "settings.renameTokenTitleWithArticle":
    "Title with a leading article moved to the end using its metadata language",
  "settings.renameTokenTitleFirstCharacter":
    "First letter or digit after language-aware article sorting; preserves non-Latin characters and falls back to _",
  "rename.namingLanguage": "Naming language: {{language}}",
  "rename.organizingFolderChanges":
    "Titles changing organizing folder: {{count}}",
  "settings.renameTokenQuality": "Quality (e.g. 1080p)",
  "settings.renameTokenEdition": "Edition (e.g. Director's Cut)",
  "settings.renameTokenImdbId": "IMDb ID",
  "settings.renameTokenTmdbId": "TMDb ID",
  "settings.renameTokenTvdbId": "TVDb ID",
  "settings.renameTokenAnidbId": "AniDB ID",
  "settings.renameTokenMalId": "MAL ID",
  "settings.renameTokenAnilistId": "AniList ID",
  "settings.renameTokenSource": "Source (e.g. BluRay, WEB-DL)",
  "settings.renameTokenDynamicRange": "Dynamic range (e.g. HDR10, DV, HDR10+)",
  "settings.renameTokenRevision": "Release revision (Proper/REPACK)",
  "settings.renameTokenIs3d": "3D marker",
  "settings.renameTokenVideoCodec": "Video codec (e.g. x265)",
  "settings.renameTokenAudioCodec": "Audio codec (e.g. DTS)",
  "settings.renameTokenAudioChannels": "Audio channels (e.g. 5.1)",
  "settings.renameTokenAudioLanguages": "Audio track languages (e.g. JPN+ENG)",
  "settings.renameTokenVideoBitDepth": "Video bit depth (e.g. 10)",
  "settings.renameTokenSeason": "Season number",
  "settings.renameTokenSeasonOrder": "Season order (narrative position)",
  "settings.renameTokenSeasonName": "Season name under Community numbering",
  "settings.renameTokenEpisode": "Episode number",
  "settings.renameTokenAbsoluteEpisode": "Absolute episode number",
  "settings.renameTokenEpisodeTitle": "Episode title",
  "settings.renameTokenGroup": "Release group",
  "settings.renameTokenExt": "File extension",
  "settings.renameValidationUnmatchedOpen": "Unmatched opening bracket '{'",
  "settings.renameValidationUnmatchedClose": "Unmatched closing bracket '}'",
  "settings.renameValidationUnknownToken": "Unknown token: {{token}}",
  "settings.renameValidationInvalidPadding":
    "Numeric padding must be an ASCII integer from 0 to 240: {{padding}}",
  "settings.renameValidationInvalidFilter": "Invalid token filter: {{filter}}",
  "settings.renameValidationEmpty": "Rename template cannot be empty",
  "settings.renameValidationInvalidOptionalGroup": "Invalid optional group",
  "settings.renameValidationNestedOptionalGroup":
    "Optional groups cannot be nested",
  "settings.renameValidationUnsupportedOptionalFallback":
    "Optional groups do not support fallback branches",
  "settings.mediaSettingsSaved": "Media settings saved.",
  "rename.previewButton": "Preview Rename",
  "rename.previewing": "Previewing…",
  "rename.applyButton": "Apply Rename",
  "rename.applying": "Applying…",
  "rename.currentPath": "Current",
  "rename.proposedPath": "Proposed",
  "rename.planSummary":
    "{{total}} item(s), {{renamable}} renamable, {{noop}} noop, {{conflicts}} conflicts, {{errors}} errors",
  "rename.noRenamableFiles": "No files need renaming.",
  "rename.blockedFiles":
    "{{count}} file(s) cannot be renamed and will stop this title from being renamed.",
  "rename.sampleNote":
    "Showing the first {{shown}} of {{renamable}} files to rename.",
  "settings.sectionTitle": "Settings • {{section}}",
  "settings.generalPlaceholder":
    "Configure language and other global preferences.",
  "settings.dateTimeFormatLabel": "Date and time format",
  "settings.dateTimeFormatLocale": "Regional default",
  "settings.dateTimeFormatIso24h": "YYYY-MM-DD, 24-hour time",
  "settings.dateTimeFormatHelp":
    "Controls how dates and times are shown in the interface.",
  "settings.historyRetentionTitle": "History retention",
  "settings.historyRetentionHelp":
    "This preserves Scryer’s user-facing history and audit trail. Changes take effect on the next housekeeping run.",
  "settings.historyRetentionExternalHelp":
    "Operational cleanup for acquisition scratch data still runs, and this does not control history retained by SABnzbd, NZBGet, or Weaver.",
  "settings.featuresHeader": "Features",
  "settings.languageAndFormatTitle": "Language and format",
  "settings.apiExplorerLabel": "Enable API explorer",
  "settings.apiExplorerHelp":
    "Adds GraphiQL to the API navigation item for users with Manage System Settings. Requests run with API-key or OAuth library permissions.",
  "apiExplorer.accessMode": "Access as",
  "apiExplorer.renameTab": "Rename tab",
  "apiExplorer.tabName": "Tab name",
  "apiExplorer.apiKey": "API Key",
  "apiExplorer.oauth": "OAuth App",
  "apiExplorer.apiKeyHelp":
    "Your app and library permissions, without interactive account access. Subscriptions are unavailable.",
  "apiExplorer.oauthHelp":
    "Your library permissions only. App settings and account operations are unavailable.",
  "apiExplorer.sessionHelp":
    "Uses your current session. No credentials or client setup required.",
  "settings.experimentalFeaturesLabel": "Enable experimental features",
  "settings.experimentalFeaturesHelp":
    "Experimental features can change at any time without notice. We make a best effort to preserve compatibility with previous changes, but cannot guarantee it.",
  "settings.personalizedDiscoveryLabel": "Personalized discovery",
  "settings.personalizedDiscoveryHelp":
    "Sends a summary of your library to the metadata gateway so Discovery can recommend titles based on what you own. Turn off to keep Discovery to public feeds only.",
  "settings.disabledFacetsLabel": "Media types",
  "settings.disabledFacetsHelp":
    "Turn a media type off for everyone. It leaves navigation, discovery, search and pickers, and its searches, scans and refreshes stop. Titles you already have stay reachable.",
  "settings.disabledFacetsLastEnabled": "At least one media type must stay on.",
  "settings.thediscdbLookupLabel":
    "Ask TheDiscDB which title on a Blu-ray is the film",
  "settings.thediscdbLookupHelp":
    "When an automatic import is a Blu-ray disc folder, Scryer sends a fingerprint made from the sizes of the disc's video files to TheDiscDB, a third-party service, to find which title is the film. Nothing else about your library or the disc is sent.",
  "settings.srrdbFilenameRecoveryLabel":
    "Recover obfuscated filenames from srrdb.com",
  "settings.srrdbFilenameRecoveryHelp":
    "When an automatic import from SABnzbd or NZBGet contains video files with obfuscated names, Scryer sends each file's CRC-32 checksum and size to srrdb.com, a third-party service, to look up the original filename. Nothing else about your library or the file is sent. Files on disk are never renamed.",
  "discovery.personalizedDisabled":
    "Personalized discovery is turned off for this instance.",
  "discovery.browseBy.action": "Action",
  "discovery.browseBy.adventure": "Adventure",
  "discovery.browseBy.comedy": "Comedy",
  "discovery.browseBy.crime": "Crime",
  "discovery.browseBy.documentary": "Documentaries",
  "discovery.browseBy.drama": "Drama",
  "discovery.browseBy.family": "Family",
  "discovery.browseBy.fantasy": "Fantasy",
  "discovery.browseBy.history": "History",
  "discovery.browseBy.horror": "Horror",
  "discovery.browseBy.mystery": "Mystery",
  "discovery.browseBy.romance": "Romance",
  "discovery.browseBy.science-fiction": "Science Fiction",
  "discovery.browseBy.thriller": "Thrillers",
  "discovery.browseBy.war": "War",
  "discovery.browseBy.western": "Westerns",
  "discovery.browseBy.sports": "Sports",
  "discovery.browseBy.supernatural": "Supernatural",
  "discovery.browseBy.coming-of-age": "Coming of Age",
  "discovery.browseBy.found-family": "Found Family",
  "discovery.browseBy.revenge": "Revenge",
  "discovery.browseBy.heist": "Heists",
  "discovery.browseBy.time-travel": "Time Travel",
  "discovery.browseBy.dystopia": "Dystopia",
  "discovery.browseBy.cyberpunk": "Cyberpunk",
  "discovery.browseBy.superhero": "Superheroes",
  "discovery.browseBy.vampire": "Vampires",
  "discovery.browseBy.zombie": "Zombies",
  "discovery.browseBy.survival": "Survival",
  "discovery.browseBy.space": "Space",
  "discovery.browseBy.detective": "Detectives",
  "discovery.browseBy.organized-crime": "Organized Crime",
  "discovery.browseBy.period-drama": "Period Dramas",
  "discovery.browseBy.psychological": "Psychological",
  "discovery.browseBy.mythology": "Mythology",
  "discovery.browseBy.isekai": "Isekai",
  "discovery.browseBy.mecha": "Mecha",
  "discovery.browseBy.martial-arts": "Martial Arts",
  "discovery.browseBy.music": "Music",
  "discovery.browseBy.workplace": "Workplace",
  "discovery.browseBy.medical": "Medical",
  "discovery.browseBy.military": "Military",
  "discovery.browseBy.spy": "Spies",
  "discovery.browseBy.royal-politics": "Royal Intrigue",
  "discovery.browseBy.first-love": "First Love",
  "discovery.browseBy.forbidden-love": "Forbidden Love",
  "discovery.browseBy.lgbtq": "LGBTQ+",
  "discovery.browseBy.samurai": "Samurai",
  "discovery.browseBy.magical-girl": "Magical Girls",
  "discovery.browseBy.genreHeading": "Browse by genre",
  "discovery.browseBy.themeHeading": "Browse by theme",
  "discovery.browseBy.titleCount": "{{count}} titles",
  "discovery.railScroll.right": "{{heading}}: scroll right",
  "discovery.railScroll.left": "{{heading}}: scroll left",
  "discovery.section.seeAll": "See all",
  "discovery.section.seeAllLabel": "See all: {{section}}",
  "discovery.section.backToDiscovery": "Back to Discovery",
  "discovery.section.titleCount": "{{count}} titles",
  "discovery.section.sortLabel": "Sort by",
  "discovery.section.sort.relevance": "Relevance",
  "discovery.section.sort.popularity": "Popularity",
  "discovery.section.sort.rating": "Rating",
  "discovery.section.sort.releaseDate": "Release date",
  "discovery.section.sort.title": "Title",
  "discovery.section.hideOwned": "Hide owned",
  "discovery.section.hideRequested": "Hide requested",
  "discovery.section.empty": "No titles match these filters.",
  "discovery.section.loadMore": "Load more",
  "discovery.section.preferenceSaveFailed":
    "Could not save the grid preference.",
  "discovery.rail.becauseYouLike.action": "Because you like action",
  "discovery.rail.becauseYouLike.adventure": "Because you like adventure",
  "discovery.rail.becauseYouLike.comedy": "Because you like comedy",
  "discovery.rail.becauseYouLike.crime": "Because you like crime",
  "discovery.rail.becauseYouLike.documentary": "Because you like documentaries",
  "discovery.rail.becauseYouLike.drama": "Because you like drama",
  "discovery.rail.becauseYouLike.family": "Because you like family favorites",
  "discovery.rail.becauseYouLike.fantasy": "Because you like fantasy",
  "discovery.rail.becauseYouLike.history": "Because you like history",
  "discovery.rail.becauseYouLike.horror": "Because you like horror",
  "discovery.rail.becauseYouLike.mystery": "Because you like mysteries",
  "discovery.rail.becauseYouLike.romance": "Because you like romance",
  "discovery.rail.becauseYouLike.science-fiction":
    "Because you like science fiction",
  "discovery.rail.becauseYouLike.thriller": "Because you like thrillers",
  "discovery.rail.becauseYouLike.war": "Because you like war stories",
  "discovery.rail.becauseYouLike.western": "Because you like westerns",
  "discovery.rail.becauseYouLike.sports": "Because you like sports stories",
  "discovery.rail.becauseYouLike.supernatural":
    "Because you like the supernatural",
  "discovery.rail.becauseYouLike.coming-of-age":
    "Because you like coming-of-age stories",
  "discovery.rail.becauseYouLike.found-family":
    "Because you like found families",
  "discovery.rail.becauseYouLike.revenge": "Because you like revenge stories",
  "discovery.rail.becauseYouLike.heist": "Because you like heists",
  "discovery.rail.becauseYouLike.time-travel": "Because you like time travel",
  "discovery.rail.becauseYouLike.dystopia": "Because you like dystopias",
  "discovery.rail.becauseYouLike.cyberpunk": "Because you like cyberpunk",
  "discovery.rail.becauseYouLike.superhero": "Because you like superheroes",
  "discovery.rail.becauseYouLike.vampire": "Because you like vampires",
  "discovery.rail.becauseYouLike.zombie": "Because you like zombies",
  "discovery.rail.becauseYouLike.survival": "Because you like survival stories",
  "discovery.rail.becauseYouLike.space": "Because you like space adventures",
  "discovery.rail.becauseYouLike.detective":
    "Because you like detective stories",
  "discovery.rail.becauseYouLike.organized-crime":
    "Because you like organized crime",
  "discovery.rail.becauseYouLike.period-drama":
    "Because you like period dramas",
  "discovery.rail.becauseYouLike.psychological":
    "Because you like psychological stories",
  "discovery.rail.becauseYouLike.mythology": "Because you like mythology",
  "discovery.rail.becauseYouLike.isekai": "Because you like isekai",
  "discovery.rail.becauseYouLike.mecha": "Because you like mecha",
  "discovery.rail.becauseYouLike.martial-arts": "Because you like martial arts",
  "discovery.rail.becauseYouLike.music": "Because you like music stories",
  "discovery.rail.becauseYouLike.workplace":
    "Because you like workplace stories",
  "discovery.rail.becauseYouLike.medical": "Because you like medical dramas",
  "discovery.rail.becauseYouLike.military": "Because you like military stories",
  "discovery.rail.becauseYouLike.spy": "Because you like spy stories",
  "discovery.rail.becauseYouLike.royal-politics":
    "Because you like royal intrigue",
  "discovery.rail.becauseYouLike.first-love":
    "Because you like first-love stories",
  "discovery.rail.becauseYouLike.forbidden-love":
    "Because you like forbidden love",
  "discovery.rail.becauseYouLike.lgbtq": "Because you like LGBTQ+ stories",
  "discovery.rail.becauseYouLike.samurai": "Because you like samurai",
  "discovery.rail.becauseYouLike.magical-girl":
    "Because you like magical girls",
  "settings.keepHistoryForever": "Keep history forever",
  "settings.historyRetentionDaysHeader": "Retain history for",
  "settings.historyRetentionDaysSuffix": "days",
  "settings.securitySessionDurationSuffix": "days",
  "settings.generalSaved": "General settings saved.",
  "settings.verificationDepthHelp":
    "How thoroughly Scryer proves a copied file before it touches the source.",
  "settings.verificationDepthLabel": "Verification depth",
  "settings.verificationDepthFull": "Full read-back",
  "settings.verificationDepthFullHelp":
    "Reads the copy back in full and compares it against the checksum streamed during the copy.",
  "settings.verificationDepthQuick": "Quick check (default)",
  "settings.verificationDepthQuickHelp":
    "Compares the file size and the sampled head and tail content. Faster, and a weaker guarantee.",
  "settings.verificationDepthSaved": "Verification depth saved.",
  "settings.uiSaved": "Display settings saved.",
  "settings.historyRetentionValidation":
    "History retention days must be at least 1 unless history is kept forever.",
  "settings.imageCacheTitle": "Image cache",
  "settings.imageCacheMaxSizeLabel": "Image cache size",
  "settings.imageCacheMbSuffix": "MiB",
  "settings.imageCacheEnvOverride":
    "SCRYER_IMAGE_CACHE_MAX_BYTES is active. Its value is effective; the saved limit applies after the environment override is removed.",
  "settings.imageCacheMaxSizeValidation":
    "Image cache maximum size must be at least 1 MiB.",
  "settings.clearImageCache": "Clear image cache",
  "settings.clearingImageCache": "Clearing image cache…",
  "settings.imageCacheClearQueued": "Image cache reset queued.",
  "settings.pluginHttpTrustTitle": "Plugin HTTPS trusted certificates",
  "settings.pluginHttpTrustAdvancedLabel": "Advanced feature",
  "settings.pluginHttpTrustStoredCount": "{{count}} stored",
  "settings.pluginHttpTrustDescription":
    "Augment outbound HTTPS trust for WASM plugins with additional private or self-managed certificate authorities.",
  "settings.pluginHttpTrustWarningTitle":
    "Use this only when you trust the certificate authority",
  "settings.pluginHttpTrustWarningBody":
    "These certificates extend HTTPS trust for plugin outbound requests. Only upload certificate authority files that you control or explicitly trust.",
  "settings.pluginHttpTrustUploadButton": "Upload trusted certificates",
  "settings.pluginHttpTrustClearButton": "Clear all",
  "settings.pluginHttpTrustEmpty": "No extra trusted certificates uploaded.",
  "settings.pluginHttpTrustEntryLabel": "Trusted certificate",
  "settings.pluginHttpTrustUploadMissingCertificate":
    "The uploaded file did not contain a PEM certificate block or DER certificate.",
  "settings.pluginHttpTrustUploadTrailingText":
    "The uploaded PEM file contained unexpected non-certificate text.",
  "settings.pluginHttpTrustUploadInvalidCertificate":
    "The uploaded certificate could not be parsed.",
  "settings.pluginHttpTrustUploadReadError":
    "The uploaded certificate file could not be processed.",
  "settings.languageChangeTitle": "Change Language",
  "settings.languageChangeWarning":
    "Changing to {{language}} will re-download metadata for all titles in your library (names, descriptions, sort titles) in the new language. The interface will change immediately, but it may take up to 24h for all language content to change.",
  "settings.languageChangeConfirm": "Change Language",
  "settings.metadataRehydrationStarted":
    "Metadata rehydration started. Titles will update in the background.",
  "settings.metadataLanguageMismatch":
    "Titles and descriptions are fetched in {{current}}.",
  "settings.metadataLanguageApply": "Use {{language}} for metadata",
  "theme.label": "Theme",
  "theme.light": "Light",
  "theme.dark": "Dark",
  "theme.system": "System",
  "search.globalPlaceholder":
    "Search movies, series, anime, actions, and settings…",
  "search.globalPlaceholderNoLibrary":
    "Search movies, series, anime, actions, and settings…",
  "search.overlayPlaceholder":
    "Search your libraries, actions, settings, and everywhere else…",
  "search.overlayPlaceholderNoLibrary":
    "Search movies, series, anime, actions, and settings…",
  "search.shortcutHint": "⌘K",
  "search.shortcutHintControl": "Ctrl+K",
  "search.title": "Global Search",
  "search.subtitle":
    "Search movies, series, anime, your library, actions, and settings.",
  "search.subtitleNoLibrary":
    "Search movies, series, anime, actions, and settings.",
  "search.subtitleWithQuery": "Results for “{{query}}”",
  "search.statusLoading": "Searching for “{{query}}”…",
  "search.statusResultOne": "1 result for “{{query}}”",
  "search.statusResultOther": "{{count}} results for “{{query}}”",
  "search.statusNoResults": "No matches for “{{query}}”",
  "search.tabAll": "All",
  "search.tabLibrary": "In Library",
  "search.inLibrary": "In Library",
  "search.actionsAndSettings": "Actions & Settings",
  "search.alreadyInCollection": "already in your collection",
  "search.resultCountOne": "1 result",
  "search.resultCountOther": "{{count}} results",
  "search.monitored": "Monitored",
  "search.unmonitored": "Unmonitored",
  "search.view": "View",
  "search.viewAll": "View all",
  "search.add": "Add",
  "search.addToAnotherLibrary": "Add to another library",
  "search.requestForAnotherLibrary": "Request for another library",
  "search.chooseLibraryToView": "Choose a library to view {{name}} in",
  "search.footerTip": "Can't find it? Try another term or check your indexers.",
  "search.searchTips": "Search tips",
  "search.tipTitles":
    "Search by movie, series, or anime title, catalog name, action, or setting.",
  "search.tipTitlesNoLibrary":
    "Search by movie, series, or anime title, action, or setting.",
  "search.tipTabs":
    "Use tabs to narrow results to your library or one catalog type.",
  "search.tipTabsNoLibrary": "Use tabs to narrow results to one catalog type.",
  "search.tipIndexers":
    "Use a broader term before checking indexers for titles not in metadata results.",
  "search.noMatchesFor": "No matches for “{{query}}”",
  "search.emptyHint":
    "Try another movie, series, anime title, catalog name, action, or setting.",
  "search.emptyHintNoLibrary":
    "Try another movie, series, anime title, action, or setting.",
  "search.minimumQueryTitle": "Keep typing",
  "search.minimumQueryHint":
    "Type at least 2 characters to search your library and metadata.",
  "search.minimumQueryHintNoLibrary":
    "Type at least 2 characters to search metadata.",
  "search.noCatalogMatches": "No managed catalog matches yet.",
  "search.noMetadataMatches": "No metadata matches in this section yet.",
  "search.alreadyCataloged": "Already in catalog",
  "search.cataloged": "Cataloged",
  "search.unavailable": "Unavailable",
  "search.configureAdd": "Configure add options",
  "search.addConfigLibrary": "Library",
  "search.addConfigQualityProfile": "Quality profile",
  "search.addConfigRequiredAudio": "Required audio language",
  "search.addConfigPreferredAudio": "Preferred audio language",
  "search.addConfigAudioChoose": "Choose languages",
  "search.addConfigAudioRequireNone": "Require none",
  "search.addConfigInheritLibrary": "Inherit library",
  "search.addConfigRootFolder": "Root folder",
  "search.addConfigSeasonFolder": "Season folder",
  "search.addConfigMinAvailabilityNoReleaseDate":
    "No release date is known yet. Automatic searches wait until one is.",
  "search.addConfigMonitorType": "Monitor type",
  "search.addConfigNoQualityProfiles": "No quality profiles configured.",
  "search.seasonFolder.enabled": "Enabled",
  "search.seasonFolder.disabled": "Disabled",
  "search.monitorType.monitored": "Monitored",
  "search.monitorType.unmonitored": "Unmonitored",
  "search.monitorType.futureEpisodes": "Future episodes",
  "search.monitorType.missingAndFutureEpisodes": "Missing + future episodes",
  "search.monitorType.allEpisodes": "All episodes",
  "search.monitorType.firstSeason": "First season",
  "search.monitorType.pilot": "Pilot episode",
  "search.monitorType.allSeasonPilots": "First episode of every season",
  "search.monitorType.none": "None",
  "search.monitorType.advanced": "Advanced",
  "monitorSelection.seasons": "Seasons",
  "monitorSelection.seriesMovies": "Series movies",
  "monitorSelection.specials": "Specials",
  "monitorSelection.season": "Season {{number}}",
  "monitorSelection.seasonNamed": "Season {{number}}: {{name}}",
  "monitorSelection.selectAll": "Select all",
  "monitorSelection.clear": "Clear",
  "monitorSelection.retry": "Retry",
  "monitorSelection.loading": "Loading seasons…",
  "monitorSelection.loadFailed": "Could not load seasons for this title.",
  "monitorSelection.noSeasons": "No seasons were returned for this title.",
  "monitorSelection.unavailable":
    "Advanced monitoring needs a TVDB match, which this result does not have.",
  "monitorSelection.emptyHint": "Pick at least one season or series movie.",
  "monitorSelection.summaryPrefix": "Requested: {{selection}}",
  "monitorSelection.summaryMovies": "Movies: {{movies}}",
  "search.adding": "Adding…",
  "search.request": "Request",
  "search.requesting": "Requesting…",
  "search.facetMovie": "Movie",
  "search.facetSeries": "Series",
  "search.facetAnime": "Anime",
  "search.metadataSearch": "Metadata Search",
  "toast.catalogAdded": "Added to catalog",
  "toast.catalogAddedAutoSearch": "Automatic search queued.",
  "toast.releaseGrabbed": "Release grabbed",
  "toast.titleImported": "Title imported",
  "toast.viewInCatalog": "View in catalog",
  "toast.viewInActivity": "View in activity",
  "label.back": "Back",
  "label.close": "Close",
  "label.dismiss": "Dismiss",
  "label.copy": "Copy",
  "label.copied": "Copied",
  "pwa.offline": "You're offline. Some features may be unavailable.",
  "pwa.installApp": "Install Scryer",
  "pwa.iosInstallHint":
    'Tap the share button and select "Add to Home Screen" to install.',
  "smgUpgrade.deprecatedTitle": "Scryer update recommended",
  "smgUpgrade.deprecatedBody":
    "This Scryer version is nearing end of support. Upgrade soon to continue using Scryer.",
  "smgUpgrade.blockedTitle": "Scryer update required",
  "smgUpgrade.blockedBody":
    "This Scryer version is no longer supported. Upgrade now to continue using Scryer.",
  "smgUpgrade.minimumVersion": "Minimum supported version: {{version}}",
  "smgUpgrade.deadline": "Support cutoff: {{date}}",
  "smgUpdate.title": "Scryer update available",
  "smgUpdate.body": "You are running {{current}}. Latest is {{latest}}.",
  "smgUpdate.releaseNotes": "Release notes",
  "title.addAndQueue": "Add Title and Queue",
  "title.addToCatalog": "Add to Catalog",
  "title.name": "Title Name",
  "title.namePlaceholder": "Search TVDB by title",
  "title.facet": "Facet",
  "title.manageMovies": "Manage Movies",
  "title.manageSeries": "Manage Series",
  "title.manageAnime": "Manage Anime",
  "title.monitored": "Monitored",
  "title.unmonitored": "Unmonitored",
  "title.ended": "Ended",
  "title.continuing": "Continuing",
  "title.upcoming": "Upcoming",
  "title.backToFacet": "Back to {{facet}}",
  "title.notFound": "Title not found.",
  "title.noPoster": "No poster",
  "title.addedAt": "Added {{date}}",
  "title.monitorAction": "Monitor",
  "title.unmonitorAction": "Unmonitor",
  "title.renameAction": "Rename",
  "title.moveAction": "Move",
  "title.filterPlaceholder": "Filter managed titles",
  "title.loading": "No data loaded",
  "title.noManaged": "No titles found for this section.",
  "title.statusTemplate": "Loaded {{count}} title(s).",
  "title.contextPanelTitle": "Title details",
  "title.contextTitleList": "Title list",
  "title.contextListDisclosure": "List",
  "title.showTitleList": "Show list",
  "title.sortBy": "Sort by",
  "title.sortAscending": "Ascending",
  "title.sortDescending": "Descending",
  "title.sameFilmAsSeriesMovie":
    "Also tracked as a series movie of {{titles}}.",
  "title.sameFilmAsMovieTitle": "Also tracked as a movie: {{titles}}.",
  "title.sameFilmBeforeAdd": "Already tracked as a series movie of {{titles}}.",
  "title.sameFilmMarker": "Also tracked as a movie",
  "title.hideTitleList": "Hide list",
  "title.contextForYouTitle": "Discover",
  "title.contextForYouTop": "Top",
  "title.contextPopular": "Popular",
  "title.contextForYouTopMoviesThisWeek": "Top Movies This Week",
  "title.contextForYouTopSeriesThisWeek": "Top Series This Week",
  "title.contextForYouTopAnimeThisWeek": "Top Anime This Week",
  "title.contextForYouGenre": "Because you like {{genre}}",
  "title.contextForYouTag": "Because you like {{tag}}",
  "title.contextForYouAcclaimed": "Acclaimed - Not in Your Library",
  "title.contextForYouCompleteCollection": "Complete the Collection",
  "title.contextForYouReasonTop": "High-signal library match",
  "title.contextForYouReasonWeekly": "Weekly library signal",
  "title.contextForYouReasonGenre": "Matches your {{genre}} shelf",
  "title.contextForYouReasonTag": "Matches your {{tag}} shelf",
  "title.contextForYouReasonAcclaimed": "Highly rated and not in your library",
  "title.contextForYouReasonCollection": "Part of a collection you have",
  "title.contextForYouEmptyTitle": "No recommendations yet",
  "title.contextForYouEmptyBody":
    "Add or scan titles to build this library view.",
  "title.topBilledCast": "Top billed cast",
  "title.dubCast": "Dub cast",
  "title.dubCastLanguage": "Language",
  "title.contextMoreLikeThis": "More like this",
  "title.contextBlockedReleases": "Blocked Releases",
  "title.clearBlockedRelease": "Remove {{releaseName}} from the blocklist",
  "title.clearBlockedReleaseHint":
    "Remove this release from the blocklist so it can be grabbed again",
  "title.markedBadFile": "Marked bad",
  "title.badFileEntry": "Bad file ({{size}})",
  "title.unmarkBadFile": "Unmark bad file {{releaseName}}",
  "title.unmarkBadFileAction": "Unmark as bad",
  "title.unmarkBadFileHint":
    "Unmark this file so the same content can be imported again.",
  "title.contextAdded": "Added",
  "title.columns": "Columns",
  "title.toggleColumns": "Toggle columns",
  "title.table.groupCore": "Core",
  "title.table.groupRatings": "Ratings",
  "title.table.groupMedia": "Media",
  "title.table.groupOperational": "Operational",
  "title.table.facet": "Facet",
  "title.table.library": "Library",
  "title.table.monitored": "Monitored",
  "title.table.qualityTier": "Quality",
  "title.table.profile": "Profile",
  "title.table.episodes": "Episodes",
  "title.table.year": "Year",
  "title.table.runtime": "Runtime",
  "title.table.avgRuntime": "Avg runtime",
  "title.table.episodeProgressTooltip": "{{owned}} / {{total}} episodes",
  "title.table.episodeProgressExpectedTooltip":
    "{{onDisk}} / {{expected}} episodes (total: {{total}})",
  "title.table.status": "Status",
  "title.table.root": "Root",
  "title.table.popularity": "Popularity",
  "title.table.resolution": "Resolution",
  "title.table.hdr": "HDR",
  "title.table.audioCodec": "Audio codec",
  "title.table.size": "Size",
  "title.viewModeToggle": "View mode",
  "title.viewModeCompact": "Compact",
  "title.viewModePosterTable": "List",
  "title.viewModePoster": "Poster view",
  "title.viewModeGraph": "Graph view",
  "libraryGraph.regionLabel": "Library graph",
  "libraryGraph.resetView": "Fit graph",
  "libraryGraph.clustersLabel": "Clusters",
  "libraryGraph.clusterAroundTitle": "Around {{title}}",
  "libraryGraph.unplaced": "Everything else",
  "libraryGraph.collapsedCluster": "{{name}} ({{count}} titles)",
  "libraryGraph.linkedBy": "Linked by",
  "libraryGraph.empty": "No titles in this view are in the library graph yet.",
  "libraryGraph.edgeKind.semantic": "Similar",
  "libraryGraph.edgeKind.sequel": "Sequel",
  "libraryGraph.edgeKind.prequel": "Prequel",
  "libraryGraph.edgeKind.coWatch": "Often watched together",
  "libraryGraph.edgeKind.relation": "Related",
  "libraryGraph.edgeKind.affinity": "Shared interest: {{label}}",
  "libraryGraph.edgeKind.sharedTaste": "Shared interest",
  "libraryGraph.edgeKind.other": "Linked",
  "libraryGraph.edgeKind.recommendation": "Recommended",
  "libraryGraph.notBuilt": "The library graph has not been built yet.",
  "discovery.refusal.neighborTargetKeyUnsupported":
    "This title can't be explored further.",
  "discovery.refusal.neighborTargetKeyFacetMismatch":
    "This title doesn't match this library's media type, so it can't be explored here.",
  "libraryGraph.moreLikeThisEmpty": "Nothing more like this yet.",
  "libraryGraph.backToOverview": "Back to overview",
  "libraryGraph.findingMoreLikeThis": "Finding more like this…",
  "libraryGraph.reason.recommendedBy": "Recommended on {{sources}}",
  "libraryGraph.reason.similarOn": "Similar on {{sources}}",
  "libraryGraph.reason.shares": "In common: {{terms}}",
  "libraryGraph.recommendationGroupsLabel": "Recommendation groups",
  "libraryGraph.notInLibrary": "Not in your library",
  "libraryGraph.inLibrary": "In your library",
  "libraryGraph.focusedOutsideLibrary": "{{title}}, not in your library",
  "libraryGraph.trailLabel": "Explored",
  "libraryGraph.canvasLabel":
    "Library graph. Use the arrow keys to move between titles in a cluster and Enter to open one.",
  "title.bulkSelectionCount": "{{count}} selected",
  "title.bulkSelectionPanelTitle": "Bulk selection",
  "title.bulkEditTitle": "Edit Selected Titles",
  "title.bulkEditDescription": "Apply changes to {{count}} selected titles.",
  "title.bulkDeleteTitle": "Delete Selected Titles",
  "title.bulkDeleteDescription":
    "Remove {{count}} selected titles from the catalog.",
  "title.bulkRenameTitle": "Rename Selected Titles",
  "title.bulkRenameDescription":
    "Preview and apply renames for {{count}} selected titles.",
  "title.selectTitle": "Select {{name}}",
  "title.selectAllTitles": "Select all visible titles",
  "title.seasonMonitored": "Season monitored",
  "title.episodeMonitored": "Episode monitored",
  "title.seriesMovieMonitored": "Series movie monitored",
  "title.deleteFilesOnDisk": "Permanently delete files from disk",
  "title.seasonsAndEpisodes": "Seasons and Episodes",
  "title.noTrackedSeasons": "No seasons are tracked for this show yet.",
  "title.fetchingData": "Fetching data",
  "title.files": "Files",
  "title.noFilesTracked": "No files tracked.",
  "title.noFilesTrackedHint": "Run a library scan to detect files on disk.",
  "title.configureRootFoldersHint":
    "Configure your root data folders in facet settings before scanning this library.",
  "title.invalidRootFoldersTitle": "One or more root folders are invalid.",
  "title.invalidRootFoldersHint":
    "Fix your configured root data folders in facet settings before running a library scan.",
  "title.configureRootFoldersButton": "Configure root data folders",
  "title.descriptionUnavailable": "No description available.",
  "title.canon": "Canon",
  "title.mixed": "Mixed",
  "title.specials": "Specials",
  "title.seasonNumber": "Season {{number}}",
  "title.episodeRange": "Episodes {{start}} - {{end}}",
  "title.episodeCountOne": "{{count}} episode",
  "title.episodeCountOther": "{{count}} episodes",
  "title.contextReleaseSearchSummary":
    "{{releaseCount}} releases · {{indexerCount}} indexers searched",
  "title.contextReleaseSearchProgress":
    "{{releaseCount}} releases · {{done}}/{{total}} indexers",
  "title.contextReleaseSearchSummaryDetailed":
    "{{releaseCount}} releases · {{searched}}/{{total}} indexers searched",
  "title.contextReleaseSearchIndexerFailures":
    "{{count}} indexer(s) failed: {{names}}",
  "title.contextReleaseSearchIndexerSkipped":
    "{{count}} indexer(s) skipped: {{names}}",
  "title.contextReleaseSearchIndexerPartlySearched":
    "{{count}} indexer(s) searched in part, over their query budget: {{names}}",
  "title.contextReleaseSearchIndexerRetryAfter":
    "{{name}}: can be asked again in {{seconds}} s",
  "title.contextReleaseSearchUnroutable.noUsenetClient":
    "{{count}} Usenet release(s) hidden, no enabled Usenet download client: {{names}}",
  "title.contextReleaseSearchUnroutable.noTorrentClient":
    "{{count}} torrent release(s) hidden, no enabled torrent download client: {{names}}",
  "title.contextReleaseSearchUnroutable.noHttpClient":
    "{{count}} direct download release(s) hidden, no enabled HTTP download client: {{names}}",
  "title.contextReleaseSearchUnroutable.usenetClientPluginUnavailable":
    "{{count}} Usenet release(s) hidden, an enabled download client's plugin is not loaded: {{names}}",
  "title.contextReleaseSearchUnroutable.torrentClientPluginUnavailable":
    "{{count}} torrent release(s) hidden, an enabled download client's plugin is not loaded: {{names}}",
  "title.contextReleaseSearchUnroutable.httpClientPluginUnavailable":
    "{{count}} direct download release(s) hidden, an enabled download client's plugin is not loaded: {{names}}",
  "title.contextReleaseSearchUnroutable.unknown":
    "{{count}} release(s) hidden, no enabled download client accepts them: {{names}}",
  "title.noReleasesFound": "No releases found for {{name}}.",
  "title.searchNeedsDownloadClientTitle": "Search requires a download client",
  "title.searchNeedsDownloadClientDescription":
    "Configure at least one download client before using search or interactive search from this title page.",
  "title.searchNeedsDownloadClientAction": "Open Download Clients",
  "title.qualityProfile": "Quality Profile",
  "title.rootFolder": "Root Folder",
  "title.catalogFilters.allRootFolders": "All root folders",
  "title.catalogFilters.selectedCount": "{{count}} selected",
  "title.catalogFilters.minimumYear": "Minimum release year",
  "title.catalogFilters.maximumYear": "Maximum release year",
  "title.catalogFilters.loadError": "Filter options could not be refreshed.",
  "title.catalogFilters.retry": "Retry filter options",
  "title.defaultRootFolder": "Default ({{path}})",
  "title.inheritDefault": "Inherit default",
  "title.inheritQualityProfile": "Inherit ({{name}})",
  "title.monitoredSection": "Monitored {{facet}}",
  "title.searchReleasesAction": "Search Releases",
  "title.queueLatest": "Queue Latest",
  "title.preferredAudioLanguages": "Preferred Audio Languages",
  "title.requiredAudioLanguages": "Required Audio Languages",
  "title.originalAudioLanguagePerTitle": "Original language (per title)",
  "title.requiredAudioLanguagesFacetInfo":
    "These languages are enforced during release picking and import validation for this facet.",
  "title.fixMatchHeading": "Fix metadata match",
  "title.fixMatchAction": "Fix Match",
  "title.fixMatchDescriptionMovie":
    "Repair the TVDB match for this movie. Local title and folder naming stay the same.",
  "title.fixMatchDescriptionSeries":
    "Repair the TVDB match for this title. Local title and folder naming stay the same.",
  "title.fixMatchDialogTitle": "Fix Match",
  "title.fixMatchDialogDescription":
    "Repair the TVDB match for {{name}}. The local title and folder name stay the same. Series and anime will rebuild seasons and episodes internally.",
  "title.fixMatchUnnamed": "this title",
  "title.fixMatchSearchPlaceholder": "Search TVDB titles",
  "title.fixMatchCurrentTvdbId": "Current TVDB ID",
  "title.fixMatchCurrentTvdbNone": "none",
  "title.fixMatchSearching": "Searching metadata…",
  "title.fixMatchNoResults": "No metadata matches found.",
  "title.fixMatchSelected": "Selected",
  "title.fixMatchChoose": "Choose",
  "title.fixMatchApplying": "Fixing Match…",
  "title.fixMatchApply": "Apply Match",
  "title.fixMatchSearchFailed": "Failed to search metadata.",
  "title.fixMatchApplyFailed": "Failed to fix title match.",
  "title.changeFolderHeading": "Change folder",
  "title.changeFolderDescription":
    "Correct which existing folder this title owns. No files are moved.",
  "title.changeFolderAction": "Change Folder",
  "title.changeFolderDialogTitle": "Change folder",
  "title.changeFolderDialogDescription":
    "Pick the folder that belongs to {{name}}. Scryer reassigns ownership and rescans the folder; no files are moved.",
  "title.changeFolderLibrary": "Library",
  "title.changeFolderCurrentFolder": "Current folder",
  "title.changeFolderCurrentFolderUnknown": "Shown once you select a folder",
  "title.changeFolderCurrentRoot": "Current root",
  "title.changeFolderCurrentRootUnknown": "Unknown",
  "title.changeFolderRootLabel": "Root",
  "title.changeFolderRootScopeHelp":
    "Only folders inside this title's library roots can be selected.",
  "title.changeFolderNoRoots": "This title's library has no roots to browse.",
  "title.changeFolderBrowseLoading": "Loading folders…",
  "title.changeFolderBrowseEmpty": "No subfolders here.",
  "title.changeFolderBrowseFailed": "Failed to list folders.",
  "title.changeFolderUp": "Up one level",
  "title.changeFolderOpen": "Open",
  "title.changeFolderSelectPrompt": "Select a folder to preview the change.",
  "title.changeFolderPreviewLoading": "Checking the selected folder…",
  "title.changeFolderPreviewFailed": "Failed to preview the folder change.",
  "title.changeFolderSelectedFolder": "Selected folder",
  "title.changeFolderOwnershipUnowned": "No title owns this folder.",
  "title.changeFolderOwnershipThisTitle":
    "This title already owns this folder.",
  "title.changeFolderOwnershipAnother": "{{name}} owns this folder.",
  "title.changeFolderNoOpHelp":
    "Nothing will be submitted. Pick a different folder or close this dialog.",
  "title.changeFolderTrackedMediaCurrent":
    "Tracked media in the current folder: {{count}}",
  "title.changeFolderTrackedMediaSelected":
    "Tracked media in the selected folder: {{count}}",
  "title.changeFolderNoFilesMoved":
    "No files will be moved. Only the folder match and the media associations derived from it change.",
  "title.changeFolderConflictHeading":
    "This folder already belongs to another title",
  "title.changeFolderChooseResolution":
    "Choose Swap folders or Take over folder to continue.",
  "title.changeFolderSwapAction": "Swap folders",
  "title.changeFolderSwapExplanation":
    "{{owner}} takes this title's current folder and this title takes {{folder}}. Both titles are rescanned.",
  "title.changeFolderTakeOverAction": "Take over folder",
  "title.changeFolderTakeOverExplanation":
    "This title takes {{folder}}. {{owner}} is left without a folder, becomes unmatched, and needs repair in Pending Imports.",
  "title.changeFolderConfirm": "Change folder",
  "title.changeFolderApplying": "Changing folder…",
  "title.changeFolderApplyFailed": "Failed to change the folder match.",
  "title.changeFolderOutcomeAssigned": "{{name}} now owns {{folder}}.",
  "title.changeFolderOutcomeSwapped": "{{name}} and {{other}} traded folders.",
  "title.changeFolderOutcomeAlreadyOwned":
    "{{name}} already owned that folder; nothing changed.",
  "title.changeFolderDetachedMedia":
    "{{count}} media associations were detached.",
  "title.changeFolderScanSummary":
    "Scan: {{scanned}} scanned • {{matched}} matched • {{imported}} imported • {{unmatched}} unmatched",
  "title.changeFolderDisplacedNote":
    '{{name}} lost {{folder}} and is now unmatched. Repair it in Pending Imports, where it appears with the reason "Folder ownership changed by user".',
  "pendingImports.title": "Pending Imports",
  "pendingImports.description":
    "Resolve unmatched on-disk items for {{facet}} by selecting the correct metadata match.",
  "pendingImports.unresolvedCountOne": "1 unresolved",
  "pendingImports.unresolvedCountOther": "{{count}} unresolved",
  "pendingImports.loading": "Loading pending imports…",
  "pendingImports.loadFailed": "Failed to load pending imports.",
  "pendingImports.empty": "No pending imports for this facet.",
  "pendingImports.path": "Path",
  "pendingImports.searchPlaceholder": "Search metadata titles",
  "pendingImports.searchYearLabel": "Year",
  "pendingImports.searchYearPlaceholder": "Year",
  "pendingImports.searchYearClear": "Clear year",
  "pendingImports.searchYearHint":
    "The year comes from the scan. Clear it to widen the search when the filename year is wrong.",
  "pendingImports.searching": "Searching metadata…",
  "pendingImports.searchFailed": "Failed to search metadata.",
  "pendingImports.searchRequestFailed": "Metadata search failed: {{error}}",
  "pendingImports.noSearchResults": "No metadata matches found.",
  "pendingImports.searchAction": "Search & Match",
  "pendingImports.match": "Match",
  "pendingImports.alreadyInLibrary": "Already in this library",
  "pendingImports.attachToExistingTitle": "Attach to existing title",
  "pendingImports.attachSuccess": "Attached pending import to {{name}}.",
  "pendingImports.ignoredSection": "Ignored Imports",
  "pendingImports.ignore": "Ignore",
  "pendingImports.ignoreConfirmTitle": "Ignore import?",
  "pendingImports.selectItem": "Select {{name}}",
  "pendingImports.selectAll": "Select all imports",
  "pendingImports.bulkIgnoreConfirmTitle": "Ignore selected imports?",
  "pendingImports.bulkIgnoreConfirmDescription":
    "Move {{count}} selected imports to Ignored Imports?",
  "pendingImports.bulkIgnoreResult":
    "Ignored {{ignored}} imports; {{failed}} failed.",
  "pendingImports.ignoreSuccess": "Ignored import for {{name}}.",
  "pendingImports.ignoreFailed": "Failed to ignore pending import.",
  "pendingImports.resolveSuccess": "Resolved pending import for {{name}}.",
  "pendingImports.resolveFailed": "Failed to resolve pending import.",
  "pendingImports.prev": "Previous",
  "pendingImports.next": "Next",
  "pendingImports.pageRange": "{{start}}–{{end}} / {{total}}",
  "pendingImports.library": "Library:",
  "pendingImports.knownTitle": "Known title:",
  "pendingImports.reason.invalid_title_folder_ownership":
    "Title folder needs recovery",
  "pendingImports.invalidOwnershipHelp":
    "This title incorrectly claims a library root or its parent. Check title folder recovery in Activity. Original files are preserved; do not move files into the recorded root.",
  "pendingImports.reason.title_already_owns_another_folder":
    "Title already owns another folder",
  "pendingImports.reason.metadata_id_lookup_unresolved":
    "Metadata lookup could not resolve this folder's external id; the next scan retries it",
  "pendingImports.reason.folder_ownership_changed_by_user":
    "Folder ownership changed by user",
  "pendingImports.folderOwnershipChangedHelp":
    "This folder was given to another title, so this title no longer has one. Open the title and use Change folder to point it at the right folder, or use Ignore to hide this item.",
  "pendingImports.ownershipConflictHelp":
    "This title is assigned to {{folder}}. Move this folder's files there, or delete the duplicate folder, then rescan.",
  "pendingImports.bindEpisodes": "Bind Episodes",
  "pendingImports.bindPreviewLoadFailed": "Failed to load binding preview",
  "pendingImports.bindFailed": "Failed to bind pending import.",
  "pendingImports.selectAtLeastOneEpisode": "Select at least one episode.",
  "pendingImports.loadingEpisodeBindings": "Loading episode bindings...",
  "pendingImports.parsedHints": "Parsed hints:",
  "pendingImports.parsedHintSeason": " season {{season}}",
  "pendingImports.parsedHintEpisodes": " • episodes {{episodes}}",
  "pendingImports.parsedHintAbsolute": " • absolute {{absolute}}",
  "pendingImports.useSuggested": "Use Suggested",
  "pendingImports.specials": "Specials",
  "pendingImports.seasonNumber": "Season {{number}}",
  "pendingImports.selectSeason": "Select Season",
  "pendingImports.bindSelectedEpisodes": "Bind Selected Episodes",
  "pendingImports.episodeNumberLabel": "Episode {{number}}",
  "tvdb.searchResults": "Metadata Search Results",
  "tvdb.searchPrompt": "Search metadata by entering a title above.",
  "tvdb.searchByTvdb": "Search metadata",
  "nzb.searchResultsFor": "NZB results for {{name}}",
  "nzb.audioLanguagePreferred": "Preferred language",
  "nzb.audioLanguagePreferredRank": "Preferred language #{{rank}}",
  "nzb.audioLanguageNotPreferred": "No preferred language",
  "nzb.audioLanguageOptionalHits": "+{{count}} optional",
  "nzb.audioLanguageHint":
    "How this release ranks against the audio language preferences",
  "nzb.noResultsYet": "No release matches yet.",
  "nzb.currentFile": "Current file",
  "nzb.searchFailed": "Release search failed.",
  "nzb.queue": "Queue",
  "nzb.movieAvailabilityWarning": "Automatic search is waiting: {{reason}}",
  "nzb.queueAdditionalFile": "Queue as additional file",
  "nzb.noConsideredResults": "No releases passed the quality profile.",
  "nzb.showScoringLog": "Show scoring log",
  "nzb.hideScoringLog": "Hide scoring log",
  "nzb.score": "Score",
  "nzb.recommended": "Recommended",
  "nzb.size": "Size",
  "nzb.scoringLog": "Scoring log",
  "nzb.total": "Total",
  "media.posterAlt": "{{name}} poster",
  "activity.filterBarLabel": "Download activity filter",
  "activity.import": "Import",
  "activity.activity": "Activity",
  "activity.history": "History",
  "activity.running.title": "Running in Scryer",
  "activity.running.waiting": "Transcodes waiting: {{count}}",
  "activity.running.showAllFailures": "Show all failures ({{count}})",
  "activity.running.dismissAll": "Dismiss all",
  "activity.running.openRun": "View in Jobs",
  "activity.jobs.runsInScryer": "Runs in Scryer",
  "activity.jobs.runsOnWorker": "Runs on {{worker}}",
  "activity.jobs.finishesAt": "Expected to finish {{value}}",
  "activity.jobs.pause": "Pause",
  "activity.jobs.resume": "Resume",
  "activity.jobs.cancel": "Cancel",
  "activity.jobs.controlFailed": "Could not change the job.",
  "activity.jobs.retryFailed": "Could not retry the job.",
  "activity.jobs.services.title": "Background services",
  "activity.jobs.services.wantedWalk": "Wanted walk",
  "activity.jobs.services.titleHydration": "Title metadata",
  "activity.jobs.services.posterOverlays": "Poster overlays",
  "activity.jobs.services.mediaServerPlayback": "Media server matching",
  "activity.jobs.services.downloadQueue": "Download queue",
  "activity.jobs.services.weaverBridge": "Weaver bridge",
  "activity.jobs.services.jobScheduler": "Job scheduler",
  "activity.jobs.services.libraryRefresh": "Library refresh",
  "activity.jobs.services.artworkSchedule": "Artwork encoding",
  "activity.jobs.services.fullHashBackfill": "Full-hash backfill",
  "activity.jobs.services.subtitleSchedule": "Subtitle search",
  "activity.jobs.services.autoBackupSchedule": "Automatic backup",
  "activity.jobs.services.customJobSchedule": "Scheduled scripts",
  "activity.jobs.services.manualImports": "Manual imports",
  "activity.jobs.services.downloadDeletes": "Download removals",
  "activity.jobs.services.notifications": "Notifications",
  "activity.jobs.services.navigationBadges": "Navigation badges",
  "activity.jobs.services.storageCapacity": "Storage space",
  "activity.jobs.services.lifecyclePlaybackWatch": "Lifecycle playback watch",
  "activity.jobs.services.runtimeHealth": "Runtime health",
  "activity.jobs.services.imageCache": "Image cache",
  "activity.jobs.services.state.idle": "Idle",
  "activity.jobs.services.state.working": "Working",
  "activity.jobs.services.state.waiting": "Waiting",
  "activity.jobs.services.state.failing": "Failing",
  "activity.jobs.services.lastActivity": "Last active {{value}}",
  "activity.jobs.services.nextWake": "Next wakes {{value}}",
  "activity.jobs.services.noActivity": "No activity since Scryer started",
  "activity.jobs.progress.items": "{{done}} of {{total}} items",
  "activity.jobs.progress.files": "{{done}} of {{total}} files",
  "activity.jobs.progress.titles": "{{done}} of {{total}} titles",
  "activity.jobs.progress.bytes": "{{done}} of {{total}}",
  "activity.jobs.progress.frames": "{{done}} of {{total}} frames",
  "activity.jobs.progress.seconds": "{{done}} of {{total}} encoded",
  "activity.jobs.progressDone.items": "{{done}} items",
  "activity.jobs.progressDone.files": "{{done}} files",
  "activity.jobs.progressDone.titles": "{{done}} titles",
  "activity.jobs.progressDone.bytes": "{{done}}",
  "activity.jobs.progressDone.frames": "{{done}} frames",
  "activity.jobs.progressDone.seconds": "{{done}} encoded",
  "activity.jobs.refusal.notActive": "This job has already finished.",
  "activity.jobs.refusal.notCancellable": "This job cannot be cancelled.",
  "activity.jobs.refusal.notPausable": "This job cannot be paused.",
  "activity.jobs.refusal.notPaused": "This job is not paused.",
  "activity.jobs.refusal.cancelRequested":
    "This job is already being cancelled.",
  "activity.jobs.refusal.controlDenied":
    "Only the person who started this job or an administrator can change it.",
  "activity.jobs.refusal.sharedCancelDenied":
    "This job runs for every user, so only an administrator can cancel it.",
  "activity.jobs.outcome.cancelled": "Cancelled",
  "activity.jobs.outcome.abandoned": "Stopped without reporting a result",
  "activity.jobs.imagePhase.waitingForScans": "Waiting for library scans",
  "activity.jobs.imagePhase.encoding": "Encoding artwork",
  "activity.jobs.imagePhase.refreshingUrls": "Refreshing artwork links",
  "activity.jobs.imagePhase.clearingCache": "Clearing the image cache",
  "activity.jobs.imagePhase.rendering": "Rendering posters",
  "activity.jobs.imageOutcome.outsideWindow":
    "Stopped when the nightly window closed; the rest waits for the next window",
  "activity.jobs.imageOutcome.imagesFailed":
    "Some images failed; they will be tried again in a later run",
  "activity.jobs.imageOutcome.collectionSyncFailed":
    "Posters were updated, but syncing collections to the media servers failed",
  "activity.jobs.queuePosition": "#{{position}} in line · {{reason}}",
  "transcoding.job.reason.passFailed": "The encode kept failing.",
  "transcoding.job.reason.passEnd.ffmpegFailed":
    "The encode kept failing: ffmpeg stopped with an error.",
  "transcoding.job.reason.passEnd.stalled":
    "The encode kept failing: ffmpeg made no progress for too long.",
  "transcoding.job.reason.passEnd.uploadFailed":
    "The encode kept failing: the worker could not send its output to Scryer.",
  "transcoding.job.reason.passEnd.workerError":
    "The encode kept failing: the worker could not start or watch ffmpeg.",
  "transcoding.job.reason.passEnd.sourceFailed":
    "The encode kept failing: reading the source failed during the encode.",
  "transcoding.job.reason.passEnd.scratchLow":
    "The encode kept failing: the worker's scratch space ran low.",
  "transcoding.job.reason.passEnd.workerPanicked":
    "The encode kept failing: the worker itself failed while running it.",
  "transcoding.job.reason.passRefused": "The worker refused to run the encode.",
  "transcoding.job.reason.workerRefused": "The worker would not take the job.",
  "transcoding.job.reason.sourceSizeOutOfRange":
    "The source file is larger or smaller than a worker takes.",
  "transcoding.job.reason.sourceUnreadable":
    "The source file could not be read.",
  "transcoding.job.reason.sourceChanged":
    "The source file changed size after the job was queued.",
  "transcoding.job.reason.sourceMoved":
    "The source file was replaced, moved or deleted after the job was queued.",
  "transcoding.job.reason.assemblyUnavailable":
    "Every piece is in, but this Scryer cannot join them into one file yet.",
  "transcoding.job.reason.assemblyFailed":
    "Joining the pieces into one file failed.",
  "transcoding.join.reason.inputUnreadable": "A piece could not be read.",
  "transcoding.join.reason.outputUnwritable":
    "The joined file could not be written.",
  "transcoding.join.reason.notMatroska": "A piece is not a Matroska file.",
  "transcoding.join.reason.malformed": "A piece holds damaged data.",
  "transcoding.join.reason.truncated": "A piece ends too early.",
  "transcoding.join.reason.elementTooLarge":
    "A piece holds an element larger than the join allows.",
  "transcoding.join.reason.jobOutOfBounds":
    "The job has more pieces or tracks than the join allows, or none.",
  "transcoding.join.reason.timestampScaleMismatch":
    "The pieces do not share one timestamp scale.",
  "transcoding.join.reason.timestampOutOfRange":
    "A timestamp does not fit in the joined file.",
  "transcoding.join.reason.unknownTrack":
    "A piece holds packets of a track it does not declare.",
  "transcoding.join.reason.segmentNotVideoOnly":
    "An encoded video segment does not hold exactly one video track.",
  "transcoding.join.reason.segmentTrackMismatch":
    "An encoded video segment's track differs from the first segment's.",
  "transcoding.join.reason.segmentTurnMismatch":
    "An encoded video segment states another picture rotation than the source's.",
  "transcoding.join.reason.segmentEmpty":
    "An encoded video segment has no frames.",
  "transcoding.join.reason.segmentNotKeyStart":
    "An encoded video segment does not start on a key frame.",
  "transcoding.join.reason.segmentOverlap":
    "An encoded video segment overlaps the one before it.",
  "transcoding.join.reason.segmentGap":
    "There is a gap between two encoded video segments.",
  "transcoding.join.reason.segmentTooLong":
    "An encoded video segment has more frames than the join allows.",
  "transcoding.join.reason.sideLayoutMismatch":
    "A piece of the audio and subtitles has other tracks than the first piece.",
  "transcoding.join.reason.ledgerMismatch":
    "The record of a piece of the audio and subtitles does not name each of its tracks once.",
  "transcoding.join.reason.sideResumeMismatch":
    "A piece of the audio and subtitles does not resume at the packet its record names.",
  "transcoding.join.reason.sideResumeNotKey":
    "A piece of the audio and subtitles resumes a track on a packet that is not a key packet.",
  "transcoding.join.reason.sideOverlap":
    "A piece of the audio and subtitles overlaps the one before it.",
  "transcoding.join.reason.sidePieceShort":
    "A piece of the audio and subtitles ends before the packets its record keeps.",
  "transcoding.join.reason.metadataAttachmentsMissing":
    "The source's attachments, such as fonts, are missing from the piece that should carry them.",
  "transcoding.join.reason.appendPlanInvalid":
    "The plan for joining the film's parts is not valid.",
  "transcoding.join.reason.appendTrackMismatch":
    "A part of the film lacks a track, or carries another stream in its place.",
  "transcoding.join.reason.appendSeamCheckFailed":
    "Where two parts of the film meet, a track has a gap or overlap past the limit.",
  "transcoding.join.reason.appendDurationMismatch":
    "A track's length does not match the film's.",
  "transcoding.join.reason.appendFramesMissing":
    "A video or audio track is missing frames in a part of the film.",
  "transcoding.join.reason.appendNotMonotonic":
    "An audio track's timestamps go backwards.",
  "transcoding.join.reason.appendRecordMismatch":
    "The copy's progress record belongs to another copy or cannot be read.",
  "transcoding.join.reason.appendRecordIo":
    "The copy's progress record could not be read or written.",
  "transcoding.join.reason.appendOutputShort":
    "The movie file is shorter than the progress record says.",
  "transcoding.join.reason.appendIncomplete":
    "The copy ended before every part of the film was added.",
  "transcoding.join.reason.appendDvLayerMismatch":
    "In a part of the film, the Dolby Vision base and enhancement layers do not pair up.",
  "transcoding.join.reason.appendDvLayerMalformed":
    "A Dolby Vision layer could not be merged as read.",
  "transcoding.job.reason.waitingForScratchSpace":
    "Waiting for free space in Scryer's transcode scratch folder.",
  "transcoding.job.reason.passEnd.stopTimedOut":
    "The encode kept failing: ffmpeg did not stop when told to. The worker takes no other encode until it ends.",
  "transcoding.job.reason.sourceInterlaced":
    "The source video is interlaced, and a transcode does not deinterlace yet, so the job was not started.",
  "transcoding.job.reason.sourceInterlacedOrder":
    "The source video is interlaced ({{order}}), and a transcode does not deinterlace yet, so the job was not started.",
  "transcoding.job.reason.sourceInterlacedCounted":
    "The source video is interlaced: {{interlaced}} of the {{pictures}} pictures read are interlaced. A transcode does not deinterlace yet, so the job was not started.",
  "transcoding.job.reason.sourceScanUnknown":
    "The analysis did not read the source video's pictures, so it cannot tell whether they are interlaced. Analyze the file again to settle it.",
  "transcoding.job.reason.sourceScanUnknownCodec":
    "The analysis did not read the pictures of the source's {{codec}} video, so it cannot tell whether they are interlaced. Analyze the file again to settle it.",
  "transcoding.job.fieldOrder.topFirst": "top field first",
  "transcoding.job.fieldOrder.bottomFirst": "bottom field first",
  "transcoding.job.reason.waitingForScratchSpaceBytes":
    "Waiting for free space in Scryer's transcode scratch folder: {{available}} free, {{required}} needed.",
  "transcoding.job.reason.notFound": "The transcode job no longer exists.",
  "transcoding.job.reason.mediaFileNotFound":
    "The media file no longer exists.",
  "transcoding.job.reason.profileNotFound":
    "The transcode profile no longer exists.",
  "transcoding.job.reason.alreadyQueued":
    "This file already has a transcode that has not finished.",
  "transcoding.job.reason.queueFull":
    "The transcode queue is full. Wait for queued jobs to finish.",
  "transcoding.job.reason.queueFullMax":
    "The transcode queue is full: it holds at most {{max}} jobs that have not finished.",
  "transcoding.job.reason.sourceNotAnalyzed":
    "The file has not been analyzed yet, so its streams are not known. Analyze it first.",
  "transcoding.job.reason.sourceFormatUnsupported":
    "A transcode cannot read this file's container.",
  "transcoding.job.reason.nothingToChange":
    "This is a Remux profile, which copies Blu-ray discs only. It leaves a media file as it is.",
  "transcoding.job.reason.expertEncoderUnknown":
    "The Expert video arguments name no encoder a transcode runs. Name an AV1 or HEVC encoder with -c:v.",
  "transcoding.job.reason.expertEncoderUnknownNamed":
    "The Expert video arguments name {{encoder}}, which a transcode does not run. Name an AV1 or HEVC encoder with -c:v.",
  "transcoding.job.reason.expertDurationUnknown":
    "An Expert video encode needs the file's length, and the analysis did not give it. Analyze the file again.",
  "transcoding.job.reason.expertOutputFormat":
    "The Expert encode did not make AV1 or HEVC video in Matroska, so it was not added to the library. The original was kept.",
  "transcoding.job.reason.resumeSettingsChanged":
    "The parts made so far used another pass, another ffmpeg or another source, so this run started from the beginning.",
  "transcoding.job.reason.resumeOpusNoGrid":
    "The source audio gives the Opus encoder no point to pick up from, so that track was made again from the start.",
  "transcoding.job.reason.resumeOpusNoCues":
    "The source has no seek index (Cues), so its Opus track was made again from the start.",
  "transcoding.job.reason.resumeOpusPhaseBreak":
    "No point near where the run went on lines up with the source audio, so its Opus track was made again from the start.",
  "transcoding.job.reason.expertOutputFormatNamed":
    "The Expert encode made {{codec}} in {{container}}, not AV1 or HEVC video in Matroska, so it was not added to the library. The original was kept.",
  "transcoding.job.reason.attachmentsWithoutSideTrack":
    "The file has attachments, and a transcode has no way to carry them across from this container.",
  "transcoding.job.reason.settingUnsupported":
    "The profile asks for a setting a transcode cannot carry out yet.",
  "transcoding.job.reason.settingUnsupportedNamed":
    "The profile asks for a setting a transcode cannot carry out yet: {{setting}}.",
  "transcoding.job.reason.stateConflict":
    "The transcode job is in a state that does not allow this.",
  "transcoding.job.reason.scratchPathOutside":
    "A recorded scratch path lies outside Scryer's transcode scratch folder, so it was not deleted.",
  "transcoding.job.reason.retryUnsupportedSubject":
    "A disc import's copy is queued again by its import, not here.",
  "transcoding.job.reason.destinationTakenAt":
    "Another file is already at {{destination}}, where the transcode would go. Nothing was overwritten.",
  "transcoding.job.reason.waitingForFfmpegFix":
    "A worker could run this job, but its ffmpeg is older than the release the job needs. Update ffmpeg on the worker.",
  "transcoding.job.reason.placementWaitingForSpace":
    "The transcode is verified and kept, but the library's volume does not have room for it yet.",
  "transcoding.job.reason.placementWaitingForSpaceBytes":
    "The transcode is verified and kept, but the library's volume has {{available}} free and it needs {{required}}.",
  "transcoding.job.reason.placementWaitingForSpaceNeeds":
    "The transcode is verified and kept, but the library's volume does not have the {{required}} it needs yet.",
  "transcoding.job.reason.placementWaiting":
    "The transcode is verified and kept, but it could not be placed in the library yet. The original is unchanged.",
  "transcoding.job.reason.placementRetryAt": "Scryer tries again by {{time}}.",
  "transcoding.job.reason.placementAttempts": "Attempts so far: {{attempts}}.",
  "transcoding.job.reason.pausedByOperator": "Paused by an administrator.",
  "transcoding.job.reason.pausedBySchedule":
    "Paused outside the transcoding schedule.",
  "transcoding.job.reason.pausedByPauseSwitch":
    "Paused because transcoding is paused.",
  "transcoding.job.reason.waitingForSchedule":
    "Waiting for the transcoding schedule to allow it.",
  "transcoding.job.reason.waitingForPauseSwitch":
    "Waiting for transcoding to be unpaused.",
  "transcoding.job.reason.waitingForWorker": "Waiting for a worker to connect.",
  "transcoding.job.reason.waitingForFreeWorker":
    "Waiting for a worker to be free.",
  "transcoding.job.reason.waitingForCapableWorker":
    "Waiting for a worker that has the profile's encoder.",
  "transcoding.job.reason.waitingForTenBitEncoder":
    "Waiting for a worker whose encoder writes 10-bit video.",
  "transcoding.job.reason.waitingForDolbyVisionEncoder":
    "Waiting for a worker whose ffmpeg writes Dolby Vision with the profile's encoder.",
  "transcoding.job.reason.waitingForNewerWorker":
    "Waiting for a worker new enough to run this job.",
  "transcoding.job.reason.attachmentsLost":
    "The encoded file lacks attachments the source has.",
  "transcoding.job.reason.guardBitDepth":
    "The encoder cannot write the profile's bit depth for this source.",
  "transcoding.job.reason.guardFilter":
    "The worker's ffmpeg lacks a filter the encode needs.",
  "transcoding.job.reason.guardSubtitle":
    "The worker's ffmpeg cannot convert a subtitle track the encode needs.",
  "transcoding.job.reason.waitingInQueue": "Waiting for earlier jobs.",
  "transcoding.job.reason.waitingForWorkerReturn":
    "Waiting for its worker to reconnect.",
  "transcoding.job.reason.notWorthEncoding":
    "The transcode is not smaller than the original, so it was not added to the library.",
  "transcoding.job.reason.outputRejected":
    "The transcode failed verification, so it was not added to the library.",
  "transcoding.job.reason.outputTrackMismatch":
    "The finished file failed a check against the source, so it was not added to the library. The original was kept.",
  "transcoding.job.outputCheck.tracks":
    "The finished file has {{output}} tracks, but the source has {{source}}.",
  "transcoding.job.outputCheck.start":
    "Source stream {{stream}} starts at {{output}} ms in the finished file, but at {{source}} ms in the source.",
  "transcoding.job.outputCheck.end":
    "Source stream {{stream}} ends at {{output}} ms in the finished file, but at {{source}} ms in the source.",
  "transcoding.job.outputCheck.packets":
    "The video of source stream {{stream}} has no frames in the finished file.",
  "transcoding.job.outputCheck.segments":
    "Encoded video segment {{source}} is missing from the finished file, which joined {{output}} segments.",
  "transcoding.job.outputCheck.content":
    "Source stream {{stream}} was copied, but its packets from {{source}} ms in the source differ from those at {{output}} ms in the finished file.",
  "transcoding.job.outputCheck.contentMissing":
    "Source stream {{stream}} was copied, but its packets from {{source}} ms in the source are missing from the finished file.",
  "transcoding.job.outputCheck.turn":
    "The source's picture is rotated {{source}}°, but the finished file's video is rotated {{output}}°.",
  "transcoding.job.outputCheck.turnLost":
    "The source's picture is rotated {{source}}°, but the finished file's video lost that rotation.",
  "transcoding.job.reason.placementFailed":
    "The transcode could not be placed in the library. The original was left as it was.",
  "transcoding.job.reason.destinationTaken":
    "Another file is already where the transcode would go. Nothing was overwritten.",
  "transcoding.job.reason.originalNotChosen":
    "The quality profile has no keep or delete choice for the original, so the original was left as it was.",
  "transcoding.job.reason.episodeUnlinked":
    "The file is no longer linked to any episode, so its transcode was not placed and the original was left as it was.",
  "transcoding.job.reason.diedWithScryer":
    "Scryer stopped while it was running this transcode itself, so the transcode was not started again.",
  "transcoding.job.reason.waitingAfterLostRun":
    "Its last run was lost to its host or connection, so the next run waits a while.",
  "transcoding.job.reason.waitingAfterLostRunCounted":
    "Its last run was lost to its host or connection ({{count}} in a row), so the next run waits a while.",
  "transcoding.job.reason.runsKeptBeingLost":
    "Its runs kept being lost to their host or connection without finishing any new segments, so the transcode stopped.",
  "transcoding.job.reason.runsKeptBeingLostCounted":
    "Its runs were lost to their host or connection {{count}} times in a row without finishing any new segments, so the transcode stopped.",
  "transcoding.job.reason.workerAwayTooLong":
    "Its worker was away longer than Scryer waits, so the transcode went back to the queue for another worker.",
  "transcoding.job.reason.workerAwayTooLongFor":
    "Its worker was away for more than {{minutes}} min, so the transcode went back to the queue for another worker.",
  "transcoding.job.reason.diedWithScryerCounted":
    "Scryer stopped {{count}} times during this step it runs itself ({{phase}}), so the transcode was not started again.",
  "transcoding.job.reason.runPanicked":
    "The transcode stopped on an internal error in Scryer.",
  "transcoding.job.reason.ffmpegCrashed":
    "ffmpeg crashed during the encode, so the transcode was not tried again. The original was left as it was.",
  "transcoding.job.reason.discSeamCheckFailed":
    "Two parts of the disc's film did not join cleanly, so no movie file was made. The disc was left as it was.",
  "transcoding.job.reason.discTrackMismatch":
    "A part of the disc's film does not have the same tracks as the rest, so no movie file was made. The disc was left as it was.",
  "transcoding.job.reason.discSourceChanged":
    "The disc's video files changed after the job was queued, so no movie file was made. The import is held for review.",
  "transcoding.job.reason.discAppendFailed":
    "Adding a part of the disc's film to the movie file failed. The disc was left as it was.",
  "transcoding.job.reason.discDolbyVisionNotCarried":
    "The disc's film has Dolby Vision that could not be carried into the movie file: its layers could not be joined, or the transcode profile converts only the audio. No movie file was made. The disc was left as it was.",
  "transcoding.job.reason.dolbyVisionSourceUnsupported":
    "This file's Dolby Vision cannot be carried into this encode. Dolby Vision profiles 7 and 8 in HEVC can be carried into AV1 or HEVC, and profile 5 only into HEVC. Choose a transcode profile that keeps HDR and drops Dolby Vision.",
  "transcoding.job.reason.dolbyVisionSettingUnsupported":
    "This file has Dolby Vision, which only a 10-bit software encode carries (SVT-AV1 or libaom for AV1, x265 for HEVC), and the transcode profile's settings rule that out.",
  "transcoding.job.reason.dolbyVisionLost":
    "The transcode lost the source's Dolby Vision, so it was not added to the library.",
  "transcoding.job.reason.tonemapDolbyVisionIpt":
    "The source is Dolby Vision profile 5, which has no HDR10 picture to convert to SDR.",
  "transcoding.job.reason.tonemapSourceUnknown":
    "The source is HDR, but its analysis does not say whether it is PQ or HLG, so it cannot be converted to SDR.",
  "transcoding.job.reason.dolbyVisionNeedsMasteringDisplay":
    "x265 writes this file's Dolby Vision only with an HDR10 mastering display, and the source has none. The original was kept. Choose a transcode profile that keeps HDR and drops Dolby Vision for this title, or one that encodes AV1.",
  "transcoding.job.reason.guardDolbyVision":
    "The encoder cannot write Dolby Vision: only SVT-AV1, libaom and x265 write it, at 10 bits.",
  "transcoding.job.phase.encoding": "Encoding",
  "transcoding.job.phase.assembling": "Joining pieces",
  "transcoding.job.phase.placing": "Verifying and placing",
  "transcoding.job.phase.appending": "Adding disc parts",
  "transcoding.job.source.mapped":
    "Reads the source from storage mapped on the worker's host.",
  "transcoding.job.source.link": "Reads the source over the link.",
  "transcoding.job.source.linkFallback":
    "Reads the source over the link: {{reason}}",
  "transcoding.job.sourceFallback.invalid": "the mapped path is not usable",
  "transcoding.job.sourceFallback.inScratch":
    "the mapped path is inside the worker's scratch folder",
  "transcoding.job.sourceFallback.notFound": "the mapped file was not found",
  "transcoding.job.sourceFallback.notAFile": "the mapped path is not a file",
  "transcoding.job.sourceFallback.permissionDenied":
    "the worker may not read the mapped file",
  "transcoding.job.sourceFallback.sizeDiffers":
    "the mapped file's size differs",
  "transcoding.job.sourceFallback.sampleDiffers":
    "the mapped file's content differs",
  "transcoding.job.sourceFallback.ioError": "reading the mapped file failed",
  "transcoding.job.sourceFallback.timedOut":
    "reading the mapped file took too long",
  "transcoding.job.sourceFallback.readFailed":
    "the mapped file stopped reading during a pass",
  "transcoding.job.sourceFallback.failedEarlier":
    "the mapped file failed on an earlier pass",
  "transcoding.job.sourceFallback.sourceUnreadable":
    "Scryer could not read the source to prove it",
  "transcoding.job.sourceFallback.proofMalformed":
    "the source's stored content proof is malformed",
  "activity.importFilter.pending": "Pending",
  "activity.importFilter.blocked": "Blocked",
  "activity.importFilter.failed": "Failed",
  "activity.activityFilter.downloading": "Downloading",
  "activity.activityFilter.queued": "Queued",
  "activity.activityFilter.paused": "Paused",
  "activity.activityFilter.postProcessing": "Post-Processing",
  "activity.activityFilter.seeding": "Seeding",
  "activity.activityFilter.warning": "Warning",
  "activity.historyFilter.all": "All",
  "activity.scryerSubmitted": "Scryer submitted",
  "activity.selectAllImportItems": "Select all import items",
  "activity.selectImportItem": "Select import item",
  "activity.selectedImportCount": "{{count}} selected",
  "activity.importEmpty": "No import items.",
  "activity.activityEmpty": "No active downloads.",
  "activity.queueStale":
    "Queue data is stale; showing the last successful refresh.",
  "queue.title": "Title",
  "queue.client": "Client",
  "queue.status": "Status",
  "queue.source": "Source",
  "queue.progress": "Progress",
  "queue.size": "Size",
  "queue.state.queued": "Queued",
  "queue.state.downloading": "Downloading",
  "queue.state.verifying": "Verifying",
  "queue.state.repairing": "Repairing",
  "queue.state.extracting": "Extracting",
  "queue.state.postProcessing": "Post-Processing",
  "queue.state.paused": "Paused",
  "queue.state.completed": "Completed",
  "queue.state.importedSeeding": "Imported · Seeding",
  "queue.state.importing": "Importing",
  "queue.state.importPending": "Import Pending",
  "queue.state.waitingForDiskSpace": "Waiting for disk space",
  "activity.refreshTimedOut": "Refresh timed out",
  "activity.refreshBehind":
    "Queue refresh did not reach the latest update. Retry.",
  "activity.retry": "Retry",
  "activity.loadMore": "Load more",
  "activity.staleData": "Showing the last successful result. Refresh failed.",
  "activity.countUnknown": "Import attention count is not available yet",
  "activity.runningJobs": "Long-running jobs: {{count}}",
  "activity.countStale": "Import attention count may be out of date",
  "queue.state.importBlocked": "Import Blocked",
  "queue.state.warning": "Warning",
  "queue.state.failed": "Failed",
  "queue.state.ignored": "Ignored",
  "queue.state.unknown": "Unknown",
  "queue.retryImportNow": "Retry import now",
  "queue.retryImportNowSuccess": "The import will run shortly.",
  "queue.retryImportNowFailed": "Failed to retry the import.",
  "queue.manualImport": "Manual Import",
  "queue.manualImporting": "Queueing…",
  "queue.transfer.copying": "Copying",
  "queue.transfer.extracting": "Extracting",
  "queue.transfer.finalizing": "Finalizing",
  "queue.manualImportQueued": "Manual import queued.",
  "queue.manualImportFailed": "Manual import failed.",
  "queue.manualImportMultipleEpisodes": "Several episodes in this file",
  "queue.manualImportMultipleEpisodesLabel":
    "Assign several episodes to this file",
  "queue.manualImportApplySuggestions": "Apply suggestions to all",
  "queue.manualImportVerdict.UPGRADE": "Upgrade",
  "queue.manualImportVerdict.EQUAL": "Same quality",
  "queue.manualImportVerdict.DOWNGRADE": "Downgrade",
  "queue.manualImportVerdict.NO_CURRENT_FILE": "New file",
  "queue.manualImportVerdictEstimated": "estimated",
  "queue.manualImportApplySuggestionsSelected": "Apply suggestions to selected",
  "queue.manualImportSelectAll": "Select all",
  "queue.manualImportSelectNone": "Select none",
  "queue.manualImportSelectInvert": "Invert selection",
  "queue.manualImportSelectMatching": "Select matching",
  "queue.manualImportSelectMatchingLabel": "File name contains…",
  "queue.manualImportSelectedCount": "{{count}} selected",
  "queue.manualImportQueueFiles": "Queue {{count}} files",
  "queue.manualImportQueueFiles.one": "Queue {{count}} file",
  "queue.manualImportQueueSelectedFiles": "Queue {{count}} selected files",
  "queue.manualImportQueueSelectedFiles.one": "Queue {{count}} selected file",
  "queue.manualImportSelectedOnlyHint": "Only selected rows are queued",
  "queue.manualImportSkipSelected": "Skip selected",
  "queue.manualImportAssignSelected": "Assign target to selected…",
  "queue.removeFailed": "Remove Failed",
  "queue.manualImportTooltip":
    "Manual import is available for attention-required queue items.",
  "queue.releaseTitle": "Release",
  "queue.blockReason": "Block Reason",
  "queue.blockReasonFallbackUnassigned":
    "Automatic import could not identify a library title. Assign a title to continue.",
  "queue.blockReasonFallbackEpisodic":
    "Automatic import could not determine a unique season and episode mapping. Open Manual Import and assign the correct season and episode.",
  "queue.blockReasonFallbackReview":
    "Automatic import needs operator review. Open Manual Import and confirm the file mapping to continue.",
  "queue.seeding.stateSeeding": "Seeding",
  "queue.seeding.stateGoalMet": "Seed goal met",
  "queue.seeding.stateHeldPrivate": "Seeding · private",
  "queue.seeding.stateNeverRemove": "Seeding forever",
  "queue.seeding.ratio": "Ratio {{value}}",
  "queue.seeding.seedTime": "Seeded {{value}}",
  "queue.seeding.private": "Private tracker",
  "queue.seeding.privateTooltip":
    "Private tracker. Scryer never removes this torrent from the client on its own unless a seeding profile goal is met.",
  "queue.errorCode": "Error Code",
  "queue.showDetails": "Show details",
  "queue.hideDetails": "Hide details",
  "queue.assignTitle": "Assign Title",
  "queue.reassignTitle": "Change Title",
  "queue.assignTitleTitle": "Assign Download Title",
  "queue.assignTitleDescription":
    "Choose the library title this blocked download belongs to. Scryer will re-check the import after assignment.",
  "queue.assignTitlePlaceholder": "Search titles...",
  "queue.assignTitleResults": "Matching titles",
  "queue.assignTitleEmpty": "No matching titles found.",
  "queue.assignTitleSearchHint": "Type a title name to search…",
  "queue.assignTitleQueued": "Title assigned. Import will be re-evaluated.",
  "queue.assignTitleFailed": "Failed to assign title.",
  "queue.assignTitleBeforeImport":
    "Assign a title before starting manual import.",
  "queue.ignore": "Ignore",
  "queue.dismissImportWarning": "Dismiss warning — keep seeding",
  "queue.resumeImportTracking": "Resume import tracking",
  "queue.state.importDismissed": "Import warning dismissed",
  "activity.importFilter.dismissed": "Dismissed warnings",
  "queue.importTrackingFailed": "Could not change import tracking.",
  "queue.importDismissedSuccess":
    "Warning dismissed. The download client entry, seeding and files were left unchanged. Find it under Dismissed warnings to resume tracking.",
  "queue.importTrackingResumed":
    "Import tracking resumed. Normal import checks still apply.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_STATE_NOT_ELIGIBLE":
    "Only a blocked import can be dismissed, and only a dismissed import can be resumed. Refresh the queue and try again.",
  "error.reason.INTEGRATION_DOWNLOAD_NOT_GRABBED":
    "This download has no verified Scryer grab history. It was not blocklisted or deleted, and no replacement search was requested.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_DOWNLOAD_CHANGED":
    "This client item now belongs to a different download. Refresh the queue and try again.",
  "error.reason.INTEGRATION_IMPORT_TRACKING_ALREADY_RESOLVED":
    "This download was already imported, failed or ignored, so its warning can no longer change.",
  "queue.ignoreSuccess": "Download ignored.",
  "queue.ignoreFailed": "Failed to ignore download.",
  "queue.releaseHeldSources": "Release held sources",
  "queue.releaseHeldSourcesConfirmTitle": "Release held sources?",
  "queue.releaseHeldSourcesConfirmDescription":
    "{{download}} in {{client}} finished importing, but its sources are still being held. Releasing clears the hold on every import of this download. Temporary extraction folders are removed only when every video in them was imported and nothing else is using them.",
  "queue.releaseHeldSourcesClientRemoves":
    "{{client}} is set to remove completed downloads. Once Scryer confirms the import, this download and its files will be removed from the download client.",
  "queue.releaseHeldSourcesClientKeeps":
    "{{client}} is set to keep completed downloads, so this download stays in the download client.",
  "queue.releaseHeldSourcesSuccess": "Held sources released.",
  "queue.releaseHeldSourcesFailed": "Failed to release held sources.",
  "queue.releaseHeldSourcesReasonSubtitlesPending":
    "The sources are being held for subtitles that still need attention. Releasing stops waiting for them and clears the warning.",
  "queue.releaseHeldSourcesReasonSourceCleanupIncomplete":
    "The sources are being held because removing the files this import replaced did not finish.",
  "queue.releaseHeldSourcesReasonArchiveExtractionFailed":
    "Archive extraction failed for this download, and its unextracted archives were never imported. Releasing marks the download imported, which lets the download client remove it, only if every file it should contain is proven imported; anything never imported is removed with it.",
  "queue.releaseHeldSourcesReasonUnknown":
    "Scryer has no record of why these sources are being held. Releasing marks the download imported, which lets the download client remove it, only if every file it should contain is proven imported; anything in it that was never imported is removed with it.",
  "queue.releaseHeldSourcesTitles": "This release covers: {{titles}}",
  "queue.releaseHeldSourcesClientRemovesAfterSeeding":
    "{{client}} removes completed downloads once their seeding requirements are met. Once Scryer confirms the import, this download and its files will be removed when seeding finishes.",
  "queue.releaseHeldSourcesClientPolicyUnknown":
    "Scryer could not determine what {{client}} will do with this download after release.",
  "queue.releaseHeldSourcesAwaitingImport":
    "Held sources released. The download is not fully imported, so it went back to import and nothing was removed.",
  "queue.releaseHeldSourcesNotSettled":
    "Held sources released, but the download could not be updated. Release again to finish.",
  "queue.releaseHeldSourcesUnproven":
    "Held sources released, but nothing proves every file of the download was imported, so it was not marked imported and nothing was cleaned up. Import the rest or remove it yourself.",
  "queue.releaseHeldSourcesNotSettledNothingCleaned":
    "Held sources released, but the download was not settled and nothing was cleaned up.",
  "queue.releaseHeldSourcesWorkspacesPreserved":
    "Some temporary extraction folders were kept: {{reasons}}.",
  "queue.releaseHeldSourcesPreservedNotOwned":
    "ownership could not be confirmed",
  "queue.releaseHeldSourcesPreservedUnsafe":
    "unexpected or unreadable contents",
  "queue.releaseHeldSourcesPreservedHoldsUnimportedVideo":
    "contains a video that was never imported",
  "queue.releaseHeldSourcesPreservedInUse": "still needed by another import",
  "queue.releaseHeldSourcesPreservedUnverified":
    "imported files could not be confirmed",
  "queue.releaseHeldSourcesPreservedRemovalFailed": "removal failed",
  "queue.releaseHeldSourcesPreservedDownloadNotImported":
    "the download was not proven imported",
  "queue.releaseHeldSourcesPreservedLookupIncomplete":
    "not every folder could be checked",
  "queue.markFailedSearchAgain": "Blocklist, Delete Data and Search Again",
  "queue.markFailedOnly": "Blocklist and Delete Data",
  "queue.markFailedSearchSuccess":
    "Blocklist and data removal requested; reacquisition enabled.",
  "queue.markFailedOnlySuccess":
    "Blocklist and data removal requested without reacquisition.",
  "queue.markFailedFailed": "Failed to mark download failed.",
  "queue.bulkIgnoreSuccess": "Ignored {{count}} downloads.",
  "queue.bulkIgnorePartial": "Ignored {{count}} downloads; {{failed}} failed.",
  "queue.bulkIgnoreFailed": "Failed to ignore selected downloads.",
  "queue.pause": "Pause",
  "queue.pauseSuccess": "Download paused.",
  "queue.pauseFailed": "Failed to pause download.",
  "queue.resume": "Resume",
  "queue.resumeSuccess": "Download resumed.",
  "queue.passwordRetryAccepted": "Password updated and retry accepted.",
  "queue.passwordRetryRefused":
    "The download client refused the retry. The download has been retained.",
  "queue.passwordRetryUncertain":
    "The retry outcome is uncertain. The download is retained while awaiting reconciliation; another retry has not been sent.",
  "queue.passwordRetryFailed":
    "The password retry could not be started. Refresh the job to check its current state.",
  "queue.resumeFailed": "Failed to resume download.",
  "queue.deleting": "Deleting…",
  "queue.deleteQueued": "Removal from downloader queued.",
  "queue.deleteFailed": "Failed to remove download from downloader.",
  "queue.removeFromDownloader": "Remove from downloader",
  "queue.deleteConfirmTitle": "Remove from downloader",
  "queue.deleteConfirmDescription":
    "Remove this download from the downloader? It will be ignored after the downloader confirms removal.",
  "queue.bulkDeleteQueued":
    "Removal from downloader queued for {{count}} downloads.",
  "queue.bulkDeletePartial":
    "Removal queued for {{count}} downloads; {{failed}} failed.",
  "queue.bulkDeleteFailed": "Failed to delete selected downloads.",
  "queue.bulkDeleteConfirmTitle": "Remove selected from downloader",
  "queue.bulkDeleteConfirmDescription":
    "Remove {{count}} selected downloads from the downloader? Their files stay on disk. They will be ignored after removal succeeds.",
  "queue.removeDialog.deleteFiles": "Delete downloaded files",
  "queue.removeDialog.filesDeleted":
    "The download client deletes this download's files along with it.",
  "queue.removeDialog.filesKept":
    "The download's files stay on disk. Only the downloader's entry is removed.",
  "queue.seedingWarning.unmet":
    "This torrent has not met its seeding goal. Removing it stops seeding now.",
  "queue.seedingWarning.unknown":
    "Scryer cannot tell whether this torrent has met its seeding goal. Removing it stops seeding now.",
  "queue.markFailedConfirmDescription":
    "The release is blocklisted and the download client deletes this download and its files.",
  "queue.manualUnavailableForResult":
    "Manual queue unavailable for this result.",
  "queue.belowMinimumSeeders": "Too few seeders for this indexer's minimum.",
  "importHistory.retry": "Retry import",
  "importHistory.retryHelp":
    "Reevaluate existing downloaded files using the current title and quality profile.",
  "importHistory.retryWithPassword": "Retry with password",
  "importHistory.passwordRequired": "Password Required",
  "importHistory.passwordPlaceholder": "Archive password",
  "importHistory.showPassword": "Show password",
  "importHistory.hidePassword": "Hide password",
  "importHistory.retrySuccess": "Import retry started",
  "system.title": "System Health",
  "system.diagnosticsBundle.download": "Download diagnostics bundle",
  "system.diagnosticsBundle.preparing": "Preparing diagnostics…",
  "system.diagnosticsBundle.helper":
    "Logs, metrics and a settings summary in one file for the maintainer. The bundle is sanitized on a best-effort basis and is safe to share in a Discord ticket, but sharing it in GitHub issues or public Discord channels is not recommended.",
  "system.diagnosticsBundle.failed":
    "Could not download the diagnostics bundle.",
  "system.diagnosticsBundle.refusal.authenticationRequired":
    "Sign in again to download diagnostics.",
  "system.diagnosticsBundle.refusal.permissionDenied":
    "Downloading diagnostics requires the system settings permission.",
  "system.diagnosticsBundle.refusal.failed":
    "The diagnostics bundle could not be built. Check the server log for details.",
  "system.jobsTitle": "Jobs",
  "system.auditTitle": "Audit",
  "system.auditLoaded": "Audit log loaded.",
  "system.auditEmpty": "No audit events found.",
  "system.auditTarget": "Target",
  "system.auditStream": "Stream",
  "system.loaded": "System state loaded.",
  "system.notReady": "Service not ready.",
  "system.serviceReady": "Service ready",
  "system.monitoredTitlesLabel": "Monitored titles",
  "system.dbPathLabel": "DB path",
  "system.totalTitlesLabel": "Total titles",
  "system.usersLabel": "Users",
  "system.facetLabel": "Facets",
  "system.recentEventSample": "Recent event sample",
  "system.sourcesTitle": "Data sources",
  "system.sourcesSupport":
    "If these services help power your library, please consider supporting them with a donation if you can.",
  "system.sourceTvdbName": "TheTVDB",
  "system.sourceTmdbName": "The Movie Database (TMDB)",
  "system.sourceMalName": "MyAnimeList",
  "system.sourceAniBridgeName": "AniBridge",
  "settings.knownUsers": "Known users",
  "settings.user": "User",
  "settings.createUser": "Create user",
  "settings.username": "Username",
  "settings.password": "Password",
  "settings.passwordMinLengthError":
    "Password must be at least {{min}} characters.",
  "settings.permissions": "Permissions",
  "settings.noUsers": "No users loaded.",
  "settings.temporaryPassword": "Temporary password",
  "settings.resetPassword": "Reset password",
  "settings.setTemporaryPassword": "Set temporary password",
  "settings.temporaryPasswordHelp":
    "The user must replace this password after local sign-in. Send it through a safe out-of-band channel.",
  "settings.passwordChangeRequired": "Password change required",
  "settings.temporaryPasswordResetTitle": "Set a temporary password?",
  "settings.temporaryPasswordResetDescription":
    "This revokes {{name}}’s active sessions and requires them to choose a new password after local sign-in.",
  "settings.apiKey": "API key",
  "settings.existingIndexers": "Existing indexers",
  "settings.indexerProvider": "Provider",
  "settings.indexerInteractiveSearch": "Interactive",
  "settings.indexerAutoSearch": "Auto",
  "settings.indexerStatus": "Status",
  "settings.indexerDisabledUntil": "Disabled until {{time}}",
  "settings.indexerCoolingDownUntil": "Cooling down · resumes {{time}}",
  "settings.indexerCoolingDownHelp":
    "The indexer asked Scryer to slow down. Searching resumes automatically.",
  "settings.indexerLastError": "Error {{time}}",
  "settings.indexerLastSearched": "Searched {{time}}",
  "settings.indexerNoActivity": "No activity",
  "settings.indexerSyncNow": "Sync now",
  "settings.indexerUpdate": "Update Indexer",
  "settings.indexerCreate": "Connect an indexer",
  "settings.indexerCreateNew": "Connect an indexer",
  "settings.indexerManagedParentHint":
    "Prowlarr parent configs are management-only. Search modes come from synced child indexers.",
  "settings.indexerConfirmDiscardTitle": "Discard current indexer edits?",
  "settings.indexerConfirmDiscardDescription":
    "Your current indexer edits will be lost.",
  "settings.indexerFilterPlaceholder": "Filter by provider type",
  "settings.noIndexersFound": "No indexers found.",
  "settings.indexerConfig": "Provider configuration",
  "settings.indexerDynamicFieldsLoading":
    "Loading the fields for this selection…",
  "settings.indexerDynamicFieldsError":
    "Couldn't load the fields for this selection: {{error}}",
  "settings.indexerLoginChallengeLoading": "Loading the sign-in image…",
  "settings.indexerLoginChallengeImageAlt": "Sign-in image",
  "settings.indexerLoginChallengeError":
    "Couldn't load the sign-in image: {{error}}",
  "settings.indexerLoginChallengeRefresh": "New image",
  "settings.indexerLoginChallengeRefusal.malformed":
    "The plugin's sign-in image could not be read.",
  "settings.indexerLoginChallengeRefusal.kindUnsupported":
    "This indexer asks for a kind of sign-in check Scryer can't show.",
  "settings.indexerLoginChallengeRefusal.imageTypeUnsupported":
    "The sign-in image is in a format Scryer doesn't show.",
  "settings.indexerLoginChallengeRefusal.imageTooLarge":
    "The sign-in image is too large to show.",
  "settings.advancedConfig": "Advanced",
  "settings.managedIndexerBadge": "Managed",
  "settings.managedByIndexer": "Managed by {{name}}",
  "settings.managedByParent": "Managed by parent",
  "settings.managesIndexerCount": "Manages {{count}} indexers",
  "settings.managedIndexerReadOnly":
    "Managed indexers are controlled by their parent sync and cannot be edited directly.",
  "settings.indexerRateLimits": "Rate limits",
  "settings.indexerDownloadClient": "Download client",
  "settings.indexerDownloadClientLabel": "Download client for {{name}}",
  "settings.indexerDownloadClientAutomatic": "Automatic",
  "settings.indexerDownloadClientLoading": "Loading download clients…",
  "settings.indexerDownloadClientLoadRetry": "Retry loading download clients",
  "settings.indexerDownloadClientCatalogStale":
    "Download-client options may be out of date.",
  "settings.indexerDownloadClientSelectionInvalid":
    "Choose Automatic or a download client compatible with this indexer.",
  "settings.indexerDownloadClientNotApplicable": "Not applicable",
  "settings.indexerDownloadClientDisabled": "Disabled",
  "settings.indexerDownloadClientDisabledWarning":
    "{{name}} is disabled. Grabs will fail until it is enabled.",
  "settings.indexerDownloadClientChooseAutomatic": "Choose Automatic",
  "settings.indexerDownloadClientInvalidOption": "Invalid: {{name}}",
  "settings.indexerDownloadClientInvalidMissing":
    "The mapped download client is missing. Choose a valid client or Automatic.",
  "settings.indexerDownloadClientInvalidIncompatible":
    "The mapped download client is incompatible with this indexer.",
  "settings.indexerDownloadClientInvalidUnavailable":
    "The mapped download client is unavailable. Choose a valid client or Automatic.",
  "settings.downloadClientDeleteConfirmDescription":
    "Delete {{name}}? Any indexers mapped to it will revert to Automatic.",
  "settings.mfa": "MFA",
  "settings.passkey": "Passkey",
  "settings.setUp": "Set up",
  "settings.notSetUp": "Not set up",
  "settings.resetMfa": "Reset authentication factors",
  "settings.resetMfaConfirm":
    "Reset authentication factors for {{name}}? All active sessions and registered authentication factors will be revoked. They will need their primary credentials again. If the login policy requires MFA, they will need to enroll a new passkey or authenticator; otherwise their next password login will succeed without enrollment.",
  "settings.loginEnabled": "Login enabled",
  "settings.loginDisabled": "Login disabled",
  "settings.accountOrigin.scryer": "Scryer account",
  "settings.accountOrigin.mediaServerLogin": "Created by {{provider}} login",
  "settings.accountOrigin.mediaServerLoginUnknown":
    "Created by media server login",
  "settings.linkedMediaServer": "Linked to {{provider}}",
  "settings.enableLogin": "Enable login",
  "settings.disableLogin": "Disable login",
  "settings.disableLoginConfirm":
    "Disable login for {{name}}? Their credentials and factors will be retained, but existing sessions will be revoked.",
  "settings.rules": "Custom Rules",
  "settings.noRulesFound": "No custom rules configured.",
  "settings.trashPacksTitle": "TRaSH Guides Locale Packs",
  "settings.trashPacksHelp":
    "Score-only packs derived from TRaSH Guides. Select a pack to apply its predefined locale policy.",
  "settings.trashPackFrenchConflict":
    "“{{name}}” is already enabled. Disable it before enabling another French pack.",
  "settings.ruleCreate": "Create rule",
  "settings.ruleCreateNew": "Create new rule",
  "settings.ruleCopyAsCustom": "Copy as custom rule",
  "settings.ruleUpdate": "Update Rule",
  "settings.ruleApplyTemplate": "Apply template",
  "settings.ruleConfirmDiscardTitle": "Discard current rule edits?",
  "settings.ruleConfirmDiscardDescription":
    "Your current rule edits will be lost.",
  "settings.ruleDescription": "Description",
  "settings.ruleRegoSource": "Rego Source",
  "settings.ruleAppliedFacets": "Applied Facets",
  "settings.ruleAppliedFacetsHelp": "Leave empty to apply to all media types.",
  "settings.ruleValidating": "Validating…",
  "settings.ruleValid": "Rule is valid.",
  "settings.ruleValidationRequired": "Name and Rego source are required.",
  "settings.ruleLibrary": "Rule Library",
  "settings.ruleLibraryDescription":
    "Pre-built rules you can add with one click. Select a template to populate the editor.",
  "settings.ruleLibraryAll": "All",
  "settings.scoringNavRules": "Rules",
  "settings.scoringNavCommunity": "Community",
  "settings.communityRulePacks": "Available rule packs",
  "settings.communityRulePacksAllInstalled":
    "Every community rule pack is already installed.",
  "settings.rulePackAuthor": "Author",
  "settings.rulePackInstall": "Install",
  "settings.rulePackInstalling": "Installing…",
  "settings.rulePackTagFilter": "Tag filter",
  "settings.rulePackTagFilterAll": "All titles",
  "settings.ruleLibraryCommunityEmpty":
    "No community rule packs available. Refresh the plugin registry to check for new packs.",
  "settings.arrImportAction": "Import from Arr",
  "settings.ruleAiPrompt": "AI prompt",
  "settings.ruleAiPromptTitle": "Create a rule with AI",
  "settings.ruleAiPromptDescription":
    "Describe the result you want, then copy the prompt into an AI assistant.",
  "settings.ruleAiPromptOutcome": "Desired outcome",
  "settings.ruleAiPromptOutcomePlaceholder":
    "For example: Give 100 points to releases with Japanese audio.",
  "settings.ruleAiPromptCopy": "Copy prompt",
  "settings.ruleAiPromptCopied": "Copied",
  "settings.arrImportTitle": "Import Arr custom formats",
  "settings.arrImportSource": "Source application",
  "settings.arrImportJson": "Custom-format JSON",
  "settings.arrImportJsonPlaceholder":
    "Paste one custom format or an array of custom formats.",
  "settings.arrImportReviewAction": "Review formats",
  "settings.arrImportReview": "{{count}} custom format(s) ready to translate",
  "settings.arrImportNoFormats":
    "No valid custom formats were found in this JSON.",
  "settings.arrImportInvalidJson":
    "Paste valid JSON exported by Sonarr or Radarr.",
  "settings.arrImportRefusalTooLarge":
    "Paste no more than {{maxBytes}} bytes of JSON.",
  "settings.arrImportRefusalEmpty": "Paste at least one custom format.",
  "settings.arrImportRefusalTooMany":
    "Paste no more than {{maxFormats}} custom formats at once.",
  "settings.arrImportReviewFailed": "Unable to review these custom formats.",
  "settings.arrImportScore": "Score",
  "settings.arrImportScoreRequired":
    "Enter an integer score for {{name}} before translating.",
  "settings.arrImportSuggestedScore": "Suggested score: {{score}}.",
  "settings.arrImportUseSuggestion": "Use suggestion",
  "settings.arrImportScoreReasonExported":
    "Uses the score included in the export.",
  "settings.arrImportScoreReasonDefault":
    "Uses the export's default score; other profile choices are available below.",
  "settings.arrImportScoreReasonPreference":
    "The format name expresses a preference.",
  "settings.arrImportScoreReasonPenalty":
    "The format name identifies something undesirable.",
  "settings.arrImportScoreReasonExtras":
    "The format appears to identify extras or samples.",
  "settings.arrImportAmbiguousScore":
    "This format has more than one suggested score. Choose the score you want to apply.",
  "settings.arrImportTranslate": "Translate into Rego",
  "settings.arrImportTranslationFailed":
    "Translation failed. Your pasted JSON is still available to review or retry.",
  "settings.arrImportResultSummary":
    "{{translated}} translated; {{disabled}} disabled for manual repair.",
  "settings.arrImportDraftName": "Imported Arr custom formats",
  "settings.arrImportDraftDescription": "Imported from Arr custom-format JSON.",
  "settings.arrImportDiagnostics": "Translation notes",
  "settings.arrImportApply": "Use imported draft",
  "settings.arrImportDialogDescription":
    "Import Sonarr or Radarr custom formats as scoring rules.",
  "settings.arrImportTabConnect": "Connect",
  "settings.arrImportTabPaste": "Paste JSON",
  "settings.arrImportBaseUrl": "Base URL",
  "settings.arrImportApiKey": "API key",
  "settings.arrImportStart": "Start import",
  "settings.arrImportStartAnother": "Import again",
  "settings.arrImportRunning": "Importing custom formats…",
  "settings.arrImportRunFailed":
    "The import stopped before it could save any rules.",
  "settings.arrImportCounts":
    "{{total}} custom formats: {{saved}} saved, {{review}} to review, {{skipped}} skipped, {{failed}} failed",
  "settings.arrImportStateSaved": "Saved, disabled",
  "settings.arrImportStateNeedsReview": "Saved, disabled, needs review",
  "settings.arrImportStateSavedFailedTranslation": "Saved without translation",
  "settings.arrImportStateSkipped": "Already exists, skipped",
  "settings.arrImportStatePending": "Pending",
  "settings.arrImportStateFailed": "Not imported",
  "settings.arrImportUnmatchedProfiles":
    "Quality profiles with no Scryer profile of the same name: {{names}}",
  "settings.arrImportDuplicateProfiles":
    "Quality profile names the source repeats with different scores: {{names}}",
  "settings.arrImportDiagnosticAt": "{{message}} ({{location}})",
  "settings.maintainerrImportAction": "Migrate from Maintainerr",
  "settings.maintainerrImportTitle": "Migrate from Maintainerr",
  "settings.maintainerrImportDescription":
    "Scryer reads the rule groups of a running Maintainerr and saves each one as a lifecycle rule.",
  "settings.maintainerrImportBaseUrl": "Maintainerr URL",
  "settings.maintainerrImportStart": "Start import",
  "settings.maintainerrImportStartAnother": "Import again",
  "settings.maintainerrImportRunning": "Importing rule groups…",
  "settings.maintainerrImportRunningCount":
    "Importing rule groups… {{done}} of {{total}}",
  "settings.maintainerrImportRunFailed":
    "The import stopped before every rule group was saved.",
  "settings.maintainerrImportCounts":
    "{{total}} rule group(s): {{saved}} saved, {{untranslated}} saved untranslated, {{skipped}} skipped, {{failed}} not imported",
  "settings.maintainerrImportStateSaved": "Saved, disabled",
  "settings.maintainerrImportStateSavedFailedTranslation":
    "Saved untranslated, disabled",
  "settings.maintainerrImportStateSkipped": "Already exists, skipped",
  "settings.maintainerrImportStatePending": "Pending",
  "settings.maintainerrImportStateFailed": "Not imported",
  "settings.maintainerrImportSeverityError": "Not translated",
  "settings.maintainerrImportSeverityWarning": "Check",
  "settings.maintainerrImportDiagnostic": "{{severity}}: {{message}}",
  "settings.maintainerrImportDiagnosticAtRule":
    "{{severity}}: {{message}} (rule {{rule}})",
  "settings.maintainerrImportCode.groupInvalid":
    "The group's rules, as Maintainerr combines them, can never match.",
  "settings.maintainerrImportCode.groupRulesDisabled":
    "The group does not use rules.",
  "settings.maintainerrImportCode.groupRulesEmpty": "The group has no rules.",
  "settings.maintainerrImportCode.groupRulesTooMany":
    "The group has more rules than one lifecycle rule holds.",
  "settings.maintainerrImportCode.groupMediaTypeUnsupported":
    "The group's media type is not one Scryer acts on.",
  "settings.maintainerrImportCode.ruleInvalid": "A rule is malformed.",
  "settings.maintainerrImportCode.ruleSecondValueMissing":
    "A rule compares against another property that is missing.",
  "settings.maintainerrImportCode.ruleUsernameMissing":
    "A per-user rule names no user.",
  "settings.maintainerrImportCode.applicationUnknown":
    "A rule reads an application Maintainerr does not list, usually one it is not connected to.",
  "settings.maintainerrImportCode.propertyUnknown":
    "A rule reads a property Maintainerr does not list.",
  "settings.maintainerrImportCode.propertyUnmapped":
    "A rule reads a property Scryer has no matching fact for.",
  "settings.maintainerrImportCode.propertyCollectionUnsupported":
    "A rule reads media server collections, playlists or labels.",
  "settings.maintainerrImportCode.propertyLevelUnsupported":
    "A rule reads a property Scryer has only for another media type.",
  "settings.maintainerrImportCode.comparatorUnsupported":
    "A rule's comparison cannot be expressed exactly in Scryer.",
  "settings.maintainerrImportCode.comparatorDateEqualityUnsupported":
    "A rule compares dates for equality, which depends on Maintainerr's time zone.",
  "settings.maintainerrImportCode.comparatorPartialListWidens":
    "A rule reads a list Scryer holds only part of, in a way that could match titles Maintainerr would not.",
  "settings.maintainerrImportCode.comparatorAbsenceWidens":
    "A rule matches a value being absent, which Scryer can lack where Maintainerr has it.",
  "settings.maintainerrImportCode.comparatorDateDriftWidens":
    "A rule compares a date Scryer can record differently from Maintainerr, in a direction that could match titles Maintainerr would not.",
  "settings.maintainerrImportCode.usernameUnknownWidens":
    "A rule names a user no Scryer user is called, and it would match every title with no plays from them.",
  "settings.maintainerrImportCode.scopeAllLibraries":
    "The group applies to one media-server library in Maintainerr; the imported rule applies to every Scryer library.",
  "settings.maintainerrImportCode.customValueInvalid":
    "A rule's value cannot be read the way Maintainerr reads it.",
  "settings.maintainerrImportCode.actionMissing": "The group has no action.",
  "settings.maintainerrImportCode.actionUnsupported":
    "The group's action has no Scryer equivalent for its media type.",
  "settings.maintainerrImportCode.qualityProfileUnresolved":
    "The group's quality profile is not one Sonarr or Radarr lists.",
  "settings.maintainerrImportCode.qualityProfileNotInScryer":
    "No Scryer quality profile has the name of the group's quality profile.",
  "settings.maintainerrImportCode.sourceTooLarge":
    "The translated rule is larger than a lifecycle rule may be.",
  "settings.maintainerrImportCode.sourceInvalid":
    "The translated rule did not pass lifecycle rule validation.",
  "settings.maintainerrImportCode.usernameUnknown":
    "A rule names a user no Scryer user is called, so it matches nothing for that user.",
  "settings.maintainerrImportCode.factApproximate":
    "A rule reads a Scryer fact that differs slightly from Maintainerr's.",
  "settings.maintainerrImportCode.actionApproximate":
    "The group's action maps to Scryer actions that differ slightly from Maintainerr's.",
  "settings.arrImportDiagnosticAtCondition":
    "{{message}} (condition {{number}})",
  "settings.refTitle": "Input Context Reference",
  "settings.refSubtitle":
    "Click to expand the full reference for all fields available to your Rego rules.",
  "settings.refIntro":
    "Every rule receives an input object with five top-level documents. Your Rego code accesses these via input.release, input.profile, input.context, input.builtin_score, and input.file. input.file is null when an indexer result is scored, and is filled whenever the file itself has been analyzed: at the post-download import check, and when a file already in the library is re-scored.",
  "settings.refColField": "Field",
  "settings.refColType": "Type",
  "settings.refColDescription": "Description",
  "settings.refColFunction": "Function",
  "settings.refColReturns": "Returns",
  "settings.refSectionRelease": "— Parsed release metadata",
  "settings.refReleaseRawTitle":
    "Original unparsed release title from the indexer",
  "settings.refReleaseQuality":
    "Detected quality tier, in lower case (e.g. 2160p, 1080p, 720p)",
  "settings.refReleaseSource":
    "Media source as parsed from the name (e.g. WEB-DL, WEBRip, BluRay, HDTV). scryer.normalize_source gives the upper-case form (WEBDL, WEBRIP, BLURAY)",
  "settings.refReleaseVideoCodec": "Video codec (e.g. H.265, H.264, AV1)",
  "settings.refReleaseAudio":
    "Primary audio codec (e.g. DDP, AAC, TRUEHD, DTSMA)",
  "settings.refReleaseAudioCodecs": "All detected audio codecs as an array",
  "settings.refReleaseNormalizedTokens":
    "Ordered, normalized tokens produced by the release parser",
  "settings.refReleaseAudioChannels":
    "Audio channel configuration (e.g. 5.1, 7.1, 2.0)",
  "settings.refReleaseLangsAudio":
    "ISO 639-3 audio language codes (e.g. eng, jpn). Includes the languages the indexer listing reported, frozen when the release was grabbed, and languages Scryer infers: a dual-audio or MULTi marker adds the title's original language (and eng when no language is named), and an unlabeled release adds the original language when the profile requires audio languages. Files that were scanned in, adopted, or imported before listing snapshots were kept contribute only what the name and file show",
  "settings.refReleaseIndexerLanguages":
    "ISO 639-3 audio language codes the indexer listing itself reported, frozen when the release was grabbed. Never inferred from the name or title; empty when the indexer said nothing",
  "settings.refReleaseLangsSub": "ISO 639-3 subtitle language codes",
  "settings.refReleaseIsDualAudio":
    "True when the release name carries a dual-audio marker",
  "settings.refReleaseIsAtmos": "True when Dolby Atmos audio is present",
  "settings.refReleaseIsDV": "True when Dolby Vision metadata is detected",
  "settings.refReleaseHasHdrFallback":
    "True when the release parser detects an HDR fallback layer",
  "settings.refReleaseDetectedHdr": "True when HDR is detected (non-DV)",
  "settings.refReleaseIsRemux": "True for full remux (no transcoding)",
  "settings.refReleaseIsBdDisk": "True for Blu-ray disc source",
  "settings.refReleaseStereoscopy":
    "Presentation claimed by the release name; null means unknown",
  "settings.refSectionStereoscopy": "— Stereoscopic presentation",
  "settings.refStereoPresentation":
    "two_d, three_d, or mixed_2d_3d; these are name claims, not verified stream properties",
  "settings.refStereoLayout":
    "side_by_side, top_bottom, frame_sequential, row_interleaved, column_interleaved, checkerboard, or anaglyph; null when unspecified, conflicting, or mixed",
  "settings.refStereoSampling":
    "half or full for side-by-side or top/bottom; null when unknown",
  "settings.refStereoEncoding":
    "mvc when explicitly corroborated by a 3D marker; null when unknown",
  "settings.refReleaseStereoscopyTokens":
    "Canonical stereo tokens: stereo:two_d, stereo:three_d, stereo:mixed_2d_3d, stereo:has_3d, stereo:layout:<layout>, stereo:sampling:half/full, stereo:encoding:mvc, and stereo:<field>_conflict. Empty means unknown. Raw normalized_tokens retain their original meaning.",
  "settings.refReleaseRevision":
    "Numeric release revision: 0 for original, 1 for PROPER/REPACK/RERIP, 2 for REPACK2, and so on",
  "settings.refReleaseIsProper": "True when the release is tagged as Proper",
  "settings.refReleaseIsRepack": "True when the release is tagged as Repack",
  "settings.refReleaseIsAiEnhanced":
    "True when the parser detected an AI-enhanced encode marker",
  "settings.refReleaseIsHardcodedSubs":
    "True when hardcoded subtitles are detected in the release name",
  "settings.refReleaseIsPasswordProtected":
    "True when the indexer listing flagged the release as password protected. An indexer listing fact frozen when the release was grabbed; null when the indexer did not say, and null for files that were scanned in, adopted, or imported before listing snapshots were kept",
  "settings.refReleaseIsHdr10Plus":
    "True when HDR10+ is detected from the release metadata",
  "settings.refReleaseIsHlg":
    "True when HLG is detected from the release metadata",
  "settings.refReleaseIs10Bit":
    "True when 10-bit video is detected from the release metadata",
  "settings.refReleaseIsUncensored":
    "True when the release is tagged as uncensored",
  "settings.refReleaseIsDubsOnly":
    "True when the release is tagged as dubs-only",
  "settings.refReleaseHasReleaseGroup":
    "True when a non-empty release group was parsed",
  "settings.refReleaseIsObfuscated":
    "True when the release name appears obfuscated",
  "settings.refReleaseIsRetagged":
    "True when the release name appears retagged or reposted",
  "settings.refReleaseStreamingService":
    "Detected streaming service tag, if present",
  "settings.refReleaseEdition":
    "Edition tag such as extended, IMAX, or criterion",
  "settings.refReleaseAnimeVersion":
    "Anime version number such as v2 or v3, when present",
  "settings.refReleaseEpisodeReleaseType":
    "Episode packaging kind such as single_episode, multi_episode, season_pack, or unknown",
  "settings.refReleaseIsSeasonPack":
    "True when the release appears to contain a full or partial season pack",
  "settings.refReleaseIsMultiEpisode":
    "True when the release appears to contain multiple episodes",
  "settings.refReleaseGroup": "Release group or uploader name",
  "settings.refReleaseYear": "Release year",
  "settings.refReleaseParseConf": "Confidence score for the parse (0.0 to 1.0)",
  "settings.refReleaseSizeBytes":
    "File size in bytes (use scryer.size_gib() to convert)",
  "settings.refReleaseAgeDays":
    "Whole days from the indexer's publish time to when the release was grabbed. An indexer listing fact frozen at the grab: the age at grab, which does not move afterwards. A release not yet grabbed is aged now. Null when the publish time is unknown, and null for files that were scanned in, adopted, or imported before listing snapshots were kept",
  "settings.refReleaseThumbsUp":
    "Indexer thumbs-up votes. An indexer listing fact frozen when the release was grabbed; null when the indexer did not report votes, and null for files that were scanned in, adopted, or imported before listing snapshots were kept",
  "settings.refReleaseThumbsDown":
    "Indexer thumbs-down votes. An indexer listing fact frozen when the release was grabbed; null when the indexer did not report votes, and null for files that were scanned in, adopted, or imported before listing snapshots were kept",
  "settings.refReleaseExtra":
    "Indexer-specific listing attributes (flat values and lists of values), readable as input.release.extra.<key>. Indexer listing facts frozen when the release was grabbed; an empty object for files that were scanned in, adopted, or imported before listing snapshots were kept, so every input.release.extra.<key> lookup is undefined (not null) and a comparison such as == null does not match",
  "settings.refReleaseProtocol":
    "Download protocol: usenet, torrent, or http; null when unknown. Frozen from the listing for import and later rescoring. Historical files remain unknown unless their listing retained protocol metadata.",
  "settings.ruleTestListingProtocol": "Download protocol",
  "settings.ruleTestModeLabel": "What to test",
  "settings.ruleTestModeRelease": "Release name",
  "settings.ruleTestModeStoredFile": "Test a stored file",
  "settings.ruleTestStoredFile": "Stored file",
  "settings.ruleTestStoredFileHelp":
    "Scored with the file's own size and the indexer listing facts frozen when it was grabbed.",
  "settings.ruleTestStoredFileSelectTitle": "Select a library title first",
  "settings.ruleTestStoredFileLoading": "Loading files…",
  "settings.ruleTestStoredFilePlaceholder": "Select a file",
  "settings.ruleTestStoredFileNone": "No files for this title or episode",
  "settings.ruleTestStoredFileFilter": "Filter files",
  "settings.ruleTestStoredFileLoadFailed": "Unable to load this title's files.",
  "settings.ruleTestListingFacts": "Listing facts",
  "settings.ruleTestListingFactsHelp":
    "Optional indexer listing facts. Anything left empty is unknown (null) to the rules. The release is aged from its publish time to now.",
  "settings.ruleTestListingPublishedAt": "Published at",
  "settings.ruleTestListingPublishedAtPlaceholder":
    "2024-01-31, 2024-01-31T12:00:00Z, or Wed, 31 Jan 2024 12:00:00 +0000",
  "settings.ruleTestListingThumbsUp": "Thumbs up",
  "settings.ruleTestListingThumbsDown": "Thumbs down",
  "settings.ruleTestListingPasswordProtected": "Password protected",
  "settings.ruleTestListingUnknown": "Unknown",
  "settings.ruleTestListingYes": "Yes",
  "settings.ruleTestListingNo": "No",
  "settings.ruleTestListingIndexerLanguages":
    "Indexer languages (comma-separated)",
  "settings.ruleTestListingExtra": "Extra attributes (JSON object)",
  "settings.ruleTestListingPublishedAtInvalid":
    "Published at must be a date (2024-01-31), an RFC 3339 time with seconds and a zone (2024-01-31T12:00:00Z), or an RFC 2822 date (Wed, 31 Jan 2024 12:00:00 +0000).",
  "settings.ruleTestListingVotesInvalid":
    "Votes must be whole numbers of zero or more.",
  "settings.ruleTestListingExtraInvalid":
    "Extra attributes must be a JSON object.",
  "settings.ruleTestResultRelease": "Scored release",
  "settings.ruleTestResultListingUnknown":
    "Listing facts unknown: this file was scanned in, adopted, or imported before listing snapshots were kept, so every listing fact is null to the rules.",
  "settings.ruleTestResultAgeDays": "Age (days)",
  "settings.ruleTestResultAgeAtGrab": "{{days}} at grab",
  "settings.ruleTestResultCapturedAt": "Captured",
  "settings.refSectionProfile": "— Active quality profile config",
  "settings.refProfileId": "Profile unique identifier",
  "settings.refProfileName": "Profile display name",
  "settings.refProfileMain":
    "Whether this is the title's main quality profile; false for an added quality profile",
  "settings.refProfileQualityTiers": "Ordered list of acceptable quality tiers",
  "settings.refProfileArchivalQuality":
    "Highest quality tier considered archival",
  "settings.refProfileAllowUnknown":
    "Whether unrecognized qualities are accepted",
  "settings.refProfileSourceAllow": "Allowed sources (empty means all allowed)",
  "settings.refProfileSourceBlock": "Blocked sources",
  "settings.refProfileVCodecAllow":
    "Allowed video codecs (empty means all allowed)",
  "settings.refProfileVCodecBlock": "Blocked video codecs",
  "settings.refProfileACodecAllow":
    "Allowed audio codecs (empty means all allowed)",
  "settings.refProfileACodecBlock": "Blocked audio codecs",
  "settings.refProfileAtmosPreferred":
    "Profile prefers Dolby Atmos when available",
  "settings.refProfileDVAllowed": "Dolby Vision releases are accepted",
  "settings.refProfileHdrAllowed": "HDR releases are accepted",
  "settings.refProfilePreferRemux": "Profile prefers full remux releases",
  "settings.refProfileAllowBdDisk": "Blu-ray disc sources are accepted",
  "settings.refProfileAllowUpgrades": "Upgrading existing files is allowed",
  "settings.refProfilePreferDualAudio": "Profile prefers dual-audio releases",
  "settings.refProfileRequiredLangs":
    "Mandatory audio languages (ISO 639-3 codes)",
  "settings.refProfileScoringPersona":
    "Resolved persona: balanced, audiophile, efficient, or compatible",
  "settings.refProfileScoringOverrides":
    "Explicit profile choices; null leaves the persona default unchanged",
  "settings.refSectionScoringOverrides": "— Scoring overrides",
  "settings.refOverrideX265":
    "Allow non-4K HEVC; null inherits the persona default",
  "settings.refOverrideDolbyVision":
    "Reject Dolby Vision without fallback; null inherits the persona default",
  "settings.refOverrideCompact":
    "Prefer compact encodes; null inherits the persona default",
  "settings.refOverrideLossless":
    "Prefer lossless audio; null inherits the persona default",
  "settings.refOverrideUpscaled":
    "Penalize upscaled releases; null inherits the persona default",
  "settings.refCtxCoverageTotalRuntime":
    "Combined runtime in minutes for the release's coverage, when known",
  "settings.refCtxCoverageMemberRuntime":
    "One covered member's runtime in minutes, when known",
  "settings.refCtxCoverageMemberCount": "Number of covered members, when known",
  "settings.refSectionContext": "— Title and search context",
  "settings.refCtxTitleId":
    "Internal Scryer title id when a concrete title is already known",
  "settings.refCtxLibraryName":
    "Resolved library name when evaluation is scoped to a specific library",
  "settings.refCtxMediaType":
    "Media facet being evaluated, typically movie, series, or anime",
  "settings.refCtxCategory":
    "Category hint used for scoring and rule evaluation",
  "settings.refCtxOriginalLanguage":
    "Normalized original title language, when metadata provides one",
  "settings.refCtxOriginalCountry":
    "Normalized original title country, when metadata provides one",
  "settings.refCtxInferredOriginalAudioLanguage":
    "Normalized original audio language inferred for unlabeled releases",
  "settings.refCtxTags":
    "User-defined tags on the title, lowercase, from the tag registry an administrator maintains in Settings; reserved scryer: settings entries are excluded",
  "settings.refCtxHasExisting":
    "True when a file already fills this slot. Only set at the post-download import check; always false when an indexer result is scored",
  "settings.refCtxExistingScore":
    "Full score of the file already in the slot, rules included. Only set at the post-download import check; null otherwise",
  "settings.refCtxSearchMode":
    "Where the score is used: canonical (search, grab and library scoring) or post_download (the import check on the downloaded file)",
  "settings.refCtxRuntimeMin":
    "Runtime in minutes of what is being scored; summed across episodes for a multi-episode or season release",
  "settings.refCtxIsAnime": "True when the title is categorized as anime",
  "settings.refCtxIsFiller": "True when the episode is marked as filler",
  "settings.refSectionBuiltinScore": "— Built-in scoring engine results",
  "settings.refBuiltinTotal":
    "Total score from the built-in scoring engine. When baseline rules exist, later rules see the baseline subtotal here instead, and a baseline rule itself sees 0",
  "settings.refBuiltinBlocked": "True when built-in rules blocked this release",
  "settings.refBuiltinCodes":
    "List of scoring codes that were applied (e.g. quality_resolution_1080p). When baseline rules exist, their codes are included",
  "settings.refSectionFile":
    "— Analyzed file metadata (null when an indexer result is scored)",
  "settings.refFileVideoCodec": "Verified video codec from media analysis",
  "settings.refFileVideoWidth": "Verified video width in pixels",
  "settings.refFileVideoHeight": "Verified video height in pixels",
  "settings.refFileVideoBitrateKbps": "Verified video bitrate in kbps",
  "settings.refFileVideoBitDepth": "Verified video bit depth",
  "settings.refFileVideoHdrFormat":
    "Verified HDR format such as Dolby Vision, HDR10, HDR10+, or HLG",
  "settings.refFileDoviProfile": "Dolby Vision profile number when present",
  "settings.refFileDoviBlCompatId":
    "Dolby Vision base-layer compatibility id when present",
  "settings.refFileVideoFrameRate":
    "Verified frame rate string from media analysis",
  "settings.refFileVideoProfile":
    "Verified codec profile such as Main 10 or High",
  "settings.refFileAudioCodec": "Primary verified audio codec",
  "settings.refFileAudioProfile":
    "Primary verified audio profile or extension label, such as LC, Dolby TrueHD + Dolby Atmos, or DTS-HD MA + DTS:X IMAX",
  "settings.refFileAudioChannels": "Primary verified audio channel count",
  "settings.refFileAudioBitrateKbps": "Primary verified audio bitrate in kbps",
  "settings.refFileAudioLanguages":
    "All detected audio languages from the actual file",
  "settings.refFileAudioStreams":
    "Per-audio-stream details; see input.file.audio_streams[] below",
  "settings.refFileSubtitleLanguages":
    "All detected subtitle languages from the actual file",
  "settings.refFileSubtitleCodecs":
    "All detected subtitle codecs from the actual file",
  "settings.refFileSubtitleStreams":
    "Per-subtitle-stream details; see input.file.subtitle_streams[] below",
  "settings.refFileHasMultiAudio":
    "True when multiple audio streams are present in the actual file",
  "settings.refFileDurationSeconds": "Verified runtime in seconds",
  "settings.refFileNumChapters":
    "Verified chapter count when the container exposes chapters",
  "settings.refFileContainerFormat":
    "Verified container format such as matroska or mp4",
  "settings.refSectionAudioStreams": "— Nested audio stream entries",
  "settings.refAudioStreamCodec": "Per-stream audio codec",
  "settings.refAudioStreamProfile":
    "Per-stream verified audio profile or extension label",
  "settings.refAudioStreamChannels": "Per-stream channel count",
  "settings.refAudioStreamLanguage": "Per-stream language code",
  "settings.refAudioStreamName": "Per-stream audio track title, if available",
  "settings.refAudioStreamBitrateKbps": "Per-stream bitrate in kbps",
  "settings.refSectionSubtitleStreams": "— Nested subtitle stream entries",
  "settings.refSubtitleStreamCodec": "Per-stream subtitle codec",
  "settings.refSubtitleStreamLanguage": "Per-stream language code",
  "settings.refSubtitleStreamName":
    "Per-stream subtitle track title, if available",
  "settings.refSubtitleStreamForced":
    "True when the subtitle stream is marked forced",
  "settings.refSubtitleStreamDefault":
    "True when the subtitle stream is marked default",
  "settings.refSectionBuiltins": "Custom Scryer Functions",
  "settings.refBuiltinsIntro":
    "These helper functions are available in your Rego rules in addition to the core Rego builtins, regex and time. Other OPA builtin groups, such as encoding, glob, semver, net and http, are not available.",
  "settings.refFnBlockScore":
    "Returns -10000 as a penalty that other scores can offset",
  "settings.refFnSizeGib":
    "Converts bytes to GiB (e.g. scryer.size_gib(input.release.size_bytes) > 50)",
  "settings.refFnLangMatches":
    'Matches ISO 639-3 codes with aliases (e.g. scryer.lang_matches("jpn", "ja") is true)',
  "settings.refFnNormalizeSource":
    'Normalizes source names (e.g. "webdl" becomes "WEB-DL")',
  "settings.refFnNormalizeCodec":
    'Normalizes codec names (e.g. "h264" becomes "H.264")',
  "settings.refSectionSandbox": "Sandbox & Restrictions",
  "settings.refSandboxIntro":
    "All user rules run inside a sandboxed Rego evaluator with the following restrictions:",
  "settings.refSandboxNoIO":
    "No network or filesystem access — rules cannot make HTTP requests, read files, or perform any I/O. Standard OPA builtins like http.send are not available.",
  "settings.refSandboxPkgIsolation":
    "Package isolation — each rule is automatically namespaced to its own package and cannot modify another rule. A rule that is not a baseline rule can read another rule's output through data.scryer.rules.user.<id>.",
  "settings.refSandboxReadOnly":
    "Read-only input — rules can only read the input document. They cannot modify application state or persist data between evaluations.",
  "settings.refSandboxOutputRestricted":
    "Output restricted to score_entry — only the score_entry map is extracted from each rule. Any other definitions or assignments are ignored.",
  "settings.refSandboxIntegerOnly":
    "Integer-only score deltas — values in score_entry must be integers within i32 range. Floats are rejected during validation (use round() or ceil() to convert).",
  "settings.refSandboxValidation":
    "Pre-save validation — rules are compiled and dry-run tested against synthetic input before they can be saved. Invalid rules are rejected.",
  "settings.refSandboxErrorIsolation":
    "Error isolation — if one rule fails at runtime, all other rules continue to evaluate normally. While scoring, a failure is logged and the rule contributes 0. At the post-download import check, a failure in your rule holds the import for review.",
  "settings.refSectionOutput": "Rule Output Format",
  "settings.refOutputIntro":
    "Rules must define a score_entry rule that returns a map of string keys (score codes) to integer values (point deltas). Positive values boost the release, negative values penalize it, and scryer.block_score() contributes a recoverable -10000 penalty. Eligibility is decided after all contributions; mandatory profile requirements remain blocking. File-based rules naturally no-op pre-download because input.file is null until post-download evaluation.",
  "settings.subtitles": "Subtitles",
  "settings.overlays.title": "Overlays",
  "settings.overlays.navTemplates": "Library templates",
  "settings.overlays.navCollections": "Lists & collections",
  "settings.overlays.navSync": "Sync settings",
  "settings.overlays.loadError": "Overlay settings could not be loaded.",
  "settings.overlays.saveError": "The change could not be saved.",
  "settings.overlays.revertError": "Posters could not be reverted.",
  "settings.overlays.validateError": "The template could not be checked.",
  "settings.overlays.statusTitle": "Status",
  "settings.overlays.counts":
    "{{rendered}} of {{total}} posters in enabled libraries carry overlays.",
  "settings.overlays.failedCount": "{{count}} failed to render.",
  "settings.overlays.noArtworkCount":
    "{{count}} have no poster artwork to draw on yet.",
  "settings.overlays.rebuild": "Rebuild now",
  "settings.overlays.rebuildQueued":
    "Overlay rebuild started. Unchanged posters are skipped.",
  "settings.overlays.passRunning":
    "Rebuilding: {{processed}} of {{total}} titles checked, {{rendered}} re-rendered.",
  "settings.overlays.passQueued": "Rebuild queued.",
  "settings.overlays.pushTitle": "Media servers",
  "settings.overlays.pushHelp":
    "A poster you change on the server is left alone. Turning a server off puts back each poster without its overlay.",
  "settings.overlays.pushFor": "Push posters to {{server}}",
  "settings.overlays.pushOn": "Posters will be pushed to {{server}}.",
  "settings.overlays.pushOff":
    "Posters without their overlay will be put back in {{server}}.",
  "settings.overlays.pushCounts": "{{count}} current",
  "settings.overlays.pushChangedCount":
    "{{count}} changed there and left alone",
  "settings.overlays.pushFailedCount": "{{count}} failed",
  "settings.overlays.pushItemSeasons": "Season posters:",
  "settings.overlays.pushItemEpisodes": "Episode title cards:",
  "settings.overlays.pushItemBadged": "{{count}} showing Scryer artwork",
  "settings.overlays.pushItemUnsupported":
    "{{count}} not supported by the server",
  "settings.overlays.pushItemSkipped": "{{count}} skipped",
  "settings.overlays.pushUnavailable":
    "Not reachable: the connection is off or has no credential.",
  "settings.overlays.pushSilo": "Silo",
  "settings.overlays.pushNoServers":
    "No media server connections yet. Add one under Media Servers.",
  "settings.overlays.pushLoadError": "Could not load media servers.",
  "settings.overlays.refusal.unavailable":
    "Overlays are not available on this server.",
  "settings.overlays.refusal.reconcileIntervalTooShort":
    "The full check must be at least 15 minutes apart.",
  "settings.overlays.refusal.templateNameEmpty": "Give the template a name.",
  "settings.overlays.refusal.previewFacetUnknown":
    "Preview posters come from movie, series or anime libraries.",
  "settings.overlays.refusal.pushProviderUnsupported":
    "Posters cannot be pushed to this kind of server.",
  "settings.overlays.refusal.pushFormatUnsupported":
    "The server does not take posters in this image format.",
  "settings.overlays.refusal.pushImageTooLarge":
    "The poster stayed too large to push after downscaling.",
  "settings.overlays.refusal.plexCollectionsUnavailable":
    "Plex collections are not available on this server.",
  "settings.overlays.refusal.collectionListNotPublic":
    "Only public lists can be shown in Plex as collections.",
  "settings.overlays.refusal.collectionNotShown":
    "Show this list in Plex as a collection first.",
  "settings.overlays.refusal.collectionProviderNotShown":
    "None of this provider's lists are shown in Plex.",
  "settings.overlays.refusal.collectionColourInvalid":
    "Use a colour written as #rrggbb.",
  "settings.overlays.refusal.collectionTextTooLong":
    "The label may be at most 60 characters.",
  "settings.overlays.refusal.collectionLogoTooLarge":
    "The logo may be at most 2 MB.",
  "settings.overlays.refusal.collectionLogoUnsupported":
    "Logos may be PNG, JPEG or WebP images.",
  "settings.overlays.refusal.collectionLogoSourceUnknown":
    "The logo must come from the provider, an upload, or be left off.",
  "settings.overlays.refusal.episodeFacetUnsupported":
    "Episode overlays are only for series and anime libraries.",
  "settings.overlays.refusal.episodeStillFetchFailed":
    "The episode still could not be fetched. It is tried again later.",
  "settings.overlays.revertAll": "Revert all to originals",
  "settings.overlays.revertConfirmTitle": "Revert every poster?",
  "settings.overlays.revertConfirm":
    "Overlays are turned off in every library and every poster is served from its original again. Rendered overlays are removed; originals are kept.",
  "settings.overlays.reverted":
    "{{count}} posters reverted to their originals.",
  "settings.overlays.librariesTitle": "Libraries",
  "settings.overlays.library": "Library",
  "settings.overlays.template": "Template",
  "settings.overlays.enabled": "Enabled",
  "settings.overlays.enableFor": "Poster overlays for {{library}}",
  "settings.overlays.episodes": "Episodes",
  "settings.overlays.episodesFor": "Episode overlays for {{library}}",
  "settings.overlays.enablePostersTitle": "Turn on poster overlays?",
  "settings.overlays.enablePostersConfirm":
    "Scryer stores a rendered poster for every title in {{library}} in its data folder. Make sure there is room for it.",
  "settings.overlays.enableEpisodesTitle": "Turn on episode overlays?",
  "settings.overlays.enableEpisodesConfirm":
    "Scryer stores its own image for every episode with a file in {{library}} in its data folder, which can take a lot of disk space. Scryer replaces the media server's episode images with its own copy of the upstream episode still. Turning this off later puts back the plain still, not a custom title card that was there before.",
  "settings.overlays.diskEstimatePosters":
    "Estimated disk space: {{size}} for {{count}} titles.",
  "settings.overlays.diskEstimateEpisodes":
    "Estimated disk space: {{size}} for {{count}} episodes with a file.",
  "settings.overlays.diskEstimateLoading": "Estimating disk space…",
  "settings.overlays.diskEstimateError":
    "The disk space could not be estimated.",
  "settings.overlays.episodeStillsTitle": "Episode stills",
  "settings.overlays.episodeStillsFailed":
    "Failed to fetch: {{count}}. Most often: {{reason}}",
  "settings.overlays.episodeStillsNoFailures": "No failed fetches.",
  "settings.overlays.episodeStillsCount": "Count episodes",
  "settings.overlays.episodeStillsCounting": "Counting…",
  "settings.overlays.episodeStillsCounts":
    "Episodes with a file: {{withFile}}. Stills kept: {{ready}}. Waiting: {{pending}}.",
  "settings.overlays.episodeStillsLoadError":
    "Episode still progress could not be loaded.",
  "settings.overlays.episodeStillsCountError":
    "The episodes could not be counted.",
  "settings.overlays.turnOn": "Turn on",
  "settings.overlays.countdownTitle": "Deletion countdown",
  "settings.overlays.templateCountdownHelp":
    "Shown on titles a lifecycle rule is about to delete, unless the template shows a lifecycle field.",
  "settings.overlays.countdownStyle.cornerRibbon": "Corner ribbon, top right",
  "settings.overlays.countdownStyle.cornerRibbonLeft":
    "Corner ribbon, top left",
  "settings.overlays.countdownStyle.flag": "Flag",
  "settings.overlays.countdownStyle.bookmark": "Bookmark",
  "settings.overlays.countdownStyle.badge": "Badge",
  "settings.overlays.episodeCountdownStyle.band": "Band along the bottom",
  "settings.overlays.episodeCountdownStyle.cornerRibbonLeft":
    "Corner ribbon, bottom left",
  "settings.overlays.renderingTitle": "Rendering",
  "settings.overlays.reconcileHours": "Safety-net check (hours)",
  "settings.overlays.reconcileHelp":
    "Checks run only overnight, between 3 and 9 AM.",
  "settings.overlays.settingsSaved": "Overlay settings saved.",
  "settings.overlays.settingsInvalid": "Enter a number for both settings.",
  "settings.overlays.templatesTitle": "Templates",
  "settings.overlays.newTemplate": "New template",
  "settings.overlays.templateName": "Name",
  "settings.overlays.templateNameRequired": "Give the template a name.",
  "settings.overlays.templateSvg": "SVG",
  "settings.overlays.templateFormatVersion":
    "Template format version {{version}}",
  "settings.overlays.templateFieldsTitle": "Fields",
  "settings.overlays.validate": "Check template",
  "settings.overlays.addBadge": "Add badge",
  "settings.overlays.badges": "Badges",
  "settings.overlays.noBadges": "No badges yet. Add one above.",
  "settings.overlays.removeBadge": "Remove badge",
  "settings.overlays.badgeKindResolution": "Resolution",
  "settings.overlays.badgeKindHdr": "HDR",
  "settings.overlays.badgeKindAudio": "Audio",
  "settings.overlays.badgeKindEdition": "Edition",
  "settings.overlays.badgeKindStatus": "Series status",
  "settings.overlays.badgeKindRatings": "Ratings",
  "settings.overlays.ratingSources": "Sources",
  "settings.overlays.ratingSourcesNone": "Choose sources",
  "settings.overlays.ratingsHelp":
    "Tiles for sources a title has no score from are left out and the rest close up.",
  "settings.overlays.ratingLayout": "Logo",
  "settings.overlays.ratingLayoutAbove": "Above the score",
  "settings.overlays.ratingLayoutBeside": "Beside the score",
  "settings.overlays.stackDirection": "Stack",
  "settings.overlays.stackDown": "Downwards",
  "settings.overlays.stackUp": "Upwards",
  "settings.overlays.stackRight": "To the right",
  "settings.overlays.stackLeft": "To the left",
  "settings.overlays.stackGap": "Gap",
  "settings.overlays.textFit": "Text fit",
  "settings.overlays.textFitOff": "Fixed size",
  "settings.overlays.textFitShrink": "Shrink to fit",
  "settings.overlays.textFitWrap": "Wrap, up to {{lines}} lines",
  "settings.overlays.formatLogos": "Show format logos",
  "settings.overlays.badgeKindCodec": "Video codec",
  "settings.overlays.badgeKindSource": "Source",
  "settings.overlays.badgeKindCountdown": "Deletion countdown",
  "settings.overlays.countdownToday": "Leaving today",
  "settings.overlays.countdownTomorrow": "Leaving tomorrow",
  "settings.overlays.countdownInDays": "Leaving in {{count}} days",
  "settings.overlays.previewOn": "Preview on a poster from",
  "settings.overlays.previewOnEpisodes": "Preview on an episode from",
  "settings.overlays.previewEpisodePlaceholder":
    "Shown on a placeholder. No episode image from your library is stored yet.",
  "settings.overlays.episodeTemplatesTitle": "Episode templates",
  "settings.overlays.defaultTemplateBadge": "Default",
  "settings.overlays.newEpisodeTemplate": "New episode template",
  "settings.overlays.episodeTemplate": "Episode template",
  "settings.overlays.episodeTemplateFor": "Episode template for {{library}}",
  "settings.overlays.duplicateTemplate": "Duplicate",
  "settings.overlays.templateCopyName": "{{name}} (copy)",
  "settings.overlays.deleteEpisodeTemplateConfirm":
    'Libraries using "{{name}}" switch to the default episode template and their episode images are redrawn.',
  "settings.overlays.refusal.templateShapeMismatch":
    "This template is for a different image shape. Use a poster template for posters and an episode template for episodes.",
  "settings.overlays.refusal.templateDefaultUndeletable":
    "A default template cannot be deleted. Edit it or start it again instead.",
  "settings.overlays.refusal.libraryNotFound": "This library no longer exists.",
  "settings.overlays.refusal.templateNotFound":
    "This template no longer exists.",
  "settings.overlays.refusal.pushConnectionNotFound":
    "This media server connection no longer exists.",
  "settings.overlays.refusal.collectionListNotFound":
    "This list no longer exists.",
  "settings.overlays.previewOnMovies": "Movies",
  "settings.overlays.previewOnSeries": "Series",
  "settings.overlays.previewOnAnime": "Anime",
  "settings.overlays.previewShuffle": "Shuffle",
  "settings.overlays.previewLibraryPosterTitle":
    "Shown on {{title}} from your library.",
  "settings.overlays.previewCatalogPosterTitle":
    "Shown over the small library poster of {{title}}; the real render uses the full-size poster.",
  "settings.overlays.badgeKindCustom": "Text",
  "settings.overlays.badgeText": "Text",
  "settings.overlays.badgeTextHelp":
    "Fixed text and field placeholders, for example {{example}}.",
  "settings.overlays.showWhen": "Show when",
  "settings.overlays.hideWhen": "Hide when",
  "settings.overlays.conditionHelp":
    "The badge shows for the values ticked under Show when, except those ticked under Hide when.",
  "settings.overlays.conditionTextOnly":
    "These conditions use syntax the dropdowns cannot show, so they are edited as text: a field (it has a value), field=a|b, or field!=a|b, with ; between clauses.",
  "settings.overlays.conditionField": "Show for",
  "settings.overlays.conditionFieldNone": "Always (no condition)",
  "settings.overlays.conditionAll": "All",
  "settings.overlays.conditionNever": "Never",
  "settings.overlays.editionValuesHelp":
    "Edition names, separated by commas, for example Director's Cut, Extended. Leave Show when empty to show for every edition. Hide wins.",
  "settings.overlays.positionX": "X",
  "settings.overlays.positionY": "Y",
  "settings.overlays.width": "Width",
  "settings.overlays.height": "Height",
  "settings.overlays.fontSize": "Font size",
  "settings.overlays.letterSpacing": "Letter spacing",
  "settings.overlays.cornerRadius": "Corner radius",
  "settings.overlays.backgroundOpacity": "Background opacity (%)",
  "settings.overlays.textColor": "Text color",
  "settings.overlays.backgroundColor": "Background color",
  "settings.overlays.textAlign": "Text alignment",
  "settings.overlays.alignLeft": "Left",
  "settings.overlays.alignCenter": "Center",
  "settings.overlays.alignRight": "Right",
  "settings.overlays.editAsSvg": "Edit as SVG",
  "settings.overlays.unsupportedTemplate":
    "This template uses SVG the visual editor cannot show, so it can only be edited as SVG below.",
  "settings.overlays.resetToShipped": "Start again from the shipped default",
  "settings.overlays.preview": "Preview",
  "settings.overlays.previewRendering": "Rendering preview",
  "settings.overlays.previewLibraryPoster":
    "Shown on a poster from your library.",
  "settings.overlays.previewPlaceholder":
    "Shown on a placeholder: no rendered poster from this kind of library yet.",
  "settings.overlays.previewError": "The preview could not be rendered.",
  "settings.overlays.sampleTitle": "Preview values",
  "settings.overlays.sampleChannels": "Channels",
  "settings.overlays.sampleNone": "None",
  "settings.overlays.sampleShowCountdown": "Show deletion countdown",
  "settings.overlays.sampleEditionDefault": "Director's Cut",
  "settings.overlays.templateValid": "The template is valid.",
  "settings.overlays.deleteTemplateTitle": "Delete template?",
  "settings.overlays.deleteTemplateConfirm":
    'Libraries using "{{name}}" switch to the default poster template and their posters are rebuilt.',
  "settings.subtitlesDescription":
    "Configure subtitle languages, matching thresholds, sync behavior, and provider connections.",
  "settings.existingSubtitleProviders": "Configured subtitle providers",
  "settings.subtitleProviderType": "Provider",
  "settings.subtitleProviderStatus": "Status",
  "settings.subtitleProviderFacets": "Content types",
  "settings.subtitleProviderFacetsHelp":
    "Scryer only searches this provider for the selected content types. Plugin recommendations seed these defaults, but do not restrict your choices.",
  "settings.subtitleProviderEmpty": "No subtitle providers configured yet.",
  "settings.subtitleProviderCreate": "Add subtitle provider",
  "settings.subtitleProviderCreateNew": "Create new subtitle provider",
  "settings.subtitleProviderEdit": "Edit subtitle provider",
  "settings.subtitleProviderConfirmDiscardTitle":
    "Discard current subtitle provider edits?",
  "settings.subtitleProviderConfirmDiscardDescription":
    "Your current subtitle provider edits will be lost.",
  "settings.subtitleProviderNamePlaceholder": "OpenSubtitles",
  "settings.subtitleProviderCreated": "Subtitle provider created.",
  "settings.subtitleProviderUpdated": "Subtitle provider updated.",
  "settings.subtitleProviderDeleted": "{{name}} deleted.",
  "settings.subtitleProviderNoActivity": "No activity yet",
  "settings.subtitleProviderDisabledUntil": "Disabled until {{time}}",
  "settings.subtitleProviderLastError": "Last error {{time}}",
  "settings.subtitleProviderUnknownType":
    "This provider type is installed but its field schema is not available yet.",
  "settings.subtitleProviderSecretStored": "Stored value kept unless replaced",
  "settings.sub.languages": "Subtitle Languages",
  "settings.sub.languagePickerAriaLabel": "Select subtitle languages",
  "settings.sub.languagePickerSelect": "Select languages...",
  "settings.sub.languagePickerSearch": "Search languages...",
  "settings.sub.languagePickerEmpty": "No languages found",
  "settings.sub.languagePickerRemove": "Remove {{language}}",
  "settings.sub.hiPreference": "Hearing Impaired",
  "settings.sub.forcedOnly": "Forced subtitles only",
  "settings.sub.minScoreSeries": "Minimum match percent for series",
  "settings.sub.minScoreMovie": "Minimum match percent for movies",
  "settings.sub.minScoreHelp":
    "Subtitles below this match percentage are skipped. Series needs a higher threshold because episode-level matching must be exact.",
  "settings.sub.searchInterval": "Search interval (hours)",
  "settings.sub.autoDownload": "Auto-download on import",
  "settings.sub.excludeAi": "Exclude AI-translated subtitles",
  "settings.sub.excludeMachine": "Exclude machine-translated subtitles",
  "settings.sub.hiExclude": "Exclude hearing impaired",
  "settings.sub.hiAccept": "Accept hearing impaired",
  "settings.sub.hiRequire": "Require hearing impaired",
  "settings.sub.forcedRow": "Forced",
  "settings.sub.addForcedRow": "Also want forced",
  "settings.sub.addFullRow": "Also want full",
  "settings.sub.profilesTitle": "Language profiles",
  "settings.sub.profilesDescription":
    "Which subtitle languages each library wants. Libraries without a profile use the default.",
  "settings.sub.profileNew": "New profile",
  "settings.sub.profileEdit": "Edit profile",
  "settings.sub.profileDefaultBadge": "Default",
  "settings.sub.profileNoLanguages": "No languages",
  "settings.sub.libraryProfiles": "Library profiles",
  "settings.sub.libraryProfileLabel": "Profile for {{library}}",
  "settings.sub.profileAudioCondition": "Audio condition",
  "settings.sub.profileAudioAny": "Always",
  "settings.sub.profileAudioSkip": "Skip when the audio is in this language",
  "settings.sub.profileAudioOnly": "Only when the audio is in this language",
  "settings.sub.profileCutoff": "Cutoff",
  "settings.sub.profileCutoffHelp": "Stop searching once this is found.",
  "settings.sub.profileCutoffNone": "Want every language",
  "settings.sub.profileCutoffAny": "Any one language",
  "settings.sub.profileSaved": "Saved profile {{name}}.",
  "settings.sub.profileDeleted": "Deleted profile {{name}}.",
  "settings.sub.profileDeleteConfirm": "Delete the subtitle profile {{name}}?",
  "settings.sub.libraryProfileSaved":
    "Updated the subtitle profile for {{library}}.",
  "settings.sub.removeLanguageRow": "Remove this row",
  "settings.sub.countImageSubtitles": "Count embedded image subtitles",
  "settings.sub.countImageSubtitlesHelp":
    "PGS and VobSub tracks inside the video count as that language. Turn this off to download a text subtitle anyway. Commentary tracks never count.",
  "settings.sub.syncEnabled": "Auto-correct subtitle timing",
  "settings.sub.syncEnabledHelp":
    "Uses audio analysis to fix timing drift in downloaded subtitles.",
  "settings.sub.syncThresholdSeries":
    "Auto-correct at or below this percent (series)",
  "settings.sub.syncThresholdMovie":
    "Auto-correct at or below this percent (movies)",
  "settings.sub.syncThresholdHelp":
    "Low-scoring subtitles are more likely to have timing issues. Subtitles above this match percentage are assumed to be well-timed.",
  "settings.sub.syncMaxOffset": "Maximum correction (seconds)",
  "settings.sub.syncMaxOffsetHelp":
    "Skip timing changes larger than this value to avoid damaging a subtitle that is probably already close enough.",
  "settings.sub.syncPluginRequiredTitle": "Enhanced subtitle sync required",
  "settings.sub.syncPluginRequiredDescription":
    "Install {{plugin}} to unlock automatic timing correction settings.",
  "settings.sub.syncPluginLoadingCatalog": "Checking plugin catalog...",
  "settings.sub.syncPluginInstall": "Install plugin",
  "settings.sub.syncPluginInstalling": "Installing...",
  "settings.sub.syncPluginUnavailable":
    "Enhanced Subtitle Sync is not available from the plugin catalog.",
  "settings.sub.syncPluginBlocked":
    "Enhanced Subtitle Sync cannot be installed: {{reason}}",
  "settings.sub.syncPluginDisabled":
    "Enhanced Subtitle Sync is installed but disabled. Enable it in Plugins to use timing correction.",
  "settings.sub.syncPluginInstalled": "{{plugin}} installed",
  "settings.sub.syncPluginLoadFailed": "Could not load the plugin catalog.",
  "settings.sub.syncPluginInstallFailed":
    "Could not install {{plugin}}: {{error}}",
  "settings.postProcessing": "Post-Processing",
  "settings.pp.title": "Post-Processing Scripts",
  "settings.pp.description":
    "Scripts run automatically after media is imported. Blocking scripts execute in priority order. Fire-and-forget scripts run in parallel without delaying the import pipeline.",
  "settings.pp.noScripts": "No post-processing scripts configured.",
  "settings.pp.name": "Script Name",
  "settings.pp.namePlaceholder": "e.g. Notify Plex",
  "settings.pp.descriptionLabel": "Description",
  "settings.pp.descriptionPlaceholder": "What does this script do?",
  "settings.pp.scriptType": "Script Type",
  "settings.pp.filePath": "File Path",
  "settings.pp.filePathHelp":
    "Absolute path to an executable script on the server. Arguments, redirection, and shell expansion are not applied.",
  "settings.pp.blocking": "Blocking",
  "settings.pp.fireAndForget": "Fire & Forget",
  "settings.pp.executionMode": "Execution Mode",
  "settings.pp.timeout": "Timeout (seconds)",
  "settings.pp.timeoutLabel": "Timeout",
  "settings.pp.priority": "Priority",
  "settings.pp.priorityHelp": "Lower number runs first.",
  "settings.pp.facets": "Applies To",
  "settings.pp.debug": "Capture script output",
  "settings.pp.runHistory": "Run History",
  "settings.pp.noRuns": "No executions yet.",
  "settings.pp.outputNotCaptured":
    "Output not captured. Enable debug mode on this script to see output.",
  "settings.pp.envHeading": "Environment Variables",
  "settings.pp.envDescription":
    "Scripts receive a JSON payload in SCRYER_METADATA, plus the convenience variables shown below. Values may be null when Scryer does not have them.",
  "settings.pp.created": "Script created.",
  "settings.pp.updated": "Script updated.",
  "settings.pp.deleted": "Script deleted.",
  "settings.pp.toggled": "Script {{state}}.",
  "settings.pp.createNewScript": "Create new script",
  "settings.pp.confirmDiscardTitle":
    "Discard current post-processing script edits?",
  "settings.pp.confirmDiscardDescription":
    "Your current post-processing script edits will be lost.",
  "settings.pp.inlineShellConfirmTitle": "Allow inline shell script?",
  "settings.pp.inlineShellConfirmDescription":
    "Inline post-processing scripts run through the server shell after imports. Only save scripts you have reviewed and trust.",
  "settings.pp.inlineShellConfirm": "Allow inline shell",
  "settings.plugins": "Plugins",
  "settings.scripts": "Scripts",
  "settings.pluginRuntimeMemoryEstimate":
    "Estimated plugin runtime memory usage",
  "settings.pluginsRefresh": "Refresh Catalog",
  "settings.pluginAutoUpdateEnabled": "Auto update plugin patches",
  "settings.pluginAutoUpdateEnabledHelp":
    "When enabled, the scheduled Plugin Catalog Refresh (or running that job manually) updates official plugins to their latest patch version, e.g. 1.0.1 → 1.0.2, and installs optimized builds of the installed version when one is available. Minor and major versions stay operator-owned.",
  "settings.pluginsUpdateAll": "Update All",
  "settings.pluginsUpdatingAll": "Updating All…",
  "settings.host": "Host",
  "settings.port": "Port",
  "settings.baseUrl": "Base URL",
  "settings.externalUrl": "External URL",
  "settings.externalUrlHint":
    "Browser-facing URL used for Jellyfin or Emby playback links.",
  "label.watchIn": "Watch in",
  "settings.pluginsInstalled": "Installed",
  "settings.pluginsAvailable": "Available",
  "settings.pluginsNoInstalled": "No plugins installed.",
  "settings.pluginsNoAvailable": "No plugins match the current filter.",
  "settings.pluginsNoPlugins":
    "No plugins found. Refresh the catalog to check for available plugins.",
  "settings.pluginAllCategories": "All Categories",
  "settings.pluginCategoryIndexer": "Indexer",
  "settings.pluginCategoryUsenetIndexer": "Usenet Indexer",
  "settings.pluginCategoryTorrentIndexer": "Torrent Indexer",
  "settings.pluginCategoryDownloadClient": "Download Client",
  "settings.pluginCategoryArchiveExtractor": "Archive Extraction",
  "settings.pluginCategoryNotification": "Notification",
  "settings.pluginCategorySubtitleProvider": "Subtitle Provider",
  "settings.pluginOfficialOnly": "Official only",
  "settings.pluginInstall": "Install",
  "settings.pluginInstalling": "Installing…",
  "settings.pluginInstallDownloading": "Downloading",
  "settings.pluginInstallVerifying": "Verifying",
  "settings.pluginInstallInstalling": "Installing",
  "settings.pluginUninstall": "Uninstall",
  "settings.pluginRevertToBundled": "Revert to bundled",
  "settings.pluginRevert": "Revert",
  "settings.pluginUninstallWarning":
    "Uninstalling this plugin permanently deletes all of its settings. To keep your settings, disable the plugin instead.",
  "settings.pluginRevertToBundledWarning":
    "This removes the downloaded override for '{{name}}' and reverts to the bundled built-in plugin.",
  "settings.pluginBuiltin": "Built-in",
  "settings.pluginInstalled": "Installed",
  "settings.pluginOfficial": "Official",
  "settings.pluginVerifiedCommunity": "Verified Community",
  "settings.pluginUnverified": "Unverified",
  "settings.pluginBeta": "Beta",
  "settings.pluginDeprecated": "Deprecated",
  "settings.pluginBlocked": "Blocked",
  "settings.pluginBlockedNotRunning": "Not running",
  "settings.pluginSource": "Source",
  "settings.pluginDocs": "Docs",
  "settings.pluginInstallManually": "Install Manually",
  "settings.pluginManualUploadTitle": "Local file upload",
  "settings.pluginManualUploadHelp":
    "Upload a local plugin build for fast iteration. Scryer accepts raw .wasm files and .wasm.zst bundles.",
  "settings.pluginManualUploadSelect": "Choose plugin file",
  "settings.pluginManualUploadInstall": "Review and install file",
  "settings.pluginManualUploadNoFile": "No plugin file selected.",
  "settings.pluginManualUploadFormats": "Accepted formats: .wasm and .wasm.zst",
  "settings.pluginManualFileUnsupported":
    "Manual plugin upload must be a .wasm or .wasm.zst file.",
  "settings.pluginManualUploadConfirmTitle": "Install local plugin file?",
  "settings.pluginManualUploadConfirmDescription":
    "You are about to run unverified local plugin code inside Scryer. Only install files you built yourself or explicitly trust.",
  "settings.pluginManualUploadConfirmCheckbox":
    "I understand this plugin will run custom code with the permissions declared by its manifest.",
  "settings.pluginManualUploadConfirmAction": "Install local plugin",
  "settings.pluginManualRepoTitle": "GitHub repo install",
  "settings.pluginManualRepoHelp":
    "Install an unverified plugin directly from a GitHub plugin repository that publishes the Scryer plugin catalog format.",
  "settings.pluginManualRepoUrl": "GitHub plugin repo",
  "settings.pluginInspectManual": "Inspect Repo",
  "settings.pluginOverride": "Override",
  "settings.pluginVersion": "v{{version}}",
  "settings.pluginUpdateAvailable": "Update: v{{version}}",
  "settings.pluginUpgrade": "Upgrade to v{{version}}",
  "settings.pluginOptimizedBuildAvailable": "Optimized build available",
  "settings.pluginInstallOptimizedBuild": "Install optimized build",
  "status.pluginInstalled": "Plugin '{{name}}' installed.",
  "status.pluginInstallAlreadyInProgress":
    "Plugin '{{name}}' is already installing or upgrading.",
  "status.pluginInstallFailedWithReason":
    "Failed to install plugin '{{name}}': {{reason}}",
  "status.pluginRevertedToBundled":
    "Plugin '{{name}}' reverted to the bundled built-in version.",
  "status.pluginUninstalled": "Plugin '{{name}}' uninstalled.",
  "status.pluginUpgraded": "Plugin '{{name}}' upgraded to v{{version}}.",
  "status.pluginsUpgradeQueued": "Queued upgrades for {{count}} plugins.",
  "status.pluginAutoUpdateSettingsSaved":
    "Automatic plugin update setting saved.",
  "status.pluginToggled": "Plugin '{{name}}' {{state}}.",
  "status.catalogRefreshed": "Plugin catalog refreshed.",
  "form.indexerNamePlaceholder": "My Newznab Indexer",
  "form.indexerRateLimitSeconds": "Minimum seconds between queries",
  "form.indexerRateLimitSecondsPlaceholder": "No delay",
  "form.indexerRateLimitSecondsInvalid":
    "Minimum seconds between queries must be a whole number, or empty for no delay.",
  "form.indexerMaxQueriesPerMinute": "Max queries per minute",
  "form.indexerMaxQueriesPerMinutePlaceholder": "No limit",
  "form.indexerMaxQueriesPerMinuteInvalid":
    "Max queries per minute must be a whole number of at least 1, or empty for no limit.",
  "form.indexerMaxRequestsPerMonth": "Max requests per month",
  "form.indexerMaxGrabsPerMonth": "Max grabs per month",
  "form.indexerMonthlyLimitPlaceholder": "No limit",
  "form.indexerMonthlyLimitHelp":
    "Counts traffic observed by this Scryer instance only. A grab is reserved before fetching the release and stays counted if its outcome is uncertain. Limits reset at 00:00 UTC on the first of each month.",
  "form.indexerMaxRequestsPerMonthInvalid":
    "Max requests per month must be a whole number of at least 1, or empty for no limit.",
  "form.indexerMaxGrabsPerMonthInvalid":
    "Max grabs per month must be a whole number of at least 1, or empty for no limit.",
  "form.indexerMaxRequestsPerDay": "Max requests per day",
  "form.indexerMaxGrabsPerDay": "Max grabs per day",
  "form.indexerDailyLimitHelp":
    "Daily limits count the UTC calendar day and reset at 00:00 UTC every day.",
  "form.indexerMaxRequestsPerDayInvalid":
    "Max requests per day must be a whole number of at least 1, or empty for no limit.",
  "form.indexerMaxGrabsPerDayInvalid":
    "Max grabs per day must be a whole number of at least 1, or empty for no limit.",
  "form.providerTypePlaceholder": "Provider type",
  "form.subtitleProviderValidation": "Name and provider type are required.",
  "form.subtitleProviderFacetsRequired":
    "Select at least one content type. Scryer never searches a provider that has none.",
  "form.apiKeyInputPlaceholder": "api key",
  "form.apiKeyStoredPlaceholder": "stored (leave blank to keep)",
  "form.usernamePlaceholder": "username",
  "form.passwordPlaceholder": "password",
  "form.newPasswordPlaceholder": "new password",
  "form.indexerValidation": "Name, provider type, and base URL are required.",
  "qualityProfile.noProfilesFound": "No profiles found.",
  "qualityProfile.createNewProfile": "Create new quality profile",
  "qualityProfile.editProfile": "Edit quality profile",
  "qualityProfile.confirmDiscardTitle":
    "Discard current quality profile edits?",
  "qualityProfile.confirmDiscardDescription":
    "Your current quality profile edits will be lost.",
  "qualityProfile.profileNameLabel": "Profile name",
  "qualityProfile.qualityTiersAndArchival":
    "Quality tiers and archival quality",
  "qualityProfile.qualityPreference": "Quality preference",
  "qualityProfile.qualityPreferenceHelp":
    "Highest preference first. Releases are compared on this order at the quality tier step of the decision order. New tiers are added at the lowest preference.",
  "qualityProfile.moveQualityTierUp": "Move {{value}} up",
  "qualityProfile.moveQualityTierDown": "Move {{value}} down",
  "qualityProfile.dragQualityTier": "Drag to reorder {{value}}",
  "qualityProfile.noQualityTiersSelected": "No quality tiers selected.",
  "qualityProfile.removeQualityTier": "Remove {{value}} quality tier",
  "qualityProfile.addQualityTier": "Add {{value}} to selection",
  "qualityProfile.availableQualityTiers": "Available quality tiers",
  "qualityProfile.allQualityTiersSelected": "All known quality tiers selected.",
  "qualityProfile.archivalQuality": "Archival quality",
  "qualityProfile.archivalQualityInfo":
    "The quality level to keep for long-term retention.",
  "qualityProfile.qualityTiers": "Quality tiers",
  "qualityProfile.allowHdr": "HDR",
  "qualityProfile.detectedHdrAllowed": "HDR allowed",
  "qualityProfile.detectedHdrAllowedInfo":
    "Allow releases detected as HDR (HDR10, HLG, Dolby Vision, etc.). Note: many release names do not explicitly include HDR, so this does not guarantee HDR releases are filtered out.",
  "qualityProfile.allowUnknownQuality": "Unknown quality allowed",
  "qualityProfile.allowUnknownQualityInfo":
    "Allow releases where quality cannot be identified by parser rules. This can help with unusual encodes but may allow lower-confidence matches.",
  "qualityProfile.dolbyVisionAllowed": "Dolby Vision",
  "qualityProfile.dolbyVisionInfo":
    "Allow Dolby Vision releases. Some displays cannot render Dolby Vision content correctly, so this may not be desired for everyone.",
  "qualityProfile.preferRemux": "Remux preferred",
  "qualityProfile.preferRemuxInfo":
    "Remux are full-quality copies of physical media. This is mainly useful with the Audiophile persona.",
  "qualityProfile.allowBdDisk": "BD disk",
  "qualityProfile.allowBdDiskInfo":
    "Allow BD/Disc image releases (ISO/Blu-ray disk style releases) to pass the profile.",
  "qualityProfile.allowDv": "Dolby Vision",
  "qualityProfile.allowUpgrades": "Upgrades allowed",
  "qualityProfile.allowUpgradesInfo":
    "Allow managed copies to be replaced later by a better match, but never above the selected archival quality.",
  "qualityProfile.sourceAllowlist": "Sources",
  "qualityProfile.videoCodecAllowlist": "Video Codecs",
  "qualityProfile.audioCodecAllowlist": "Audio Codecs",
  "qualityProfile.sourceAllowlistInfo":
    "Only allow releases that match one of the selected source values (for example, WEB-DL, HDTV).",
  "qualityProfile.sourceBlocklistDefault":
    "No source blocks applied by default.",
  "qualityProfile.videoCodecAllowlistInfo":
    "Only allow releases encoded with one of these video codecs.",
  "qualityProfile.videoCodecBlocklistDefault":
    "No blocked video codecs by default.",
  "qualityProfile.audioCodecAllowlistInfo":
    "Only allow releases with matching audio codecs.",
  "qualityProfile.audioCodecBlocklistDefault":
    "No blocked audio codecs by default.",
  "qualityProfile.noSelectedItems": "None selected.",
  "qualityProfile.aboutSection": "About {{title}}",
  "qualityProfile.useDefaultQualityFallback": "Use default quality fallback",
  "qualityProfile.defaultCategoryProfiles": "Default category profiles",
  "qualityProfile.scoringAndPreferences": "Scoring & preferences",
  "qualityProfile.scoringAndPreferencesInfo":
    "Control how releases are ranked and filtered. Set a scoring persona, preferences, and upgrade behavior.",
  "qualityProfile.facetPersonaUseDefault": "Use default",
  "qualityProfile.scoringPersona": "Scoring persona",
  "qualityProfile.scoringPersonaInfo":
    "Preset scoring weights that prioritize different release qualities. Balanced is recommended for most users.",
  "qualityProfile.personaBalanced": "Balanced",
  "qualityProfile.personaAudiophile": "Audiophile",
  "qualityProfile.personaEfficient": "Efficient",
  "qualityProfile.personaCompatible": "Compatible",
  "qualityProfile.scoringOverrides": "Scoring overrides",
  "qualityProfile.scoringOverridesInfo":
    "Override specific scoring behaviors regardless of the selected persona. Leave as 'Default' to use the persona's setting.",
  "qualityProfile.overrideAllowX265Non4k": "Allow x265 at non-4K",
  "qualityProfile.overrideAllowX265Non4kInfo":
    "Allow x265/HEVC encoded releases at resolutions below 4K. Some devices struggle with x265 at lower resolutions.",
  "qualityProfile.overrideBlockDvNoFallback": "Block DV without fallback",
  "qualityProfile.overrideBlockDvNoFallbackInfo":
    "Block Dolby Vision releases that lack an HDR10 fallback layer, which can appear green/purple on non-DV displays.",
  "qualityProfile.overridePreferCompact": "Prefer compact encodes",
  "qualityProfile.overridePreferCompactInfo":
    "Reward smaller, bandwidth-efficient encodes. Useful for limited storage or streaming over slower connections.",
  "qualityProfile.overridePreferLossless": "Prefer lossless audio",
  "qualityProfile.overridePreferLosslessInfo":
    "Give bonus points to releases with lossless audio tracks (TrueHD, FLAC, DTS-HD MA).",
  "qualityProfile.overrideBlockUpscaled": "Block AI upscaled",
  "qualityProfile.overrideBlockUpscaledInfo":
    "Block releases that have been AI upscaled. These releases often have artifacts and are not true native resolution.",
  "qualityProfile.cutoffTier": "Cutoff tier",
  "qualityProfile.cutoffTierInfo":
    "Stop upgrading once this quality tier (or better) has been grabbed. Prevents unnecessary re-downloads.",
  "qualityProfile.cutoffNone": "No cutoff",
  "qualityProfile.minScoreToGrab": "Minimum score to grab",
  "qualityProfile.minScoreToGrabInfo":
    "Only grab releases that score at or above this threshold. Leave empty for no minimum.",
  "qualityProfile.minScorePlaceholder": "No minimum",
  "qualityProfile.confirmDeleteTitle": "Delete Quality Profile",
  "qualityProfile.confirmDeleteDescription":
    'Are you sure you want to delete the quality profile "{{name}}"? This cannot be undone.',
  "qualityProfile.deleteDisabledInUse":
    "This profile is in use. Remove it from all titles and category defaults before deleting.",
  "episode.details": "Details",
  "episode.search": "Search",
  "episode.blocklist": "Blocklist",
  "episode.overview": "Overview",
  "episode.fileOnDisk": "File on Disk",
  "episode.airDate": "Air Date",
  "episode.numberLabel": "Episode",
  "episode.quality": "Quality",
  "episode.missing": "Missing",
  "episode.airingToday": "Airing today",
  "episode.notAired": "Not aired",
  "episode.noBlockedReleases": "No blocked releases recorded for this episode.",
  "episode.untitledRelease": "Untitled release",
  "episode.filler": "Filler",
  "episode.recap": "Recap",
  "episode.titleTba": "TBA",
  "episode.special": "Special",
  "episode.ova": "OVA",
  "episode.ona": "ONA",
  "episode.alternate": "Alternate",
  "seasonSection.seasonSearchResults": "{{season}} search results",
  "seasonSection.noEpisodeRecords": "No episode records for this season.",
  "seriesOverview.selectColumn": "Select",
  "seriesOverview.layoutSeasonOther": "Other episodes",
  "seriesOverview.officialEpisodeNumber": "Official number: {{number}}",
  "seriesOverview.selectEpisodeForDelete": "Select {{name}}",
  "seriesOverview.selectSeasonForDelete": "Select all episodes in {{name}}",
  "seriesOverview.deleteSelectedEpisodeFiles": "Delete {{count}} selected",
  "seriesOverview.deleteEpisodeFilesTitle": "Delete selected episode files",
  "seriesOverview.deleteEpisodeFilesDescription":
    "This permanently deletes the files on disk for the selected episodes. Episode records are kept.",
  "seriesOverview.deleteEpisodeFilesSummary":
    "{{files}} files across {{episodes}} episodes",
  "seriesOverview.deleteEpisodeFilesPreviewFailures":
    "{{count}} files could not be previewed and may fail to delete.",
  "mediaFile.pendingScan": "Pending Scan",
  "mediaFile.scanFailed": "Scan Failed",
  "mediaFile.reviewRequired": "Review required",
  "mediaFile.discReviewInventory":
    "Titles from the latest inspection. Saved selection and episode mappings remain in place until you save a validated choice.",
  "scoring.current": "Current score",
  "scoring.score": "Score",
  "scoring.previous": "Previous score",
  "scoring.change": "Change",
  "scoring.decision": "Decision",
  "scoring.manualOverride": "Manual selection",
  "scoring.needsRefresh": "Needs refresh",
  "scoring.timeSensitive": "Time-sensitive",
  "scoring.customRule": "Custom Rule",
  "scoring.systemRule": "System Rule",
  "scoring.rejected": "Rejected",
  "scoring.refreshOne": "Refresh score",
  "scoring.refreshSelected": "Refresh scores",
  "scoring.refreshFailed":
    "Could not refresh scores. Check your selection and permissions.",
  "mediaFile.primary": "Primary",
  "mediaFile.additional": "Additional",
  "mediaFile.makePrimary": "Make primary",
  "mediaFile.audioCount": "{{count}} Audio",
  "mediaFile.commentary": "Commentary",
  "mediaFile.audioDescription": "Audio description",
  "mediaFile.hearingImpaired": "Hearing impaired",
  "mediaFile.program": "Program {{id}}",
  "mediaFile.discTitle": "Disc playback title",
  "mediaFile.discReviewAction": "Disc needs attention",
  "mediaFile.discOutcomeAutomatic":
    "Playing title {{id}} ({{duration}}), chosen automatically as the longest complete title.",
  "mediaFile.discOutcomeManual":
    "Playing title {{id}} ({{duration}}), chosen by you. Automatic selection is off for this disc.",
  "mediaFile.discOutcomeUnselected":
    "No playable title could be chosen. Pick one below.",
  "mediaFile.discOutcomeIncomplete":
    "The chosen title's inspection did not complete ({{status}}). Pick a complete title or re-check the file.",
  "mediaFile.discChooseTitle": "Which title should play",
  "mediaFile.discAutomaticCurrent": "Currently title {{id}}",
  "mediaFile.discTitleChapterCount": "{{count}} chapter(s)",
  "mediaFile.discTitleAudioCount": "{{count}} audio track(s)",
  "mediaFile.discTitleNotSelectable": "Inspection {{status}}",
  "mediaFile.discTitleMissing": "No longer on the disc",
  "mediaFile.discPlaying": "Playing",
  "mediaFile.discUseTitle": "Use this title",
  "mediaFile.discStreamsAndChapters": "Streams and chapters",
  "mediaFile.discTechnicalDetails": "Technical details",
  "mediaFile.discTitleIdentity": "Title {{id}}",
  "mediaFile.discInspectTitles": "Inspect title streams and chapters",
  "mediaFile.discAngleInventory":
    "{{count}} angle(s). Media inspection covers the first angle when available.",
  "mediaFile.discTitleAliases": "Equivalent title IDs: {{ids}}",
  "mediaFile.discTitleBudgetExhausted":
    "Inspection of this title reached its probe budget.",
  "mediaFile.discTitleStreams": "Title streams",
  "mediaFile.discTitleStreamsUnknown":
    "No stream metadata was recovered for this title.",
  "mediaFile.discTitleChapters": "Title chapters",
  "mediaFile.discTitleChaptersUnknown":
    "No chapter metadata was recovered for this title.",
  "mediaFile.discChapterIdentity": "Chapter {{id}}",
  "mediaFile.discEpisodeMapping": "Map disc titles to episodes",
  "mediaFile.discMappingScope":
    "Choose one episode for each authored playback title. Unmapped titles do not make episodes available. The ISO stays one file.",
  "mediaFile.discMappingSave": "Save episode mappings",
  "mediaFile.discMappingFailed": "Could not save the episode mappings",
  "mediaFile.discMappingLoading": "Loading episodes…",
  "mediaFile.discMappingNone": "No episode",
  "mediaFile.discAutomatic": "Automatic longest valid title",
  "mediaFile.discSaving": "Inspecting title…",
  "mediaFile.discSelectionFailed": "Could not save the disc title selection",
  "mediaFile.analysisHeading": "Media inspection {{status}}",
  "mediaFile.analysisLatestInspection":
    "Latest inspection {{status}} at {{time}}",
  "mediaFile.analysisPreviousRetained":
    "The previous saved inspection is retained.",
  "mediaFile.analysisNoneSaved": "No inspection has been saved for this file.",
  "mediaFile.analysisBudgetExhausted": "The inspection budget was exhausted.",
  "mediaFile.analysisSummary":
    "Duration {{duration}} · overall {{overall}} · video {{video}}",
  "mediaFile.analysisBudgetStopped": "Inspection stopped at its probe budget.",
  "mediaFile.analysisProgram": "Program {{id}}",
  "mediaFile.analysisProgramStreams": "streams {{ids}}",
  "mediaFile.analysisSelected": "selected",
  "mediaFile.analysisChapters": "Chapters",
  "mediaFile.analysisAttachments": "Attachments",
  "mediaFile.analysisUnknownType": "unknown type",
  "mediaFile.analysisBytes": "{{count}} bytes",
  "mediaFile.analysisCaptionService":
    "{{standard}} caption service {{number}} · {{language}}",
  "mediaFile.analysisUnknownLanguage": "unknown language",
  "mediaFile.streamUnknownCodec": "unknown codec",
  "mediaFile.streamLanguage": "Language",
  "mediaFile.streamProfileLevel": "Profile / level",
  "mediaFile.streamBitrate": "Bitrate",
  "mediaFile.streamEstimatedBitrate": "Estimated bitrate",
  "mediaFile.streamDimensions": "Dimensions",
  "mediaFile.streamPixelFormat": "Pixel format / depth",
  "mediaFile.streamFieldOrder": "Field order",
  "mediaFile.streamAspectRotation": "Aspect / rotation",
  "mediaFile.streamDeclaredFrameRate": "Declared frame rate",
  "mediaFile.streamObservedFrameRate": "Observed frame rate",
  "mediaFile.streamVfrUnknown": "variable frame rate unknown",
  "mediaFile.streamVfrObserved": "variable frame rate observed",
  "mediaFile.streamVfrNotObserved": "constant frame rate",
  "mediaFile.streamHdr": "HDR signals",
  "mediaFile.streamNoHdr": "none",
  "mediaFile.streamColor": "Color primaries / transfer / matrix",
  "mediaFile.streamContentLight": "MaxCLL / MaxFALL",
  "mediaFile.streamMasteringLuminance": "Mastering luminance",
  "mediaFile.streamDolbyVision": "Dolby Vision profile / compatibility",
  "mediaFile.streamChannels": "Channels / layout",
  "mediaFile.streamSampleRate": "Sample rate / format",
  "mediaFile.streamSampleDepth": "Sample depth",
  "mediaFile.streamUnknownLayout": "unknown layout",
  "mediaFile.diagnose": "Inspect structural headers",
  "mediaFile.diagnosing": "Inspecting headers…",
  "mediaFile.diagnosticsFailed": "Could not inspect this file",
  "mediaFile.diagnosticsScope":
    "Bounded header sampling does not validate every packet or decoded picture and audio content.",
  "mediaFile.diagnosticsRead": "{{bytes}} bytes read in {{milliseconds}} ms",
  "mediaFile.diagnosticsSamples":
    "{{packets}} transport packets and {{frames}} frame headers sampled",
  "mediaFile.diagnosticsCoverage": "{{percent}}% of source bytes inspected",
  "mediaFile.diagnosticsRanges": "Inspected byte ranges",
  "mediaFile.diagnosticsTruncated":
    "Some ranges or warnings were omitted because the report limit was reached.",
  "mediaFile.subtitleCount": "{{count}} Subs",
  "mediaFile.delete": "Delete file",
  "mediaFile.markBad": "Mark bad",
  "mediaFile.markBadFile": "Mark bad: {{file}}",
  "mediaFile.numberedVersion": "File version {{number}}",
  "mediaFile.markBadDescription":
    "Report {{file}} as bad. Report rules or an operator decide what happens next.",
  "mediaFile.markBadOnly": "Mark bad only",
  "mediaFile.markBadOnlyHint":
    "Keep the file on disk and mark it bad, so the same file is not imported again for this title.",
  "mediaFile.markBadDeleteSearch": "Mark bad, delete, and search",
  "mediaFile.markBadDeleteSearchHint":
    "Also ask an operator to delete the file and search for a replacement.",
  "mediaFile.markBadReason": "What’s wrong with this file?",
  "mediaIssue.reasonLabel": "Reason",
  "mediaIssue.reason.corrupted": "Does not play, or plays damaged",
  "mediaIssue.reason.wrongContent": "Wrong movie or episode",
  "mediaIssue.reason.wrongLanguage": "Wrong audio language",
  "mediaIssue.reason.audioOutOfSync": "Audio out of sync",
  "mediaIssue.reason.poorQuality": "Far worse than its quality suggests",
  "mediaIssue.reason.other": "Something else",
  "mediaFile.submitBadReport": "Submit report",
  "mediaFile.markBadSubmitted": "Bad-media report submitted",
  "mediaFile.markBadApplied": "File marked bad",
  "mediaFile.markBadDeleting":
    "File marked bad. Deleting it and searching for a replacement.",
  "mediaFile.markBadSubmitFailed":
    "The report could not be submitted. Check that this version is still available and try again.",
  "mediaIssue.reviewTitle": "Bad-media review",
  "mediaIssue.reviewHint":
    "A file marked bad can be unmarked from its title’s blocked releases.",
  "mediaIssue.library": "Library",
  "mediaIssue.reviewStatus": "Review status",
  "mediaIssue.pending": "Pending review",
  "mediaIssue.approved": "Accepted",
  "mediaIssue.rejected": "Rejected",
  "mediaIssue.canceled": "Canceled",
  "mediaIssue.allReports": "All reports",
  "mediaIssue.noPending": "No reports are waiting for review in this library.",
  "mediaIssue.noReports": "No bad-media reports in this library.",
  "mediaIssue.reportsFailed":
    "Could not load the reports. Refresh to try again.",
  "mediaIssue.previousPage": "Previous page",
  "mediaIssue.nextPage": "Next page",
  "mediaIssue.viewReport": "View report",
  "mediaIssue.hideReport": "Hide report",
  "mediaIssue.episodes": "Episodes",
  "mediaIssue.requestedAction": "Requested action",
  "mediaIssue.approvedAction": "Action taken",
  "mediaIssue.executionError": "Execution error",
  "mediaIssue.notStarted": "No action started",
  "mediaIssue.blocked": "Marked bad",
  "mediaIssue.deleting": "Deleting",
  "mediaIssue.deleteFailed": "Delete failed",
  "mediaIssue.noEligibleRelease": "No eligible replacement release",
  "mediaIssue.downloadQueued": "Replacement download queued",
  "mediaIssue.replacementImported": "Replacement imported",
  "mediaIssue.searching": "Replacement search",
  "mediaIssue.delete": "Delete",
  "mediaIssue.deleteTitle": "Delete this file and search again?",
  "mediaIssue.deleteHint":
    "The file is marked bad and deleted, along with any copy left in its download folder. Scryer then searches for a replacement.",
  "mediaIssue.deleteRecycleHint":
    "The file is marked bad and moved to the recycle bin, along with any copy left in its download folder. Scryer then searches for a replacement.",
  "mediaIssue.deletePermanentHint":
    "The recycle bin is turned off. The file is marked bad and permanently deleted, along with any copy left in its download folder. Scryer then searches for a replacement.",
  "mediaIssue.deleteAndSearch": "Delete and search",
  "mediaIssue.markBadKeepFile": "Mark bad, keep file",
  "mediaIssue.markBadTitle": "Mark this file bad?",
  "mediaIssue.markBadHint":
    "The file stays on disk. The same file is not imported again for this title.",
  "mediaIssue.rejectTitle": "Reject this report?",
  "mediaIssue.hardLinkedPair":
    "This file is hard-linked to its copy in the download folder, so both names point to the same data. Deleting frees the space only if both names go. Delete both names, or cancel.",
  "mediaIssue.deleteBothNames": "Delete both names",
  "mediaIssue.unexpectedPreviewScope":
    "The preview does not identify exactly one media file, so this file cannot be deleted.",
  "mediaIssue.reviewSaved":
    "Review saved. Switch to All reports to see its execution status.",
  "mediaIssue.recycleBinUnavailable":
    "The recycle bin is turned on but cannot be used, so nothing was deleted. Check its settings, or mark the file bad and keep it.",
  "mediaIssue.remediationUnavailable":
    "This report is not eligible for the selected action.",
  "mediaIssue.reportedFileChanged":
    "The reported file no longer matches the report. Ask for a new report on the current file.",
  "mediaIssue.reject": "Reject",
  "mediaIssue.rejectHint":
    "The file is not marked bad and nothing on disk changes.",
  "subtitle.batchProgress":
    "Searching subtitles: {{completed}} of {{total}} processed.",
  "subtitle.batchCompleted":
    "Subtitle search finished: {{downloaded}} downloaded, {{warnings}} items with warnings.",
  "subtitle.batchRunFailed":
    "Subtitle search failed. Check the job details and retry.",
  "subtitle.batchSearch": "Search for subtitles",
  "subtitle.batchQueued": "Subtitle search queued in the background.",
  "subtitle.batchFailed": "Could not queue subtitle search.",
  "subtitle.batchSelectionInvalid":
    "Select between one and 1000 episodes from the same series.",
  "subtitle.batchLanguagesRequired":
    "Configure wanted subtitle languages before searching.",
  "subtitle.batchAlreadyRunning":
    "An episode subtitle batch is already running.",
  "subtitle.search": "Search Subtitles",
  "subtitle.searching": "Searching...",
  "subtitle.download": "Download",
  "subtitle.downloading": "Downloading...",
  "subtitle.noResults": "No subtitles found",
  "subtitle.score": "Score",
  "subtitle.scoreWithValue": "Score: {{score}}",
  "subtitle.hearingImpaired": "HI",
  "subtitle.forced": "Forced",
  "subtitle.aiTranslated": "AI",
  "subtitle.machineTranslated": "Machine",
  "subtitle.external": "External",
  "subtitle.manualSearch": "Manual Search",
  "subtitle.providersRequiredTitle": "Subtitle provider required",
  "subtitle.providersRequiredBody":
    "Add and enable at least one subtitle provider before searching for subtitles.",
  "subtitle.providersRequiredAction": "Open subtitle providers",
  "subtitle.providerUnavailableTitle": "Subtitle service unavailable",
  "subtitle.providerUnavailableBody":
    "Subtitle service is unavailable for this file right now.",
  "subtitle.subtitlesDisabledTitle": "Subtitle downloads are off",
  "subtitle.subtitlesDisabledBody":
    "Turn subtitle downloads on in the subtitle settings before searching for subtitles.",
  "subtitle.blocklist": "Blocklist",
  "subtitle.blocklisted": "Subtitle added to blocklist",
  "subtitle.deleted": "Subtitle deleted",
  "subtitle.onDisk": "On Disk",
  "subtitle.adjusted": "Adjusted",
  "subtitle.releaseInfo": "Release",
  "subtitle.provider": "Provider",
  "subtitle.flags": "Flags",
  "subtitle.synced": "Synced",
  "settings.fillerPolicyLabel": "Filler episode policy",
  "settings.fillerPolicyDownloadAll": "Download all episodes",
  "settings.fillerPolicySkipFiller": "Skip filler episodes",
  "settings.recapPolicyLabel": "Recap episode policy",
  "settings.recapPolicyDownloadAll": "Download all episodes",
  "settings.recapPolicySkipRecap": "Skip recap episodes",
  "settings.releaseNumberingLabel": "Release numbering",
  "settings.releaseNumberingAuto": "Auto",
  "settings.releaseNumberingOfficial": "Official order",
  "settings.releaseNumberingAlternate": "Alternate order",
  "settings.releaseNumberingDvd": "DVD order",
  "settings.releaseNumberingHelper":
    "How episode numbers in release names are read.",
  "settings.libraryNumberingLabel": "Library numbering",
  "settings.libraryNumberingOfficial": "Official seasons",
  "settings.libraryNumberingCommunity": "Community seasons",
  "settings.libraryNumberingSameAsOfficial": "Same as official for this series",
  "settings.libraryNumberingSwitchTitle":
    "Rename files for the new library numbering",
  "settings.libraryNumberingSwitched": "Library numbering changed",
  "settings.monitorSpecialsLabel": "Monitor Specials & OVAs",
  "settings.monitorSpecialsDescription":
    "Automatically monitor special episodes and OVAs when adding anime",
  "settings.monitorSpecialsSeriesLabel": "Monitor Specials",
  "settings.monitorSpecialsSeriesDescription":
    "Automatically monitor special episodes when adding series",
  "settings.interSeasonMoviesLabel": "Inter-Season Movies",
  "settings.interSeasonMoviesDescription":
    "Create narrative entries for canonical movies between seasons",
  "settings.monitorFillerMoviesLabel": "Monitor Filler Movies",
  "settings.monitorFillerMoviesDescription":
    "Include movies classified as filler in the download queue",
  "settings.importModeLabel": "Import mode",
  "settings.importModeDescription":
    "Choose whether Scryer preserves the download-side file or removes it after a verified library import.",
  "settings.importModeHardlinkCopy": "Hardlink / Copy",
  "settings.importModeMove": "Move",
  "settings.setPermissionsLinuxLabel": "Set Unix permissions",
  "settings.setPermissionsLinuxDescription":
    "Apply configured file mode and group on Unix imports. Numeric groups are treated as GIDs.",
  "settings.fileChmodLabel": "File chmod",
  "settings.folderChmodLabel": "Folder chmod",
  "settings.chownGroupLabel": "Group owner",
  "settings.fileChmodDeriveFromFolder": "Derive from folder chmod",
  "settings.chmodPresetOwnerWriteEveryoneRead":
    "Owner write, everyone else read",
  "settings.chmodPresetOwnerGroupWriteOtherRead":
    "Owner & Group write, Other read",
  "settings.chmodPresetOwnerGroupWrite": "Owner & Group write",
  "settings.chmodPresetOwnerWriteGroupRead": "Owner write, Group read",
  "settings.chmodPresetEveryoneWrite": "Everyone write",
  "settings.chmodPresetCustom": "Custom",
  "settings.sidecarFilesTitle": "Sidecar Files",
  "settings.libraryFullHashBackfillTitle": "Background hashing",
  "settings.libraryFullHashBackfillLabel": "Hash files nightly",
  "settings.libraryFullHashBackfillDescription":
    "Reads every file in this library once, overnight, to record its full content hash. Turn this off for libraries on disks you keep spun down; a file's hash is then read only when a move, import or check needs it.",
  "settings.libraryFullHashBackfillDisableTitle": "Turn off nightly hashing?",
  "settings.libraryFullHashBackfillDisableWarning":
    "Disabling this reduces Scryer's ability to ensure certain file moves are 100% safe.",
  "settings.libraryFullHashBackfillDisableConfirm": "Turn off",
  "settings.libraryFullHashBackfillEnabledStatus":
    "Nightly hashing turned on for this library.",
  "settings.libraryFullHashBackfillDisabledStatus":
    "Nightly hashing turned off for this library.",
  "settings.identityStorageTitle": "Identity & storage",
  "settings.mediaProfilesTitle": "Media profiles",
  "settings.mediaProfilesHelp":
    "Leave on Inherit catalog default to follow the catalog, or override per library. The resolved value is shown beneath each control.",
  "settings.importBehaviorTitle": "Import behavior",
  "settings.libraryUnsavedChanges": "Unsaved changes",
  "settings.nfoWriteOnImportLabel": "Write NFO on Import",
  "settings.nfoWriteOnImportDescription":
    "Write Kodi/Jellyfin/Emby-compatible .nfo metadata files alongside imported media; an existing .nfo file is never overwritten",
  "settings.plexmatchWriteOnImportLabel": "Write .plexmatch on Import",
  "settings.plexmatchWriteOnImportDescription":
    "Write Plex hint files for accurate series matching without name guessing",
  "settings.minAvailabilityLabel": "Minimum Availability",
  "settings.minAvailability.default": "Use library default",
  "settings.minAvailability.announced": "Announced",
  "settings.minAvailability.in_cinemas": "In Cinemas",
  "settings.minAvailability.released": "Released",
  "status.titleRequired": "Title is required.",
  "status.facetRequired": "Facet is required.",
  "status.catalogAddSuccess": "Added {{name}} to catalog.",
  "status.catalogAddSuccessAutoSearch":
    "Added {{name}} to catalog. Automatic search queued.",
  "status.requestSubmitted": "Request submitted for {{name}}.",
  "status.queueSuccess": "Queued {{name}}",
  "status.primaryMovieFileUpdated": "Primary movie file updated",
  "status.blocklistEntryCleared": "Blocked release removed",
  "status.episodeFilesDeleteQueued":
    "Queued deletion of {{count}} episode files",
  "status.episodeFilesDeleted": "Deleted {{count}} episode files",
  "status.mediaFileDeleteQueued": "Queued deletion of the media file",
  "status.mediaFileDeleted": "Deleted the media file",
  "status.queuedLatest": "Queued latest release for {{name}}",
  "status.nothingFound": "No results found.",
  "status.searchingTvdb": 'Searching TVDB metadata for "{{query}}".',
  "status.foundTvdb": "Found {{count}} TVDB result(s).",
  "status.foundNzb": "Found {{count}} NZBGeek result(s).",
  "status.renamePreviewGenerated":
    "Rename preview ready: {{renamable}} of {{total}} file(s) can be renamed.",
  "status.renameQueued":
    "Renaming in the background; progress appears in Activity.",
  "status.releaseMissingCandidateToken":
    "Selected release is missing a verified candidate token.",
  "status.searchResultsExpired": "Search results expired, please search again",
  "status.deleteCatalogConfirm":
    "Remove {{name}} from catalog? Use the option below to also remove local files.",
  "status.bulkMonitorSuccess": "Monitored {{count}} titles.",
  "status.bulkMonitorPartial": "Monitored {{count}} titles; {{failed}} failed.",
  "status.bulkMonitorFailed": "Failed to monitor selected titles.",
  "status.bulkUnmonitorSuccess": "Unmonitored {{count}} titles.",
  "status.bulkUnmonitorPartial":
    "Unmonitored {{count}} titles; {{failed}} failed.",
  "status.bulkUnmonitorFailed": "Failed to unmonitor selected titles.",
  "status.bulkTitleUpdateSuccess": "Updated {{count}} titles.",
  "status.bulkTitleUpdatePartial":
    "Updated {{count}} titles; {{failed}} failed.",
  "status.bulkTitleUpdateFailed": "Failed to update selected titles.",
  "status.bulkDeletePreviewFailed":
    "Failed to prepare delete preview for {{failed}} selected titles.",
  "status.bulkTitleDeleteFailed": "Failed to delete selected titles.",
  "status.bulkRenamePreviewFailed":
    "Failed to preview renames for {{failed}} titles.",
  "status.bulkRenameFailed": "Failed to rename selected titles.",
  "status.bulkRenameQueued":
    "Renaming {{count}} titles in the background; progress appears in Activity.",
  "status.bulkRenameForbidden":
    "You do not have permission to rename titles in every selected library.",
  "status.titleMatchUpdated": "Updated match for {{name}}.",
  "status.languageChanged": "Interface language set to {{language}}.",
  "status.languageSaveFailed":
    "Could not save the language to your profile; other browsers keep their current language.",
  "status.catalogViewSaveFailed":
    "Could not save this layout to your profile; it applies in this browser only.",
  "status.editingIndexer": "Editing indexer {{name}}",
  "status.editingDownloadClient": "Editing download client {{name}}",
  "status.editingSubtitleProvider": "Editing subtitle provider {{name}}",
  "status.deletingUser": "Delete user {{name}}?",
  "status.deletingUserListsWarning":
    "The lists this user follows and their sync history are deleted too.",
  "status.userDeleted": "Deleted user {{name}}.",
  "status.userLoginEnabled": "Enabled login for {{name}}.",
  "status.userLoginDisabled": "Disabled login for {{name}}.",
  "status.deletingIndexer": "Delete indexer {{name}}?",
  "status.deletingSubtitleProvider": "Delete subtitle provider {{name}}?",
  "status.userRequired": "Username and password are required.",
  "status.passwordRequired": "Password is required.",
  "status.failedToCreate": "Failed to create item.",
  "status.failedToDelete": "Failed to delete item.",
  "status.failedToLoad": "Failed to load data.",
  "status.failedToUpdate": "Failed to update item.",
  "status.managePermissionsRequired":
    "Manage Permissions is required to edit permissions.",
  "status.indexerCreated": "Indexer saved.",
  "status.indexerUpdated": "Indexer updated.",
  "status.indexerSynced": "Synced indexers managed by {{name}}.",
  "status.mismatchRecoveryQueued":
    "Queued {{count}} mismatch recovery item(s).",
  "status.titleScanSuccess":
    "Scan complete. {{imported}} imported, {{skipped}} skipped, {{unmatched}} unmatched.",
  "status.titleMonitoringEnabled": "Title monitoring enabled.",
  "status.titleMonitoringDisabled": "Title monitoring disabled.",
  "status.indexerDeleted": "Deleted indexer {{name}}.",
  "plugins.failure.invalidConfig":
    "The plugin could not use these settings. Check them and try again.",
  "plugins.failure.authFailed":
    "The service rejected the sign-in details. Check the API key, username, or password.",
  "plugins.failure.rateLimited":
    "The service asked Scryer to slow down. Try again in a little while.",
  "plugins.failure.upstreamUnavailable":
    "The service could not be reached or did not answer. Check the address and try again.",
  "plugins.failure.unsupported": "The plugin does not support this.",
  "plugins.failure.temporary":
    "The plugin ran into a temporary problem. Try again in a little while.",
  "plugins.failure.permanent":
    "The request could not be completed. Trying again will not help until something changes.",
  "plugins.failure.hostFailure":
    "The plugin stopped unexpectedly. The Scryer log has the details.",
  "plugins.failure.timedOut": "The plugin took too long to respond.",
  "plugins.failure.resourceLimit": "The plugin ran out of memory.",
  "plugins.failure.withDetail": "{{reason}} Details: {{detail}}",
  "plugins.failure.invalidUsernamePassword":
    "The service rejected the username or password. Check both and try again.",
  "plugins.failure.invalidApiKey":
    "The service rejected the API key. Check the key and try again.",
  "plugins.failure.invalidPasskey":
    "The service rejected the passkey. Check the passkey and try again.",
  "plugins.failure.invalidCookie":
    "The service rejected the session cookie. Copy a fresh cookie from your browser and try again.",
  "plugins.failure.captchaRequired":
    "The service is asking for a CAPTCHA. Sign in once on its website, then try again.",
  "plugins.failure.twoFactorRequired":
    "The service requires a two-factor code for this sign-in. Use an API key or app password instead.",
  "plugins.failure.accountBanned":
    "The service has banned this account. Contact the service to resolve it.",
  "plugins.failure.accountDisabled":
    "The service has disabled this account. Check the account on the service's website.",
  "plugins.failure.endpointNotFound":
    "The service could not be found at this address. Check the URL and base path.",
  "plugins.failure.tlsError":
    "A secure connection to the service failed. Check the address and its certificate.",
  "plugins.failure.invalidResponse":
    "The service sent a response the plugin could not read. Check that the address points to the right service.",
  "plugins.failure.quotaExceeded":
    "The account has used up its quota with the service. Wait for it to reset or raise the limit.",
  "plugins.failure.itemNotFound": "The service no longer has this item.",
  "plugins.failure.downloadRejected":
    "The download client refused this download.",
  "plugins.failure.pathNotWritable":
    "The plugin could not write to the configured folder. Check that it exists and is writable.",
  "plugins.failure.unknown": "The plugin reported a problem: {{code}}.",
  "status.testingIndexerConnection": "Testing connection…",
  "status.indexerConnectionTestPassed": "Indexer connection test passed.",
  "status.indexerConnectionTestFailed": "Indexer connection test failed.",
  "status.testingSubtitleProviderConnection":
    "Testing subtitle provider connection…",
  "status.subtitleProviderConnectionTestPassed":
    "Subtitle provider connection test passed.",
  "status.subtitleProviderConnectionTestFailed":
    "Subtitle provider connection test failed.",
  "status.ruleCreated": "Rule saved.",
  "status.ruleUpdated": "Rule updated.",
  "status.ruleDeleted": "Deleted rule {{name}}.",
  "status.ruleToggled": "Rule {{name}} {{state}}.",
  "status.editingRule": "Editing rule {{name}}",
  "status.deletingRule": "Delete rule {{name}}?",
  "status.mediaServerCreated": "Media server connection saved.",
  "status.mediaServerRefreshSubscriptionFailed":
    "Media server connection saved, but these library refresh subscriptions were not created: {{events}}. {{reason}}",
  "status.mediaServerUpdated": "Media server connection updated.",
  "status.mediaServerDeleted": "Deleted media server {{name}}.",
  "status.plexServersDiscovered": "Plex servers loaded.",
  "status.editingMediaServer": "Editing media server {{name}}",
  "status.deletingMediaServer": "Delete media server {{name}}?",
  "status.testingMediaServerConnection": "Testing {{server}} connection…",
  "status.mediaServerConnectionTestPassed":
    "{{server}} connection test passed.",
  "status.mediaServerConnectionTestFailed":
    "{{server}} connection test failed.",
  "status.downloadClientCreated": "Download client saved.",
  "status.downloadClientUpdated": "Download client updated.",
  "status.downloadClientDeletedWithMappings":
    "Deleted download client {{name}}. {{count}} indexer(s) reverted to Automatic.",
  "status.indexerDownloadClientMappingSaving":
    "Saving download client routing…",
  "status.indexerDownloadClientMappingSaved":
    "Download client routing saved for {{name}}.",
  "status.testingDownloadClient": "Testing {{client}} connection…",
  "status.downloadClientConnectionTestPassed":
    "{{client}} connection test passed.",
  "status.downloadClientConnectionTestFailed":
    "{{client}} connection test failed.",
  "status.autoSearchNoCandidates":
    "No release found for {{name}}: no indexer returned a candidate. Check indexer routing categories and indexer health.",
  "status.autoSearchAllRejected":
    "No release found for {{name}}: automatic search rejected all {{count}} candidates. {{reasons}}",
  "status.queueFailed": "Queue operation failed.",
  "status.grabFailed": "The grab failed.",
  "status.grabResultUnavailable":
    "The grab finished, but its result is no longer available. Check the download queue.",
  "status.grabOutcomeUnknown":
    "The grab could not be followed to its end. Check the download queue.",
  "status.apiError": "Request failed",
  "status.permissionDenied": "You do not have permission for this action.",
  "user.created": "Created user {{name}}.",
  "user.permissionsUpdated": "Updated permissions for {{name}}.",
  "user.passwordUpdated": "Updated password for {{name}}.",
  "user.mfaReset": "Reset authentication factors for {{name}}.",
  "profile.accountInfo": "Account",
  "profile.appearance": "Appearance",
  "profile.facetVisibility": "Media types",
  "profile.facetVisibilityDescription":
    "Choose which media types appear in navigation, discovery, search and pickers. Titles you already have stay reachable.",
  "profile.facetVisibilityLastVisible":
    "At least one media type must stay visible.",
  "profile.facetVisibilityDisabledByAdmin":
    "An administrator turned this media type off for everyone.",
  "profile.facetVisibilitySaved": "Media type preference saved.",
  "profile.appearanceDescription":
    "Personalize how Scryer looks for your account.",
  "profile.highlightColor": "Highlight color",
  "profile.highlightColorHelp":
    "Used across selection, active navigation, badges, and primary actions.",
  "profile.highlightColorCustom": "Custom color",
  "profile.highlightColorModel": "Color model",
  "profile.highlightColorApply": "Apply color",
  "profile.highlightColorCancel": "Cancel",
  "profile.highlightColorSaved": "Highlight color updated.",
  "profile.highlightColorSaveFailed": "Failed to update highlight color.",
  "color.indigo": "Indigo",
  "color.violet": "Violet",
  "color.sky": "Sky",
  "color.teal": "Teal",
  "color.emerald": "Emerald",
  "color.green": "Green",
  "color.cyan": "Cyan",
  "color.rose": "Rose",
  "color.red": "Red",
  "color.fuchsia": "Fuchsia",
  "color.magenta": "Magenta",
  "color.crab": "Crab",
  "profile.changePassword": "Change Password",
  "profile.currentPassword": "Current Password",
  "profile.newPassword": "New Password",
  "profile.confirmPassword": "Confirm Password",
  "profile.passwordMismatch": "Passwords do not match",
  "profile.passwordUpdated": "Password updated successfully.",
  "profile.passkeys": "Passkeys",
  "profile.passkeysDescription":
    "Add or remove passkeys for faster sign-in on your devices.",
  "profile.passkeyAdd": "Add passkey",
  "profile.passkeyAdding": "Adding passkey…",
  "profile.passkeyLabel": "Passkey",
  "profile.passkeyCreatedAt": "Created",
  "profile.passkeyLastUsedAt": "Last used",
  "profile.passkeyNeverUsed": "Never used",
  "profile.passkeyAdded": "Passkey added.",
  "profile.passkeyDeleted": "Passkey deleted.",
  "profile.passkeyDeleteConfirmTitle": "Delete passkey?",
  "profile.passkeyDeleteConfirmDescription":
    "This passkey will no longer be able to sign in to your account.",
  "profile.passkeyDeleteFailed": "Failed to delete passkey.",
  "profile.passkeyOperationFailed": "Passkey request failed.",
  "profile.totp": "Authenticator app",
  "profile.totpDescription":
    "Use a one-time code from 1Password or another authenticator for step-up verification.",
  "profile.totpStartEnrollment": "Set up authenticator",
  "profile.totpOpenSetupLink": "Open setup link",
  "profile.totpSecret": "Setup key",
  "profile.totpCode": "One-time code",
  "profile.totpVerifyAndEnable": "Verify and enable",
  "profile.totpEnabled": "Authenticator app enabled.",
  "profile.totpDisabled": "Authenticator app unlinked.",
  "profile.totpEnabledAt": "Enabled",
  "profile.totpLastUsedAt": "Last used",
  "profile.totpRecoveryRemaining": "Recovery codes left",
  "profile.totpRecoveryCodes": "Recovery codes",
  "profile.totpActionDescription":
    "Enter an authenticator code to manage this authenticator.",
  "profile.totpDisable": "Unlink authenticator",
  "profile.totpRegenerateRecoveryCodes": "New recovery codes",
  "profile.totpRecoveryCodesRegenerated": "Recovery codes regenerated.",
  "profile.totpOperationFailed": "Authenticator request failed.",
  "profile.linkedAccountsEmpty": "No external accounts are linked yet.",
  "profile.linkedAccountsLoadFailed": "Failed to load linked accounts.",
  "profile.linkAccountLoadFailed": "Failed to load link options.",
  "profile.linkedAccountConnection": "Connection",
  "profile.linkedAccountUnknownConnection": "Unknown connection",
  "profile.linkedAccountStatus": "Status",
  "profile.linkJellyfinAccount": "Link Jellyfin / Silo",
  "profile.linkPlexAccount": "Link Plex",
  "profile.linkAccountConnection": "Connection",
  "profile.linkAccountUsername": "Username",
  "profile.linkAccountChooseAccount": "Choose an account",
  "profile.linkAccountAlreadyLinked": "{{username}} (already linked)",
  "profile.linkAccountPassword": "Password",
  "profile.linkAccountPasswordlessHint":
    "Leave blank if this Jellyfin account has no password. Passwordless accounts can be linked, but cannot be used to sign in to Scryer.",
  "profile.linkAccountSubmit": "Link account",
  "profile.linkAccountCancel": "Cancel",
  "profile.linkAccountNoConnections": "No eligible connection available.",
  "profile.linkAccountLinked": "External account linked.",
  "profile.linkAccountFailed": "Failed to link external account.",
  "profile.signInWithPlexToLink": "Sign in with Plex",
  "profile.unlinkAccount": "Unlink",
  "profile.linkedAccountUnlinked": "Linked account removed.",
  "profile.linkedAccountUnlinkFailed": "Failed to unlink account.",
  "auth.signIn": "Sign in",
  "auth.signingIn": "Signing in…",
  "auth.username": "Username",
  "auth.password": "Password",
  "auth.totpCode": "One-time code",
  "auth.signInFailedGeneric":
    "Sign-in failed. Check your sign-in details and try again.",
  "auth.signInRateLimited":
    "Too many sign-in attempts. Please wait a moment and try again.",
  "auth.signInWithScryerPassword": "Sign in with Scryer password",
  "auth.signInWithJellyfin": "Sign in with Jellyfin / Silo",
  "auth.jellyfinFailed": "Jellyfin sign-in failed.",
  "auth.signInWithPlex": "Sign in with Plex",
  "auth.plexFailed": "Plex sign-in failed.",
  "auth.plexPinFlowPending": "Complete sign-in in the Plex window.",
  "auth.passkeySigningIn": "Signing in with passkey…",
  "auth.passkeyUnsupported": "This browser does not support passkeys.",
  "auth.passkeyCancelled": "Passkey request was cancelled.",
  "auth.totpCodeRequired":
    "Enter your Scryer one-time code to finish signing in.",
  "auth.mfaSetupTitle": "Set up Scryer MFA",
  "auth.mfaSetupDescription":
    "Your sign-in worked. Set up Scryer one-time codes now so future sign-ins can be verified.",
  "auth.mfaSetupStartFailed": "Could not start MFA setup.",
  "auth.mfaSetupCompleteFailed": "Could not complete MFA setup.",
  "auth.mfaSetupCancel": "Return to sign in",
  "auth.mfaRecoveryCodesDescription":
    "Save these recovery codes somewhere safe. Each code can be used once if you cannot access your authenticator.",
  "auth.continue": "Continue",
  "auth.logoutButton": "Sign out",
  "nav.wanted": "Wanted",
  "nav.requests": "Requests",
  "requests.empty": "No pending requests for this filter.",
  "requests.emptyMine": "No requests for this filter.",
  "requests.mode.admin": "Queue",
  "requests.mode.mine": "Mine",
  "requests.approve": "Approve",
  "requests.approveTitle": "Approve request",
  "requests.approvedQualityProfile": "Approved quality profile",
  "requests.approvedMonitorType": "Approved monitoring",
  "requests.dismiss": "Dismiss",
  "requests.reopen": "Reopen",
  "requests.requesterFilter.label": "Requester",
  "requests.requesterFilter.all": "All requesters",
  "status.requestReopened": "Reopened request for {{name}}.",
  "requests.modify": "Modify",
  "requests.modifyTitle": "Modify request",
  "requests.saveChanges": "Save changes",
  "requests.cancelRequest": "Cancel request",
  "requests.requesters": "Requesters",
  "requests.requestedQualityProfile": "Requested quality profile",
  "requests.requestedAudioLanguages": "Requested audio languages",
  "requests.requestedRequiredAudio": "Required: {{languages}}",
  "requests.requestedPreferredAudio": "Preferred: {{languages}}",
  "requests.requestedMonitorType": "Requested monitoring",
  "requests.libraryDefaultProfile": "Library default",
  "requests.updated": "Updated",
  "requests.status.pending": "Pending",
  "requests.status.approved": "Approved",
  "requests.status.canceled": "Canceled",
  "status.requestApproved": "Approved {{name}}.",
  "status.requestApprovedSearchFailed":
    "Approved {{name}}, but the wanted search was not queued: {{error}}",
  "status.requestDismissed": "Dismissed request for {{name}}.",
  "status.requestUpdated": "Updated request for {{name}}.",
  "status.requestCanceled": "Canceled request for {{name}}.",
  "wanted.title": "Wanted Items",
  "wanted.refreshing": "Refreshing…",
  "wanted.filterTitle": "Title filter",
  "wanted.filterTitlePlaceholder": "Filter titles…",
  "wanted.totalCount": "{{count}} items",
  "wanted.colTitle": "Title",
  "wanted.colType": "Type",
  "wanted.colStatus": "Status",
  "wanted.colConvergence": "Convergence",
  "wanted.colLastSearch": "Last search",
  "wanted.colIndexers": "Indexers",
  "wanted.convergence.searching": "Searching {{covered}}/{{routed}}",
  "wanted.convergence.converged": "Watching RSS",
  "wanted.convergence.convergedHint":
    "Searched all indexers — new releases arrive via RSS. Run a search to re-check.",
  "wanted.convergence.deferred": "Waiting on indexer quota",
  "wanted.convergence.deferredHint":
    "All remaining indexers are cooling down or out of quota; searching resumes automatically.",
  "wanted.convergence.queuedHot": "Queued · recent",
  "wanted.convergence.queuedCold": "Queued · long tail",
  "wanted.searchJobStarted": "Search started.",
  "wanted.searchJobProgress":
    "{{processed}}/{{total}} search steps completed. {{title}}",
  "wanted.searchNoEligibleWork":
    "No monitored items need downloading or upgrading.",
  "wanted.searchNoAcceptableReleases":
    "Search completed; no acceptable releases found.",
  "wanted.searchSnapshotMissing":
    "The search response was incomplete. Check Activity before trying again.",
  "wanted.searchInvalidSeason":
    "This season could not be identified. Refresh the title and try again.",
  "wanted.searchJobComplete":
    "Search finished: {{processed}} searched, {{grabbed}} grabbed, {{failed}} failed.",
  "wanted.searchJobCancelled":
    "Search cancelled after {{processed}} item(s); {{grabbed}} grabbed.",
  "wanted.colPhase": "Phase",
  "wanted.colLatestDecision": "Latest decision",
  "wanted.colScore": "Score",
  "wanted.searchNow": "Search now",
  "wanted.pause": "Pause",
  "wanted.resume": "Resume",
  "wanted.actionRecoverMismatch": "Recover mismatch",
  "wanted.status.wanted": "Wanted",
  "wanted.status.grabbed": "Grabbed",
  "wanted.status.completed": "Completed",
  "wanted.status.paused": "Paused",
  "wanted.type.movie": "Movie",
  "wanted.type.episode": "Episode",
  "wanted.type.seriesMovie": "Series movie",
  "wanted.decision.eligible": "Eligible",
  "wanted.decision.titleMismatch": "Title mismatch",
  "wanted.decision.titleYearMismatch": "Different year",
  "wanted.decision.episodicReleaseForMovie": "Episodes, not a movie",
  "wanted.decision.episodeMismatch": "Episode mismatch",
  "wanted.decision.categoryMismatch": "Category mismatch",
  "wanted.decision.ambiguousIdentity": "Ambiguous identity",
  "wanted.decision.qualityBlocked": "Quality blocked",
  "wanted.decision.episodeAvailabilityBlocked": "Waiting for air date",
  "wanted.decision.minimumSeeders": "Too few seeders",
  "wanted.decision.packBelowMissingThreshold": "Pack below missing threshold",
  "wanted.decision.packForSingleEpisode": "Pack for a single episode",
  "wanted.decision.upgradeRejected": "Upgrade rejected",
  "wanted.decision.pendingDelay": "Pending delay",
  "wanted.decision.alreadyActive": "Already active",
  "wanted.decision.queuedItemBlocksUpgrade": "Waiting for the current download",
  "wanted.decision.acceptInitial": "Accept initial",
  "wanted.decision.acceptUpgrade": "Accept upgrade",
  "wanted.decision.rejectInsufficientDelta": "Insufficient delta",
  "wanted.decision.rejectCooldown": "Cooldown",
  "wanted.decision.rejectNotAllowed": "Not allowed",
  "wanted.loadingDecisions": "Loading release decisions…",
  "wanted.noDecisions": "No release decisions recorded yet.",
  "wanted.standby": "Standby · {{count}}",
  "wanted.standbyTooltip":
    "{{count}} saved candidates will be tried if the current grab fails.",
  "wanted.standbyScopeNote":
    "Counts rows keyed to this scope; season packs are counted on the season's anchor episode.",
  "wanted.loadingStandby": "Loading saved candidates…",
  "wanted.standbyCandidates": "Standby candidates · {{count}}",
  "wanted.downloadStandby": "Download",
  "wanted.downloadStandbyLabel": "Download {{name}}",
  "wanted.standbyConflictTitle": "Downloads already in progress",
  "wanted.standbyConflictDescription":
    "Queue {{name}} alongside these downloads, or cancel them and queue it instead.",
  "wanted.standbyQueue": "Queue",
  "wanted.standbyQueuedRefreshFailed":
    "The release was queued, but the list could not be refreshed. Refresh the page to see the current status.",
  "wanted.standbyCancelAndQueue": "Cancel and queue",
  "wanted.standbyQueuedCancelFailed":
    "The release was queued, but {{count}} conflicting download(s) could not be cancelled and are still running.",
  "wanted.standbyRank": "Rank {{rank}}",
  "wanted.standbyIndexer": "Indexer",
  "wanted.standbySize": "Size",
  "wanted.standbySeeders": "Seeders",
  "wanted.standbyScore": "Score",
  "wanted.standbyAge": "Age",
  "wanted.seasonPack": "Season pack",
  "wanted.noStandbyCandidates": "no standby candidates",
  "wanted.noItems": "No wanted items found.",
  "wanted.context.movie": "Movie wanted item",
  "wanted.context.episode": "Episode wanted item",
  "wanted.context.seasonEpisode": "Season {{seasonNumber}} episode wanted item",
  "wanted.context.seriesMovie": "Series movie wanted item",
  "wanted.prev": "Previous",
  "wanted.next": "Next",
  "wanted.timeNow": "now",
  "wanted.timeHoursMinutes": "{{hours}}h {{minutes}}m",
  "wanted.timeMinutes": "{{minutes}}m",
  "wanted.decRelease": "Release",
  "wanted.decDecision": "Decision",
  "wanted.decScore": "Score",
  "wanted.decDelta": "Delta",
  "wanted.decSize": "Size",
  "wanted.decDate": "Date",
  "wanted.scoreBreakdown": "Scoring breakdown",
  "wanted.tabWanted": "Wanted Items",
  "wanted.tabCutoff": "Cutoff Unmet",
  "wanted.tabWaiting": "Waiting",
  "waiting.title": "Waiting for Availability",
  "waiting.noItems": "No monitored movies are waiting to become available.",
  "cutoff.title": "Upgrades",
  "cutoff.searchAll": "Search All",
  "cutoff.searchProgress": "Searching {{current}} of {{total}}…",
  "cutoff.colTitleEpisode": "Title / Episode",
  "cutoff.colCurrentQuality": "Current",
  "cutoff.colTargetQuality": "Target",
  "cutoff.noItems":
    "All monitored movies and episodes meet their quality profile cutoff.",
  "cutoff.totalCount": "{{count}} items below cutoff",
  "cutoff.filterFacet": "Type",
  "cutoff.allFacets": "All types",
  "settings.notifications": "Notifications",
  "settings.notificationChannels": "Channels",
  "settings.notificationSubscriptions": "Subscriptions",
  "settings.notificationChannelCreate": "Add Channel",
  "settings.notificationChannelCreateNew": "Create new channel",
  "settings.notificationChannelUpdate": "Update Channel",
  "settings.notificationSubscriptionCreate": "Add Subscription",
  "settings.notificationSubscriptionCreateNew": "Create new subscription",
  "settings.notificationSubscriptionUpdate": "Update Subscription",
  "settings.notificationChannelConfirmDiscardTitle":
    "Discard current channel edits?",
  "settings.notificationChannelConfirmDiscardDescription":
    "Your current notification channel edits will be lost.",
  "settings.notificationSubscriptionConfirmDiscardTitle":
    "Discard current subscription edits?",
  "settings.notificationSubscriptionConfirmDiscardDescription":
    "Your current notification subscription edits will be lost.",
  "settings.notificationNoChannels": "No notification channels configured.",
  "settings.notificationNoSubscriptions":
    "No notification subscriptions configured.",
  "settings.notificationEventType": "Event Type",
  "settings.notificationScope": "Scope",
  "settings.notificationScope.global": "Global",
  "settings.notificationScope.facet": "Facet",
  "settings.notificationScope.title": "Title",
  "settings.notificationScopeId": "Scope ID",
  "settings.notificationScopeIdPlaceholderTitle": "Title ID",
  "settings.notificationChannel": "Channel",
  "settings.notificationTest": "Test",
  "settings.notificationTestSuccess": "Test notification sent successfully.",
  "settings.notificationTestFailed": "Test notification failed.",
  "settings.notificationProviderType": "Provider type",
  "settings.notificationNoProviders":
    "No notification plugins installed. Install a notification plugin from the Plugins page first.",
  "settings.notificationJellyfinSubscriptionHint":
    "Import Complete is the usual post-import Jellyfin / Silo scan trigger. Only Jellyfin / Silo events that can refresh the library are available here.",
  "settings.notificationEvent.grab": "Grabbed Release",
  "settings.notificationEvent.download": "Download Failed",
  "settings.notificationEvent.upgrade": "Upgrade Imported",
  "settings.notificationEvent.importComplete": "Import Completed",
  "settings.notificationEvent.importRejected": "Import Rejected",
  "settings.notificationEvent.rename": "File Renamed",
  "settings.notificationEvent.titleAdded": "Title Added",
  "settings.notificationEvent.titleDeleted": "Title Deleted",
  "settings.notificationEvent.titleMoved": "Title Moved",
  "settings.notificationEvent.fileDeleted": "File Deleted",
  "settings.notificationEvent.fileDeletedForUpgrade":
    "File Deleted For Upgrade",
  "settings.notificationEvent.fileRestored": "File Restored",
  "settings.notificationEvent.postProcessingCompleted":
    "Post-Processing Completed",
  "settings.notificationEvent.subtitleDownloaded": "Subtitle Downloaded",
  "settings.notificationEvent.subtitleSearchFailed": "Subtitle Search Failed",
  "settings.notificationEvent.mediaRequestSubmitted": "Media Request Submitted",
  "settings.notificationEvent.mediaRequestApproved": "Media Request Approved",
  "settings.notificationEvent.mediaRequestRejected": "Media Request Rejected",
  "settings.notificationEvent.mediaRequestCanceled": "Media Request Canceled",
  "settings.notificationEvent.healthIssue": "Health Issue",
  "settings.notificationEvent.healthRestored": "Health Restored",
  "settings.notificationEvent.applicationUpdate": "Application Update",
  "settings.notificationEvent.manualInteractionRequired":
    "Manual Interaction Required",
  "settings.notificationEvent.test": "Test Notification",
  "settings.notificationEvent.listTitleAdded": "List Added Title",
  "settings.notificationEvent.listRequestSubmitted": "List Request Submitted",
  "settings.notificationEvent.listItemHeld": "List Item Held",
  "settings.notificationEvent.listTitleLeft": "Title Left List",
  "settings.notificationEvent.listSyncFailed": "List Sync Failed",
  "settings.notificationEvent.listUnfollowed": "List Unfollowed",
  "status.notificationChannelCreated": "Notification channel saved.",
  "status.notificationChannelUpdated": "Notification channel updated.",
  "status.notificationChannelDeleted": "Deleted notification channel {{name}}.",
  "status.notificationSubscriptionCreated": "Notification subscription saved.",
  "status.notificationSubscriptionUpdated":
    "Notification subscription updated.",
  "status.notificationSubscriptionDeleted":
    "Notification subscription deleted.",
  "status.editingNotificationChannel": "Editing channel {{name}}",
  "status.deletingNotificationChannel": "Delete notification channel {{name}}?",
  "status.editingNotificationSubscription": "Editing subscription",
  "status.deletingNotificationSubscription":
    "Delete this notification subscription?",
  "wanted.tabPending": "Pending",
  "pending.title": "Pending Releases",
  "pending.noItems": "No pending releases.",
  "pending.colRelease": "Release",
  "pending.colScore": "Score",
  "pending.colSize": "Size",
  "pending.colIndexer": "Indexer",
  "pending.colAddedAt": "Added",
  "pending.colDelayUntil": "Available",
  "pending.colReason": "Reason",
  "pending.colRole": "Role",
  "pending.role.primary": "Primary",
  "pending.role.fallback": "Fallback",
  "pending.status.needsReview": "Needs review",
  "pending.phase.needsReview": "Review",
  "pending.forceGrab": "Grab now",
  "pending.dismiss": "Dismiss",
  "pending.grabbed": "Release grabbed.",
  "pending.grabRejected":
    "Grab rejected — the release is blocked or unavailable.",
  "pending.dismissed": "Release dismissed.",
  "setup.welcomeTitle": "Welcome to Scryer",
  "setup.welcomeDescription":
    "Let's configure the essentials to get you started.",
  "setup.freshSetup": "Set up from scratch",
  "setup.freshSetupDescription":
    "Configure media paths, install providers like qBittorrent, and add clients and indexers step by step.",
  "setup.importSetup": "Import from Sonarr / Radarr",
  "setup.importSetupDescription":
    "Bring your existing configuration into Scryer.",
  "setup.restoreSetup": "Restore from Backup",
  "setup.restoreSetupDescription":
    "Upload a Scryer backup bundle and restore this fresh instance.",
  "setup.stepAppearance": "Appearance",
  "setup.appearanceTitle": "Choose your look",
  "setup.appearanceDescription":
    "Pick a style and colors for your account. You can change them any time in your profile.",
  "setup.stepPrivacy": "Privacy",
  "setup.privacyTitle": "Your privacy",
  "setup.privacyDescription":
    "Your media files stay on your server. These choices control what Scryer sends to other services. All three options can be changed later in Settings.",
  "setup.privacyPolicyLink": "Read the Scryer privacy policy",
  "setup.privacyDiscoveryIs":
    "Only sends metadata IDs (TMDB, TVDB, AniDB and similar) for the titles in your libraries to the Scryer metadata gateway, so Discovery can recommend titles like the ones you have.",
  "setup.privacyDiscoveryIsNot":
    "The data is processed anonymously and is not kept. The gateway holds it only while it builds your recommendations, then deletes it. It never includes personally identifying information.",
  "setup.privacySrrdbIs":
    "When a SABnzbd or NZBGet download has scrambled file names, Scryer sends each video file's checksum and size to srrdb.com to find its real name.",
  "setup.privacySrrdbIsNot":
    "It does not send file names, paths or anything else about your library, and it never renames your files.",
  "setup.privacyDiscdbIs":
    "When an automatic import is a Blu-ray disc folder, Scryer sends a fingerprint made from the sizes of the disc's video files to TheDiscDB to find which title on the disc is the film.",
  "setup.privacyDiscdbIsNot":
    "It does not send file names, paths or anything else about your library or the disc.",
  "setup.stepPersona": "Persona",
  "setup.stepMediaPaths": "Media Paths",
  "setup.stepPlugins": "Plugins",
  "setup.stepDownloadClient": "Download Client",
  "setup.stepIndexer": "Indexer",
  "setup.stepSummary": "Summary",
  "setup.stepConnect": "Connect",
  "setup.stepRestore": "Restore",
  "setup.restoreTitle": "Restore from a backup bundle",
  "setup.restoreDropTargetTitle": "Drag and drop a backup bundle here",
  "setup.restoreDropTargetFormats":
    "Only encrypted .enc backups are supported.",
  "setup.restoreSelectFile": "Select file",
  "setup.restoreClearFile": "Clear selection",
  "setup.restoreNoFile": "Choose a backup bundle to continue.",
  "setup.restorePasswordRequired":
    "Enter the bundle password before continuing.",
  "setup.restoreInspect": "Inspect bundle",
  "setup.restoreApply": "Restore now",
  "setup.restoreChooseAnother": "Choose another bundle",
  "setup.restoreSummaryTitle": "Bundle contents",
  "setup.restoreConfirmDescription":
    "This replaces the fresh setup database, writes restored instance secrets, and restarts Scryer into the restored instance.",
  "setup.restoreRefusal.deadlineExceeded":
    "The restore ran past its one-hour limit and was stopped safely. Try again.",
  "setup.restoreRefusal.maintenanceActive":
    "A restore or recovery is already in progress. Wait for it to finish.",
  "setup.restoreRefusal.interrupted":
    "The restore was interrupted before it finished. Try again.",
  "setup.restoreRefusal.attemptNotFound":
    "This restore attempt no longer exists. Start the restore again.",
  "setup.restoreRefusal.recoveryRequired":
    "The restore could not be confirmed safe. Check the server logs before trying again.",
  "setup.restoreRefusal.operationInvalid":
    "Restore requests must be sent on their own. Reload the page and try again.",
  "setup.restoreRefusal.restartFailed":
    "The restore was prepared, but Scryer could not restart into it. Retry restore runs the restart again without staging the backup twice, or restart Scryer to finish.",
  "setup.restoreCreatedAt": "Created",
  "setup.restoreSourceVersion": "Source version",
  "setup.restoreSourceEngine": "Source engine",
  "setup.restoreMigrationKey": "Source migration key",
  "setup.restoreTotalRows": "Total rows",
  "setup.personaTitle": "Quality Preferences",
  "setup.personaDescription":
    "Pick a starting point for each content type. These are only the basics: every quality profile can be tuned in detail later in Settings → Quality Profiles.",
  "setup.facetMovies": "Movies",
  "setup.facetSeries": "Series",
  "setup.facetAnime": "Anime",
  "setup.qualityTarget": "Quality",
  "setup.scoringFocus": "Persona",
  "setup.personaBalancedDesc":
    "Sensible defaults for most setups. Good quality without chasing remux releases.",
  "setup.personaAudiophileDesc":
    "Maximum fidelity. Prioritizes BluRay, remux, lossless audio, HDR, and large files.",
  "setup.personaEfficientDesc":
    "Best quality per GB. Prefers x265, WEB-DL, compact encodes.",
  "setup.personaCompatibleDesc":
    "Plays on everything. H.264 over H.265, avoids Dolby Vision, broad device support.",
  "setup.pluginsTitle": "Install providers you want to use",
  "setup.pluginsDescription":
    "Some services, like qBittorrent, are added as plugins before they can be configured in Scryer.",
  "setup.pluginsBuiltInTitle": "Already included",
  "setup.pluginsBuiltInDescription":
    "NZBGet and SABnzbd are ready to configure without installing anything extra.",
  "setup.pluginsAvailableHint":
    "Install the official plugins you plan to use on this host. You can still change them later in Settings.",
  "setup.pluginsNoneFound":
    "No plugins were found. Refresh the registry or continue with built-in providers.",
  "setup.recommendedHeading": "Recommended",
  "setup.recommendedHint":
    "The plugins most setups need. Install the ones that match how you use Scryer.",
  "setup.recommendedArchiveTitle": "Archive Extraction",
  "setup.recommendedArchiveReason":
    "Install if you use torrents or download subtitles. Both often arrive packed in RAR or ZIP archives.",
  "setup.recommendedQbittorrentTitle": "qBittorrent",
  "setup.recommendedSubtitlesTitle": "Subtitles",
  "setup.recommendedSubtitlesReason":
    "Install if Scryer manages your subtitles. Enhanced Sync lines subtitles up with your video, OpenSubtitles covers movies and TV, and Jimaku and AnimeTosho cover anime.",
  "setup.recommendedAdvancedIndexersTitle": "Advanced indexers",
  "setup.recommendedAdvancedIndexersReason":
    "Install if you use Prowlarr's more complex indexers, the ones built on its Cardigann engine.",
  "setup.recommendedMediaServerTitle": "Media server",
  "setup.recommendedMediaServerReason":
    "Refreshes your media server when Scryer imports something. Pick the one you use.",
  "setup.rulePacksHeading": "Rule packs",
  "setup.rulePacksHint":
    "Community scoring rules that help Scryer pick the best release. You can adjust them later in Settings → Rules.",
  "setup.rulePackTrashTitle": "TRaSH Guides",
  "setup.rulePackTrashReason":
    "Scores releases by the TRaSH Guides' recommendations for release groups, audio, HDR, size and unwanted releases.",
  "setup.rulePackSeadexTitle": "SeaDex",
  "setup.rulePackSeadexReason":
    "Turn on if you collect anime. Prefers the releases SeaDex lists as the best available.",
  "setup.rulePackUnavailable":
    "Not available right now. Refresh the registry to try again.",
  "setup.otherPluginsHeading": "More plugins",
  "setup.mediaPathsTitle": "Where is your media stored?",
  "setup.mediaPathsDescription":
    "Set the root folders where Scryer will organize your movies and series.",
  "setup.moviesPath": "Movies path",
  "setup.seriesPath": "Series path",
  "setup.animePath": "Anime path",
  "setup.optional": "(optional)",
  "setup.browse": "Browse",
  "setup.addMediaFolder": "Add folder",
  "setup.removeMediaFolder": "Remove folder",
  "setup.mediaPathsNoneChosen":
    "No folders chosen, so this library keeps the folders it has.",
  "setup.mediaPathNotReachable": "Not reachable yet",
  "setup.mediaPathsNotReachableWarning":
    "Some media paths are not reachable yet. They were saved and can be changed later in Settings.",
  "setup.mediaPathsStoredRootsLoaded":
    "Your libraries' saved folders have loaded and replaced the list. Review the folders, then press Next again.",
  "setup.mediaPathsVerificationUnavailable":
    "Could not verify these paths. You can continue and change them later in Settings.",
  "setup.downloadClientTitle": "Add a download client",
  "setup.downloadClientDescription":
    "Scryer sends downloads to your preferred client. Plugins installed in the previous step will appear here.",
  "setup.weaverHook":
    "Never heard of Weaver? It's the best Usenet and torrent downloader available, and it's made to work with Scryer.",
  "setup.weaverHookLink": "Check it out",
  "setup.indexerTitle": "Add an indexer",
  "setup.indexerDescription":
    "Indexers provide the release database Scryer searches.",
  "setup.summaryTitle": "You're all set",
  "setup.summaryDescription":
    "Here's what you configured. You can change any of these later in Settings.",
  "setup.summaryPersona": "Persona",
  "setup.summaryMediaPaths": "Media paths",
  "setup.summaryDownloadClient": "Download client",
  "setup.summaryIndexer": "Indexer",
  "setup.next": "Next",
  "setup.back": "Back",
  "setup.finish": "Finish Setup",
  "setup.importOnly": "Import only",
  "setup.importAndScan": "Import & Scan",
  "setup.connectionSuccess": "Connection successful",
  "setup.connectionFailed": "Connection failed",
  "setup.saved": "Saved",
  "setup.required": "This field is required",
  "setup.skip": "Skip",
  "setup.skipSetup": "Skip setup entirely",
  "setup.skipping": "Skipping…",
  "setup.findApiKey": "Find your API key",
  "setup.connectAndScan": "Connect & Scan",
  "setup.connectError": "Connection failed",
  "setup.connected": "connected",
  "setup.notSupported": "Not supported",
  "setup.importing": "Importing…",
  "setup.summaryImportedClients": "Download clients imported",
  "setup.summaryImportedIndexers": "Indexers imported",
  "setup.monitorWarmupTitle": "Preparing monitored-state import",
  "setup.monitorWarmupDescription":
    "Scryer is pulling monitored status in the background so the final import step is faster.",
  "setup.monitorWarmupQueued": "Waiting for progress details…",
  "setup.monitorWarmupLoadingIndexers": "Discovering indexers",
  "setup.monitorWarmupLoadingMovies": "Loading movies",
  "setup.monitorWarmupLoadingSeries": "Loading series",
  "setup.monitorWarmupLoadingEpisodes": "Loading episodes",
  "setup.monitorWarmupBuildingSnapshot": "Building snapshot",
  "setup.monitorWarmupReady": "Ready",
  "setup.monitorWarmupFailed":
    "Background preparation hit an error. Scryer will retry when you start the import.",
  "setup.monitorWarmupCanceled":
    "Background preparation was canceled. Scryer will restart it if needed.",
  "setup.importFinalizeFailed":
    "Scryer could not finish preparing monitored state for this import.",
  "setup.apiKeyMasked":
    "Sonarr/Radarr hides this API key. Enter it manually to continue importing:",
  "setup.stepLibraries": "Libraries",
  "setup.stepQuality": "Quality",
  "setup.stepSources": "Sources",
  "setup.continue": "Continue",
  "setup.finishImport": "Finish import",
  "setup.connectMultiTitle": "Connect to Sonarr, Radarr & Prowlarr",
  "setup.connectMultiDescription":
    "Add the URL and API key for every instance Scryer should pull from. Connect more than one of each — at least one is required.",
  "setup.librariesTitle": "Libraries & mapping",
  "setup.librariesDescription":
    "Create a library for each way you want to sort content, then map every source root into it.",
  "setup.qualityPersonaTitle": "Quality & persona",
  "setup.qualityPersonaDescription":
    "Pick the quality profile and tuning persona for every library you mapped.",
  "setup.sourcesTitle": "Clients & indexers",
  "setup.sourcesDescription":
    "Choose which download clients and indexers to bring across.",
  "setup.importReadyTitle": "Ready to import",
  "setup.importReadyDescription":
    "Review everything before Scryer pulls it in.",
  "setup.addInstance": "Add {{product}}",
  "setup.instanceName": "Instance name",
  "setup.unnamedInstance": "Unnamed instance",
  "setup.removeInstance": "Remove instance",
  "setup.testing": "Testing…",
  "setup.couldntConnect": "Couldn’t connect",
  "setup.enterUrlAndKey": "Enter URL & API key to verify",
  "setup.apiKeyHelpHint": "Settings → General",
  "setup.secretDraftOtherUserWarning":
    "Another user has a saved import draft. Entering your own keys here will replace their saved credentials.",
  "setup.sourceRoots": "Source roots",
  "setup.addSourceRoot": "Add source root",
  "setup.chooseFolder": "Choose folder…",
  "setup.unmappedCountOne": "1 unmapped",
  "setup.unmappedCountMany": "{{count}} unmapped",
  "setup.allRootsMapped":
    "All source roots mapped — drag one back here to unassign",
  "setup.dragRootIntoLibrary": "Drag each root into a library",
  "setup.dropRootsHere": "Drop roots here",
  "setup.removeSourceRoot": "Remove source root",
  "setup.manualRootPathAria": "Manual source root path",
  "setup.renameLibraryAria": "Rename {{name}}",
  "setup.previewLoading": "Loading source roots from your instances…",
  "setup.previewError": "Couldn’t load source roots.",
  "setup.retry": "Retry",
  "setup.noCompatibleLibrary": "No compatible library yet.",
  "setup.createFacetLibrary": "Create a {{facet}} library",
  "setup.addLibrary": "Add library",
  "setup.newLibraryFor": "New library for…",
  "setup.cancel": "Cancel",
  "setup.renameLibrary": "Rename",
  "setup.renameInstance": "Rename",
  "setup.deleteLibrary": "Delete library",
  "setup.remap": "Remap",
  "setup.assignToLibrary": "Assign to library",
  "setup.moveToAnotherLibrary": "Move to another library",
  "setup.assignSheetTitle": "Assign to library",
  "setup.moveToUnassigned": "Move to unassigned",
  "setup.noPathSet": "(no path set)",
  "setup.remapTitle": "Remap path",
  "setup.remapExplain":
    "Scryer keeps the path {{instance}} reports as provenance, so it can re-apply monitored status correctly. If those files live at a different path on the Scryer host, set it below.",
  "setup.remapAsReported": "As reported by source",
  "setup.remapScryerHostPath": "Path on Scryer host",
  "setup.remapResetToSource": "Reset to source",
  "setup.remapSave": "Save remap",
  "setup.mappedPathValidationChecking":
    "Checking that Scryer can access every mapped source path…",
  "setup.invalidMappedPathTitle": "Scryer can’t access this mapped source path",
  "setup.invalidMappedPathsTitle":
    "Scryer can’t access {{count}} mapped source paths",
  "setup.invalidMappedPathsHelp":
    "These roots are assigned, but their paths are not visible to Scryer. Remap each one to the equivalent folder on the Scryer host before continuing.",
  "setup.remapInvalidRootAria": "Remap {{name}} from {{path}}",
  "setup.library": "Library",
  "setup.qualityProfile": "Quality profile",
  "setup.persona": "Persona",
  "setup.qualityNoLibraries":
    "Map at least one source root to a library to set its quality.",
  "setup.persona.balanced.name": "Balanced",
  "setup.persona.balanced.desc": "Solid quality at a reasonable size",
  "setup.persona.audiophile.name": "Audiophile",
  "setup.persona.audiophile.desc": "Maximum fidelity, larger files",
  "setup.persona.efficient.name": "Efficient",
  "setup.persona.efficient.desc": "Smaller encodes, save disk",
  "setup.persona.compatible.name": "Compatible",
  "setup.persona.compatible.desc": "Direct-play friendly, wide support",
  "setup.downloadClients": "Download clients",
  "setup.indexers": "Indexers",
  "setup.merged": "MERGED",
  "setup.from": "FROM",
  "setup.passwordRequired": "Password is required.",
  "setup.indexerApiKeyHelpLink": "Find your indexer’s API key",
  "setup.provenanceSource": "Source",
  "setup.provenanceScryer": "Scryer",
  "setup.sourcesLoading": "Loading clients and indexers…",
  "setup.duplicatesMerged": "Duplicates merged across instances",
  "setup.summaryLibraries": "Libraries",
  "setup.summaryLibrariesDetail": "Across Movies, Series and Anime",
  "setup.summaryInstancesConnected": "Instances connected",
  "setup.summaryInstancesConnectedDetail":
    "{{sonarr}} Sonarr · {{radarr}} Radarr",
  "setup.summaryRootsMapped": "Source roots mapped",
  "setup.summaryRootsMappedDetail": "Routed to a Scryer library",
  "setup.summaryPathsRemapped": "Paths remapped",
  "setup.summaryPathsRemappedDetail": "Provenance kept for monitored status",
  "setup.summaryClientsMerged": "Merged across instances",
  "setup.summaryIndexersEnabled": "Supported & enabled",
  "setup.sourceImportProgress": "Importing sources",
  "setup.sourceImportInvalidRequest":
    "A selected source is unavailable. Refresh source discovery and select it again.",
  "setup.sourceImportSelectionChanged":
    "Submitted source selections are fixed. Retry failed sources from Summary.",
  "setup.sourceImportNotOwned":
    "This source import is unavailable to your account.",
  "setup.sourceImportQueueFull":
    "Source import capacity is full. Try again after another import finishes.",
  "setup.sourceImportActive": "This source import is still running.",
  "setup.sourceImportNotRetryable":
    "Only failed or interrupted sources can be retried or skipped.",
  "setup.sourceImportUnresolved":
    "Retry or explicitly skip unresolved sources before finishing setup.",
  "setup.sourceImportCredentialRequired":
    "Enter the source credential before continuing.",
  "setup.sourceImportConfigConflict":
    "The reserved configuration changed. Review the source before retrying.",
  "setup.sourceImportSourceNotReady":
    "Wait for source discovery to finish before continuing.",
  "setup.sourceImportResume": "Reconnect to progress",
  "setup.sourceImportLoading": "Loading source import progress",
  "setup.sourceImportCredential": "Corrected credential for {{name}}",
  "setup.sourceImportRetry": "Retry failed sources",
  "setup.sourceImportSkip": "Skip this source",
  "setup.sourceImportItemFailed":
    "Check the connection and credentials, then retry or skip.",
  "setup.sourceImportState.queued": "Queued",
  "setup.sourceImportState.installing": "Installing provider",
  "setup.sourceImportState.checking": "Checking connection",
  "setup.sourceImportState.saving": "Saving configuration",
  "setup.sourceImportState.succeeded": "Imported",
  "setup.sourceImportState.failed": "Failed",
  "setup.sourceImportState.interrupted": "Interrupted",
  "setup.sourceImportState.skipped": "Skipped",
  "setup.fetchingMonitoredStatus": "Fetching monitored status…",
  "setup.fetchingMonitoredStatusDetail":
    "Pulling each title’s monitored state from your instances in the background.",
  "setup.monitoredStatusSynced": "Monitored status synced",
  "setup.monitoredStatusSyncedDetail":
    "Every title’s monitored state was pulled from your instances.",
  "setup.importGateHint":
    "Import can’t finish until the monitored-status sync completes.",
  "setup.importGateDoneHint": "Done — you can finish import now.",
  "setup.titlesFetched": "{{fetched}} / {{total}} titles",
  "setup.importWarmupFailedTitle": "Monitored-status sync failed",
  "setup.importWarmupFailedDetail":
    "Scryer couldn’t finish pulling monitored state from your instances. Check the connections and try again.",
  "setup.importWarmupRetrying": "Restarting sync…",
  "setup.importWarmupSessionExpiredTitle": "Import preparation expired",
  "setup.importWarmupSessionExpired":
    "Your import preparation is no longer available — Scryer may have restarted, or it sat idle too long. Reconnect to your instances to start a fresh import.",
  "setup.importReconnect": "Reconnect",
  "setup.applyingImport": "Applying import…",
  "setup.applyingImportDetail":
    "Writing the imported monitored state into your libraries. This keeps running if you leave the page.",
  "setup.importApplied": "Import applied",
  "setup.importAppliedDetail":
    "Every imported title's monitored state was written to your libraries.",
  "setup.importFinalizeFailedTitle": "Finishing the import failed",
  "setup.importFileEvidence":
    "{{source}} supplied release details for {{direct}} files directly and {{history}} more using download history.",
  "setup.importFileEvidencePartial":
    "Some file details or download history could not be read. The scan will use the release details available.",
  "settings.libraryScanArrEvidence":
    "Release details came from Arr files for {{direct}} files and from linked history for {{history}} more. Conflicts skipped: {{conflicts}}.",
  "setup.titlesApplied": "{{applied}} / {{total}} titles",
  "setup.importUnmappedRootsNotice":
    "Some detected source folders still need a library. Go back to the Libraries step to map them before finishing.",
  "settings.runSetupWizard": "Run setup wizard",
  "history.title": "History",
  "history.empty": "No history events",
  "history.loadError": "History could not be loaded.",
  "history.retry": "Retry",
  "history.event": "Event",
  "history.initial": "Initial",
  "history.upgrade": "Upgrade",
  "history.prospectiveEpisodes": "Prospective Episodes",
  "history.titleColumn": "Title",
  "history.date": "Date",
  "history.actor": "Actor",
  "history.allEvents": "All Events",
  "history.eventTypes": "Event types",
  "history.eventTypesSelected": "{{count}} event types",
  "history.grabbed": "Grabbed",
  "history.downloadFailed": "Download Failed",
  "history.blocklisted": "Blocklisted",
  "history.scanned": "Scanned",
  "history.imported": "Imported",
  "history.importFailed": "Import Failed",
  "history.importSkipped": "Import Skipped",
  "history.importRejectedByRule": "Rejected by Rule",
  "history.downloadCompleted": "Downloaded",
  "history.fileUpgraded": "Upgraded",
  "history.fileRecycled": "Recycled",
  "history.fileDeleted": "Deleted",
  "history.fileRestored": "Restored",
  "history.markedBad": "Marked bad",
  "history.fileRenamed": "Renamed",
  "history.titleMoved": "Moved",
  "history.rematched": "Rematched",
  "history.seedingStarted": "Seeding",
  "history.seedingCompleted": "Seeding done",
  "history.subtitleDownloaded": "Subtitle downloaded",
  "history.subtitleFailed": "Subtitle failed",
  "history.subtitleDeleted": "Subtitle deleted",
  "history.subtitleBlocklisted": "Subtitle blocklisted",
  "history.downloadIgnored": "Ignored",
  "history.downloadMissing": "Not visible in client",
  "history.actions": "Actions",
  "history.expandDetails": "Expand event details",
  "history.collapseDetails": "Collapse event details",
  "history.collectionId": "Collection ID",
  "history.episodeCountSingle": "1 episode",
  "history.episodeCountMultiple": "{{count}} episodes",
  "history.unknownEvent": "Unknown",
  "history.noMore": "No more events",
  "history.pageRange": "{{start}}–{{end}}",
  "history.loadMore": "Load more",
  "history.placement": "Placement",
  "history.placementHardLink": "Hard linked",
  "history.placementCopy": "Copied",
  "history.placementSymlink": "Symlinked",
  "history.placementRenamed": "Moved into place",
  "history.placementAlreadyPresent": "Already in the library",
  "history.linkFallbackFailed": "Copied because the hard link failed",
  "history.linkFallbackNotPossible":
    "Copied because a hard link is not possible here",
  "history.linkFallbackUnverifiable":
    "Copied because the hard link could not be verified",
  "history.linkFallbackError": "error {{code}}",
  "indexerErrors.title": "Indexer error history",
  "indexerErrors.scopedTitle": "{{indexer}} — error history",
  "indexerErrors.history": "Error history",
  "indexerErrors.refresh": "Refresh",
  "indexerErrors.retry": "Retry",
  "indexerErrors.loading": "Loading indexer errors…",
  "indexerErrors.loadingResponse": "Loading the captured response…",
  "indexerErrors.loadMore": "Load more",
  "indexerErrors.noMore": "No more captured responses",
  "indexerErrors.loadError": "Indexer error history could not be loaded.",
  "indexerErrors.detailLoadError": "The captured response could not be loaded.",
  "indexerErrors.detailMissing":
    "This captured response is no longer available.",
  "indexerErrors.empty": "No indexer errors were recorded in the last 30 days.",
  "indexerErrors.retentionNotice":
    "Indexer errors are retained for 30 days. HTTP responses include captured headers and body; transport failures retain diagnostics only.",
  "indexerErrors.occurred": "Occurred",
  "indexerErrors.indexer": "Indexer",
  "indexerErrors.operation": "Operation",
  "indexerErrors.http": "HTTP",
  "indexerErrors.classification": "Classification",
  "indexerErrors.message": "Message",
  "indexerErrors.contentType": "Content type",
  "indexerErrors.providerCode": "Provider code {{code}}",
  "indexerErrors.expand": "Expand captured response",
  "indexerErrors.collapse": "Collapse captured response",
  "indexerErrors.response": "Captured HTTP response",
  "indexerErrors.noHttpResponse":
    "No HTTP response was received; this transport failure has diagnostic details only.",
  "indexerErrors.headers": "Response headers",
  "indexerErrors.noHeaders": "No response headers were captured.",
  "indexerErrors.body": "Response body",
  "indexerErrors.formatted": "Formatted",
  "indexerErrors.raw": "Raw",
  "indexerErrors.redacted": "[redacted before storage]",
  "indexerErrors.base64Value": "Base64",
  "indexerErrors.previewTruncated":
    "Preview limited to the first 1 MiB of {{size}}. Download the full body to inspect all captured bytes.",
  "indexerErrors.emptyBody": "The response body is empty.",
  "indexerErrors.binaryBody":
    "This {{size}} response is not valid UTF-8. Download it to inspect the captured bytes.",
  "indexerErrors.downloadFullBody": "Download full body",
  "settings.autoBackupsTitle": "Automatic backups",
  "settings.autoBackupsDisabledMissingKeyToastTitle":
    "Automatic backups were disabled",
  "settings.autoBackupsDisabledMissingKeyToastDescription":
    "Automatic backups now require a saved backup key. Open Backups to set a key and re-enable them.",
  "settings.autoBackupsDisabledMissingKeyToastAction": "Open Backups",
  "settings.autoBackupsTime": "Daily backup time",
  "settings.autoBackupsHour": "Hour",
  "settings.autoBackupsMinute": "Minute",
  "settings.autoBackupsNextRun": "Next automatic backup",
  "settings.autoBackupsNextRunNeedsKey": "Disabled (save password first)",
  "settings.autoBackupsKeyLabel": "Automatic backup key",
  "settings.autoBackupsKeyHelpLabel": "About the automatic backup key",
  "settings.autoBackupsSetKey": "Set automatic backup key",
  "settings.autoBackupsKeyAlreadySetHint": "(backup key already set)",
  "settings.autoBackupsKeyCleared": "Backup key cleared.",
  "settings.autoBackupsClearKeyTitle": "Clear backup key?",
  "settings.autoBackupsClearKeyConfirm":
    "The saved automatic backup key will be removed. Existing backups made with it still need it to restore.",
  "settings.autoBackupsClearKeyConfirmBackupsOff":
    "The saved automatic backup key will be removed and automatic backups will turn off until a new key is saved. Existing backups made with it still need it to restore.",
  "settings.autoBackupsKeyClearedBackupsOff":
    "Backup key cleared. Automatic backups are off until a new key is saved.",
  "settings.autoBackupsKeyHelp":
    "Leave the field blank to keep the existing saved key. Enter a new value of at least {{count}} non-whitespace characters to replace it.",
  "settings.autoBackupsKeyRequired":
    "Automatic backups require a saved backup key of at least {{count}} non-whitespace characters.",
  "settings.autoBackupsKeyTooShort":
    "Automatic backup keys must be at least {{count}} non-whitespace characters.",
  "settings.autoBackupsShowKey": "Show automatic backup key",
  "settings.autoBackupsHideKey": "Hide automatic backup key",
  "settings.autoBackupsSaved": "Automatic backup settings saved.",
  "settings.backupLocationTitle": "Backup location",
  "settings.backupLocationCustomPath": "Backup folder",
  "settings.backupLocationBrowse": "Browse",
  "settings.backupLocationEffectivePath": "Backups are saved to",
  "settings.backupLocationReset": "Use default",
  "settings.backupLocationResetTitle": "Use the default backup folder?",
  "settings.backupLocationResetConfirm":
    "New backups will be saved to {{path}}. Existing backups stay where they are and are hidden until you switch back.",
  "settings.backupLocationPickerTitle": "Select backup folder",
  "settings.backupLocationSaved": "Backup location saved.",
  "settings.backupsSavedTitle": "Saved backups",
  "settings.backupsEmpty": "No backups created yet.",
  "settings.backupsCreate": "Create backup",
  "settings.backupsCreateTitle": "Create backup bundle",
  "settings.backupsCreateDescription":
    "Protect this backup with a password. The same password is required during restore.",
  "settings.backupsConfirmPassword": "Confirm password",
  "settings.backupsPasswordMismatch": "Passwords do not match",
  "settings.backupsQueued": "Backup creation started in the background.",
  "settings.backupsDeletedCount": "Deleted {{count}} backup(s).",
  "settings.backupsDeleteFailedCount": "Failed to delete {{count}} backup(s).",
  "settings.backupsCreating": "Creating",
  "settings.backupsReady": "Ready",
  "settings.backupsInvalid": "Invalid",
  "settings.backupsFailed": "Failed",
  "settings.backupsEncrypted": "Encrypted",
  "settings.backupsPlaintext": "Plaintext",
  "settings.backupsManual": "Manual",
  "settings.backupsAutomatic": "Automatic",
  "settings.backupsDownload": "Download",
  "settings.backupsDelete": "Delete",
  "settings.backupsDeleteConfirm":
    "Delete this backup bundle from the server? Any downloaded copy will be unaffected.",
  "settings.backupsDeleteSelected": "Delete selected",
  "settings.backupsDeleteSelectedConfirm":
    "Delete {{count}} selected backup bundles from the server? Any downloaded copies will be unaffected.",
  "settings.backupsSelect": "Select {{name}}",
  "settings.backupsSelectAll": "Select all backups",
  "settings.unsavedBackupChangesTitle": "Unsaved backup settings",
  "settings.unsavedBackupChangesConfirm":
    "You have unsaved backup settings changes. Leave without saving?",
  "settings.recycleBin": "Recycle Bin",
  "settings.recycleBinEnabled": "Enable recycle bin",
  "settings.recycleBinEnabledHelp":
    "Deleted and replaced media files move into the recycle bin before permanent removal.",
  "settings.recycleBinEnabledReadonly":
    "Recycle bin status is controlled by users who can manage configuration.",
  "settings.recycleBinPath": "Recycle bin folder",
  "settings.recycleBinPathPlaceholder": ".scryer-recycle in each library root",
  "settings.recycleBinPathHelp":
    "Leave blank to use a .scryer-recycle folder inside each library root. A custom folder must be an absolute path outside every library root.",
  "settings.recycleBinPathFilesystemWarning":
    "Keep the folder on the same filesystem as your media. On a different filesystem, recycling copies each file and then deletes the original, which is slower and breaks hardlinks shared with your download client.",
  "settings.recycleBinPathExistingItems":
    "Changing the folder moves items that are already recycled into the new folder. An item that cannot be moved stays in the previous folder and is listed here after saving.",
  "settings.recycleBinRetentionDays": "Keep recycled files for (days)",
  "settings.recycleBinRetentionDaysHelp":
    "Recycled files are permanently deleted after this many days.",
  "settings.recycleBinRetentionDaysInvalid":
    "Enter a whole number of days from {{min}} to {{max}}.",
  "settings.recycleBinFreeSpaceEnabled":
    "Clear the oldest files when free space runs low",
  "settings.recycleBinFreeSpaceHelp":
    "While the recycle bin's disk has less free space than this, recycled files are permanently deleted, oldest first, until it has enough again. A file an upgrade replaced is only deleted while the library still has its replacement.",
  "settings.recycleBinFreeSpaceThreshold": "Keep this much free",
  "settings.recycleBinFreeSpaceUnit": "Unit",
  "settings.recycleBinFreeSpaceUnitPercent": "% of the disk",
  "settings.recycleBinFreeSpaceUnitGigabytes": "GB",
  "settings.recycleBinFreeSpaceThresholdInvalid":
    "Enter a whole number from 1 to {{max}}.",
  "settings.recycleBinEffectivePaths": "Deleted files currently go to:",
  "settings.recycleBinNoEffectivePaths": "No library roots are configured yet.",
  "settings.recycleBinValidationError":
    "Automatic cleanup is paused until this is fixed: {{error}}",
  "settings.recycleBinSection": "Manage recycled media files",
  "settings.recycleBinLibraryFilter": "Libraries",
  "settings.recycleBinEmpty": "The recycle bin is empty.",
  "settings.recycleBinNoManageableLibraries":
    "No libraries are available for recycle bin item management.",
  "settings.recycleBinRestore": "Restore",
  "settings.recycleBinDelete": "Delete",
  "settings.recycleBinEmptyAll": "Empty Recycle Bin",
  "settings.recycleBinEmptyConfirm":
    "Permanently delete {{count}} items in the current recycle bin view? This cannot be undone.",
  "settings.recycleBinReason": "Reason",
  "settings.recycleBinReasonUpgrade": "Upgrade",
  "settings.recycleBinReasonReplaced": "Replaced",
  "settings.recycleBinReasonDeleted": "Deleted",
  "settings.recycleBinReasonInvalid": "Invalid",
  "settings.recycleBinReasonLanguage": "Language",
  "settings.recycleBinReasonRuleBlocked": "Rule blocked",
  "settings.recycleBinSize": "Size",
  "settings.recycleBinRecycled": "Recycled",
  "settings.recycleBinScheduledDeletion": "Scheduled deletion",
  "settings.recycleBinFilterPlaceholder": "Filter by file or title name",
  "settings.recycleBinFilterAria":
    "Filter recycle-bin files by file or title name",
  "settings.recycleBinSelectedCount": "{{count}} selected",
  "settings.recycleBinRestoreSelected": "Restore selected",
  "settings.recycleBinDeleteSelected": "Delete selected",
  "settings.recycleBinClearSelection": "Clear selection",
  "settings.recycleBinNoFilterMatches":
    "No recycle-bin files match this filter.",
  "settings.recycleBinSelectAllFiltered":
    "Select all filtered recycle-bin files",
  "settings.recycleBinSelectTitle": "Select {{title}}",
  "settings.recycleBinSelectFile": "Select {{name}}",
  "settings.recycleBinUnassociatedFiles": "Unassociated files",
  "settings.recycleBinHistory": "Related title history",
  "settings.recycleBinHistoryFor": "Show related history for {{name}}",
  "settings.recycleBinHistoryEmpty":
    "No linked history is available in this instance. The title or events may be absent, or the entry may predate retained file and acquisition links.",
  "settings.recycleBinHistoryTruncated":
    "This summary shows up to 50 related events from the latest 5,000 acquisition and file events for the title. Older related history may not be included.",
  "settings.recycleBinFileCountOne": "{{count}} file",
  "settings.recycleBinFileCountOther": "{{count}} files",
  "settings.recycleBinBatchLimit":
    "Select at most {{count}} recycle-bin files at a time.",
  "settings.recycleBinRestoreQueuedOne":
    "Queued restore for {{count}} recycle-bin file.",
  "settings.recycleBinRestoreQueuedOther":
    "Queued restore for {{count}} recycle-bin files.",
  "settings.recycleBinDeleteQueuedOne":
    "Queued deletion for {{count}} recycle-bin file.",
  "settings.recycleBinDeleteQueuedOther":
    "Queued deletion for {{count}} recycle-bin files.",
  "settings.recycleBinRestoreSelectedTitle": "Restore recycle-bin files",
  "settings.recycleBinRestoreOccupiedOne":
    "{{count}} destination is occupied. Choose whether to keep both files or move the current file to the Recycle Bin before restoring.",
  "settings.recycleBinRestoreOccupiedOther":
    "{{count}} destinations are occupied. Choose whether to keep both files or move the current file to the Recycle Bin before restoring.",
  "settings.recycleBinRestoreDescriptionOne":
    "Restore {{count}} selected file to its original path.",
  "settings.recycleBinRestoreDescriptionOther":
    "Restore {{count}} selected files to their original paths.",
  "settings.recycleBinRestoreBadFileOne":
    "1 item is a file marked bad for its title.",
  "settings.recycleBinRestoreBadFileOther":
    "{{count}} items are files marked bad for their titles.",
  "settings.recycleBinRestoreClearBadFiles":
    "Restore them anyway and unmark them. This needs permission to manage those titles.",
  "settings.recycleBinDeleteSelectedConfirmOne":
    "Permanently delete {{count}} selected recycle-bin file. This cannot be undone.",
  "settings.recycleBinDeleteSelectedConfirmOther":
    "Permanently delete {{count}} selected recycle-bin files. This cannot be undone.",
  "settings.recycleBinKeepBothAndRestore": "Keep both and restore",
  "settings.recycleBinReplaceExistingAndRestore":
    "Replace existing and restore",
  "settings.recycleBinKeepBoth": "Keep both",
  "settings.recycleBinKeepBothDescription":
    "Restore conflicting files with a -restored suffix.",
  "settings.recycleBinReplaceExisting": "Replace existing",
  "settings.recycleBinReplaceExistingDescription":
    "Move each current file to the Recycle Bin, then restore the selected file in place.",
  "status.recycleBinSettingsSaved": "Recycle bin settings saved.",
  "settings.recycleBinRelocatedOne":
    "Moved {{count}} recycled item to the new folder.",
  "settings.recycleBinRelocatedOther":
    "Moved {{count}} recycled items to the new folder.",
  "settings.recycleBinRelocationFailedOne":
    "{{count}} recycled item could not be moved:",
  "settings.recycleBinRelocationFailedOther":
    "{{count}} recycled items could not be moved:",
  "status.recycleBinSettingsSavedWithRelocationFailures":
    "Recycle bin settings saved, but some recycled items could not be moved.",
  "appUpgrade.title": "Application upgrade",
  "appUpgrade.subtitle": "Version and upgrade management",
  "appUpgrade.upgradeNow": "Upgrade now",
  "appUpgrade.confirmTitle": "Upgrade application?",
  "appUpgrade.confirmDescription": "Upgrade to {{version}}?",
  "appUpgrade.confirmAction": "Start upgrade",
  "appUpgrade.restartNotice": "Scryer will restart during this upgrade.",
  "appUpgrade.uacNotice": "Windows will show a local elevation prompt.",
  "appUpgrade.startFailed": "Unable to start the upgrade.",
  "appUpgrade.targetChanged":
    "The available update changed. Review it and try again.",
  "appUpgrade.loading": "Loading upgrade status…",
  "appUpgrade.currentVersion": "Current version",
  "appUpgrade.availableVersion": "Available version",
  "appUpgrade.noUpdate": "No update available",
  "appUpgrade.installationKind": "Installation kind",
  "appUpgrade.managementOwner": "Upgrade manager",
  "appUpgrade.owner.inApp": "Scryer",
  "appUpgrade.owner.operator": "Operator",
  "appUpgrade.eligibility": "Upgrade eligibility",
  "appUpgrade.eligibility.eligible":
    "This installation can upgrade in the app.",
  "appUpgrade.eligibility.managed_by_docker":
    "This installation is managed by Docker.",
  "appUpgrade.eligibility.managed_by_homebrew":
    "This installation is managed by Homebrew.",
  "appUpgrade.eligibility.managed_by_winget":
    "This installation is managed by winget.",
  "appUpgrade.eligibility.windows_supervised":
    "This Windows installation is supervised externally.",
  "appUpgrade.eligibility.disabled_by_operator":
    "In-app upgrades were disabled by the operator.",
  "appUpgrade.eligibility.unsupported_layout":
    "This installation layout is not supported.",
  "appUpgrade.eligibility.install_dir_not_writable":
    "The installation directory is not writable.",
  "appUpgrade.eligibility.app_bundle_translocated":
    "macOS is running Scryer from a temporary copy. Move Scryer to your Applications folder and open it from there.",
  "appUpgrade.eligibility.app_bundle_read_only_volume":
    "Scryer is running from a read-only volume. Drag Scryer to your Applications folder and open it from there.",
  "appUpgrade.eligibility.app_bundle_not_tray_supervised":
    "This app was not started by the Scryer app, so it cannot be restarted after an upgrade.",
  "appUpgrade.eligibility.unknown": "Upgrade eligibility is unavailable.",
  "appUpgrade.rebootRequired": "Restart Windows to finish this upgrade.",
  "appUpgrade.activeRun": "Upgrade in progress",
  "appUpgrade.latestRun": "Latest upgrade",
  "appUpgrade.runStatusLabel": "Status: {{status}}",
  "appUpgrade.runStatus.queued": "Queued",
  "appUpgrade.runStatus.discovering": "Preparing",
  "appUpgrade.runStatus.running": "Running",
  "appUpgrade.runStatus.completed": "Completed",
  "appUpgrade.runStatus.warning": "Completed with warnings",
  "appUpgrade.runStatus.failed": "Failed",
  "appUpgrade.phase.checking": "Checking",
  "appUpgrade.phase.downloading": "Downloading",
  "appUpgrade.phase.verifying": "Verifying",
  "appUpgrade.phase.staging": "Staging",
  "appUpgrade.phase.applying": "Applying",
  "appUpgrade.phase.awaiting_elevation": "Waiting for elevation",
  "appUpgrade.phase.restarting": "Restarting",
  "appUpgrade.phase.reboot_required": "Restart required",
  "appUpgrade.phase.unknown": "Working",
  "appUpgrade.downloadProgress": "Downloaded {{downloaded}} of {{total}}",
  "appUpgrade.downloadedBytes": "Downloaded {{downloaded}}",
  "appUpgrade.operatorGuidance": "Operator-managed upgrade",
  "appUpgrade.guidance.winget": "Run this command in an elevated terminal.",
  "appUpgrade.guidance.wingetCommand": "winget upgrade ScryerMedia.Scryer",
  "appUpgrade.guidance.docker":
    "Pull the new image and recreate the container using your deployment configuration.",
  "appUpgrade.guidance.homebrew": "Run this command in a terminal.",
  "appUpgrade.guidance.homebrewCommand": "brew upgrade scryer",
  "appUpgrade.guidance.disabled":
    "In-app upgrades are disabled by an environment setting.",
  "appUpgrade.guidance.disabledVariable": "SCRYER_DISABLE_SELF_UPGRADE",
  "appUpgrade.guidance.other":
    "Use the upgrade method provided by this installation's operator.",
  "appUpgrade.installationKind.portable": "Portable",
  "appUpgrade.installationKind.directMsi": "Direct MSI",
  "appUpgrade.installationKind.macosAppBundle": "macOS app",
  "appUpgrade.installationKind.docker": "Docker",
  "appUpgrade.installationKind.homebrew": "Homebrew",
  "appUpgrade.installationKind.winget": "winget",
  "appUpgrade.installationKind.windowsSupervised": "Windows supervised",
  "appUpgrade.installationKind.disabled": "Disabled",
  "appUpgrade.installationKind.unsupported": "Unsupported",
  "appUpgrade.success": "Upgraded to {{version}}",
  "appUpgrade.failed": "Upgrade failed.",
  "settings.lifecycleRules": "Lifecycle Rules",
  "nav.rules": "Rules",
  "settings.rulesScoring": "Scoring Rules",
  "settings.lifecycleNavRules": "Rules",
  "settings.lifecycleNavTry": "Try a rule",
  "settings.lifecycleNavHistory": "History",
  "settings.lifecycleRuleAction": "Actions",
  "settings.lifecycleActionSequence": "Action sequence",
  "settings.lifecycleSequenceObserveOnly": "Dry run only",
  "settings.lifecycleSequenceHistoryWaiting": "waiting for an earlier step",
  "settings.lifecycleSequenceHistorySearchRequested": "search requested",
  "settings.lifecycleSequenceHistorySearchAccepted": "accepted",
  "settings.lifecycleSequenceHistoryJob": "job {{id}}",
  "settings.lifecycleSequenceStepUnmonitor": "Unmonitor",
  "settings.lifecycleSequenceStepDeleteFiles": "Delete files",
  "settings.lifecycleSequenceStepChangeQualityProfile":
    "Change quality profile",
  "settings.lifecycleSequenceStepSearch": "Search",
  "settings.lifecycleSequenceStepAddTags": "Add tags",
  "settings.lifecycleSequenceStepRemoveTags": "Remove tags",
  "settings.lifecycleSequenceStepDeleteTitleAndFiles": "Delete title and files",
  "settings.lifecycleRuleGraceDays": "Grace days",
  "settings.lifecycleRuleGraceDaysHelp":
    "Days after each subject first matches before its action becomes due.",
  "settings.lifecycleRuleScheduleHelp":
    "Each rule runs on its own schedule. A run evaluates the rule, then applies its candidates whose grace period has ended. Changing the schedule keeps the rule's state. Daily, weekly and cron times use the server's local time.",
  "settings.lifecycleRuleScheduleManualHelp":
    "This rule never runs on its own. Start it from Runs and history.",
  "settings.lifecycleRuleLibraries": "Applied Libraries",
  "settings.lifecycleRuleLibrariesHelp":
    "Leave empty to apply to all libraries.",
  "settings.lifecycleRuleLibrariesAll": "All libraries",
  "settings.lifecycleRuleCreate": "Create lifecycle rule",
  "settings.lifecycleRuleUpdate": "Update lifecycle rule",
  "settings.lifecycleRuleCopy": "Copy as a new rule",
  "settings.lifecycleRuleCreateNew": "Create new lifecycle rule",
  "settings.lifecycleRuleValidationRequired":
    "Name, matcher source, and an action are required.",
  "settings.lifecycleRuleConfirmDiscardTitle": "Discard unsaved changes?",
  "settings.lifecycleRuleConfirmDiscardDescription":
    "The lifecycle rule editor has unsaved changes that will be lost.",
  "settings.lifecycleRuleDeleting": "Delete the lifecycle rule {{name}}?",
  "settings.noLifecycleRulesFound": "No lifecycle rules yet.",
  "settings.lifecycleActionDoNothing": "Do nothing",
  "settings.lifecycleActionUnmonitorScopeKeepFiles":
    "Unmonitor the scope, keep files",
  "settings.lifecycleActionDeleteTitleAndFiles":
    "Delete the title and its files",
  "settings.lifecycleActionUnmonitorTitleDeleteAllFiles":
    "Unmonitor the title, delete all files",
  "settings.lifecycleActionUnmonitorShowDeleteExistingFiles":
    "Unmonitor the show, delete existing files",
  "settings.lifecycleActionUnmonitorScopeDeleteFiles":
    "Unmonitor the scope, delete its files",
  "settings.lifecycleActionUnmonitorSeasonDeleteFilesThenDeleteShowIfEmpty":
    "Unmonitor the season, delete its files, then delete the show if it is empty",
  "settings.lifecycleActionUnmonitorSeasonThenUnmonitorShowIfEmpty":
    "Unmonitor the season, then unmonitor the show if it is empty",
  "settings.lifecycleActionChangeQualityProfileAndSearchIfChanged":
    "Change the quality profile and search if it changed",
  "settings.lifecyclePreviewTitle": "Preview",
  "settings.lifecyclePreviewSubtitle":
    "Run the matcher against titles, seasons, or episodes in its scope. Preview reports what would match and changes nothing.",
  "settings.lifecyclePreviewLibrary": "Library",
  "settings.lifecyclePreviewLibraryPlaceholder": "Select a library",
  "settings.lifecyclePreviewLimit": "Subjects",
  "settings.lifecyclePreviewLimitHelp": "Up to {{max}} subjects per run.",
  "settings.lifecyclePreviewRun": "Run preview",
  "settings.lifecyclePreviewRunning": "Running preview...",
  "settings.lifecyclePreviewNoTitles": "No titles were evaluated.",
  "settings.lifecyclePreviewColOutcome": "Outcome",
  "settings.lifecyclePreviewColReasons": "Reason codes",
  "settings.lifecyclePreviewOutcomeMatch": "MATCH",
  "settings.lifecyclePreviewOutcomeNoMatch": "NO MATCH",
  "settings.lifecyclePreviewOutcomeUnknown": "UNKNOWN",
  "settings.lifecyclePreviewOutcomeError": "ERROR",
  "settings.lifecyclePreviewMeta": "Evaluated {{time}} · matcher {{hash}}",
  "settings.lifecyclePreviewRuleSelect": "Rule",
  "settings.lifecyclePreviewRuleSelectPlaceholder": "Select a saved rule",
  "settings.lifecycleRuleUpdated": "Lifecycle rule updated.",
  "settings.lifecycleRuleCreated":
    "Lifecycle rule created, and saved disabled.",
  "settings.lifecycleRuleDeleted": "Lifecycle rule {{name}} deleted.",
  "settings.lifecycleRuleState": "State",
  "settings.lifecycleRuleStateHelp":
    "Disabled rules are never evaluated. Dry run records candidates without acting on them. Enabled rules act on their candidates once each grace period elapses.",
  "settings.lifecycleRuleStateUpdated": "{{name}} updated.",
  "settings.lifecycleRuleStateDisabled": "Disabled",
  "settings.lifecycleRuleStateDisabledHelp": "Never evaluated.",
  "settings.lifecycleRuleStateDryRun": "Dry run",
  "settings.lifecycleRuleStateDryRunHelp":
    "Records candidates; takes no action.",
  "settings.lifecycleRuleStateEnabled": "Enabled",
  "settings.lifecycleRuleStateEnabledHelp":
    "Acts on candidates when their grace period elapses.",
  "settings.lifecycleRuleEditedSinceEnabled":
    "Edited since it was enabled. Review the candidates and enable it again.",
  "settings.lifecycleRuleSystemOwned": "Built in",
  "settings.lifecycleRuleView": "View",
  "settings.lifecycleRuleViewTitle": "View built-in rule",
  "settings.lifecycleRuleSystemOwnedNote":
    "This rule ships with Scryer and cannot be edited. Set its state from the rule list.",
  "settings.lifecycleSwitchEnabled": "Lifecycle",
  "settings.lifecycleSwitchEnabledHelp":
    "Evaluate rules and show their candidates on this instance.",
  "settings.lifecycleSwitchActionsPaused": "Pause all actions",
  "settings.lifecycleSwitchActionsPausedHelp":
    "While paused, Enabled rules keep recording candidates but nothing is unmonitored, changed, or deleted.",
  "settings.lifecycleSwitchesLocked":
    "Reading the lifecycle switches requires system settings permission. Ask an administrator whether lifecycle rules are on and whether actions are paused.",
  "settings.lifecycleSwitchesUpdated": "Lifecycle settings updated.",
  "settings.lifecycleUnpauseConfirmTitle": "Resume lifecycle actions?",
  "settings.lifecycleUnpauseConfirmBody":
    "Enabled rules will act on their candidates as each grace period elapses, including rules that delete files.",
  "settings.lifecycleUnpauseConfirmAction": "Resume actions",
  "settings.lifecycleCandidatesEmptyLifecycleOff":
    "Lifecycle rules are not switched on for this instance, so no candidates are shown.",
  "settings.lifecycleCandidatesEmptyAllDisabled":
    "Every rule is Disabled, so nothing is being evaluated. Set a rule to Dry run first.",
  "settings.lifecycleArmDestructiveIntro":
    "{{name}} deletes files. Once enabled it acts on the candidates below as each grace period elapses, unless actions are paused.",
  "settings.lifecycleArmDestructiveTitle": "Enable a rule that deletes files?",
  "settings.lifecycleArmDestructiveLoading":
    "Counting the candidates this rule already holds…",
  "settings.lifecycleArmDestructiveCount":
    "{{count}} candidates could be acted on.",
  "settings.lifecycleArmDestructiveNoCandidates":
    "This rule holds no candidates that could be acted on right now.",
  "settings.lifecycleArmDestructiveCountChanged":
    "The candidate count changed: this rule now holds {{count}}. Confirm the current count to continue.",
  "settings.lifecycleArmDestructiveAcknowledge":
    "Enable file deletion for {{count}} titles.",
  "settings.lifecycleArmDestructiveConfirm": "Enable",
  "settings.lifecycleCandidatesTitle": "Leaving soon",
  "settings.lifecycleCandidatesSubtitle":
    "Titles a rule has matched, soonest due first. Nothing here has been acted on yet.",
  "settings.lifecycleCandidatesFilterRule": "Rule",
  "settings.lifecycleCandidatesFilterState": "State",
  "settings.lifecycleCandidatesFilterLibrary": "Library",
  "settings.lifecycleCandidatesAllRules": "All rules",
  "settings.lifecycleCandidatesAllStates": "All states",
  "settings.lifecycleCandidatesAllLibraries": "All libraries",
  "settings.lifecycleCandidatesColRule": "Rule",
  "settings.lifecycleCandidatesColState": "State",
  "settings.lifecycleCandidatesColFirstMatched": "First matched",
  "settings.lifecycleCandidatesColDue": "Due",
  "settings.lifecycleCandidatesHeldSince": "Held since {{time}}",
  "settings.lifecycleCandidatesEmpty": "No candidates match these filters.",
  "settings.lifecycleCandidateExclude": "Exclude this title",
  "settings.lifecycleCandidateStateObserving": "Observing",
  "settings.lifecycleCandidateStatePendingAction": "Pending action",
  "settings.lifecycleCandidateStateDue": "Due",
  "settings.lifecycleCandidateStateExecuting": "Executing",
  "settings.lifecycleCandidateStateSucceeded": "Succeeded",
  "settings.lifecycleCandidateStateFailed": "Failed",
  "settings.lifecycleCandidateStateCanceled": "Canceled",
  "settings.lifecycleCandidateStateExcluded": "Excluded",
  "settings.lifecycleCandidateStateBlocked": "Blocked",
  "settings.lifecycleCountdownDueNow": "Due now",
  "settings.lifecycleCountdownInMinutes": "in {{count}} min",
  "settings.lifecycleCountdownInHours": "in {{count}} h",
  "settings.lifecycleCountdownInDays": "in {{count}} d",
  "settings.lifecycleCountdownOverdueMinutes": "{{count}} min overdue",
  "settings.lifecycleCountdownOverdueHours": "{{count}} h overdue",
  "settings.lifecycleCountdownOverdueDays": "{{count}} d overdue",
  "settings.lifecycleRunScope": "Scope",
  "settings.lifecycleRunScopeAll": "Every rule",
  "settings.lifecycleRunEvaluationNow": "Evaluate now",
  "settings.lifecycleRunEvaluationRunning": "Evaluating…",
  "settings.lifecycleRunActionsNow": "Run actions now",
  "settings.lifecycleRunActionsRunning": "Running actions…",
  "settings.lifecycleRunActionsNeedsRule":
    "Choose one rule above to act on it now.",
  "settings.lifecycleRunActionsHeldHelp":
    "Acting now evaluates the rule first, as each scheduled run does, so it looks at held titles again. A title the evaluation adds that is already due, for example under a rule with no grace period, is acted on in the same run, deletes included.",
  "error.reason.LIFECYCLE_ACTION_RUN_RULE_REQUIRED":
    "Choose the rule to act on. Rules act only for themselves, so acting now needs one rule.",
  "settings.lifecycleRunStarted": "Run started.",
  "settings.lifecycleRunNotStarted": "Nothing started: {{message}}",
  "settings.lifecycleEvaluationRunsTitle": "Evaluation runs",
  "settings.lifecycleEvaluationRunsEmpty": "No evaluation runs recorded yet.",
  "settings.lifecycleActionRunsTitle": "Action runs",
  "settings.lifecycleActionRunsEmpty": "No action runs recorded yet.",
  "settings.lifecycleRunColStarted": "Started",
  "settings.lifecycleRunColStatus": "Status",
  "settings.lifecycleRunColCounts": "Counts",
  "settings.lifecycleRunColDuration": "Duration",
  "settings.lifecycleRunCounts":
    "{{evaluated}} evaluated · {{matched}} matched · {{noMatch}} no match · {{unknown}} unknown · {{errors}} errors",
  "settings.lifecycleRunDuration": "{{seconds}} s",
  "settings.lifecycleRunRevision": "rev {{revision}}",
  "settings.lifecycleRunStatusRunning": "Running",
  "settings.lifecycleRunStatusSucceeded": "Succeeded",
  "settings.lifecycleRunStatusFailed": "Failed",
  "settings.lifecycleRunStatusHeld": "Held",
  "settings.lifecycleRunStatusAlreadySatisfied": "Already satisfied",
  "settings.lifecycleRunStatusSkipped": "Skipped",
  "settings.lifecycleActionRunColAttempt": "Attempt",
  "settings.lifecycleExclusionsTitle": "Exclusions",
  "settings.lifecycleExclusionsSubtitle":
    "Titles a lifecycle rule must never act on. A global exclusion applies to every rule.",
  "settings.lifecycleExclusionsEmpty": "No exclusions.",
  "settings.lifecycleExclusionColScope": "Scope",
  "settings.lifecycleExclusionColReason": "Reason",
  "settings.lifecycleExclusionColCreated": "Added",
  "settings.lifecycleExclusionScopeGlobal": "Every rule",
  "settings.lifecycleExclusionRemove": "Remove exclusion",
  "settings.lifecycleExclusionRemoved": "Exclusion for {{title}} removed.",
  "settings.lifecycleExclusionRemoving": "Remove the exclusion for {{title}}?",
  "settings.lifecycleExcludeTitle": "Exclude from lifecycle rules",
  "settings.lifecycleExcludeBody":
    "{{title}} will be excluded from the next evaluation onward, and its candidate moves to excluded.",
  "settings.lifecycleExcludeScope": "Scope",
  "settings.lifecycleExcludeScopeGlobal": "Every rule",
  "settings.lifecycleExcludeReason": "Reason",
  "settings.lifecycleExcludeReasonPlaceholder":
    "Why this title is excluded (optional)",
  "settings.lifecycleExcludeConfirm": "Exclude",
  "settings.lifecycleExcluded": "{{title}} excluded from lifecycle rules.",
  "settings.refLifecycleTitle": "Lifecycle input reference",
  "settings.refLifecycleIntro":
    "Every lifecycle rule receives one input object per subject: input.subject identifies what is being evaluated, input.library says where it lives, input.facts carries the fact snapshot, and the evaluation envelope sits on input itself. A fact is a plain value, and the key is simply missing when there is nothing to report — so write input.facts.monitored, not a status check. If a rule reads a fact Scryer could not observe for that subject, Scryer holds the subject for you; you never have to write that guard yourself.",
  "settings.refLifecycleOutputTitle": "Rule output",
  "settings.refLifecycleOutputIntro":
    "A rule says what to do by defining actions, plus the optional unknown and reasons. A subject matches when at least one action holds for it. A decision that is not exactly this shape is rejected rather than coerced.",
  "settings.refLifecycleOutputUnknown":
    "unknown — boolean. Set it when the rule itself cannot see enough to decide; unknown always beats a match. Facts Scryer could not observe are already handled for you, so this is only for judgements of your own.",
  "settings.refLifecycleOutputReasons":
    "reasons — a list or set of up to 32 short machine codes, each at most 120 characters, explaining the decision. They are stored on the candidate and shown in preview.",
  "settings.refLifecycleOutputNoPackage":
    "Do not write a package or import line. Scryer adds both when it stores the rule and strips them back off for the editor.",
  "settings.refLifecycleSectionInput": "— The evaluation envelope",
  "settings.refLifecycleInputSchemaVersion":
    "Version of the lifecycle input document this rule is authored against",
  "settings.refLifecycleInputEvaluationTime":
    "RFC3339 instant captured once per run, so every subject compares against the same clock. Use it for date maths — time.now_ns() exists, but it would make the same subject decide differently on a retry.",
  "settings.refLifecycleSectionSubject":
    "— The title, season, or episode under evaluation",
  "settings.lifecycleFileSummary": "{{count}} files · {{size}}",
  "settings.lifecycleTestTitle": "Choose a title to test",
  "settings.lifecyclePreviewExcluded": "Excluded from actions",
  "settings.lifecyclePreviewEstimatedDue": "If matched now: {{time}}",
  "settings.lifecyclePreviewDue": "Grace deadline: {{time}}",
  "settings.lifecyclePreviewSubject": "Test subject",
  "settings.lifecyclePreviewSample": "Library sample",
  "settings.lifecycleRuleTemplate": "Template",
  "settings.lifecycleRuleTemplatePlaceholder": "Start from a template",
  "settings.lifecycleFileDeleted": "Deleted",
  "settings.lifecycleFilePending": "Pending",
  "settings.lifecycleFileColPath": "File",
  "settings.lifecycleFileResults": "File results",
  "settings.lifecycleFileProgress":
    "{{completed}} deleted · {{remaining}} remaining",
  "settings.refLifecycleSubjectId":
    "Scryer title, collection, or episode ID for the selected scope",
  "settings.refLifecycleCollectionId":
    "Owning season collection ID for season and episode subjects, when known",
  "settings.refLifecycleSubjectKind":
    "Granularity under evaluation: title, season, or episode",
  "settings.refLifecycleSubjectTitleId":
    "Scryer identifier of the title the subject belongs to",
  "settings.refLifecycleSubjectSeasonNumber":
    "Season number for season and episode subjects, when known",
  "settings.refLifecycleSubjectEpisodeId":
    "Episode identifier; present only for episode subjects",
  "settings.refLifecycleSubjectFacet":
    "Media facet of the title (movie, series, anime)",
  "settings.refLifecycleSubjectName":
    "Display label of the title, season, or episode",
  "settings.refLifecycleSubjectYear": "Release year of the title, when known",
  "settings.refLifecycleSectionLibrary": "— The library the subject lives in",
  "settings.refLifecycleLibraryId":
    "Identifier of the library holding the subject",
  "settings.refLifecycleLibraryName": "Display name of that library",
  "settings.refLifecycleSectionQualityProfile":
    "— The quality profile this evaluation is for",
  "settings.refLifecycleQualityProfileId":
    "ID of the quality profile, when known",
  "settings.refLifecycleQualityProfileName":
    "Name of the quality profile, when known",
  "settings.refLifecycleQualityProfileMain":
    "Whether it is the title's main quality profile",
  "settings.refLifecycleQualityProfileEvaluation":
    '"title" decides title-wide actions over every file; "quality_profile" decides file, search, quality profile and subtitle actions for this profile\'s files only',
  "settings.refLifecycleSectionSeason": "Season (season heads only)",
  "settings.refLifecycleSeasonId": "ID of the season being decided.",
  "settings.refLifecycleSeasonFacts":
    "The season's own facts, read by season heads such as delete_season_files.",
  "settings.refLifecycleSeasonObservations":
    "Observation envelopes for the season's facts.",
  "settings.refLifecycleSectionEpisode": "Episode (episode heads only)",
  "settings.refLifecycleEpisodeId": "ID of the episode being decided.",
  "settings.refLifecycleEpisodeNumber":
    "Episode number within its season, when known.",
  "settings.refLifecycleEpisodeFacts":
    "The episode's own facts, read by episode heads such as delete_episode_files.",
  "settings.refLifecycleEpisodeObservations":
    "Observation envelopes for the episode's facts.",
  "settings.refLifecycleFactsStorageRoots":
    "One entry for each configured root the subject's files are on, with that root's free space. Unknown when any of those roots cannot be read.",
  "settings.refLifecycleSectionStorageRoots": "Storage root",
  "settings.refLifecycleStorageRootId": "ID of the configured root.",
  "settings.refLifecycleStorageRootPath": "Path of the configured root.",
  "settings.refLifecycleStorageRootAvailableBytes":
    "Bytes free on the root's volume.",
  "settings.refLifecycleStorageRootTotalBytes":
    "Total bytes on the root's volume.",
  "settings.refLifecycleStorageRootAvailablePercent":
    "Free space on the root's volume, as a percentage of its total.",
  "settings.refLifecycleFactsStorageRootsValue":
    "The roots the subject's files are on, when known.",
  "settings.refLifecycleSectionFacts":
    "— The fact snapshot; each fact is a plain value, and the key is missing when the fact is absent or could not be observed",
  "settings.refLifecycleFactsMonitored": "Whether the subject is monitored",
  "settings.refLifecycleFactsTags":
    "User-defined tags inherited from the owning title, lowercase, from the tag registry an administrator maintains in Settings; reserved scryer: settings entries are excluded",
  "settings.refLifecycleFactsQualityProfileId":
    "Quality profile inherited from the owning title",
  "settings.refLifecycleFactsAddedAt":
    "When the subject was added to the library",
  "settings.refLifecycleFactsAddedByUserId":
    "Which user added the subject; absent when a scan or discovery created it",
  "settings.refLifecycleFactsAddedByUsername":
    "Name of the user who added the subject",
  "settings.refLifecycleFactsRequested":
    "Whether a media request created the subject",
  "settings.refLifecycleFactsRequestedByUserIds":
    "Users who requested the subject: the submitter plus any additional requesters",
  "settings.refLifecycleFactsRequestedByUsernames": "Names of those requesters",
  "settings.refLifecycleFactsRequestedAt": "When the title was first requested",
  "settings.refLifecycleFactsFirstImportedAt":
    "When a file was first imported for the subject",
  "settings.refLifecycleFactsLastUpgradedAt":
    "When the subject last received an upgrade. Not collected yet, so it is always unknown.",
  "settings.refLifecycleFactsHasFile":
    "Whether the subject has at least one file on disk",
  "settings.refLifecycleFactsFileCount":
    "How many files the subject has on disk",
  "settings.refLifecycleFactsTotalFileSizeBytes":
    "Combined on-disk size of the subject's files",
  "settings.refLifecycleFactsFiles":
    "The subject's files, with per-file media detail",
  "settings.refLifecycleFactsEpisodeCount":
    "How many episodes the subject covers",
  "settings.refLifecycleFactsEpisodeFileCount":
    "How many of those episodes have a file",
  "settings.refLifecycleFactsMonitoredEpisodeCount":
    "How many of those episodes are monitored",
  "settings.refLifecycleFactsPolicySkippedEpisodeCount":
    "How many of those episodes are unmonitored because the filler or recap policy skips them",
  "settings.refLifecycleFactsEpisodePositionByAirDate":
    "Episode rank by air date within its show",
  "settings.refLifecycleFactsSeasonPositionByAirDate":
    "Season rank by newest eligible downloaded episode",
  "settings.refLifecycleFactsActiveDownloads":
    "Whether the subject has a download in flight. Not collected yet, so it is always unknown.",
  "settings.refLifecycleFactsWatchedByUserIds":
    "Users who watched the subject. For a season or a whole show, only users who watched every aired episode in it, including episodes with missing files. Future episodes are excluded; unresolved air dates or incomplete signals are unknown. A season or show with no aired episodes is never completed.",
  "settings.refLifecycleFactsLastWatchedAt":
    "When the subject was last played by anyone",
  "settings.refLifecycleFactsWatchedByUsernames":
    "Names of the users who watched the subject",
  "settings.refLifecycleFactsWatchedByUsers":
    "Each user who watched the subject, with their latest play and how many times they played it",
  "settings.refLifecycleFactsWatchedByAnyRequester":
    "Whether at least one of the subject's requesters has played it",
  "settings.refLifecycleFactsWatchedByAllRequesters":
    "Whether every one of the subject's requesters has played it",
  "settings.refLifecycleFactsRequestLeaseState":
    "Aggregate state of the subject's request leases: none, dormant, active, or expired",
  "settings.refLifecycleFactsRequestLeaseExpiresAt":
    "When the last live lease on the subject runs out",
  "settings.refLifecycleFactsActiveRetentionClaims":
    "How many request leases still hold the subject",
  "settings.refLifecycleFactsListsAddedByList":
    "Whether a list, rather than a person, added the subject to the library",
  "settings.refLifecycleFactsListsOnEnabledList":
    "Whether any enabled list, public or personal, still lists the subject",
  "settings.refLifecycleFactsListsNames":
    "Names of the enabled public lists that still list the subject",
  "settings.refLifecycleFactsListsLeftAll":
    "Whether every list that ever listed the subject has dropped it",
  "settings.refLifecycleFactsListsLeftAt":
    "When the last list dropped the subject",
  "settings.refLifecycleFactsListsLastListName":
    "The public list the subject most recently left",
  "settings.refLifecycleFactsListsEnabledIds":
    "Identifiers of the enabled lists, public or personal, that still list the subject",
  "settings.refLifecycleFactsListsPublicCount":
    "How many public lists still list the subject",
  "settings.refLifecycleFactsListsPersonalCount":
    "How many personal lists still list the subject",
  "settings.refLifecycleFactsListsFirstSeenAt":
    "When a list that still holds the subject first listed it",
  "settings.refLifecycleFactsListsLastSeenAt":
    "When a list that still holds the subject last listed it",
  "settings.refLifecycleFactsListsDaysOnList":
    "Whole days since a list that still holds the subject first listed it",
  "settings.refLifecycleFactsListsBestRank":
    "The best (lowest) rank any list that still holds the subject gives it",
  "settings.refLifecycleFactsListsOnLeave":
    "What the enabled lists that hold the subject do when they drop it",
  "settings.refLifecycleFactsListsLeftHandled":
    "Whether every list departure has had its on-leave action applied",
  "settings.refLifecycleFactsListsMembershipStates":
    "States of the subject on the lists that still hold it",
  "settings.refLifecycleFactsRequestOrigin":
    "Where the request that created the title came from",
  "settings.refLifecycleFactsRequestListName":
    "The public list that requested the title",
  "settings.refLifecycleObsStatus":
    "known, absent, or unknown. absent means the source answered and there is no value; unknown means Scryer could not find out. Test this before reading value — an unknown fact is never coerced to false, 0, or an empty string.",
  "settings.refLifecycleSectionObservations":
    "— The same facts as full envelopes, for rules that need to tell absent apart from unknown or to read the reason. Reading a fact here opts that fact out of the automatic hold: you are taking responsibility for the three-valued answer.",
  "settings.refLifecycleSectionObsFiles":
    "— One entry per file in input.observations.files.value",
  "settings.refLifecycleObsObservedAt":
    "When the value was observed, if the source recorded a time",
  "settings.refLifecycleObsReason":
    "Stable machine code explaining why the fact is unknown, or why an absent fact has no value",
  "settings.refLifecycleFactsMonitoredValue":
    "True when the subject is monitored",
  "settings.refLifecycleFactsTagsValue":
    "Lowercase user-defined tag names from the admin tag registry; never reserved scryer: settings entries",
  "settings.refLifecycleFactsQualityProfileIdValue":
    "Identifier of the assigned quality profile",
  "settings.refLifecycleFactsAddedAtValue":
    "RFC3339 timestamp the subject was added",
  "settings.refLifecycleFactsAddedByUserIdValue":
    "Identifier of the user who added the subject; the reason is title_added_by_system when nobody did",
  "settings.refLifecycleFactsAddedByUsernameValue":
    "Username of that user; unknown with reason user_not_found when the account is gone",
  "settings.refLifecycleFactsRequestedValue":
    "True when at least one media request created the subject; a confirmed false otherwise",
  "settings.refLifecycleFactsRequestedByUserIdsValue":
    "Requester identifiers, deduplicated; an empty list when the subject was not requested",
  "settings.refLifecycleFactsRequestedByUsernamesValue":
    "Requester usernames; unknown with reason user_not_found when any of those accounts is gone",
  "settings.refLifecycleFactsRequestedAtValue":
    "RFC 3339 time of the oldest request that created the title; absent with reason title_not_requested when no request created it",
  "settings.refLifecycleFactsFirstImportedAtValue":
    "RFC3339 timestamp of the first import",
  "settings.refLifecycleFactsLastUpgradedAtValue":
    "Always unknown with reason not_yet_collected: Scryer does not record upgrades yet, so a rule that reads it is held",
  "settings.refLifecycleFactsHasFileValue":
    "True when at least one file is on disk",
  "settings.refLifecycleFactsFileCountValue": "Number of files on disk",
  "settings.refLifecycleFactsTotalFileSizeBytesValue":
    "Combined size of those files in bytes",
  "settings.refLifecycleFactsFilesValue":
    "One entry per file; see input.observations.files.value[] below",
  "settings.refLifecycleFactsEpisodeCountValue": "Number of episodes in scope",
  "settings.refLifecycleFactsEpisodeFileCountValue":
    "Number of those episodes that have a file",
  "settings.refLifecycleFactsMonitoredEpisodeCountValue":
    "Number of those episodes that are monitored",
  "settings.refLifecycleFactsPolicySkippedEpisodeCountValue":
    "Number of those episodes left unmonitored by the filler or recap policy; always 0 for a title that is not anime",
  "settings.refLifecycleFactsEpisodePositionByAirDateValue":
    "Rank 1 is the newest eligible downloaded, aired non-special episode. Equal air dates use season and episode numbers, then stable IDs.",
  "settings.refLifecycleFactsSeasonPositionByAirDateValue":
    "Rank 1 is the season with the newest eligible downloaded, aired non-special episode. Protected files still occupy a rank.",
  "settings.refLifecycleFactsActiveDownloadsValue":
    "Always unknown with reason not_yet_collected: download state is not read yet, so a rule that reads it is held",
  "settings.refLifecycleFactsWatchedByUserIdsValue":
    "Identifiers of everyone who played it, sorted and deduplicated; an empty list means nobody has. For a season or show, a person counts only after watching every aired episode in it, including missing files. Future episodes are excluded; missing episode history or unresolved air dates are unknown. Watch facts are unknown when no media server is connected (no_media_server_connection), when a connection has never synced cleanly (signal_sync_never_succeeded), when the last clean sync is over 48 hours old (signals_stale), when nobody holds a verified linked media-server account (no_linked_participants), when linked accounts exist but no sync has read them yet (participants_not_yet_swept), and when a play cannot be attributed to a Scryer user (signal_identity_missing).",
  "settings.refLifecycleFactsWatchedByUsernamesValue":
    "Usernames of watched_by_user_ids, in the same order; unknown whenever those ids are, and unknown with reason user_not_found when any of those accounts is gone",
  "settings.refLifecycleFactsWatchedByUsersValue":
    "One entry per user in watched_by_user_ids, in the same order, folded over every observed media server; unknown whenever watched_by_usernames is",
  "settings.refLifecycleFactsLastWatchedAtValue":
    "RFC3339 timestamp of the most recent play; absent with reason never_watched when nobody has played it, and unknown with reason play_time_missing when a play has no recorded time",
  "settings.refLifecycleFactsWatchedByAnyRequesterValue":
    "True when at least one requester played it; known false for a season or show with no aired episodes; absent with reason title_not_requested when nobody requested the subject, and unknown with reason requester_not_linked when a requester has no linked media-server account, or requester_not_yet_swept when a requester's linked account has not been read by a sync yet",
  "settings.refLifecycleFactsWatchedByAllRequestersValue":
    "True when every requester played it; known false for a season or show with no aired episodes; absent with reason title_not_requested when nobody requested the subject, and unknown with reason requester_not_linked when a requester has no linked media-server account, or requester_not_yet_swept when a requester's linked account has not been read by a sync yet",
  "settings.refLifecycleFactsRequestLeaseStateValue":
    "none when no request lease was ever written for the subject, dormant when a lease is waiting for the first import, active while a lease is running, and expired once every lease has run out. A lease that was released or converted is withdrawn rather than spent, so it does not make the state expired. Expiry is measured against the evaluation time, so a lease reads as expired the moment its window closes.",
  "settings.refLifecycleFactsRequestLeaseExpiresAtValue":
    "RFC3339 timestamp of the latest expiry among the live leases; absent with reason no_live_lease when nothing is holding the subject",
  "settings.refLifecycleFactsActiveRetentionClaimsValue":
    "Count of leases still holding the subject, dormant ones included",
  "settings.refLifecycleFactsListsAddedByListValue":
    "True when a list sync created the title; unknown with reason list_store_unreadable when the list store could not be read",
  "settings.refLifecycleFactsListsOnEnabledListValue":
    "True while at least one enabled list holds the subject",
  "settings.refLifecycleFactsListsNamesValue":
    "Public list names only, sorted; a member's personal list is never named",
  "settings.refLifecycleFactsListsLeftAllValue":
    "True once every list that listed the subject has dropped it; false while one still holds it or when no list ever did",
  "settings.refLifecycleFactsListsLeftAtValue":
    "RFC3339 timestamp; absent with reason not_left_every_list while any list still holds the subject",
  "settings.refLifecycleFactsListsLastListNameValue":
    "Name of that public list; absent with reason no_public_list_left when the subject never left a public list",
  "settings.refLifecycleFactsListsEnabledIdsValue":
    "List identifiers, sorted; never a list name",
  "settings.refLifecycleFactsListsPublicCountValue":
    "Count of public lists, enabled or paused",
  "settings.refLifecycleFactsListsPersonalCountValue":
    "Count of personal lists, enabled or paused",
  "settings.refLifecycleFactsListsFirstSeenAtValue":
    "RFC3339 timestamp; absent with reason not_on_a_list when no list holds the subject",
  "settings.refLifecycleFactsListsLastSeenAtValue":
    "RFC3339 timestamp; absent with reason not_on_a_list when no list holds the subject",
  "settings.refLifecycleFactsListsDaysOnListValue":
    "Whole days to the evaluation time; absent with reason not_on_a_list when no list holds the subject",
  "settings.refLifecycleFactsListsBestRankValue":
    "Rank number; absent with reason no_list_rank when no list that holds the subject ranks it",
  "settings.refLifecycleFactsListsOnLeaveValue":
    "Sorted values from keep, log, unmonitor and tag",
  "settings.refLifecycleFactsListsLeftHandledValue":
    "True once every departure was handled; absent with reason no_list_left when no list dropped the subject",
  "settings.refLifecycleFactsListsMembershipStatesValue":
    "Sorted states such as in_library, added, requested or held",
  "settings.refLifecycleFactsRequestOriginValue":
    "One of manual, public_list or personal_list; absent with reason title_not_requested when no request created the title",
  "settings.refLifecycleFactsRequestListNameValue":
    "Name of that public list; absent with reason no_public_request_list for manual and personal-list requests, because a personal list is never named",
  "settings.refLifecycleSectionFiles":
    "— One entry per file in input.facts.files",
  "settings.refLifecycleFileSizeBytes": "Size of the file in bytes",
  "settings.refLifecycleFileQuality":
    "Detected quality of the file (for example 2160P, 1080P)",
  "settings.refLifecycleFileVideoCodec":
    "Video codec of the file (for example H.265, H.264)",
  "settings.refLifecycleFileIs3d":
    "True when media metadata declares 3D video. False means not detected, including files not yet analyzed.",
  "settings.refLifecycleFileVideoWidth": "Video width in pixels",
  "settings.refLifecycleFileVideoHeight": "Video height in pixels",
  "settings.refLifecycleFactsRuntimeMinutes":
    "Runtime in minutes, as the metadata provider gave it",
  "settings.refLifecycleFactsOriginalLanguage":
    "Original language of the title",
  "settings.refLifecycleFactsSeriesStatus":
    "Status of a show as the metadata provider gave it, such as continuing or ended",
  "settings.refLifecycleFactsFirstAired":
    "Date the show first aired (YYYY-MM-DD)",
  "settings.refLifecycleFactsNetwork": "Network that airs the show",
  "settings.refLifecycleFactsStudio": "Studio that made the title",
  "settings.refLifecycleFactsCountry": "Country of origin",
  "settings.refLifecycleFactsPopularity":
    "Popularity score from the metadata provider",
  "settings.refLifecycleFactsReleaseDate":
    "Release date of a movie (YYYY-MM-DD)",
  "settings.refLifecycleFactsDaysSinceAdded":
    "Whole days since the subject was added",
  "settings.refLifecycleFactsMaxVideoHeight":
    "Tallest video stream among the subject's files, in pixels",
  "settings.refLifecycleFactsSeasonCount":
    "Number of seasons of the show, specials left out",
  "settings.refLifecycleFactsAiredEpisodeCount":
    "Number of regular episodes of the show that have aired",
  "settings.refLifecycleFactsUnairedEpisodeCount":
    "Number of regular episodes of the show that have not aired",
  "settings.refLifecycleFactsMissingEpisodeCount":
    "Number of aired, monitored episodes of the show without a file",
  "settings.refLifecycleFactsAiredEpisodeFilePercent":
    "Aired episodes with a file, as a percentage of aired episodes",
  "settings.refLifecycleFactsLatestSeasonNumber":
    "Number of the show's latest season",
  "settings.refLifecycleFactsLatestAiredEpisodeDate":
    "Air date of the show's most recently aired episode (YYYY-MM-DD)",
  "settings.refLifecycleFactsNextEpisodeAirDate":
    "Air date of the show's next scheduled episode (YYYY-MM-DD)",
  "settings.refLifecycleFactsGenres":
    "Genre names from the title's stored metadata",
  "settings.refLifecycleFactsRating": "The title's stored rating summary",
  "settings.refLifecycleFactsRatings":
    "Every external rating behind the rating summary",
  "settings.refLifecycleFactsPlayCountTotal":
    "Plays of the subject by every account on every enabled media server, summed; it names nobody",
  "settings.refLifecycleFactsWatchlistedByUserIds":
    "Users whose watchlists hold the title",
  "settings.refLifecycleFactsWatchlistedByUsernames":
    "Usernames of the users whose watchlists hold the title",
  "settings.refLifecycleFactsWatchlistedByAnyone":
    "Whether any user's watchlist holds the title",
  "settings.refLifecycleFactsWatchlistedByAnyRequester":
    "Whether a watchlist of one of the title's requesters holds it",
  "settings.refLifecycleFactsWatchlistAddedAt":
    "When Scryer first saw the title on any watchlist",
  "settings.refLifecycleFactsWatchlistOrigins":
    "Providers whose watchlists hold the title now",
  "settings.refLifecycleFactsFavoritedByUserIds":
    "Users who marked the subject a favorite on Jellyfin or Emby",
  "settings.refLifecycleFactsFavoritedByUsernames":
    "Usernames of the users who marked the subject a favorite on Jellyfin or Emby",
  "settings.refLifecycleFactsFavoritedByAnyone":
    "Whether any user marked the subject a favorite on Jellyfin or Emby",
  "settings.refLifecycleFactsFavoritedByAnyRequester":
    "Whether one of the title's requesters marked the subject a favorite on Jellyfin or Emby",
  "settings.refLifecycleFactsSeasonProgress":
    "One entry per season in scope with how far its watchers have got, specials left out",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumber":
    "Season of the furthest episode one of the title's requesters has played or is playing now",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumber":
    "Number of the furthest episode one of the title's requesters has played or is playing now, within its season",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercent":
    "Share of that furthest season's aired episodes the requester has played, from 0 to 100; unknown when the season has an episode whose airing cannot be told",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumber":
    "Season of the episode a requester played or is playing most recently",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumber":
    "Number of the episode a requester played or is playing most recently, within its season",
  "settings.refLifecycleFactsWatchProgressByUser":
    "One entry per linked user who played an episode in scope, with how far they have got",
  "settings.refLifecycleFileAudioCodec":
    "Audio codec of the file's main audio stream",
  "settings.refLifecycleFileAudioChannels": "Number of audio channels",
  "settings.refLifecycleFileAudioBitrateKbps": "Audio bitrate in kbps",
  "settings.refLifecycleFileVideoBitrateKbps": "Video bitrate in kbps",
  "settings.refLifecycleFileVideoBitDepth": "Video bit depth",
  "settings.refLifecycleFileVideoHdrFormat":
    "HDR format of the video, such as HDR10 or Dolby Vision",
  "settings.refLifecycleSectionRatings":
    "— One entry per external rating in input.facts.ratings",
  "settings.refLifecycleSectionObsRatings":
    "— One entry per external rating in input.observations.ratings.value",
  "settings.refLifecycleSectionWatchedByUsers":
    "— One entry per watcher in input.facts.watched_by_users",
  "settings.refLifecycleSectionObsWatchedByUsers":
    "— One entry per watcher in input.observations.watched_by_users.value",
  "settings.refLifecycleWatcherUserId": "ID of the Scryer user.",
  "settings.refLifecycleWatcherUsername": "Username of the Scryer user",
  "settings.refLifecycleWatcherLastPlayedAt":
    "When they last played the subject; null when one of their plays has no time",
  "settings.refLifecycleWatcherPlayCount":
    "How many times they played the subject, summed across media servers",
  "settings.refLifecycleSectionSeasonProgress":
    "— One entry per season in input.facts.season_progress",
  "settings.refLifecycleSectionObsSeasonProgress":
    "— One entry per season in input.observations.season_progress.value",
  "settings.refLifecycleSectionWatchProgressByUser":
    "— One entry per watcher in input.facts.watch_progress_by_user",
  "settings.refLifecycleSectionObsWatchProgressByUser":
    "— One entry per watcher in input.observations.watch_progress_by_user.value",
  "settings.refLifecycleSeasonProgressSeasonNumber": "The season number",
  "settings.refLifecycleSeasonProgressAiredEpisodeCount":
    "Episodes of the season that have aired; null when one of its episodes has an airing that cannot be told",
  "settings.refLifecycleSeasonProgressRequesterWatchedEpisodeCount":
    "The most aired episodes of the season one requester has played; null when nobody requested the title or the aired count is null",
  "settings.refLifecycleSeasonProgressRequesterFurthestEpisodeNumber":
    "The highest episode of the season one requester has played or is playing now, whatever its air date; null when none has",
  "settings.refLifecycleSeasonProgressAnyoneLinkedWatchedEpisodeCount":
    "Aired episodes of the season any linked user has played; null when the aired count is null",
  "settings.refLifecycleWatchProgressUserId": "ID of the Scryer user.",
  "settings.refLifecycleWatchProgressUsername": "Username of the Scryer user",
  "settings.refLifecycleWatchProgressIsRequester":
    "Whether the user requested the title",
  "settings.refLifecycleWatchProgressWatchedEpisodeCount":
    "Episodes in scope the user has played, aired or not",
  "settings.refLifecycleWatchProgressFurthestSeasonNumber":
    "Season of the furthest episode the user has played or is playing now",
  "settings.refLifecycleWatchProgressFurthestEpisodeNumber":
    "Number of the furthest episode the user has played or is playing now, within its season",
  "settings.refLifecycleWatchProgressLastWatchedSeasonNumber":
    "Season of the user's most recent play, an episode playing now included; null when one of their plays has no time",
  "settings.refLifecycleWatchProgressLastWatchedEpisodeNumber":
    "Episode number of the user's most recent play, an episode playing now included; null when one of their plays has no time",
  "settings.refLifecycleWatchProgressLastPlayedAt":
    "When the user last played an episode in scope, or was last seen playing one; null when one of their plays has no time",
  "settings.refLifecycleRatingSource": "Source of the rating",
  "settings.refLifecycleRatingValue":
    "The rating on the source's own scale, when the source gives one",
  "settings.refLifecycleRatingNormalized":
    "The rating on Scryer's common scale, comparable across sources",
  "settings.refLifecycleRatingVotes":
    "Number of votes behind the rating, when the source gives one",
  "settings.refLifecycleFactsRuntimeMinutesValue":
    "Runtime in minutes; absent when the metadata provider gave no value",
  "settings.refLifecycleFactsOriginalLanguageValue":
    "Original language; absent when the metadata provider gave no value",
  "settings.refLifecycleFactsSeriesStatusValue":
    "Show status as the provider gave it; absent for a movie, or when the provider gave no value",
  "settings.refLifecycleFactsFirstAiredValue":
    "First air date (YYYY-MM-DD), a date rather than a timestamp; absent for a movie, or when the provider gave no value",
  "settings.refLifecycleFactsNetworkValue":
    "Network name; absent when the provider gave no value",
  "settings.refLifecycleFactsStudioValue":
    "Studio name; absent when the provider gave no value",
  "settings.refLifecycleFactsCountryValue":
    "Country of origin; absent when the provider gave no value",
  "settings.refLifecycleFactsPopularityValue":
    "Popularity score; absent when the provider gave no value",
  "settings.refLifecycleFactsReleaseDateValue":
    "Release date (YYYY-MM-DD): the earliest release date Scryer knows for the movie, of any kind and from any market. Absent for a show, or when the fetched release dates hold none; unknown with reason not_yet_collected while the movie has no date and its release dates have not been fetched",
  "settings.refLifecycleFactsDaysSinceAddedValue":
    "Whole days since the subject was added, counted against the evaluation clock",
  "settings.refLifecycleFactsMaxVideoHeightValue":
    "Height in pixels of the tallest video stream among the files; absent when no file reports one. Unknown with reason not_yet_collected until every file of the title has a completed scan, including a file whose scan failed or needs review",
  "settings.refLifecycleFactsSeasonCountValue":
    "Seasons in the show's whole episode list, specials left out, whatever the subject; absent for movies, unknown with reason episode_store_unreadable when the episode store could not be read, and with reason episode_list_empty when the show has no regular episode stored yet",
  "settings.refLifecycleFactsAiredEpisodeCountValue":
    "Regular episodes whose air date is on or before the evaluation day; an episode with no air date counts as not aired. Absent for movies, unknown with reason episode_store_unreadable when the episode store could not be read, and with reason episode_list_empty when the show has no regular episode stored yet",
  "settings.refLifecycleFactsUnairedEpisodeCountValue":
    "Regular episodes with no air date or one after the evaluation day; absent for movies, unknown with reason episode_store_unreadable when the episode store could not be read, and with reason episode_list_empty when the show has no regular episode stored yet",
  "settings.refLifecycleFactsMissingEpisodeCountValue":
    "Regular episodes that have aired, are monitored and have no file; absent for movies, unknown with reason episode_store_unreadable when the episode store could not be read, and with reason episode_list_empty when the show has no regular episode stored yet",
  "settings.refLifecycleFactsAiredEpisodeFilePercentValue":
    "Percentage of aired episodes that have a file; absent with reason no_aired_episode when nothing has aired, unknown with reason episode_store_unreadable when the episode store could not be read, and with reason episode_list_empty when the show has no regular episode stored yet",
  "settings.refLifecycleFactsLatestSeasonNumberValue":
    "Highest regular season number; absent for movies or a show with no seasons, unknown with reason episode_store_unreadable when the episode store could not be read, and with reason episode_list_empty when the show has no regular episode stored yet",
  "settings.refLifecycleFactsLatestAiredEpisodeDateValue":
    "Air date (YYYY-MM-DD) of the most recently aired regular episode; absent with reason no_aired_episode when nothing has aired, unknown with reason episode_store_unreadable when the episode store could not be read, and with reason episode_list_empty when the show has no regular episode stored yet",
  "settings.refLifecycleFactsNextEpisodeAirDateValue":
    "Earliest air date (YYYY-MM-DD) after the evaluation day; absent with reason no_scheduled_episode when none is scheduled, unknown with reason episode_store_unreadable when the episode store could not be read, and with reason episode_list_empty when the show has no regular episode stored yet",
  "settings.refLifecycleFactsGenresValue":
    "Genre names; unknown with reason metadata_unreadable when the stored metadata could not be read",
  "settings.refLifecycleFactsRatingValue":
    "Rating summary; absent when no source rated the title, unknown with reason metadata_unreadable when the rating store could not be read",
  "settings.refLifecycleFactsRatingsValue":
    "One entry per external rating; unknown with reason metadata_unreadable when the rating store could not be read",
  "settings.refLifecycleFactsAgeRating":
    "Minimum age from the title's stored content ratings",
  "settings.refLifecycleFactsCertifications":
    "Every certification in the title's stored content ratings; see input.facts.certifications[] below",
  "settings.refLifecycleFactsCertificationLabel":
    "US certification label (for example G, PG, PG-13, R)",
  "settings.refLifecycleFactsCertificationRank":
    "That label as a number, lowest first, so rules can compare rather than list labels",
  "settings.refLifecycleFactsAwardCount":
    "How many awards the title won, from its stored metadata",
  "settings.refLifecycleFactsAwards":
    "Every award the title won; see input.facts.awards[] below",
  "settings.refLifecycleFactsAgeRatingValue":
    "Minimum age the stored content ratings give, the US rating first; absent with reason no_age_rating when none gives one, unknown with reason metadata_not_stored until the title's metadata has been stored since Scryer began keeping it, or again after a rematch, and with reason metadata_unreadable when the store could not be read",
  "settings.refLifecycleFactsCertificationsValue":
    "One entry per certification; absent with reason no_certifications when there are none, unknown with reason metadata_not_stored until the title's metadata has been stored since Scryer began keeping it, or again after a rematch, and with reason metadata_unreadable when the store could not be read",
  "settings.refLifecycleFactsCertificationLabelValue":
    "The US certification label; absent with reason no_us_certification when there is none, unknown with reason metadata_not_stored until the title's metadata has been stored since Scryer began keeping it, or again after a rematch, and with reason metadata_unreadable when the store could not be read",
  "settings.refLifecycleFactsCertificationRankValue":
    "That label as a number, lowest first; absent with reason no_us_certification when there is no US label and unrankable_certification when Scryer does not rank it, unknown with reason metadata_not_stored until the title's metadata has been stored since Scryer began keeping it, or again after a rematch, and with reason metadata_unreadable when the store could not be read",
  "settings.refLifecycleFactsAwardCountValue":
    "Number of awards won; a known zero when it won none, unknown with reason metadata_not_stored until the title's metadata has been stored since Scryer began keeping it, or again after a rematch, and with reason metadata_unreadable when the store could not be read",
  "settings.refLifecycleFactsAwardsValue":
    "One entry per award won; a known empty list when it won none, unknown with reason metadata_not_stored until the title's metadata has been stored since Scryer began keeping it, or again after a rematch, and with reason metadata_unreadable when the store could not be read",
  "settings.refLifecycleSectionCertifications":
    "— One entry per certification in input.facts.certifications",
  "settings.refLifecycleSectionObsCertifications":
    "— One entry per certification in input.observations.certifications.value",
  "settings.refLifecycleSectionAwards":
    "— One entry per award won in input.facts.awards",
  "settings.refLifecycleSectionObsAwards":
    "— One entry per award won in input.observations.awards.value",
  "settings.refLifecycleCertCountry": "Country the certification was issued in",
  "settings.refLifecycleCertValue":
    "The certification itself (for example PG-13)",
  "settings.refLifecycleCertSource": "Where the certification came from",
  "settings.refLifecycleAwardName": "Name of the award",
  "settings.refLifecycleAwardId":
    "Wikidata ID of the award (for example Q102427)",
  "settings.refLifecycleAwardYear": "Year the award was won, when known",
  "settings.refLifecycleAwardRecipient":
    "Who won it: the title itself, or the person who won it for the title",
  "settings.refLifecycleAwardRecipientId": "Wikidata ID of the recipient",
  "settings.refLifecycleAwardGivenTo":
    "work when the title won it, person when a person won it for the title",
  "settings.refLifecycleFactsPlayCountTotalValue":
    "Plays by every account on every enabled media server, linked to a Scryer user or not, summed. Unknown with reason audience_not_read until every account has been read recently, and with the usual watch-fact reasons whenever watch facts are unknown.",
  "settings.refLifecycleFactsWatchlistedByUserIdsValue":
    "IDs of the users whose watchlists hold the title. A watchlist is a user's own enabled, signed-in Plex, Trakt, TMDb or MDBList watchlist, Simkl or MyAnimeList plan-to-watch list, or AniList planning list. Unknown with reason watchlist_not_synced while any watchlist has never synced, last failed, is switched off, is set not to sync or has lost its account, and with reason watchlist_stale while any has not synced recently.",
  "settings.refLifecycleFactsWatchlistedByUsernamesValue":
    "Usernames of the users whose watchlists hold the title; unknown with reason user_not_found when one of them no longer exists, and with reason watchlist_not_synced or watchlist_stale while any watchlist has not synced recently",
  "settings.refLifecycleFactsWatchlistedByAnyoneValue":
    "True when any user's watchlist holds the title; unknown with reason watchlist_not_synced or watchlist_stale while any watchlist has not synced recently",
  "settings.refLifecycleFactsWatchlistedByAnyRequesterValue":
    "True when a requester's watchlist holds the title; absent with reason title_not_requested when nobody requested it, unknown with reason watchlist_not_synced or watchlist_stale while any watchlist has not synced recently",
  "settings.refLifecycleFactsWatchlistAddedAtValue":
    "RFC3339 timestamp of when Scryer first saw the title on any watchlist; absent with reason not_on_a_watchlist when no watchlist holds it, unknown with reason watchlist_not_synced or watchlist_stale while any watchlist has not synced recently",
  "settings.refLifecycleFactsWatchlistOriginsValue":
    "Providers whose watchlists hold the title now; unknown with reason watchlist_not_synced or watchlist_stale while any watchlist has not synced recently",
  "settings.refLifecycleFactsFavoritedByUserIdsValue":
    "IDs of the users who marked the subject a favorite on an enabled Jellyfin or Emby server. A title counts every favorite of it; a series or season favorite counts for every season and episode of the series; an episode favorite counts for that episode, its season and the series. Scryer cannot read Plex favorites: unknown with reason favorites_unsupported when every enabled server is Plex, and with reason favorite_member_unobservable while a linked user can only be seen through Plex. Unknown with reason favorites_member_not_read while a linked user's favorites have no recent complete read, and with reason favorites_unreadable when the stored favorites could not be read. After an upgrade the favorite facts stay unknown until the first sweep has read favorites.",
  "settings.refLifecycleFactsFavoritedByUsernamesValue":
    "Usernames of the users who marked the subject a favorite, counted as for favorited_by_user_ids; unknown with reason user_not_found when one of them no longer exists, and for the same reasons as favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyoneValue":
    "True when a favorite read from Jellyfin or Emby covers the subject, counted as for favorited_by_user_ids, whether or not the account is linked to a Scryer user. False once every account on every enabled Jellyfin and Emby server has had its favorites read in full recently and none covers the subject. Unknown with reason audience_favorites_not_read while some account on such a server has no recent complete read, with reason audience_favorites_unsupported while a Plex server is enabled, since Plex accounts could have favorites Scryer cannot read, and with reason favorites_unsupported, favorite_member_unobservable or favorites_unreadable as for favorited_by_user_ids.",
  "settings.refLifecycleFactsFavoritedByAnyRequesterValue":
    "True when a requester marked the subject a favorite, counted as for favorited_by_user_ids; absent with reason title_not_requested when nobody requested it, unknown with reason requester_not_linked when a requester has no linked media server account, with reason favorites_member_not_read when a requester's favorites have no recent complete read, and with reason favorites_unsupported, favorite_member_unobservable or favorites_unreadable as for favorited_by_user_ids.",
  "settings.refLifecycleFactsSeasonProgressValue":
    "One entry per season in scope, by season number. A played episode counts toward how far a watcher reached whatever its air date says; a season with an episode whose airing cannot be told has null aired and watched counts. The requester figures are the best single requester's, and null when nobody requested the title. Unknown with reason requester_not_linked or requester_not_yet_swept when a requester cannot be observed. Unknown while watch signals are incomplete or stale, or while a played item has no linked user; absent with reason not_a_series for a movie.",
  "settings.refLifecycleFactsRequesterFurthestSeasonNumberValue":
    "The highest season and episode any requester has played or is playing now; a rewatch of an earlier episode never lowers it. Absent with reason title_not_requested when nobody requested the title, and with reason never_watched when no requester has played or is playing an episode in scope; unknown with reason requester_not_linked or requester_not_yet_swept when a requester cannot be observed. Unknown while watch signals are incomplete or stale, or while a played item has no linked user; absent with reason not_a_series for a movie.",
  "settings.refLifecycleFactsRequesterFurthestEpisodeNumberValue":
    "The episode number of requester_furthest_season_number's furthest episode, within its season. Absent with reason title_not_requested when nobody requested the title, and with reason never_watched when no requester has played or is playing an episode in scope; unknown with reason requester_not_linked or requester_not_yet_swept when a requester cannot be observed. Unknown while watch signals are incomplete or stale, or while a played item has no linked user; absent with reason not_a_series for a movie.",
  "settings.refLifecycleFactsRequesterFurthestSeasonProgressPercentValue":
    "The aired episodes of the furthest season that the requester there has played, as a percentage of the season's aired episodes. An episode playing now moves the furthest season but counts as played only once a sweep has recorded the play. Unknown with reason episode_air_date_unresolved when that season has an episode whose airing cannot be told. Absent with reason title_not_requested when nobody requested the title, and with reason never_watched when no requester has played or is playing an episode in scope; unknown with reason requester_not_linked or requester_not_yet_swept when a requester cannot be observed. Unknown while watch signals are incomplete or stale, or while a played item has no linked user; absent with reason not_a_series for a movie.",
  "settings.refLifecycleFactsRequesterLastWatchedSeasonNumberValue":
    "The season of a requester's most recent play, an episode playing now included. Unknown with reason episode_play_time_missing when one of their plays has no time. Absent with reason title_not_requested when nobody requested the title, and with reason never_watched when no requester has played or is playing an episode in scope; unknown with reason requester_not_linked or requester_not_yet_swept when a requester cannot be observed. Unknown while watch signals are incomplete or stale, or while a played item has no linked user; absent with reason not_a_series for a movie.",
  "settings.refLifecycleFactsRequesterLastWatchedEpisodeNumberValue":
    "The episode number of a requester's most recent play, an episode playing now included, within its season. Unknown with reason episode_play_time_missing when one of their plays has no time. Absent with reason title_not_requested when nobody requested the title, and with reason never_watched when no requester has played or is playing an episode in scope; unknown with reason requester_not_linked or requester_not_yet_swept when a requester cannot be observed. Unknown while watch signals are incomplete or stale, or while a played item has no linked user; absent with reason not_a_series for a movie.",
  "settings.refLifecycleFactsWatchProgressByUserValue":
    "One entry per linked user who played an episode in scope, by user id. Unknown with reason user_not_found when one of them no longer exists. Unknown while watch signals are incomplete or stale, or while a played item has no linked user; absent with reason not_a_series for a movie.",
  "settings.refLifecycleFileAudioLanguages":
    "Audio languages present in the file",
  "settings.refLifecycleFileSubtitleLanguages":
    "Subtitle languages present in the file",
  "settings.refLifecycleFileAddedAt": "RFC3339 timestamp the file was added",
  "settings.refLifecycleFactsSeriesMovies":
    "Movies linked into this show's timeline, each with its own tags. Present for shows only: the key is missing entirely for a movie subject, and known-empty for a show with no linked movies. add_tags and remove_tags never write these; they act on the subject title.",
  "settings.refLifecycleFactsSeriesMoviesValue":
    "One entry per linked movie; see input.observations.series_movies.value[] below",
  "settings.refLifecycleSectionSeriesMovies":
    "— One entry per linked movie in input.facts.series_movies",
  "settings.refLifecycleSectionObsSeriesMovies":
    "— One entry per linked movie in input.observations.series_movies.value",
  "settings.refLifecycleSeriesMovieLinkId":
    "Identifier of the series-movie link",
  "settings.refLifecycleSeriesMovieName": "Title of the linked movie",
  "settings.refLifecycleSeriesMovieYear":
    "Release year of the linked movie, when known",
  "settings.refLifecycleSeriesMovieMonitored":
    "Whether acquisition is enabled for this linked movie",
  "settings.refLifecycleSeriesMovieHasFile":
    "Whether this linked movie has a file on disk",
  "settings.refLifecycleSeriesMovieTags":
    "User-defined tags on this linked movie, from the same registry as title tags. A series movie carries its own tags; it does not inherit the show's.",
  "settings.ruleBuilderModeLabel": "Editor",
  "settings.ruleBuilderModeSimple": "Simple",
  "settings.ruleBuilderUnavailable":
    "This rule's source was edited by hand or did not come from the simple builder, so it can only be edited as Rego.",
  "settings.ruleBuilderEditAsRego": "Edit as Rego",
  "settings.ruleBuilderEditAsRegoTitle": "Edit this rule as Rego?",
  "settings.ruleBuilderEditAsRegoIntro":
    "Once you edit the code, it must stay an Advanced rule and can no longer be opened in Simple, even after you save it.",
  "settings.ruleBuilderIncomplete":
    "Some choices are unfinished. Fix the items marked in the builder, then save.",
  "settings.ruleBuilderConditions": "Conditions",
  "settings.ruleBuilderJoinAll": "All conditions match",
  "settings.ruleBuilderJoinAny": "Any condition matches",
  "settings.ruleBuilderAddCondition": "Add condition",
  "settings.ruleBuilderActionSubject": "Acts on",
  "settings.ruleBuilderAction": "Action",
  "settings.ruleBuilderActionPlaceholder": "Choose an action",
  "settings.ruleBuilderActionConditions": "Only when",
  "settings.ruleBuilderActionConditionsHelp":
    "This action runs only when these match too, on top of the rule's conditions. Other actions are not affected.",
  "settings.ruleBuilderAddActionCondition":
    "Add a condition for this action only",
  "settings.ruleBuilderAddAction": "Add action",
  "settings.ruleBuilderProblemActionRequired": "Choose an action.",
  "settings.ruleBuilderFact": "Fact",
  "settings.ruleBuilderFactPlaceholder": "Choose a fact",
  "settings.ruleBuilderOperator": "Comparison",
  "settings.ruleBuilderValue": "Value",
  "settings.ruleBuilderDays": "Days",
  "settings.lifecycleBuilderActionsHelp":
    "Actions run in the order listed. Actions that cannot be combined are disabled once a conflicting one is chosen.",
  "settings.ruleBuilderOutputConflict": "Cannot be combined with {{outputs}}.",
  "settings.ruleBuilderQualityProfilePlaceholder": "Choose a quality profile",
  "settings.ruleBuilderUserPlaceholder": "Choose a user",
  "settings.ruleBuilderListPlaceholder": "Choose a list",
  "settings.lifecycleBuilderLibraryPlaceholder": "Choose a library",
  "settings.lifecycleBuilderRootPlaceholder": "Choose a root folder",
  "settings.ruleBuilderTagsPlaceholder": "Choose tags",
  "settings.ruleBuilderNoTags": "No tags have been created yet.",
  "settings.ruleBuilderActionChoice": "Option",
  "settings.ruleBuilderActionChoicePlaceholder": "Choose an option",
  "settings.ruleBuilderProblemActionChoiceRequired":
    "Choose an option for this action.",
  "settings.ruleBuilderTranscodeProfilePlaceholder":
    "Choose a transcode profile",
  "settings.ruleBuilderNoTranscodeProfiles":
    "No transcode profiles have been created yet.",
  "settings.lifecycleSequenceStepTranscodeKeep":
    "Transcode, keeping the original",
  "settings.lifecycleSequenceStepTranscodeReplace":
    "Transcode, replacing the original",
  "settings.lifecycleExecutionReason.transcodeProfileUnresolved":
    "Held: no transcode profile has the name this rule gives.",
  "settings.lifecycleExecutionReason.transcodeRefused":
    "Held: a file could not be queued for the transcode. The files stay as they are and the step retries.",
  "error.reason.LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND":
    "No transcode profile has the name this rule gives.",
  "settings.refLifecycleFileTranscoded":
    "True when Scryer's transcoding made this file",
  "settings.refLifecycleFileTranscodeProfile":
    "Name of the transcode profile that made this file; absent when the file was not transcoded",
  "settings.refLifecycleFileSource":
    "Facts about the file this one was made from; for a file that was not transcoded, the file itself",
  "settings.refLifecycleSectionFileSource":
    "— The source of each file in input.facts.files",
  "settings.refLifecycleSectionObsFileSource":
    "— The source of each file in input.observations.files.value",
  "settings.ruleBuilderOpIsTrue": "is true",
  "settings.ruleBuilderOpIsFalse": "is false",
  "settings.ruleBuilderOpEquals": "equals",
  "settings.ruleBuilderOpNotEquals": "does not equal",
  "settings.ruleBuilderOpGreaterThan": "is greater than",
  "settings.ruleBuilderOpGreaterOrEqual": "is at least",
  "settings.ruleBuilderOpLessThan": "is less than",
  "settings.ruleBuilderOpLessOrEqual": "is at most",
  "settings.ruleBuilderOpContains": "contains",
  "settings.ruleBuilderOpNotContains": "does not contain",
  "settings.ruleBuilderOpIsEmpty": "is empty",
  "settings.ruleBuilderOpIsNotEmpty": "is not empty",
  "settings.ruleBuilderOpMoreThanDaysAgo": "is more than N days ago",
  "settings.ruleBuilderOpLessThanDaysAgo": "is less than N days ago",
  "settings.ruleBuilderOpHasValue": "has a value",
  "settings.ruleBuilderOpHasNoValue": "has no value",
  "settings.ruleBuilderProblemNoConditions": "Add at least one condition.",
  "settings.ruleBuilderOpIsOneOf": "is one of",
  "settings.ruleBuilderOpIsNotOneOf": "is not one of",
  "settings.ruleBuilderOpContainsAny": "contains any of",
  "settings.ruleBuilderOpContainsNone": "contains none of",
  "settings.ruleBuilderValues": "Values",
  "settings.ruleBuilderValuesPerLine": "One value per line",
  "settings.ruleBuilderProblemNoOutputs": "Choose at least one outcome.",
  "settings.ruleBuilderProblemFactRequired": "Choose a fact.",
  "settings.ruleBuilderProblemFactUnknown":
    "This fact is not available for this rule.",
  "settings.ruleBuilderProblemOperatorInvalid":
    "Choose a comparison for this fact.",
  "settings.ruleBuilderProblemValueRequired": "Enter a value.",
  "settings.ruleBuilderProblemValueNotNumber": "Enter a number.",
  "settings.ruleBuilderProblemValueNotDays":
    "Enter a whole number of days, up to 100000.",
  "settings.ruleBuilderProblemValueUnrepresentable":
    "This value contains characters a rule cannot hold.",
  "settings.ruleBuilderProblemValueDuplicate":
    "Each entry can be listed only once.",
  "settings.ruleBuilderProblemOutputNotInScope":
    "This option is not available for this rule.",
  "settings.ruleBuilderProblemOutputsConflict":
    "This option cannot be combined with another chosen option.",
  "settings.ruleBuilderProblemOutputRequired": "Choose one of: {{outputs}}.",
  "settings.ruleBuilderProblemValueNotWhole": "Enter a whole number.",
  "settings.ruleBuilderProblemValueOutOfRange":
    "This number is outside the allowed range.",
  "settings.ruleBuilderProblemValueNotOffered":
    "Choose one of the offered values.",
  "settings.ruleBuilderProblemValueInvalid":
    "This value has characters that are not allowed here.",
  "settings.ruleBuilderProblemValueTooLong": "This value is too long.",
  "settings.ruleBuilderProblemValueTooMany": "This list has too many entries.",
  "settings.ruleBuilderProblemOutputUnknown":
    "This rule names an option this version does not know.",
  "settings.ruleBuilderProblemOutputNeedsOther":
    "This option also needs {{outputs}}.",
  "settings.ruleBuilderProblemValueNotInCatalog":
    "Not offered any more: {{values}}. The rule keeps it until you pick another.",
  "settings.ruleBuilderSchemaLoading":
    "Loading the simple editor. The Rego editor works in the meantime.",
  "settings.ruleBuilderSchemaFailed":
    "The simple editor could not be loaded. Edit the rule as Rego, or reopen the page to try again.",
  "settings.scoringBuilderOutputs": "Score",
  "settings.scoringBuilderOutputsHelp":
    "Choose one: add points to the release's score, or block the release. The code names the score entry in decision traces.",
  "settings.scoringBuilderAdjustScore": "Adjust score",
  "settings.scoringBuilderBlock": "Block release",
  "settings.scoringBuilderCode": "Code",
  "settings.scoringBuilderCodePlaceholder": "example_code",
  "settings.scoringBuilderPoints": "Points",
  "settings.requestBuilderOutputs": "Decision and changes",
  "settings.requestBuilderOutputsHelp":
    "Choose at most one vote: approve, deny or hold for review. A rule can also change what an approval writes, add tags or send a notification, with or without a vote. Reason codes can go with any of these.",
  "settings.requestBuilderMonitorPlaceholder": "Choose monitoring",
  "settings.requestBuilderLanguagesPlaceholder": "Choose languages",
  "settings.requestDeclaredActionsTitle": "What this rule can do",
  "settings.requestDeclaredActionsNone": "Nothing declared",
  "settings.requestRuleWarningsTitle": "Warnings",
  "settings.requestRuleWarningLocation": "Line {{line}}, column {{column}}:",
  "settings.requestBuilderOriginManual": "Requested by hand",
  "settings.requestBuilderOriginPublicList": "From a public list",
  "settings.requestBuilderOriginPersonalList": "From a personal list",
  "settings.lifecycleDeclaredActionsNone": "No actions",
  "settings.lifecycleDecidedActionsNone": "No actions",
  "settings.lifecycleRuleWarningsTitle": "Warnings",
  "settings.lifecycleRuleWarningLocation": "Line {{line}}, column {{column}}:",
  "settings.refLifecycleOutputFlagHeads":
    "Actions without a value are booleans: define them with if, and the action applies when the body holds. For the title: unmonitor, monitor, search, fetch_subtitles, delete_files and delete_title. For one season of a series: monitor_season, unmonitor_season, delete_season_files and fetch_season_subtitles. For one episode: monitor_episode, unmonitor_episode, delete_episode_files and fetch_episode_subtitles.",
  "settings.refLifecycleOutputValueHeads":
    "Actions with a value assign a literal with :=. set_quality_profile, move_to_library, move_to_root, notify, notify_season and notify_episode take a string; add_tags and remove_tags take a list of strings. An else chain may choose between literals; a computed value is rejected.",
  "settings.refLifecycleOutputHelpers":
    "Any other rule name is a helper of your own. It only has an effect when an action, unknown or reasons uses it.",
  "settings.refLifecycleActionsTitle": "Actions",
  "settings.refLifecycleActionsOrder":
    "Scryer applies a subject's actions in this order, whatever order the source lists them in: {{order}}.",
  "settings.refLifecycleActionsDaysSince":
    "days_since(timestamp) returns the whole days between an RFC3339 timestamp and the evaluation time, so days_since(input.facts.added_at) > 180 means added more than 180 days ago.",
  "settings.refLifecycleActionsNotify":
    "notify sends its message once, after the rule's other actions have actually changed something, or right away when notify is the rule's only action. Nothing is sent when every action was already in place. Previews and dry runs never send it.",
  "settings.refLifecycleActionsConflicts":
    "Conflicting actions hold with a reason instead of applying either. That covers one subject, such as monitor with unmonitor or the same tag both added and removed, and also a title against its seasons or episodes and a season against its episodes, such as monitoring a show while deleting one of its seasons' files.",
  "settings.refLifecycleTagActionsTitle": "Tag actions",
  "settings.refLifecycleTagActionsNote":
    "add_tags and remove_tags write user tags on the matched title. Every label has to exist in the tag registry an administrator maintains in Settings, and labels are stored lowercase — a rule naming a tag that was deleted afterwards holds with tag_not_defined instead of writing it.",
  "settings.refLifecycleTagOscillationNote":
    "Two rules that write the opposite patch for the same label on the same title hold both candidates with tag_patch_conflict rather than letting whichever ran last win. A rule that adds a label and another that removes it on a later run is not caught that way: it is an authoring mistake that flips the tag back and forth forever, so scope the two so they cannot both match.",
  "settings.lifecycleTemplateGallery": "Starter templates",
  "settings.lifecycleTemplateApply": "Use template",
  "settings.lifecycleTemplateFacetMovie": "Movies",
  "settings.lifecycleTemplateFacetShow": "Shows",
  "settings.lifecycleTemplateGraceBadge": "{{count}}-day grace",
  "settings.lifecycleTemplateNoGraceBadge": "No grace period",
  "settings.lifecycleTemplateNeedsProfileBadge": "Name a target profile",
  "settings.lifecycleTemplateDeadWantedTitle": "Dead wanted entries",
  "settings.lifecycleTemplateDeadWantedDescription":
    "Titles you still monitor that no file ever arrived for. Facts are plain values, so a title whose monitoring or file state Scryer cannot see holds instead of matching. After a 30-day grace period the scope is unmonitored and anything already on disk is left alone.",
  "settings.lifecycleTemplateLibraryAgingTitle": "Library aging",
  "settings.lifecycleTemplateLibraryAgingDescription":
    'Caution: this template deletes the title and its files. Anything holding a file ages out unless it carries the "keep" tag. A 180-day grace period runs first, and the instance gates plus this rule\'s own arming still have to agree before anything is removed.',
  "settings.lifecycleTemplateAddedLongAgoTitle": "Added over 180 days ago",
  "settings.lifecycleTemplateAddedLongAgoDescription":
    "Matches titles added more than 180 days ago. The scope is unmonitored and the files stay. A title with no recorded added date does not match.",
  "settings.lifecycleTemplateOversizedTitle": "Oversized releases",
  "settings.lifecycleTemplateOversizedDescription":
    'Titles whose files total more than 40 GB. Moves the title onto a named quality profile and searches again. Replace the "Compact 1080p" placeholder with one of your profiles before saving.',
  "settings.lifecycleTemplateFourKPurgeTitle": "4K purge",
  "settings.lifecycleTemplateFourKPurgeDescription":
    'Any title holding a 2160p file. After a 7-day grace period it moves onto a named quality profile and searches again. Replace the "Compact 1080p" placeholder in the source with one of your profiles before saving.',
  "settings.lifecycleTemplateRequestedExpiryTitle": "Requested media expiry",
  "settings.lifecycleTemplateRequestedExpiryDescription":
    'Caution: this template deletes the title and its files. Titles that came in from a request age out after 120 days unless they carry the "keep" tag.',
  "settings.lifecycleTemplateDepartedRequesterTitle": "Departed requester",
  "settings.lifecycleTemplateDepartedRequesterDescription":
    'Caution: this template deletes the title and its files. It matches titles requested by one named user — change the "departed-user" placeholder to the username you mean before saving, or it will match nothing.',
  "settings.lifecycleTemplateSystemAddedTitle": "System-added cleanup",
  "settings.lifecycleTemplateSystemAddedDescription":
    "Titles a scan discovered rather than a person adding them, and that hold a file. After 60 days the scope is unmonitored and the files stay where they are.",
  "settings.lifecycleTemplateWatchedRequestedTitle":
    "Watched by everyone who asked",
  "settings.lifecycleTemplateWatchedRequestedDescription":
    "Caution: this template deletes the title and its files. It matches requested movies that every one of their requesters has now played, after a 30-day grace period. Movies only: Scryer records plays per movie and per episode, never per show, so a series holds instead of matching. It also holds whenever a requester has no linked media-server account, or the last signal sync is over 48 hours old — a partial watch picture is not evidence to delete on.",
  "settings.lifecycleTemplateExpiredLeasesTitle": "Expired request leases",
  "settings.lifecycleTemplateExpiredLeasesDescription":
    "Caution: this template deletes the title and its files. It matches titles whose request leases have all run out, after a 7-day grace period. A lease that has not started yet — the title has not been imported — is left alone, and so is a title that never had a lease.",
  "settings.lifecycleTemplateNoProfileTitle": "No quality profile",
  "settings.lifecycleTemplateNoProfileDescription":
    "Titles with no quality profile assigned. Adds the needs-review tag so a person can pick a profile; nothing else changes.",
  "settings.lifecycleTemplateNewestEpisodesTitle":
    "Keep newest 3 downloaded episodes",
  "settings.lifecycleTemplateNewestEpisodesDescription":
    "Caution: this episode-scoped template unmonitors and deletes downloaded episodes ranked older than the newest three by air date. Specials, future episodes, missing files, and unresolved dates receive no rank, so they do not match. Protected episodes still occupy the newest-three slots.",
  "settings.lifecycleTemplateNewestSeasonsTitle":
    "Keep newest 2 downloaded seasons",
  "settings.lifecycleTemplateNewestSeasonsDescription":
    "Caution: this season-scoped template unmonitors and deletes files from seasons ranked older than the newest two by each season's newest eligible downloaded episode. Specials, future episodes, missing files, and unresolved dates receive no rank; protected seasons still occupy slots.",
  "settings.lifecycleTemplateLeftEveryListTitle": "Left every list",
  "settings.lifecycleTemplateLeftEveryListDescription":
    "Titles every list has dropped, public or personal, once each departure has been handled and the last one is more than 30 days old. The scope is unmonitored and the files stay where they are.",
  "settings.lifecycleTemplateListAddedUnwatchedTitle":
    "Added by a list and never watched",
  "settings.lifecycleTemplateListAddedUnwatchedDescription":
    "Adds the needs-review tag to titles a list added more than 90 days ago that nobody has played. Holds whenever the watch picture is incomplete. Nothing is deleted.",
  "settings.lifecycleTemplateRollingSeasonsTitle":
    "Next season once a requester is 80% through",
  "settings.lifecycleTemplateRollingSeasonsDescription":
    "Monitors a season once a requester has reached 80% of the way through the previous season's aired episodes, such as episode 8 of 10, which also searches for it. This happens within about 15 minutes of the requester starting that episode. Request only the first season and each later one follows as it is watched. A season the requester has already finished is left alone. Holds whenever the watch picture is incomplete. Nothing is deleted.",
  "settings.lifecycleTemplatePulsarrPilotRollingTitle":
    "Pulsarr: Pilot Rolling",
  "settings.lifecycleTemplatePulsarrPilotRollingDescription":
    "For shows added with the Pilot episode monitor type. Once anyone watching starts the pilot, the rest of season 1 is monitored, and each later season is monitored once anyone watching is two episodes from the end of the season before it. Monitoring a season also searches for it. This happens within about 15 minutes of that episode starting. A season someone has already finished is left alone. Holds whenever the watch picture is incomplete. Nothing is deleted.",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingTitle":
    "Pulsarr: First Season Rolling",
  "settings.lifecycleTemplatePulsarrFirstSeasonRollingDescription":
    "For shows added with the First season monitor type. Each later season is monitored once anyone watching is two episodes from the end of the season before it, which also searches for it. This happens within about 15 minutes of that episode starting. A season that is already fully monitored, or that someone has already finished, is left alone. Holds whenever the watch picture is incomplete. Nothing is deleted.",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingTitle":
    "Pulsarr: All Season Pilot Rolling",
  "settings.lifecycleTemplatePulsarrAllSeasonPilotRollingDescription":
    "For shows added with the First episode of every season monitor type. Once anyone watching starts a season's first episode, the rest of that season is monitored, which also searches for it. This happens within about 15 minutes of that episode starting. A season someone has already finished is left alone. Holds whenever the watch picture is incomplete. Nothing is deleted.",
  "settings.requestRules": "Request Rules",
  "settings.noRequestRulesFound": "No request rules yet.",
  "settings.requestRulesDefault":
    "With no enabled rule, requests from members with Auto-approve are approved and every other request waits for review.",
  "settings.requestRuleEnabledUpdated": "Updated {{name}}.",
  "settings.requestRuleRequesterFieldsHint":
    "This rule reads requester fields and needs Manage permissions to save.",
  "settings.requestRuleLibraries": "Applied Libraries",
  "settings.requestRuleLibrariesAll": "All libraries",
  "settings.requestRuleLibrariesHelp": "Leave empty to apply to all libraries.",
  "settings.requestRuleCopy": "Copy rule",
  "settings.requestRuleCreate": "Create rule",
  "settings.requestRuleUpdate": "Update rule",
  "settings.requestRuleCreateNew": "New request rule",
  "settings.requestRuleCreated":
    "Request rule created. It stays disabled until you enable it.",
  "settings.requestRuleUpdated": "Request rule updated.",
  "settings.requestRuleDeleted": "Deleted request rule {{name}}.",
  "settings.requestRuleDeleting":
    "Delete the request rule {{name}}? Its recorded decisions are kept.",
  "settings.requestRuleValidationRequired":
    "A request rule needs a name and a matcher.",
  "settings.requestRuleConfirmDiscardTitle": "Discard unsaved changes?",
  "settings.requestRuleConfirmDiscardDescription":
    "The matcher in the editor has not been saved. Continuing replaces it.",
  "settings.requestPreviewTitle": "Try this rule against a request",
  "settings.requestPreviewSubtitle":
    "Runs one matcher against a request you describe. Nothing is submitted and nothing is recorded.",
  "settings.requestPreviewRuleSelect": "Rule",
  "settings.requestPreviewRuleSelectPlaceholder": "Choose a rule",
  "settings.requestPreviewUser": "Requester",
  "settings.requestPreviewUserPlaceholder": "Choose an account",
  "settings.requestPreviewLibrary": "Library",
  "settings.requestPreviewLibraryPlaceholder": "Choose a library",
  "settings.requestPreviewProfile": "Quality profile",
  "settings.requestPreviewProfilePlaceholder": "Choose a profile",
  "settings.requestPreviewMonitor": "Monitoring",
  "settings.requestPreviewLease": "Keep for",
  "settings.requestPreviewLeaseDays": "Days",
  "settings.requestPreviewMedia": "Media",
  "settings.requestPreviewMediaPlaceholder": "Search for a title",
  "settings.requestPreviewMediaSelected": "Using {{title}}.",
  "settings.requestPreviewRun": "Run preview",
  "settings.requestPreviewRunning": "Running…",
  "settings.requestPreviewMetadataPartial": "Metadata incomplete",
  "settings.requestPreviewShowInput": "Show the input the matcher saw",
  "settings.requestPreviewHideInput": "Hide the input",
  "settings.requestPreviewInputUnavailable":
    "The input document could not be read back.",
  "settings.requestPreviewUndefinedTags":
    "Define these in Settings › Tags before they can be applied.",
  "settings.requestDecisionsTitle": "Recent decisions",
  "settings.requestNavRules": "Rules",
  "settings.requestNavTry": "Try a request",
  "settings.requestNavDecisions": "Decisions",
  "settings.requestDecisionsOutcomeFilter": "Outcome",
  "settings.requestDecisionsOutcomeAll": "Any outcome",
  "settings.requestDecisionsColTime": "Evaluated",
  "settings.requestDecisionsColOutcome": "Outcome",
  "settings.requestDecisionsColVotes": "Votes",
  "settings.requestDecisionsColReasons": "Reasons",
  "settings.requestDecisionsEmpty": "No decisions recorded yet.",
  "settings.requestDecisionsPolicySaid": "The rules said {{outcome}}.",
  "settings.requestDecisionNoVotes": "No rule voted.",
  "settings.requestDecisionOtherRules": "Other rules evaluated: {{count}}",
  "settings.requestDecisionHeld": "held",
  "settings.requestTemplateGallery": "Starter rules",
  "settings.requestTemplateGalleryTagNote":
    "A template that emits a tag needs that tag defined in Settings › Tags; undefined ones are dropped when a request is decided.",
  "settings.requestTemplateApply": "Load into the editor",
  "settings.requestTemplatePersonTargetedBadge": "Names people",
  "settings.requestTemplateNamedRequestersTitle":
    "Named requesters, family-rated media",
  "settings.requestTemplateNamedRequestersDescription":
    "Approves requests from three named people when the certification is family-rated, and tags the most family-friendly of them. The names are placeholders: use the account picker to replace them before saving.",
  "settings.requestTemplateShortLeaseTitle": "Short leases from one person",
  "settings.requestTemplateShortLeaseDescription":
    "Approves one named person's requests when they ask to keep the media for two weeks or less. A request to keep it forever carries no day count, so it is not approved here.",
  "settings.requestTemplateLowResolutionTitle": "Low-resolution requests",
  "settings.requestTemplateLowResolutionDescription":
    "Approves one named person's requests when the quality profile they chose tops out at 720p or below.",
  "settings.requestTemplateDenyAdultTitle": "Deny adult content",
  "settings.requestTemplateDenyAdultDescription":
    "Denies any request for media the metadata marks as adult, and records why. Names nobody, so it applies to every requester.",
  "settings.requestTemplateMonthlyQuotaTitle": "Monthly approval quota",
  "settings.requestTemplateMonthlyQuotaDescription":
    "Sends a request for review once the requester has had five approved in the last thirty days. It never denies; it asks a person to look.",
  "settings.requestTemplateHoldApprovalListsTitle":
    "Hold list requests from members on Approval policy",
  "settings.requestTemplateHoldApprovalListsDescription":
    "Sends a list request for review when the list's owner is on the Approval list policy. Manual requests are left alone.",
  "settings.requestTemplateDenyPersonalListAbove1080pTitle":
    "Deny personal-list requests above 1080p",
  "settings.requestTemplateDenyPersonalListAbove1080pDescription":
    "Denies a request from a member's personal list when its quality profile goes above 1080p. Public lists and manual requests are left alone.",
  "settings.refReqTitle": "Request input reference",
  "settings.refReqIntro":
    "A request rule reads one document describing the request, the person who made it, the library it targets, and what Scryer knows about the media. Facts are plain values. A fact Scryer could not observe is simply missing, and a rule that reads a missing fact holds the request for a person instead of guessing — you never write that guard yourself.",
  "settings.refReqOutputTitle": "What a request rule defines",
  "settings.refReqOutputIntro":
    "A rule has to define a vote, a value that shapes the approval, or add_tags; one that defines none of these is refused when you save it. Valued heads take plain literals with :=.",
  "settings.refReqOutputApprove":
    "approve — the request may be granted without a person seeing it.",
  "settings.refReqOutputDeny":
    "deny — the request is refused. Across rules, a denial beats every other vote; within one rule, manual outranks deny.",
  "settings.refReqOutputManual":
    "manual — the request goes to a person unless another rule denies it. A rule that errors or is held counts as manual.",
  "settings.refReqOutputTags":
    'add_tags := ["…"] — tags for the title, applied only on an approval.',
  "settings.refReqOutputSetQualityProfile":
    'set_quality_profile := "Profile name" — approve with this quality profile instead of the requested one.',
  "settings.refReqOutputSetLeaseDays":
    "set_lease_days := 30 — approve with this lease. 0 keeps the title forever; otherwise 1 to 3650 days.",
  "settings.refReqOutputSetMonitor":
    'set_monitor := "FUTURE_EPISODES" — approve with this monitoring: MONITORED or UNMONITORED for movies; FUTURE_EPISODES, MISSING_AND_FUTURE_EPISODES, ALL_EPISODES, PILOT, ALL_SEASON_PILOTS or NONE for series and anime.',
  "settings.refReqOutputSetMonitorSeasons":
    "set_monitor_seasons := [1] — approve monitoring only these seasons, for series and anime. It replaces the requested monitoring and cannot be combined with set_monitor.",
  "settings.refReqOutputSetAudioLanguages":
    'set_required_audio_languages := ["eng"] and set_preferred_audio_languages := ["jpn", "eng"] — replace the requested audio language lists.',
  "settings.refReqOutputNotify": 'notify := "…" — send this notification.',
  "settings.refReqOutputShapingOutcome":
    "An automatically approved request gets these values. A request held for review shows them to the approver as suggestions, and a denied one lists them in its trace only. When two rules set different values for the same thing, the request is held for review.",
  "settings.refReqOutputNoSchedule":
    "Request rules have no schedule: they run on every request and on the requester's pre-flight check.",
  "settings.refReqOutputReasons":
    'reasons contains "…" — stable codes the requester is shown.',
  "settings.refReqOutputNoPackage":
    "Do not write a package or import line. Scryer generates both and strips them back off when it hands the matcher to this editor.",
  "search.keepFor": "Keep for",
  "search.keepForForever": "Forever",
  "search.keepForDays": "{{count}} days",
  "search.keepForCustom": "A number of days…",
  "search.keepForCustomLabel": "Days to keep",
  "search.keepForHelp":
    "How long Scryer holds this media for you. When the time is up a lifecycle rule may remove it; keeping it forever never expires.",
  "requests.preflightAutoApprove": "This will be approved automatically",
  "requests.preflightManualReview": "This needs approval",
  "requests.preflightDeny": "This would be denied: {{reasons}}",
  "requests.preflightTags": "It will be tagged {{tags}}.",
  "requests.shapingTitle": "An approval would be changed to",
  "requests.shapingSetBy": "set by {{rule}}",
  "requests.shapingConflict":
    "{{head}}: rules set different values, so a person decides",
  "requests.shapingSuggested": "Suggested by rule {{rule}}",
  "requests.shapingLeaseDays": "{{count}} days",
  "requests.shapingSeasons": "Seasons {{seasons}}",
  "requests.fallbackShapingConflict":
    "Rules set different values for the same thing, so a person decides.",
  "requests.fallbackShapingInvalid":
    "Rules would approve, but a value they set cannot apply to this request, so a person decides.",
  "requests.fallbackReportConflict":
    "Report rules disagree about this report, so a person decides.",
  "settings.refReqSectionReport":
    "— The bad-file report a report rule decides; absent for a media request",
  "settings.refReqReportReason":
    "corrupted, wrong_content, wrong_language, audio_out_of_sync, poor_quality or other",
  "settings.refReqReportRemediation":
    "What the reporter asked for: mark_bad or recycle_and_search",
  "settings.refReqReportProvenance":
    "grabbed when the file came from a known grab, otherwise unknown",
  "settings.refReqReportHasDetails":
    "Whether the reporter described the problem",
  "settings.refReqReportTitleId": "The reported file’s title",
  "settings.refReqReportMediaFileId":
    "The reported file; paths are not exposed",
  "settings.refReqReportAffectedEpisodeIds": "Episodes the reported file holds",
  "settings.refReqReportAffectedSeriesMovieLinkIds":
    "Series-to-movie links the reported file serves",
  "settings.refReqSectionReportFacts":
    "— What Scryer knows about the reporter and the media",
  "settings.refReqSectionReportObservations":
    "— Whether each report fact is known",
  "settings.refReqReportFactsReporterRequestedMedia":
    "True when an approved request of the reporter’s created the title and covered the reported media",
  "settings.refReqReportFactsReporterRequestedMediaValue":
    "The fact’s value when known",
  "settings.requestPreviewReportReview":
    "Submitting this sample report would leave it for review.",
  "settings.requestPreviewReportReject":
    "Submitting this sample report would reject it.",
  "settings.requestPreviewReportMarkBad":
    "Submitting this sample report would mark the file bad. A requested delete and search would still wait for an operator.",
  "requests.preflightReason": "Reason: {{reason}}.",
  "requests.preflightMetadataPartial":
    "Scryer could not read everything about this title, so a person will decide.",
  "requests.leaseForever": "Kept forever",
  "requests.leaseRequested": "Asked for {{count}} days",
  "requests.leaseDormant": "{{count}} days from first import",
  "requests.leaseActive": "Kept until {{date}}",
  "requests.leaseExpired": "Lease expired",
  "requests.leaseReleased": "Lease released",
  "requests.decisionTitle": "How this was decided",
  "requests.decisionPolicySaid":
    "The rules said {{outcome}}; something else decided the request.",
  "requests.decisionVotes": "Rule votes",
  "requests.decisionNothingToShow":
    "No rule had anything to say about this request.",
  "requests.decisionOutcomeAutoApprove": "Approved by rule",
  "requests.decisionOutcomeManualReview": "Sent for review",
  "requests.decisionOutcomeDeny": "Denied by rule",
  "requests.denyReason": "Denied because: {{reasons}}",
  "requests.policyTagsLabel": "Would be tagged",
  "requests.voteApprove": "approve",
  "requests.voteDeny": "deny",
  "requests.voteManual": "review",
  "requests.voteAbstain": "no opinion",
  "requests.voteNone": "no vote",
  "requests.voteFailed": "failed to run",
  "requests.fallbackRuleManual": "A rule asked for a person to look at this.",
  "requests.fallbackHeld":
    "A rule could not decide, because something it reads was unknown.",
  "requests.fallbackError":
    "A rule failed to run, so the request went to a person.",
  "requests.fallbackErrorRules":
    "{{rules}} failed to run, so the request went to a person.",
  "requests.fallbackNoRuleMatched": "No rule matched this request.",
  "requests.fallbackLibraryPermission":
    "Approved by the requester's Auto-Approve Requests permission.",
  "requests.approvedLease": "Keep for",
  "requests.approvedLeaseKeepForever": "Forever, as asked",
  "requests.approvedLeaseKeepRequested": "{{count}} days, as asked",
  "requests.approvedAudioLanguages": "Audio languages",
  "requests.approvedTags": "Tags",
  "requests.approvedTagsHelp":
    "Applied to the title when you approve. Prefilled with what the rules emitted; add or remove any tag an administrator has defined in Settings > Tags.",
  "requests.approvedTagsNone": "No tags will be applied.",
  "requests.claimsShow": "Retention",
  "requests.claimsHide": "Hide retention",
  "requests.claimsEmpty": "Nothing is holding this title.",
  "requests.claimExpiresAt": "Held until {{date}}",
  "requests.claimDurationDays": "{{count}} days, starting at the first import",
  "requests.claimReleasedReason": "Released: {{reason}}",
  "requests.claimStateDormant": "Waiting for import",
  "requests.claimStateActive": "Holding",
  "requests.claimStateExpired": "Expired",
  "requests.claimStateReleased": "Released",
  "requests.claimStateConverted": "Replaced",
  "requests.claimExtend": "Extend",
  "requests.claimExtendTitle": "Extend this hold",
  "requests.claimExtendUntil": "Hold until",
  "requests.claimMakePermanent": "Keep permanently",
  "requests.claimRelease": "Release",
  "requests.claimReleaseTitle": "Release this hold",
  "requests.claimReleaseReason": "Reason",
  "requests.claimReleaseReasonPlaceholder": "Why this hold is being lifted",
  "requests.claimReleaseReasonHelp":
    "A reason is required; it is recorded against the hold.",
  "status.requestApprovedClaimFailed":
    "Approved {{name}}, but nothing is holding it: {{error}}",
  "status.claimExtended": "Hold extended.",
  "status.claimMadePermanent": "The title is now held permanently.",
  "status.claimReleased": "Hold released.",
  "settings.refReqSectionInput": "— The request being decided",
  "settings.refReqInputSchemaVersion":
    "Version of this document's shape; it only changes when fields are added",
  "settings.refReqInputEvaluationTime":
    "RFC3339 timestamp the request was evaluated at",
  "settings.refReqSectionNow":
    "— The clock at evaluation time, for rules that depend on when a request arrives",
  "settings.refReqNowWeekday":
    "Day of the week in UTC, lowercase and in English (monday … sunday)",
  "settings.refReqNowHourUtc": "Hour of the day in UTC, 0 to 23",
  "settings.refReqSectionRequester":
    "— The person who made the request. A matcher that reads any of these needs permission-management authority to save",
  "settings.refReqRequesterUserId": "Identifier of the requesting account",
  "settings.refReqRequesterUsername": "Username of the requesting account",
  "settings.refReqRequesterAccountKind":
    "How the account was created: local, or external_auto_provisioned for an account made on first sign-in through an identity provider",
  "settings.refReqRequesterAppPermissions":
    "Application-wide permissions the account holds",
  "settings.refReqRequesterLibraryPermissions":
    "Permissions the account holds on the library being requested from",
  "settings.refReqRequesterLinkedProviders":
    "Media-server and identity providers the account has linked",
  "settings.refReqRequesterCreatedAt":
    "When the account was created; absent for an account created before Scryer recorded it",
  "settings.refReqRequesterLastLoginAt":
    "When the account last signed in; absent when Scryer has no record of a sign-in",
  "settings.refReqRequesterAccountAgeDays":
    "Whole days since the account was created; absent when the creation time is",
  "settings.refReqSectionLibrary": "— The library the request targets",
  "settings.refReqLibraryId": "Identifier of the library",
  "settings.refReqLibraryName": "Name of the library",
  "settings.refReqLibraryFacet":
    "Kind of media the library holds (movie, series or anime)",
  "settings.refReqLibraryIsDefault":
    "True when this is the default library for its kind",
  "settings.refReqSectionRequest": "— What was asked for",
  "settings.refReqRequestOrigin":
    "Where the request came from: manual, public_list or personal_list",
  "settings.refReqRequestTitle": "Title as it read at request time",
  "settings.refReqRequestYear": "Release year, when the provider knew one",
  "settings.refReqRequestExternalIds":
    "Provider identifiers; see input.request.external_ids below",
  "settings.refReqRequestQualityProfileId":
    "Identifier of the quality profile the requester chose",
  "settings.refReqRequestQualityProfileName": "Name of that profile",
  "settings.refReqRequestMonitorType":
    "Monitoring the requester asked for, in lower case with spaces, dashes and underscores removed (for example allepisodes)",
  "settings.refReqRequestMonitorSelectionSeasonCount":
    "How many seasons an advanced monitoring selection named",
  "settings.refReqRequestMonitorSelectionSeasons":
    "Season numbers an advanced monitoring selection named, lowest first; null when there is no selection",
  "settings.refReqRequestLeaseForever":
    "True when the requester asked to keep the media forever",
  "settings.refReqRequestLeaseDays":
    "How many days the requester asked to keep it for; null when they asked for forever",
  "settings.refReqRequestRequiredAudioLanguages":
    "Audio languages the requester said the title must have. null leaves it to the library; an empty list asks for no requirement",
  "settings.refReqRequestPreferredAudioLanguages":
    "Audio languages the requester prefers, in order. null leaves it to the library",
  "settings.refReqRequestList":
    "The list that submitted the request; see input.request.list below. Absent for a manual request",
  "settings.refReqSectionExternalIds":
    "— Provider identifiers on input.request.external_ids",
  "settings.refReqSectionRequestList":
    "— The list behind a list request, on input.request.list. Absent for a manual request and when the list could not be read",
  "settings.refReqRequestListSubscriptionId": "Identifier of the list",
  "settings.refReqRequestListName":
    "Name of the list; absent for a personal list, which is never named",
  "settings.refReqRequestListScope": "public or personal",
  "settings.refReqRequestListMode":
    "What the list does with its items: add, hold, request or discover",
  "settings.refReqRequestListProvider": "The list provider",
  "settings.refReqRequestListOwnerIsRequester":
    "True when the list's owner is the requester",
  "settings.refReqRequestListOwnerListPolicy":
    "The owner's list policy: auto, approval or none; approval when none is stored",
  "settings.refReqRequestListRank":
    "The item's rank on the list; absent when the list does not rank it",
  "settings.refReqRequestListIsWatchlist":
    "True when the list is the owner's own watch-later list on a linked account",
  "settings.refReqRequestListSourceType":
    "The kind of list at the provider, in lower case (for example watchlist, plantowatch or list)",
  "settings.refReqExternalIdsTmdb":
    "TMDB identifier, when the provider had one",
  "settings.refReqExternalIdsImdb":
    "IMDb identifier, when the provider had one",
  "settings.refReqExternalIdsTvdb":
    "TVDB identifier, when the provider had one",
  "settings.refReqSectionFacts":
    "— What Scryer knows about the media and about this requester's history. A fact Scryer could not observe is missing, and reading a missing fact holds the request for a person",
  "settings.refReqFactsAgeRating": "Minimum age the certification implies",
  "settings.refReqFactsCertifications":
    "Every certification the metadata carries; see input.facts.certifications[] below",
  "settings.refReqFactsCertificationLabel":
    "US certification label (for example G, PG, PG-13, R)",
  "settings.refReqFactsCertificationRank":
    "That label as a number, lowest first, so rules can compare rather than list labels",
  "settings.refReqFactsCommonsenseRecommended":
    "Whether Common Sense Media recommends the title for its age band",
  "settings.refReqFactsGenres": "Genre names on the title",
  "settings.refReqFactsCanonicalTagKeys":
    "Scryer's canonical tag keys for the title",
  "settings.refReqFactsThemes": "Theme names on the title",
  "settings.refReqFactsIsAdult":
    "Whether the metadata marks the title as adult",
  "settings.refReqFactsRating": "Combined metadata rating",
  "settings.refReqFactsRatingsBySource":
    "The same ratings keyed by the source that gave them",
  "settings.refReqFactsTmdbVoteAverage": "TMDB's average vote",
  "settings.refReqFactsTmdbVoteCount": "How many votes that average is made of",
  "settings.refReqFactsPopularity": "Provider popularity score",
  "settings.refReqFactsRuntimeMinutes": "Runtime in minutes",
  "settings.refReqFactsOriginalLanguage": "Original language code",
  "settings.refReqFactsCountry": "Country of origin",
  "settings.refReqFactsNetwork": "Network that aired it",
  "settings.refReqFactsStudio": "Studio that made it",
  "settings.refReqFactsContentStatus":
    "Provider content status (for example Continuing, Ended)",
  "settings.refReqFactsReleaseDate": "Release date, for movies",
  "settings.refReqFactsFirstAired": "First air date, for series",
  "settings.refReqFactsReleaseAgeDays":
    "How many days ago it was released or first aired",
  "settings.refReqFactsAwardCount": "How many awards the metadata records",
  "settings.refReqFactsQualityProfileTiers":
    "Tier names in the quality profile the requester chose",
  "settings.refReqFactsQualityProfileMaxResolution":
    "Highest vertical resolution that profile allows, in pixels",
  "settings.refReqFactsQualityProfileAllowsUpgrades":
    "Whether that profile keeps upgrading after a first grab",
  "settings.refReqFactsExistsInLibraryIds":
    "Libraries that already hold this title",
  "settings.refReqFactsPreviousRequestCount":
    "How many times anyone has asked for this title before",
  "settings.refReqFactsPreviouslyDenied":
    "Whether one of those earlier requests was denied",
  "settings.refReqFactsPreviouslyApproved":
    "Whether one of those earlier requests was approved",
  "settings.refReqFactsPendingRequestCount":
    "How many of this requester's requests are still waiting",
  "settings.refReqFactsApprovedLast30d":
    "How many of this requester's requests were approved in the last thirty days",
  "settings.refReqFactsDeniedLast30d":
    "How many were denied in the last thirty days",
  "settings.refReqFactsTotalApproved":
    "How many of this requester's requests have ever been approved",
  "settings.refReqFactsActiveLeaseCount":
    "How many titles this requester currently holds a lease on",
  "settings.refReqFactsDaysSinceLastRequest":
    "Days since this requester last asked for anything",
  "settings.refReqFactsLibraryTitleCount":
    "How many titles the target library holds",
  "settings.refReqFactsSeasonCount":
    "How many seasons the series has, for series",
  "settings.refReqFactsEpisodeCount":
    "How many regular episodes the series has, for series",
  "settings.refReqFactsAiredEpisodeCount":
    "How many of those episodes have aired by the evaluation day",
  "settings.refReqFactsUnairedEpisodeCount":
    "How many of those episodes have not aired yet",
  "settings.refReqFactsNextEpisodeAirDate": "When the next episode airs",
  "settings.refReqFactsTheatricalReleaseDate":
    "Theatrical release date, for movies",
  "settings.refReqFactsDigitalReleaseDate": "Digital release date, for movies",
  "settings.refReqFactsPhysicalReleaseDate":
    "Physical (disc) release date, for movies",
  "settings.refReqFactsHomeReleaseAvailable":
    "Whether the movie is out on digital or disc",
  "settings.refReqFactsDaysUntilRelease":
    "Days until the movie's first release",
  "settings.refReqFactsOtherRequesterCount":
    "How many other members have asked for this title",
  "settings.refReqFactsPendingByOtherRequester":
    "Whether another member's request for this title is waiting",
  "settings.refReqFactsOnRequesterWatchlist":
    "Whether the title is on the requester's own watchlist",
  "settings.refReqFactsRequesterWatchlistDays":
    "How long the title has been on the requester's watchlist",
  "settings.refReqFactsListExcluded":
    "Whether a list exclusion covers this title",
  "settings.refReqFactsRequesterTitlesInLibraryCount":
    "How many titles this requester's requests have added to the target library",
  "settings.refReqFactsStorageRootId":
    "The root folder the title would be stored in",
  "settings.refReqFactsStorageAvailableBytes":
    "Free space on that root, in bytes",
  "settings.refReqFactsStorageTotalBytes":
    "Total size of that root's filesystem, in bytes",
  "settings.refReqFactsStorageAvailablePercent":
    "Free space on that root, as a percentage",
  "settings.refReqSectionCertifications":
    "— One entry per certification in input.facts.certifications",
  "settings.refReqCertCountry": "Country the certification was issued in",
  "settings.refReqCertValue": "The certification itself (for example PG-13)",
  "settings.refReqCertSource": "Where the certification came from",
  "settings.refReqSectionObservations":
    "— The same facts as full envelopes, for rules that need to tell absent apart from unknown or to read the reason. Reading a fact here opts that fact out of the automatic hold: you are taking responsibility for the three-valued answer.",
  "settings.refReqObsStatus":
    "known, absent, or unknown. absent means the source answered and there is no value; unknown means Scryer could not find out. Test this before reading value — an unknown fact is never coerced to false, 0, or an empty string.",
  "settings.refReqObsObservedAt":
    "When the value was observed, if the source recorded a time",
  "settings.refReqObsReason":
    "Stable machine code explaining why the fact is unknown, or why an absent fact has no value",
  "settings.refReqSectionObsCertifications":
    "— One entry per certification in input.observations.certifications.value",
  "settings.refReqFactsAgeRatingValue":
    "Minimum age implied by the certification; absent with reason no_age_rating when the metadata gives none",
  "settings.refReqFactsCertificationsValue":
    "One entry per certification; see input.observations.certifications.value[] below",
  "settings.refReqFactsCertificationLabelValue":
    "The US certification label; absent when the metadata carries no US certification",
  "settings.refReqFactsCertificationRankValue":
    "That label as a number, lowest first; absent when the label is one Scryer does not rank",
  "settings.refReqFactsCommonsenseRecommendedValue":
    "True when Common Sense Media recommends the title for its age band",
  "settings.refReqFactsGenresValue":
    "Genre names, deduplicated; an empty list when the metadata names none",
  "settings.refReqFactsCanonicalTagKeysValue":
    "Canonical tag keys, deduplicated",
  "settings.refReqFactsThemesValue": "Theme names, deduplicated",
  "settings.refReqFactsIsAdultValue":
    "True when the metadata marks the title as adult",
  "settings.refReqFactsRatingValue": "The combined rating as a number",
  "settings.refReqFactsRatingsBySourceValue":
    "An object keyed by source name, each value that source's rating",
  "settings.refReqFactsTmdbVoteAverageValue": "TMDB's average vote as a number",
  "settings.refReqFactsTmdbVoteCountValue":
    "How many votes that average is made of",
  "settings.refReqFactsPopularityValue": "The popularity score as a number",
  "settings.refReqFactsRuntimeMinutesValue": "Runtime in whole minutes",
  "settings.refReqFactsOriginalLanguageValue": "Original language as a code",
  "settings.refReqFactsCountryValue": "Country of origin",
  "settings.refReqFactsNetworkValue": "Name of the network",
  "settings.refReqFactsStudioValue": "Name of the studio",
  "settings.refReqFactsContentStatusValue":
    "The provider's content status string",
  "settings.refReqFactsReleaseDateValue":
    "Release date as the source reports it, RFC3339 or YYYY-MM-DD",
  "settings.refReqFactsFirstAiredValue":
    "First air date as the source reports it, RFC3339 or YYYY-MM-DD",
  "settings.refReqFactsReleaseAgeDaysValue":
    "Whole days since release or first airing",
  "settings.refReqFactsAwardCountValue":
    "Number of awards recorded; a confirmed zero when there are none",
  "settings.refReqFactsAwards":
    "Every award the title won; see input.facts.awards[] below",
  "settings.refReqFactsAwardsValue":
    "One entry per award won; a known empty list when it won none. See input.observations.awards.value[] below",
  "settings.refReqSectionAwards":
    "— One entry per award won in input.facts.awards",
  "settings.refReqSectionObsAwards":
    "— One entry per award won in input.observations.awards.value",
  "settings.refReqAwardName": "Name of the award",
  "settings.refReqAwardId": "Wikidata ID of the award (for example Q102427)",
  "settings.refReqAwardYear": "Year the award was won, when known",
  "settings.refReqAwardRecipient":
    "Who won it: the title itself, or the person who won it for the title",
  "settings.refReqAwardRecipientId": "Wikidata ID of the recipient",
  "settings.refReqAwardGivenTo":
    "work when the title won it, person when a person won it for the title",
  "settings.refReqFactsQualityProfileTiersValue":
    "Tier names in the chosen profile, in profile order",
  "settings.refReqFactsQualityProfileMaxResolutionValue":
    "Highest vertical resolution the profile allows, in pixels",
  "settings.refReqFactsQualityProfileAllowsUpgradesValue":
    "True when the profile keeps upgrading after a first grab",
  "settings.refReqFactsExistsInLibraryIdsValue":
    "Identifiers of libraries already holding the title; an empty list when none do",
  "settings.refReqFactsPreviousRequestCountValue":
    "Number of earlier requests by any requester for this title",
  "settings.refReqFactsPreviouslyDeniedValue":
    "True when one of those earlier requests was denied",
  "settings.refReqFactsPreviouslyApprovedValue":
    "True when one of those earlier requests was approved",
  "settings.refReqFactsPendingRequestCountValue":
    "Number of this requester's requests still waiting on a decision",
  "settings.refReqFactsApprovedLast30dValue":
    "Number approved in the last thirty days, measured against the evaluation time",
  "settings.refReqFactsDeniedLast30dValue":
    "Number denied in the last thirty days, measured against the evaluation time",
  "settings.refReqFactsTotalApprovedValue":
    "Number of this requester's requests ever approved",
  "settings.refReqFactsActiveLeaseCountValue":
    "Number of titles this requester currently holds a lease on, dormant leases included",
  "settings.refReqFactsDaysSinceLastRequestValue":
    "Whole days since the requester's previous request; absent with reason no_previous_request when this is their first",
  "settings.refReqFactsLibraryTitleCountValue":
    "Number of titles in the target library",
  "settings.refReqFactsSeasonCountValue":
    "Number of seasons; absent with reason not_a_series for a movie, unknown with reason metadata_unavailable when the request carries no series shape",
  "settings.refReqFactsEpisodeCountValue":
    "Number of regular episodes; absent and unknown as for season_count",
  "settings.refReqFactsAiredEpisodeCountValue":
    "Episodes aired when the request was made, plus those scheduled on or before the evaluation day",
  "settings.refReqFactsUnairedEpisodeCountValue":
    "episode_count minus aired_episode_count, never below zero",
  "settings.refReqFactsNextEpisodeAirDateValue":
    "YYYY-MM-DD of the first episode after the evaluation day; absent with reason no_scheduled_episode when none is scheduled",
  "settings.refReqFactsTheatricalReleaseDateValue":
    "YYYY-MM-DD; absent with reason no_theatrical_release_date when there is none, with reason not_a_movie for a series; unknown with reason not_yet_collected or metadata_unavailable when the dates were not gathered",
  "settings.refReqFactsDigitalReleaseDateValue":
    "YYYY-MM-DD; absent with reason no_digital_release_date when there is none; otherwise as theatrical_release_date",
  "settings.refReqFactsPhysicalReleaseDateValue":
    "YYYY-MM-DD; absent with reason no_physical_release_date when there is none; otherwise as theatrical_release_date",
  "settings.refReqFactsHomeReleaseAvailableValue":
    "True when a digital or physical date is on or before the evaluation day",
  "settings.refReqFactsDaysUntilReleaseValue":
    "Whole days to the earliest known date; absent with reason already_released once it is out, or no_release_date when no date is known",
  "settings.refReqFactsOtherRequesterCountValue":
    "Number of distinct other requesters; unknown with reason catalog_unavailable when Scryer could not read its requests",
  "settings.refReqFactsPendingByOtherRequesterValue":
    "True when another member's request is still waiting on a decision; unknown as for other_requester_count",
  "settings.refReqFactsOnRequesterWatchlistValue":
    "True when a synced watchlist the requester linked holds the title; absent with reason no_watchlist_linked when they linked none; unknown with reason watchlist_not_synced, watchlist_stale or list_store_unreadable when the lists cannot be trusted",
  "settings.refReqFactsRequesterWatchlistDaysValue":
    "Whole days since it first appeared there; absent with reason not_on_a_watchlist when it is not on one; otherwise as on_requester_watchlist",
  "settings.refReqFactsListExcludedValue":
    "True when an exclusion for every list, or for the list behind this request, names the title; unknown with reason list_exclusions_unavailable when they could not be read",
  "settings.refReqFactsRequesterTitlesInLibraryCountValue":
    "Number of titles in the target library created from this requester's requests; unknown with reason requester_titles_unavailable when they could not be counted",
  "settings.refReqFactsStorageRootIdValue":
    "Identifier of the library's default root, or its first root; unknown with reason storage_root_unavailable when the library has none",
  "settings.refReqFactsStorageAvailableBytesValue":
    "Bytes free when Scryer last sampled the root, at most ten minutes before; observed_at says when. Unknown, never zero, with reason storage_not_sampled, storage_sample_stale or storage_capacity_unavailable",
  "settings.refReqFactsStorageTotalBytesValue":
    "Total bytes from the same sample; unknown as for storage_available_bytes",
  "settings.refReqFactsStorageAvailablePercentValue":
    "Available bytes times 100 divided by total bytes, from the same sample; unknown as for storage_available_bytes",
  "move.dialogTitle": "Move titles",
  "move.destinationLibrary": "Destination library",
  "move.destinationRoot": "Destination root",
  "move.destinationRootPlaceholder": "Choose a root",
  "move.actionHeading": "Move to…",
  "move.actionDescription":
    "Move this title's files to another root folder, or to another library.",
  "move.actionButton": "Move To…",
  "move.kindRootHeading": "Move to another root",
  "move.kindLibraryHeading": "Move to another library",
  "move.noOtherRoots":
    "This library has no other root folder to move to. Add one to the library, or move the title to another library.",
  "move.back": "Back",
  "move.next": "Next",
  "move.destinationNoSelection": "No titles are selected.",
  "move.destinationMixedSourceLibraries":
    "The selection spans several libraries; move one library at a time.",
  "move.destinationCrossLibraryNotice":
    "These titles leave their current library and become part of {{library}}.",
  "move.transferIntoLibrary": "Transfers into {{library}}.",
  "move.sameNameWarning":
    "{{library}} already has a title named “{{title}}”. Scryer never merges by name, so this transfer leaves two titles with that name.",
  "move.ambiguousDestinationHelp":
    "Several titles in the destination library share this title's identity, and Scryer will not guess between them. Resolve the identity in the destination library first, then move this title again.",
  "move.ambiguousCandidateShared": "Shares {{identities}}",
  "move.mergeStatement":
    "Merges into “{{title}}”. The two become one title: this title's identity is absorbed and “{{title}}”'s settings win.",
  "move.mergeSummaryHeading": "What this merge does",
  "move.mergeNoDetails": "This merge carries nothing else over.",
  "move.mergeBlockedHeading":
    "This merge cannot run: these records cannot be carried over.",
  "move.mergeCarried":
    "{{files}} media file(s) and {{history}} history entries come along.",
  "move.mergeDropped":
    "{{count}} other record(s) on this title (tags, requests, acquisition state) retire with it.",
  "move.mergeRoleChangesHeading": "{{demotions}} file(s) become extra copies",
  "move.mergeRoleChangesHeadingPlain": "File roles",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED":
    "“{{title}}” already has a primary file for these episodes. The incoming files are kept as extra copies, and nothing already there is replaced.",
  "move.mergeRoleGroup.DESTINATION_PRIMARY_RETAINED_TITLE":
    "“{{title}}” already has a primary file. The incoming file is kept as an extra copy, and nothing already there is replaced.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED":
    "Another file in this move is already the primary for these episodes, so these are kept as extra copies.",
  "move.mergeRoleGroup.SOURCE_PRIMARY_ALREADY_CLAIMED_TITLE":
    "Another file in this move is already the primary, so this one is kept as an extra copy.",
  "move.mergeRoleGroup.COLLAPSED_SOURCE_EPISODES":
    "These files are listed under two episodes here that are one episode at the destination. Each is listed once there.",
  "move.mergeRoleUnnamedFile": "file {{id}}",
  "move.catalogOnlyFastPath":
    "These titles have no files on disk, so this is a catalog-only reassignment: nothing moves and no mode is needed.",
  "move.selectDestinationPrompt": "Choose a destination root to see the plan.",
  "move.previewLoading": "Gathering all the info...",
  "move.gatheringInfo": "Gathering all the info...",
  "move.methodManaged": "Scryer moves files",
  "move.methodManual": "I'll move the files",
  "move.manualLoading": "Loading folder instructions...",
  "move.manualInstructions": "Move the files, then come back and click Next.",
  "move.changeDestination": "Change destination",
  "move.manualMappingChanged":
    "Catalog locations changed. Review the updated folders before clicking Next again.",
  "move.manualStructure":
    "Use the destination folders below, preserving filenames and relative directories. Next updates the catalog and trusts that you moved the files; Scryer will not check or change them.",
  "move.manualSource": "Current folder",
  "move.manualDestination": "Move to folder",
  "move.retryInstructions": "Reload instructions",
  "move.previewFailed": "Failed to preview the move.",
  "move.planChanged":
    "The plan changed since you previewed it. Review the fresh plan before confirming.",
  "move.rePreview": "Preview again",
  "move.summaryTitles": "Titles",
  "move.summaryFiles": "Files",
  "move.summarySize": "Total size",
  "move.sampledItems": "sample",
  "move.blockedHeading": "{{count}} title(s) cannot move yet",
  "move.blockedHelp":
    "Deselect them to move the rest, or wait for their work to finish.",
  "move.deselect": "Deselect",
  "move.deselectedCount": "{{count}} title(s) removed from this move.",
  "move.restoreSelection": "Restore selection",
  "move.titleFileSummary": "{{files}} file(s) · {{size}}",
  "move.freeSpaceRequired":
    "Needs {{required}} on the destination; {{available}} free.",
  "move.freeSpaceUnknown": "unknown",
  "move.freeSpaceInsufficient":
    "The destination does not have enough free space.",
  "move.startRefusedNoSpace":
    "The destination does not have enough free space for this move. Free up space or move fewer titles, then try again.",
  "move.freeSpaceNotProbed": "The destination volume could not be measured.",
  "move.freeSpaceRecycleOtherVolume":
    "The recycle bin is on another volume and needs {{required}}.",
  "move.typedConfirmationPrompt": "Type the phrase to confirm",
  "move.confirm": "Start move",
  "move.startFailed": "Failed to start the move.",
  "move.operationLoading": "Loading the operation…",
  "move.operationLoadFailed": "Failed to load the operation.",
  "move.operationMissing": "That operation no longer exists.",
  "move.operationProgress": "Titles {{titles}} · Files {{files}} · {{bytes}}",
  "move.transferShowMore": "Show more",
  "move.groupShowing": "Showing {{shown}} of {{total}}",
  "move.groupShowMore": "Show {{count}} more",
  "move.transferFilesForTitle": "Show files for {{title}}",
  "move.transferFilePath": "File",
  "move.transferCopyProgress": "Placement",
  "move.transferPlacementAwaitingComparison": "Awaiting comparison",
  "move.transferVerifyProgress": "Verification",
  "move.transferNoFiles": "No file transfers for this title.",
  "move.transferFileState.QUEUED": "Queued",
  "move.transferFileState.WAITING_FOR_STORAGE":
    "Waiting for storage · checking every 2 min",
  "move.transferFileState.DUPLICATE": "Duplicate (no copy)",
  "move.transferFileState.MOVING": "Moving",
  "move.transferFileState.VERIFYING": "Verifying",
  "move.transferFileState.COMPARING": "Comparing files",
  "move.transferFileState.RECORDING": "Recording result",
  "move.transferFileState.DONE": "Done",
  "move.transferFileState.FAILED": "Error",
  "move.transferFileState.BLOCKED": "Blocked",
  "move.transferFileState.CANCELED": "Canceled",
  "move.transferFileState.NOT_PROCESSED": "Not processed",
  "move.transferShowLess": "Show less",
  "move.transferOverallProgress": "Overall progress",
  "move.transferEstimating": "Estimating…",
  "move.transferDisconnected": "Reconnecting…",
  "move.transferEta": "About {{minutes}} min remaining",
  "move.transferColumnTitle": "Title",
  "move.transferColumnStatus": "Status",
  "move.transferColumnFiles": "Files done/total",
  "move.transferColumnCurrentFile": "Current file",
  "move.transferColumnProgress": "Progress",
  "move.transferRange": "{{from}}–{{to}} of {{total}}",
  "move.transferPrevious": "Previous",
  "move.transferNext": "Next",
  "move.transferActive": "{{copying}} moving · {{verifying}} verifying",
  "move.transferActiveRecording":
    "{{copying}} moving · {{verifying}} verifying · {{recording}} recording",
  "move.transferTitleRecording": "Recording results",
  "move.transferDetailPending": "No further details available.",
  "move.assetRenamedAs": "{{from}} → {{to}}",
  "move.assetDeduplicatedAgainst": "{{from}} deduplicated against {{to}}",
  "move.cancelAction": "Cancel operation",
  "move.cancelRequested":
    "Cancellation requested; finishing in-flight work safely.",
  "move.cancelNotPossible": "This operation has already finished.",
  "move.cancelFailed": "Failed to request cancellation.",
  "move.cancelDraining": "Finishing in-flight work",
  "move.resumeAction": "Resume",
  "move.resumeRequested": "Resuming from the last verified checkpoint.",
  "move.resumeNotPossible": "This operation cannot be resumed.",
  "move.resumeFailed": "Failed to resume the operation.",
  "move.retryAction": "Retry",
  "move.retryRequested": "Retrying from the last verified checkpoint.",
  "move.retryNotPossible": "This operation cannot be retried.",
  "move.retryFailed": "Failed to retry the operation.",
  "move.abandonAction": "Abandon",
  "move.abandonRequested":
    "Abandoned. Its titles and roots are released; finished titles are unchanged, and Retry moves the rest once the storage is back.",
  "move.abandonNotPossible": "This operation has already stopped.",
  "move.abandonFailed": "Failed to abandon the operation.",
  "move.stalledNoRunner": "No runner",
  "move.stalledGuidance":
    "No runner is working on this operation. If the storage is back, press Resume. If it is not coming back, press Abandon to release its titles and roots; Retry is available after that.",
  "move.planAgainAction": "Plan again",
  "move.planAgainTitleAction": "Plan this title again",
  "move.planAgainFailed": "Could not open the move dialog.",
  "move.planAgainCatalogBlocked":
    "{{count}} title(s) are left out of Plan again because their catalog update did not finish after the files were verified; Retry finishes them.",
  "move.reason.ownership_conflict":
    "Another operation still owns some of these titles or roots. Wait for it to finish (or cancel it), then retry.",
  "move.reason.storage_error":
    "A file could not be read or written. Nothing was removed from the source. Fix the storage problem (free space, permissions, the mount), then retry; files that already verified are not copied again.",
  "move.reason.verification_mismatch":
    "A copied file did not match its source. The source is untouched and the copy is not trusted. Retry; if the same file fails again, check the destination disk.",
  "move.reason.stale_plan":
    "Something changed under the plan after the preview was taken. Completed titles are consistent. Plan the move again to continue with a fresh preview.",
  "move.reason.merge_unavailable":
    "This title can no longer merge into its destination. Fix the destination title (or deselect it), then plan the move again.",
  "move.reason.catalog_write_failed":
    "The files were copied and verified, but the catalog update failed. Nothing was removed from the source. Retry to finish the catalog update; do not plan a new move for this title until it succeeds.",
  "move.reason.source_cleanup_failed":
    "The move finished but the old copy could not be removed. Retry to remove it, or confirm the title plays from its new location and delete the old folder yourself.",
  "move.reason.stranded":
    "This operation was accepted but never ran. Retry it, or plan the move again.",
  "move.reason.canceled":
    "Canceled at a title boundary. Completed titles are unchanged; retry to move the rest.",
  "move.reason.abandoned":
    "Abandoned. Completed titles are unchanged. Retry once the storage is back.",
  "move.reason.root_unavailable":
    "A root this operation needs is not available. Resume once it is mounted again, or abandon the operation to release its titles.",
  "move.class.ROOT_MOVE": "Moving to the destination root",
  "move.class.CROSS_LIBRARY_TRANSFER": "Transferring to another library",
  "move.class.CATALOG_ONLY": "Catalog only (no files on disk)",
  "move.class.NO_OP": "Already at the destination",
  "move.class.NEEDS_RESOLUTION": "Needs a decision",
  "move.class.INCOMPATIBLE": "Cannot go there",
  "move.planKind.MOVE": "Moves",
  "move.planKind.RENAME": "Renames",
  "move.planKind.MERGE": "Merges",
  "move.planKind.DEDUP": "May merge with identical files",
  "move.planKind.CATALOG_CHANGE": "Catalog changes",
  "move.planKind.ROLE_CHANGE": "Role changes",
  "move.planKind.NO_OP": "No-ops",
  "move.planKind.BLOCKED": "Blocked",
  "move.planKind.UNMANAGED_CONTENT": "Unmanaged content",
  "move.planKind.WARNING": "Warnings",
  "move.operationState.QUEUED": "Queued",
  "move.operationState.PREPARING": "Preparing",
  "move.operationState.MOVING": "Moving",
  "move.operationState.VERIFYING": "Verifying",
  "move.transferDismiss": "Dismiss",
  "move.operationState.RECONCILING": "Finalizing",
  "move.operationState.CLEANING_UP": "Finalizing",
  "move.operationState.COMPLETED": "Completed",
  "move.operationState.COMPLETED_WITH_WARNINGS": "Completed with warnings",
  "move.operationState.CANCELED": "Canceled",
  "move.operationState.FAILED": "Failed",
  "move.checkpointState.PENDING": "Pending",
  "move.checkpointState.MOVING": "Moving",
  "move.checkpointState.VERIFYING": "Verifying",
  "move.checkpointState.RECONCILING": "Finalizing",
  "move.checkpointState.CLEANING_UP": "Finalizing",
  "move.checkpointState.COMPLETED": "Completed",
  "move.checkpointState.COMPLETED_WITH_WARNINGS": "Completed with warnings",
  "move.checkpointState.SKIPPED": "Skipped",
  "move.checkpointState.BLOCKED": "Blocked",
  "move.checkpointState.FAILED": "Failed",
  "move.operationType.TITLE_FOLDER_RECOVERY":
    "Title folder recovery (originals preserved)",
  "move.operationType.FOLDER_REASSIGNMENT": "Folder reassignment",
  "move.operationType.ROOT_MOVE": "Root move",
  "move.operationType.ROOT_CHANGE": "Root change",
  "move.operationType.ROOT_CONSOLIDATION": "Root consolidation",
  "move.operationType.CROSS_LIBRARY_TRANSFER": "Cross-library transfer",
  "move.toastPreparing": "Preparing…",
  "move.toastTitlesProgress": "{{current}} / {{total}} titles",
  "move.toastDoneSubtitle": "Move complete · {{count}} titles",
  "move.toastWarningsSubtitle": "Completed with warnings · {{count}} titles",
  "move.toastWarningsChip": "Some titles need a look in Activity.",
  "move.toastFailedSubtitle": "Move failed",
  "move.toastCanceledSubtitle": "Move canceled",
  "move.startedHeading": "The move started. Follow it in Activity.",
  "move.viewInActivity": "View in Activity",
  "rootChange.rowAction": "Change root",
  "rootChange.unavailableWhileUnsaved":
    "Save or discard the pending root edits first.",
  "rootChange.dialogTitle": "Change root",
  "rootChange.dialogDescription":
    "Everything on {path} moves. A root-wide operation cannot leave a title behind.",
  "rootChange.destinationHeading": "Where this root goes",
  "rootChange.destinationNewPath": "A new path",
  "rootChange.destinationNewPathHelp":
    "The root keeps its identity and its title assignments; only its path changes.",
  "rootChange.destinationExistingRoot": "Another root of this library",
  "rootChange.destinationExistingRootHelp":
    "This root is folded into the one you pick, and its configuration is retired.",
  "rootChange.destinationNoOtherRoots":
    "This library has no other root to fold into.",
  "rootChange.destinationPathPlaceholder": "/mnt/new-disk/movies",
  "rootChange.planChanged":
    "The plan changed since you previewed it. Preview again before confirming.",
  "rootChange.previewFailed": "Failed to preview this root change.",
  "rootChange.previewing": "Reading the whole root.",
  "rootChange.preview": "Preview",
  "rootChange.confirm": "Start",
  "rootChange.startFailed": "Failed to start this root change.",
  "rootChange.startedHeading":
    "The root change started. Follow it in Activity.",
  "rootChange.viewInActivity": "View in Activity",
  "rootChange.identityKeepsRoot":
    "This root keeps its identity and all {titles} of its title assignments.",
  "rootChange.identityKeepsDefault": "It stays this library's default root.",
  "rootChange.identityLosesDefault":
    "It is no longer this library's default root.",
  "rootChange.consolidationStatement":
    "All {titles} titles on this root move onto the root you picked.",
  "rootChange.consolidationRetiresConfiguration":
    "The source root's configuration is retired once everything has landed and all recycling has finished.",
  "rootChange.defaultTransfers":
    "The destination root becomes this library's default, so new content lands there.",
  "rootChange.defaultStays": "This library's default root does not change.",
  "rootChange.accountingHeading": "Every title on this root",
  "rootChange.accountingAssigned": "Assigned",
  "rootChange.accountingRelocating": "Moving",
  "rootChange.accountingCatalogOnly": "Catalog only",
  "rootChange.accountingBlocked": "Blocked",
  "rootChange.accountingDoesNotClose":
    "The counts do not add up to the total. Do not confirm this plan.",
  "rootChange.blockedTitlesHeading":
    "{count} titles cannot enter this operation.",
  "rootChange.blockedTitlesNoExclude":
    "Repair these before starting. A root-wide operation cannot leave a title behind.",
  "rootChange.groupsHeading": "What this consolidation does",
  "rootChange.group.movingIntoUnusedFolders": "Into free folders",
  "rootChange.group.mergingWithDestinationTitles": "Merging",
  "rootChange.group.folderNameCollisions": "Folder name taken",
  "rootChange.group.mediaCollisions": "Media name taken",
  "rootChange.group.dedupEligibleFiles": "May be identical",
  "rootChange.group.companionCollisions": "Companion name taken",
  "rootChange.group.untrackedSourceEntries": "Untracked at the source",
  "rootChange.renamedFoldersHeading": "Folders that change name",
  "rootChange.renamedFoldersSampled": "Only the first folders are listed here.",
  "rootChange.contentHeading": "What is on this root",
  "rootChange.contentManaged": "Tracked media",
  "rootChange.contentCompanions": "Companion files",
  "rootChange.contentUnknown": "Unexplained",
  "rootChange.contentSampled": "Only the first entries are listed here.",
  "rootChange.unknownContentHelp":
    "{bytes} of content nothing tracks. It is never moved, never deleted, and it keeps the old location standing.",
  "rootChange.retirementHeading": "The old location afterwards",
  "rootChange.retirementEmptyDirectoriesOnly":
    "Only empty directories are removed: {count} of them.",
  "rootChange.retirementVerificationFirst":
    "Nothing at the source is removed before its destination copy is verified.",
  "rootChange.retirementRetainedHeading": "Left standing with their contents:",
  "rootChange.retirementBlockedHeading":
    "The old location stays until these are resolved:",
  "rootChange.retirementPermitted":
    "Nothing blocks the old location from being retired.",
  "rootChange.verificationStatement":
    "{files} files ({bytes}) are verified in full at the destination before any source is recycled.",
  "rootChange.insufficientSpace":
    "The destination does not have the {required} this needs.",
  "rootChange.typedConfirmationPrompt": "Type the phrase to confirm",
  "rootChange.reason.root_identity_retained":
    "The root keeps its identity; only its path changes.",
  "rootChange.reason.catalog_only_root_change":
    "No tracked files, so this is a catalog reassignment.",
  "rootChange.reason.title_blocked_for_root_change":
    "This title cannot enter the root change yet.",
  "rootChange.reason.unknown_root_content":
    "Content at the root that no title accounts for.",
  "rootChange.reason.source_retirement_blocked":
    "The old location cannot be retired yet.",
  "rootChange.reason.file_outside_title_folder":
    "A tracked file that sits outside its title's folder.",
  "rootChange.reason.hardlinked_source":
    "The source file has other hard links, which do not follow the move.",
  "rootChange.reason.roots_consolidated":
    "Every title on this root moves onto the destination root.",
  "rootChange.reason.default_root_transferred":
    "The destination root becomes this library's default.",
  "rootChange.reason.moves_into_unused_folder":
    "Moves into a folder nothing occupies.",
  "rootChange.reason.merges_with_destination_title":
    "Merges with a destination title it shares an identity with.",
  "rootChange.reason.folder_name_uniqued":
    "The folder name is taken at the destination, so this one is renamed.",
  "rootChange.reason.catalog_only_consolidation":
    "No tracked files, so this is a catalog reassignment.",
  "rootChange.reason.destination_folder_exists":
    "The destination folder already exists.",
  "rootChange.retirementBlocker.blocked_titles":
    "Some titles cannot enter the operation.",
  "rootChange.retirementBlocker.unexplained_source_content":
    "Content at the source that nothing accounts for.",
  "rootChange.refusal.root_change_path_not_absolute": "Give an absolute path.",
  "rootChange.refusal.root_change_paths_overlap":
    "The new path is inside the old one, or the other way round.",
  "rootChange.refusal.root_change_source_root_is_symlink":
    "This root is a symlink. Point it at the real directory first.",
  "rootChange.refusal.root_change_source_root_unavailable":
    "This root is not readable right now, so its contents cannot be planned.",
  "rootChange.refusal.root_change_destination_not_empty":
    "The new path already holds content. Choose an empty or a new directory.",
  "rootChange.refusal.root_change_destination_parent_missing":
    "The new path's parent directory does not exist.",
  "rootChange.refusal.root_change_destination_is_configured_root":
    "That path is already configured as a root of another library.",
  "rootChange.refusal.root_change_destination_conflicts_with_recycle_bin":
    "That path overlaps the custom recycle bin: it must neither contain the recycle bin nor sit inside it.",
  "rootChange.refusal.root_change_mode_not_supported":
    'A root change always moves the files; "files are already there" is not offered here.',
  "rootChange.refusal.root_consolidation_path_not_absolute":
    "Give an absolute path.",
  "rootChange.refusal.root_consolidation_same_root":
    "A root cannot be folded into itself.",
  "rootChange.refusal.root_consolidation_paths_overlap":
    "One of these roots is inside the other.",
  "rootChange.refusal.root_consolidation_source_root_is_symlink":
    "This root is a symlink. Point it at the real directory first.",
  "rootChange.refusal.root_consolidation_source_root_unavailable":
    "This root is not readable right now, so its contents cannot be planned.",
  "rootChange.refusal.root_consolidation_destination_root_unavailable":
    "The destination root is not readable right now, so what it already holds cannot be planned against.",
  "rootChange.refusal.root_consolidation_mode_not_supported":
    'A consolidation always moves the files; "files are already there" is not offered here.',
  "indexerSearch.queryPlaceholder": "Search every indexer for a release…",
  "indexerSearch.scope.indexers": "Indexers",
  "indexerSearch.scope.indexersAll": "All ({{count}})",
  "indexerSearch.scope.indexersSome": "{{count}} selected",
  "indexerSearch.scope.indexersAllOption": "All indexers",
  "indexerSearch.scope.categories": "Categories",
  "indexerSearch.advanced": "Advanced",
  "indexerSearch.advanced.minSize": "Min size",
  "indexerSearch.advanced.maxSize": "Max size",
  "indexerSearch.advanced.minSeeders": "Min seeders",
  "indexerSearch.advanced.maxAge": "Max age",
  "indexerSearch.advanced.limit": "Upstream page size",
  "indexerSearch.page.next": "Next page",
  "indexerSearch.page.localSort":
    "Sorting and filters apply to this page. Each new page follows the server's newest-first order.",
  "indexerSearch.page.pending":
    "Some indexers are still searching. Continue to check for more results.",
  "indexerSearch.error.capacity":
    "The search cache is full. Start a new search after other searches finish.",
  "indexerSearch.error.cursor":
    "An indexer repeated its page cursor and cannot continue this search.",
  "indexerSearch.error.offset":
    "This search continuation is invalid. Start the search again.",
  "indexerSearch.error.cancelled": "This search was cancelled.",
  "indexerSearch.error.expired":
    "This page has expired. Start the search again.",
  "indexerSearch.error.limited":
    "All selected indexers are cooling down. Try again later.",
  "indexerSearch.error.unavailable":
    "No selected indexer could answer this search.",
  "indexerSearch.unit.gib": "GiB",
  "indexerSearch.unit.days": "days",
  "indexerSearch.unit.perIndexer": "per indexer",
  "indexerSearch.saveSearch": "Saved",
  "indexerSearch.saveCurrentSearch": "Save current search",
  "indexerSearch.savedSearchesEmpty": "No saved searches yet.",
  "indexerSearch.health.releases": "{{count}} releases",
  "indexerSearch.health.indexers": "{{answered}}/{{total}} indexers",
  "indexerSearch.health.elapsed": "{{seconds}}s",
  "indexerSearch.health.stillSearching":
    "{{count}} of {{total}} still searching",
  "indexerSearch.health.failed": "failed",
  "indexerSearch.health.coolingDown": "cooling down",
  "indexerSearch.health.partial": "{{count}} · partial",
  "indexerSearch.health.skipped": "skipped",
  "indexerSearch.health.retryFailed": "Retry failed",
  "indexerSearch.skipReason.indexerDisabled": "Indexer is disabled",
  "indexerSearch.skipReason.temporarilyDisabled": "Temporarily disabled",
  "indexerSearch.skipReason.temporarilyDisabledUntil":
    "Temporarily disabled until {{time}}",
  "indexerSearch.skipReason.backedOff": "In backoff after recent failures",
  "indexerSearch.skipReason.backedOffUntil": "In backoff until {{time}}",
  "indexerSearch.skipReason.noTextSearch": "Does not support text search",
  "indexerSearch.skipReason.queryBudget": "Over its query budget",
  "indexerSearch.skipReason.queryBudgetUntil":
    "Over its query budget until {{time}}",
  "indexerSearch.skipReason.queryBudgetRetryAfter":
    "Over its query budget, can be asked again in {{seconds}} s",
  "indexerSearch.queryBudget.partlySearched":
    "Searched in part: its query budget stopped the remaining requests. Results from the requests it sent are kept.",
  "indexerSearch.caps.fresh": "Capabilities from cached snapshot",
  "indexerSearch.caps.managed": "Capabilities from managed indexer",
  "indexerSearch.caps.refreshed": "Capabilities refreshed",
  "indexerSearch.caps.stale": "Using previous capabilities",
  "indexerSearch.caps.permissive":
    "Capabilities unknown; attempting requested search",
  "indexerSearch.caps.provider": "Capabilities declared by provider",
  "indexerSearch.caps.unknown": "Capability source unavailable",
  "indexerSearch.caps.refreshFailed": "Capability refresh failed",
  "indexerSearch.caps.refreshDeferred": "Capability refresh deferred",
  "indexerSearch.caps.refreshUnavailable": "Capability refresh unavailable",
  "indexerSearch.caps.retryAfter": "Provider retry delay: {{seconds}} seconds",
  "indexerSearch.refine.title": "Refine",
  "indexerSearch.refine.reset": "Reset",
  "indexerSearch.facet.protocol": "Protocol",
  "indexerSearch.facet.resolution": "Resolution",
  "indexerSearch.facet.source": "Source",
  "indexerSearch.facet.videoCodec": "Video codec",
  "indexerSearch.facet.audioCodec": "Audio codec",
  "indexerSearch.facet.audioChannels": "Audio channels",
  "indexerSearch.facet.audio": "Audio & HDR",
  "indexerSearch.facet.flags": "Flags",
  "indexerSearch.facet.indexer": "Indexer",
  "indexerSearch.facet.size": "Size",
  "indexerSearch.facet.usenet": "Usenet",
  "indexerSearch.facet.torrent": "Torrent",
  "indexerSearch.facet.atmos": "Atmos",
  "indexerSearch.facet.dolbyVision": "Dolby Vision",
  "indexerSearch.facet.hdr": "HDR",
  "indexerSearch.facet.freeleech": "Freeleech",
  "indexerSearch.facet.uploadFactor": "{{factor}}× upload",
  "indexerSearch.facet.proper": "Proper",
  "indexerSearch.sizeRange": "{{min}} – {{max}} GiB",
  "indexerSearch.results.matched": "{{count}} shown",
  "indexerSearch.sort.label": "Sort",
  "indexerSearch.column.release": "Release",
  "indexerSearch.column.indexer": "Indexer",
  "indexerSearch.column.size": "Size",
  "indexerSearch.column.age": "Age",
  "indexerSearch.column.peers": "Peers / Grabs",
  "indexerSearch.row.select": "Select release",
  "indexerSearch.row.grab": "Grab",
  "indexerSearch.row.download": "Download file",
  "indexerSearch.download.unavailable":
    "This release is a magnet link and has no file to download",
  "indexerSearch.row.expand": "Show details",
  "indexerSearch.row.collapse": "Hide details",
  "indexerSearch.row.grabs": "{{count}} grabs",
  "indexerSearch.row.swarm":
    "{{seeders}} seeders · {{leechers}} leechers · {{peers}} peers",
  "indexerSearch.protocol.nzb": "NZB",
  "indexerSearch.protocol.torrent": "Torrent",
  "indexerSearch.protocol.http": "HTTP",
  "indexerSearch.detail.title": "Release detail",
  "indexerSearch.detail.publishDate": "Published",
  "indexerSearch.detail.releaseGroup": "Release group",
  "indexerSearch.detail.openOnIndexer": "Open on indexer",
  "indexerSearch.detail.notAvailable": "Not reported",
  "indexerSearch.detail.leechers": "Leechers",
  "indexerSearch.detail.volumeFactors": "Download / upload factor",
  "indexerSearch.detail.minimumSeedRatio": "Minimum seed ratio",
  "indexerSearch.detail.minimumSeedTime": "Minimum seed time",
  "indexerSearch.age.hours": "{{count}} h",
  "indexerSearch.age.days": "{{count}} d",
  "indexerSearch.age.months": "{{count}} mo",
  "indexerSearch.age.years": "{{count}} y",
  "indexerSearch.footer.selected": "{{count}} selected",
  "indexerSearch.footer.grabSelected": "Grab selected",
  "indexerSearch.footer.downloadSelected": "Download {{count}}",
  "indexerSearch.empty.prompt": "Enter a query and search your indexers.",
  "indexerSearch.empty.searching": "Searching indexers…",
  "indexerSearch.empty.noResults": "No releases matched.",
  "grabDialog.title.one": "Grab release",
  "grabDialog.title.many": "Grab {{count}} releases",
  "grabDialog.summary.mix": "MIX",
  "grabDialog.summary.mixed": "{{count}} selected releases",
  "grabDialog.assign.label": "Assign to title",
  "grabDialog.assign.placeholder": "Search your library titles…",
  "grabDialog.assign.count": "{{shown}} of {{total}} titles",
  "grabDialog.assign.loading": "Searching titles…",
  "grabDialog.assign.empty": "No library title matched.",
  "grabDialog.gap.missing": "{{count}} missing",
  "grabDialog.gap.complete": "Complete",
  "grabDialog.gap.wanted": "Wanted",
  "grabDialog.season": "Season",
  "grabDialog.episode": "Episode",
  "grabDialog.episodic.help":
    "Leave both blank and Scryer reads the season and episode from the release name.",
  "grabDialog.episodic.incomplete":
    "Enter both a season and an episode, or leave both blank.",
  "grabDialog.assign.suggested": "Suggested titles",
  "grabDialog.routing.loading": "Resolving download clients…",
  "grabDialog.routing.single": "1 release",
  "grabDialog.routing.group": "{{count}} releases",
  "grabDialog.category": "Category",
  "grabDialog.category.default": "Client default",
  "grabDialog.footer.partial": "{{count}} submitted",
  "grabDialog.cta.grab": "Grab",
  "grabDialog.client": "Download client",
  "grabDialog.client.placeholder": "Choose a download client",
  "grabDialog.client.none": "No download client is enabled.",
  "grabDialog.option.replace": "Replace the existing file with this release",
  "grabDialog.option.acknowledge":
    "I understand this release is rejected by {{codes}}",
  "grabDialog.conflict": "{{name}} already has a download in progress.",
  "grabDialog.status.unlinked": "Sent {{name}} to {{client}}",
  "grabDialog.status.failed": "{{name}}: {{reason}}",
  "grabDialog.error.expired":
    "That release is no longer in a live search. Run the search again.",
  "grabDialog.error.additionalScope":
    "{{name}} covers more than one episode, so it cannot be queued as an additional file. Only a movie or a single episode can.",
  "settings.titleTags": "Tags",
  "settings.titleTagsExisting": "Defined tags",
  "settings.titleTagsHelp":
    "Tags defined here are the only tags anyone can apply to a title. Renaming one rewrites every title and delay profile that carries it; deleting one strips it from every title.",
  "settings.titleTagsNone": "No tags are defined yet.",
  "settings.titleTagsLoadError": "Tags could not be loaded.",
  "settings.titleTagLabelLabel": "Label",
  "settings.titleTagLabelPlaceholder": "keep",
  "settings.titleTagLabelHelp":
    "Stored in lowercase with extra spaces removed. Up to 64 characters.",
  "settings.titleTagDescriptionLabel": "Description",
  "settings.titleTagDescriptionPlaceholder": "What this tag is for (optional)",
  "settings.titleTagTitleCount": "Titles",
  "settings.titleTagCreate": "Define tag",
  "settings.titleTagCreateNew": "Define a new tag",
  "settings.titleTagEdit": "Edit tag",
  "settings.titleTagSaved": "Tag saved.",
  "settings.titleTagSaveError": "The tag could not be saved.",
  "settings.titleTagDeleteError": "The tag could not be deleted.",
  "settings.titleTagDeleted": "Deleted {{label}} from {{count}} titles.",
  "settings.titleTagDeleteConfirmTitle": "Delete tag",
  "settings.titleTagDeleteConfirm":
    "{{label}} is on {{count}} titles. Deleting it removes it from every one of them and from any delay profile that filters on it. Rules that name it stop matching.",
  "settings.titleTagLabelRequired": "Enter a label for the tag.",
  "settings.titleTagLabelReserved":
    "Labels cannot start with scryer:, which is reserved for settings Scryer writes itself.",
  "settings.titleTagLabelTooLong": "A label can be at most 64 characters.",
  "settings.titleTagLabelInvalid": "A label cannot contain control characters.",
  "settings.titleTagRenameSummary":
    "Renamed to {{label}}. Rewrote {{titles}} titles, {{seriesMovies}} series movies, and {{delayProfiles}} delay profiles.",
  "settings.titleTagRenameWarning":
    "Rule sources are never rewritten, so {{count}} rule references still name the old label {{label}} and will stop matching: {{references}}.",
  "settings.titleTagReferenceLifecycleRuleSets":
    "{{count}} lifecycle rule sets",
  "settings.titleTagReferenceReleaseRuleSets": "{{count}} release rule sets",
  "settings.titleTagReferenceManagedTagFilters":
    "{{count}} managed tag filters",
  "settings.titleTagReferenceRequestRuleSets": "{{count}} request rule sets",
  "title.tagsLabel": "Tags",
  "title.tagsNone": "No tags",
  "title.tagsAdd": "Add a tag…",
  "title.tagsRemove": "Remove {{label}}",
  "title.tagsEmptyRegistry":
    "No tags are defined yet. An administrator defines them in Settings > Tags.",
  "title.bulkAddTags": "Add tags",
  "title.bulkAddedQualityProfiles": "Added quality profiles",
  "title.bulkQualityProfileSkipped":
    "{{count}} titles left unchanged: {{reason}}",
  "title.bulkQualityProfileSkippedOther": "The change does not apply to them.",
  "title.bulkRemoveTags": "Remove tags",
  "title.catalogFilters.themes": "Themes",
  "title.catalogFilters.selectThemes": "Select themes...",
  "title.catalogFilters.userTags": "Tags",
  "title.catalogFilters.selectUserTags": "Select tags...",
  "title.catalogFilters.incompleteFiles": "Missing or partial",
  "title.catalogFilters.onDiskFiles": "Complete or needs attention",
  "title.catalogFilters.presenceMissing": "Missing",
  "title.catalogFilters.presenceMissingHint": "Nothing on disk at all.",
  "title.catalogFilters.presencePartial": "Partial",
  "title.catalogFilters.presencePartialHint":
    "Some files on disk and some monitored episodes that have aired without one. Movies hold a single file, so they are never partial.",
  "title.catalogFilters.presenceComplete": "Complete",
  "title.catalogFilters.presenceCompleteHint":
    "Everything monitored is on disk: every monitored episode that has aired has a file, or the movie's own file is present.",
  "title.catalogFilters.needsAttention": "Needs attention",
  "title.catalogFilters.needsAttentionHint":
    "Holds a file whose scan failed or that needs review, so something has to be looked at before it is usable.",
  "settings.titleTagSeriesMovieCount": "Series movies",
  "settings.lifecycleActionAddTags": "Add tags",
  "settings.lifecycleActionRemoveTags": "Remove tags",
  "settings.lifecycleTemplateTaggedForRemovalTitle": "Tagged for removal",
  "settings.lifecycleTemplateTaggedForRemovalDescription":
    'Caution: this template deletes the title and its files. It matches anything carrying the "remove" tag, after a week\'s grace, so tagging a title by hand is the whole trigger and untagging it inside the week calls the deletion off. Define "remove" in Settings > Tags first.',
  "settings.lifecycleTemplateFlagForReviewTitle": "Flag for review",
  "settings.lifecycleTemplateFlagForReviewDescription":
    "Adds the needs-review tag to anything imported more than a year ago, so a person can decide what to do with it. Nothing is deleted.",
  "mediaFile.allInfo": "Info",
  "mediaFile.noAnalysis": "No native analysis recorded for this file yet.",
  "mediaInfo.sectionFile": "File",
  "mediaInfo.sectionVideo": "Video",
  "mediaInfo.sectionAudio": "Audio tracks",
  "mediaInfo.sectionSubtitles": "Subtitle tracks",
  "mediaInfo.sectionCaptions": "Caption services",
  "mediaInfo.sectionRelease": "Release",
  "mediaInfo.sectionChapters": "Chapters",
  "mediaInfo.sectionAttachments": "Attachments",
  "mediaInfo.path": "Path",
  "mediaInfo.size": "Size",
  "mediaInfo.container": "Container",
  "mediaInfo.duration": "Duration",
  "mediaInfo.chapterCount": "Chapters",
  "mediaInfo.scanStatus": "Scan status",
  "mediaInfo.role": "Role",
  "mediaInfo.added": "Added",
  "mediaInfo.originalPath": "Original path",
  "mediaInfo.releaseHash": "Release hash",
  "mediaInfo.resolution": "Resolution",
  "mediaInfo.videoCodec": "Codec",
  "mediaInfo.profile": "Profile",
  "mediaInfo.bitDepth": "Bit depth",
  "mediaInfo.hdr": "HDR",
  "mediaInfo.threeD": "3D",
  "mediaInfo.frameRate": "Frame rate",
  "mediaInfo.videoBitrate": "Video bitrate",
  "mediaInfo.pixelFormat": "Pixel format",
  "mediaInfo.fieldOrder": "Field order",
  "mediaInfo.aspectRatio": "Aspect ratio",
  "mediaInfo.rotation": "Rotation",
  "mediaInfo.color": "Color primaries / transfer / matrix",
  "mediaInfo.contentLight": "Content light MaxCLL / MaxFALL",
  "mediaInfo.masteringDisplay": "Mastering display luminance",
  "mediaInfo.dolbyVision": "Dolby Vision profile",
  "mediaInfo.sceneName": "Scene name",
  "mediaInfo.releaseGroup": "Release group",
  "mediaInfo.sourceType": "Source",
  "mediaInfo.parsedResolution": "Parsed resolution",
  "mediaInfo.parsedVideoCodec": "Parsed video codec",
  "mediaInfo.parsedAudioCodec": "Parsed audio codec",
  "mediaInfo.edition": "Edition",
  "mediaInfo.indexer": "Indexer",
  "mediaInfo.grabbedTitle": "Grabbed release",
  "mediaInfo.grabbedAt": "Grabbed at",
  "mediaInfo.acquisitionScore": "Acquisition score",
  "mediaInfo.sectionReleaseListing": "Release listing",
  "mediaInfo.listingPublishedAt": "Published",
  "mediaInfo.listingAgeAtGrab": "Age at grab",
  "mediaInfo.listingAgeDay": "{{count}} day",
  "mediaInfo.listingAgeDays": "{{count}} days",
  "mediaInfo.listingThumbsUp": "Votes up",
  "mediaInfo.listingThumbsDown": "Votes down",
  "mediaInfo.listingPasswordProtected": "Password protected",
  "mediaInfo.listingIndexerLanguages": "Indexer languages",
  "mediaInfo.listingCapturedAt": "Captured at",
  "mediaInfo.colIndex": "#",
  "mediaInfo.colLanguage": "Language",
  "mediaInfo.colCodec": "Codec",
  "mediaInfo.colProfile": "Profile",
  "mediaInfo.colChannels": "Channels",
  "mediaInfo.colBitrate": "Bitrate",
  "mediaInfo.colSampleRate": "Sample rate",
  "mediaInfo.colSampleDepth": "Sample depth",
  "mediaInfo.colRoles": "Roles",
  "mediaInfo.colName": "Name",
  "mediaInfo.inferredLanguageFootnote":
    "Inferred from the track name because the track has no language field.",
  "mediaInfo.colForced": "Forced",
  "mediaInfo.colDefault": "Default",
  "mediaInfo.colStart": "Start",
  "mediaInfo.colEnd": "End",
  "mediaInfo.colTitle": "Title",
  "mediaInfo.colType": "Type",
  "mediaInfo.colSize": "Size",
  "mediaInfo.roleDefault": "Default",
  "mediaInfo.roleForced": "Forced",
  "mediaInfo.roleOriginal": "Original",
  "nav.lists": "Lists",
  "lists.commandDescription":
    "Follow public lists and charts and add their titles automatically.",
  "lists.tab.public": "Public lists",
  "lists.tab.exclusions": "Exclusions",
  "lists.exclusions.commandDescription": "Titles that no list may add.",
  "lists.action.retry": "Try again",
  "lists.action.syncAll": "Sync all",
  "lists.action.syncNow": "Sync now",
  "lists.action.unfollow": "Unfollow",
  "lists.url.label": "Follow a list by URL",
  "lists.url.placeholder": "Paste a list or chart URL",
  "lists.url.submit": "Check list",
  "lists.url.help": "Paste the address of a list from a supported provider.",
  "lists.url.recognized": "{{provider}} · {{list}}",
  "lists.url.unrecognized":
    "This address isn't a list Scryer can follow. Check the provider catalog below for supported lists.",
  "lists.followed.heading": "Followed lists",
  "lists.followed.empty": "No public lists are being followed yet.",
  "lists.followed.emptyManager":
    "No public lists yet. Paste a list URL above or pick one from the catalog below.",
  "lists.table.list": "List",
  "lists.table.coverage": "Coverage",
  "lists.table.mode": "Mode",
  "lists.table.lastSync": "Last sync",
  "lists.table.neverSynced": "Not synced yet",
  "lists.catalog.heading": "Browse lists",
  "lists.catalog.providers": "List providers",
  "lists.catalog.empty": "No list providers are installed.",
  "lists.catalog.follow": "Follow",
  "lists.catalog.followed": "Followed",
  "lists.catalog.every": "Syncs every {{interval}}",
  "lists.catalog.auth.memberAccount": "Member account",
  "lists.catalog.auth.serverKey": "Server API key",
  "lists.interval.minutes": "{{count}} min",
  "lists.interval.hours": "{{count}} h",
  "lists.interval.days": "{{count}} d",
  "lists.kind.movie": "Movies",
  "lists.kind.series": "Series",
  "lists.kind.anime": "Anime",
  "lists.mode.add": "Add",
  "lists.mode.hold": "Hold for approval",
  "lists.mode.request": "Request",
  "lists.mode.discover": "Only show in Discover",
  "lists.modeHelp.add":
    "Adds new titles with the monitoring chosen for each kind. Monitored titles are searched; unmonitored ones are not.",
  "lists.modeHelp.hold":
    "Creates a pending request for each new title so someone can approve it.",
  "lists.modeHelp.request": "Requests new titles for a member.",
  "lists.modeHelp.discover":
    "Records the list's titles without adding anything.",
  "lists.mode.discoverUnavailable": "Available once lists appear in Discover.",
  "lists.onLeave.keep": "Keep the title",
  "lists.onLeave.log": "Log it",
  "lists.onLeave.unmonitor": "Unmonitor the title",
  "lists.onLeave.tag": "Tag the title",
  "lists.syncState.ok": "Synced",
  "lists.syncState.new": "Not synced yet",
  "lists.syncState.waiting": "Waiting to sync",
  "lists.syncState.fail": "Sync failed",
  "lists.syncState.off": "Paused",
  "lists.membershipState.inLibrary": "In library",
  "lists.membershipState.added": "Added",
  "lists.membershipState.requested": "Requested",
  "lists.membershipState.held": "Held for approval",
  "lists.membershipState.rejected": "Declined",
  "lists.membershipState.filtered": "Filtered",
  "lists.membershipState.excluded": "Excluded",
  "lists.membershipState.unresolved": "Couldn't match",
  "lists.membershipState.blockedPermission": "Not permitted",
  "lists.membershipState.discover": "Discover only",
  "lists.membershipState.pending": "Waiting",
  "lists.reason.mediaTypeNotIncluded":
    "This list is not set to keep this kind of title.",
  "lists.reason.noRoute": "No library is chosen for this kind of title.",
  "lists.reason.duplicateTarget":
    "Another entry on this list is the same title.",
  "lists.reason.specials": "Specials are not kept from this list.",
  "lists.reason.filler": "Left out by the filler setting.",
  "lists.reason.recap": "Left out by the recap setting.",
  "lists.reason.rating": "Its rating is below the minimum.",
  "lists.reason.missingRating": "It has no rating to compare with the minimum.",
  "lists.reason.genre": "It has a genre or theme this list leaves out.",
  "lists.reason.missingGenre":
    "Its genres are not known yet, so the genre filter cannot pass it.",
  "lists.reason.adult": "It is an adult title, which this list leaves out.",
  "lists.reason.missingAdult":
    "Whether it is an adult title is not known yet, so the adult filter cannot pass it.",
  "lists.reason.releaseYear": "Its release year is outside the range.",
  "lists.reason.missingReleaseYear": "Its release year is not known.",
  "lists.reason.format": "Its format is not one this list keeps.",
  "lists.reason.language": "Its original language is not one this list keeps.",
  "lists.reason.missingLanguage": "Its original language is not known.",
  "lists.reason.streamingService": "It is on one of your streaming services.",
  "lists.reason.unreleased": "It has not been released yet.",
  "lists.reason.missingReleaseDate": "Its release date is not known.",
  "lists.reason.directorCredit": "It is not a directing credit.",
  "lists.reason.sequelWithoutBase":
    "It is a sequel to a title that is not in the library.",
  "lists.reason.ambiguousSeriesMovie":
    "It could be more than one movie of a series, so it was not matched.",
  "lists.reason.notPermitted":
    "The list's owner is not allowed to add or request it.",
  "lists.reason.refused": "Adding it was refused.",
  "lists.reason.notFound": "It could not be found when it was added.",
  "lists.reason.actionFailed": "Adding it failed. The next sync tries again.",
  "lists.reason.requestRejected": "The request for it was declined.",
  "lists.runOutcome.succeeded": "Succeeded",
  "lists.runOutcome.failed": "Failed",
  "lists.runOutcome.skipped": "Skipped",
  "lists.counts.inLibrary": "In library",
  "lists.counts.added": "Added",
  "lists.counts.requested": "Requested",
  "lists.counts.held": "Held",
  "lists.counts.filtered": "Filtered",
  "lists.counts.excluded": "Excluded",
  "lists.counts.unresolved": "Couldn't match",
  "lists.counts.empty": "Nothing synced yet",
  "lists.follow.title": "Follow list",
  "lists.follow.editTitle": "Edit list",
  "lists.follow.submit": "Follow list",
  "lists.follow.sourceHeading": "List details",
  "lists.follow.order": "List order",
  "lists.follow.orderHint": "Titles are read from the list in this order.",
  "lists.follow.orderUnset": "Default order",
  "lists.follow.order.rank": "The list's own ranking",
  "lists.follow.order.added": "Date added",
  "lists.follow.order.released": "Release date",
  "lists.follow.name": "Name",
  "lists.follow.kinds": "Include",
  "lists.follow.modeHeading": "When a new title appears",
  "lists.follow.routesHeading": "Where titles go",
  "lists.follow.filtersHeading": "Filters",
  "lists.follow.syncHeading": "Sync",
  "lists.follow.maxPerSync": "Most titles per sync",
  "lists.follow.maxPerSyncPlaceholder": "No limit",
  "lists.follow.onLeave": "When a title leaves the list",
  "lists.follow.problem.name": "Give the list a name.",
  "lists.follow.problem.kinds": "Include at least one kind of title.",
  "lists.follow.problem.mode": "Choose what happens to new titles.",
  "lists.follow.problem.route": "Choose a library for every included kind.",
  "lists.follow.problem.maxPerSync": "The limit must be at least 1.",
  "lists.follow.problem.params": "Fill in the required list details.",
  "lists.route.heading": "{{kind}}",
  "lists.route.noLibrary": "You don't manage a library for this kind of title.",
  "lists.filter.rating": "Minimum rating",
  "lists.filter.ratings": "Ratings",
  "lists.filter.all": "All",
  "lists.filter.any": "At least one",
  "lists.filter.match": "Match rating minimums",
  "lists.filter.canonical": "Excluded genres/themes",
  "lists.filter.searchCanonical": "Search genres and themes…",
  "lists.filter.vocabularyError":
    "Canonical genres and themes are unavailable.",
  "lists.filter.retry": "Retry",
  "lists.filter.unavailable": "Unavailable: {{label}}",
  "lists.filter.unresolved": "Needs correction: {{label}}",
  "lists.filter.excludeAdult": "Exclude adult titles",
  "lists.filter.excludeAdultHelp":
    "Leaves out titles marked as adult. A title whose details are not known yet is left out until they are.",
  "title.tagsCreateSelect": "Create “{{label}}” and select",
  "title.tagsSearch": "Search or create a tag…",
  "lists.filter.ratingScale": "Rating source",
  "lists.filter.ratingPlaceholder": "Any",
  "lists.filter.scale.tmdb": "TMDB",
  "lists.filter.scale.imdb": "IMDb",
  "lists.filter.releaseYear": "Release year",
  "lists.filter.yearFrom": "From",
  "lists.filter.yearTo": "To",
  "lists.filter.excludeGenres": "Skip genres",
  "lists.filter.excludeGenresPlaceholder": "horror, documentary",
  "lists.filter.languages": "Original languages",
  "lists.filter.languagesPlaceholder": "en, ja",
  "lists.filter.releasedOnly": "Released titles only",
  "lists.filter.releasedOnlyHelp":
    "Skip titles that haven't been released yet. They are checked again on every sync.",
  "lists.preview.heading": "Preview",
  "lists.preview.nextSyncHeading": "Next sync would add",
  "lists.preview.run": "Preview",
  "lists.preview.failed": "Couldn't preview this list.",
  "lists.preview.total": "On list",
  "lists.preview.inLibrary": "In library",
  "lists.preview.wouldAdd": "Would add",
  "lists.preview.filtered": "Filtered",
  "lists.preview.excluded": "Excluded",
  "lists.preview.unresolved": "No match",
  "lists.preview.unresolvedHelp":
    "{{count}} titles couldn't be matched yet. They are retried on every sync.",
  "lists.preview.wouldAddHeading": "Titles the next sync would add",
  "lists.preview.nothingToAdd": "Nothing new to add right now.",
  "lists.detail.coverage": "Coverage",
  "lists.detail.settings": "Settings",
  "lists.plexCollection.heading": "Plex collection",
  "lists.plexCollection.toggle": "Show this list in Plex as a collection",
  "lists.plexCollection.help":
    "The collection is named after the list. Titles join it while they are on the list and leave it when they drop off. Collections you made in Plex are never changed.",
  "lists.plexCollection.status":
    "{{pushed}} Plex items are in the collection, from {{titles}} titles on the list.",
  "lists.plexCollection.failed":
    "{{count}} items could not be updated: {{error}}",
  "lists.plexCollection.syncNow": "Sync Plex collections now",
  "lists.plexCollection.syncQueued": "Plex collection sync started.",
  "lists.plexCollection.saveFailed":
    "Could not change the Plex collection setting.",
  "lists.plexCollection.syncFailed": "Could not start a Plex collection sync.",
  "lists.plexCollection.sortTitle": "Sorts in Plex as {{sortTitle}}",
  "lists.plexCollection.order": "Collection order",
  "lists.plexCollection.orderTitle": "Plex collection order",
  "lists.plexCollection.orderHelp":
    "Each provider has a block of numbers, from !1000_ to !9000_, and its lists sort inside it. Moving a list keeps it in its provider's block; moving a provider moves its whole block. Changes made in Plex are replaced the next time the order changes here.",
  "lists.plexCollection.orderEmpty":
    "No lists are shown in Plex as collections yet.",
  "lists.plexCollection.moveUp": "Move up",
  "lists.plexCollection.moveDown": "Move down",
  "lists.plexCollection.moveFailed": "Could not change the collection order.",
  "settings.collectionPosters.title": "Collection posters",
  "settings.collectionPosters.list": "List",
  "settings.collectionPosters.poster": "Poster",
  "settings.collectionPosters.on": "On",
  "settings.collectionPosters.off": "Off",
  "settings.collectionPosters.help":
    "Scryer uploads a poster again only when you change its design here; a poster changed in Plex is left alone until then.",
  "settings.collectionPosters.empty":
    "No lists are shown in Plex as collections yet.",
  "settings.collectionPosters.enabled": "Draw this collection's poster",
  "settings.collectionPosters.background": "Background",
  "settings.collectionPosters.label": "Label",
  "settings.collectionPosters.labelHelp":
    "Leave empty to show the list's name.",
  "settings.collectionPosters.logoSource": "Logo",
  "settings.collectionPosters.logoSource.provider": "Provider's logo",
  "settings.collectionPosters.logoSource.custom": "My image",
  "settings.collectionPosters.logoSource.none": "None",
  "settings.collectionPosters.logoUpload": "Upload image",
  "settings.collectionPosters.logoReplace": "Replace image",
  "settings.collectionPosters.logoHelp":
    "PNG, JPEG or WebP up to 2 MB, scaled to fit above the label. A transparent background looks best.",
  "settings.collectionPosters.logoMissing":
    "No image uploaded yet: PNG, JPEG or WebP up to 2 MB. Until then no logo is drawn.",
  "settings.collectionPosters.logoTooLarge": "That image is over 2 MB.",
  "settings.collectionPosters.logoUploaded":
    "Image uploaded; save the poster to use it.",
  "settings.collectionPosters.logoUploadFailed": "Could not upload the image.",
  "settings.collectionPosters.noLogo": "Scryer has no logo for this provider.",
  "settings.collectionPosters.resetColour": "Provider colour",
  "settings.collectionPosters.save": "Save poster",
  "settings.collectionPosters.saved":
    "Poster saved; it reaches Plex on the next collection sync.",
  "settings.collectionPosters.saveFailed": "Could not save the poster.",
  "settings.collectionPosters.previewAlt": "Poster preview for {{name}}",
  "lists.detail.interval": "Schedule",
  "lists.detail.nextSync": "Next sync",
  "lists.detail.noCap": "No limit",
  "lists.detail.openAtProvider": "Open at the provider",
  "lists.detail.pausedUntil":
    "The provider asked Scryer to slow down. Syncing resumes after {{time}}.",
  "lists.detail.titles": "Titles ({{count}})",
  "lists.detail.title": "Title",
  "lists.detail.state": "State",
  "lists.detail.noTitles": "No titles recorded yet.",
  "lists.detail.sourceRank": "Source rank",
  "lists.detail.pageRange": "Entries {{from}}–{{to}} of {{total}}",
  "lists.detail.previousPage": "Previous",
  "lists.detail.nextPage": "Next",
  "lists.detail.history": "Sync history",
  "lists.detail.noRuns": "No syncs yet.",
  "lists.detail.olderRuns": "Show older syncs",
  "lists.detail.runCounts":
    "{{total}} on list · {{added}} added · {{held}} held",
  "lists.unfollow.title": "Unfollow {{name}}?",
  "lists.unfollow.description":
    "Scryer stops syncing this list. Titles stay in your library, and pending requests stay in Requests.",
  "lists.status.followed": "Following {{name}}.",
  "lists.status.updated": "Saved {{name}}.",
  "lists.status.unfollowed": "Stopped following {{name}}.",
  "lists.status.syncQueued": "Syncing {{name}}.",
  "lists.status.syncAllQueued": "Syncing all lists.",
  "lists.refusal.alreadyFollowed": "This list is already followed.",
  "lists.refusal.sourceRequired":
    "Choose a provider and a list, or paste a link.",
  "lists.refusal.linkNotRecognized":
    "That link is not a list Scryer can follow.",
  "lists.refusal.providerNotInstalled": "That list provider is not installed.",
  "lists.refusal.providerUnavailable":
    "That list provider is unavailable right now.",
  "lists.refusal.sourceNotOffered": "That provider does not offer this list.",
  "lists.refusal.chartUnavailable": "That chart is no longer available.",
  "lists.refusal.memberAccountOnly":
    "That list needs a member’s own account and cannot be followed for everyone.",
  "lists.refusal.modeNotAllowed":
    "That action is not available for this kind of list.",
  "lists.refusal.kindsRequired": "Choose at least one kind of title.",
  "lists.refusal.routeLibraryRequired":
    "Choose a library for every kind of title.",
  "lists.refusal.routeLibraryNotFound": "A chosen library no longer exists.",
  "lists.refusal.routeAudioLanguageUnknown":
    "A route's audio language is not one Scryer recognizes.",
  "lists.refusal.syncCapInvalid":
    "The most titles per sync must be at least 1.",
  "lists.refusal.disabled": "This list is turned off. Turn it on to sync it.",
  "lists.refusal.exclusionIdsRequired": "An exclusion needs at least one ID.",
  "lists.refusal.exclusionTitleRequired": "An exclusion needs a title.",
  "lists.refusal.accountRequired": "Choose a connected account.",
  "lists.refusal.accountReconnectRequired":
    "Reconnect this account to keep using it.",
  "lists.refusal.accountProviderMismatch":
    "That account belongs to a different provider.",
  "lists.refusal.accountIdentityMissing":
    "The provider did not say whose account this is. Connect again.",
  "lists.refusal.accountIdentityUnverified":
    "The account could not be verified. Reconnect it.",
  "lists.refusal.accountLinkingUnsupported":
    "This provider does not support connecting an account.",
  "lists.refusal.accountLinkOriginInvalid":
    "Account linking cannot start from this address.",
  "lists.refusal.accountLinksTooMany":
    "Too many account connections are waiting to be finished. Finish one or wait for it to expire, then connect again.",
  "lists.refusal.accountLinkResultInvalid":
    "The provider’s answer was not usable. Start the connection again.",
  "lists.refusal.accountLinkIssuerInvalid":
    "The answer did not come from the provider. Start the connection again.",
  "lists.refusal.accountKeyUnsupported":
    "This provider’s accounts are not connected with a key.",
  "lists.refusal.accountKeyRequired":
    "This provider connects with a key of your own, and the installed provider plugin does not ask for one. An administrator needs to update the plugin.",
  "lists.refusal.accountKeyInvalid":
    "That does not look like a key. Paste it as one line, without spaces.",
  "lists.refusal.accountKeyRejected":
    "The provider did not accept that key. Check that you copied all of it, then try again.",
  "lists.refusal.accountAuthUnavailable":
    "Account connections are not available on this server.",
  "lists.refusal.accountAuthAccessDenied":
    "The provider did not grant access. Connect again and approve the request.",
  "lists.refusal.accountAuthAuthorizationFailed":
    "The provider did not accept the approval. Start the connection again.",
  "lists.refusal.accountAuthBusy":
    "Scryer is handling too many account connections right now. Try again in a moment.",
  "lists.refusal.accountAuthInstanceUnrecognized":
    "Scryer’s sign-in service could not confirm this server. Try again in a few minutes. If it keeps happening, an administrator should check that the server’s clock is right and that it can reach the internet.",
  "lists.refusal.accountAuthInvalidProviderApp":
    "This server’s own app for the provider has a callback address that does not match the address Scryer is opened at. An administrator needs to correct it in the provider’s settings.",
  "lists.refusal.accountAuthInvalidProviderResponse":
    "The provider’s answer was not usable. Start the connection again.",
  "lists.refusal.accountAuthInvalidRequest":
    "The connection request was not usable. Start the connection again.",
  "lists.refusal.accountAuthProviderNotConfigured":
    "This provider is not set up for account connections yet. An administrator needs to finish setting the provider up.",
  "lists.refusal.accountAuthProviderRejected":
    "The provider refused the connection. Start the connection again.",
  "lists.refusal.accountAuthProviderUnavailable":
    "The provider is not answering right now. Try again later.",
  "lists.refusal.accountAuthRateLimited":
    "The provider asked Scryer to slow down. Wait a minute, then try again.",
  "lists.refusal.accountAuthReconnectRequired":
    "The provider no longer accepts this sign-in. Start the connection again.",
  "lists.refusal.accountAuthRelayUnavailable":
    "Scryer’s sign-in service is not answering right now. Try again later.",
  "lists.refusal.accountAuthTransportUnavailable":
    "This server could not reach the provider. Check its internet connection, then try again.",
  "lists.refusal.accountAuthUnsupported":
    "This provider’s accounts cannot be connected this way.",
  "lists.refusal.accountAuthUnsupportedProviderApp":
    "This provider does not take an app of your own. An administrator needs to remove it from the provider’s settings.",
  "lists.refusal.providerAppUnsupported":
    "This provider does not take an app of your own.",
  "lists.refusal.providerAppRedirectInvalid":
    "The redirect URI is not a valid URL.",
  "lists.refusal.providerAppIncomplete":
    "A provider app needs a client ID, a secret where the provider requires one, and a valid account callback URI.",
  "lists.exclusions.addHeading": "Exclude a title",
  "lists.exclusions.titleLabel": "Title",
  "lists.exclusions.titlePlaceholder": "Search for a title",
  "lists.exclusions.yearLabel": "Year",
  "lists.exclusions.kindLabel": "Kind",
  "lists.exclusions.idsLabel": "External IDs",
  "lists.exclusions.idsHelp": "Separate with commas, as source:id.",
  "lists.exclusions.scopeLabel": "Applies to",
  "lists.exclusions.scopeAll": "All lists",
  "lists.exclusions.scopeList": "Only {{name}}",
  "lists.exclusions.add": "Exclude",
  "lists.exclusions.added": "{{name}} is excluded from lists.",
  "lists.exclusions.removed": "{{name}} can be added by lists again.",
  "lists.exclusions.empty": "No titles are excluded.",
  "lists.exclusions.created": "Added",
  "lists.exclusions.remove": "Remove exclusion for {{name}}",
  "lists.exclusions.removeTitle": "Remove exclusion for {{name}}?",
  "lists.exclusions.removeDescription":
    "Lists may add this title again on their next sync.",
  "lists.exclusions.deleteCheckbox": "Also exclude from lists",
  "lists.exclusions.deleteNoIds":
    "{{name}} was removed, but it has no external IDs to exclude from lists.",
  "lists.exclusions.deleteFailed":
    "{{name}} was removed, but excluding it from lists failed. Add the exclusion on the Lists page.",
  "lists.exclusions.bulkDeleteNoIds":
    "{{count}} of the removed titles have no external IDs to exclude from lists.",
  "lists.exclusions.bulkDeleteFailed":
    "Excluding {{count}} of the removed titles from lists failed. Add those exclusions on the Lists page.",
  "lists.policy.heading": "Member list policy",
  "lists.policy.help":
    "Controls how members' personal lists turn into requests.",
  "lists.policy.empty": "No members to show.",
  "lists.policy.member": "Member",
  "lists.policy.requests30d": "List requests (30 days)",
  "lists.policy.policy": "Policy",
  "lists.policy.policyFor": "List policy for {{name}}",
  "lists.policy.value.auto": "Auto-approve",
  "lists.policy.value.approval": "Needs approval",
  "lists.policy.value.none": "Lists not allowed",
  "lists.providerSettings.heading": "Provider settings",
  "lists.providerSettings.copy":
    "Shared by every list from this provider on this server.",
  "lists.providerSettings.required": "Required",
  "lists.providerSettings.secretStored": "Stored",
  "lists.providerSettings.secretEmpty": "Not set",
  "lists.providerSettings.secretPlaceholder":
    "Leave blank to keep the stored value",
  "lists.providerSettings.clearSecret": "Clear",
  "lists.providerSettings.keepSecret": "Keep",
  "lists.providerSettings.save": "Save settings",
  "lists.providerSettings.saved": "Provider settings saved.",
  "lists.tab.personal": "Personal",
  "lists.accounts.heading": "Your accounts",
  "lists.accounts.copy":
    "Connect an account to follow your private lists and watchlists. Only you can see your accounts and personal lists.",
  "lists.accounts.connect": "Connect",
  "lists.accounts.installProviders":
    "Install and enable a personal-list provider below, then connect your account here.",
  "lists.plugins.heading": "List-provider plugins",
  "lists.accounts.askForProviders":
    "Ask an administrator to install and enable a list-provider plugin so you can connect your account and follow private lists or watchlists.",
  "profile.listAccounts": "Personal-list accounts",
  "profile.mediaServerAccounts": "Media-server accounts",
  "lists.accounts.connected": "Connected",
  "lists.accounts.reconnect": "Reconnect",
  "lists.accounts.connectAnother": "Connect another account",
  "lists.accounts.connectAnotherHint":
    "The provider connects whichever account is signed in there. To add a different one, sign in to it in the provider window.",
  "lists.accounts.notConnected": "Not connected",
  "lists.accounts.needsReconnect": "Needs reconnecting",
  "lists.accounts.waiting":
    "Finish authorization in the provider window. Approval is checked automatically.",
  "lists.accounts.key.checking": "Checking the key with the provider…",
  "lists.accounts.key.where": "Where to find it",
  "lists.accounts.key.private":
    "Your key is stored encrypted on this server, used only for your own lists, and never shown again.",
  "lists.accounts.key.replace":
    "Saving a new key replaces the one stored for this account.",
  "lists.accounts.key.approval":
    "After the key is accepted, a provider window opens for you to approve the connection.",
  "lists.accounts.key.missing": "Enter your key first.",
  "lists.accounts.linkFailed":
    "Account linking failed. Start again to reconnect.",
  "lists.accounts.pollRetrying":
    "Couldn’t check approval just now. Still trying until the session expires.",
  "lists.accounts.originNotAllowed":
    "Account linking is unavailable from this address. If Scryer is reached through a published container port, a reverse proxy or a hostname, ask an administrator to set Scryer’s public URL; otherwise open Scryer at localhost or the address it listens on.",
  "lists.accounts.linkExpired":
    "This account-link session has expired. Start a new connection from Lists.",
  "lists.accounts.popupBlocked":
    "Allow popups to approve this account, then connect again.",
  "lists.accounts.finishing": "Completing your account connection…",
  "lists.accounts.linked": "Account connected.",
  "lists.accounts.returnToLists": "Return to your personal lists",
  "lists.accounts.unlink": "Unlink account",
  "lists.accounts.confirmUnlink": "Confirm unlink",
  "lists.accounts.unlinkHelp":
    "Unlinking removes subscriptions using this account. Your library files are preserved.",
  "lists.accounts.unlinked": "Account unlinked.",
  "lists.providerApps.heading": "Custom OAuth",
  "lists.providerApps.copy":
    "Default project apps work without registration. Optionally register your own Trakt, AniList or MyAnimeList app to connect directly from this instance.",
  "lists.providerApps.simklDefault": "Simkl uses the default project app.",
  "lists.providerApps.useOwn": "Use your own provider app",
  "lists.providerApps.clientId": "Client ID",
  "lists.providerApps.clientSecret": "Client secret",
  "lists.providerApps.traktSecretHint":
    "Optional for Trakt. Trakt signs members in with PKCE; only legacy Trakt apps need a secret.",
  "lists.providerApps.redirectUri": "Redirect URI",
  "lists.providerApps.redirectHelp":
    "Register this instance's /lists/oauth/callback URL with the provider. Leave the secret blank to keep the stored value.",
  "title.listProvenance.added": "Added by list {{name}}",
  "title.listProvenance.left": "Left the list {{name}}",
  "script.editor.jobNamePlaceholder": "e.g. Nightly cleanup",
  "script.editor.inline": "Inline",
  "script.editor.interpreter": "Interpreter",
  "script.editor.interpreterHelp":
    "The interpreter that runs the script. Set interpreter paths in Settings > Scripts.",
  "script.editor.interpreterNotFound":
    "{{command}} was not found on this host, so this script cannot run. Install it, or set its path in Settings > Scripts.",
  "script.editor.interpreterUnsupported":
    "{{language}} scripts cannot run on this operating system.",
  "script.editor.format": "Format indentation",
  "script.editor.formatHelp":
    "Reindent the script using the selected language (Shift+Alt+F).",
  "script.editor.assistanceHint":
    "Ctrl+Space: suggestions · Tab: indent · Shift+Alt+F: format indentation",
  "script.editor.injectedVariable": "Scryer environment variable",
  "script.editor.snippet": "Language snippet",
  "script.editor.env.SCRYER_METADATA":
    "JSON metadata describing this import or scheduled job. Read it from the environment and parse it as JSON.",
  "script.editor.env.SCRYER_EVENT":
    "The event that started the script: post_import or scheduled_job.",
  "script.editor.env.SCRYER_FILE_PATH": "Full path to the imported media file.",
  "script.editor.env.SCRYER_FACET":
    "The imported title's media category: movie, series, or anime.",
  "script.editor.env.SCRYER_TITLE_NAME": "Name of the imported title.",
  "script.editor.env.SCRYER_TITLE_ID":
    "Scryer identifier of the imported title.",
  "script.editor.env.SCRYER_JOB_ID": "Scryer identifier of the scheduled job.",
  "script.editor.env.SCRYER_JOB_NAME": "Name of the scheduled job.",
  "script.editor.env.SCRYER_RUN_ID": "Identifier of this scheduled job run.",
  "script.editor.env.SCRYER_TRIGGER_SOURCE":
    "How this job run was started, such as manual, startup, or schedule.",
  "script.editor.inlineHelp":
    "The script runs with the language selected above.",
  "script.editor.filePathHelp": "Absolute path to a script on the Scryer host.",
  "script.editor.selectFile": "Select script file",
  "script.editor.fileRequired": "Select a script file before saving.",
  "script.editor.required": "A name and a script are required.",
  "script.editor.schedule": "Schedule",
  "script.language.shell": "Shell",
  "script.language.python": "Python",
  "script.language.powershell": "PowerShell",
  "script.language.batch": "Batch",
  "script.language.go": "Go",
  "script.output.filter": "Output stream",
  "script.output.filter.combined": "Combined",
  "script.output.filter.stdout": "Stdout",
  "script.output.filter.stderr": "Stderr",
  "script.output.stream.stdout": "stdout",
  "script.output.stream.stderr": "stderr",
  "script.schedule.kind": "Runs",
  "script.schedule.kind.manual": "Manual",
  "script.schedule.kind.interval": "Interval",
  "script.schedule.kind.daily": "Daily",
  "script.schedule.kind.weekly": "Weekly",
  "script.schedule.kind.cron": "Cron",
  "script.schedule.runOnStartup": "Also run when Scryer starts",
  "script.schedule.manualHelp": "The job runs only when you choose Run now.",
  "script.schedule.every": "Every",
  "script.schedule.unit": "Unit",
  "script.schedule.unit.minutes": "Minutes",
  "script.schedule.unit.hours": "Hours",
  "script.schedule.unit.days": "Days",
  "script.schedule.minimumInterval": "The shortest interval is one minute.",
  "script.schedule.time": "Time",
  "script.schedule.days": "Days",
  "script.schedule.day.monday": "Mon",
  "script.schedule.day.tuesday": "Tue",
  "script.schedule.day.wednesday": "Wed",
  "script.schedule.day.thursday": "Thu",
  "script.schedule.day.friday": "Fri",
  "script.schedule.day.saturday": "Sat",
  "script.schedule.day.sunday": "Sun",
  "script.schedule.cronExpression": "Cron expression",
  "script.schedule.cronHelp":
    "Five fields: minute, hour, day of month, month, day of week.",
  "script.schedule.cronUnreadable": "This expression can't be described.",
  "script.schedule.invalid": "Invalid schedule",
  "script.schedule.nextRuns": "Next runs",
  "script.schedule.describe.everySeconds": "Every {{count}} seconds",
  "script.schedule.describe.everyMinute": "Every minute",
  "script.schedule.describe.everyMinutes": "Every {{count}} minutes",
  "script.schedule.describe.everyHour": "Every hour",
  "script.schedule.describe.everyHours": "Every {{count}} hours",
  "script.schedule.describe.everyDay": "Every day",
  "script.schedule.describe.everyDays": "Every {{count}} days",
  "script.schedule.describe.daily": "Every day at {{time}}",
  "script.schedule.describe.weekly": "{{days}} at {{time}}",
  "settings.scriptInterpreters.title": "Script interpreters",
  "settings.scriptInterpreters.description":
    "Programs Scryer uses to run scripts written in each language. Leave a field empty to use the program found on the PATH.",
  "settings.scriptInterpreters.python": "Python",
  "settings.scriptInterpreters.powershell": "PowerShell",
  "settings.scriptInterpreters.batch": "Batch",
  "settings.scriptInterpreters.go": "Go",
  "settings.scriptInterpreters.containerHelp":
    "The Scryer container image ships no interpreters. Install the ones you need and point these paths at them.",
  "settings.scriptInterpreters.powershellHelp":
    "PowerShell scripts run with pwsh, which is PowerShell 7.",
  "settings.scriptInterpreters.statusAvailable": "Found at {{path}}",
  "settings.scriptInterpreters.statusNotFound":
    "{{command}} was not found on this host. Scripts in this language cannot run.",
  "settings.scriptInterpreters.statusUnsupported":
    "Not available on this operating system.",
  "settings.scriptInterpreters.containerPythonTitle":
    "Adding Python to the container",
  "settings.scriptInterpreters.containerPythonSteps":
    "Build an image on top of Scryer's that installs Python, and run that image in place of the stock one:",
  "settings.scriptInterpreters.containerPythonAfter":
    "Python is then found without setting a path here. Any packages your scripts import must be installed in the same image.",
  "settings.scriptInterpreters.saved": "Interpreter paths saved",
  "episodeAssign.action": "Reassign",
  "episodeAssign.dialogTitle": "Assign to episode",
  "episodeAssign.dialogDescription":
    "Choose the episode {{name}} belongs to. Scryer renames the file for that episode and moves it into place.",
  "episodeAssign.pendingDescription":
    "Scryer could not tell which episode {{name}} is. Choose the episode and Scryer imports it there.",
  "episodeAssign.unnamed": "this file",
  "episodeAssign.targetLabel": "Episode",
  "episodeAssign.loadingEpisodes": "Loading episodes…",
  "episodeAssign.loadFailed": "Failed to load episodes.",
  "episodeAssign.unchanged": "The file is already assigned to this episode.",
  "episodeAssign.apply": "Assign & Rename",
  "episodeAssign.originalReleaseName": "Original release name",
  "episodeAssign.applying": "Assigning…",
  "episodeAssign.replaceTitle": "This episode already has a file",
  "episodeAssign.replaceDescription":
    "Assigning this file makes it the episode's primary file. The current file stays on disk as an additional file.",
  "episodeAssign.replaceApply": "Replace and assign",
  "episodeAssign.success": "File assigned and renamed.",
  "episodeAssign.failed": "Failed to assign the file.",
  "episodeAssign.seasonGroup": "Season {{season}}",
  "episodeAssign.filterPlaceholder": "Filter episodes…",
  "episodeAssign.filterLabel": "Filter episodes",
  "episodeAssign.listLabel": "Episodes",
  "episodeAssign.noMatches": "No matching episodes.",
  "episodeAssign.selectPlaceholder": "Select an episode…",
  "episodeAssign.refusal.noEpisodes": "Choose at least one episode.",
  "episodeAssign.refusal.outsideTitle":
    "That episode belongs to a different title.",
  "episodeAssign.refusal.primaryConflict":
    "This episode already has a primary file.",
  "episodeAssign.refusal.notEpisodic":
    "Only series and anime files can be assigned to episodes.",
  "episodeAssign.refusal.unsupportedFile":
    "This file cannot be moved between episodes. Series movie files and disc images keep their place.",
  "episodeAssign.refusal.destinationOccupied":
    "Another file already has the name this episode renders. Move or remove it, then try again.",
  "episodeAssign.refusal.renameRefused":
    "Scryer could not name the file for this episode. Check the title's library folder and naming template.",
  "episodeAssign.refusal.renameFailed":
    "Moving the file to its new name failed. The file and its episodes were left as they were.",
  "pendingImports.reason.anime_numbering_ambiguous":
    "Episode numbering is ambiguous",
  "pendingImports.reason.library_layout_choice_required":
    "These files could follow either the official or the community seasons",
  "pendingImports.layoutChoice.official": "Files use official seasons",
  "pendingImports.layoutChoice.community": "Files use community seasons",
  "pendingImports.layoutChoice.failed": "Failed to save the library numbering.",
  "settings.lifecycleExecutionReason.playbackHold":
    "Held: this title is playing on a media server.",
  "settings.lifecycleExecutionReason.playbackUnknown":
    "Held: a media server could not be asked whether something is playing.",
  "settings.lifecycleExecutionReason.watchRecheckNewerPlay":
    "Held: the media server shows a play newer than the stored watch history.",
  "settings.lifecycleExecutionReason.watchRecheckUncreditedPlay":
    "Held: the media server's history shows a play by an account the watch history does not count.",
  "settings.lifecycleExecutionReason.watchRecheckUnavailable":
    "Held: the media server could not confirm the watch history before acting.",
  "settings.lifecycleExecutionReason.watchRecheckUnmapped":
    "Held: a connected media server has no matching item for this, so its watch history could not be checked before acting.",
  "error.reason.LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN":
    "This rule deletes but has no titles-per-run limit, so its actions do not run. It still evaluates and previews; set a limit to let it act.",
  "settings.lifecycleExecutionReason.watchRecheckNewerFavorite":
    "Held: since favorites were last read, an account on the media server marked this item, or the series or a season of the episodes checked, a favorite.",
  "settings.lifecycleExecutionReason.ruleNotEligible":
    "Held: before the action ran, the rule was disabled, set to dry run or disarmed, or its safety gate closed.",
  "settings.lifecycleExecutionReason.noMatchAtExecution":
    "Not acted on: checked again just before acting, the title no longer matches the rule.",
  "settings.lifecycleExecutionReason.unknownAtExecution":
    "Held: checked again just before acting, the rule could not decide. It is checked again on the next run.",
  "settings.lifecycleExecutionReason.activeAcquisition":
    "Held: the title has a grab, download or import in progress.",
  "settings.lifecycleExecutionReason.acquisitionUnknown":
    "Held: Scryer could not tell whether the title has a grab, download or import in progress.",
  "settings.lifecycleExecutionReason.storageDeletionInProgress":
    "Held: a storage-space cleanup is deleting files. The action waits until it finishes.",
  "settings.lifecycleExecutionReason.actionNotFullySupported":
    "Held: this action cannot run on this subject, such as a whole-title action on a season or an episode.",
  "settings.lifecycleExecutionReason.titleMissing":
    "The title is no longer in the library, so nothing was done.",
  "settings.lifecycleExecutionReason.locationOperationHold":
    "Held: the title's files are being moved or renamed. The action runs once that finishes.",
  "settings.lifecycleExecutionReason.passActionStepBudget":
    "Held by an earlier run that had used up its action steps. Runs no longer have that limit; the action runs on the next run.",
  "settings.lifecycleExecutionReason.passHighRiskStepBudget":
    "Held: deletions failed repeatedly in this run, so the remaining deletions wait for the next run.",
  "settings.lifecycleExecutionReason.actionSucceeded": "The action completed.",
  "settings.lifecycleExecutionReason.alreadySatisfied":
    "Nothing to change: the title was already as the action would leave it.",
  "settings.lifecycleExecutionReason.retryPending":
    "The action failed for a reason that may pass. It is tried again.",
  "settings.lifecycleExecutionReason.actionFailed":
    "The action failed and is not tried again. The action history has the error.",
  "settings.lifecycleExecutionReason.leaseReclaimed":
    "The action stopped before it finished, for example when Scryer restarted. It was released to run again.",
  "settings.lifecycleExecutionReason.ambiguousEpisodeFileCoverage":
    "Held: some files cannot be placed on this season's or episode's episodes, so deleting them is not safe.",
  "settings.lifecycleExecutionReason.qualityProfileUnresolved":
    "Held: the quality profile this rule sets no longer names exactly one profile. It was renamed or removed, or two profiles share the name.",
  "settings.lifecycleExecutionReason.actionsNotRunnable":
    "Held: the actions decided for this subject cannot run together, such as adding and removing the same tag.",
  "settings.lifecycleExecutionReason.actionsChangedAtExecution":
    "Held: checked again just before acting, the rule now decides different actions. The next evaluation replaces this candidate.",
  "settings.lifecycleExecutionReason.actionNotDeclared":
    "Held: this candidate carries an action the rule's current source no longer declares, so it never runs.",
  "settings.lifecycleRuleMaxTitlesPerRun": "Titles per run",
  "settings.lifecycleRuleMaxTitlesPerRunHelp":
    "The most titles this rule acts on in one run. A rule that deletes files or titles needs this limit.",
  "settings.lifecycleRuleMaxTitlesPerRunNone": "No limit",
  "settings.lifecycleRuleLoadRefused": "This rule cannot run as it is stored.",
  "settings.lifecycleSequenceStepMonitor": "Monitor",
  "settings.lifecycleSequenceStepFetchSubtitles": "Fetch subtitles",
  "settings.lifecycleSequenceStepMoveToLibrary": "Move to library",
  "settings.lifecycleSequenceStepMoveToRoot": "Move to root folder",
  "settings.notificationEvent.lifecycleRuleNotified": "Lifecycle Rule Notified",
  "settings.lifecycleExecutionReason.tagNotDefined":
    "Held: a tag this rule writes is no longer defined in Settings › Tags.",
  "settings.lifecycleExecutionReason.tagPatchConflict":
    "Held: another rule would add a tag this rule removes, or remove one it adds.",
  "settings.lifecycleExecutionReason.monitoringConflict":
    "Held: another rule recently did the opposite to this title's monitoring.",
  "settings.lifecycleExecutionReason.actionsConflict":
    "Held: the rule decided actions that cannot run together, so nothing was applied.",
  "settings.lifecycleExecutionReason.moveLibraryUnresolved":
    "Held: the library this move names no longer matches exactly one library.",
  "settings.lifecycleExecutionReason.moveLibraryFacetMismatch":
    "Held: the library this move names holds another kind of title.",
  "settings.lifecycleExecutionReason.moveRootNotInLibrary":
    "Held: the root folder this move names is not a root of the title's library.",
  "settings.lifecycleExecutionReason.moveRefused":
    "Held: the move was refused or its plan went stale. The files stay where they are and the move retries.",
  "settings.lifecycleExecutionReason.qualityProfileGone":
    "Not acted on: the quality profile this was decided for is no longer one of the title's. It was removed or switched off.",
  "settings.lifecycleExecutionCause.qualityProfilePartialDeleteUnsupported":
    "A season's or an episode's files cannot be deleted for an added quality profile. Only the whole title's files of that profile can be.",
  "settings.lifecycleExecutionCause.staleMovePlan":
    "The move plan changed before it could start. It is planned again on the next pass.",
  "settings.lifecycleExecutionCause.blockedItems":
    "Some files need a decision before they can move.",
  "settings.lifecycleExecutionCause.insufficientSpace":
    "The destination does not have room for these files.",
  "error.ruleActionRequired":
    "Define at least one action, such as unmonitor, delete_files or add_tags, so this rule can do something.",
  "error.ruleActionHeadFunction":
    "An action cannot be written as a function. Write it as a rule instead.",
  "error.ruleMixesReportAndRequestHeads":
    "A rule decides media requests or bad-file reports, not both. Move the report heads (mark_bad, reject_report) into a rule of their own.",
  "error.ruleForeignDataReference":
    "This rule reads data outside its own package. Use input instead.",
  "error.ruleWithTargetNotAllowed":
    'This rule cannot replace {{path}} with "with". Its decision must rest on what Scryer observed.',
  "error.ruleHeadDefinedAsFunction":
    "{{path}} has a meaning to Scryer and cannot be a function. Write it as a rule instead.",
  "error.ruleQualityProfileUnknown":
    "No quality profile has this name, so the rule cannot apply it.",
  "error.ruleQualityProfileAmbiguous":
    "More than one quality profile has this name. Rename one so the rule names a single profile.",
  "error.ruleAddedQualityProfileUnknown":
    "No library this rule applies to adds a quality profile with this name, so the rule cannot switch it off.",
  "error.ruleAddedQualityProfileAmbiguous":
    "A library this rule applies to adds more than one quality profile with this name. Rename one so the rule names a single profile.",
  "error.ruleMonitorUnsupported":
    "No library this rule applies to accepts this monitor type.",
  "error.ruleAudioLanguageUnknown": "Scryer does not know this audio language.",
  "error.lifecycleMaxTitlesPerRunRequiredNamed":
    "Set titles per run. These actions of the rule need it: {{actions}}.",
  "error.reason.LIFECYCLE_ACTION_HEAD_REQUIRED":
    "The rule defines no action, so it could never do anything.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH":
    "The library this move names holds another kind of title than the rule's libraries.",
  "error.reason.LIFECYCLE_MOVE_LIBRARY_NOT_FOUND":
    "The library this move names does not exist.",
  "error.reason.LIFECYCLE_MOVE_ROOT_NOT_FOUND":
    "The root folder this move names is not a configured library root.",
  "error.reason.LIFECYCLE_PREVIEW_NO_DECISION":
    "The rule gave this subject neither a decision nor an error.",
  "error.reason.LIFECYCLE_QUALITY_PROFILE_NOT_FOUND":
    "The quality profile this rule sets does not exist.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID":
    "Titles per run must be at least 1.",
  "error.reason.LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED":
    "Set titles per run: this rule can delete.",
  "error.reason.LIFECYCLE_RULE_REVISION_CONFLICT":
    "Another save changed this rule first. Nothing was saved; reload the rule and try again.",
  "error.reason.LIFECYCLE_RULE_ACTIONS_UNREADABLE":
    "This rule was saved before rules declared their own actions, so it never runs. Replace its source to run it again.",
  "settings.refLifecycleFactsWatchedByAnyone":
    "Whether anyone with an account on a connected media server has played the subject, linked to Scryer or not; it names nobody",
  "settings.refLifecycleFactsLastWatchedByAnyoneAt":
    "When anyone with an account on a connected media server last played the subject",
  "settings.refLifecycleFactsWatchedByAnyoneValue":
    "True when any account on an enabled media server has played it, whether or not the account is linked to a Scryer user; for seasons and shows, any aired episode counts. Unknown with reason audience_not_read until a sync in the last 48 hours has read every account on every enabled connection, and with the usual watch-fact reasons whenever watch facts are unknown.",
  "settings.refLifecycleFactsLastWatchedByAnyoneAtValue":
    "RFC3339 timestamp of the most recent play by any account; absent with reason never_watched when nobody has played it, and unknown with reason play_time_missing (episode_play_time_missing for seasons and shows) when a play has no recorded time, or audience_not_read when the accounts have not all been read",
  "settings.lifecyclePreviewFacts": "Facts the rule read",
  "uiText.tables": "Tables",
  "uiText.table": "Table",
  "uiText.rows": "Rows",
  "uiText.restoreWarnings": "Restore warnings",
  "uiText.libraryTitle": "Library title",
  "uiText.sizeGiBOptional": "Size (GiB, optional)",
  "uiText.inputsChangedResultIsStale": "Inputs changed; result is stale.",
  "uiText.incompleteScoringPreview": "Incomplete scoring preview",
  "uiText.thisResultIncludesEvaluationErrorsSoItCannotDetermineDownloadAdmission":
    "This result includes evaluation errors, so it cannot determine download admission.",
  "uiText.profile": "Profile:",
  "uiText.context": "Context:",
  "uiText.tags": "Tags:",
  "uiText.evaluationErrors": "Evaluation errors",
  "uiText.createAnIntegrationAPIKeyInWeaver":
    "Create an integration API key in Weaver:",
  "uiText.openWeaverSecuritySettings": "open Weaver security settings",
  "uiText.finishTheWeaverURLAboveToGenerateTheLink":
    "finish the Weaver URL above to generate the link.",
  "uiText.discoveringProwlarrIndexers": "Discovering Prowlarr indexers…",
  "uiText.sponsor": "Sponsor",
  "uiText.social": "Social",
  "uiText.kbps": "kbps",
  "uiText.forced": "[Forced]",
  "uiText.default": "[Default]",
  "uiText.matchFilesToEpisodesOrSeriesMoviesFor":
    "Match files to episodes or series movies for",
  "uiText.openDownloadClientsSettings": "Open Download Clients settings",
  "uiText.thisDownloadContainsArchivesExtractThemBeforeMappingMediaFiles":
    "This download contains archives. Extract them before mapping media files.",
  "uiText.extractArchivesPreview": "Extract archives & preview",
  "uiText.theVideoFilesInThisDownloadDoNotHaveARecognizedExtension":
    "The video files in this download do not have a recognized extension.",
  "uiText.queueing": "Queueing...",
  "uiText.more": "more",
  "uiText.noSubs": "No subs",
  "uiText.mON": "Monit.",
  "uiText.oAuthApplications": "OAuth applications",
  "uiText.jellyfinPluginOAuth": "Jellyfin plugin OAuth",
  "uiText.createAStandaloneOAuthClientForTheJellyfinPluginThisDoesNotRequireAJellyfinMediaServerConnectionOrAccountLinking":
    "Create a standalone OAuth client for the Jellyfin plugin. This does not require a Jellyfin media-server connection or account linking.",
  "uiText.oAuthClient": "OAuth client:",
  "uiText.automaticAccountLinking": "Automatic account linking:",
  "uiText.accountLinkingCannotUseThisPublicURL":
    "Account linking cannot use this public URL:",
  "uiText.thePluginStillSignsInItGrantsLibraryAccessOnlyUntilThisIsFixed":
    "The plugin still signs in; it grants library access only until this is fixed.",
  "uiText.moreThanOneOAuthClientIsRegisteredAsTheJellyfinPluginDeleteAllButOneBeforeThePluginSignsIn":
    "More than one OAuth client is registered as the Jellyfin plugin. Delete all but one before the plugin signs in.",
  "uiText.thisClientHasNoCallbackURLRegisteredEditItToAddThePluginCallback":
    "This client has no callback URL registered. Edit it to add the plugin callback.",
  "uiText.publicJellyfinBaseURL": "Public Jellyfin base URL",
  "uiText.createJellyfinPluginClient": "Create Jellyfin plugin client",
  "uiText.jellyfinPluginOAuthClientReconciliationPending":
    "Jellyfin plugin OAuth client reconciliation pending",
  "uiText.retryClientList": "Retry client list",
  "uiText.managedApplications": "Managed applications",
  "uiText.managedByScryer": "Managed by Scryer",
  "uiText.customApplications": "Custom applications",
  "uiText.noCustomOAuthApplicationsAreRegistered":
    "No custom OAuth applications are registered.",
  "uiText.displayName": "Display name",
  "uiText.hTTPSCallbackURLs": "HTTPS callback URLs",
  "uiText.oneExactHTTPSURLPerLine": "One exact HTTPS URL per line.",
  "uiText.multiFactorAuthentication": "Multi-factor authentication",
  "uiText.local": "· local",
  "uiText.theSelectedEmbyConnectUserMustBeALocalAdministratorForSetup":
    "The selected Emby Connect user must be a local administrator for setup.",
  "uiText.embyConnectUsernameOrEmail": "Emby Connect username or email",
  "uiText.embyServer": "Emby server",
  "uiText.remote": "· remote",
  "uiText.allowUsersToSignInThroughEmbyConnect":
    "Allow users to sign in through Emby Connect",
  "uiText.testConnect": "Test Connect",
  "uiText.defaultPermissions": "Default Permissions",
  "uiText.allowed": "Allowed",
  "uiText.denied": "Denied",
  "uiText.aPIKeys": "API keys",
  "uiText.copyThisKeyNow": "Copy this key now",
  "uiText.forYourSecurityScryerWillNotDisplayItAgain":
    "For your security, Scryer will not display it again.",
  "uiText.copyKey": "Copy key",
  "uiText.aPIKeyCreationIsDisabledByTheCurrentSecurityPolicy":
    "API key creation is disabled by the current security policy.",
  "uiText.loadingAPIKeys": "Loading API keys…",
  "uiText.noAPIKeysYet": "No API keys yet.",
  "uiText.expires": "Expires",
  "uiText.sponsorButton": "Sponsor button",
  "uiText.showTheSponsorLinkInTheNavigationFooter":
    "Show the Sponsor link in the navigation footer.",
  "uiText.connectedApps": "Connected apps",
  "uiText.oAuthIntegrationsAuthorizedToAccessScryerAsYou":
    "OAuth integrations authorized to access Scryer as you.",
  "uiText.noConnectedApps": "No connected apps.",
  "uiText.authorized": "Authorized:",
  "uiText.lastUsed": "Last used:",
  "uiText.revoke": "Revoke",
  "uiText.linkEmbyAccount": "Link Emby account",
  "uiText.verifyAccountSecurity": "Verify account security",
  "uiText.verifyACurrentFactorBeforeManagingPasskeysTOTPOrRecoveryCodes":
    "Verify a current factor before managing passkeys, TOTP, or recovery codes.",
  "uiText.tOTPOrRecoveryCode": "TOTP or recovery code",
  "uiText.verifyPassword": "Verify password",
  "uiText.verifyWithPasskey": "Verify with passkey",
  "uiText.verifyCode": "Verify code",
  "uiText.thisAccountHasNoAvailableReauthenticationFactorSignOutAndSignInAgainThenRetryTheAccountSecurityChange":
    "This account has no available reauthentication factor. Sign out and sign in again, then retry the account-security change.",
  "uiText.managedByThePackAuthor": "Managed by the pack author.",
  "uiText.toNotifyAMediaServerIeJellyfinFirstCreateA":
    "To notify a media server (ie. Jellyfin), first create a",
  "uiText.mediaServerConnection": "media server connection",
  "uiText.enterDetailsManually": "Enter details manually",
  "uiText.bundle": "Bundle",
  "uiText.filesystem": "Filesystem",
  "uiText.serviceHealth": "Service health",
  "uiText.datastore": "Datastore",
  "uiText.migration": "Migration",
  "uiText.indexerStatsLast24h": "Indexer Stats (Last 24h)",
  "uiText.countsCoverRequestsScryerSendsProwlarrChildCountsDoNotIncludeRequestsProwlarrMakesInternally":
    "Counts cover requests Scryer sends. Prowlarr child counts do not include requests Prowlarr makes internally.",
  "uiText.lastQuery": "Last query:",
  "uiText.observedCallsToday": "Observed calls today:",
  "uiText.since": "(since",
  "uiText.observedSince": "Observed since",
  "uiText.searchRuns": "Search runs:",
  "uiText.failed": "failed)",
  "uiText.providerAPIUsage": "Provider API usage:",
  "uiText.providerGrabUsage": "Provider grab usage:",
  "uiText.noIndexerActivityInTheLast24Hours":
    "No indexer activity in the last 24 hours.",
  "uiText.eventsLoaded": "events loaded",
  "uiText.movie": "movie",
  "uiText.wantedItem": "Wanted Item",
  "uiText.confirmItSYou": "Confirm it's you",
  "uiText.completeAnEnrolledAuthenticationFactorToFinishSigningIn":
    "Complete an enrolled authentication factor to finish signing in.",
  "uiText.useAnAuthenticatorOrRecoveryCodeInstead":
    "Use an authenticator or recovery code instead",
  "uiText.canTUseYourPasskeyContactAnAdministratorToRecoverYourAccount":
    "Can't use your passkey? Contact an administrator to recover your account.",
  "uiText.backToSignIn": "Back to sign in",
  "uiText.protectYourAccountWithAPasskeyOrAnAuthenticatorApp":
    "Protect your account with a passkey or an authenticator app.",
  "uiText.createAPasskey": "Create a passkey",
  "uiText.useAnAuthenticatorAppInstead": "Use an authenticator app instead",
  "uiText.keepMeSignedIn": "Keep me signed in",
  "uiText.signInWithEmby": "Sign in with Emby",
  "uiText.completingAuthorization": "Completing authorization…",
  "uiText.scopes": "Scopes",
  "uiText.libraryAccess": "Library access",
  "uiText.jellyfinAccountLinking": "Jellyfin account linking",
  "uiText.accountLinkingNotGrantedNoEligibleJellyfinConnection":
    "Account linking not granted: no eligible Jellyfin connection.",
  "uiText.retryValidation": "Retry validation",
  "uiText.deny": "Deny",
  "uiText.isReadyToApply": "is ready to apply.",
  "uiText.installedRulePacks": "Installed rule packs",
  "uiText.pack": "Pack",
  "uiText.lastUpdated": "Last updated",
  "uiText.autoUpdate": "Auto-update",
  "uiText.available": "available",
  "uiText.updateFailed": "Update failed",
  "uiText.check": "Check",
  "uiText.removedUpstream": "Removed upstream",
  "uiText.serviceIsRestarting": "Service is restarting…",
  "uiText.noArt": "No art",
  "uiText.loadingView": "Loading view…",
  "uiText.loadingLibrary": "Loading library...",
  "uiText.checkingYourTitlesAndLibrarySetup":
    "Checking your titles and library setup.",
  "uiText.currentDownload": "Current download:",
  "uiText.state": "State:",
  "uiText.pageNotFound": "Page not found",
  "uiText.thePageYouRequestedDoesNotExist":
    "The page you requested does not exist.",
  "uiText.goToHome": "Go to Home",
  "uiText.liveServiceOutput": "Live service output",
  "uiText.buffered": "buffered",
  "uiText.line": "Line",
  "uiText.streamLive": "Live",
  "uiText.streamDisconnected": "Disconnected",
  "uiText.shown": "shown ·",
  "uiText.matching": "matching",
  "uiText.noLogsAvailableYet": "No logs available yet.",
  "uiText.thisLegacyTextLogLineHasNoJSONEventPayload":
    "This legacy text log line has no JSON event payload.",
  "uiText.aPIExplorerIsUnavailable": "API explorer is unavailable.",
  "uiText.home": "Home",
  "uiText.managedTRaSHGuides": "Managed TRaSH Guides",
  "uiText.scoreOnlyLocalePackFor": "score-only locale pack for",
  "routeError.notFoundDetail":
    "The page you're looking for doesn't exist or has been moved.",
  "routeError.requestFailed": "Request failed",
  "routeError.serverStatus": "The server returned an error ({{status}}).",
  "routeError.somethingWrong": "Something went wrong",
  "routeError.unexpected": "Unexpected error",
  "routeError.unknownDetail":
    "An unknown error occurred while loading this page.",
  "auth.embyConnectMode": "Emby Connect",
  "rules.previewSavedSafety":
    "Scoring preview only. This does not save this rule, admit a download, or create history.",
  "rules.previewDraftSafety":
    "Scoring preview only. This does not save this draft, admit a download, or create history.",
  "uiAttr.18_and_over": "18 and over",
  "uiAttr.My_Indexer": "My Indexer",
  "uiAttr.Select_provider": "Select provider",
  "uiAttr.My_Download_Client": "My Download Client",
  "uiAttr.Social_links": "Social links",
  "uiAttr.Cancel_import": "Cancel import",
  "uiAttr.This_stops_the_queued_or_active_import_Source_files_are_preserved_and_only_temporary_import_output_is_removed":
    "This stops the queued or active import. Source files are preserved and only temporary import output is removed.",
  "uiAttr.Calendar_monitoring_filter": "Calendar monitoring filter",
  "uiAttr.Calendar_media_types": "Calendar media types",
  "uiAttr.Refresh_requests": "Refresh requests",
  "uiAttr.Request_filters": "Request filters",
  "uiAttr.Level": "Level",
  "uiAttr.Filter_log_text": "Filter log text...",
  "uiAttr.App": "App",
  "uiAttr.Replace_in_progress_download": "Replace in-progress download?",
  "uiAttr.API_explorer": "API explorer",
  "uiAttr.Search_movies_shows_and_anime": "Search movies, shows, and anime",
  "uiAttr.Library_title": "Library title",
  "uiAttr.Episode": "Episode",
  "uiAttr.Unknown": "Unknown",
  "uiAttr.New_API_key": "New API key",
  "uiAttr.e_g_Home_automation": "e.g. Home automation",
  "uiAttr.Expires": "Expires",
  "uiAttr.Revoke_API_key": "Revoke API key?",
  "uiAttr.Copy_Jellyfin_plugin_callback_URL":
    "Copy Jellyfin plugin callback URL",
  "uiAttr.Example_integration": "Example integration",
  "uiAttr.Enabled": "Enabled",
  "uiAttr.Disabling_immediately_revokes_all_existing_grants_and_tokens_for_this_application":
    "Disabling immediately revokes all existing grants and tokens for this application.",
  "uiAttr.Delete_OAuth_application": "Delete OAuth application?",
  "uiAttr.Deleting_this_application_immediately_revokes_its_existing_OAuth_grants_and_tokens_This_cannot_be_undone":
    "Deleting this application immediately revokes its existing OAuth grants and tokens. This cannot be undone.",
  "uiAttr.Copy_OAuth_client_ID": "Copy OAuth client ID",
  "uiAttr.Current_password": "Current password",
  "uiAttr.TOTP_or_recovery_code": "TOTP or recovery code",
  "uiAttr.Restrict_API_keys_to_system_settings_users":
    "Restrict API keys to system-settings users",
  "uiAttr.Require_MFA_for_Emby_login": "Require MFA for Emby login",
  "uiAttr.Show_Sponsor_button": "Show Sponsor button",
  "uiAttr.Permissions": "Permissions",
  "uiAttr.Block_releases_over_100_GiB": "Block releases over 100 GiB",
  "uiAttr.My_Webhook": "My Webhook",
  "uiAttr.Installed_rule_packs": "Installed rule packs",
  "uiAttr.Apply_rule_pack_update": "Apply rule pack update",
  "uiAttr.Uninstall_rule_pack": "Uninstall rule pack",
  "uiAttr.Select_a_server": "Select a server",
  "uiAttr.Preparing_authorization": "Preparing authorization",
  "uiAttr.Granted_scopes": "Granted scopes",
  "uiAttr.Authenticator_or_recovery_code": "Authenticator or recovery code",
  "uiAttr.Enter_a_code_from_your_authenticator_app_or_a_recovery_code":
    "Enter a code from your authenticator app or a recovery code.",
  "catalog.summary.movie": "{{formattedCount}} title",
  "catalog.summary.movies": "{{formattedCount}} titles",
  "catalog.summary.series": "{{formattedCount}} series",
  "catalog.summary.anime": "{{formattedCount}} anime",
  "requests.queueTitle": "Request Queue",
  "requests.type.label": "Request type",
  "requests.type.all": "All types",
  "requests.type.title": "Title requests",
  "requests.type.reports": "Bad-media reports",
  "requests.type.report": "Bad-media report",
  "requests.loadOlderReports": "Load older reports",
  "requests.noMatchingQueueItems": "No queue items match these filters.",
  "requests.myTitle": "My Requests",
  "requests.myCopy":
    "Track the titles you've asked Scryer to grab. You'll be notified when they're available.",
  "requests.facetFilter.label": "Media types",
  "requests.status.dismissed": "Dismissed",
  "label.movie": "Movie",
  "label.all": "All",
  "calendar.locale": "en",
  "calendar.today": "Today",
  "calendar.month": "Month",
  "calendar.week": "Week",
  "calendar.type.anime": "Anime",
  "calendar.type.movie": "Movie",
  "calendar.type.series": "Series",
  "calendar.notReleased": "Not released",
  "calendar.seasonEpisode": "Season {{season}}, Episode {{episode}}",
  "calendar.episode": "Episode {{episode}}",
  "calendar.library": "Library: {{library}}",
  "calendar.typeLabel": "Type: {{type}}",
  "calendar.notMonitored": "(Not monitored)",
  "calendar.dateAtTime": "{{date}} at {{time}}",
  "oauth.ui.OAuth_application_updated": "OAuth application updated.",
  "oauth.ui.OAuth_application_created": "OAuth application created.",
  "oauth.ui.Enter_a_valid_public_HTTPS_Jellyfin_base_URL":
    "Enter a valid public HTTPS Jellyfin base URL.",
  "oauth.ui.Multiple_custom_OAuth_clients_use_this_exact_Jellyfin_callback_Remove_duplicates_before_continuing":
    "Multiple custom OAuth clients use this exact Jellyfin callback. Remove duplicates before continuing.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_is_already_configured":
    "Jellyfin plugin OAuth client is already configured.",
  "oauth.ui.The_create_result_is_uncertain_Reloading_OAuth_applications_before_another_create_is_allowed":
    "The create result is uncertain. Reloading OAuth applications before another create is allowed.",
  "oauth.ui.Jellyfin_plugin_OAuth_client_created":
    "Jellyfin plugin OAuth client created.",
  "oauth.ui.OAuth_application_deleted_and_its_grants_revoked":
    "OAuth application deleted and its grants revoked.",
  "oauth.ui.reconciling_the_created_client": "reconciling the created client",
  "oauth.ui.ambiguous_multiple_custom_clients_use_this_exact_callback_remove_duplicates_before_continuing":
    "ambiguous: multiple custom clients use this exact callback; remove duplicates before continuing",
  "oauth.ui.not_configured_for_this_callback":
    "not configured for this callback",
  "oauth.ui.ambiguous_more_than_one_eligible_Jellyfin_connection_matches_this_public_URL":
    "ambiguous: more than one eligible Jellyfin connection matches this public URL",
  "oauth.ui.connection_status_unavailable": "connection status unavailable",
  "oauth.ui.enter_a_public_HTTPS_URL_to_check_connection_binding":
    "enter a public HTTPS URL to check connection binding",
  "oauth.ui.requires_exactly_one_enabled_Jellyfin_connection_with_linking_an_API_key_and_this_exact_public_URL":
    "requires exactly one enabled Jellyfin connection with linking, an API key, and this exact public URL",
  "oauth.ui.Enter_a_public_HTTPS_URL_to_derive_the_exact_callback":
    "Enter a public HTTPS URL to derive the exact callback.",
  "oauth.ui.Uses_Scryer_s_built_in_native_callback_policy":
    "Uses Scryer’s built-in native callback policy.",
  "oauth.ui.Register_an_application": "Register an application",
  "oauth.ui.Save_application": "Save application",
  "oauth.ui.Create_application": "Create application",
  "oauth.ui.Delete_application": "Delete application",
  "rules.template.freeleech-bonus.title": "Boost freeleech releases",
  "rules.template.freeleech-bonus.description":
    "Add 500 points to freeleech releases from Torznab indexers",
  "rules.template.halfleech-bonus.title": "Boost half-leech releases",
  "rules.template.halfleech-bonus.description":
    "Add 200 points to half-leech (50% download) releases",
  "rules.template.well-seeded-bonus.title": "Prefer well-seeded torrents",
  "rules.template.well-seeded-bonus.description":
    "Boost releases with 10+ seeders, penalize those with fewer than 3. Counts are the ones the indexer listed when the release was found or grabbed",
  "rules.template.block-exe-torrents.title": "No .exe torrents",
  "rules.template.block-exe-torrents.description":
    "Strongly penalize torrents whose title names an executable file extension",
  "rules.template.prefer-web-dl.title": "Prefer WEB-DL over WEBRip",
  "rules.template.prefer-web-dl.description":
    "Boost WEB-DL source releases by 100 points",
  "rules.template.prefer-hevc.title": "Prefer HEVC",
  "rules.template.prefer-hevc.description":
    "Boost HEVC releases by 100 points and penalize x264 at 4K by 200",
  "rules.template.size-limits.title":
    "Prefer compact releases, penalize oversized",
  "rules.template.size-limits.description":
    "Boost releases under 5 GiB; apply -10000 above 100 GiB",
  "rules.template.prefer-atmos-audio.title": "Prefer Atmos audio",
  "rules.template.prefer-atmos-audio.description":
    "Add a small bonus for Atmos releases and a light penalty when Atmos is missing",
  "rules.template.release-group-scores.title": "Prefer release groups",
  "rules.template.release-group-scores.description":
    "Boost releases from the groups you list; use a negative score to penalize them instead",
  "rules.template.block-old-releases.title":
    "Penalize releases older than 1 year",
  "rules.template.block-old-releases.description":
    "Strongly penalize releases that were more than 365 days old when found or grabbed. Age is frozen at the grab, so a file never turns old by sitting in the library. A release whose age is not known is not penalized",
  "rules.template.block-obfuscated-retagged.title":
    "Penalize obfuscated or retagged releases",
  "rules.template.block-obfuscated-retagged.description":
    "Strongly penalize releases with normalized obfuscation or retagging signals",
  "rules.template.block-hardcoded-subs.title": "Penalize hardcoded subtitles",
  "rules.template.block-hardcoded-subs.description":
    "Strongly penalize releases with hardcoded (burned-in) subtitles",
  "rules.category.All": "All",
  "rules.category.Torrent": "Torrent",
  "rules.category.Quality": "Quality",
  "rules.category.Size": "Size",
  "rules.category.Audio": "Audio",
  "rules.category.Groups": "Groups",
  "rules.category.Penalties": "Penalties",
  "jobs.builtin.LibraryScanMovies.name": "Library Scan: Movies",
  "jobs.builtin.LibraryScanMovies.description":
    "Scan the movies library and import missing movie files.",
  "jobs.builtin.LibraryScanSeries.name": "Library Scan: Series",
  "jobs.builtin.LibraryScanSeries.description":
    "Scan the series library and reconcile episodic files.",
  "jobs.builtin.LibraryScanAnime.name": "Library Scan: Anime",
  "jobs.builtin.LibraryScanAnime.description":
    "Scan the anime library and reconcile episodic files.",
  "jobs.builtin.BackgroundLibraryRefreshMovies.name":
    "Background Library Refresh: Movies",
  "jobs.builtin.BackgroundLibraryRefreshMovies.description":
    "Lightweight movie library refresh for newly discovered folders or files.",
  "jobs.builtin.BackgroundLibraryRefreshSeries.name":
    "Background Library Refresh: Series",
  "jobs.builtin.BackgroundLibraryRefreshSeries.description":
    "Lightweight series refresh that discovers new folders and additive file changes.",
  "jobs.builtin.BackgroundLibraryRefreshAnime.name":
    "Background Library Refresh: Anime",
  "jobs.builtin.BackgroundLibraryRefreshAnime.description":
    "Lightweight anime refresh that discovers new folders and additive file changes.",
  "jobs.builtin.ProwlarrSync.name": "Prowlarr Sync",
  "jobs.builtin.ProwlarrSync.description":
    "Sync enabled managed Prowlarr parents and reconcile child indexers.",
  "jobs.builtin.RssSync.name": "RSS Sync",
  "jobs.builtin.RssSync.description":
    "Fetch RSS feeds from enabled indexers and evaluate new releases.",
  "jobs.builtin.SubtitleSearch.name": "Subtitle Search",
  "jobs.builtin.SubtitleSearch.description":
    "Search for missing subtitles for monitored media.",
  "jobs.builtin.PluginRegistryRefresh.name": "Plugin Catalog Refresh",
  "jobs.builtin.PluginRegistryRefresh.description":
    "Refresh the installed plugin catalog metadata.",
  "jobs.builtin.Housekeeping.name": "Housekeeping",
  "jobs.builtin.Housekeeping.description":
    "Clean stale records and purge expired artifacts.",
  "jobs.builtin.HealthChecks.name": "Health Checks",
  "jobs.builtin.HealthChecks.description":
    "Run configured system health checks.",
  "jobs.builtin.AutoBackup.name": "Automatic Backup",
  "jobs.builtin.AutoBackup.description":
    "Create a daily backup snapshot and keep the newest successful automatic backups.",
  "jobs.builtin.PendingReleaseProcessing.name": "Pending Release Processing",
  "jobs.builtin.PendingReleaseProcessing.description":
    "Compatibility job; pending releases are re-evaluated during RSS sync.",
  "jobs.builtin.StagedNzbPrune.name": "Staged NZB Prune",
  "jobs.builtin.StagedNzbPrune.description":
    "Prune expired staged NZB artifacts.",
  "jobs.builtin.FullHashBackfill.name": "Full Hash Backfill",
  "jobs.builtin.FullHashBackfill.description":
    "Slowly compute missing full-file content hashes so duplicate detection and move verification have something to compare.",
  "jobs.builtin.DiscoverySync.name": "Discovery Sync",
  "jobs.builtin.DiscoverySync.description":
    "Evaluate local discovery freshness and refresh SMG discovery snapshots.",
  "jobs.builtin.ArtworkEncoding.name": "Artwork Encoding",
  "jobs.builtin.ArtworkEncoding.description":
    "Encode pending artwork overnight; Run now overrides the nightly window.",
  "jobs.builtin.TitleImageCacheRefresh.name": "Title Image Cache Refresh",
  "jobs.builtin.TitleImageCacheRefresh.description":
    "Refresh remote artwork URLs from SMG and rebuild locally processed title images.",
  "jobs.builtin.TitleDeletion.name": "Title Deletion",
  "jobs.builtin.TitleDeletion.description":
    "Delete selected titles from the catalog.",
  "jobs.builtin.LibraryDeletion.name": "Library Deletion",
  "jobs.builtin.LibraryDeletion.description":
    "Delete a library and remove its titles from the catalog, leaving files on disk.",
  "jobs.builtin.TitleRename.name": "Title Rename",
  "jobs.builtin.TitleRename.description": "Rename files for selected titles.",
  "jobs.builtin.MediaFileRescore.name": "Refresh File Scores",
  "jobs.builtin.MediaFileRescore.description":
    "Evaluate selected files under current scoring rules.",
  "jobs.builtin.MediaFileDeletion.name": "Media File Deletion",
  "jobs.builtin.MediaFileDeletion.description":
    "Delete a media file from disk and the catalog.",
  "jobs.builtin.RecycleBinRestore.name": "Recycle Bin Restore",
  "jobs.builtin.RecycleBinRestore.description":
    "Restore a recycled file to its library.",
  "jobs.builtin.RecycleBinPurge.name": "Recycle Bin Purge",
  "jobs.builtin.RecycleBinPurge.description":
    "Permanently delete selected recycled files.",
  "jobs.builtin.AcquisitionSearch.name": "Acquisition Search",
  "jobs.builtin.AcquisitionSearch.description":
    "Interactive acquisition search over the selected wanted/upgrade scopes.",
  "jobs.builtin.ReleaseGrab.name": "Release Grab",
  "jobs.builtin.ReleaseGrab.description":
    "Hand one operator-chosen release to a download client in the background.",
  "jobs.builtin.ApplicationUpgrade.name": "Application Upgrade",
  "jobs.builtin.ApplicationUpgrade.description":
    "Download, verify, and apply a signed application upgrade.",
  "jobs.builtin.LifecycleRuleEvaluation.name": "Lifecycle Rule Evaluation",
  "jobs.builtin.LifecycleRuleEvaluation.description":
    "Start and expire request leases on schedule. Each lifecycle rule evaluates on its own schedule; running this now evaluates every enabled rule and never executes an action.",
  "jobs.builtin.MediaServerSignalSync.name": "Media Server Signal Sync",
  "jobs.builtin.MediaServerSignalSync.description":
    "Read played state for verified linked accounts on enabled media-server connections and store it as normalized watch signals.",
  "jobs.builtin.ListSync.name": "List Sync",
  "jobs.builtin.ListSync.description":
    "Read due list subscriptions, then add, request, or record their titles according to each list's settings.",
  "jobs.builtin.LocationOperation.name": "Location Operation",
  "jobs.builtin.LocationOperation.description":
    "Move title content and catalog placement between roots or libraries.",
  "jobs.builtin.ExternalRuleImport.name": "External Rule Import",
  "jobs.builtin.ExternalRuleImport.description":
    "Import Sonarr or Radarr custom formats, or Maintainerr rule groups, as disabled rules.",
  "jobs.builtin.DownloadImport.name": "Download Import",
  "jobs.builtin.DownloadImport.description":
    "Import a completed download into its library.",
  "jobs.builtin.ManualImport.name": "Manual Import",
  "jobs.builtin.ManualImport.description":
    "Import the files chosen in Manual Import.",
  "jobs.builtin.WantedWalk.name": "Wanted Walk",
  "jobs.builtin.WantedWalk.description":
    "Search indexers for the wanted items that are due.",
  "jobs.builtin.PosterOverlayReconcile.name": "Poster Overlay Pass",
  "jobs.builtin.PosterOverlayReconcile.description":
    "Safety-net check. Bring every poster overlay up to date with its title and library.",
  "jobs.builtin.MediaServerPlaybackReconcile.name":
    "Media Server Playback Reconciliation",
  "jobs.builtin.MediaServerPlaybackReconcile.description":
    "Match library titles and episodes to their items on each media server.",
  "jobs.builtin.TitleHydration.name": "Title Metadata Refresh",
  "jobs.builtin.TitleHydration.description":
    "Fetch metadata for the titles that are due for it.",
  "jobs.builtin.BackupRestore.name": "Backup Restore",
  "jobs.builtin.BackupRestore.description":
    "Check an uploaded backup, or stage it to replace this instance's data at the next restart.",
  "jobs.builtin.InteractiveReleaseSearch.name": "Interactive Search",
  "jobs.builtin.InteractiveReleaseSearch.description":
    "Search indexers for releases of one title, or for a typed query.",
  "jobs.builtin.ExternalImportWarmup.name": "Import Source Read",
  "jobs.builtin.ExternalImportWarmup.description":
    "Read titles and settings from Sonarr, Radarr or Prowlarr ahead of an import.",
  "jobs.builtin.Transcode.name": "Transcode",
  "jobs.builtin.Transcode.description":
    "Re-encode one media file with a transcode profile.",
  "jobs.builtin.CustomJob.name": "Custom Job",
  "jobs.builtin.CustomJob.description":
    "Run a user-defined script on its own schedule.",
  "jobs.builtinText.Manual_only": "Manual only",
  "jobs.builtinText.Every_2_hours": "Every 2 hours",
  "jobs.builtinText.Every_6_hours": "Every 6 hours",
  "jobs.builtinText.Every_8_hours": "Every 8 hours",
  "jobs.builtinText.Every_12_hours": "Every 12 hours",
  "jobs.builtinText.Every_24_hours": "Every 24 hours",
  "jobs.builtinText.Every_15_minutes": "Every 15 minutes",
  "jobs.builtinText.Every_hour": "Every hour",
  "jobs.builtinText.Daily_at_configured_local_time":
    "Daily at configured local time",
  "jobs.builtinText.Dynamic_discovery_evaluator_with_daily_backstop":
    "Dynamic discovery evaluator with daily backstop",
  "jobs.builtinText.Every_30_minutes_02_00_06_00_host_local_time":
    "Every 30 minutes, 02:00–06:00 host local time",
  "jobs.builtinText.Re_evaluated_during_RSS_sync":
    "Re-evaluated during RSS sync",
  "jobs.builtinText.Scheduler_paced_per_indexer_15_minute_target":
    "Scheduler-paced per indexer (15-minute target)",
  "jobs.builtinText.Based_on_subtitle_settings_interval":
    "Based on subtitle settings interval",
  "jobs.builtinText.Based_on_overlay_sync_settings_03_00_09_00_host_local_time":
    "Based on overlay sync settings, 03:00–09:00 host local time",
  "jobs.builtinText.Encode_pending_artwork_Run_now_overrides_the_nightly_window_Waiting_for_pending_artwork":
    "Encode pending artwork. Run now overrides the nightly window. Waiting for pending artwork.",
  "providerConfig.Known_provider": "Known provider",
  "providerConfig.Base_URL": "Base URL",
  "providerConfig.API_Key": "API key",
  "providerConfig.API_key": "API key",
  "providerConfig.API_Path": "API Path",
  "providerConfig.API_path": "API path",
  "providerConfig.Host": "Host",
  "providerConfig.Hostname": "Hostname",
  "providerConfig.Port": "Port",
  "providerConfig.Username": "Username",
  "providerConfig.Password": "Password",
  "providerConfig.Category": "Category",
  "providerConfig.Categories": "Categories",
  "providerConfig.Tags": "Tags",
  "providerConfig.Priority": "Priority",
  "providerConfig.Default": "Default",
  "providerConfig.Custom": "Custom",
  "providerConfig.None": "None",
  "providerConfig.Timeout": "Timeout",
  "providerConfig.Request_timeout": "Request timeout",
  "providerConfig.Use_SSL": "Use SSL",
  "providerConfig.Verify_SSL": "Verify SSL",
  "providerConfig.Verify_SSL_certificate": "Verify SSL certificate",
  "providerConfig.URL_Base": "URL Base",
  "providerConfig.URL_base": "URL base",
  "providerConfig.URL_Path": "URL Path",
  "providerConfig.Download_directory": "Download directory",
  "providerConfig.Completed_directory": "Completed directory",
  "providerConfig.Polling_interval": "Polling interval",
  "providerConfig.Rate_limit": "Rate limit",
  "providerConfig.Search_limit": "Search limit",
  "providerConfig.Page_size": "Page size",
  "providerConfig.Proxy": "Proxy",
  "providerConfig.Enable_RSS": "Enable RSS",
  "providerConfig.Enable_search": "Enable search",
  "providerConfig.Seed_ratio": "Seed ratio",
  "providerConfig.Seed_time": "Seed time",
  "providerConfig.Minimum_seeders": "Minimum seeders",
  "providerConfig.about": "About {{label}}",
  "providerConfig.browse": "Browse {{label}}",
  "providerConfig.select": "Select {{label}}",
  "jobs.artworkWindow":
    "Daily {{start}}–{{end}} host local time; host now {{clock}}",
  "uiAttr.Replace_download": "Replace download",
  "uiAttr.Keep_current": "Keep current",
  "uiAttr.Revoke_key": "Revoke key",
  "uiAttr.Cancel": "Cancel",
  "uiAttr.All": "All",
  "uiAttr.Global": "Global",
  "uiAttr.Apply_update": "Apply update",
  "uiAttr.Uninstall": "Uninstall",
  "uiAttr.Back": "Back",
  "permissions.MANAGE_USERS": "Manage Users",
  "permissions.MANAGE_PERMISSIONS": "Manage Permissions",
  "permissions.MANAGE_SYSTEM_SETTINGS": "Manage System Settings",
  "permissions.MANAGE_CATALOG_SETTINGS": "Manage Catalog Settings",
  "permissions.MANAGE_LISTS": "Manage Lists",
  "permissions.VIEW": "View",
  "permissions.MANAGE_TITLES": "Manage Titles",
  "permissions.RESOLVE_IMPORTS": "Resolve Imports",
  "permissions.MANAGE_LIBRARY": "Manage Library",
  "permissions.REQUEST": "Request",
  "permissions.AUTO_APPROVE_REQUESTS": "Auto-Approve Requests",
  "permissions.MANAGE_SUBTITLES": "Manage Subtitles",
  "permissions.selectAll": "Select all",
  "permissions.unselectAll": "Unselect all",
  "permissions.facet.MOVIE": "Movie",
  "permissions.facet.SERIES": "Series",
  "permissions.facet.ANIME": "Anime",
  "apiKeys.ui.Revoked": "Revoked",
  "apiKeys.ui.Expired": "Expired",
  "apiKeys.ui.Policy_disabled": "Policy disabled",
  "apiKeys.ui.Active": "Active",
  "apiKeys.ui.Enter_a_name_for_this_API_key": "Enter a name for this API key.",
  "apiKeys.ui.API_key_copied": "API key copied",
  "apiKeys.ui.Copy_API_key": "Copy API key",
  "apiKeys.ui.30_days": "30 days",
  "apiKeys.ui.90_days": "90 days",
  "apiKeys.ui.1_year": "1 year",
  "apiKeys.ui.Never": "Never",
  "apiKeys.ui.Creating": "Creating…",
  "apiKeys.ui.Create_API_key": "Create API key",
  "apiKeys.ui.Revoking": "Revoking…",
  "apiKeys.ui.Revoke": "Revoke",
  "jobs.artworkWait.nightly":
    "Encode pending artwork. Run now overrides the nightly window. Waiting for the nightly window.",
  "jobs.artworkWait.scan":
    "Encode pending artwork. Run now overrides the nightly window. Waiting for library scans.",
  "auth.mfaVerify": "Verify",
  "auth.mfaVerifying": "Verifying",
  "oauth.authorizeClient": "Authorize {{name}}",
  "oauth.authorizeIntegration": "Authorize integration",
  "oauth.authorize": "Authorize",
  "oauth.authorizeAsAnonymous": "Authorize as Anonymous",
  "oauth.ui.ready": "ready",
  "oauth.ui.exactCallback": "Exact callback: {{url}}",
  "oauth.ui.editApplication": "Edit {{name}}",
  "apiKeys.ui.Action": "Action",
  "apiKeys.ui.Managed": "Managed",
  "apiKeys.ui.Actor": "Actor",
  "apiKeys.ui.Created": "Created",
  "apiKeys.ui.Last_used": "Last used",
  "apiKeys.ui.revokeDescription":
    "“{{label}}” will stop working immediately. This cannot be undone.",
  "routeError.serverStatusText":
    "The server returned an error ({{status}} {{statusText}}).",
  "routeError.technicalDetails": "Technical details",
  "routeError.retry": "Retry",
  "mediaFile.bitDepthValue": "{{depth}}-bit",
  "qualityProfile.decisionOrder": "Decision order",
  "qualityProfile.decisionOrderInfo":
    "When two releases both pass this profile, Scryer checks these steps from the top. The first step that tells them apart decides. Score always decides last.",
  "qualityProfile.decisionGateQualityTier": "Quality tier",
  "qualityProfile.decisionGateQualityTierDescription":
    "The release in the tier ranked higher in this profile's quality preference wins.",
  "qualityProfile.decisionGateRevision": "PROPER/REPACK",
  "qualityProfile.decisionGateRevisionDescription":
    "Within the same tier and release group, a newer PROPER or REPACK wins.",
  "qualityProfile.decisionGatePreferredLanguage": "Preferred language",
  "qualityProfile.decisionGatePreferredLanguageDescription":
    "The release whose audio ranks higher in the library's preferred audio languages wins.",
  "qualityProfile.decisionGateOptionalLanguages": "Optional languages",
  "qualityProfile.decisionGateOptionalLanguagesDescription":
    "The release carrying more of the library's optional audio languages wins.",
  "qualityProfile.decisionGateUnknown": "Unrecognized step ({{value}})",
  "qualityProfile.decisionGateUnknownDescription":
    "This version of the web app does not recognize this step. It stays where it is.",
  "qualityProfile.decisionGateScore": "Score",
  "qualityProfile.decisionGateScoreDescription":
    "The higher score wins. Score is always the final step.",
  "qualityProfile.decisionScoreLocked": "Always last",
  "qualityProfile.decisionStepRemove":
    "Remove {{value}} from the decision order",
  "qualityProfile.decisionStepAdd": "Add {{value}} to the decision order",
  "qualityProfile.decisionAvailableSteps": "Steps not in use",
  "qualityProfile.decisionAllStepsInUse": "Every step is in use.",
  "qualityProfile.decisionWarningTierAbsent":
    "Without the quality tier step, a lower-tier release can replace a higher-tier file, and the cutoff tier does not apply. Only the cutoff score stops the search for upgrades; with no cutoff score either, the profile is satisfied once it has a file.",
  "qualityProfile.decisionNoteTierBelowLanguage":
    "A language step comes before quality tier, so a lower-tier release in a preferred language can replace a higher-tier file.",
  "qualityProfile.decisionNoteRevisionAbsent":
    "Without the PROPER/REPACK step, PROPER and REPACK releases get no automatic preference. Scoring rules can still reward them.",
  "qualityProfile.decisionNoteLanguageGates":
    "Language steps only have an effect when the library has preferred or optional audio languages set.",
  "qualityProfile.cutoffTierNotApplicable":
    "Not applicable without the quality tier step in the decision order.",
  "error.reason.INTERFACE_QUALITY_PROFILE_DECISION_PIPELINE_DUPLICATE_GATE":
    "Each step can appear only once in a quality profile's decision order.",
  "qualityProfile.decidedBy": "Decided by: {{step}}",
  "qualityProfile.cutoffScore": "Cutoff score",
  "qualityProfile.cutoffScoreInfo":
    "Once the file on disk reaches this score, the profile stops looking for upgrades. Leave empty for no score cutoff.",
  "qualityProfile.cutoffScorePlaceholder": "No cutoff score",
  "qualityProfile.decisionStepDrag": "Drag to reorder {{value}}",
  "qualityProfile.decisionStepMoveUp": "Move {{value}} up",
  "qualityProfile.decisionStepMoveDown": "Move {{value}} down",
  "ruleOutput.lifecycle.add_tags": "Add tags",
  "ruleOutput.lifecycle.remove_tags": "Remove tags",
  "ruleOutput.lifecycle.set_quality_profile": "Change quality profile",
  "ruleOutput.lifecycle.monitor": "Monitor",
  "ruleOutput.lifecycle.search": "Search",
  "ruleOutput.lifecycle.fetch_subtitles": "Fetch subtitles",
  "ruleOutput.lifecycle.move_to_library": "Move to library",
  "ruleOutput.lifecycle.move_to_root": "Move to root folder",
  "ruleOutput.lifecycle.unmonitor": "Unmonitor",
  "ruleOutput.lifecycle.delete_files": "Delete files",
  "ruleOutput.lifecycle.delete_title": "Delete title and files",
  "ruleOutput.lifecycle.notify": "Notify",
  "ruleOutput.lifecycle.monitor_season": "Monitor season",
  "ruleOutput.lifecycle.fetch_season_subtitles": "Fetch season subtitles",
  "ruleOutput.lifecycle.unmonitor_season": "Unmonitor season",
  "ruleOutput.lifecycle.delete_season_files": "Delete season files",
  "ruleOutput.lifecycle.notify_season": "Notify about season",
  "ruleOutput.lifecycle.monitor_episode": "Monitor episode",
  "ruleOutput.lifecycle.fetch_episode_subtitles": "Fetch episode subtitles",
  "ruleOutput.lifecycle.unmonitor_episode": "Unmonitor episode",
  "ruleOutput.lifecycle.delete_episode_files": "Delete episode files",
  "ruleOutput.lifecycle.notify_episode": "Notify about episode",
  "ruleOutput.lifecycle.transcode": "Transcode",
  "ruleOutput.lifecycle.transcode.keep": "Keep the original",
  "ruleOutput.lifecycle.transcode.replace": "Replace the original",
  "ruleOutput.lifecycle.transcode_keep": "Transcode, keeping the original",
  "ruleOutput.lifecycle.transcode_replace": "Transcode, replacing the original",
  "ruleOutput.lifecycle.transcode_season_keep":
    "Transcode season, keeping the original",
  "ruleOutput.lifecycle.transcode_season_replace":
    "Transcode season, replacing the original",
  "ruleOutput.lifecycle.transcode_episode_keep":
    "Transcode episode, keeping the original",
  "ruleOutput.lifecycle.transcode_episode_replace":
    "Transcode episode, replacing the original",
  "ruleSubject.lifecycle.title": "Title",
  "ruleSubject.lifecycle.season": "Season",
  "ruleSubject.lifecycle.episode": "Episode",
  "ruleOutput.lifecycle.notify.placeholder": "Notification text",
  "ruleOutput.request.approve": "Approve",
  "ruleOutput.request.deny": "Deny",
  "ruleOutput.request.manual": "Hold for review",
  "ruleOutput.request.set_quality_profile": "Quality profile",
  "ruleOutput.request.set_lease_days": "Lease",
  "ruleOutput.request.set_lease_days.placeholder": "Days, or 0 to keep forever",
  "ruleOutput.request.set_monitor": "Monitoring",
  "ruleOutput.request.set_monitor_seasons": "Monitored seasons",
  "ruleOutput.request.set_monitor_seasons.placeholder":
    "Season numbers, separated by commas",
  "ruleOutput.request.set_required_audio_languages": "Required audio languages",
  "ruleOutput.request.set_preferred_audio_languages":
    "Preferred audio languages",
  "ruleOutput.request.disable_quality_profiles": "Switch off quality profiles",
  "ruleOutput.request.add_tags": "Add tags",
  "ruleOutput.request.notify": "Notify",
  "ruleOutput.request.mark_bad": "Mark file bad",
  "ruleOutput.request.reject_report": "Reject report",
  "ruleOutput.request.notify.placeholder": "Notification text",
  "ruleOutput.request.reasons": "Reason codes",
  "ruleOutput.request.reasons.placeholder": "One reason code per line",
  "settings.proxyReachThrough": "Reach through",
  "settings.proxyReachThroughHelp":
    "Scryer sends its requests to this solver through the chosen transport proxy or tunnel. Direct reaches the solver from Scryer's own network.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_IS_SOLVER":
    "A challenge solver cannot be reached through another challenge solver.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_SELF":
    "A challenge solver cannot be reached through itself.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_NOT_FOUND":
    "The proxy or tunnel to reach the solver through was not found.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_DISABLED":
    "The proxy or tunnel to reach the solver through is disabled.",
  "error.reason.INTEGRATION_PROXY_REACH_THROUGH_REQUIRES_SOLVER":
    "Only a challenge solver can be reached through another proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIG_REACHED_THROUGH_BY_SOLVERS":
    "One or more challenge solvers are reached through this proxy. Change them first.",
  "tours.onboarding.welcome.title": "Welcome to Scryer",
  "tours.onboarding.welcome.body":
    "Scryer finds, downloads and organizes your movies, series and anime. Here is a quick look around; you can skip it at any time.",
  "tours.onboarding.search.title": "Search everything",
  "tours.onboarding.search.body":
    "Find a title, a setting or an action from anywhere. Press ⌘K or Ctrl+K to open search from the keyboard.",
  "tours.onboarding.libraries.title": "Your libraries",
  "tours.onboarding.libraries.body":
    "Movies, series and anime each have a library: what you have, what is missing and what is on its way.",
  "tours.onboarding.discover.title": "Discover and request",
  "tours.onboarding.discover.body":
    "Browse suggestions drawn from your libraries, request a title, and follow each request in Requests.",
  "tours.onboarding.lists.title": "Lists",
  "tours.onboarding.lists.body":
    "Follow lists from providers such as Trakt or your Plex watchlist. Scryer keeps them in sync and adds or requests their titles for you.",
  "tours.onboarding.activity.title": "Activity",
  "tours.onboarding.activity.body":
    "Downloads and imports as they happen, and anything that needs a decision from you.",
  "tours.onboarding.indexers.title": "Indexers and download clients",
  "tours.onboarding.indexers.body":
    "Scryer needs at least one indexer to find releases and a download client to fetch them. Download clients are the next entry in the menu.",
  "tours.onboarding.qualityProfiles.title": "Quality profiles",
  "tours.onboarding.qualityProfiles.body":
    "A quality profile sets which qualities a title may have and when Scryer keeps looking for a better release.",
  "tours.onboarding.rules.title": "Rules",
  "tours.onboarding.rules.body":
    "Rules score releases, so Scryer prefers the ones you want and passes over the ones you don't.",
  "tours.onboarding.mediaServers.title": "Media servers",
  "tours.onboarding.mediaServers.body":
    "Connect Jellyfin / Silo, Plex or Emby so Scryer knows what you have watched. For your server to refresh when Scryer imports something, also install that server's plugin from Plugins.",
  "tours.onboarding.notifications.title": "Notifications",
  "tours.onboarding.notifications.body":
    "Hear about grabs, imports and anything that needs attention, wherever you want. Add a channel for each service, then a subscription for what it should hear about. Services come from the Plugins tray beside this page. Jellyfin / Silo, Plex and Emby are there too: your server refreshes after an import only once its plugin is installed, even when it is already connected under Media servers.",
  "tours.onboarding.plugins.title": "Plugins",
  "tours.onboarding.plugins.body":
    "Plugins add indexers, download clients and notification services. Install and update them here.",
  "tours.release0240.welcome.title": "What's new in Scryer 0.24.0",
  "tours.release0240.welcome.body":
    "A quick look at the main additions in this release. You can skip it at any time.",
  "tours.release0240.qualityProfiles.title":
    "Keep a title in more than one quality",
  "tours.release0240.qualityProfiles.body":
    "A library can now keep a file for each of several quality profiles, such as 4K and 1080p of the same title. Add them here, under Additional quality profiles.",
  "tours.release0240.filters.title": "Filters you can save",
  "tours.release0240.filters.body":
    "Build a filter from conditions and save it for later. Saved filters work on your catalogs, Discovery, Wanted, Calendar and History.",
  "tours.release0240.overlays.title": "Poster overlays",
  "tours.release0240.overlays.body":
    "Scryer can draw quality badges on your posters and episode title cards and push them to your media servers. Choose the libraries and templates here.",
  "tours.release0240.jobs.title": "Long jobs show in Activity",
  "tours.release0240.jobs.body":
    "Scans, moves, transcodes and other long jobs appear above your downloads while they run. One that fails stays there until you dismiss it.",
  "tours.release0240.notifications.title": "Notifications in one place",
  "tours.release0240.notifications.body":
    "The bell keeps the messages you dismissed and shows tasks still running in the background.",
  "tours.release0240.transcoding.title": "Transcoding, in beta",
  "tours.release0240.transcoding.body":
    "Save transcode profiles and give one to a quality profile, and Scryer re-encodes its files on workers: this server, machines that run a worker, or SSH hosts. Add workers and choose when they run here.",
  "tours.release0240.appearance.title": "New styles and palettes",
  "tours.release0240.appearance.body":
    "Choose a Standard, Square or Glass style for your account, and pick from new palettes, among them Terminal, High contrast and neon palettes made for Glass.",
  "tours.stepOf": "Step {{current}} of {{total}}",
  "tours.skip": "Skip tour",
  "tours.back": "Back",
  "tours.next": "Next",
  "tours.done": "Done",
  "tours.searchInvitation": "Now it's your turn. Search for something.",
  "tours.sampleNotification.title": "This is a test notification",
  "tours.sampleNotification.body":
    "Messages you dismiss land here, so you can read them later.",
  "tours.saveFailed":
    "Your tour progress could not be saved, so this tour may appear again.",
  "deletePreview.linkedFilm.heading":
    "This film file is shared with {{names}}.",
  "deletePreview.linkedFilm.anotherTitle": "another title",
  "deletePreview.linkedFilm.thisNameOnly": "Remove this name only",
  "deletePreview.linkedFilm.thisNameOnlyHint":
    "{{names}} keeps its name, and the file stays on disk.",
  "deletePreview.linkedFilm.bothNames": "Remove both names",
  "deletePreview.linkedFilm.bothNamesTitleHint":
    "Also removes the film file of {{names}}, which stays in the library. The file leaves the disk.",
  "deletePreview.linkedFilm.bothNamesFileHint":
    "Also deletes the film file of {{names}}. Both titles stay.",
  "deletePreview.linkedFilm.otherTitleSummary":
    "{{name}} · {{size}} · files: {{count}}",
  "deletePreview.linkedFilm.otherHidden":
    "You can't remove the other title's name, so only this title's name can go.",
  "deletePreview.linkedFilm.outsideSelection":
    "{{count}} titles outside this selection",
  "title.filmLink.linked": "Both titles share one file on disk.",
  "title.filmLink.broken": "These titles no longer share one file on disk.",
  "title.filmLink.none": "Each title has its own file on disk.",
  "title.filmLink.link": "Share one file",
  "title.filmLink.unlink": "Stop sharing",
  "title.filmLink.linkedStatus": "The two titles now share one file.",
  "title.filmLink.unlinkedStatus":
    "The two titles no longer share a file. Both names stay.",
  "title.filmLink.addRefused":
    "The movie was added, but its file was not shared: {{reason}}",
  "title.filmLink.addHeading": "Share a file already on disk",
  "title.filmLink.addNone": "Don't share a file",
  "title.filmLink.addShareWith": "Share the file {{name}} already has",
  "title.filmLink.addShareHint": "One file on disk serves both titles.",
  "error.reason.FILM_LINK_NOT_SAME_FILM":
    "This movie is not the film the series movie names.",
  "error.reason.FILM_LINK_ALREADY_PAIRED":
    "One of these titles is already paired with another entry for this film.",
  "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES":
    "Both titles already have their own file.",
  "error.reason.FILM_LINK_AMBIGUOUS_FILES":
    "A title has more than one file for this film, so it is not clear which one to share.",
  "error.reason.FILM_LINK_CROSS_VOLUME":
    "The two titles are on different volumes, where one file can't be shared.",
  "error.reason.FILM_LINK_NOT_SUPPORTED":
    "The disk holding these titles can't share one file between two names.",
  "error.reason.FILM_LINK_UNVERIFIABLE":
    "The shared file could not be confirmed, so it was removed again.",
  "error.reason.FILM_LINK_DESTINATION_OCCUPIED":
    "Another file already has the name the shared file would take.",
  "error.reason.FILM_LINK_PLACEMENT_FAILED": "The file could not be shared.",
  "error.reason.FILM_LINK_RECORD_FAILED":
    "The file was shared on disk, but its record could not be saved. The new name was left in place.",
  "error.reason.FILM_LINK_OTHER_SIDE_DECLINED":
    "The other title's quality profile did not accept this file, so it kept its own.",
  "error.reason.FILM_LINK_FACET_DISABLED":
    "The other title's facet is turned off, so its file was left as it was.",
  "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES":
    "One title moved to another volume, so the two no longer share a file.",
  "error.reason.FILM_LINK_NOT_SHARED":
    "The two names no longer hold the same file.",
  "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED":
    "Choose whether to remove this name only or both names.",
  "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED":
    "Removing both names needs permission to manage the other title too.",
  "error.reason.FILM_LINK_SECOND_DELETE_FAILED":
    "The first name was removed, but the other title's file was kept.",
  "error.reason.FILM_LINK_OTHER_TITLE_BUSY":
    "The other title is busy with another change. Try again when it finishes.",
  "error.reason.FILM_LINK_SHARING_UNKNOWN":
    "Could not tell whether the two names hold one file, so nothing was changed.",
  "error.reason.FILM_LINK_PERMISSION_DENIED":
    "You do not have permission to change the other title.",
  "error.reason.FILM_LINK_NOT_FOUND":
    "The other title or its file no longer exists.",
  "error.reason.FILM_LINK_UNEXPECTED_FAILURE":
    "The shared film file could not be handled because of an unexpected error.",
  "settings.overlays.showDeletionDates": "Show lifecycle deletion dates",
  "settings.overlays.showDeletionDatesHelp":
    'Titles, seasons and episodes that a lifecycle rule is about to delete show a "leaving in N days" badge on media servers with poster push on, and in Scryer. It does not need a library\'s overlays turned on.',
  "filterBuilder.matchAria": "How rating conditions combine",
  "filterBuilder.matchAll": "All",
  "filterBuilder.matchAny": "Any",
  "filterBuilder.exclude": "Exclude",
  "filterBuilder.not": "Not",
  "filterBuilder.search": "Search...",
  "filterBuilder.any": "Any",
  "filterBuilder.excludeAria": "Exclude {{label}}",
  "filterBuilder.nothingExcluded": "Nothing excluded",
  "filterBuilder.chipInclude": "Click to include",
  "filterBuilder.chipIncluded": "Included; click to exclude",
  "filterBuilder.chipExcluded": "Excluded; click to clear",
  "filterBuilder.legendInclude": "Include",
  "filterBuilder.legendExclude": "Exclude",
  "filterBuilder.legendCycle": "Click a chip again to switch",
  "filterBuilder.removeCondition": "Remove condition",
  "filterBuilder.atLeast": "at least",
  "filterBuilder.atMost": "at most",
  "filterBuilder.exactly": "exactly",
  "filterBuilder.between": "between",
  "filterBuilder.inNext": "in the next",
  "filterBuilder.inLast": "in the last",
  "filterBuilder.notInNext": "not in the next",
  "filterBuilder.notInLast": "not in the last",
  "filterBuilder.before": "before",
  "filterBuilder.after": "after",
  "filterBuilder.contains": "contains",
  "filterBuilder.doesNotContain": "does not contain",
  "filterBuilder.startsWith": "starts with",
  "filterBuilder.doesNotStartWith": "does not start with",
  "filterBuilder.endsWith": "ends with",
  "filterBuilder.doesNotEndWith": "does not end with",
  "filterBuilder.is": "is",
  "filterBuilder.isNot": "is not",
  "filterBuilder.operatorAria": "Comparison",
  "filterBuilder.fieldAria": "Field",
  "filterBuilder.value": "Value",
  "filterBuilder.maximum": "Upper bound",
  "filterBuilder.to": "to",
  "filterBuilder.and": "and",
  "filterBuilder.days": "days",
  "filterBuilder.dayCount": "Number of days",
  "filterBuilder.date": "Date",
  "filterBuilder.endDate": "End date",
  "filterBuilder.minimumVotes": "Add minimum votes",
  "filterBuilder.minimumVotesAria": "Minimum votes",
  "filterBuilder.votesSuffix": "votes or more",
  "filterBuilder.removeMinimumVotes": "Remove minimum votes",
  "filterBuilder.unitMinutes": "min",
  "filterBuilder.yes": "Yes",
  "filterBuilder.no": "No",
  "title.catalogFilters.sectionRatings": "Ratings",
  "title.catalogFilters.ratingSource": "Rating source",
  "title.catalogFilters.addRating": "Add rating",
  "title.catalogFilters.hideUnrated": "Hide titles without these ratings",
  "title.catalogFilters.legacyMinimumRating": "Minimum rating {{value}}",
  "title.catalogFilters.sectionAbout": "About",
  "title.catalogFilters.originalLanguage": "Original language",
  "title.catalogFilters.country": "Country",
  "title.catalogFilters.studio": "Studio",
  "title.catalogFilters.network": "Network",
  "title.catalogFilters.ageRating": "Certification",
  "title.catalogFilters.sectionDates": "Dates",
  "title.catalogFilters.addDate": "Add date",
  "title.catalogFilters.dateRelease": "Release",
  "title.catalogFilters.dateDigitalRelease": "Digital release",
  "title.catalogFilters.dateFirstAired": "First aired",
  "title.catalogFilters.dateEpisodeAired": "Episode aired",
  "title.catalogFilters.dateAdded": "Added",
  "title.catalogFilters.sectionFiles": "Files",
  "title.catalogFilters.resolution": "Resolution",
  "title.catalogFilters.hdrFormat": "HDR format",
  "title.catalogFilters.audioCodec": "Audio codec",
  "title.catalogFilters.sectionLibrary": "In my library",
  "title.catalogFilters.qualityProfile": "Quality profile",
  "title.catalogFilters.minimumAvailability": "Minimum availability",
  "title.catalogFilters.seasonsMonitored": "Seasons monitored",
  "title.catalogFilters.episodesMonitored": "Episodes monitored",
  "title.catalogFilters.monitoredAll": "All",
  "title.catalogFilters.monitoredSome": "Some",
  "title.catalogFilters.monitoredNone": "None",
  "title.catalogFilters.hasMissingSeason": "Missing a season",
  "title.catalogFilters.releaseGroup": "Release group",
  "title.catalogFilters.sectionNumbers": "Sizes and counts",
  "title.catalogFilters.addNumber": "Add size or count",
  "title.catalogFilters.sizeOnDisk": "Size on disk",
  "title.catalogFilters.averageEpisodeSize": "Average episode size",
  "title.catalogFilters.seasonCount": "Number of seasons",
  "title.catalogFilters.episodeProgress": "Episodes on disk",
  "title.catalogFilters.runtime": "Runtime",
  "title.catalogFilters.sectionText": "Text",
  "title.catalogFilters.addText": "Add text",
  "title.catalogFilters.textTitle": "Title",
  "title.catalogFilters.textPath": "Path",
  "title.catalogFilters.textFileName": "File name",
  "savedFilters.mine": "My saved filters",
  "savedFilters.manage": "Manage",
  "savedFilters.loadFailed": "Saved filters could not be loaded.",
  "savedFilters.none": "No saved filter",
  "savedFilters.defaultMarker": "Default",
  "savedFilters.save": "Save filter",
  "savedFilters.saveTitle": "Save these filters",
  "savedFilters.saveHint":
    "Only you can see your saved filters, on any device you sign in from.",
  "savedFilters.namePlaceholder": "Filter name",
  "savedFilters.openWithThis": "Open this catalog with these filters",
  "savedFilters.keepView": "Keep the current view and sort",
  "savedFilters.unsaved": "These filters have unsaved changes.",
  "savedFilters.update": "Update",
  "savedFilters.saveAsNew": "Save as new",
  "savedFilters.revert": "Revert",
  "savedFilters.saveFailed": "The filter could not be saved.",
  "savedFilters.title": "Saved filters",
  "savedFilters.description":
    "Filters you saved on any page. Each one works on every page that can use its conditions. Only you can see them.",
  "savedFilters.restoreLast":
    "When a catalog has no default filter, reopen it with the filters and sort I used last",
  "savedFilters.restoreFailed": "The setting could not be saved.",
  "savedFilters.conditionCount": "Conditions: {{count}}",
  "savedFilters.noConditions": "No conditions",
  "savedFilters.keepsView": "Keeps view and sort",
  "savedFilters.rename": "Rename",
  "savedFilters.renameAria": "Saved filter name",
  "savedFilters.confirmDelete": "Delete filter",
  "savedFilters.defaultFailed": "The default filter could not be changed.",
  "savedFilters.deleteFailed": "The filter could not be deleted.",
  "savedFilters.empty":
    "You have no saved filters yet. Save one from the filter panel on any page.",
  "error.reason.INTERFACE_FILTER_CONDITIONS_TOO_MANY":
    "This filter has more conditions or values than one filter allows.",
  "error.reason.INTERFACE_FILTER_CONDITION_VALUE_TOO_LONG":
    "A filter value is too long.",
  "error.reason.INTERFACE_FILTER_RATING_SOURCE_UNKNOWN":
    "Choose a rating source from the list.",
  "error.reason.INTERFACE_FILTER_CONDITION_RANGE_INVALID":
    "Check the numbers in this filter: each needs a value, none can be negative, and a range must run from low to high.",
  "error.reason.INTERFACE_FILTER_DATE_INVALID":
    "Check the dates in this filter: each needs a valid date or number of days, and a range must run from earlier to later.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_REQUIRED":
    "Enter a name for the saved filter.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TOO_LONG":
    "The saved filter name is too long.",
  "error.reason.SETTINGS_SAVED_FILTER_NAME_TAKEN":
    "You already have a saved filter with this name here.",
  "error.reason.SETTINGS_SAVED_FILTER_LIMIT_REACHED":
    "You have reached the most saved filters allowed here. Delete one to save another.",
  "error.reason.SETTINGS_SAVED_FILTER_NOT_FOUND":
    "That saved filter no longer exists.",
  "error.reason.SETTINGS_SAVED_FILTER_TOO_LARGE":
    "This filter is too large to save.",
  "error.reason.SETTINGS_SAVED_FILTER_INVALID":
    "This filter could not be saved because its contents are not valid.",
  "filterBuilder.listIncomplete":
    "This list is incomplete: only the first 2,000 values are shown.",
  "title.catalogFilters.unknownProfile": "Unknown profile",
  "savedFilters.unreadable":
    "Saved by a newer version of Scryer; it can't be applied here.",
  "discovery.originalTitle": "Original title",
  "savedFilters.openDiscoverWithThis": "Open Discover with these filters",
  "pageFilters.button": "Filters",
  "pageFilters.clearAll": "Clear all",
  "pageFilters.sectionItem": "Item",
  "pageFilters.itemType": "Item type",
  "pageFilters.itemMovie": "Movie",
  "pageFilters.itemEpisode": "Episode",
  "pageFilters.itemSpecial": "Special",
  "pageFilters.sectionEntry": "Entry",
  "pageFilters.entryKind": "Entry type",
  "pageFilters.kindSeriesPremiere": "Series premiere",
  "pageFilters.kindSeasonPremiere": "Season premiere",
  "pageFilters.kindSeasonFinale": "Season finale",
  "pageFilters.kindSpecial": "Special",
  "pageFilters.episodeTitle": "Episode title",
  "pageFilters.sectionEvent": "Event",
  "pageFilters.startedBy": "Started by",
  "pageFilters.actorUser": "User",
  "pageFilters.actorAnonymous": "Anonymous",
  "pageFilters.actorSystem": "System",
  "pageFilters.eventTime": "Event time",
  "pageFilters.addEventTime": "Add event time",
  "savedFilters.openPageWithThis": "Open this page with these filters",
  "savedFilters.notApplicable":
    "This filter covers only media types you cannot see here.",
  "error.reason.INTERFACE_FILTER_BLANK": "Filter entries cannot be blank.",
  "title.catalogFilters.minimumAge": "Minimum age",
  "title.catalogFilters.certificationLevel": "Certification level",
  "unit.years": "years",
  "filterBuilder.choose": "Choose",
  "savedFilters.skippedHere": "Conditions that don't apply here: {{count}}",
  "savedFilters.savedOn": "Saved on {{page}}",
  "savedFilters.defaultFor": "Default on:",
  "error.reason.IMPORT_DISC_TITLE_UNCLEAR":
    "The disc does not say which of its titles is the film. Review it in Manual Import.",
  "error.reason.IMPORT_DISC_STREAMS_UNCLEAR":
    "The film's audio and subtitle tracks are not the same for every part of the disc, or one of them cannot be carried over. Review it in Manual Import.",
  "error.reason.IMPORT_DISC_SCRAMBLED":
    "The disc is still copy-protected, so it cannot be read.",
  "error.reason.IMPORT_DISC_NAVIGATION_INCOMPLETE":
    "The disc's index or one of its playlists is missing or cannot be read.",
  "error.reason.IMPORT_DISC_MULTI_ANGLE":
    "The film on this disc has more than one camera angle. Review it in Manual Import.",
  "error.reason.IMPORT_DISC_BDJ_UNRESOLVED":
    "This disc starts its titles from Java programs, so the film cannot be found automatically. Review it in Manual Import.",
  "error.reason.IMPORT_DISC_STILL_OR_INTERACTIVE":
    "The only long titles on this disc pause on a still image or wait for input.",
  "error.reason.IMPORT_DISC_FORMAT_UNSUPPORTED":
    "This disc is not a Blu-ray. Only Blu-ray discs can be turned into a movie file.",
  "error.reason.IMPORT_DISC_REMUX_QUEUED":
    "The disc is being turned into a movie file. The import continues when it is done.",
  "error.reason.IMPORT_DISC_REMUX_ENDED":
    "The disc was not turned into a movie file: its copy ended before it finished. Review it in Manual Import to copy it again or pick another title.",
  "error.reason.IMPORT_DISC_NO_REMUX_POLICY":
    "The title's quality profile has no transcode profile, so the disc cannot be turned into a movie file. Choose one in the quality profile, or review it in Manual Import.",
  "error.reason.IMPORT_DISC_TRANSCODING_DISABLED":
    "This download is a disc folder, and transcoding is turned off on this server, so it cannot be turned into a movie file. The download is kept for review.",
  "error.reason.IMPORT_DISC_SEAM_UNALIGNED":
    "A part of the film on this disc cannot be cut cleanly from its clip. Review it in Manual Import.",
  "error.reason.IMPORT_DISC_LAYOUT_TOO_LARGE":
    "The film on this disc is spread over more pieces than Scryer can read as one source. Review it in Manual Import.",
  "error.reason.IMPORT_DISC_DOLBY_VISION_UNCLEAR":
    "This disc's film has Dolby Vision, but Scryer cannot tell which stream carries it, so the disc was not copied. Review it in Manual Import.",
  "error.reason.IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX":
    "This disc's film has Dolby Vision, and the title's transcode profile would lose it: it converts only the audio, or it encodes the video with settings that cannot carry Dolby Vision. Choose a transcode profile that encodes 10-bit AV1 with SVT-AV1 or libaom or 10-bit HEVC with x265, or one that only copies, or review it in Manual Import.",
  "error.reason.IMPORT_DISC_OTHER_TITLE_QUEUED":
    "Another title of this download is already being turned into a movie file for this import. This pick was not used: wait for that copy to finish, or cancel it, then pick again.",
  "error.reason.IMPORT_DISC_TITLE_ALREADY_PLACED":
    "This download's disc already placed a movie file in the library, so no other title is copied from it. The library file is kept.",
  "error.reason.IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD":
    "This download already placed this movie in the library, so the title copied from its disc was not imported again. The library file was kept.",
  "error.reason.IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE":
    "The file's number points to one episode, but its name carries the title of another episode of this series. Assign the correct episode in Manual Import.",
  "error.reason.IMPORT_DESTINATION_PARENT_CHANGED":
    "The destination folder changed while the file was being placed, so the file was not added to the library. The import is retried.",
  "error.reason.IMPORT_QUALITY_PROFILE_NOT_ON_TITLE":
    "This title does not have that quality profile, or it is switched off for this title.",
  "error.reason.IMPORT_DESTINATION_OTHER_QUALITY_PROFILE":
    "The file's destination is already kept for another quality profile of this title, so this download waits for manual import.",
  "error.reason.IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE":
    "The library file this would replace is kept for another quality profile of this title, so it was left in place.",
  "error.reason.PROFILE_SLOTS_KEY_MISMATCH":
    "That belongs to another quality profile of this title. Reload the page and try again.",
  "error.reason.ACQUISITION_WANTED_ITEM_OTHER_TITLE":
    "That wanted item belongs to another title. Reload the page and try again.",
  "error.reason.SETTINGS_CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES":
    "Cannot remove this quality profile because a library adds it beside its main quality profile, or a title keeps files under it.",
  "error.reason.INTERFACE_RELEASE_SEARCH_QUALITY_PROFILE_UNSUPPORTED":
    "This search cannot choose a quality profile. Use interactive search instead.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_AFTER_DOT":
    "The rename template puts {quality_profile}, or the optional group holding it, directly after a dot. Put a space or a dash before it instead.",
  "error.reason.LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED":
    "This library adds quality profiles, so its rename template must include {quality_profile}. Add the token to the template, then save again.",
  "error.reason.LOCATION_CONFLICT_SPANS_QUALITY_PROFILES":
    "These files are kept for different quality profiles of the title, so one primary file cannot be chosen among them.",
  "error.reason.LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION":
    "The merge would bring files kept for a quality profile that the destination title's library does not add. Add that quality profile to the destination library first.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_DESTINATION_OCCUPIED":
    "Another file on disk already has the name this file would take under that quality profile.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_FILE_CHANGED":
    "The file changed while it was being moved, so nothing was moved. Try again.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE":
    "This title does not have that quality profile, or it is switched off for this title.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_FAILED":
    "Renaming the file failed. The file was left as it was.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_RENAME_REFUSED":
    "No name could be planned for the file under that quality profile. Check the library's rename template.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SAME_PROFILE":
    "The file is already kept for that quality profile.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SECOND_ROOT_UNSUPPORTED":
    "That quality profile keeps its files in another root folder, and moving files there is not supported yet.",
  "error.reason.MEDIA_FILE_PROFILE_MOVE_SHARED_FILM_FILE":
    "This file is shared with a linked film of another title, so it cannot move to another quality profile.",
  "error.reason.PROFILE_SLOTS_DUPLICATE_PROFILE":
    "This library already adds that quality profile.",
  "error.reason.PROFILE_SLOTS_INVALID_KEY":
    "That quality profile could not be found. Reload the page and try again.",
  "error.reason.PROFILE_SLOTS_LIBRARY_NOT_FOUND":
    "The library could not be found.",
  "error.reason.PROFILE_SLOTS_MAIN_KEY_NOT_ADDED":
    "The main quality profile cannot be changed here.",
  "error.reason.PROFILE_SLOTS_REPLACEMENT_OTHER_PROFILE":
    "The replacement file is kept for a different quality profile than the file it would replace.",
  "error.reason.PROFILE_SLOTS_SAME_AS_MAIN_PROFILE":
    "That is already the library's main quality profile. Choose a different one.",
  "error.reason.PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE":
    "Each quality profile's files sit in the title's folder, so the rename template must include {quality_profile} to give them their own names. Add the token to the template, then try again.",
  "error.reason.PROFILE_SLOTS_SECOND_ROOT_UNAVAILABLE":
    "Keeping a quality profile's files under another root folder is not available yet.",
  "error.reason.PROFILE_SLOTS_TITLE_NOT_FOUND": "The title could not be found.",
  "error.reason.PROFILE_SLOTS_NOT_ADDED_BY_LIBRARY":
    "The title's library does not add this quality profile.",
  "error.reason.PROFILE_SLOTS_TITLE_CHOSE_OTHER_PROFILE":
    "The title uses another quality profile in place of this one.",
  "error.reason.PROFILE_SLOTS_BULK_TOO_MANY_TITLES":
    "Too many titles are selected to change at once. Select fewer titles and try again.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_KEY":
    "That quality profile is not added to this title's library. Reload the page and try again.",
  "error.reason.PROFILE_SLOTS_UNKNOWN_PROFILE":
    "That quality profile no longer exists.",
  "qualityProfiles.addedFallback": "Additional quality profile",
  "qualityProfiles.mainFallback": "Main quality profile",
  "qualityProfiles.wanted": "Wanted",
  "qualityProfiles.noFileYet": "No file yet.",
  "qualityProfiles.moveAction": "Move to another quality profile",
  "qualityProfiles.import.asDownloaded": "As downloaded",
  "qualityProfiles.import.fileLabel": "Quality profile for {{file}}",
  "qualityProfiles.library.addLabel": "Add a quality profile",
  "qualityProfiles.library.empty":
    "No additional quality profiles. Titles keep files for the main quality profile only.",
  "qualityProfiles.library.heading": "Additional quality profiles",
  "qualityProfiles.library.help":
    "Titles in this library also keep a file for each quality profile added here, next to the main one in the title's folder. The rename template must include {quality_profile}.",
  "qualityProfiles.library.openRenaming": "Open the rename template",
  "qualityProfiles.library.loadFailed":
    "Could not load the additional quality profiles.",
  "qualityProfiles.library.profileLabel": "Quality profile",
  "qualityProfiles.library.remove": "Remove {{name}}",
  "qualityProfiles.library.removeDescription":
    "Titles stop searching for {{name}}. Its wanted items and pending releases are cancelled, and a download still in progress for it waits for manual import. Files already kept for it stay on disk; nothing is deleted. If you add it again later, those files are not reassigned to it.",
  "qualityProfiles.library.removeTitle": "Remove this quality profile?",
  "qualityProfiles.library.saveFailed":
    "Could not save the additional quality profiles.",
  "qualityProfiles.merge.blockedHeading":
    "These files are kept for a quality profile that the destination title's library does not add:",
  "qualityProfiles.merge.planItemBlocked":
    "Kept for a quality profile that the destination title's library does not add.",
  "qualityProfiles.merge.unnamedFile": "Unnamed file",
  "qualityProfiles.move.arrivedAsAdditional":
    "That quality profile already had a primary file, so this one is kept as additional.",
  "qualityProfiles.move.confirm": "Move",
  "qualityProfiles.move.description":
    "Choose which quality profile {{file}} is kept for. The file is renamed to match.",
  "qualityProfiles.move.destination": "Quality profile",
  "qualityProfiles.move.done": "{{file}} is now kept for {{name}}.",
  "qualityProfiles.move.failed": "Could not move the file.",
  "qualityProfiles.move.leftPrimary": "{{name}} has no primary file now.",
  "qualityProfiles.move.nothingDeleted":
    "Nothing is deleted. Only this file's quality profile and name change.",
  "qualityProfiles.move.title": "Move to another quality profile",
  "qualityProfiles.refusal.importNotOnTitleNamed":
    "This title does not have the quality profile {{name}}, or it is switched off for this title.",
  "qualityProfiles.refusal.moveNotOnTitleNamed":
    "This title does not have the quality profile {{name}}, or it is switched off for this title.",
  "qualityProfiles.search.label": "Quality profile to search for",
  "qualityProfiles.title.heading": "Quality profiles",
  "qualityProfiles.title.help":
    "Choose which added quality profiles this title keeps files for. The main quality profile always applies.",
  "qualityProfiles.title.keepFiles": "Keep files for {{name}}",
  "qualityProfiles.title.offConfirm": "Stop keeping files",
  "qualityProfiles.title.offDescription":
    "This title stops searching for {{name}}. The title's wanted items and pending releases for it are cancelled, and a download still in progress for it waits for manual import. Files already kept for it stay on disk; nothing is deleted.",
  "qualityProfiles.title.offTitle": "Stop keeping files for {{name}}?",
  "qualityProfiles.title.ownChoice": "Set for this title",
  "qualityProfiles.title.saveFailed":
    "Could not save the quality profile choice.",
  "qualityProfiles.title.useLibrary": "Use library setting",
  "rename.blocked.qualityProfileNamesUnavailable":
    "The names of this title's quality profiles could not be read, so its files keep their current names.",
  "settings.renameFunctionQualityProfileTitle": "Quality profile",
  "settings.renameQualityProfileGroupDescription":
    "{quality_profile} is the name of the added quality profile a file is kept for, and empty for the main one, so the group drops out of main file names. Libraries with additional quality profiles need this token.",
  "settings.renameTokenQualityProfile":
    "Quality profile (additional profiles only)",
  "wanted.decision.heldForOtherProfile": "Held for another quality profile",
  "notifications.title": "Notifications",
  "notifications.titleWithCount": "Notifications ({{count}})",
  "notifications.empty": "Nothing here yet",
  "notifications.emptyHint":
    "Dismissed messages and tasks sent to the background appear here.",
  "notifications.background": "Running in background",
  "notifications.recent": "Recent",
  "notifications.clearAll": "Clear all",
  "transcoding.title": "Transcoding",
  "transcoding.disabledByEnvironment":
    "This server's host turned transcoding off with {{variable}}. It cannot be turned on from Scryer.",
  "transcoding.refusal.disabledByEnvironment":
    "Transcoding is turned off on this server by its host.",
  "transcoding.tab.settings": "Settings",
  "transcoding.tab.profiles": "Profiles",
  "transcoding.localWorker.machineName": "This machine",
  "transcoding.localWorker.heading": "This machine's worker",
  "transcoding.localWorker.notStarted": "Not started yet",
  "transcoding.localWorker.restartingAt": "Starting again at {{time}}.",
  "transcoding.localWorker.exit.ended": "It stopped.",
  "transcoding.localWorker.exit.usage":
    "It stopped: it refused the arguments Scryer started it with.",
  "transcoding.localWorker.exit.stateUnusable":
    "It stopped: its state folder could not be used.",
  "transcoding.localWorker.exit.scratchUnusable":
    "It stopped: its scratch folder could not be used.",
  "transcoding.localWorker.exit.scratchLocked":
    "It stopped: another worker process is using its scratch folder.",
  "transcoding.localWorker.exit.failed":
    "It stopped after an error. Scryer's log has the details.",
  "transcoding.localWorker.exit.killed":
    "It was stopped abruptly. Scryer's log has the details.",
  "transcoding.localWorker.exit.startFailed":
    "It could not be started. Scryer's log has the details.",
  "transcoding.managedFfmpeg.title": "Scryer's ffmpeg",
  "transcoding.managedFfmpeg.help":
    "Scryer can download its own ffmpeg build to run transcodes on this machine. Only Scryer's signed ffmpeg releases are installed, and each one is verified before it is used.",
  "transcoding.managedFfmpeg.unavailable":
    "No build of Scryer's ffmpeg is made for this platform.",
  "transcoding.managedFfmpeg.notInstalled": "Not installed.",
  "transcoding.managedFfmpeg.installed": "Installed: {{version}}",
  "transcoding.managedFfmpeg.updateAvailable":
    "Version {{version}} is available.",
  "transcoding.managedFfmpeg.upToDate": "Up to date.",
  "transcoding.managedFfmpeg.lastChecked": "Last checked {{time}}.",
  "transcoding.managedFfmpeg.check": "Check for updates",
  "transcoding.managedFfmpeg.install": "Install ffmpeg {{version}}",
  "transcoding.managedFfmpeg.update": "Upgrade to {{version}}",
  "transcoding.managedFfmpeg.installStarted":
    "Installing Scryer's ffmpeg in the background.",
  "transcoding.managedFfmpeg.updateStarted":
    "Updating Scryer's ffmpeg in the background.",
  "transcoding.managedFfmpeg.phase.verifying": "Verifying release {{version}}…",
  "transcoding.managedFfmpeg.phase.downloading":
    "Downloading {{version}}: {{downloaded}} of {{total}}",
  "transcoding.managedFfmpeg.phase.unpacking": "Unpacking {{version}}…",
  "transcoding.managedFfmpeg.lastFailure":
    "The last attempt failed ({{time}}): {{reason}}",
  "transcoding.managedFfmpeg.autoUpdate": "Update automatically",
  "transcoding.managedFfmpeg.autoUpdateHelp":
    "Install newer releases of Scryer's ffmpeg when they are published. The installed build stays in use until the new one is verified.",
  "transcoding.managedFfmpeg.enabled": "Transcode on this machine",
  "transcoding.managedFfmpeg.enabledHelp":
    "Let Scryer's ffmpeg take transcode jobs here. Off by default.",
  "transcoding.managedFfmpeg.enabledHelpNotInstalled":
    "Let Scryer's ffmpeg take transcode jobs here once it is installed. Installing it does not turn this on.",
  "transcoding.refusal.managedFfmpegHostTooSmall":
    "This machine is a small host, so it transcodes on remote workers and SSH hosts only.",
  "transcoding.refusal.managedFfmpegNotInstalled":
    "Scryer's ffmpeg is not installed.",
  "transcoding.refusal.managedFfmpegPlatformUnsupported":
    "No build of Scryer's ffmpeg is made for this platform.",
  "transcoding.refusal.managedFfmpegInstallInProgress":
    "An install or update of Scryer's ffmpeg is already running.",
  "transcoding.refusal.managedFfmpegAlreadyInstalled":
    "Scryer's ffmpeg is already installed. Use an update to change it.",
  "transcoding.refusal.managedFfmpegNoUpdate":
    "No newer release of Scryer's ffmpeg is known.",
  "transcoding.refusal.managedFfmpegReleaseUnreachable":
    "The ffmpeg release could not be downloaded. Try again later.",
  "transcoding.refusal.managedFfmpegSignatureInvalid":
    "The ffmpeg release's signature could not be verified, so nothing was installed.",
  "transcoding.refusal.managedFfmpegManifestInvalid":
    "The ffmpeg release's manifest is not one Scryer can read, so nothing was installed.",
  "transcoding.refusal.managedFfmpegArchiveMismatch":
    "The downloaded ffmpeg archive does not match its release, so nothing was installed.",
  "transcoding.refusal.managedFfmpegArchiveUnsafe":
    "The ffmpeg archive holds an unsafe entry, so nothing was installed.",
  "transcoding.refusal.managedFfmpegBinaryMismatch":
    "The ffmpeg in the archive does not match its release, so nothing was installed.",
  "transcoding.refusal.managedFfmpegWriteFailed":
    "Scryer's ffmpeg could not be saved on this machine.",
  "transcoding.refusal.managedFfmpegVerificationNotCompiled":
    "This build of Scryer cannot verify ffmpeg releases, so it installs none.",
  "transcoding.managedFfmpeg.binaryMissing":
    "The binary for this release is missing. Reinstall it to use Scryer's ffmpeg again.",
  "transcoding.managedFfmpeg.reinstall": "Reinstall {{version}}",
  "transcoding.refusal.managedFfmpegGlibcTooOld":
    "This build of Scryer's ffmpeg needs glibc {{required}} or newer, and this machine has glibc {{host}}, so nothing was installed.",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRun":
    "Scryer's ffmpeg {{version}} was downloaded but did not run, so it was not installed.",
  "transcoding.refusal.managedFfmpegNewBinaryDidNotRunKept":
    "Scryer's ffmpeg {{version}} was downloaded but did not run, so it was not used. {{kept}} stays in use.",
  "transcoding.refusal.managedFfmpegNewBinaryTooOld":
    "Scryer's ffmpeg {{version}} was downloaded but reports a version older than Scryer needs, so it was not installed.",
  "transcoding.refusal.managedFfmpegNewBinaryTooOldKept":
    "Scryer's ffmpeg {{version}} was downloaded but reports a version older than Scryer needs, so it was not used. {{kept}} stays in use.",
  "transcoding.refusal.managedFfmpegInstallFailed":
    "Scryer's ffmpeg could not be installed. The server log has the details.",
  "transcoding.settings.addWindow": "Add window",
  "transcoding.settings.allowedAlways": "Transcoding may run now.",
  "transcoding.settings.allowedUntil":
    "Transcoding may run now, until {{time}}.",
  "transcoding.settings.blockedOutsideWindow":
    "Transcoding is outside its schedule now.",
  "transcoding.settings.blockedPaused": "Transcoding is paused.",
  "transcoding.settings.blockedUntil":
    "Transcoding is outside its schedule until {{time}}.",
  "transcoding.settings.noWindows":
    "No windows: transcoding may run at any time.",
  "transcoding.settings.paused": "Pause transcoding",
  "transcoding.settings.pausedHelp":
    "Running encodes pause and queued ones wait until you turn this off.",
  "transcoding.settings.removeWindow": "Remove window",
  "transcoding.settings.saved": "Transcoding settings saved.",
  "transcoding.settings.schedule": "Schedule",
  "transcoding.settings.scheduleHelp":
    "Transcoding runs only inside these windows, in this instance's local time.",
  "transcoding.settings.windowEnd": "End",
  "transcoding.settings.windowHelp":
    "A window whose end is not after its start runs past midnight; the same start and end runs a full 24 hours from the start.",
  "transcoding.settings.windowStart": "Start",
  "transcoding.settings.windowStartFor": "Start of window {{number}}",
  "transcoding.settings.windowEndFor": "End of window {{number}}",
  "transcoding.detailsFor": "Details for {{name}}",
  "transcoding.profile.audio": "Audio",
  "transcoding.profile.audioCopied": "Audio is copied unchanged.",
  "transcoding.profile.deleteHelp":
    "The transcode profile is deleted. This cannot be undone.",
  "transcoding.profile.deleteTitle": "Delete {{name}}?",
  "transcoding.profile.empty": "No transcode profiles yet.",
  "transcoding.profile.reportedBy": "Reported by {{machines}}.",
  "transcoding.profile.noToneMappingMachine":
    "No machine has reported it can convert HDR to SDR yet; HDR sources wait until one can.",
  "transcoding.profile.new": "New profile",
  "transcoding.profile.saved": "Transcode profile saved.",
  "transcoding.profile.video": "Video",
  "transcoding.profile.videoCopied": "Video is copied unchanged.",
  "transcoding.profile.title": "Transcode profiles",
  "transcoding.profile.editTitle": "Edit transcode profile",
  "transcoding.profile.usedBy": "Used by",
  "transcoding.profile.rules": "Rules:",
  "transcoding.profile.notUsed": "Not used",
  "transcoding.profile.copiedUnchanged": "Copied unchanged",
  "transcoding.profile.customArguments": "Custom arguments",
  "transcoding.profile.qualityValue": "Quality {{value}}",
  "transcoding.profile.nothingEncoded":
    "Video and audio are both off, so this profile would change nothing. To copy a disc unchanged, choose Remux.",
  "transcoding.profile.kind.ENCODE": "Encode",
  "transcoding.profile.kind.REMUX": "Remux",
  "transcoding.profile.kindHelp.ENCODE":
    "Re-encode the video, the audio, or both.",
  "transcoding.profile.kindHelp.REMUX":
    "Copy a Blu-ray disc into one MKV file. Nothing is re-encoded, and other files are left alone.",
  "transcoding.profile.videoOffHelp": "Off copies the video unchanged.",
  "transcoding.profile.audioOffHelp": "Off copies every audio track unchanged.",
  "transcoding.profile.appliesTo": "Applies to",
  "transcoding.profile.blurayDiscs": "Blu-ray discs",
  "transcoding.profile.remuxDiscs": "Copied into one MKV",
  "transcoding.profile.otherFiles": "Every other file",
  "transcoding.profile.otherFilesLeft": "Left as it is",
  "transcoding.profile.discFirst": "First",
  "transcoding.profile.discFirstValue": "The main title is copied into one MKV",
  "transcoding.profile.discThen": "Then",
  "transcoding.profile.discThenEncode": "Encoded with the settings above",
  "transcoding.profile.discThenRemux": "Kept as copied, in its original codec",
  "transcoding.profile.discLpcm": "LPCM audio",
  "transcoding.profile.discLpcmValue": "Stored as FLAC",
  "transcoding.field.output": "Output",
  "transcoding.hardware.setByArguments": "Set by the video arguments",
  "transcoding.help.hardware":
    "Prefer GPU encodes on a GPU, and on the CPU when no GPU can take the job. Require GPU encodes only on a GPU.",
  "transcoding.expert.videoArguments": "Video arguments",
  "transcoding.expert.audioArguments": "Audio arguments",
  "transcoding.expert.commandLine": "Command line",
  "transcoding.expert.test": "Test",
  "transcoding.expert.testMachine": "Test on",
  "transcoding.expert.scryerFfmpeg": "Scryer's ffmpeg",
  "transcoding.expert.noTestMachine":
    "No machine to test on. Turn on Scryer's ffmpeg, add an SSH host or connect a worker.",
  "transcoding.expert.testPassed":
    "Passed on {{machine}}: {{frames}} frames in {{seconds}} seconds",
  "transcoding.expert.testFailed": "Failed on {{machine}}",
  "transcoding.refusal.testNothingToTest":
    "Add video or audio arguments to test.",
  "transcoding.refusal.testMachineNotFound": "That worker no longer exists.",
  "transcoding.refusal.testMachineNotConnected":
    "That worker is not connected.",
  "transcoding.refusal.testMachineTooOld":
    "That worker's version cannot run tests. Update it to test arguments.",
  "transcoding.refusal.testMachineBusy":
    "That machine is running a transcode job. Try again when it finishes.",
  "transcoding.refusal.testMachineTesting":
    "That machine is already running a test.",
  "transcoding.refusal.testConnectionLost":
    "The worker disconnected before the test finished.",
  "transcoding.refusal.testNoAnswer":
    "The worker did not report how the test ended.",
  "transcoding.refusal.testMachineUnable":
    "The worker could not run the test: its ffmpeg or scratch folder is unusable.",
  "transcoding.refusal.testTimedOut":
    "The test did not finish within its time limit.",
  "transcoding.compare.action": "Test and visually inspect",
  "transcoding.compare.title": "Compare with the source",
  "transcoding.compare.description":
    "The machine copies 30 seconds of a file's video and encodes that copy with this form's settings as they are now, saved or not. Both play here together.",
  "transcoding.compare.caveat":
    "This only works with some formats and is not guaranteed to work with all.",
  "transcoding.compare.titleField": "Title",
  "transcoding.compare.file": "File",
  "transcoding.compare.noFiles": "This title has no files.",
  "transcoding.compare.start": "Start",
  "transcoding.compare.run": "Compare",
  "transcoding.compare.running": "Copying and encoding the stretch…",
  "transcoding.compare.failed": "The comparison did not finish.",
  "transcoding.compare.source": "Source",
  "transcoding.compare.encode": "Encode",
  "transcoding.compare.halfSize": "{{half}} · {{size}}",
  "transcoding.compare.play": "Play",
  "transcoding.compare.pause": "Pause",
  "transcoding.compare.position": "Position",
  "transcoding.compare.sideBySide": "Side by side",
  "transcoding.compare.dividerMode": "Divider",
  "transcoding.compare.fullScreen": "Full screen",
  "transcoding.compare.exitFullScreen": "Exit full screen",
  "transcoding.compare.cannotPlay": "Your browser cannot play this file.",
  "transcoding.compare.loadFailed": "This file could not be loaded.",
  "transcoding.refusal.testNoVideoEncode":
    "This profile does not encode the video, so there is nothing to compare.",
  "transcoding.refusal.testSourceNotPlayable":
    "A comparison cannot show source video in {{codec}}.",
  "transcoding.refusal.testSourceDolbyVision":
    "A comparison cannot show Dolby Vision profile {{profile}}.",
  "transcoding.refusal.testStartOutOfRange":
    "The start must lie inside the file, which runs {{seconds}} seconds.",
  "transcoding.refusal.testMachineCannotEncode":
    "That machine has no encoder for this profile's video.",
  "transcoding.refusal.testSourceChanged":
    "The file changed while the machine read it.",
  "transcoding.qualityProfile.help":
    "Convert the files this quality profile brings in with a transcode profile.",
  "transcoding.qualityProfile.noProfiles":
    "No transcode profiles yet. Create one under Automation, Transcoding.",
  "transcoding.qualityProfile.noTranscode": "Do not transcode",
  "transcoding.qualityProfile.original": "Original file",
  "transcoding.original.placeholder": "Choose keep or delete",
  "transcoding.qualityProfile.profile": "Transcode profile",
  "transcoding.qualityProfile.saved": "Transcoding choice saved.",
  "transcoding.original.KEEP": "Keep the original",
  "transcoding.original.DELETE": "Delete the original",
  "transcoding.originalHelp.KEEP":
    "The original file is kept after its encode is in the library.",
  "transcoding.originalHelp.DELETE":
    "Once its encode is verified and in the library, the original file is removed, into the Recycle Bin when it is on. For a disc, the whole download is deleted for good, extras included, when Remove Completed is on for its download client. A torrent finishes seeding first.",
  "transcoding.mediaInfo.sectionSource": "Encoded from",
  "transcoding.mediaInfo.kind": "Made by",
  "transcoding.mediaInfo.kind.TRANSCODE": "Scryer transcode",
  "transcoding.mediaInfo.kind.EXTERNAL_ENCODE": "Encode made outside Scryer",
  "transcoding.queue.action": "Transcode",
  "transcoding.queue.title": "Transcode this file",
  "transcoding.queue.description":
    "Scryer encodes this file with the profile you pick and keeps the original beside the encode, unless you choose to replace it.",
  "transcoding.queue.pickProfile": "Choose a profile",
  "transcoding.queue.replace": "Replace the original",
  "transcoding.queue.replaceHelp":
    "The original is removed once the encode is in the library, following the recycle bin setting.",
  "transcoding.queue.queued": "Queued for transcoding.",
  "transcoding.queue.retried":
    "Queued again with the transcode profile as it is now.",
  "transcoding.queue.failed": "Could not queue the transcode.",
  "transcoding.mediaInfo.originalReplaced": "Original replaced",
  "transcoding.mediaInfo.originalReplacedHelp":
    "The file this encode was made from has since been upgraded, replaced or deleted.",
  "transcoding.mediaInfo.sourceFile": "Source file",
  "transcoding.mediaInfo.quality": "Quality",
  "transcoding.record.button": "Transcode info",
  "transcoding.record.title": "Transcode info",
  "transcoding.record.description": "What Scryer made this file with.",
  "transcoding.record.none": "No transcode record is kept for this file.",
  "transcoding.record.sectionProfile": "Profile settings",
  "transcoding.record.sectionChoices": "Automatic choices",
  "transcoding.record.sectionInput": "Encoder input",
  "transcoding.record.sectionTool": "Transcoder",
  "transcoding.record.profile": "Profile",
  "transcoding.record.revision": "Revision",
  "transcoding.record.videoEncoder": "Video encoder",
  "transcoding.record.rate": "Rate control",
  "transcoding.record.rate.CRF": "CRF {{value}}",
  "transcoding.record.rate.CQ": "CQ {{value}}",
  "transcoding.record.rate.QUALITY": "Quality {{value}}",
  "transcoding.record.rate.BITRATE": "{{value}} kbps",
  "transcoding.record.preset": "Speed preset",
  "transcoding.record.presetSource.PROFILE": "{{preset}}, set by the profile",
  "transcoding.record.presetSource.EFFORT_DEFAULT":
    "{{preset}}, the encoder's default for the effort",
  "transcoding.record.hdr.SDR": "Not HDR",
  "transcoding.record.hdr.KEPT": "HDR kept",
  "transcoding.record.hdr.KEPT_WITHOUT_METADATA":
    "HDR kept, without the mastering metadata",
  "transcoding.record.hdr.TONE_MAPPED": "HDR converted to SDR",
  "transcoding.record.bitDepth.SOURCE": "Same as source",
  "transcoding.record.sourceBitDepth": "Source bit depth",
  "transcoding.record.bits": "{{count}} bits",
  "transcoding.record.bits.one": "{{count}} bit",
  "transcoding.record.notices": "Not carried over",
  "transcoding.record.contentType": "Content type",
  "transcoding.record.contentType.ANIME": "Anime",
  "transcoding.record.contentType.ANIMATION": "Animation",
  "transcoding.record.contentType.ACTION": "Action",
  "transcoding.record.contentType.STANDARD": "Standard",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_FACET_ANIME":
    "In the Anime facet",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_EXTERNAL_ID":
    "Has an anime catalogue id",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_ANIME_TAG":
    "Tagged as anime",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIME":
    "Genre: anime",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ANIMATION":
    "Genre: animation",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_GENRE_ACTION":
    "Genre: action",
  "transcoding.record.contentEvidence.TRANSCODE_CONTENT_NO_SIGNAL":
    "Nothing points to another type",
  "transcoding.record.tuning": "Settings for the content type",
  "transcoding.record.tuningChange":
    "{{setting}} set to {{after}} (table {{version}})",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_EXPERT_PROFILE":
    "None: an Expert profile's settings are used as they are",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_ENCODER":
    "None: no setting is chosen by content type for this encoder",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NONE_FOR_CONTENT":
    "Content type detected; no setting changed for it",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_BY_CONTENT_OFF":
    "None: the profile does not choose settings by content type",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_NO_VIDEO_ENCODE":
    "None: the video is copied",
  "transcoding.record.tuningNone.TRANSCODE_TUNING_CONTENT_UNKNOWN":
    "None: the title's content type is not known",
  "transcoding.record.tuningSkipped": "{{setting}} left out: {{reason}}",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_NOT_SCRYER_FFMPEG":
    "the executor's ffmpeg is not Scryer's build",
  "transcoding.record.tuningSkipReason.TRANSCODE_TUNING_FIELD_NOT_READ":
    "the executor does not read this setting",
  "transcoding.record.tuningSetting.x265Tune": "x265 tune",
  "transcoding.record.tuningSetting.svtAv1VarianceBoostStrength":
    "SVT-AV1 variance boost strength",
  "transcoding.record.argumentsCutByWorker":
    "The worker shortened this command to fit the report's limit.",
  "transcoding.record.argumentsCutByScryer":
    "Scryer ran the full command; this record keeps it shortened to fit its limit.",
  "transcoding.record.origin.RUN_BY_SCRYER": "As Scryer ran them",
  "transcoding.record.origin.AWAITING_REPORT":
    "The worker has not reported the arguments it ran yet",
  "transcoding.record.notReportedYet": "Not reported yet",
  "transcoding.record.origin.NOT_REPORTED":
    "The worker reported no arguments for this run",
  "transcoding.record.notReported": "Not reported",
  "transcoding.record.origin.REPORTED_BY_WORKER": "As the worker ran them",
  "transcoding.record.commandLine": "Command line",
  "transcoding.record.noArguments": "No arguments recorded yet.",
  "transcoding.record.refused":
    "Scryer could not build the arguments ({{code}}).",
  "transcoding.record.executor": "Ran on",
  "transcoding.record.executor.SCRYER_FFMPEG": "Scryer's ffmpeg",
  "transcoding.record.executor.SSH_HOST": "SSH host",
  "transcoding.record.executor.REMOTE_WORKER": "Remote worker",
  "transcoding.record.encoderLibrary": "Encoder library",
  "transcoding.record.ffmpegVersion": "ffmpeg version",
  "transcoding.record.ffmpegRelease": "ffmpeg release",
  "transcoding.record.distribution": "ffmpeg build",
  "transcoding.record.distribution.SCRYER_MANAGED":
    "scryer-ffmpeg, managed by Scryer",
  "transcoding.record.distribution.SCRYER_FORK": "scryer-ffmpeg",
  "transcoding.record.forkReleaseTag": "scryer-ffmpeg release",
  "transcoding.record.forkLevel": "Fork level",
  "transcoding.field.audioAction": "Audio tracks",
  "transcoding.field.bitDepth": "Bit depth",
  "transcoding.field.bitratePerChannel": "Bitrate per channel",
  "transcoding.field.channels": "Channels",
  "transcoding.field.effort": "Effort",
  "transcoding.field.format": "Format",
  "transcoding.field.hardware": "Hardware",
  "transcoding.field.byContent": "Choose encoder settings by content type",
  "transcoding.field.hdr": "HDR",
  "transcoding.field.languages": "Languages",
  "transcoding.field.level": "Level",
  "transcoding.field.lossless": "Lossless audio",
  "transcoding.field.quality": "Quality",
  "transcoding.field.qualityScale": "Quality (1 to 10)",
  "transcoding.field.resolution": "Resolution",
  "transcoding.help.effort":
    "More effort makes a smaller file at the same quality, and takes longer.",
  "transcoding.help.byContent":
    "Scryer tells anime and animation from live action and adds the encoder's own tuning for that kind of picture. Quality, rate and speed stay as set.",
  "transcoding.help.qualityScale":
    "10 is the highest quality and the largest file.",
  "transcoding.help.resolution":
    "Same as source keeps the original frame size.",
  "transcoding.help.simpleVideo":
    "At Simple, Scryer picks the bit depth and effort.",
  "transcoding.help.hdr":
    "Convert to SDR turns an HDR source into SDR and drops its Dolby Vision; an SDR source is encoded as it is. H.264 is always 8-bit SDR.",
  "transcoding.level.SIMPLE": "Simple",
  "transcoding.level.INTERMEDIATE": "Intermediate",
  "transcoding.level.EXPERT": "Expert",
  "transcoding.levelHelp.SIMPLE":
    "Pick a quality preset; Scryer chooses the rest.",
  "transcoding.levelHelp.INTERMEDIATE":
    "Set the quality from 1 to 10, and choose HDR, bit depth and effort.",
  "transcoding.levelHelp.EXPERT": "Write the ffmpeg arguments yourself.",
  "transcoding.videoFormat.AV_1": "AV1",
  "transcoding.videoFormat.HEVC": "HEVC (H.265)",
  "transcoding.videoFormat.H264": "H.264",
  "transcoding.resolution.SAME_AS_SOURCE": "Same as source",
  "transcoding.resolution.P2160": "2160p (4K)",
  "transcoding.resolution.P1080": "1080p",
  "transcoding.resolution.P720": "720p",
  "transcoding.resolution.P480": "480p",
  "transcoding.qualityPreset.HIGH": "High quality",
  "transcoding.qualityPreset.BALANCED": "Balanced",
  "transcoding.qualityPreset.SMALL_FILE": "Smaller file",
  "transcoding.hdr.AUTOMATIC": "Automatic",
  "transcoding.hdr.TO_SDR": "Convert to SDR",
  "transcoding.hdr.KEEP": "Keep HDR",
  "transcoding.hdr.KEEP_DROP_DOLBY_VISION": "Keep HDR, drop Dolby Vision",
  "transcoding.bitDepth.TEN": "10-bit",
  "transcoding.bitDepth.EIGHT": "8-bit",
  "transcoding.bitDepth.SAME_AS_SOURCE": "Same as source",
  "transcoding.effort.SLOW": "Slow (smaller file)",
  "transcoding.effort.NORMAL": "Normal",
  "transcoding.effort.FAST": "Fast (larger file)",
  "transcoding.hardware.PREFER_GPU": "Prefer GPU",
  "transcoding.hardware.GPU_ONLY": "Require GPU",
  "transcoding.hardware.CPU_ONLY": "CPU only",
  "transcoding.help.audioAction.CONVERT_EVERY_TRACK":
    "Audio tracks are encoded as {{format}}.",
  "transcoding.help.audioAction.ADD_STEREO_TRACK":
    "The original audio tracks are kept, and a stereo {{format}} track is added.",
  "transcoding.expert.argumentsBlank":
    "This is switched on with no arguments. Enter its ffmpeg arguments, or switch it off.",
  "transcoding.expert.needsPermission":
    "Expert needs the {{permission}} permission.",
  "transcoding.expert.videoArgumentsHelp":
    "Name the encoder with -c:v and the filters with -vf. Other spellings, such as -vcodec or -filter:v, are refused.",
  "transcoding.expert.audioArgumentsHelp":
    "Name the encoder with -c:a and the filters with -af. Other spellings, such as -acodec or -filter:a, are refused.",
  "transcoding.profile.confirmDiscardTitle": "Discard changes to this profile?",
  "transcoding.profile.confirmDiscardDescription":
    "Your unsaved changes to this profile will be lost.",
  "transcoding.gpu.dolbyVisionRefusedAutomatic":
    "GPU encoders cannot write Dolby Vision, so with Require GPU a media file with Dolby Vision is refused.",
  "transcoding.gpu.byContentOnCpu":
    "Applies only when the encode runs on the CPU, with SVT-AV1 or x265.",
  "transcoding.gpu.eightBitOnCpu":
    "Only a CPU encode makes 8-bit output, so a source deeper than 8 bits is encoded on the CPU.",
  "transcoding.gpu.eightBitRefused":
    "Only a CPU encode makes 8-bit output, so with Require GPU a source deeper than 8 bits is refused.",
  "transcoding.gpu.dolbyVisionOnCpu":
    "GPU encoders cannot write Dolby Vision, so a media file with Dolby Vision is encoded on the CPU.",
  "transcoding.gpu.dolbyVisionRefused":
    "GPU encoders cannot write Dolby Vision, so with Require GPU a media file with Dolby Vision is refused. Keep HDR, drop Dolby Vision encodes it on a GPU.",
  "transcoding.gpu.effortNvencOnly":
    "On a GPU, only NVIDIA encoders use effort.",
  "transcoding.audioAction.CONVERT_EVERY_TRACK": "Convert every track",
  "transcoding.audioAction.ADD_STEREO_TRACK": "Add a stereo track",
  "transcoding.audioFormat.OPUS": "Opus",
  "transcoding.audioFormat.AAC": "AAC",
  "transcoding.audioChannels.STEREO": "Stereo",
  "transcoding.audioChannels.SAME_AS_SOURCE": "Same as source",
  "transcoding.audioChannels.SURROUND_51": "5.1 surround",
  "transcoding.lossless.KEEP": "Keep lossless tracks",
  "transcoding.lossless.CONVERT": "Convert lossless tracks",
  "transcoding.audioLanguages.ALL": "All languages",
  "transcoding.audioLanguages.ORIGINAL_AND_USER":
    "Original and preferred languages",
  "transcoding.refusal.audioBitrateNotOffered":
    "That audio bitrate is not offered.",
  "transcoding.refusal.expertArguments":
    "These ffmpeg arguments do not fit this profile. Check that they name the profile's encoder.",
  "transcoding.refusal.expertArgumentsNamed":
    "The arguments name {{argument}}, which is not this profile's encoder. Name the profile's encoder with -c:v.",
  "transcoding.refusal.expertText":
    "The ffmpeg arguments cannot be read. Close every quote, and do not end with a backslash.",
  "transcoding.refusal.expertTextNamed":
    "The ffmpeg arguments cannot be read at {{argument}}. Close every quote, and do not end with a backslash.",
  "transcoding.refusal.expertTooLong":
    "The ffmpeg arguments are too long. Shorten them.",
  "transcoding.refusal.expertTooLongNamed":
    "The argument starting {{argument}} is too long. Shorten it.",
  "transcoding.refusal.expertWord":
    "Remove the stray word. Every word must be an option or its value, because Scryer writes the output itself.",
  "transcoding.refusal.expertWordNamed":
    "Remove {{argument}}. Every word must be an option or its value, because Scryer writes the output itself.",
  "transcoding.refusal.expertOption":
    "Remove the option that Scryer sets itself or that reaches outside the encode.",
  "transcoding.refusal.expertOptionNamed":
    "Remove {{argument}}. Scryer sets it itself, or it reaches outside the encode.",
  "transcoding.refusal.expertNoValue":
    "An option has no value. Give it one or remove it.",
  "transcoding.refusal.expertNoValueNamed":
    "Give {{argument}} a value, or remove it.",
  "transcoding.refusal.expertSpelling":
    "Name the encoder with -c:v or -c:a, and the filters with -vf or -af.",
  "transcoding.refusal.expertSpellingNamed":
    "Write {{argument}} in the accepted form: -c:v and -vf for video, -c:a and -af for audio.",
  "transcoding.refusal.expertSpellingAs": "Write it as {{accepted}}.",
  "transcoding.refusal.expertSpellingNamedAs":
    "Write {{argument}} as {{accepted}}.",
  "transcoding.refusal.expertFilters":
    "Use one filter chain, with its filters separated by commas.",
  "transcoding.refusal.expertFiltersNamed":
    "Remove the second {{argument}}. Use one filter chain, with its filters separated by commas.",
  "transcoding.refusal.expertStreams":
    "Metadata options in the audio arguments must name audio streams, as in -metadata:s:a.",
  "transcoding.refusal.expertStreamsNamed":
    "{{argument}} must name audio streams, as in -metadata:s:a.",
  "transcoding.refusal.expertEncoder": "Name the video encoder with -c:v.",
  "transcoding.refusal.expertEncoderNamed":
    "Replace {{argument}} with an encoder. To keep the stream as it is, leave the arguments empty.",
  "transcoding.refusal.nameRequired": "Enter a name.",
  "transcoding.refusal.nameTooLong": "The name is too long.",
  "transcoding.refusal.profileInUse":
    "A quality profile uses this transcode profile. Clear that choice first.",
  "transcoding.refusal.profileNameTaken":
    "A transcode profile with this name already exists.",
  "transcoding.refusal.profileNotFound":
    "This transcode profile no longer exists.",
  "transcoding.refusal.qualityOutOfRange": "The quality must be from 1 to 10.",
  "transcoding.refusal.qualityProfileNotFound":
    "This quality profile no longer exists.",
  "transcoding.refusal.qualityProfileNotSaved":
    "Save this quality profile before choosing a transcode profile for it.",
  "transcoding.refusal.originalNotChosen":
    "Choose whether the original file is kept or deleted.",
  "transcoding.refusal.settingNotAtLevel":
    "{{field}} is not available at this level.",
  "transcoding.refusal.settingNotCarriedOut":
    "{{field}} cannot be carried out by a transcode yet. Choose another value or clear it.",
  "transcoding.refusal.sdrOnlyFormat": "H.264 is always 8-bit SDR.",
  "transcoding.refusal.settingRequired": "{{field}} is required.",
  "transcoding.refusal.settingNotForKind":
    "{{field}} does not apply to a Remux profile.",
  "transcoding.refusal.nothingToEncode":
    "This profile converts nothing. Switch on the video, the audio or both.",
  "transcoding.refusal.tooManyWindows":
    "A schedule can hold at most {{max}} windows.",
  "transcoding.refusal.unnamedSetting": "A setting",
  "transcoding.refusal.windowTimeInvalid":
    "Window {{window}} has a start or end time that is not valid.",
  "transcoding.refusal.windowWithoutDays":
    "Window {{window}} has no days selected.",
  "transcoding.refusal.workerAlreadyRevoked": "This worker is already revoked.",
  "transcoding.refusal.workerLimitReached":
    "You can register at most {{max}} workers.",
  "transcoding.refusal.workerNameReserved":
    "This name is kept for workers Scryer starts itself. Choose one with no colon, and not local.",
  "transcoding.refusal.workerStartedByScryer":
    "Scryer starts this worker itself. Change it through its SSH host or the local worker setting.",
  "transcoding.refusal.workerNameTaken":
    "A worker with this name already exists.",
  "transcoding.refusal.workerNotFound": "This worker no longer exists.",
  "transcoding.health.scratchNotWritable":
    "The scratch folder failed its write test.",
  "transcoding.health.scratchBelowFloor":
    "The scratch folder has less free space than the worker needs.",
  "transcoding.health.ffmpegMissing": "ffmpeg was not found.",
  "transcoding.health.noUsableEncoder":
    "The worker's ffmpeg offers no encoder Scryer can use.",
  "transcoding.health.hardwareOnlyWithoutHardwareEncoder":
    "The worker is set to use hardware only, but no hardware encoder passed its test.",
  "transcoding.health.clockSkew":
    "The worker's clock differs from Scryer's by more than the connection allows.",
  "transcoding.health.sourceGuardUnavailable":
    "The worker could not secure how ffmpeg reads source files, so it takes no jobs.",
  "transcoding.health.ffmpegTooOld":
    "The worker's ffmpeg {{release}} is older than {{minimum}}, the oldest release Scryer uses, so it is given no jobs.",
  "transcoding.health.ffmpegReleaseUnknown":
    "The worker's ffmpeg reports no release number. Scryer needs ffmpeg {{minimum}} or later, so it is given no jobs.",
  "transcoding.workers.title": "Workers",
  "transcoding.workers.help":
    "A worker is a machine that runs ffmpeg encodes for Scryer. Register one here, then give it its token.",
  "transcoding.workers.empty": "No workers registered.",
  "transcoding.workers.register": "Register worker",
  "transcoding.workers.registerHelp":
    "Name the worker. Scryer then shows a token to connect it, once.",
  "transcoding.workers.tokenTitle": "Token for {{name}}",
  "transcoding.workers.tokenHelp":
    "Give this token to the worker to connect it. It is shown only now, works once, and expires if it is not used.",
  "transcoding.workers.enrolmentHelp":
    "Give this enrolment string to the worker to connect it. It carries Scryer's link address, the fingerprint of its key and a token. It is shown only now, works once, and expires if it is not used.",
  "transcoding.workers.linkNotListening":
    "The worker link is not listening, so only the token is shown. Set SCRYER_TRANSCODE_LINK_BIND and SCRYER_TRANSCODE_LINK_ADDRESS and restart Scryer to issue enrolment strings.",
  "transcoding.workers.disconnected": "Not connected",
  "transcoding.workers.holdsJob": "Holds a job",
  "transcoding.workers.tokenExpires": "Token expires {{time}}",
  "transcoding.workers.lastSeen": "Last seen {{time}}",
  "transcoding.workers.busy": "Encoding",
  "transcoding.workers.idle": "Idle",
  "transcoding.workers.takesNoJobs": "Given no jobs",
  "transcoding.workers.rename": "Rename",
  "transcoding.workers.revoke": "Revoke",
  "transcoding.workers.revokeTitle": "Revoke {{name}}?",
  "transcoding.workers.revokeHelp":
    "The worker can no longer connect. It stays in this list until you remove it.",
  "transcoding.workers.removeTitle": "Remove {{name}}?",
  "transcoding.workers.removeHelp":
    "The worker leaves this list and can no longer connect.",
  "transcoding.workers.runtime": "Runs as",
  "transcoding.workers.runtime.CONTAINER": "Container",
  "transcoding.workers.runtime.NATIVE": "Native",
  "transcoding.workers.runtime.UNKNOWN": "Unknown",
  "transcoding.workers.status.REVOKED": "Revoked",
  "transcoding.workers.status.AWAITING_ENROLMENT": "Waiting to connect",
  "transcoding.workers.status.ENROLMENT_EXPIRED": "Token expired",
  "transcoding.workers.status.NEVER_CONNECTED": "Connected, not checked in yet",
  "transcoding.workers.status.SEEN": "Checked in",
  "transcoding.workers.system": "System",
  "transcoding.workers.cpu": "CPU",
  "transcoding.workers.cpuWithThreads": "{{model}} ({{threads}} threads)",
  "transcoding.workers.memory": "Memory",
  "transcoding.workers.scratch": "Scratch space",
  "transcoding.workers.scratchFreeOfTotal": "{{free}} free of {{total}}",
  "transcoding.workers.ffmpeg": "ffmpeg",
  "transcoding.workers.ffmpegNotFound": "Not found",
  "transcoding.workers.ffmpegNoRelease": "No release number",
  "transcoding.workers.ffmpegSource.BUNDLED": "Bundled with the worker",
  "transcoding.workers.ffmpegSource.OPERATOR":
    "Chosen in the worker's settings",
  "transcoding.workers.ffmpegSource.PATH": "Found on the system path",
  "transcoding.workers.ffmpegSource.JELLYFIN": "Jellyfin build",
  "transcoding.workers.ffmpegSource.UNKNOWN": "Source unknown",
  "transcoding.workers.encoders": "Encoders",
  "transcoding.workers.hardwareEncoders": "Hardware encoders",
  "transcoding.workers.standing.behind": "Update available: {{version}}",
  "transcoding.workers.standing.behindUnknown": "Update available",
  "transcoding.workers.standing.refused": "Too old to connect; update it",
  "transcoding.workers.standing.tooNew":
    "Too new for this Scryer; update Scryer",
  "transcoding.workers.standing.latestUnknown": "Latest version unknown",
  "transcoding.refusal.tooManyParkedJobs":
    "Given no jobs: this worker holds too many parked jobs. Release them so it can take jobs again.",
  "transcoding.refusal.parkedAfterFailedPasses":
    "Given no jobs: this worker failed several passes in a row on different jobs. It gets jobs again after its next check-in.",
  "transcoding.refusal.subtitleUnsupported":
    "This file has a subtitle track a transcode cannot carry: TTML, teletext or a format Scryer does not know.",
  "transcoding.notice.losesHdr10Plus":
    "The encode drops the source's HDR10+ dynamic metadata and keeps HDR10 only.",
  "transcoding.notice.losesEmbeddedCaptions":
    "The encode drops the closed captions carried inside the source's video ({{standards}}).",
  "transcoding.notice.coverNotCarried":
    "The source's cover pictures are not carried into the output.",
  "transcoding.notice.scanUndecided":
    "The analysis could not tell whether the source video is interlaced; the encode is not deinterlaced.",
  "transcoding.notice.scanUndecidedCounted":
    "Of the {{pictures}} pictures the analysis read, {{progressive}} are progressive and {{interlaced}} interlaced, so it could not tell whether the source video is interlaced; the encode is not deinterlaced.",
  "transcoding.notice.chromaSubsampledTo420":
    "The source's chroma is {{chroma}}; the encode is 4:2:0.",
  "transcoding.notice.objectAudioCopied":
    "An object audio track ({{objectAudio}}) is copied as it is instead of being converted to Opus.",
  "transcoding.notice.hdrColourIncomplete":
    "The HDR source leaves part of its colour description out ({{missing}}); the encode writes only what the source states.",
  "transcoding.notice.hdrMasteringNotWritten":
    "The encoder {{encoder}} is given no HDR mastering or light-level metadata for this source.",
  "transcoding.refusal.parkedJobNotFound":
    "The worker no longer holds this parked job.",
  "transcoding.workers.parkedBadge": "Parked jobs: {{count}}",
  "transcoding.workers.parkedJobs": "Parked jobs",
  "transcoding.workers.parkedTitle": "Parked jobs on {{name}}",
  "transcoding.workers.parkedHelp":
    "The worker set these jobs aside after failing on them the same way again and again. Release a job so it can be taken again.",
  "transcoding.workers.parkedEmpty": "This worker holds no parked jobs.",
  "transcoding.workers.parkedJob": "Job",
  "transcoding.workers.parkedJobGone": "A job that no longer exists",
  "transcoding.workers.parkedRun": "Run",
  "transcoding.workers.parkedReason": "Reason",
  "transcoding.workers.parkedStrikes": "Failures in a row",
  "transcoding.workers.parkedAt": "Parked",
  "transcoding.workers.parkedRelease": "Release",
  "transcoding.workers.parkedReleaseTitle": "Release this job?",
  "transcoding.workers.parkedReleaseHelp":
    "The job no longer counts against {{name}}, and the worker may take it again.",
  "transcoding.workers.parkedReason.panicLoop":
    "The worker panicked on it again and again.",
  "transcoding.workers.parkedReason.crashLoop":
    "The worker crashed on it again and again.",
  "transcoding.workers.parkedReason.unknown":
    "A reason this Scryer does not know.",
  "transcoding.workers.capabilities": "Capabilities",
  "transcoding.capabilities.title": "Capabilities of {{name}}",
  "transcoding.capabilities.help":
    "What this worker's ffmpeg and hardware reported at its last check-in.",
  "transcoding.capabilities.none":
    "This worker has not reported its capabilities yet.",
  "transcoding.capabilities.unavailable":
    "The worker could not read these ffmpeg listings: {{listings}}",
  "transcoding.capabilities.build": "ffmpeg build",
  "transcoding.capabilities.licence": "Licence",
  "transcoding.capabilities.compiler": "Compiler",
  "transcoding.capabilities.libraries": "Libraries",
  "transcoding.capabilities.libraryBuiltLinked":
    "built {{built}}, running {{linked}}",
  "transcoding.capabilities.configuration": "Configure flags ({{count}})",
  "transcoding.capabilities.videoEncoders": "Video encoders",
  "transcoding.capabilities.videoEncodersEmpty":
    "This ffmpeg has none of the video encoders Scryer uses.",
  "transcoding.capabilities.hardware": "Hardware",
  "transcoding.capabilities.software": "Software",
  "transcoding.capabilities.bitDepths": "Bit depths",
  "transcoding.capabilities.pixelFormats": "Pixel formats",
  "transcoding.capabilities.profiles": "Profiles",
  "transcoding.capabilities.hardwareDevices": "Device types",
  "transcoding.capabilities.gpus": "GPUs",
  "transcoding.capabilities.gpusEmpty": "No GPU found.",
  "transcoding.capabilities.driver": "Driver",
  "transcoding.capabilities.families": "Families",
  "transcoding.capabilities.encodersPassed": "Encoders that passed",
  "transcoding.capabilities.decodersPassed": "Decoders that passed",
  "transcoding.capabilities.probes": "Hardware probes",
  "transcoding.capabilities.probesEmpty": "No hardware probe ran.",
  "transcoding.capabilities.probePassed": "Passed",
  "transcoding.capabilities.probeFailed": "Failed",
  "transcoding.capabilities.probeKind.ENCODE": "Encode",
  "transcoding.capabilities.probeKind.DECODE": "Decode",
  "transcoding.capabilities.probeFailure.DEVICE_MISSING": "No device found",
  "transcoding.capabilities.probeFailure.SPAWN_FAILED":
    "ffmpeg could not start",
  "transcoding.capabilities.probeFailure.EXITED_NON_ZERO":
    "ffmpeg exited with an error",
  "transcoding.capabilities.probeFailure.TIMEOUT": "Timed out",
  "transcoding.capabilities.probeFailure.NO_OUTPUT": "ffmpeg produced nothing",
  "transcoding.capabilities.probeFailure.UNKNOWN": "Unknown reason",
  "transcoding.capabilities.hwaccels": "Hardware decode methods",
  "transcoding.capabilities.listings": "ffmpeg listings",
  "transcoding.capabilities.decoders": "Decoders ({{count}})",
  "transcoding.capabilities.encoders": "Encoders ({{count}})",
  "transcoding.capabilities.demuxers": "Demuxers ({{count}})",
  "transcoding.capabilities.muxers": "Muxers ({{count}})",
  "transcoding.capabilities.filters": "Filters ({{count}})",
  "transcoding.capabilities.bitstreamFilters": "Bitstream filters ({{count}})",
  "transcoding.capabilities.inputProtocols": "Input protocols ({{count}})",
  "transcoding.capabilities.outputProtocols": "Output protocols ({{count}})",
  "transcoding.capabilities.licence.LGPL21_OR_LATER": "LGPL 2.1 or later",
  "transcoding.capabilities.licence.LGPL3_OR_LATER": "LGPL 3 or later",
  "transcoding.capabilities.licence.GPL2_OR_LATER": "GPL 2 or later",
  "transcoding.capabilities.licence.GPL3_OR_LATER": "GPL 3 or later",
  "transcoding.capabilities.licence.NONFREE":
    "Non-free: may not be redistributed",
  "transcoding.capabilities.listing.DECODERS": "Decoders",
  "transcoding.capabilities.listing.ENCODERS": "Encoders",
  "transcoding.capabilities.listing.ENCODER_HELP": "Encoder details",
  "transcoding.capabilities.listing.HWACCELS": "Hardware decode methods",
  "transcoding.capabilities.listing.DEMUXERS": "Demuxers",
  "transcoding.capabilities.listing.MUXERS": "Muxers",
  "transcoding.capabilities.listing.FILTERS": "Filters",
  "transcoding.capabilities.listing.BITSTREAM_FILTERS": "Bitstream filters",
  "transcoding.capabilities.listing.PROTOCOLS": "Protocols",
  "transcoding.capabilities.listing.BUILD_CONF": "Build configuration",
  "transcoding.capabilities.listing.UNKNOWN": "Unknown listing",
  "transcoding.capabilities.vendor.virtio": "Virtual GPU",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_TRANSCODE_SSH_HOSTS":
    "SSH transcode hosts are reached through this proxy.",
  "error.reason.INTEGRATION_PROXY_CONFIG_USED_BY_ENABLED_TRANSCODE_SSH_HOSTS":
    "Enabled SSH transcode hosts are reached through this proxy.",
  "error.proxyUsedByTranscodeSshHostsNamed":
    "The SSH transcode host {{name}} is reached through this proxy. Pick another proxy for it, or remove it, first.",
  "error.proxyUsedByEnabledTranscodeSshHostsNamed":
    "The enabled SSH transcode host {{name}} is reached through this proxy. Turn it off or pick another proxy for it first.",
  "transcoding.refusal.mappingTooMany":
    "A worker or SSH host holds at most {{max}} storage mappings.",
  "transcoding.refusal.mappingPathRequired":
    "Mapping {{row}}, {{side}}: enter a path.",
  "transcoding.refusal.mappingPathTooLong":
    "Mapping {{row}}, {{side}}: the path is longer than {{max}} characters.",
  "transcoding.refusal.mappingPathNotAbsolute":
    "Mapping {{row}}, {{side}}: enter a full path, starting from the root of a drive or share.",
  "transcoding.refusal.mappingPathInvalid":
    "Mapping {{row}}, {{side}}: this is not a path that can be mapped.",
  "transcoding.refusal.mappingDuplicate":
    "Mapping {{row}} maps a Scryer path that another mapping already maps.",
  "transcoding.refusal.sshHostNameTaken":
    "An SSH host with this name already exists.",
  "transcoding.refusal.sshHostNotFound": "This SSH host no longer exists.",
  "transcoding.refusal.sshHostLimitReached":
    "You can add at most {{max}} SSH hosts.",
  "transcoding.refusal.sshHostProxyRequired":
    "Choose the SSH tunnel proxy to reach this host through.",
  "transcoding.refusal.sshHostProxyNotFound": "That proxy no longer exists.",
  "transcoding.refusal.sshHostProxyNotSshTunnel":
    "An SSH host is reached through an SSH tunnel proxy. Choose one.",
  "transcoding.refusal.sshHostProxyDisabled":
    "Turn the proxy on before turning this host on.",
  "transcoding.refusal.sshHostFfmpegPathInvalid":
    "Enter a program name, such as ffmpeg, or a full path of at most {{max}} characters.",
  "transcoding.refusal.sshHostScratchDirRequired":
    "Enter a folder on the host for encode output.",
  "transcoding.refusal.sshHostScratchDirInvalid":
    "The scratch folder must be a full path on the host, at most {{max}} characters.",
  "transcoding.refusal.startedWorkerLinkDown":
    "Scryer's worker link is not running, so the worker it started cannot connect.",
  "transcoding.refusal.startedWorkerRevoked":
    "This worker was revoked, so it is not started.",
  "transcoding.refusal.startedWorkerKeyMismatch":
    "The worker presented a different key from the one Scryer keeps for it.",
  "transcoding.refusal.startedWorkerProtocolMismatch":
    "The worker uses a link version this Scryer does not. Install a matching scryer-transcode-worker.",
  "transcoding.refusal.startedWorkerHandshakeFailed":
    "The worker's link handshake failed.",
  "transcoding.refusal.startedWorkerNotFound":
    "Scryer is not running this worker.",
  "transcoding.refusal.sshWorkerStreamsMissing":
    "The host started the worker without connecting its input and output.",
  "transcoding.refusal.sshWorkerNotFound":
    "The host found no worker at that path.",
  "transcoding.refusal.sshWorkerNotExecutable":
    "The worker at that path cannot run on the host: it was not found or is not executable, or it is built for another architecture.",
  "transcoding.refusal.sshWorkerUsage":
    "The worker did not accept Scryer's command line. It may be too old to run over SSH.",
  "transcoding.refusal.sshWorkerStateUnusable":
    "The worker could not use its state folder in the scratch folder.",
  "transcoding.refusal.sshWorkerScratchUnusable":
    "The worker could not use the scratch folder.",
  "transcoding.refusal.sshWorkerScratchLocked":
    "Another worker is using the scratch folder.",
  "transcoding.refusal.sshWorkerStreamNotClean":
    "Something on the host printed text before the worker started, usually a shell start-up file. Make it print nothing when there is no terminal.",
  "transcoding.refusal.sshWorkerFailed": "The worker ended with a failure.",
  "transcoding.refusal.sshHostWorkerPathRequired":
    "Enter the full path of scryer-transcode-worker on the host.",
  "transcoding.refusal.sshHostWorkerPathInvalid":
    "The worker path must be a full path on the host, at most {{max}} characters.",
  "transcoding.refusal.sshHostProxyUnusable":
    "This host's proxy is missing a setting Scryer needs to connect. Check the proxy.",
  "transcoding.refusal.sshHostKeyMismatch":
    "The host's SSH key does not match the key pinned on its proxy.",
  "transcoding.refusal.sshHostConnectFailed":
    "Scryer could not connect to the host.",
  "transcoding.refusal.sshHostAuthFailed":
    "The host did not accept the proxy's user and key.",
  "transcoding.refusal.sshHostExecRefused":
    "The host refused to run the command.",
  "transcoding.refusal.sshHostChannelClosed":
    "The host closed the command before it finished.",
  "transcoding.refusal.sshHostConnectionLost":
    "The connection to the host was lost.",
  "transcoding.refusal.sshHostScratchDirUnsafe":
    "The scratch folder must not contain % or control characters.",
  "transcoding.mappings.open": "Storage mappings",
  "transcoding.mappings.title": "Storage mappings for {{name}}",
  "transcoding.mappings.help":
    "When this machine has Scryer's media storage mounted, map each folder as Scryer sees it to the same folder as this machine sees it. Encodes then read the file there instead of sending it over the connection.",
  "transcoding.mappings.checkHelp":
    "Before using a mapped file, the machine checks that it is the same file Scryer has. If it differs or cannot be read, the file is sent over the connection instead.",
  "transcoding.mappings.empty":
    "No storage mappings. Files are sent over the connection.",
  "transcoding.mappings.add": "Add mapping",
  "transcoding.mappings.removeRow": "Remove mapping {{row}}",
  "transcoding.mappings.scryerPath": "Path in Scryer",
  "transcoding.mappings.hostPath": "Path on this machine",
  "transcoding.mappings.path": "Path",
  "transcoding.threads.open": "CPU threads",
  "transcoding.threads.openCount": "CPU threads: {{count}}",
  "transcoding.threads.title": "CPU threads for {{name}}",
  "transcoding.threads.help":
    "How many CPU threads this machine gives an encode for decoding, filters and software encoding. SVT-AV1 sets its parallelism in levels rather than threads, so with it the count is approximate.",
  "transcoding.threads.olderWorker":
    "A worker too old to read this setting runs its encodes without it.",
  "transcoding.threads.automatic":
    "Automatic: each part of the encode chooses for this machine",
  "transcoding.threads.count": "Set a number of threads",
  "transcoding.threads.countLabel": "Threads",
  "transcoding.refusal.threadsOutOfBounds":
    "Enter a thread count from 1 to {{max}}.",
  "transcoding.refusal.threadsCountMismatch":
    "Choose automatic, or enter a whole number of threads.",
  "transcoding.sshHosts.title": "SSH hosts",
  "transcoding.sshHosts.help":
    "A machine Scryer reaches through an SSH tunnel proxy to run ffmpeg. Each host runs one encode at a time, like a worker.",
  "transcoding.sshHosts.add": "Add SSH host",
  "transcoding.sshHosts.edit": "Edit SSH host",
  "transcoding.sshHosts.confirmDiscardTitle":
    "Discard changes to this SSH host?",
  "transcoding.sshHosts.confirmDiscardDescription":
    "Your unsaved changes to this SSH host will be lost.",
  "transcoding.sshHosts.empty": "No SSH hosts added.",
  "transcoding.sshHosts.noProxies":
    "An SSH host is reached through an SSH tunnel proxy, and none is set up yet.",
  "transcoding.sshHosts.openProxies": "Set up proxies",
  "transcoding.sshHosts.enabledFor": "{{name}} enabled",
  "transcoding.sshHosts.proxyRemoved": "Proxy removed",
  "transcoding.sshHosts.proxyMissingHelp":
    "The proxy this host used no longer exists. Edit the host and choose another.",
  "transcoding.sshHosts.proxyOffHelp":
    "This host's proxy is turned off, so the host is not used.",
  "transcoding.sshHosts.dialogHelp":
    "Scryer connects with the proxy's own user, key and pinned host key.",
  "transcoding.sshHosts.proxy": "SSH tunnel proxy",
  "transcoding.sshHosts.proxyPlaceholder": "Choose a proxy",
  "transcoding.sshHosts.proxyOffOption": "{{name}} (off)",
  "transcoding.sshHosts.proxyHelp": "Only SSH tunnel proxies are listed.",
  "transcoding.sshHosts.ffmpegPath": "ffmpeg path",
  "transcoding.sshHosts.ffmpegPathHelp":
    "A program name on the host's PATH, or a full path. Leave empty for ffmpeg.",
  "transcoding.sshHosts.workerPath": "Worker path",
  "transcoding.sshHosts.workerPathHelp":
    "The full path to the scryer-transcode-worker executable on the host, such as /usr/local/bin/scryer-transcode-worker.",
  "transcoding.sshHosts.scratchDir": "Scratch folder",
  "transcoding.sshHosts.scratchDirHelp":
    "A folder on the host where encodes write their output.",
  "transcoding.sshHosts.workerNotStarted": "Not started yet",
  "transcoding.sshHosts.workerStartingAgainAt": "Starting again at {{time}}.",
  "transcoding.sshHosts.resetWorkerKey": "Reset worker key",
  "transcoding.sshHosts.resetWorkerKeyTitle":
    "Reset the worker key for {{name}}?",
  "transcoding.sshHosts.resetWorkerKeyHelp":
    "Scryer forgets the key this host's worker presented and keeps the one it presents at its next start. Do this after the worker's state folder was lost or the host was rebuilt. Its connection ends, and a running job goes back to the queue.",
  "transcoding.sshHosts.resetWorkerKeyDone": "The worker key was reset.",
  "transcoding.sshHosts.removeTitle": "Remove {{name}}?",
  "transcoding.sshHosts.removeHelp":
    "The host and its storage mappings leave this list. Nothing on the host is changed.",
  "titleArtwork.rowLabel": "Artwork",
  "titleArtwork.poster": "Poster",
  "titleArtwork.background": "Background",
  "titleArtwork.automatic": "Automatic",
  "titleArtwork.chosenByYou": "Chosen by you",
  "titleArtwork.change": "Change",
  "titleArtwork.changeArtwork": "Change artwork",
  "titleArtwork.dialogTitle": "Choose artwork",
  "titleArtwork.useAutomatic": "Use automatic",
  "titleArtwork.usePoster": "Use this poster",
  "titleArtwork.useBackground": "Use this background",
  "titleArtwork.noText": "No text",
  "titleArtwork.unavailable": "Unavailable",
  "titleArtwork.noLongerListed": "No longer listed",
  "titleArtwork.resolution": "{{width}}×{{height}}",
  "titleArtwork.empty": "No artwork available",
  "titleArtwork.loadFailed": "Could not load the artwork.",
  "titleArtwork.saveFailed": "Could not change the artwork.",
  "titleArtwork.languageFilter": "Filter by language",
  "titleArtwork.optionLabel": "{{source}} artwork, {{language}}",
  "titleArtwork.optionLabelWithSize":
    "{{source}} artwork, {{language}}, {{width}}×{{height}}",
  "titleArtwork.refusal.notFound":
    "That artwork is no longer stored for this title. The list has been reloaded; pick again.",
  "titleArtwork.refusal.unavailable":
    "The image host no longer serves that artwork. Pick another one.",
  "titleArtwork.refusal.fetchFailed":
    "That artwork could not be fetched right now. Nothing was changed; try again shortly.",
  "wanted.tabSubtitles": "Subtitles",
  "subtitleMissing.noItems": "No monitored files are missing a wanted subtitle.",
  "subtitleMissing.loadFailed": "Could not load the files missing subtitles.",
  "subtitleMissing.totalCount": "Files missing subtitles: {{count}}",
  "subtitleMissing.searchSelected": "Search selected ({{count}})",
  "subtitleMissing.searchAll": "Search all",
  "subtitleMissing.searchAllHint": "Searches the first 1000 files of this list in the background.",
  "subtitleMissing.selectPage": "Select every file on this page",
  "subtitleMissing.selectFile": "Select {{name}}",
  "subtitleMissing.columnFile": "File",
  "subtitleMissing.columnMissing": "Missing languages",
  "subtitleMissing.stateSearchDue": "Search due",
  "subtitleMissing.stateNothingFound": "Nothing found yet; searches again {{time}}",
  "subtitleMissing.selectionInvalid": "Select between one and 1000 files from this list.",
  "subtitleMissing.alreadyRunning": "A subtitle search batch is already running.",
  "subtitle.titleProfileHeading": "Subtitle profile",
  "subtitle.titleProfileHelp": "The subtitle languages searched for this title.",
  "subtitle.titleProfileFromLibrary": "Library's profile",
  "subtitle.titleProfileFromLibraryNamed": "Library's profile ({{name}})",
  "subtitle.titleProfileSaveFailed": "Could not change the subtitle profile.",
  "error.reason.SUBTITLES_MISSING_CURSOR_INVALID": "This list is out of date. Reload it.",
  "settings.sub.upgradeEnabled": "Upgrade subtitles that are not a full match",
  "settings.sub.upgradeEnabledHelp": "Every 12 hours, searches again for a subtitle Scryer chose below a full match and replaces it only with a clearly better one. The old file goes to the recycle bin; with the bin off nothing is replaced. Subtitles you picked, imported or edited are never touched.",
  "settings.sub.upgradeWindowDays": "Search for upgrades for (days)",
  "settings.recycleBinReasonSubtitleUpgrade": "Subtitle upgrade",
  "error.reason.SETTINGS_SUBTITLE_UPGRADE_WINDOW_OUT_OF_RANGE": "The subtitle upgrade window must be between 1 and 30 days.",
  "subtitle.tools.upload": "Upload subtitle",
  "subtitle.tools.uploadHint": "The subtitle is saved beside the video under Scryer's subtitle name. An existing subtitle is never replaced.",
  "subtitle.tools.file": "Subtitle file",
  "subtitle.tools.language": "Language code",
  "subtitle.tools.uploaded": "Subtitle uploaded.",
  "subtitle.tools.open": "Subtitle tools",
  "subtitle.tools.view": "View",
  "subtitle.tools.shift": "Shift",
  "subtitle.tools.resync": "Re-sync",
  "subtitle.tools.offsetMs": "Offset in milliseconds",
  "subtitle.tools.previewOnly": "Previews only. The file on disk is not changed.",
  "subtitle.tools.runPreview": "Preview",
  "subtitle.tools.truncated": "Only the start of the subtitle is shown.",
  "subtitle.tools.shiftedCues": "Cues moved: {{count}}",
  "subtitle.tools.audioTrack": "Audio track",
  "subtitle.tools.defaultAudio": "Default audio track",
  "subtitle.tools.reference": "Reference subtitle",
  "subtitle.tools.noReference": "None",
  "subtitle.tools.embeddedTrack": "Embedded track {{number}}",
  "subtitle.tools.aligned": "Aligned with an offset of {{offset}} ms.",
  "subtitle.tools.skip.alreadyInSync": "The subtitle is already in sync.",
  "subtitle.tools.skip.offsetTooLarge": "The offset found is larger than the allowed maximum.",
  "subtitle.tools.skip.audioUnreadable": "The audio track could not be read.",
  "subtitle.tools.skip.formatUnsupported": "The sync engine cannot read this subtitle format.",
  "subtitle.tools.skip.pluginMissing": "The subtitle sync plugin is not installed or is too old.",
  "subtitle.tools.skip.noMatch": "No reliable alignment was found.",
  "error.reason.SUBTITLES_SUBTITLE_NOT_FOUND": "The subtitle could not be found.",
  "error.reason.SUBTITLES_UPLOAD_EMPTY": "The uploaded file is empty.",
  "error.reason.SUBTITLES_UPLOAD_UNREADABLE": "The uploaded file could not be read.",
  "error.reason.SUBTITLES_UPLOAD_TOO_LARGE": "The subtitle is larger than 8 MiB.",
  "error.reason.SUBTITLES_UPLOAD_FORMAT_UNSUPPORTED": "Upload an SRT, ASS, SSA or WebVTT subtitle.",
  "error.reason.SUBTITLES_UPLOAD_DESTINATION_TAKEN": "A subtitle with this language and these flags already exists for this file.",
  "error.reason.SUBTITLES_TIMING_FORMAT_UNSUPPORTED": "Only SRT, WebVTT, ASS and SSA subtitles can be shifted.",
  "error.reason.SUBTITLES_SHIFT_OUT_OF_RANGE": "The shift must be at most ten hours either way.",
  "error.reason.SUBTITLES_RESYNC_REFERENCE_INVALID": "That reference cannot be used for this subtitle.",
  "error.reason.SUBTITLES_RESYNC_AUDIO_TRACK_INVALID": "Choose an audio track that has a language.",
  "error.reason.SUBTITLES_SYNC_PLUGIN_UNAVAILABLE": "Install the subtitle sync plugin to re-sync subtitles.",
  "error.reason.SUBTITLES_RESYNC_EMBEDDED_READ_LIMIT": "The embedded track runs past the part of the video a re-sync reads. Choose an audio track or an external subtitle instead.",
  "error.reason.SUBTITLES_UPLOAD_NOT_RECORDED": "The subtitle could not be saved. Try again.",
  "subtitle.tools.apply": "Apply",
  "subtitle.tools.applyConfirm": "The current subtitle file goes to the recycle bin and this version takes its place under the same name.",
  "subtitle.tools.applied": "Subtitle changed. The old file is in the recycle bin.",
  "settings.recycleBinReasonSubtitleAdjusted": "Subtitle shift or re-sync",
  "error.reason.SUBTITLES_APPLY_BUSY": "Another subtitle task is working on this file. Try again shortly.",
  "error.reason.SUBTITLES_APPLY_RECYCLE_BIN_UNAVAILABLE": "The recycle bin is off or cannot take files, so the old subtitle cannot be kept. Nothing was changed.",
  "error.reason.SUBTITLES_APPLY_FILE_CHANGED": "The subtitle file changed while the change was applied. Nothing was replaced; preview again.",
  "error.reason.SUBTITLES_APPLY_UNCHANGED": "This would leave the subtitle exactly as it is.",
  "error.reason.SUBTITLES_APPLY_RESYNC_NOT_ALIGNED": "The sync engine found no new timing, so there is nothing to apply.",
  "error.reason.SUBTITLES_APPLY_PREVIEW_CHANGED": "The result is no longer what was previewed. Preview it again before applying.",
};

export default en;
