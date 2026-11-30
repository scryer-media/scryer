# Scryer 0.23.2 release notes

These changes are relative to v0.23.1.

## Highlights

- **Library numbering**: an anime title can be laid out by its community seasons instead of its official ones. The catalog, file names, season folders, NFOs, scans, manual import and watch signals all follow the choice.
- **Bad-file reports**: a member can report a file as corrupted, wrong, out of sync or otherwise bad. Report rules or a title manager decide, and the same content is not imported again for that title.
- **TorBox download client (beta)**: Scryer sends torrents and NZBs to TorBox and downloads the finished files itself.
- **Torrents on Weaver**: Scryer grabs, follows, imports and removes torrents on Weaver 0.17.6 or newer.
- **One file for a film in two places**: a movie and the series movie that names the same film can share one file on disk.
- **Hide media types**: each user can hide Movies, Series or Anime, and an administrator can turn one off for the whole instance.
- **Watch progress in lifecycle rules**: rules can read how far viewers have got in a show and act while an episode plays. New templates monitor the next season as a show is watched.
- **Pilot monitoring**: a show can be added with only its pilot monitored, or the first episode of every season.
- **Manual import** shows whether each file is an estimated upgrade, and its rows can be selected for bulk actions.
- **Default tags per library**: every title added to a library can receive a set of tags.
- **Sonarr and Radarr imports keep each file's release details**: the scene name, grabbed release, group, edition, quality and source carry over to the files Scryer adopts.
- **Symbolic links in a library**: a library file that is a link can be upgraded, recycled and restored as a link.
- **Episode searches ask for every form of an episode's number** on indexers with structured search, so releases named by another form are found.

## Upgrade notes

- **Torrents whose import Scryer refused no longer follow Remove Failed.** Such a torrent seeds to its goal and is then removed by its client, or removed at once when it has no goal. This includes cleanups already queued. Downloads that failed in the client, warning timeouts and Usenet downloads still follow Remove Failed.
- **A completed torrent that Scryer grabbed on its own is now failed when nothing in it can be imported**, because every file lost to the library or its archives failed three extraction attempts. Its release is blocklisted and searched again. Such torrents used to stay blocked for import. Usenet downloads, downloads Scryer did not grab, grabs an operator made and holds that need an operator still do.
- **A release a person chose for a title replaces the library copy even when it does not beat it.** This covers an interactive grab, a release added together with its title, a saved candidate queued by hand and Grab now on a pending release. Such a grab used to be refused and its release blocklisted. A grab made without a title is still compared with the library copy, and is held instead of blocklisted when it loses. Only Scryer's own grabs are blocklisted for losing to the library copy.
- Grab now on a pending release returns a failed submission to the caller and leaves the release waiting. It used to blocklist the release.
- **Archive extraction counts only failures in the archive itself toward its three attempts.** A failure on Scryer's side, such as a full or read-only extraction disk, missing permissions or an extraction folder that holds something else, is retried after 5 minutes, doubling up to 6 hours, and does not fail the download. Every failure used to count.
- **An additional episode file is never made the primary file automatically.** When an episode's primary file is deleted or lost, the episode is wanted again; the remaining additional file used to take its place. A scan fills an empty primary only with a file that had no episode before that scan.
- **Scheduled scripts read cron names more strictly.** Month names are read only in the month field and weekday names only in the weekday field. `JAN FEB * * *`, `MON TUE * * *`, `0 0 * * JAN`, `0 0 * * 1,L`, `0 0 * * L` and `0 0 1 * +L` are now refused, and `sun-SUN` runs on Sundays only where it ran daily. A script whose saved schedule is refused does not run, and the Jobs page shows why.
- A series or anime added without a monitor type takes its library's default monitoring instead of all episodes. This covers `addTitle`, `addTitleAndQueueDownload`, request approvals and pending imports resolved into a new title. An explicit monitor type is kept.
- An anime title added from the web follows the library's anime specials and movie settings. Earlier, web adds always left specials off and inter-season movies on.
- Manage Titles on a library now includes View on it.
- A facet's catalog settings pages need Manage Catalog Settings, where they needed Manage System Settings before.
- Series progress compares the episodes on disk with those expected: every episode that has a file, plus every monitored episode that has aired, specials included. The catalog's Episodes sort follows the same ratio.
- An episode counts as aired only from a full air date. One dated only by year or month no longer counts in progress, episode shapes or the Partial and Complete filters.
- Every title keeps Official library numbering unless it is changed. A series or anime title with no linked files can take the numbering its files follow on its next scan; nothing moves on disk.
- The SQLite page cache is 4 MiB per connection, or 2 MiB when Scryer may use at most 2 GiB of memory or 2 CPUs. It was 20 MiB per connection.
- The first start adds the columns and tables these features use. Nothing is removed.

