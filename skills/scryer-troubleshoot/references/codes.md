# Codes to branch on

Branch on these codes. Never decide anything from an error sentence or log
message; use those only as context for the operator.

## GraphQL errors

Every GraphQL error has `extensions.code`; many also carry
`extensions.reason`, a stable area code. Common `code` values:
`VALIDATION_ERROR`, `NOT_FOUND`, `UNAUTHORIZED`, `TEMPORARY_UNAVAILABLE`
(may carry `retryAfterSeconds`), `PLUGIN_FAILED`, `MFA_STEP_UP_REQUIRED`,
`REAUTHENTICATION_REQUIRED`, `PASSWORD_CHANGE_REQUIRED`,
`LOCATION_PLAN_REFUSED`, `PUBLIC_URL_REJECTED`, `DOWNLOAD_SUBMIT_UNAVAILABLE`.

`UNAUTHORIZED` on a read query usually = key's user lacks a permission.
Diagnostics, indexers, download clients and service logs need **Manage
system settings**; quality, routing and delay settings need **Manage catalog
settings**.

## Release decision codes (`decisionCode`, `summary.release_decisions.by_code`)

A release decision's `decision` and a pending release's `lastDecision` give the
same code as an enum, in capitals; null for a code outside the enum.

Format: code: meaning → usual next look.

- `eligible`: automatic search would grab it → if nothing grabbed: download
  client, queue
- `parse_ambiguous`, `parse_unparseable`: release name could not be read
  reliably → likely naming issue; candidate for `scryer-report-bug` with the
  release name
- `numbering_pack_unresolved`: pack's episode range could not be mapped →
  anime or absolute numbering
- `title_mismatch`: release title does not match the title → correct match?
  alias?
- `episode_mismatch`: numbering does not match the wanted episode →
  numbering scheme
- `episode_not_monitored`: covers an episode the library does not monitor →
  monitoring
- `acquisition_paused`: acquisition paused for covered content → title or
  library pause
- `acquisition_state_unavailable`: state check failed; transient → retry
  later
- `category_mismatch`: indexer category contradicts the title (movie vs
  series) → indexer categories
- `ambiguous_identity`: title name ambiguous, no year or id disambiguates
- `title_year_mismatch`: year more than a year off
- `episodic_release_for_movie`: pack or episode release for a movie
- `pack_for_single_episode`: automatic single-episode search skips packs →
  expected; `minMissingEpisodesForPack` 1 lets one missing episode take a
  pack
- `anime_numbering_ambiguous`: several equally good episode readings
- `quality_blocked`: quality profile blocked it → quality profile items,
  blocked codecs or sources
- `negative_score`: historical rows only; no longer emitted
- `upgrade_rejected`: upgrade policy rejected it → `allowUpgrades`,
  `minUpgradeScoreDelta`
- `cutoff_reached`: existing file meets the cutoff → expected
- `proper_for_old_file`: existing file too old to replace with a PROPER →
  expected
- `already_active`: same release already in the queue → queue
- `queued_better_or_equal`: better or equal release downloading → queue
- `queued_item_blocks_upgrade`: a better release waits until the worse one
  still in the client queue finishes or is removed → queue; expected
- `held_for_other_profile`: the same release is already held for another
  quality profile of the title, so it is not fetched twice → expected
- `db_blocklisted`: blocklisted after an earlier failure → title history
  `BLOCKLISTED`
- `pending_delay`: eligible but held by a delay profile → pending releases,
  delay profiles
- `minimum_age`: under the usenet minimum age → delay profile
  `minAgeMinutes`
- `release_age_unknown`: indexer gave no publish time and an age gate
  applies → indexer; health check `ReleaseAgeUnknown`
- `protocol_disabled`: delay profile disables this protocol → delay profile
  enableUsenet/enableTorrent
- `download_client_unavailable`: no usable client for the protocol →
  download clients. The release is retried after a wait that grows from 15
  minutes to 6 hours
- `download_source_gone`: the indexer no longer serves the download (404 or
  410); the pending release was retired, nothing blocklisted → expected
- `repack_group_mismatch`: repack from a different group than the file →
  expected
