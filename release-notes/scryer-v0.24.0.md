# Scryer 0.24.0 release notes

These changes are relative to v0.23.3 and cover `scryer-v0.23.3..0c7a054b3`.

## Highlights

- **Additional quality profiles**: a library can add more quality profiles beside its main one, so a title can keep, for example, a 1080p file and a 2160p file at once. Each added profile searches, grabs, upgrades and tracks wanted items on its own, and each title can switch an added profile on or off.
- **Transcoding, in beta**: saved transcode profiles re-encode library files to AV1, HEVC or H.264 with Opus audio, or copy Blu-ray titles into Matroska. Encodes run on enrolled worker machines, on SSH hosts, or on this server with Scryer's own ffmpeg build. A quality profile can transcode what it imports, a lifecycle rule can transcode what it selects, and any file can be transcoded by hand. Transcoding is under Automation > Transcoding.
- **Poster overlays**: Scryer draws badges from SVG templates on posters, season posters and episode title cards, and can push them to Plex, Jellyfin, Emby and Silo and put the originals back. Overlays are set per library and are off by default.
- **Lifecycle countdowns**: titles, seasons and episodes a lifecycle rule has dated for deletion can carry a "leaving in N days" countdown on their posters and title cards, in Scryer and on media servers.
- **Blu-ray folders import as the film**: a movie download that is a Blu-ray folder is read as a disc. Scryer picks the title that is the film and copies it into one Matroska file instead of importing the largest clip. An optional TheDiscDB lookup, off by default, helps pick the film.
- **Linked library folders**: libraries accept symlinked files and folders. A symlinked title or season folder is turned into a real folder of per-file links, and records of links to unmounted media are kept.
- **Filters you can save**: a condition builder on the catalogs, Discover, Wanted, Calendar and History filters on values, dates, text, sizes, counts and ratings. Filters can be saved, renamed and set as a page's default.
- **Styles and palettes**: each account chooses a Standard, Square or Glass style alongside its palette. Glass draws translucent, blurred panes over a wallpaper. Twelve palettes are new, among them Terminal, High contrast and five neon palettes for Glass.
- **Jobs you can pause and cancel**: library scans, transcodes, moves, bulk renames and deletes show above the downloads in Activity with their progress, and can be paused or cancelled where the job supports it. A failed job stays until it is dismissed.
- **Notification center**: a bell beside the account menu keeps the notifications of the last 24 hours and the tasks sent to the background, on every device.
- **Choose a title's artwork**: a title's poster and background can be picked from every artwork available for it, filtered by language.
- **New release parser**: the release parser is rebuilt, and scene numbering, known release groups and season names come from a signed reference bundle Scryer checks for once a day.
- **Eleven new languages**: Danish, Finnish, Greek, Hungarian, Norwegian Bokmål, Polish, Romanian, Serbian, Swedish, Turkish and Ukrainian, for the interface and as metadata languages.
- **InfiniDysk and streaming-mount repair**: InfiniDysk is a built-in download client, and the Sonarr and Radarr compatibility API answers the history, queue, file, search and download client calls that InfiniDysk, NzbDAV and AltMount use to repair a broken file.
- **Setup asks about appearance and privacy**: setup opens with the style and palette picker, then a Privacy step for Personalized discovery, srrdb.com filename recovery and TheDiscDB lookup, each saying what it sends.

## Upgrade notes