## Library numbering

- Each series or anime title has a Library numbering option beside Release numbering: Official seasons or Community seasons. Community is offered when the title has numbered community seasons.
- Under Community, the series page groups and orders episodes by community season, newest first, with the official number in a tooltip. A `{season_name}` token carries the community season's name in file and season folder templates.
- A title that has files changes numbering together with the rename that moves them. The rename preview is shown first, and the numbering is saved only when it is applied. A switch with a file that cannot be moved changes nothing, and one whose episode layout cannot be saved puts the previous numbering back.
- A season number given to a community season stays with it, even when the metadata source renumbers it later.
- Restoring a recycled episode puts it in its community season folder.
- Until a title's files are known to follow its community layout, names that fit both numberings are read as official, so files named before a rename are not matched to the wrong episode.
- The first scan of a title with no linked files adopts the numbering its file names follow. When they could follow either, the files wait as one pending import that offers both choices.

## Bad-file reports

- Mark bad on a media file reports it as corrupted, wrong content, wrong language, audio out of sync, poor quality or something else. Reporting needs Request or Manage Titles on the library.
- A report asks either to mark the file bad, or to mark it bad, delete it and search for a replacement.
- Report rules use the `mark_bad` and `reject_report` heads and read `input.report`. They cannot approve a delete. A report waits for review when no rule decides it, rules disagree, a rule is held or evaluation fails. One rule cannot mix request and report heads.
- Reports are reviewed per library on the Requests page. Resolving one needs Manage Titles.
- A marked file stays in place and is not counted as missing. An upgrade that would replace it is held for review.
- An import whose content matches a file marked bad for the title is refused. A wrong-content report marks only its own file and blocks only that release.
- Deleting a reported file always needs an operator's confirmation, whatever the report asked for, and takes the file's copy in the download folder with it. Both go to the recycle bin, or are deleted permanently when the recycle bin is off. When that copy is a hard link of the file, both names go only after a separate confirmation. A file with any other hard link cannot be deleted this way, nor can any reported file on Windows.
- Restoring a recycled file that matches a bad file needs confirmation, which also unmarks it.
- A bad file appears in its title's blocked releases. Unmark as bad there clears the mark and removes the entry, so the same content can be imported again. The report is kept.
- Merging two titles carries the blocked releases, bad-file marks and reports of the merged title to the one that remains.

## Download clients

- **TorBox** takes an API token, a download folder, a Cached only option and the same connection and bandwidth limits as the HTTP client. It is offered in settings and in setup with a Beta badge.
  - Scryer removes only items it created in the account. A release that is already in the account is refused.
  - Progress is one figure: TorBox's download up to 49%, then the download to Scryer.
  - A torrent with a seed goal, or one whose profile never removes it, is seeded on TorBox. A private torrent is held even without a goal. A hold ends when TorBox drops the torrent.
  - Scryer sends at most 60 new downloads an hour.
  - Limits, refusals and failures have translated reasons.
- **Weaver** takes torrents and NZBs. Torrents need Weaver 0.17.6 or newer. An older Weaver, or one whose version cannot be read, refuses a torrent with `ACQUISITION_WEAVER_VERSION_UNSUPPORTED`, and the torrent goes to the next client. NZBs work on any Weaver version, as before. Each Weaver job reports its own protocol, so an NZB with no grab record is treated as Usenet.
- Clients that accept both torrents and NZBs decide seeding per download, and their routing offers a seeding profile.
- Pause and Resume are offered only for downloads that support them.
- A grab refused by the client its indexer is mapped to shows that client's own reason.
- The HTTP client writes each download into a new folder and never into one that already exists.
- The HTTP client's bandwidth limit is labelled KiB/s.
- Clearing a saved text setting of a download client is kept as empty instead of returning to the plugin's default. Editing a client keeps its saved secret.
- A failed download with no grab record no longer returns to the queue on every poll.

## Movies that are also series movies

- A movie's overview names the shows that hold the same film, a series movie names the movie title, and the add dialog says when a show already has it.
- The two can share one file through a hard link, from the movie page, the series movie row or when adding the movie. Both must be on the same volume.
- While they share a file and the movie is monitored, the movie title does the searching. Imports, upgrades and renames on one side follow to the other when its profile allows the quality. When they cannot, the pair stops sharing with a reason.
- Deleting a shared file asks whether to remove this name only or both names. Removing both removes the other title's film file and keeps that title. It shows that file first and needs permission to manage the other title.

## Media types

- Settings > Profile chooses which media types appear in navigation, discovery, search and pickers. Titles already in the library stay reachable. While Anime is hidden, anime films are offered as movies.
- Settings > General turns a media type off for everyone. Its titles, files and history stay reachable, but its scans, refreshes, searches, additions, pending imports and lifecycle actions stop until it is turned back on. At least one media type stays on.
- Navigation shows a member only the catalogs they can use.