- `minimum_seeders`: too few seeders for the seeding profile → seeding
  profile
- `movie_availability_blocked`: movie has not reached its availability
  setting → media settings
- `pack_below_missing_threshold`: pack does not cover enough missing
  episodes → expected; multi-season packs follow
  `minMissingPercentForSeriesPack`
- `subtitles_only`: subtitles, no video → expected

Stored rows can also show `manual_override`, `initial` and `upgrade`: how a
grab was decided, not a refusal.

## Queue and import

`displayState`: QUEUED, DOWNLOADING, PAUSED, POST_PROCESSING, COMPLETED,
IMPORTED_SEEDING, FAILED, WARNING, IMPORTING, IMPORT_PENDING, IMPORT_BLOCKED,
IMPORT_FAILED, IGNORED, REMOVING, REMOVE_FAILED.

`trackedState`: MISSING, DOWNLOADING, IMPORT_PENDING, IMPORTING, IMPORTED,
IMPORTED_SEEDING, IMPORT_BLOCKED, FAILED_PENDING, FAILED, IGNORED.

`attentionReasonCode`: `IMPORT_<importErrorCode>`, `IMPORT_FAILED`, or
`download_password_retry`. A download blocked for manual reconciliation
(`trackedState` IMPORT_BLOCKED) carries the import's refusal instead:

- `IMPORT_DESTINATION_IS_SOURCE`: existing destination is the source's own
  file, and Scryer could not record that the client must keep its data.
- `IMPORT_DESTINATION_ALIAS_UNKNOWN`: Scryer could not tell whether it is,
  either for an archive import that holds its sources, or because the source
  it set aside to find out could not be put back at its name; the `keptPath`
  fact then names where the source is.
- `IMPORT_RETRY_LIMIT_REACHED`: six automatic import passes in a row made no
  progress, so retries stopped. Waits on an in-progress, changed or
  unavailable source, a full disk and denied permissions never count. A
  manual import whose source cleanup failed six times carries the same code.
  Operator fixes the cause, then retries the import from the queue item.
- `IMPORT_DOWNLOAD_NO_LONGER_TRACKED`: an automatic import sat unfinished for
  longer than the history retention and Scryer no longer tracks its download,
  so housekeeping marked it failed. The same code ends an unfinished import
  whose download was ignored, removed or replaced, once a later grab of the
  same client job, such as a torrent, has finished downloading and its own
  import is queued. No file was touched and
  nothing was searched again. It leaves the history after one more retention
  period.
- `IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED`: the same client job was grabbed
  more than once and the import of another grab is not finished. The queue
  item stays IMPORT_PENDING and checks again every 30 seconds, without
  counting toward the retry limit, and imports on its own once the other
  import ends. Operator looks at the other import if the wait does not end.
- `IMPORT_UPGRADE_PREPARATION_FAILED`: preparing an upgrade failed, so the
  existing library file was kept and nothing was placed.
- `IMPORT_DESTINATION_OTHER_QUALITY_PROFILE`: the import's destination path
  is already catalogued for another quality profile of the title, so the
  download is held for manual import.
- `IMPORT_INCUMBENT_OTHER_QUALITY_PROFILE`: the library file an upgrade would
  replace is kept for another quality profile of the title, so it was left in
  place.
- `IMPORT_QUALITY_PROFILE_NOT_ON_TITLE`: the download was grabbed for a
  quality profile the title no longer has, or has switched off, so it is held
  for manual import. Operator picks the quality profile in the manual import.
- `IMPORT_REPORTED_SOURCE_IS_LIBRARY_FILE`: the path the download client
  reported holds a file the library already has for another title. Nothing was
  imported and the file was left where it is. Operator checks the client's
  completed path and its remote path mapping, then retries the import.
- `IMPORT_REPORTED_SOURCE_IN_RECYCLE_FOLDER`: the path the download client
  reported lies in a recycle folder. Nothing was imported and the file was
  left where it is. Operator checks the client's completed path and the
  recycle folder setting, then retries the import.