- **Wanted items and release decisions are rebuilt** to add quality profile keys. Wanted rows whose title, episode, collection or series movie link no longer exists are dropped, together with the release decisions recorded for them.
- The title search index is rebuilt once on the first start.
- On the first start, every title with no stored artwork list is queued for a background metadata refresh. Titles keep their current poster and background until it runs.
- **Blu-ray folder downloads are no longer imported as their largest clip.** When the film is clear and the title's quality profile names a transcode profile, a disc job copies it (`IMPORT_DISC_REMUX_QUEUED`). Otherwise the import is held with an `IMPORT_DISC_*` reason. The disc folder is only read.
- A disc download is let go only when the copied movie is in the library and the quality profile's Original file choice is Delete. "Remove completed" and the seeding goal then apply as for any download. Every other disc download is kept (`WORKFLOW_DISC_DOWNLOAD_KEPT`).
- TheDiscDB lookup (`imports.thediscdb_lookup.enabled`) is off by default. When on, a fingerprint of the disc's video file sizes is sent to TheDiscDB.
- Nothing is transcoded until a transcode profile is named on a quality profile, chosen for a file or used by a lifecycle rule, and a machine is set up to run it. Scryer's own ffmpeg build is never installed or turned on by itself; installing or updating it downloads it from the scryer-ffmpeg project's GitHub releases.
- **New environment variables:**
  - `SCRYER_DISABLE_TRANSCODING` turns transcoding off for the whole instance when set to any value other than `false`, `0`, `no`, `n`, `off` or empty. Starting, resuming or setting up transcoding is then refused with `TRANSCODE_DISABLED_BY_ENVIRONMENT`, open jobs wait, and Blu-ray disc downloads are held with `IMPORT_DISC_TRANSCODING_DISABLED`.
  - `SCRYER_TRANSCODE_LINK_BIND` sets the address, for example `0.0.0.0:7979`, on which Scryer accepts enrolled remote transcode workers. Unset, no listener opens. `SCRYER_TRANSCODE_LINK_ADDRESS` sets the `host:port` workers dial, and is required when the bind address is `0.0.0.0` or `[::]`. SSH hosts and the worker on this server do not need the listener.
- About two minutes after start, and then once a day, Scryer asks the metadata gateway whether a newer reference bundle is out. An unchanged bundle is not downloaded. A new one is checked against its BLAKE3 hash and replaces the stored scene numbering, known release groups and season names in one transaction.
- **An automatic subtitle download needs release evidence at the default minimum match percentages.** The right episode or movie alone no longer passes: the source or the release group has to match too. A match by file hash still passes. A file with neither a known source nor a known release group gets only hash matches at the defaults.
- **Downloaded subtitles have their timing checked by default** when the Enhanced Subtitle Sync plugin is installed. The default auto-correct thresholds are now 99% for series and 98% for movies, instead of 90% and 70%, which leaves out only file hash matches. Stored thresholds of 90 and 70 move to the new defaults unless the minimum match percentage is lower than that.
- **Automatic subtitle searches follow monitoring.** The search after an import, a manual import included, skips turned-off facets, unmonitored titles and files whose episodes are all unmonitored. The scheduled search now skips those files too. Searches an operator starts are not affected, and a lifecycle rule still searches unmonitored files it selects.
- Monitored movies with no file whose availability date has not arrived are listed under Wanted > Waiting instead of Missing, and offer no Search now. Bulk search never includes them.
- Failed job runs stay in Activity until dismissed. Failures recorded before the upgrade count as already dismissed.
- A Weaver torrent grab with no resolved seed goal is sent with no seeding terms, so Weaver's own tracker, category and global goals apply.
- Scryer raises its soft open-file limit to the hard limit at startup (capped at `kern.maxfilesperproc` on macOS) and logs the result.
- A user with Manage Titles who marks a file bad no longer files a request: the mark applies at once, and "delete and search" first shows the recycle preview. Reports from other users still wait for review, now in the request queue.
- Only a user with the system settings permission can cancel the list sync run.
- An uninstalled bundled TRaSH pack is no longer reinstalled on restart.
- **Script cron schedules are read more strictly.** An empty list entry (`1,,15`, `0,`), a month or weekday name joined to a letter, digit, `/` or `#` (`SUN6`, `JANFEB`, `*/FRI`) and a `W` that does not end its entry (`15W5`) are refused, and `@reboot` is refused. `*` may now appear in a list, `@midnight` is accepted, and `L,LW` fires on both the last day and the last weekday. A saved schedule that is no longer accepted does not run and shows as invalid (`SCRIPTS_SCHEDULE_INVALID`).
- A JPEG whose data ends early is refused with `MEDIA_IMAGE_TRUNCATED` instead of being stored with grey fill. Title artwork affected this way is downloaded again on the next artwork run.
- The image proxy no longer serves the `original` size of proxied artwork, and caches new discovery images as WebP instead of AVIF. AVIF files already in the cache are still served.
- Indexer Search, download client management, request rules and lifecycle rules no longer carry a Beta label.
- Sizes are shown in binary units (KiB, MiB, GiB, TiB) everywhere.
- Plugin SDK 3.22.0. Plugins built against earlier 3.x SDKs still load.

## Additional quality profiles