## Lifecycle and request rules

- Lifecycle rules can read `season_progress`, `watch_progress_by_user`, the furthest and last-watched episode of a title's requesters, and their progress through the furthest season.
- While an enabled rule reads progress, Scryer checks what is playing every 15 minutes and runs that rule for titles where someone moved further.
- New templates: next season once a requester is 80% through, and Pulsarr's Pilot Rolling, First Season Rolling and All Season Pilot Rolling.
- Playback holds deletes, moves, quality profile changes and searches. Unmonitor, tags, subtitles and notifications run while a title plays. Monitoring waits for the episode being played, and monitoring a title that is not monitored waits while any of its episodes plays.
- A rule that monitors a season keeps filler and recap skips, and finishes a season that is only partly monitored.
- A request rule can choose the seasons an approval monitors with `set_monitor_seasons := [1]`. `set_monitor` also accepts `PILOT` and `ALL_SEASON_PILOTS`.

## Search and release parsing

- An episode search sends its absolute, SxxEyy and season forms separately on indexers that take structured parameters. An indexer that takes only a title and an absolute number is asked the bare title.
- Distinct releases from one indexer are all kept, and a listing gives way only to another indexer's copy of the same release. Indexers that share a name are told apart.
- An indexer over its query budget reads as skipped, or as searched in part with its results kept, and shows when it can be asked again.
- The codec numbers in MPEG-2, MPEG-4, H-264, X-265, VC-1 and AC-3 are no longer read as episodes.
- An ordinal season such as `3rd Season` before a matching `S03` or `S3E05` is read as the season, not as part of the title.
- A file with no quality label is judged against the cutoff at its scanned resolution, when the profile ranks it.
- A file measured as TrueHD Atmos or E-AC-3 Atmos keeps its audio codec in upgrade and cutoff decisions.
- A background listing search resumes from where it stopped instead of the first page.
- A failed indexer connection test shows the plugin's own reason, with the indexer's secrets removed.

## Imports, renames and files

- Manual import marks each series or anime file as an estimated Upgrade, Same quality, Downgrade or New file. Rows can be selected, inverted, or matched by file name, then skipped, assigned a target or given their suggestions together.
- Title history shows how each file was placed, and why a hard link was not used.
- A failed hard link is logged with its error. One the disk does not support is logged as not possible.
- A file holding several episodes is named on import with the same range a rename uses.
- A series or anime rename can move a file onto the name another episode's file is leaving. A move that would land on another episode's file that stays is skipped and reports both.
- An upgrade over a library file that is a symbolic link replaces the link and leaves the file it names alone. It used to be refused.
- The recycle bin takes a library link as a link, restores it as a link and purges only its own copy of the link. A restore that replaces an existing link recycles that link first.
- Manual import accepts a link in the download folder that names a file outside it. A link to a folder and a link that names nothing are refused.
- A movie rename with no edition no longer writes a parser marker into the name.
- Saving a rename template without `{ext}` asks first.
- A title recorded outside its library, with no files, can take an empty folder inside it.
- Media analysis now uses the `mediaprobe` crate. Stored analysis keeps its form and files are not analyzed again.

## Sonarr and Radarr imports

- The library scan after an import reads each file's scene name, grabbed release title, original file name, release group, edition, quality, source and revision from Sonarr or Radarr. A file is matched by its mapped path, size and title.
- A file Scryer already holds release details for keeps them.
- Upgrade decisions use the grabbed release title, and a resolution or video codec the probe cannot read keeps its stored label.
- The setup import summary and the scan result show how many files were covered.

## Libraries, users and media servers

- A library's Tags for new titles are added to every title added by hand, from a list or by approving a request. Titles found by a scan and existing titles are unchanged.
- Creating a media server connection offers, on by default, to refresh that server when Scryer imports, renames, deletes or moves media.
- The Jellyfin connection type is labelled Jellyfin / Silo.
- Known users shows each account's origin and the media servers it is linked to.
- Members who can resolve imports see their library's import events in the activity feed.
- The user list loads for Manage Users or Manage Permissions, and the media-server default permissions are shown only with Manage Permissions.

## Interface

