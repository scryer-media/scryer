# Scryer 0.24.2 release notes

These changes are relative to v0.24.0. Version 0.24.1 was tagged but never published; this release carries everything prepared for it.

## Highlights

- **Import from optical discs**: films and episodes can be imported from Blu-ray, UHD Blu-ray and DVD discs in the drive of a transcode worker, with the disc's menus, previews and episode suggestions shown in the import. Disc import is off by default.
- **Network shares without mounting**: Scryer connects to an SMB share on a NAS or another computer itself, and the share can hold libraries and downloads like any folder.
- **Single sign-on and permission groups**: an OpenID Connect provider can sign people in, permission groups share access between users, and each API key carries its own permissions.
- **Subtitle language profiles and a Wanted list for subtitles**: ordered languages with audio conditions and a cutoff, set per library or title, and a Wanted > Subtitles tab of the files missing a wanted language.
- **Subtitle tools**: subtitles can be uploaded, viewed, shifted and re-synced with a preview, and a subtitle chosen below a full match is upgraded when a better one appears.
- **Files page**: every media file of a media type in one table with filters, sorting and saved filters, and deletion of up to 500 files at a time.
- **Discovery suggestions made on your own server**: "Because you watched" rails and the order of personal rails are worked out by your Scryer instance from the watch history it already holds. Watch history is never sent anywhere: not to the metadata gateway and not to any other service. Finished movies are left out, and "Not interested" is kept for each user on your server.
- **Discovery title panel**: a card opens in a side panel with the reason for the suggestion, where to watch, the trailer, cast and collection.
- **Scryer on a phone**: tables, filters, dialogs, the calendar, the dashboard, setup and Manual Import are laid out for small and touch screens.
- **Item menus**: titles, files, releases, downloads, requests and most other rows have a menu on right click, a held finger or a more button, and Shift+click ticks a range.
- **Choose which features Scryer shows**: Settings > General has a Features switch for subtitles, poster overlays, transcoding, post-processing, lists and proxies, and setup asks which media types and features to show.
- **Transcoding on this machine is one switch**: turning it on installs the transcode worker and ffmpeg together. Workers can be paired with a six-digit code, each worker can keep its own schedule, and interlaced sources are encoded instead of refused.
- **An interface for people who request titles**: users whose only permission is to request land on Discovery with a menu of Discover, My Requests and Profile.
- **Adult content switches**: one for the instance and one for each user, both off by default.
- **Anime by AniDB or MyAnimeList id**: a folder or search that carries one of those ids can add an anime series that exists only there.
- **Native Newznab and Torznab**: both run in Scryer itself instead of bundled plugins, and an indexer can have daily request and grab limits.
- **Weaver links with OAuth**, and **stalled torrent recovery**, which is off by default.

## Upgrade notes

- **Everyone signs in again once after the upgrade.** A user's permissions are now looked up on every request instead of being fixed when they sign in, so a permission or group change applies at once and no longer signs the user out.
- **The database upgrade converts stored data.** Title settings move out of the tags column into their own columns and rows, and acquisition options, discovery content ratings and indexer data are converted the same way. On SQLite one step rewrites the history table. The start-up upgrade screen names the running step and shows its row progress. When some old tags cannot be fully carried, the log names up to the first 50 titles.
- Three passes run in the background after the first start: compressing stored rule sources, recording the audio languages of files already analysed, and moving failed analysis attempts to their own table. An interrupted pass continues at the next start.
- Compiled plugin code is cleared once and rebuilt as each plugin next loads.
- **Archival quality now caps automatic upgrades.** Automatic grabs and imports no longer replace a file with one above the quality profile's archival quality. Manual and forced grabs and imports are not capped, and a first grab for something missing is not capped.
- **Subtitle upgrades are on by default** for 7 days after a download. They replace a file only while the recycle bin is on.
- The saved subtitle languages become the default subtitle language profile. The hearing-impaired setting becomes a mode per language: off becomes Exclude, on becomes Require.
- **Transcode workers connect through Scryer's web address.** The separate worker listener and the variables `SCRYER_TRANSCODE_LINK_BIND` and `SCRYER_TRANSCODE_LINK_ADDRESS` are removed, and no other port is opened. Workers older than 0.2.7 cannot connect until they are updated and enrolled again. While transcoding is on Scryer announces itself on the local network as `_scryer._tcp` over mDNS; "Announce Scryer on the local network" in Settings > General is on by default.
- **The transcode worker is no longer part of Scryer's executable.** An install that already transcodes on its own machine downloads the managed worker after the upgrade, and no local worker runs until it is installed.
- Any host can run local transcoding. 0.24.0 refused hosts with 8 GiB of memory or less, or four cores or fewer.
- **Newznab and Torznab are part of Scryer** and no longer update from the plugin catalog. Existing indexers, credentials and limits are kept. An installed override of a built-in indexer that this version cannot use goes back to the built-in at start-up. An install that had taken a catalog update of Newznab or Torznab is handed back to the built-in once at start-up: the installation keeps its enabled switch, and its indexers, credentials and limits are untouched. A build the operator uploaded stays.
- An indexer is left out of a media type's background searches after 25 different titles in a row with no results, for 6 hours. In 0.24.0 it was 5 titles and 24 hours. An indexer that has returned a usable result for a media type is no longer left out of it.
- **Existing API keys keep their owner's full access and MCP use.** New keys get chosen permissions, never hold Manage Users or Manage Permissions, and cannot use MCP unless that is turned on for the key.
- **User management follows rank.** Someone who manages users can change, sign out, delete or reset the credentials of only users who hold no more than they do, and can give no permission they lack themselves. The same holds for permission groups and their members, and for sign-in settings that would give or take access.
- A Plex sign-in to an account that has a passkey or an authenticator app asks for it, as Jellyfin and Emby sign-ins do.
- The desktop app keeps a separate browser profile for a server it did not start. People who run their own server beside the desktop app sign in once more.
- A plugin's own HTTP requests to Scryer need an API key or a session, also where local addresses skip the login.
- Uploading a plugin file over a plugin installed from a catalog or repository needs `replaceOtherSource`, and is otherwise refused with `PLUGIN_UPLOAD_REPLACES_OTHER_SOURCE`.
- **File uploads to `/graphql` need a header.** A multipart request without `x-graphql-turbo-preflight` is refused. JSON request bodies are limited to 64 MiB.
- Existing installs keep every feature shown. New installs start with Transcoding, Post-processing and Proxies turned off under Settings > General > Features.
- Finished movies from a linked media server are left out of a viewer's personal suggestions by default ("Hide what I have watched"). This is decided on the instance; watch history is not sent anywhere. Discovery leaves low-rated titles off its rails.
- Titles marked "Not interested" move from the browser to the server. A list an earlier version kept in the browser is imported once.
- Discovery's "All-Time Favorites" rail is named "Streaming Favorites".
- Rule set history keeps the source text of the newest three versions of each rule set. Older entries keep who changed what and when, and existing history is trimmed on upgrade.
- Automatic imports whose download is gone expire after the history retention period (`IMPORT_DOWNLOAD_NO_LONGER_TRACKED`). None expire while history is kept forever, and no file is deleted.
- A scheduled run that finds nothing to do no longer adds a row to job history.
- Removing a file's record while keeping the file no longer changes monitoring.
- Commentary tracks no longer satisfy a wanted subtitle language.
- Weaver OAuth links are not restored from a backup; a restored instance is linked again.
- `SCRYER_RESIZE_KERNEL` is no longer read.
- Plugin SDK 3.24.0. Plugins built against earlier 3.x SDKs still load.