- Library settings have an Additional quality profiles section. The main profile keeps its role; each added profile gets its own wanted items, searches, pending releases, release decisions and upgrades.
- Files of an added profile are placed in the same title folder, so a file name template for such a library must tell the profiles' files apart. The new `quality_profile` rename token renders the profile name and is empty for the main profile. The default templates now end with `{?quality_profile: - {quality_profile}}`, so an added profile's files carry its name and the main profile's files keep the names they had. A template without the token is refused while a library shares a folder (`LIBRARY_TEMPLATE_QUALITY_PROFILE_TOKEN_REQUIRED`), and the refusal links to the facet's Renaming page.
- Each title can switch an added profile on or off, or choose another profile under the same key. Bulk title edit sets this for up to 100,000 titles.
- A title's files are grouped by profile, and a file can be moved to another of the title's profiles from its menu.
- A release is downloaded once per title even when it suits more than one profile. The other profile's decision reads `held_for_other_profile`.
- Each profile has its own primary file, and an upgrade replaces files of its own profile only.
- Switching a profile off, or removing it from the library, retires its wanted items, pending releases and coverage. Its files are kept. Moving a title to a library without that profile drops the title's choice.
- A quality profile used as an added profile cannot be deleted.
- Catalog quality columns read the main profile's files; size columns count every file. History, pending releases and notifications name the profile, and custom scripts receive `SCRYER_QUALITY_PROFILE_NAME`.
- Scoring rules can read `input.profile.main`.
- The request rule head `disable_quality_profiles` (up to 16 names) switches named added profiles off for the requested title. Approving a request lists the library's added profiles with a switch each, prefilled from the rules.

## Transcoding

- Automation > Transcoding has a Settings tab and a Profiles tab, labelled beta. Profiles, settings and workers need the catalog settings permission. SSH hosts, Scryer's own ffmpeg, Expert arguments, comparisons and queueing a transcode by hand need the system settings permission.
- **Transcode profiles** are Encode or Remux. Remux copies a Blu-ray disc title into one Matroska file and changes nothing else. Encode profiles are written at one of three levels:
  - Simple: a quality preset of High, Balanced or Smaller file.
  - Intermediate: a 1 to 10 quality scale plus the main video and audio choices.
  - Expert: the operator's own ffmpeg video and audio arguments, checked at save. The editor shows the command Scryer would run and can test the arguments with a very short encode, which can be cancelled while it runs.
- The profiles table shows what each profile does to video and audio, and which quality profiles and lifecycle rules use it. A profile a quality profile names cannot be deleted.
- **Video**: AV1 (default), HEVC or H.264, which is always 8-bit SDR. Resolution same as source, 2160p, 1080p, 720p or 480p; a larger source is scaled down with Lanczos and a smaller one is never scaled up. HDR Automatic, Convert to SDR (tone mapping PQ and HLG), Keep, or Keep without Dolby Vision. 10-bit by default. Effort Slow (default), Normal or Fast. Hardware Prefer GPU (default), Require GPU or CPU only. An optional bit rate cap and buffer.
- **Tune by content** classes a title as anime, animation, action or standard from its facet, anime ids, tags and genres, and adjusts encoder tuning, never rate control. It is always on at Simple and on by default at Intermediate.
- **Audio** is converted to Opus, every track (default) or as an added stereo track. Channels as the source (default), stereo, or at most 5.1. Lossless tracks are kept by default. Languages all (default), or the original plus the users' preferred languages. Lossy object audio (E-AC-3 with Atmos, DTS:X) is copied so its objects are not lost.
- **Quality profiles** can name a transcode profile, with a required choice to keep or delete the original. Files an import brings in under that quality profile (downloads, upgrades, manual imports) are queued for a transcode. Scans, disc imports and files Scryer made queue nothing.
- **Lifecycle rules** can transcode with `transcode_keep` and `transcode_replace` and their season and episode forms. A rule never encodes a file Scryer made, nor an original that already has a kept encode from the same profile. A delete or move on the same title supersedes a transcode. File facts gain `transcoded`, `transcode_profile` and `source`.
- **By hand**: a file's menu can queue a transcode with any profile and keep or replace the original. A failed or cancelled transcode can be retried from Activity, using the profile as it is now.
- **Schedule**: a pause switch and up to 28 weekly windows. With no windows, jobs run at any time. Outside a window, running jobs pause and queued jobs wait.
- **Where encodes run**: every encode runs on a transcode worker process. Each machine takes storage mappings, so it can read a source from its own mount, and a CPU thread setting. The worker and SSH host lists update as workers connect, disconnect and report their status.
  - Remote workers are enrolled by name with a single-use enrolment string. They report their ffmpeg's encoders and hardware, and get no jobs below ffmpeg 8.1. A worker can be revoked or removed. Worker logs are written into Scryer's log and worker metrics are exposed on Scryer's metrics endpoint as `scryer_transcode_worker_*`.
  - SSH hosts run the worker over an SSH tunnel proxy config, with an ffmpeg path, worker path, scratch folder and threads. Hosts with an older ffmpeg, an unsafe scratch folder or no POSIX shell are refused.
  - Scryer's own ffmpeg build can be installed, checked for updates and updated, with each download's signature and hashes verified. Auto-update is off by default. Transcoding on this server is a separate switch, off by default, and cannot be turned on for a host with 8 GiB of memory or less, or four cores or fewer.