- The poster view can be sorted, and returns to the same title after one is opened or deleted.
- Deleted titles leave the catalog at once, and a title whose deletion fails comes back. Opening a title that is gone keeps the list's place.
- A movie's overview shows the availability hold that search is waiting on.
- Title history records subtitle downloads, failures, deletions and blocklists.
- The storage panel shows each library's own size.
- The app reconnects and catches up after a phone sleeps.
- The Add dialog picks up changed audio language defaults without a reload.
- The update notice is more prominent, and returns a day after it is dismissed.
- A release shows Queued only after its grab succeeds.
- Guided tours move between pages smoothly.
- Discovery ranks a title lower when its language is one the library does not hold. A language is held when at least 2 titles and 5% of a media type's titles are in it, once 20 of them have a known language. Nothing is hidden.
- A dropdown no longer crashes the page when the browser translates it.
- A series whose premiere or an episode air date is blank at the metadata source opens again.
- Artwork is refused above a size limit that follows the memory available to Scryer, between 16 and 100 megapixels.

## API changes

This release contains breaking GraphQL changes.

### Breaking

- `MetadataSeriesPayload.firstAired` changes from `Date!` to `Date`.
- `MetadataEpisodePayload.aired` changes from `Date!` to `Date`.

Both read null when the metadata source has no date. Such a response used to fail.

### Changed behavior

- `searchReleases` refuses a non-blank `query` with `INTERFACE_RELEASE_SEARCH_QUERY_UNSUPPORTED`. `startInteractiveReleaseSearch` takes free-text queries.
- Changing `libraryNumbering` through title options on a title with files is refused with `LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME`.
- Deleting a shared film file from disk needs `linkedFilmChoice`, and is otherwise refused with `FILM_LINK_DELETE_CHOICE_REQUIRED`.
- Restoring a bad file from the recycle bin is refused with `MEDIA_RESTORE_MATCHES_BAD_FILE` unless the caller confirms it with `clearBadFile` on `restoreRecycledItem` or `clearBadFiles` on `RestoreRecycledItemsInput`.
- A torrent sent to a Weaver older than 0.17.6 is refused with `ACQUISITION_WEAVER_VERSION_UNSUPPORTED` and carries `requiredVersion` and `reportedVersion`.

### Added

- Library numbering: `libraryNumberingSwitchPreview`, `switchLibraryNumbering`, `choosePendingImportLibraryNumbering`, `libraryNumbering`, `communityLayoutAvailable` and `libraryLayoutApplied` on titles, and `layoutSeasonNumber`, `layoutEpisodeNumber` and `layoutSeasonName` on episodes.
- Bad-file reports: `submitMediaIssue`, `approveMediaIssue`, `approveMediaIssueRecycleSearch`, `rejectMediaIssue`, `mediaIssues` and `mediaIssueRecyclePreview`.
- Shared films: `linkSameFilmFiles`, `unlinkSameFilmFiles`, `filmLinkAddCandidates`, `seriesMoviesTrackingFilm` and `TitlePayload.sameFilmElsewhere`.
- Monitoring: `setEpisodesMonitored` sets up to 10,000 episodes in one call, and the `PILOT` and `ALL_SEASON_PILOTS` monitor types.
- Imports: `manualImportVerdicts`, and `filePlacements` on title history.
- Sonarr and Radarr imports: `fileEvidenceDirect`, `fileEvidenceFromHistory` and `fileEvidencePartial` on import sources, and `arrFilesDirect`, `arrFilesFromHistory` and `arrFilesConflicted` on library scan summaries.
- Media types: `hiddenFacets` on UI settings, `disabledFacets` on general settings and instance features, and `viewableFacets` on instance features.
- Titles and collections: `episodesOnDisk` and `episodesExpected`; titles also gain `episodeRecordsTotal`.
- Other fields: `defaultTitleTags` on library settings, `linkedMediaServers` on users, `libraryBytes` on storage roots, `supportsPause` and `supportsResume` on queue items, `retryAfterSeconds` on interactive search indexers, `monitorSeasons` on request rule actions, and `errorReason` on job schedule info.
- Reason codes in the `TORBOX_`, `FILM_LINK_`, `MEDIA_`, `LIBRARY_NUMBERING_`, `HTTP_RELEASE_` and `RULE_` families, and `INDEXER_QUERY_BUDGET_NOT_SEARCHED`, `INDEXER_QUERY_BUDGET_PARTLY_SEARCHED`, `SETTINGS_FACET_DISABLED`, `SETTINGS_ALL_FACETS_DISABLED`, `SETTINGS_UI_ALL_FACETS_HIDDEN`, `CATALOG_EPISODE_MONITOR_BATCH_TOO_LARGE`, `CATALOG_EPISODE_MONITOR_BATCH_UNKNOWN_EPISODES`, `DOWNLOAD_FAILURE_IMPORT_REFUSED`, `ACQUISITION_WEAVER_VERSION_UNSUPPORTED`, `ARCHIVE_EXTRACTION_HELD`, `ARCHIVE_EXTRACTION_WORKSPACE_OCCUPIED`, `LIBRARY_LAYOUT_NOT_WRITTEN` and `SCRIPTS_SCHEDULE_INVALID`.