## Optical disc import

- Films and episodes can be imported from Blu-ray, UHD Blu-ray and DVD discs in the drive of a transcode worker: Scryer's own worker, an enrolled remote worker or an SSH host.
- The Transcoding page has an Optical discs tab with two switches, both off by default: "Import from optical discs" and "Eject after reading". Each worker has its own disc reading switch, on by default.
- Discs are read with libdvdcss, MakeMKV or FreeMKV. A read tries libdvdcss first for a DVD, then MakeMKV on a worker that has a registration, then FreeMKV. An import can name one reader instead, and then only that reader is tried. libdvdcss is built into the worker, reads DVDs only and needs no key file or registration. A MakeMKV registration key can be saved in Scryer and handed to workers; it is stored encrypted and never returned.
- Operators can upload their own disc key files, up to 16 files of 256 MiB each. Workers fetch them only while disc import is on and the worker reads discs.
- Activity has an Optical discs page that lists drives and disc imports, and the navigation badge counts discs waiting to be imported.
- The quality profile decides what is made: with a transcode profile each chosen title is encoded, and without one it is copied into Matroska.
- Scryer reads only the chosen titles when they hold less than 80% of the disc's title data and the worker can do so. Otherwise the whole disc is read.
- When the reading worker can make the chosen titles, the disc stays on that worker and only the finished titles are sent to Scryer. A worker that can copy but not encode sends the titles' streams for another worker to encode. When the disc has to be sent, the import says why.
- **Menus and previews**: disc menus are drawn in the import with each button linked to the titles it plays, Blu-ray Java menus included, and can appear before the read ends. Titles can be previewed with stills, chapter frames and short clips, up to 64 clips and 2 GiB per import.
- **Series discs**: episodes are suggested from TheDiscDB (Blu-ray, while the TheDiscDB lookup setting is on), the text of the disc's menu, and menu links that spell out an episode number. Nothing is assigned until it is accepted. A play-all title can be offered as its separate episodes, and one long title can be split into episodes by its menu or its chapters. One disc title can be assigned to several episodes of a season and is placed as one file for all of them. An import takes up to 64 titles with up to 64 episodes each.
- The questions an import will ask, such as what to do with existing files, can be answered before the read starts. The dialog warns when transcoding is paused or the worker is outside its schedule.
- **Reads resume.** Files arrive in 4 MiB chunks checked with BLAKE3, and a later run asks only for the missing chunks, also after a restart or on another worker. A read whose reader fails is tried up to three times, then paused with the reason until it is started again or cancelled.
- A disc taken out during a read does not end the import. The read waits and continues when the same disc returns; another disc in the drive is not read (`OPTICAL_ANOTHER_DISC_IN_DRIVE`).
- A title that plays a file the reader could not read whole is held with the files named; the disc can be read again or the read accepted. Each title of a whole-disc DVD read is judged on what was read: scrambled, incomplete and damaged titles are refused with a reason, and one that cannot be judged is held (`OPTICAL_READ_UNVOUCHED`). A title that cannot be offered is listed with the reason.
- Scryer's copy of a disc is removed 7 days after the last action on its import, which then ends with `OPTICAL_COPY_EXPIRED`.
- Reading discs, showing menus and making previews need Scryer's own ffmpeg on the worker. A worker with another ffmpeg reports `OPTICAL_WORKER_FFMPEG_UNSUPPORTED`.
- Audio CDs and other non-video discs are shown as "Not a video disc" and are not imported.
- The settings, key files and worker switches need the system settings permission. Importing needs the library's Resolve Imports permission.

## Downloaded disc folders

- A DVD folder download is imported like a Blu-ray folder: the film's title is copied into one Matroska file by a Remux profile. AC-3, DTS and MPEG audio are copied, DVD LPCM becomes FLAC, and subtitles stay VobSub.
- A DVD whose play order cannot be worked out is held as unclear, naming the title, unless a disc lookup names the film. HD DVD folders are refused with `IMPORT_DISC_FORMAT_UNSUPPORTED`.
- Manual import shows play-all titles, the titles split from them, and chapters.
- New hold reasons: `TRANSCODE_JOB_DISC_VIDEO_NOT_CARRIED` and `TRANSCODE_JOB_DISC_AUDIO_NOT_CARRIED`.

## Transcoding

