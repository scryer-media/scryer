# Cutover

Skill never writes to Sonarr or Radarr. Every arr change below is made by the
operator in arr's own web UI. Arr data, files and settings stay in place until
the operator decides otherwise, after Scryer is verified. Never suggest
deleting arr, its database, its config or any media.

## 1. Side by side

After import and checklist both apps know the same library. Only one may grab
and import at a time, else both download the same releases and both try to
import them.

Until cutover keep Scryer from grabbing: ask operator to turn off automatic search
on Scryer's indexers in Scryer's web UI; check with `Indexers.graphql`
(`enableAutoSearch: false`). Manual Scryer searches still work for testing.

## 2. Stop arr first (operator, in arr's UI)

Per arr app, in order:

1. Settings → Indexers: for every indexer turn off **Enable RSS** and
   **Enable Automatic Search**. Arr stops grabbing.
2. Wait until arr's queue holds nothing of its own still downloading, or agree
   with operator to let Scryer pick those up.
3. Settings → Download Clients: turn off **Completed Download Handling**. Arr
   stops importing and stops removing finished downloads from the client.

Confirm from a fresh snapshot (read-only):

```sh
"$M/scripts/snapshot.sh" snap-after
jq -c 'map_values(.failedEndpoints)' snap-after/summary.json
jq -c '{cdh: .enableCompletedDownloadHandling}' snap-after/*/config_downloadclient.json
jq -c '[.[] | select(.enableRss or .enableAutomaticSearch) | .name]' snap-after/*/indexer.json
```

Last command must print `[]` for every app before going on.

## 3. Start Scryer (side effect: confirm)

Ask operator to turn automatic search back on for Scryer's indexers; check each
download client is enabled (`DownloadClientConfigs.graphql`). Then run the
end-to-end test from `verification.md`.

Download client shared with arr: ask operator to check the category or label
Scryer's client uses, so each app sees only its own downloads.

## 4. Tools that talk to arr

Tools that push releases to arr's API (`/api/v3/release/push`) or read its
title list can point at Scryer instead:

- Sonarr → `$SCRYER_URL/compat/sonarr`
- Radarr → `$SCRYER_URL/compat/radarr`
- one library only → `$SCRYER_URL/compat/sonarr/library/<library id>` (or `radarr`)

Auth: Scryer API key in `X-Api-Key`. Only these exist, all read-only except
`release/push`, `POST api/v3/command`, `POST api/v3/history/failed/{id}` and
the file `DELETE`s:

- both: `api/v3/system/status`, `api/v3/release/push`, `api/v3/tag`,
  `api/v3/rootfolder` (also `rootFolder`), `api/v3/command`,
  `api/v3/command/{id}`, `api/v3/history`, `api/v3/history/failed/{id}`,
  `api/v3/queue`, `api/v3/queue/details`, `api`, `api/v3/downloadclient`,
  `api/v3/downloadclient/{id}`, `POST api/v3/downloadclient/test`
- Sonarr: `api/v3/series`, `api/v3/series/{id}`,
  `api/v3/episodefile?seriesId=`, `api/v3/episodefile/{id}` (also
  `episodeFile`; `DELETE` too), `api/v3/episode/{id}`,
  `api/v3/episode?seriesId=` (or `?episodeFileId=`, or `?episodeIds=`)
- Radarr: `api/v3/movie`, `api/v3/movie/{id}`, `api/v3/moviefile?movieId=`
  (repeat `movieId` or separate ids with commas, at most 1,000; a list leaves
  out movies the key cannot read), `api/v3/moviefile/{id}` (`DELETE` too),
  `DELETE api/v3/moviefile/bulk` (`movieFileIds`)

Commands: Sonarr runs `EpisodeSearch` (`episodeIds`), Radarr runs
`MoviesSearch` (`movieIds`), at most 1,000 ids each. Each id starts the same
search as Search on that episode or movie, and the key needs Manage Titles on
its library. `GET api/v3/command` lists only commands still searching. Any
other command, including `RefreshMonitoredDownloads`, `RescanSeries` and
`RescanMovie`, answers 400 with `errorCode` `ARR_COMPAT_COMMAND_UNSUPPORTED`.