- `IMPORT_ARCHIVE_SOURCE_ON_NETWORK_SHARE`: the download holds archives and
  lies on a network share added in Scryer, where they cannot be extracted.
  Nothing was changed. Operator has the download client extract them or
  finish the download in a local folder, then retries the import.
- `IMPORT_DESTINATION_PARENT_CHANGED`: the destination folder stopped
  resolving to the folder the import approved while the file was placed, so
  the placed file was not catalogued and the import is retried.
- `IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE`: a file's number resolved to
  one episode, but its name carries the title of exactly one other episode of
  the series and not that episode's own, so it was not imported by number.
  Operator assigns the correct episode in the manual import.
- `IMPORT_DISC_*`: a movie download that is a Blu-ray disc folder is not
  imported directly. `IMPORT_DISC_REMUX_QUEUED`: the film is clear and the
  title's quality profile names a transcode profile, so a transcode job is
  copying the film into one Matroska file; the import places that file when
  the job ends. `IMPORT_DISC_REMUX_ENDED`: that job failed, was refused or was
  cancelled before the file was made, and the transcode job keeps how it ended
  and its reason code. The disc download is kept and nothing is blocklisted. Operator reads the transcode job's reason, then
  runs the import again or picks the title in manual import, which queues a
  new job. Every other code holds the download for manual import and says
  why the disc could not be copied as one film.
  `IMPORT_DISC_NO_REMUX_POLICY`: the film is clear, but the title's quality
  profile names no transcode profile. `IMPORT_DISC_TRANSCODING_DISABLED`: the
  server's host set `SCRYER_DISABLE_TRANSCODING`, so no copy can be made; the
  disc is not read and the download and its files are kept. A copy queued
  before the restart keeps its download held and waits. `IMPORT_DISC_SEAM_UNALIGNED`: a part of
  the film cannot be copied as one byte range of its clip.
  `IMPORT_DISC_LAYOUT_TOO_LARGE`: the film has more parts than one copy job
  carries. `IMPORT_DISC_DOLBY_VISION_NEEDS_REMUX`: the film has Dolby Vision
  and the transcode profile would lose it: it converts only the audio, or it
  keeps HDR and Dolby Vision but encodes with settings no Dolby Vision encoder
  meets (a format other than AV1, GPU only, or 8 bits) or scales the picture
  below 2160p, or it is an Expert profile whose video arguments encode the
  video. Operator picks a profile that encodes 10-bit AV1 with SVT-AV1 or
  libaom at the source's size, a Remux profile, or one set to keep HDR and
  drop Dolby Vision.
  `IMPORT_DISC_DOLBY_VISION_UNCLEAR`: the film has Dolby Vision, but its
  enhancement layer is not one stream on the same packet id in every clip
  the film plays. `MEDIA_REQUESTED_DISC_TITLE_DOES_NOT_EXIST`: the title picked in
  manual import is not on the disc.
  `IMPORT_DISC_TITLE_UNCLEAR`: no title, too many titles, several titles of
  similar length, or more than one disc in the download could be the film. A
  long title that holds on a still or cannot be read counts as a possible film
  here; one that repeats a single clip does not. So does a DVD title whose
  play order the disc does not give, whatever the movie's runtime; the hold's
  `discTitle` fact names it.
  `IMPORT_DISC_STREAMS_UNCLEAR`: the
  film's tracks differ between the clips it plays, or one cannot be carried
  over. `IMPORT_DISC_SCRAMBLED`: the disc is still copy-protected.
  `IMPORT_DISC_NAVIGATION_INCOMPLETE`: the index, a playlist or a clip the
  film plays is missing or unreadable. `IMPORT_DISC_MULTI_ANGLE`: the film has several camera angles.
  `IMPORT_DISC_BDJ_UNRESOLVED`: the disc starts its titles from Java
  programs. `IMPORT_DISC_STILL_OR_INTERACTIVE`: the long titles hold on a
  still or wait for input. `IMPORT_DISC_FORMAT_UNSUPPORTED`: the disc is an
  HD DVD, not a Blu-ray or a DVD. Nothing in the download is moved or removed.
  For a Blu-ray or DVD folder, manual import lists the titles long enough to be the
  film, longest first, with the hold code and the one Scryer would choose
  marked, so the operator picks the film there. The picked title is copied by
  a transcode job exactly as a clear film is, and the same profile codes
  apply. A title chosen for a file that is neither an ISO image nor a file of
  a Blu-ray or DVD folder is refused with `MEDIA_DISC_SELECTION_REQUIRES_DISC`.
  One import copies one title at a time: while a copy of the download is
  queued or runs, opening Manual Import for it or queueing another pick is
  refused with `IMPORT_DISC_OTHER_TITLE_QUEUED`, and nothing is queued.
  Operator waits for that copy to end, or cancels its transcode job, then
  picks again; a copy that failed or was cancelled takes a new pick. Once a
  copy placed its file, every later pick of the download is refused with
  `IMPORT_DISC_TITLE_ALREADY_PLACED`: the placed file stays as it is.
  When that copy ends without its file, the import reads
  `IMPORT_DISC_REMUX_ENDED`; when it places it, the import is imported.
  While a copy is queued or runs the download row reads as importing and
  asks for no attention. A copy whose title
  this download already placed is not placed again: the import is imported
  and the row carries `IMPORT_INCUMBENT_PLACED_BY_THIS_DOWNLOAD`, with the
  library file kept. Once a disc import queues a copy, Scryer holds the
  disc download: cleanup and seeding-goal stops leave it alone, and releasing
  the import's hold is refused with `WORKFLOW_DISC_DOWNLOAD_KEPT`. The hold
  ends only when the copied movie is in the library and the quality profile's
  "Original file" is Delete, both when the copy was queued and when it was
  placed. The download is then treated as any imported one: "Remove
  completed" on its client decides, a torrent first meets its seeding goal,
  and the whole download goes, extras included, without the recycle bin.
  Otherwise the download stays until operator takes it off the queue by hand.