- **One switch for this machine**: turning local transcoding on installs the transcode worker and ffmpeg, and turning it off returns local jobs to the queue, stops the worker and removes both. The page asks for confirmation each way. One automatic update setting covers the worker and ffmpeg; it is on by default and stays off where it was turned off.
- **Pairing by code**: a worker that knows only Scryer's web address asks to connect and appears under "Waiting to connect" with a six-digit code. An administrator who sees the same code on the worker approves or denies it. Up to eight workers wait, for five minutes each. An approved worker that has not connected yet is listed as approved and waiting.
- **Schedules per worker**: each worker follows the instance schedule (the default), keeps its own weekly windows, or is always allowed. The pause switch still holds every worker.
- Scryer's own worker can be restarted from the Transcoding page and, in the desktop app, from the tray menu, which asks first when a transcode is running.
- **Interlaced sources are encoded.** The worker samples the pictures: hard telecine is restored to film rate, interlaced or mixed pictures are deinterlaced at field rate, and progressive or soft-telecined video is left as it is. The Transcode info record shows what was found under "Interlacing". `TRANSCODE_JOB_SOURCE_INTERLACED` now applies only to Expert encodes and to sources without a known duration.
- Film-rate sources are encoded at an even 24000/1001 on workers that support it, and the record says when that was not done and why.
- A worker that is still checking its hardware shows as starting up and gets no jobs until it is done. Joining pieces shows its progress.
- An enrolment names Scryer's web address: the public URL when one is set, else the address the request reached Scryer at. Where Scryer cannot tell its address, no enrolment string is issued.
- A managed worker older than the release this Scryer needs is not started (`TRANSCODE_MANAGED_WORKER_OUTDATED`).
- Starting a comparison of a file whose media type is turned off for the instance is refused with `FACET_DISABLED`.
- Transcode profile text for discs reads "Blu-ray and DVD discs".
- The dashboard has optional panels for transcoding and disc reading.

## Network shares

- Settings > Security has a Network shares section. Adding a share searches the network for file servers or takes a typed address, then asks for an account or guest access and a share. "Require an encrypted connection" is off by default.
- Each share shows its free space and whether its connection is encrypted, signed or unprotected. Account names and passwords are stored encrypted.
- A share appears under `/smb/<server>/<share>` and can be chosen in folder pickers like any folder, as a library root or a download location. Scans, imports, media analysis and restores work on it.
- A copy within one share is made by the server where the server supports it, and the import records `SERVER_COPY`.
- A share that is away is reported as not connected instead of its files being treated as missing. The health check reads share roots and reports `FS_SAFETY_NETWORK_SHARE_*` problems.
- Not available on a share: archive extraction (`IMPORT_ARCHIVE_SOURCE_ON_NETWORK_SHARE`), script files, subtitle sync and folder consolidation (`LOCATION_CONFLICT_NETWORK_SHARE_UNSUPPORTED`). Links are neither followed nor made.

## Sign-in, permissions and API keys

- **Single sign-on**: an administrator can set up one OpenID Connect provider under Settings > Security. None is set up by default. People are matched to accounts by the provider's subject, linked from their own profile after a password check, or linked with a one-time link. Giving new people an account and starting groups is off by default.
- Provider groups can map to Scryer groups. Each sign-in changes only the memberships the provider granted; memberships set by hand are not touched. A required group can keep others out.
- The provider can confirm a protected settings change, and can end Scryer sessions through `POST /auth/oidc/backchannel-logout`.
- **Permission groups** in Settings > Users: a member holds what its groups grant on top of its own permissions. A group only adds access.
- **Rank in user management**: changing, signing out, deleting or re-credentialing a user needs the caller to hold at least what that user holds, and nobody can give a permission they lack. Permission, group and membership edits follow the same rule, as do changes to single sign-on and media server sign-in that widen who is let in or what they get. Refusals carry `SECURITY_TARGET_OUTRANKS_ACTOR` and `SECURITY_GRANT_EXCEEDS_ACTOR`.
- **API key permissions**: each key has its own permissions, chosen from what its owner holds, and a separate switch for MCP use. A key can do only what both the key and its owner currently allow. An existing full-access key can be limited; a limited key cannot become full again.
- MCP refuses a key without MCP use with HTTP 403 and `HTTP_MCP_API_KEY_NOT_ALLOWED`.
- Password changes, "sign out everywhere", and disabling or deleting a user still end that user's sessions at once. Changing your own password or removing a paired device also closes that user's open live connections, and a live connection closes when its session expires.
- A Plex sign-in asks for the account's passkey or authenticator app when it has one. It never asks an account without one to enroll.
- With form login on, changing or deleting a user is refused when it would leave no administrator able to sign in.

## Subtitles