Download clients: `api/v3/downloadclient` lists Scryer's download clients with
each one's host, port, `useSsl`, `urlBase` and the category Scryer files the
flavor's downloads under (`tvCategory` or `movieCategory`). Keys and passwords
are never sent. InfiniDysk reports as `Sabnzbd`. The key needs Manage Titles on
a library of the flavor; otherwise 403 with `reason`
`AUTHORIZATION_LIBRARY_ACCESS_DENIED`. `api/v3/downloadclient/test` dials a
listed client with its saved settings and key; only `urlBase` may differ from
the list. Another host, port or `useSsl` answers 400 with `errorCode`
`ARR_COMPAT_DOWNLOAD_CLIENT_ADDRESS_MISMATCH`, an id not in the list
`ARR_COMPAT_DOWNLOAD_CLIENT_UNKNOWN`, and a plugin client
`ARR_COMPAT_DOWNLOAD_CLIENT_TEST_UNSUPPORTED`. InfiniDysk uses this test to
find which listed client is itself.

History: grabs (`eventType` 1), imports (3) and failed downloads (4), newest
first, paged by `page` and `pageSize` (default 10, at most 1,000). Filters:
`downloadId` (the download client's job id; only downloads Scryer grabbed),
`eventType`, Sonarr `episodeId`, Radarr `movieIds`. Other event types return
an empty page; other parameters are ignored. An import's `data` carries
`fileId`, `droppedPath` (where the download client put the file, as the client
reported it) and `importedPath` (the file's current path). Imports
older than history retention are gone. `totalRecords` is exact with
`downloadId`, `episodeId` or `movieIds`. Without one it is the records up to
and on this page plus 1 when more follow, exact on the last page, and 0 for a
page past the end; page until a short page or until `totalRecords` is read.

Queue: downloads still in a download client, downloading or waiting on
import, soonest to finish first, paged by `page` and `pageSize` (default 10,
at most 5,000). `totalRecords` is exact; a page past the end is empty. A
series download is one record per episode, all with the same `downloadId`
(the download client's job id, as in history). `protocol` (`usenet` or
`torrent`) narrows it; other parameters are ignored. `queue/details` returns a
plain array: Sonarr by `seriesId` or `episodeIds` (at most 1,000), Radarr by
`movieId`, every record with neither. The key needs Manage Titles or Manage
Library on the library, as Scryer's own queue does (403 otherwise).
`queue/status` and removing a queue item, with or without blocklisting, are
unsupported; `history/failed` below blocklists a release without touching the
download.

Failed: `POST api/v3/history/failed/{id}` takes the `id` of a grab, import or
failed record from `history`; any body is ignored. It adds the release that
download's grab recorded to the title's blocklist, so later searches and RSS
skip it, and answers 200 with `{}`, also when the release is already blocked.
It does not remove or change anything in the download client, delete or move
any file, or start a search; send `POST api/v3/command` for the search. The key
needs Resolve Imports and Manage Titles on the library (403 otherwise). An id
the endpoint cannot read answers 404; a record with no grab Scryer made (a
download it only observed, or a grab since removed) answers 400 with
`errorCode` `ARR_COMPAT_HISTORY_NO_GRAB`.

File deletes: remove only that media file, into the recycle bin when the bin
of its root is on, outright when off. Its `.nfo`, subtitles and other files
stay; a library link is removed as a link and the file it names is untouched.
The key needs Manage Titles on the library (403 otherwise). Answers 200 once
the file is gone (`{}` for bulk); 404 for an unknown or already deleted id; 409
with `reason` for a film file another title shares
(`FILM_LINK_FILE_ONLY_DELETE_SHARED_FILE`), a delete of that file already
running (`CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING`) or a path outside the
title's folder (`LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER`);
500 with `reason` `ARR_COMPAT_FILE_DELETE_FAILED` when the delete fails. Bulk
takes at most 1,000 ids, checks them all first (any unknown: 404, nothing
removed), then removes them in order and stops at the first that fails.

Anything else the tool needs (webhooks, Sonarr's bulk episode-file delete) is
unsupported; tell operator which tool and call.

## 5. Rolling back

Reverse: turn Scryer's automatic search off, then arr's indexers and Completed
Download Handling back on. Nothing was removed from arr; it resumes where it
stopped.