- **Waiting jobs** show what they wait for: the schedule, the pause switch, a capable worker, a 10-bit or Dolby Vision encoder, a newer worker or ffmpeg, scratch space, or a placement retry. Running jobs show progress by encoded time.
- **Compare with source**: any Encode profile, saved or not, can encode 30 seconds of a library file on a chosen machine and play it beside the source, with a full-screen toggle. Each user keeps one comparison; it can be cancelled, and is removed after an hour.
- **Placement**: the output is checked against its source (tracks, each track's start and end, frame count, rotation and copied packets) and goes through the import's checks before it is placed. An output that is not smaller than its source is refused (`TRANSCODE_JOB_NOT_WORTH_ENCODING`).
  - Keep places the encode beside the original as an additional file, named by the title's naming rules with an `.enc` mark.
  - Delete replaces the original as an upgrade does, through the recycle bin when that is on, and the encode takes the original's role.
  - Any failure leaves the original untouched. A placement short of space, or blocked by a share that is away, keeps the verified encode and retries. An existing file at the destination is never overwritten.
- **What an encode keeps**: tracks are ordered video, audio, subtitles, with one default audio track. Chapters, attachments and cover pictures are carried through. Subtitles are copied when Matroska can hold them and converted to SRT for `mov_text` and EIA-608. Dolby Vision is kept on AV1 (as profile 10) and on HEVC through x265; a source that cannot carry it is refused rather than dropped. Interlaced sources are held for review. What an encode leaves out (HDR10+, embedded captions, chroma subsampled to 4:2:0) is noted on the job.
- **Encoders**: small AV1 files (Smaller file, or quality 1 to 4) use libaom where it can run the plan, and SVT-AV1 otherwise. VideoToolbox encodes at a constant quality on Apple silicon. Bit rate encodes never exceed the source's own bit rate.
- **Resilience**: an interrupted encode resumes from its finished segments on any machine. Scratch space is reserved before a run starts. A source Scryer renames or moves within its title is followed; a source that is deleted, upgraded or moved to another title ends the job. A job that keeps losing its runs fails instead of retrying for ever.
- Each job and placed file keeps a Transcode info record of the profile, the choices made, the encoder arguments, the tools that ran it and the worker that ran it, named as it was then.
- Ended transcode jobs are pruned under the history retention settings. The diagnostics bundle has a `transcode_workers` section.

## Disc import

- Manual import lists a Blu-ray folder's titles (up to 20, longest first, with duration, chapters, clips, angles, audio, subtitles and Dolby Vision) and lets the operator pick the film. More than one title that could be the film holds the import (`IMPORT_DISC_TITLE_UNCLEAR`).
- The film is chosen from titles that play the same clips. Titles that repeat a clip, and still-picture titles, are never chosen.
- A Remux profile copies the film one play item at a time into one Matroska file. Each item is trimmed to its in and out times and every seam is checked. LPCM is converted to FLAC, TrueHD is kept, and a UHD title's Dolby Vision enhancement layer is merged into one profile 7 track. A restart continues after the last item added.
- When the quality profile names an Encode profile, the same job encodes the copied title once it is whole. The finished file then enters the movie import.
- A disc whose clips change during a copy ends the copy. New hold reasons include `IMPORT_DISC_NO_REMUX_POLICY`, `IMPORT_DISC_SEAM_UNALIGNED`, `IMPORT_DISC_LAYOUT_TOO_LARGE` and `IMPORT_DISC_DOLBY_VISION_UNCLEAR`.

## Poster overlays

- Settings > Overlays has three tabs: Library templates, Lists & collections, and Sync settings.
- Overlays are SVG templates in two shapes: poster (1000x1500) and episode (1280x720). Each shape has a default template that can be edited and reset but not deleted. Templates can be duplicated. The editor has a live preview over a library image and field completion, and a refused template reports the line, column, element and attribute.
- Poster overlays are switched on per library with a chosen template. Series and anime libraries have a separate episode overlay switch and template. Turning a switch on first shows an estimate of disk use. Turning overlays off serves the original posters at once, and Revert all turns them off in every library.
- For libraries with episode overlays, Scryer keeps its own copy of each episode still, and settings shows how many are ready, pending or failed.
- **Deletion countdown**: Show deletion dates, off by default, draws a "leaving in N days" countdown on posters, season posters and episode title cards for everything a lifecycle rule dates, including in libraries with overlays off. Each template chooses its countdown style: Flag (default), Corner ribbon, Corner ribbon (left), Bookmark or Badge. Dated copies are redrawn each day.
- **Push to media servers** is switched on per connection, for Plex, Jellyfin, Emby and Silo (through its Jellyfin connection's Silo API URL). Images are pushed as WebP, or PNG where a server needs it. A poster someone else changed on the server is left alone. Turning push off, reverting, or removing a badge puts the server's original back. A media server scan that maps new episodes pushes their images at once.
- **Plex collections from public lists**: Lists & collections mirrors public lists as Plex collections, with designed collection posters (colour, label, and a provider logo, a custom logo, or none).
- Changes to a title, template or library render at once. The scheduled pass runs in the nightly artwork window (03:00 to 09:00 local time), every 6 hours by default, and can also be run by hand, showing its progress in Activity.
- A facet turned off for the instance cannot have overlays switched on, and its titles get their original posters back.

## Images and artwork

- **Artwork picker**: the Edit title panel has an Artwork row, also linked from the overview poster, that opens every poster and background available for the title, up to 500 of each, filterable by language. The choice is kept even after the source stops listing it. Clearing it goes back to the best-ranked artwork that is still served. An artwork the image host no longer serves is marked unavailable and the title moves to its next one.
- Artwork is decoded, oriented, resized and encoded by Scryer's own image code: Lanczos3 resizing, AVIF encoded with rav1e and decoded with rav1d, and WebP through libwebp.
- A host with 8 GiB of memory or less, or four cores or fewer, runs one artwork worker and decodes progressive JPEGs in bands to use less memory. Other hosts run up to four, never more than the core count.

## Library and import

- **Linked folders**: scans accept symlinks to media files and folders.
  - A matched title folder that is a link, or a linked season or part folder, becomes a real folder of per-file links to the same targets. Nothing behind the link is written, moved or removed, and an interrupted conversion is finished or undone on the next scan.
  - A linked folder is refused, and listed as ignored under its reason, when its target is the library root or inside it, is inside a title folder, cannot be read, or links cannot be made there.
  - A tracked link whose target is gone is retired only when the target's nearest folder still holds entries on a volume other than the system's, so links to unmounted media keep their records.
  - Writes through a linked folder below a library root are refused (`DISK_LINK_NOT_FOLLOWED`).
  - Deleting a single file that is a link removes or recycles the link. The file it names is never read or touched.
- A file shorter than its container declares is held for review (`MEDIA_PROBE_CONTAINER_TRUNCATED`) with the missing extent. A manual import of that file imports it as it is.
- Stored file versions are judged by the disk service: matching file numbers prove a file is unchanged, and otherwise its content is checked at the import verification depth. New file numbers alone no longer refuse a move, recovery, recycle or media issue check.
- New rename tokens: `audio_languages`, `video_bit_depth` and `quality_profile`.
- **First season** monitor type: monitors every episode of season 1 and leaves later seasons unmonitored. Available as a library default, a request or list monitor type, and a request rule `set_monitor` value.
- Settings > Scripts shows whether each interpreter can run on the host, and the script editor warns when the chosen language cannot.
- A root shared into Docker Desktop on macOS reports the Mac's main disk as its free space; the dashboard shows a warning beside such a path.
- The add-to-catalog dialog shows each root folder's free space.
- Deleting a single file offers Delete, into the recycle bin, and Delete permanently when the file's recycle bin is on. The recycle moves the media file only; its `.nfo` and subtitles stay.
- **Recycle bin free-space clearing**: Settings > Recycle bin can keep a chosen amount of the bin's disk free, as a percent of the disk or a number of GB. It is off by default. While the disk has less free space, recycled files are permanently deleted, oldest first, until it has enough again. A file an upgrade replaced is deleted only while the library still has its replacement, and recycled links are never deleted. A threshold out of range is refused (`SETTINGS_RECYCLE_BIN_FREE_SPACE_THRESHOLD_OUT_OF_RANGE`).

## InfiniDysk and the Sonarr and Radarr API

- **InfiniDysk download client**: a built-in client for the InfiniDysk Usenet streaming mount. It takes NZBs only and needs InfiniDysk's API key (`ACQUISITION_INFINIDYSK_API_KEY_REQUIRED` without it). Its completed folder holds links or `.strm` files into the mount, so Scryer must see both the completed folder and the mount, at the same paths or through remote path mappings. Removing a job forgets it in InfiniDysk; the files stay in the mount.
- The compatibility API at `/compat/sonarr` and `/compat/radarr` now also serves:
  - root folders, a series or movie by id, episode and movie files, and episodes;
  - download history of grabs, imports and failed downloads, filtered by `downloadId`, event type, episode or movie. An import's `droppedPath` is where the download client put the file;
  - marking a history record failed, which blocklists the grab's release and leaves the download and its files alone. A record with no Scryer grab is refused (`ARR_COMPAT_HISTORY_NO_GRAB`);
  - the download queue;
  - `EpisodeSearch` and `MoviesSearch` commands, which start the same search as Search on each episode or movie. Other commands are refused (`ARR_COMPAT_COMMAND_UNSUPPORTED`);
  - episode and movie file deletes, which remove only the named file, into the recycle bin when it is on, and a library link as a link;
  - the download client list and one client by id, without keys or passwords, and a test of a listed client that may change only its `urlBase`. Another address or an unknown client is refused (`ARR_COMPAT_DOWNLOAD_CLIENT_ADDRESS_MISMATCH`, `ARR_COMPAT_DOWNLOAD_CLIENT_UNKNOWN`).
- `system/status` reports `appName`, Sonarr or Radarr.
- Records are addressed by integer ids that Scryer gives each title, episode, file, root folder and history record on first use and never reissues.
- Each call keeps to the key's libraries. Searches, file deletes and the download client list need Manage Titles; marking a record failed also needs Resolve Imports.

## Lifecycle rules

- A title with additional quality profiles is evaluated as a whole and once per profile. Whole-title heads (`delete_title`, moves, tags, monitor, notify) act on the title; file heads (`delete_files`, search, `set_quality_profile`, `fetch_subtitles`, transcodes) act on one profile's files. Rules read `input.quality_profile`.
- An added profile's `delete_files` switches the profile off for the title and deletes its files. Season and episode deletes of an added profile are refused.
- A planned deletion records the files' content. When a file changes before the deletion runs, the plan is refused (`LIBRARY_LIFECYCLE_DELETION_FILE_CHANGED`) and the title is evaluated again.

## Activity, downloads and jobs

- Activity lists the library scans, transcodes, moves, bulk renames and deletes running in Scryer above the downloads, with progress and the pause and cancel controls each job supports. Waiting transcodes are one line that opens into a list. A failed job stays until dismissed and links to its run in System > Jobs.
- Imports, interactive searches, scans, location operations, title renames and subtitle batches can be cancelled; renames stop between titles and subtitle batches between files.
- System > Jobs lists every background service with its state, last activity, next wake and last error. A service pass that does work records a job run; an idle pass records nothing. Job history filters by kind, state and starter, and service passes can be hidden from it.
- **Remove with files**: "Remove from downloader" can also delete the downloaded files, defaulting to the client's remove-completed setting. Deletion is refused when the client cannot delete a job's files, an import holds them, or they may be library files. The removal and mark-failed dialogs show a torrent's seed time, ratio and goal.
- **Retry import now**: an automatic import waiting out its retry delay can be run at once, and Manual Import is offered in the same state. A manual import and the automatic import never run against the same download at once.
- Row actions run from least to most disruptive, and both blocklist actions always ask for confirmation.
- A release parked because no download client can take it waits between 15 minutes and 6 hours, growing with its age, before it is submitted again. A release whose download source is gone (HTTP 404 or 410) expires and the next candidate is tried.
- The grab toast shows the release name in full and a View in activity button that opens the title's history with the grab expanded.

## Notifications

- A bell beside the account menu opens the notification panel: the notifications dismissed in the last 24 hours, shown as they appeared, and live library-scan and location-move cards sent to the background. Its badge counts unseen notifications and background tasks.
- The newest 100 notifications per user are kept by the server and show on every device. A restart clears them.
- A running job's notification moves into the panel after six seconds as a live card, and its outcome is listed there instead of popping up.

## Wanted, search and parsing

- Wanted has a Waiting section for monitored movies held on their availability date, with the hold on each row and the Missing list's filters, paging and layouts.
- The release parser is rebuilt and reads known release groups from the reference bundle. RSS and search matching read each candidate's episodes, scene names and season names, settle same-name titles by season and episode fit, and refuse a release when only catalogue order would choose.
- A feed item is not matched to a title whose library disables that indexer, or names categories the item is not filed under.

## Filters

- A condition builder replaces the fixed filters on the catalogs, Discover, Wanted, Calendar and History. It filters on stored values (language, country, studio, network, age rating, quality profile, release group, resolution, HDR, audio codec), dates (release, digital release, first aired, episode aired, added; judged by the viewer's local day), text (title, path, release group, file name), sizes and counts, certification level, ratings per source, and season and episode monitoring. Calendar also filters by premiere, finale and special.
- Filters can be saved, renamed, updated and deleted per page, up to 200, and one can be a page's default. Settings > Profile lists them, and they are included in backups.
- Rating sources show their logos in the source picker.

## Interface

- Settings > Profile has a style choice beside the palette: Standard, Square or Glass, saved for the account on every device. Glass uses translucent, blurred panels, a floating sidebar, frosted dialogs and menus, and a wallpaper behind the app.
- New palettes: Terminal, Arctic and High contrast in every style; Dune, Sequoia, Dusk and Lagoon, and the neon Psychosis, Neon, Reactor, Acid and Synthwave with Glass. The neon palettes draw a slowly drifting honeycomb wallpaper that stops when reduced motion is requested and pauses while the window is not in front.
- The app starts in the last appearance it loaded, so it no longer flashes the default palette on load.
- Every page shares one page header, settings pages share one panel style, and data tables share one frame. Page tabs sit in one centred tab strip.
- The sidebar lists sub-pages with icons under their entry, and the sidebar and catalog side panels show scroll hints.
- The catalog side panel is split between the filters and Discover, each scrolling on its own.
- The poster view has a selection checkbox, so the bulk monitor, edit, rename and move actions work there.
- The catalog sort is saved per facet and per kind of device.
- Settings lists carry their create button in the list's header, and Scan library sits in the library settings footer. A quality profile or lifecycle rule can be opened from a link.
- Consecutive episodes of a season released on the same day share one calendar entry, such as S6E1-10. The month calendar fits more on each day, and a day's full list opens inside the calendar.
- The dashboard's storage ring shows each root folder's share of its disk.
- The Mattermost notification plugin shows its logo.

## Setup and tours

- Fresh and import setup open with an Appearance step (style and palette), then a Privacy step with the Personalized discovery, srrdb.com filename recovery and TheDiscDB lookup switches. Each switch says what it sends and what it does not. New installs start on Glass.
- Each tour step lights the menu entries that lead to its page, opens the page and points at the card or control that matters. The onboarding tour ends by opening search.
- The 0.24.0 tour shows additional quality profiles, saved filters, poster overlays, transcoding where it is offered, jobs in Activity, the notification panel and the new styles and palettes.

## Translations

- Eleven new interface languages: Danish, Finnish, Greek, Hungarian, Norwegian Bokmål, Polish, Romanian, Serbian, Swedish, Turkish and Ukrainian. The same eleven can be chosen as metadata languages.
- Choosing the interface language in Settings > General also offers to apply it to metadata when the two differ.

## Media servers, rules and diagnostics

- Media-server playback tracks seasons as well as episodes and titles.
- A tracked rule pack member that reads a tag filter, such as the TRaSH Guides locale packs, can be limited to chosen title tags. The choice survives pack updates.
- The rule builder refuses text conditions over 1024 bytes or with surrounding spaces.
- Bad-media reports sit in the request queue beside title requests, with a type filter.
- The diagnostics bundle replaces title, release and file names with `<name-N>` stand-ins that keep the extension and part or volume markers, derives each indexer's health from its state and recent searches, and reports the open-file limits.
- Backups include additional quality profile settings, saved filters, encode sources, rule pack dismissals and reference data.

## Platform

- Remote SSH tunnels support ML-KEM key exchange and `ssh-mldsa44-ed25519` keys, and check the host key again on rekey.
- Windows release builds are signed. macOS disk images are signed with a Developer ID and notarized.
- Built-in Newznab and Torznab plugins 3.2.3.
- Plugin notifications carry `quality_profile_name` and the title's `release_date`, `runtime_minutes`, `studio`, `network` and `content_status`.

## API changes

- `UiThemeValue.PRIDE` is removed.
- `reassignEpisodeFile` no longer promotes an additional file; `promotedFileIds` is always empty.
- Searches and grabs that name no quality profile key reach every enabled profile of the title. Mutations that take a profile key refuse a key the title or library does not have (`PROFILE_SLOTS_INVALID_KEY`, `PROFILE_SLOTS_UNKNOWN_KEY`, `PROFILE_SLOTS_KEY_MISMATCH`).
- `submitMediaIssue` from a user with Manage Titles with `RECYCLE_AND_SEARCH` must carry `previewFingerprint` from `mediaFileBadRecyclePreview`, or is refused with `MEDIA_RECYCLE_CONFIRMATION_REQUIRED`.
- Wanted lists availability-held movies under the new `AWAITING_AVAILABILITY` kind with `movieAvailability`.
- New arguments: `deleteDownload(removeData)`, `recentJobRuns(filter, before)`, `wantedItems(titleFilter, itemTypes, excludeItemTypes)`, `calendarEpisodes(filter)`, `titleHistory(titleFilter)`, `setTrackedRulePackSettings(tagFilters)`.
- New job run states `PAUSED`, `CANCELLING` and `CANCELLED`, the `pauseJobRun`, `resumeJobRun` and `cancelJobRun` mutations, and `failedJobRuns` with `dismissFailedJobRuns`.
- `deleteMediaFile` takes `disposal` (`PERMANENT` or `RECYCLE`, default `PERMANENT`), and `deleteMediaFilePreview` reports `recycleBinEnabled`. A recycle is refused when the bin is off (`DELETE_RECYCLE_BIN_DISABLED`) or was turned on or off after the preview (`DELETE_RECYCLE_BIN_CHANGED`).
- Storage roots carry `capacityCaveat`; `scriptInterpreterAvailability` reports which script interpreters the host can run.

## Fixes

- Changing a series or anime title's monitor type in Edit applies it to existing seasons and episodes.
- A leading `[4K]` tag on a single anime episode reads as 2160p.
- A number in a series title is no longer read as an absolute episode number.
- Unknown-age pending releases move to review on Postgres.
- Migration 0019 completes on Postgres instead of being deferred on every start.
- A Weaver or TorBox torrent grab is found by its download id.
- A multi-episode upgrade keeps the primary role for every episode it replaces.
- A movie whose only file is an alternate cut counts as present in the catalog.
- An import into a union or FUSE mount (Unraid user share, mergerfs, sshfs) no longer fails when the folder reports new device or file numbers during the copy.
- A download whose file is already in the library no longer shows an import error.
- A finished private TorBox torrent held for seeding is polled until TorBox drops it, and stopping seeding on a finished TorBox fetch no longer retries forever.
- A restored recycled relative link points to the right target in its new folder.
- An episode restored into a Community numbering season gets the name for its layout numbers.
- Pairing a series movie with a movie title checks that title's bad files first.
- A bulk delete of two film files of one series confirms both.
- Owed playback evaluations are kept when the rule list cannot be read.
- Writes from RSS sync, the wanted walk and the download poller no longer stall other writes on SQLite.
- A metadata language refusal names every metadata language.
- Artwork processing no longer runs more image workers than the host has cores.
- Progressive JPEGs with a sampling layout the decoder cannot handle no longer crash Scryer; they are refused with `MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED`.
- Bundled images, avatars and links load when Scryer is served under a base path.
- Header and requester avatars load on instances that require authentication.
- Importing rules from Sonarr or Radarr works on instances opened over plain HTTP.
- The all-libraries option in the delay profile library picker keeps every library checked.
- Calendar filter groups and the search panel's tabs wrap instead of overlapping or cutting off.
- Recycle bin reasons, media info scan status and track roles are translated.
- Light palettes keep title headers and filter tabs readable.
- A season pack subtitle archive yields the requested episode, matched by season and episode, community or absolute numbering. A pack without that episode is refused (`ARCHIVE_SUBTITLE_NOT_FOUND`) instead of yielding its largest file.
- A subtitle keeps its file permissions when its timing is corrected, instead of becoming readable only by the account Scryer runs as.