- **Language profiles**: an ordered list of languages, each with an Audio condition (Always, Skip when the audio is in this language, Only when the audio is in this language), and a Cutoff (Want every language, Any one language, or one named language). A title uses its own profile, else its library's, else the default. The default profile, and a profile in use, cannot be deleted.
- **Wanted > Subtitles** lists monitored files missing a wanted language, filtered by library, type and OCR state, with Search selected and Search all. Search all covers the first 1,000 files of the list in the background. Only libraries whose subtitles the viewer may manage are listed.
- **Hearing-impaired mode per language**: Exclude, Accept or Require. A language can be wanted both full and forced.
- "Count embedded image subtitles", on by default, decides whether PGS and VobSub tracks satisfy a wanted language.
- **Subs folders**: subtitles in a Subs folder are found when named after the video, in a folder named after it, or by language alone when the video is the only one. A linked subtitle beside a linked video is accepted. Renames move these subtitles with their video, and deleting a video removes its recorded Subs subtitles; the target of a link is never touched.
- **Subtitle upgrades**: a subtitle Scryer chose below a full match is searched again every 12 hours and replaced by a clearly better one, with the old file going to the recycle bin. "Upgrade subtitles that are not a full match" is on by default, and "Search for upgrades for (days)" is 7 by default, 1 to 30. Subtitles that were picked, uploaded or edited by hand are never replaced.
- **Upload subtitle**: SRT, ASS, SSA and WebVTT up to 8 MiB. An upload never replaces an existing subtitle.
- **View, Shift and Re-sync**: a subtitle can be shifted by up to 10 hours either way, or re-synced against an audio track, another subtitle or an embedded track. Each is previewed before Apply; the old file goes to the recycle bin and the result is marked "Adjusted". Both are refused while the recycle bin is off (`SUBTITLES_APPLY_RECYCLE_BIN_UNAVAILABLE`).
- **Text subtitles from image subtitles**: with an OCR plugin installed, "Make subtitles from image subtitles" reads PGS and VobSub tracks in Matroska files, `.sup` files and `.idx`/`.sub` pairs and saves an SRT marked "Generated". It can also run by itself, off by default: new and upgraded files are read at once, and files already in the library in a nightly Image Subtitle OCR job that starts at 01:00 and runs up to 5 hours by default.
- With a cleanup plugin installed, "Clean downloaded and uploaded subtitles" (off by default) and a "Fix OCR errors" tool with a preview correct recognition errors in SRT files.
- The automatic search reads a stored list of files missing a subtitle instead of walking every title, and stops once a profile's cutoff is satisfied.
- Downloaded subtitles in a legacy code page are saved as UTF-8 when the encoding is detected with certainty. Existing files are not rewritten.
- A download never overwrites a subtitle Scryer did not download (`SUBTITLES_EXISTING_SUBTITLE_NOT_DOWNLOADED`), and that is checked before the provider's quota is spent.

## Discovery

- **Title panel**: a card, or the featured title, opens in a side panel with the overview, scores, genres, runtime, studio or network, seasons, external links, cast, a trailer and related titles. The panel says why a title was suggested, lists the other films of its collection, and shows where to watch it (Stream, Rent, Buy) with data from JustWatch. Search results and request rows open titles outside the library in the same panel.
- Cards carry a one-line reason, such as Related to your library, Fans also watch, Same collection, Matches your taste, Popular or New release.
- **Watch history stays on your server.** What you and your users watch is read from your linked media servers into your own Scryer instance and is never sent to the metadata gateway or to any other service. Everything below that uses it is worked out locally, from recommendations the instance already has stored.
- **"Because you watched" rails** are built on the instance from titles each person finished, closest titles first. Personal rails and the featured title rank by what the viewer recently watched, finished or marked as a favourite. Nothing is asked of the metadata gateway to build them.
- **"Not interested" is kept on your server for each user**, the newest 5,000, with Undo and a Hidden titles list with Restore and Restore all. Titles like a dismissed one rank lower.
- **"Hide what I have watched"**, per user and on by default: movies finished on a linked media server are left out of personal rails, Complete the Collection, Top Rated and the featured title.
- **Discovery country** in Settings > General sets the country for discovery lists and where to watch. The default is the United States, the country used before.
- Personal rails leave out titles rated below 6.0, and popular, new and airing rails titles below 5.0. An unknown rating does not count against a title there. Popular rails leave out talk shows, news, soaps and reality television, and new rails keep titles from this year and the last.
- Rails hold up to 24 titles and refill past titles an earlier rail already shows. A personal rail shows at most two titles of one franchise, and adaptations, alternative versions and summaries of a library title are left out.
- New rail "Most Anticipated Anime", which the next anime season joins.
- Media types a user hides, or an administrator turns off, are left out before rails are filled, so rails stay full.

## Library and files

- **Files page** for Movies, Series and Anime: a paged table with filters, sorting, a column picker and saved filters with a default. "Manage files" opens it for one title or season.
- **Delete files in bulk**: up to 500 files of one media type at a time, after a preview. A file that cannot be deleted, or that another title also uses, is left out with a `MEDIA_FILE_DELETE_*` reason. Files go through the same checks and recycle bin as a single delete. It needs Manage Titles on the library.
- **"After deleting a file"**, per media type and per library: Stop monitoring (the default, as before) or Keep monitoring. Delete dialogs have a Stop monitoring checkbox for that one delete, and the Sonarr and Radarr compatible file delete follows the setting.
- **The delete confirmation shows what each choice removes**: the counts and sample paths for Delete and for Delete permanently, and how many files are in the catalog but missing on disk. What is deleted does not change.
- **A switched-off recycle bin stays manageable**: its page lists what the bin already holds, and those items can be restored, removed or emptied. Nothing new enters the bin and no timed purge runs. Restoring over an existing file needs the bin on.
- **Indexer routing per library**: a library inherits its catalog's indexer routing or keeps its own.
- **Anime ids**: a folder or search with an AniDB or MyAnimeList id can add an anime series that exists only there; a folder that cannot be matched yet waits as pending with a `LIBRARY_SCAN_ANIME_*` reason. AniDB, AniList, MAL, Trakt, SIMKL and Kitsu id tags in folder and file names are used for matching, and an id tag outranks a sidecar that carries no id.
- **Monitor Specials** for series, off by default, set for the catalog and per library. A Sonarr import sets it from season 0.
- "Make primary" from an episode's files applies to that episode.
- Season posters are stored and served.
- Watch links for Silo open its own page or app.

## Search, downloads and indexers