- `TRANSCODE_DISABLED_BY_ENVIRONMENT`: the server's host set
  `SCRYER_DISABLE_TRANSCODING` to a value other than `false`, `0`, `no`,
  `n`, `off` or empty. Starting, resuming or setting up transcoding is refused,
  and so are a disc pick in manual import, starting the read of an
  optical disc import (`startOpticalImport`) and making an optical disc
  preview (`requestOpticalPreview`); reads, pause, cancel and removals
  still work. Open jobs stay as they are and continue after the host unsets
  the variable and restarts Scryer. No setting in Scryer turns it back on.
  `instanceFeatures.transcodingDisabledByEnvironment` reads it, and the
  bundle's `scryer_variables` shows its value.
- `TRANSCODE_JOB_OUTPUT_TRACK_MISMATCH`: a transcode's joined file failed a
  check against its source, so the job failed, nothing was placed and the
  original is untouched. The job's `reasonFacts` (and its run's
  `outcomeFacts`) give `check`, `stream` (the source stream, when one track
  differs), `sourceValue` and `outputValue`. `check` is `tracks` (track
  counts), `start` or `end` (milliseconds from each file's earliest track
  start), `packets` (a video track with no frames; `outputValue` is its
  frame count), `segments` (the first missing segment number and the
  segments joined), `content` (a copied track's packets differ from the
  source: milliseconds of the first differing source packet and of the
  output packet in its place, empty when there is none) or `turn` (the
  video lost or changed the source's display rotation: degrees, or `none`).
  Usually a defect, not a setting: candidate for `scryer-report-bug` with
  the facts.
- `TRANSCODE_JOB_ASSEMBLY_FAILED`, `TRANSCODE_JOB_DISC_SEAM_CHECK_FAILED`,
  `TRANSCODE_JOB_DISC_APPEND_FAILED`,
  `TRANSCODE_JOB_DISC_DOLBY_VISION_NOT_CARRIED`: joining the pieces failed;
  the `joinReason` fact holds the join's own `TRANSCODE_JOIN_*` code when it
  gave one. `TRANSCODE_JOIN_SEGMENT_TURN_MISMATCH`: an encoded video segment
  states another display rotation than the source's.
- `MEDIA_PROBE_CONTAINER_TRUNCATED`: a file is shorter than its container
  declares, so the import is held for review. `attentionDeclaredExtent`
  gives `structure`, `declaredEnd`, `fileLength` and `missingBytes`. In a
  pack, the row keeps this code while the other files import. Usually an
  incomplete download or a cut-off copy: operator replaces the file or
  fetches the release again. A manual import of the file imports it as it
  is; that file's result carries the same code and extent as a warning.

Nothing was removed in any of these cases. Destination is the source's own file and
that is recorded: import completes on that file, client entry later removed
without its data. Scryer could not tell, for an import holding no sources:
import fails and retries automatically; download shows the failure and its
retry time, not a block. After a client refresh or restart the block keeps
its code and sentence; a kept path is named only in the sentence.
`passwordFailureCode`: ARCHIVE_PASSWORD_REQUIRED,
ARCHIVE_PASSWORD_OR_CORRUPTION.

DOWNLOAD_FAILURE_STALLED: a torrent Scryer grabbed made no download progress
for the configured hours, so Scryer marked it FAILED, blocklisted the release
and searched again (an operator's own grab is only recorded). Happens only
while stalled torrent recovery is on: Settings → Acquisition, off by default.
With the download client set to remove failed downloads, a torrent that never
finished is removed with its partial data; otherwise nothing is removed. One
that has all its data by now waits for its seeding goal like any finished
torrent.

DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT: a stalled torrent that never finished stays
in the download client with its data, even when that client is set to remove
failed downloads, because its seeding profile never removes or the client
reports it as private. Scryer is done with it; the user removes it in the client
if they no longer want it.

`importErrorCode` → likely cause:

- FILE_NOT_FOUND: Scryer cannot see the client's output path: remote path
  mapping, container volume, or a network share Weaver sends downloads to that
  is not added in Scryer
- PERMISSION_DENIED: file ownership or mount permissions
- DISK_FULL: target filesystem full
- IO_FAILED: filesystem or network share error
- EPISODE_NOT_FOUND, EPISODE_LOOKUP_FAILED: metadata lacks the episode yet
- POLICY_MISMATCH: file does not match the profile or rules
- SOURCE_JOB_FAILED: client reported failure
- SCENE_SUBTITLE_PENDING: waiting for a subtitle file
- UNKNOWN: read the log lines around the import

`attentionSourceFault` on a queue item, `sourceFault` in import history,
`importSourceFault` in title history: why Scryer could not read the finished
download. Null for any other failure.

- IMPORT_SOURCE_MISSING: nothing is at the location the client reported
- IMPORT_SOURCE_ACCESS_DENIED: reading was refused by permissions
- IMPORT_SOURCE_SHARE_NOT_CONNECTED: the network share is not connected
- IMPORT_SOURCE_HOST_UNREACHABLE: no answer from the share's server
- IMPORT_SOURCE_CONNECTION_REFUSED: the server refused the connection
- IMPORT_SOURCE_TIMED_OUT: the read timed out
- IMPORT_SOURCE_CONNECTION_LOST: the connection dropped during the read
- IMPORT_SOURCE_SIGN_IN_REFUSED: the server refused the saved account
- IMPORT_SOURCE_SHARE_NOT_FOUND: the server has no share with that name
- IMPORT_SOURCE_FOLDER_SHARED: the download is in a folder that other
  downloads may share, and the client gives no list of its files; the
  operator can pick the files in manual import
- IMPORT_SOURCE_FILES_NOT_REPORTED: the client has not said yet which files
  belong to the download; the operator can pick them in manual import
- IMPORT_SOURCE_UNREADABLE: any other read failure; the message has the detail

ACCESS_DENIED, SIGN_IN_REFUSED, SHARE_NOT_FOUND and FOLDER_SHARED stop the
automatic retries: the item is import-blocked until the operator retries the import
from the queue item. The others keep retrying.

`IMPORT_PAYLOAD_SHARE_LOCATION_UNRESOLVED`: the network share folder a
download was imported from no longer leads to the saved location, so cleanup
kept the download's files. `IMPORT_PAYLOAD_DIRECTORY_OWNERSHIP_UNVERIFIED`:
cleanup could not tell that the folder belongs to that download alone.

Import `decision`: IMPORTED, REJECTED, SKIPPED, CONFLICT, UNMATCHED, FAILED.
`skipReason`: ALREADY_IMPORTED, DUPLICATE_FILE, POST_DOWNLOAD_RULE_BLOCKED,
POLICY_MISMATCH, UNRESOLVED_IDENTITY, UNPARSEABLE_EPISODE, NO_VIDEO_FILES,
UNWANTED_EXECUTABLES, DOWNLOAD_IN_PROGRESS, SOURCE_CHANGED,
SOURCE_UNAVAILABLE, SCENE_SUBTITLE_PENDING, DISK_FULL, PERMISSION_DENIED,
PASSWORD_REQUIRED, ARCHIVE_EXTRACTION_PLUGIN_REQUIRED,
ARCHIVE_EXTRACTION_TIMED_OUT, ARCHIVE_EXTRACTION_BLOCKED, TITLE_FOLDER_CONFLICT.

`ARCHIVE_EXTRACTION_BLOCKED` as a skip also covers an extraction held for a
cause on Scryer's side; the import error code tells them apart:
ARCHIVE_EXTRACTION_BLOCKED (the archive failed three times),
ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED (clear the extraction folder) or
ARCHIVE_EXTRACTION_HELD (blocked before the cause was recorded). Each waits
for the operator to retry the import; only the first fails a torrent.

HTTP downloads (such as TorBox): HTTP_RELEASE_DISK_FULL means the download
folder's disk filled while a file was being written, and that file failed.
Operator frees space on that disk.

Weaver: ACQUISITION_WEAVER_VERSION_UNSUPPORTED refuses a torrent on a Weaver
older than 0.17.6, or one whose version cannot be read; facts
`requiredVersion` and `reportedVersion`. NZBs work on any Weaver version.
Operator upgrades Weaver, or another torrent client takes the grab.

Weaver connection (`weaverLink(clientId).problem.reason`, also a health
check reason): WEAVER_LINK_ENDED (removed at Weaver, or unused too long),
WEAVER_LINK_CLIENT_REJECTED (Weaver no longer knows Scryer),
WEAVER_LINK_ADDRESS_CHANGED (the client's address names another Weaver).
Scryer does not fall back to a saved API key. Operator connects again on the
client's form, or disconnects there to use the API key.
WEAVER_LINK_ACCESS_INSUFFICIENT: an older Weaver does not let a connected app
do this (such as list categories); the connection itself still works.
Operator updates Weaver.

## Indexer errors

`classification` groups (values → likely cause):

- key or account: NEWZNAB_INVALID_API_KEY, NEWZNAB_ACCOUNT_SUSPENDED,
  NEWZNAB_INSUFFICIENT_PRIVILEGES, NEWZNAB_API_DISABLED, HTTP_UNAUTHORIZED,
  HTTP_FORBIDDEN → wrong or expired key, account state; operator checks with
  the indexer
- limits: NEWZNAB_REQUEST_LIMIT_REACHED, NEWZNAB_DOWNLOAD_LIMIT_REACHED,
  HTTP_RATE_LIMITED → daily quota or rate; lower `maxQueriesPerMinute` or wait
- request shape: NEWZNAB_MISSING_PARAMETER, NEWZNAB_INCORRECT_PARAMETER,
  NEWZNAB_NO_SUCH_FUNCTION, NEWZNAB_FUNCTION_NOT_AVAILABLE, HTTP_BAD_REQUEST,
  HTTP_NOT_FOUND → wrong base URL or API path, or indexer lacks a search type
- server: HTTP_SERVER_ERROR, HTTP_REQUEST_TIMEOUT, NEWZNAB_UNKNOWN_ERROR,
  UNKNOWN → indexer outage, proxy, DNS or network
- other: NEWZNAB_NO_SUCH_ITEM, NEWZNAB_REGISTRATION_DENIED,
  NEWZNAB_REGISTRATIONS_CLOSED, NEWZNAB_INVALID_REGISTRATION,
  NEWZNAB_INVALID_REGISTRATION_EMAIL, NEWZNAB_REGISTRATION_FAILED → item gone,
  or registration flows

`operation`: CONNECTION_TEST, INTERACTIVE_SEARCH, AUTOMATIC_SEARCH, RSS_SYNC,
INDEXER_ACTION, MANAGEMENT_SYNC, CAPS_REFRESH.

Monthly limits (`maxRequestsPerMonth`, `maxGrabsPerMonth` in
`IndexerStatus.graphql`) and daily limits (`maxRequestsPerDay`,
`maxGrabsPerDay`) are refused by Scryer before anything is sent, so never
appear as an indexer error, failed query or backoff. Indexer is skipped, not
failing: searches and RSS use the other indexers, its releases stay eligible.
Resumes on the 1st of the month (monthly) or at 00:00 UTC (daily), or when the
limit changes. Refusal carries one of these reason codes, on a manual grab or
connection test, and as `failureReasonCode` beside `skipReason: MONTHLY_LIMIT`
on an interactive search:

- `INDEXER_MONTHLY_QUOTA_REQUEST_LIMIT_REACHED`: `maxRequestsPerMonth` used
  up; searches, RSS and grabs from it wait
- `INDEXER_MONTHLY_QUOTA_GRAB_LIMIT_REACHED`: `maxGrabsPerMonth` used up;
  still searched, its releases not grabbed
- `INDEXER_MONTHLY_QUOTA_ACCOUNTING_UNAVAILABLE`: usage could not be checked,
  so request refused; retried on the next pass
- `INDEXER_DAILY_QUOTA_REQUEST_LIMIT_REACHED`,
  `INDEXER_DAILY_QUOTA_GRAB_LIMIT_REACHED`: the same for `maxRequestsPerDay`
  or `maxGrabsPerDay`, until 00:00 UTC
- `INDEXER_DAILY_QUOTA_ACCOUNTING_UNAVAILABLE`: as above, for an indexer
  with only daily limits

An interactive search waits at most 30 s for an indexer's next
`maxQueriesPerMinute` slot. Past that it stops asking that indexer, a
cooldown, not a failure. `retryAfterSeconds` on the indexer row gives the
delay to the next slot:

- `INDEXER_QUERY_BUDGET_NOT_SEARCHED`: no request sent; `skipReason:
  QUERY_BUDGET`, status SKIPPED
- `INDEXER_QUERY_BUDGET_PARTLY_SEARCHED`: some requests sent, the rest not;
  status COMPLETED, its results kept

A search no indexer answered is refused with `TEMPORARY_UNAVAILABLE`:

- `INDEXER_SEARCH_ALL_FAILED`: every indexer asked failed; read each
  indexer's last error
- `INDEXER_SEARCH_DEFERRED`: every indexer asked for a pause;
  `retryAfterSeconds` gives it when known

## Health checks

From `HealthChecks.graphql`: `summaryJson.checks[] = {source, status, message, reason?, facts?}`.
`ArchiveWorkspaces`, `UnreadableFacets` and a Weaver connection's
`DownloadClient` warning send a `reason` code, with their counts in `facts`.
`RootFolder` sends a `reason` without facts when a network share gives no
usable answer. Branch on `source` and `status` for the others.

| source | status | condition |
|---|---|---|
| DownloadClient | error | no download client configured |
| DownloadClient | warning | all clients disabled; clients reporting errors; output path unresolvable after remote path mapping; output roots overlap library roots; invalid remote path mappings |
| DownloadClient | warning | `WEAVER_LINK_ENDED`, `WEAVER_LINK_CLIENT_REJECTED`, `WEAVER_LINK_ADDRESS_CHANGED`: Weaver clients whose connection stopped working; fact `clients` |
| Indexer | warning | no indexer configured, or all disabled |
| Indexer | error | all indexers failing |
| RootFolder | error / warning | root folder missing / read-only |
| RootFolder | error | `FS_SAFETY_NETWORK_SHARE_NOT_CONNECTED`: root folder is on a network share that is not connected |
| RootFolder | error | `FS_SAFETY_NETWORK_SHARE_ACCESS_DENIED`: the server refused the share's saved account, or refused it the folder |
| RootFolder | error | `FS_SAFETY_NETWORK_SHARE_UNREACHABLE`: the server did not answer, refused or lost the connection, or no longer has the share |
| RootFolder | error | `FS_SAFETY_NETWORK_SHARE_UNREADABLE`: the share answered, but the folder could not be read |
| RecycleBin | error | recycle bin cleanup disabled |
| DiskSpace | error / warning | under 100 MB / under 500 MB free |
| ReleaseAgeUnknown | warning | an indexer returns releases with no publish time |
| ArchiveWorkspaces | ok | `ARCHIVE_WORKSPACE_SCRATCH_IN_USE`: download workspaces hold extracted archives; facts `workspaces`, `bytes` |
| ArchiveWorkspaces | warning | `ARCHIVE_WORKSPACE_EXTRACTIONS_BLOCKED`: extractions failed on every attempt and wait for an import retry; fact `blocked` |
| ArchiveWorkspaces | warning | `ARCHIVE_WORKSPACE_UNMARKED_ENTRIES`: items in a library root's `.scry-ex` folder that Scryer did not make, left in place; fact `unmarked` |
| UnreadableFacets | warning | `CATALOG_FACET_UNREADABLE`: stored titles or libraries have a media type this version cannot read; nothing is done for them and their files are left in place; facts `titles`, `libraries` |

## Upgrade

`installationKind`: PORTABLE, DIRECT_MSI, MACOS_APP_BUNDLE, DOCKER, HOMEBREW,
WINGET, WINDOWS_SUPERVISED, DISABLED, UNSUPPORTED. `managementOwner`: IN_APP
(Scryer upgrades itself) or OPERATOR (image, package manager or installer).

`eligibilityReason`:

- eligible: in-app upgrade available
- disabled_by_operator: self-upgrade turned off by environment
- managed_by_docker: pull a new image and recreate the container
- managed_by_homebrew: `brew upgrade`
- managed_by_winget: `winget upgrade`
- windows_supervised: Windows installer or tray manages it
- unsupported_layout: install layout not recognised
- install_dir_not_writable: process cannot write its install directory
- app_bundle_translocated: macOS runs the app from a quarantine copy; move it
  to Applications
- app_bundle_read_only_volume: app bundle on a read-only volume
- app_bundle_not_tray_supervised: macOS app not started by its tray
  supervisor

## Rule import (`EXTERNAL_RULE_IMPORT`)

Sonarr or Radarr custom-format import runs as job key `EXTERNAL_RULE_IMPORT`.
`JobRuns.graphql` shows its `status` and `summaryJson` counts (`saved`,
`savedNeedsReview`, `skippedExists`, `failed`). `COMPLETED`: every format was
saved or skipped as already present. `WARNING`: the run reached the save step
and some format needs review or was not imported; this includes a run where
every format failed and a save Scryer interrupted (unsaved formats and the run
`reason` are `RULE_IMPORT_INTERRUPTED`). `FAILED`: the run stopped short,
because reading the source or planning was refused or interrupted (nothing
saved), or on an internal error (rules already saved are kept). A re-run skips (`SKIPPED_EXISTS`) every format already present under its
plain or `REVIEW - ` name, so it only adds formats new in arr. The
per-format report is `externalRuleImportStatus` (the migrate skill's
`ExternalRuleImportStatus.graphql`), readable only by the account that started
the run. Run and item reason codes (`EXTERNAL_IMPORT_SOURCE_*`,
`RULE_IMPORT_*`) are in `scryer-connect/references/errors.md`. Imported rules
are saved disabled, so a finished import never changes release decisions until
the operator enables a rule.

Maintainerr rule-group import runs under the same job key and report. Each
group becomes one disabled lifecycle rule, so a finished import never acts on
a title until the operator arms a rule. Its `summaryJson` adds
`savedFailedTranslation` (groups saved as a `(Maintainerr) FAILED - <name>`
starter, reason `RULE_IMPORT_GROUP_UNTRANSLATABLE`). A re-run skips a group
whose rule exists under either name. Run reasons `MAINTAINERR_IMPORT_*` and
the `maintainerr.*` diagnostic codes are in
`scryer-migrate-from-maintainerr/references/codes.md`.