- **Stalled torrent recovery**, off by default, in Settings > Acquisition. A torrent Scryer grabbed that makes no download progress for a set time (24 hours by default, 1 to 720) is failed, its release is blocklisted and another is searched for. Only time during which the client reports the torrent as downloading counts. With the client's "Remove failed" setting on, the torrent and its partial data are removed, unless the seeding profile never removes or the client reports the torrent as private.
- **Archival quality as a ceiling**: automatic upgrades stop at the quality profile's archival quality, and a PROPER or REPACK passes only at the same quality. Upgrade searches and the cutoff-unmet view use it when it is below the cutoff. In a season pack, an episode above the cap keeps its library file and the rest imports; a single file above the cap is held for review (`ADMISSION_ABOVE_ARCHIVAL_QUALITY`). An empty Archival quality is saved as unset instead of 2160p.
- **Daily indexer limits**: "Max requests per day" and "Max grabs per day" sit beside the monthly limits. Both are empty by default, which means no limit, and a day is the UTC calendar day. The indexer form's optional fields are under Advanced.
- **Weaver OAuth**: a Weaver download client can be linked with OAuth instead of an API key. Access tokens are not stored, and a link that stops working is shown with its reason. API key clients work as before.
- Download-client plugins can use folders on the host, which allows Torrent Blackhole and Usenet Blackhole clients. A plugin gets only the folders named in the client's own path settings. Such a folder must be an absolute path, may not be a link or be reached through one, and may not lie inside another writable folder of the same client; Test Connection checks this and answers with `INTEGRATION_DOWNLOAD_CLIENT_FOLDER_*` codes. Folder-based clients show no address fields.
- A torrent or NZB too large for one download client's plugin is offered to the next client (`DOWNLOAD_SUBMIT_PAYLOAD_TOO_LARGE_FOR_CLIENT`).
- A Newznab or Torznab feed larger than 50 MiB is refused.
- A search that no indexer answered says why: `INDEXER_SEARCH_DEFERRED` with the wait, or `INDEXER_SEARCH_ALL_FAILED`.

## Imports

- A file whose name carries another episode's title is held for review (`IMPORT_EPISODE_TITLE_NAMES_ANOTHER_EPISODE`).
- In a season pack with fewer videos than the season has episodes, a file running more than 150% of the expected length is held.
- A finished download that cannot be read is reported with its cause (`IMPORT_SOURCE_*`), and an import skipped for lack of space carries `IMPORT_DISK_FULL`.
- Where no hard link is possible, a source that is not needed afterwards is renamed into place instead of copied.
- A file a download client reports from inside a library or a recycle folder is never moved. One cataloged for another title, or inside a recycle folder, holds the import with a reason; one inside a library that is not cataloged is linked or copied, so the original stays.
- **Sonarr and Radarr imports**: a title with no folder on disk yet, usually one not released, is added with Arr's monitored state instead of being dropped. An import sets monitoring only on the titles it brings in; titles already in Scryer keep their title, season and episode monitoring, on a first import and on any later one.
- Manual Import lists have select all on small screens, and the episode picker opens as a bottom sheet on phones.

## Rules and requests

- Scoring rules can read `input.release.info_hash`, `input.release.tracker` (`animebytes` or `nyaa`) and `input.release.tracker_torrent_id`. The rule tester accepts an info hash and a details URL.
- An installed rule pack, or single rules in it, can be limited to chosen media types.
- **Request-only interface**: users whose only permission is to request titles land on Discovery and get a menu of Discover, My Requests and Profile. Search, Discovery and the request dialog show how their own requests stand.
- Request decisions, wanted decisions and the reasons a request is held are shown in words.
- Modify request offers "Keep for" and the required and preferred audio languages, as the request dialog does. Cancelling a request asks first.

## Adult content

- "Allow adult content" in Settings > General and "Show adult titles in Discovery and search" in Settings > Profile are both off by default. Adult titles appear in Discovery, search, lists and unmatched-scan candidates only when both are on. The profile switch is refused while the instance does not allow it (`SETTINGS_ADULT_CONTENT_NOT_ALLOWED`).
- Titles already in a library and requests for a title by its id are not affected, and a library scan still matches the operator's own folders.

## Poster overlays and artwork

- New badges and conditions: Genre, Content rating, Network, Studio, Streaming original, Aspect ratio, Frame rate and Bit depth, and conditions on Original language, Country, Tag and List. Posters whose template uses none of these are not redrawn.
- Resizing artwork takes far less memory, most of all for progressive JPEGs and AVIF.
- An AVIF image that would need more than 512 MiB to decode, or 128 MiB on a small host, is refused before it is decoded.

## Settings and setup

- **Features** in Settings > General: a switch each for Subtitles, Poster overlays, Transcoding, Post-processing, Lists and Proxies. A feature turned off leaves the menus, pages and search for every user. Its settings and data are kept, and anything already set up keeps running. While Transcoding is off there, new workers cannot ask to connect and Scryer does not announce itself.
- **Setup** has a "Choose what you see" step after the appearance step, for media types and features. Later steps follow the media types left on.
- Setup suggests library folders only inside the container image; elsewhere they are left for the operator to choose.
- Backups include permission groups and their members, single sign-on settings, network shares, daily indexer limits and disc imports. Disc key files are listed by name, size and digest, without their contents.
- The diagnostics bundle lists each worker's schedule and the stalled torrent settings, and the health check reports problems with a Weaver link.

## Interface

- **Item menu** on right click, a held finger or a more button, for titles, series pages, Activity, files, release results, Wanted, requests, Discovery, lists, the dashboard, settings, history, jobs and search. The menu of a ticked row has the bulk actions, and Shift with right click opens the browser's own menu.
- Shift+click ticks every checkbox between two clicks.
- **Phones**: tables become stacked rows, filters open as bottom sheets, the back button closes dialogs, dialogs stay above the keyboard, buttons and checkboxes have larger touch areas, and details that needed a mouse are shown on touch screens.
- The installed web app has a Refresh button, an iOS start screen and a status bar that matches the palette.
- A notice offers a reload when a new version of Scryer is running.
- Calendar entries without a file are coloured Missing, Airing today, Not aired or Not released.
- An expanded history event is told in words: its episodes by name, and the quality, release group, audio languages, size, protocol, scores and paths in place of the raw record. A seeding event names what happened to the torrent in the download client and why.
- Each action has one icon across the app, and loading is shown with new animated marks.
- The library graph stays responsive while it lays out.

## Plugins and MCP

- Plugin contracts: indexer 1.3, archive 1.3, subtitle 1.2, download client 1.1, list 1.1 and notification 1.1. Components built for earlier contracts run as before.
- Subtitle plugins can read image subtitle streams, declare files for Scryer to download and verify, and clean recognition errors in text.
- Large torrent and NZB files stay in Scryer instead of being copied through the plugin, for plugins that support it. Idle indexer plugins are released from memory after two minutes and started again when needed.
- A plugin that cannot run is refused with a code: `PLUGIN_ARTIFACT_NOT_COMPONENT`, `PLUGIN_WASI_VERSION_UNSUPPORTED`, `PLUGIN_WASI_FILES_UNSUPPORTED`, `PLUGIN_HELD_PAYLOAD_NOT_DECLARED` or `PLUGIN_HELD_PAYLOAD_NOT_IMPORTED`. An upgrade of Newznab or Torznab from the catalog is refused with `PLUGIN_BUILT_INTO_HOST`.
- Within a plugin family, a provider name belongs to the installation that holds it. Another plugin that claims the name is refused or held back with `PLUGIN_PROVIDER_NAME_TAKEN`, on upload, install, upgrade, enabling and start-up alike.
- **MCP**: `list_operations` takes an optional `query` and returns the ten best matches. With `uncatalogued: true` it also returns matching root fields that no catalog operation covers, and `describe_operation` takes `field` to describe one (`HTTP_MCP_FIELD_UNKNOWN` for an unknown or denied field). `HTTP_MCP_RESULT_TOO_LARGE` names the operation's paging variables, and confirmation summaries show a list of more than 20 items as its count and first five.

## Fixes

- Members who can only view and request can open title pages, and people who may only request can open a film's details.
- Work that was already queued reads its user's permissions again before it runs, instead of keeping the ones held when it was queued.
- An import that upgrades a file starts the on-import subtitle search.
- The subtitle search for a series file asks for the episode it is linked to instead of falling back to its release name.
- Media servers are given the path of a downloaded subtitle, so they refresh the right item.
- The "No subs" badge is hidden when a file has external subtitles.
- A two-episode file that replaces a one-episode file becomes primary for the other episode too when that episode has no primary file, so it is no longer treated as missing and grabbed again.
- An episode's cutoff is judged by its own primary file.
- Saving a library's settings keeps its indexer and download client routing when the save does not mention them. A Sonarr or Radarr import into an existing library no longer resets them.
- Changing one setting of a title saves only that setting; a scan, a numbering switch, a lifecycle rule or an options edit no longer brings back a deleted or renamed label.
- A title that already has more than 50 labels can be saved.
- Bulk switch-off of a quality profile turns off the profile that is on.
- A `.strm` file no longer keeps media analysis from counting as current.
- The cleanup of emptied folders after a rename keeps a library root that sits inside a title folder.
- Undoing an interrupted conversion of a linked title folder runs only while the folder still has the shape Scryer made; anything else is kept.
- Anime folder matching and Fix Match look through every series.
- Dotted folder names are read in full, and an ampersand in a name matches the word for "and" in that name's language.
- A part of an episode title in parentheses is no longer read as the release group.
- The number after a dash is read as the episode when the anime's alias itself ends in a number, and a tight number range after a known title stays a range.
- The text search runs when every result of the ID search is blocklisted.
- A community-numbered season is searched without the year in the title's name.
- An import-blocked download that was removed from its client, and whose folder is gone, no longer stops its title from being searched.
- Wanted, Upgrades and Cutoff no longer show 0 indexers covered and "Queued" for items already searched.
- Indexers are no longer left out of background searches for a media type they have carried before.
- A Prowlarr indexer no longer stays on cooldown for the whole wait Prowlarr gave after Prowlarr has it working again.
- Results from Cardigann indexers reach indexer clients with the standard numeric category ids.
- Uninstalling an override of a built-in indexer keeps its indexers, and a disabled override no longer brings the built-in back on restart.
- After Weaver refuses an expired event position, Scryer follows the queue again instead of reconnecting with the same position.
- Manual Import queues only the ticked files when any are ticked, and its file list scrolls between a fixed header and footer.
- One torrent grabbed for two titles imports into each title.
- A grab repeated after a restart cut its import short imports again.
- A destination folder that moves during placement is named (`IMPORT_DESTINATION_PARENT_CHANGED`) and the import is tried again.
- Season pack files that drop the title's apostrophe are matched.
- A file is called dual audio only when it has two audio languages.
- A Sonarr or Radarr import refreshes the plugin catalog when a plugin it needs is missing from it.
- Seasons asked for in one Advanced request are approved and rejected independently, and approving a season leaves the title's monitored state as it was.
- A lifecycle rule that never acted can be deleted.
- Two lifecycle rules that add and remove the same tag no longer cancel each other while one of them is being carried out.
- A rule that fails no longer affects the next rule's input.
- A kept transcode is matched to its original by more than its size.
- An E-AC-3 Atmos track is no longer converted to Opus without a notice when the file's analysis came from an older version; such files are analysed again before a transcode is planned.
- Files analysed before 0.23.2, or whose earlier analysis attempt failed, are no longer refused a transcode.
- A recycle bin purge goes on past an expired entry it cannot remove, and a restored link that leads through a linked folder keeps its path.
- Complete the Collection lists only films that share a collection with a library title.
- Importing many titles at once stays under the metadata gateway's request limit. A title search the gateway turns away for a moment fails as temporarily unavailable instead of not found.
- The combined rating reads out of ten everywhere, and a source that has not rated a title no longer shows a score of zero.
- Adding a monitored title says an automatic search is queued only when an indexer is enabled.
- A Plex connection made by signing in to Plex receives poster overlays.
- Emby avatars are shown only as PNG, JPEG, WebP or GIF; any other type shows the initials.
- Declined and cancelled requests are no longer shown as kept forever, and the Requests count includes requests that arrive close together.
- Changing a download client's type starts with a blank address and the new type's port, and a blank required field is named before anything is sent, for download clients and indexers alike.
- Plex plays of items since deleted no longer fail the read of who watched what.
- A notification subscription's media types are saved and shown.
- Title artwork is fetched again after a restore.
- The Radarr `moviefile` endpoint takes up to 1,000 `movieId` values instead of reading only the first.
- The compatibility API's download client list follows the routing a grab uses, and the `Location` header of a started command keeps the base path and scope.
- A portable Windows upgrade no longer fails when the executable and the data directory are on different drives, and a rolled-back upgrade no longer leaves a copy of the new executable behind.
- Scripts start without access to Scryer's own input.
- A date without a time no longer shows a day early west of Greenwich.
- Toasts no longer cover or close dialogs.
- Titles open at the top on narrow screens, and the grid keeps its scroll position.
- Active imports show at every window width on Activity.
- The release year filter can be moved again when both years are the same, and an empty Exclude filter list can be closed.
- Each "Official only" plugin filter has its own checkbox, and a plugin setting that is a note is shown as text.
- The script editor reads the whole script before it offers completions.
- The page asks for a sign-in when its live connection is refused for an ended session.
- The setup summary shows what was saved, and skipped steps as skipped, also after a reload.
- Many leftover English labels, statuses, reasons and job schedules are translated in every language.

## Integration changes

For scripts, API clients, plugins and anything else that talks to Scryer.

### Environment variables

- Removed: `SCRYER_TRANSCODE_LINK_BIND` and `SCRYER_TRANSCODE_LINK_ADDRESS`. Transcode workers connect through Scryer's web address and no other port is opened.
- No longer read: `SCRYER_RESIZE_KERNEL`.
- No variable was added for operators.

### HTTP and connections

- JSON request bodies on `/graphql` are limited to 64 MiB.
- A live GraphQL connection closes when its session expires or ends, including after the user's own password change.
- New endpoints: `POST /auth/oidc/backchannel-logout` for a single sign-on provider, and `POST /api/optical/key-files?name=`, which takes a disc key file as the raw request body.
- Existing API keys keep their owner's full access and MCP use. A new key holds only the permissions chosen for it, and MCP refuses a key without MCP use with HTTP 403 and `HTTP_MCP_API_KEY_NOT_ALLOWED`.
- While transcoding is on, Scryer announces itself on the local network as `_scryer._tcp` over mDNS, unless "Announce Scryer on the local network" is turned off.

### Sonarr and Radarr compatible API

- The Radarr `moviefile` endpoint takes up to 1,000 `movieId` values.
- The file delete follows the "After deleting a file" setting of the library.
- The download client list follows the routing a grab uses, and the `Location` header of a started command keeps the base path and scope.

### Plugins

- Plugin SDK 3.24.0; plugins built against earlier 3.x SDKs still load. Contracts: indexer 1.3, archive 1.3, subtitle 1.2, download client 1.1, list 1.1 and notification 1.1.
- Newznab and Torznab are part of Scryer and are no longer installed or upgraded from the plugin catalog (`PLUGIN_BUILT_INTO_HOST`).
- A plugin's own HTTP requests to Scryer need an API key or a session, also where local addresses skip the login.
- A provider name already held by another installation is refused with `PLUGIN_PROVIDER_NAME_TAKEN`, and uploading over a plugin from a catalog or repository needs `replaceOtherSource` (`PLUGIN_UPLOAD_REPLACES_OTHER_SOURCE`).

### GraphQL requests and responses

The API is now served by graphql-turbo in place of async-graphql. The schema keeps its fields and types, and `Int` still carries 64-bit numbers. The server follows the GraphQL specification more closely, so some requests are answered differently.

- **HTTP status.** A request that ran answers 200, also with errors in it. A request refused before it runs has no `data` (it was `null`) and a status of its own: 400 for a body that is not JSON, a document that does not parse or a missing preflight header; 422 for a document, variables or operation name that do not fit, or a limit passed; 405, 406, 413 and 415 for a wrong method, accept header, size or content type. The body is a GraphQL response in each case, sent as `application/graphql-response+json` unless the client accepts only `application/json`.
- **Content type.** A `POST` needs `application/json`. A body with a `Content-Encoding` is refused with 415 and `UNSUPPORTED_CONTENT_ENCODING`.
- **Uploads and `GET`.** A multipart request and a `GET` query need the header `x-graphql-turbo-preflight` or `apollo-require-preflight`, or are refused with 400 and `PREFLIGHT_REQUIRED`. An upload also needs a signed-in caller and is refused before its body is read without one. A file part the `map` does not name, or names twice, refuses the upload.
- **Variables are checked against their declared type** before anything runs, used or not. `$id: String!` for an `ID!` argument, a nullable variable for a required argument without a default, `"5"` for an `Int`, and a missing required variable are refused, with `GRAPHQL_VALIDATION_FAILED` for a wrong declaration and `BAD_USER_INPUT` for a wrong value.
- **More documents are refused**: an enum written as a string inside the document (`status: "OPEN"`; in the variables it stays a string), the same input field twice, two fields under one response name with different arguments, a subscription with two root fields, and a null variable for `@skip` or `@include`.
- **Errors in nullable fields.** A failing nullable field becomes `null` and leaves its siblings; it used to take the object around it, often up to `data`. Errors are listed in the order of the query.
- **Error codes.** Every error the server raises carries `extensions.code`, such as `GRAPHQL_PARSE_FAILED`, `GRAPHQL_VALIDATION_FAILED`, `BAD_USER_INPUT` or `QUERY_TOO_DEEP`, and many messages are worded differently. Scryer's own codes and reasons are unchanged.
- **`DateTime`** is written with `Z` where it had `+00:00`, with fractional digits in groups of three. Compare values as times, not as text. An argument must be RFC 3339 with a `T` and an offset; a space in place of the `T` is refused.
- **Limits.** JSON bodies and WebSocket messages: 64 MiB and 10,000,000 values. One operation: fields nested 32 deep, 1,000,000 selections, 2,000,000 document items, a 256 MiB response. A batch: 1,000 requests.
- **WebSocket.** `connection_init` is due within 3 seconds. Close codes follow `graphql-transport-ws`: 4400 for a message outside the protocol, 4401 for `subscribe` before the connection is accepted, 4403 for a refused sign-in, 4408 for no `connection_init` in time, 4409 for an operation id already in use and 4429 for a second `connection_init`. A refused operation ends with one `error` message, without a `next` and a `complete`. A connection holds at most 10,000 operations, and a client that names both protocols gets `graphql-transport-ws`.
- **Subscriptions.** An error item ends the subscription after the response that carries it.
- **Schema file.** The exported SDL no longer lists the built-in directives, and `DateTime` and `Upload` carry `@specifiedBy`.

### GraphQL schema

- **Deprecated**, still working: `installTranscodeManagedFfmpeg`, `checkTranscodeManagedFfmpegUpdate`, `updateTranscodeManagedFfmpeg`, `setTranscodeManagedFfmpegAutoUpdate` and `setTranscodeLocalFfmpegEnabled`, replaced by `setTranscodeLocalEnabled`, `setTranscodeLocalAutoUpdate`, `checkTranscodeLocalUpdate` and `updateTranscodeLocal`. `TitlePayload.tags` is deprecated in favour of `labels` and typed fields. No type or field released in 0.24.0 is removed.
- **Titles**: `TitlePayload` gains `labels`, `searchLanguages`, `searchAliases`, `malScore`, `animeMediaType` and `animeStatus`. `metadataMovie` and `metadataSeries` gain `credits`, `trailers` and `watchProviders`. `SetPrimaryMovieFileInput` gains an optional `episodeId`. `AddTitleResult` gains `automaticSearchAvailable`, and `DeletePreviewPayload` gains an optional `mediaFiles`.
- **Typed fields beside existing text**: `ReleaseDecisionCodeValue` on release decisions and pending releases, `RequestReasonKindValue`, `RequestHoldReasonValue` and `RequestFallbackValue` on request rules, `DiscoverySectionKindValue` on discovery sections, and `RuleDisabledReasonValue` on rule sets. `UNKNOWN` is added to `CollectionTypeValue`, `EpisodeTypeValue`, `LibraryScanModeValue` and `LibraryScanStatusValue`.
- **Optical discs**: queries such as `opticalSettings`, `opticalDrives`, `opticalImports` and `opticalDiscMenu`, mutations such as `startOpticalImport`, `confirmOpticalImport`, `answerOpticalImport` and `cancelOpticalImport`, and the `opticalImportChanged` subscription. `POST /api/optical/key-files?name=` takes a key file as the raw request body. `ImportTypeValue` gains `OPTICAL_DISC`. Reason codes use the prefix `OPTICAL_`.
- **Transcoding**: `transcodeLocal`, `transcodeSummary`, `transcodeWorkerPairings`, `restartTranscodeLocalWorker`, `setTranscodeWorkerSchedule`, `approveTranscodeWorkerPairing`, `denyTranscodeWorkerPairing` and the `transcodeWorkerPairingsChanged` subscription. `TranscodeWorker` gains `schedule`, `approved`, `ffmpegBuild` and `scratchKeptBytes`. General settings gain `localNetworkAnnounceEnabled`.
- **Network shares**: `networkShares`, `localNetworkServers`, `checkNetworkShare`, `listNetworkServerShares`, `addNetworkShare`, `updateNetworkShareAccount` and `removeNetworkShare`. `DirectoryEntryPayload` gains `storageKind`, `availableBytes` and `totalBytes`. Refusals use the prefix `NETWORK_SHARE_`.
- **Permission groups**: `permissionGroups`, `createPermissionGroup`, `updatePermissionGroup`, `deletePermissionGroup`, `addPermissionGroupMembers`, `removePermissionGroupMembers` and `setUserPermissionGroups`. `UserPayload` gains `ownAppPermissions`, `ownLibraryPermissions` and `groups`.
- **Single sign-on**: `oidcSettings`, `saveOidcProvider`, `testOidcProvider`, `deleteOidcProvider`, `addOidcGroupMapping`, `removeOidcGroupMapping` and the sign-in, link and step-up operations. Refusals use the prefix `OIDC_`.
- **API keys**: `createMyApiKey` takes `permissions` and `mcpAccess` (default false), and `updateMyApiKeyAccess` is new. `ApiKeyPayload` gains `accessKind`, `mcpAccess`, `appPermissions`, `allLibrariesPermissions` and `libraryPermissions`.
- **Subtitles**: language profile queries and mutations (`subtitleLanguageProfiles`, `setLibrarySubtitleLanguageProfile`, `setTitleSubtitleLanguageProfile`), `subtitleMissingFiles`, `startSubtitleMissingSearch`, `uploadSubtitle`, `subtitlePreview`, the shift, re-sync and cleanup preview and apply pairs, and `startSubtitleGeneration`.
- **Discovery**: `dismissMyDiscoveryItems`, `restoreMyDiscoveryItems`, `restoreAllMyDiscoveryItems`, `myDismissedDiscoveryItems`, `discoveryCollectionMembers`, and `kind` and `seed` on sections.
- **Indexers and downloads**: `maxRequestsPerDay` and `maxGrabsPerDay` on indexer configs (`INDEXER_DAILY_QUOTA_*`), `weaverLink`, `startWeaverLink` and `unlinkWeaver` (`WEAVER_LINK_*`), `stalledTorrentRecoveryEnabled` and `stalledTorrentTimeoutHours` on the acquisition settings (`DOWNLOAD_FAILURE_STALLED`), and typed import source faults on queue items, import records and history events. Failed download history events carry the reason code.
- **Settings**: `hiddenSubsystems` on the general settings and `instanceFeatures`, and `discoveryCountry`. `ProviderTypePayload` gains `hostFsRequired`, `navigationBadgeCounts` gains `opticalDiscsWaitingCount`, and `ManualPluginUploadInput` gains `replaceOtherSource` (default false).
