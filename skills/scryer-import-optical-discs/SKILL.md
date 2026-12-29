---
name: scryer-import-optical-discs
description: Imports films and episodes from a Blu-ray or DVD in a transcode worker's drive through the Scryer API - turning disc reading on for a worker, checking the operator's own key files and readers, inspecting and reading a disc, choosing its titles for a film or for a series' episodes, using previews and the disc menu to tell titles apart, answering ahead what the import will need so it can be left alone, following the copies, and cancelling - showing every change before it is made. Use when an operator wants to read a disc into their library, set up a worker's drive for it, or understand why a disc import stopped.
---

# Import optical discs

Exact, reviewed writes. Reads are safe. Every mutation below is shown to
the operator first and waits for a yes.

## Prerequisites

- Complete `scryer-connect` first (sets `SCRYER_URL`, `SCRYER_API_KEY`;
  provides `../scryer-connect/scripts/gql.sh`, below
  `G="$S"/../scryer-connect/scripts/gql.sh`).
- `S` = this skill's directory (absolute). Work in a separate directory the
  operator agrees to, so output never lands inside the skill.
- Needs **Manage system settings** for the settings, workers and key files
  (steps 1 and 2), and the library permission `resolve_imports` in the
  library of the title the disc is read for (steps 3 to 9).
- Local tools: `jq`.

## Rules

- No schema or source reads. Files in `operations/` are complete for this
  skill.
- Every response to a file; read with jq.
- Branch on `extensions.reason`, `attentionCode`, `endCode` and
  `reasonCode`, never the error sentence (codes below).
- Scryer never downloads or fetches disc keys or a reader registration. A
  released worker comes with FindVUK's key file, and Scryer sends workers
  only the key files and the MakeMKV registration key the operator entered
  themselves. Never look for, suggest or fetch keys, never handle the
  contents of a key file, and never ask for, accept or pass on a
  registration key: the operator types it into the web UI.
- Ids and codes are for you; show the operator names, labels, durations
  and plain words.
- Never cancels, removes a key file or the registration key, or ejects
  without its own explicit yes.

## Readers

A worker reads DVDs itself with **libdvdcss** (`DVD_CSS`), which is built
in: it needs no key file, no registration and no setup, and it reads
nothing but DVDs. When it cannot read a DVD, the next reader starts the
disc from the beginning. **MakeMKV** (`MAKE_MKV`) comes next for a DVD and
first for Blu-ray and UHD, on a worker that reports it registered.
**FreeMKV** (`FREE_MKV`) comes last. It needs a key for a protected Blu-ray
or UHD, which it looks for in the operator's own key files first, then in
the FindVUK key file that comes with the worker.
`OpticalWorkers` lists each worker's readers: `ready` and what each
`missing` (`KEYS`, `REGISTRATION`, `EXECUTABLE`). `KEYS` means the worker
found no key file at all. Missing `KEYS` do not stop FreeMKV from trying a
DVD.

A MakeMKV registration belongs to the operator. It is set up on the
worker's host, or its key is entered once in Scryer, which hands it to every
worker that reads discs with MakeMKV and has no registration of its own. The
MakeMKV reader's `registration` says where it comes from: `WORKER` (the
worker's own, which always comes first), `SCRYER` (the key kept in Scryer),
`UNREGISTERED` (none; it takes the key from Scryer), `UNSUPPORTED` (the
worker takes no key from Scryer, so it is set up on its host) or `UNKNOWN`.
`keyUnused: true` means the worker holds the key from Scryer and does not use
it, because MakeMKV has the operator's own registration on that host; nothing
needs to be done.

**MakeMKV contacts its vendor over the network when it runs, and Scryer
cannot turn that off.** Say this whenever the operator chooses MakeMKV,
turns on `autoFallback`, enters a registration key in Scryer (which turns
`autoFallback` on), scans a disc for its titles, starts a read of chosen
titles, or asks about it.

## What a read copies

Scryer decides from the titles chosen for the start; nobody is asked, and
no `copyMode` is sent. `OpticalStartCheck.graphql` answers what it decided:

- `SELECTED_TITLES`: only the chosen titles, each made into its own MKV by
  MakeMKV, on a worker whose MakeMKV is registered. The start scans the disc
  for its titles first (step 6). A title MakeMKV does not deliver as its own
  file can still be read alone, by the parts of the disc it plays; Scryer
  decides where those parts are left, as for a whole disc (below). No new
  previews are made once the read started, the stills taken before it stay
  (step 7), the
  menu is there only when the worker drew it (step 7), and a title added
  later needs the disc again.
- `WHOLE_DISC`: the whole disc, by any of the readers, when the chosen titles are
  nearly all of the disc's title data, when their size is not known, or when
  they cannot be read alone: a run of a title's chapters, a title in
  `OpticalTitlesNotOffered.graphql`, or a worker without a registered
  MakeMKV.
  `OpticalCopyChoices.graphql` has `SELECTED_TITLES` in `available` when the
  worker can read titles alone.

Either way each title is then transcoded with the transcode profile its
quality profile names, or kept as a remux, its streams copied unchanged,
when the quality profile names none.

A read of the whole disc, and a read of the parts of it the chosen titles
play, leaves what it reads in one of two places, which Scryer decides when
the read starts (`discPlace` on `OpticalImport.graphql`). A title MakeMKV
makes into its own file is always sent to Scryer: `discPlace` is `SCRYER`
then, and `discUploadReason` is null.

- `WORKER`: what is read stays on the worker that read it. That worker copies
  or encodes each title and sends only the results to Scryer, piece by
  piece. A worker that cannot encode with the title's transcode profile
  copies each title's streams instead, and once Scryer has the title
  another worker encodes it from there. This is so when the disc is a
  Blu-ray or UHD, its titles were chosen before the read, and the worker is
  given transcode jobs, can encode or copy the titles and has room for them.
  A worker that can encode the titles does so: no setting sends them to
  another worker. An encode follows the schedule of the worker that runs it
  and the pause switch. No new previews are made then once the read
  has started; the menu still comes, as that worker draws it (step 7). The titles wait for that
  one worker whenever it is away, except a title it has already copied to
  Scryer.
- `SCRYER`: what is read is sent to Scryer, and any worker can go on from
  there. `discUploadReason` says why: `OPTICAL_UPLOAD_PROFILE_ENCODES` (the
  worker can neither encode the titles with the profile from its own copy
  nor copy them for another worker to encode),
  `OPTICAL_UPLOAD_DISC_FORMAT` (a DVD), `OPTICAL_UPLOAD_TITLES_NOT_CHOSEN`,
  `OPTICAL_UPLOAD_WORKER_TOO_OLD` (update the worker),
  `OPTICAL_UPLOAD_WORKER_CANNOT_COPY` (the worker cannot copy a title's
  streams), `OPTICAL_UPLOAD_WORKER_GETS_NO_JOBS` (the worker that reads the
  disc is given no transcode jobs now: look at it in
  Settings → Transcoding), `OPTICAL_UPLOAD_WORKER_LACKS_ROOM` (its scratch
  folder has too little free space to make the titles) or
  `OPTICAL_UPLOAD_ALREADY_STARTED` (an earlier read already sent part of it).

## Procedure

1. **Settings and workers.**
   `sh "$G" "$S"/operations/OpticalSettings.graphql > settings.json` and
   `sh "$G" "$S"/operations/OpticalWorkers.graphql > workers.json`.
   - `enabled: false`: nothing is read anywhere. `autoFallback`:
     MakeMKV reads without being chosen, before FreeMKV, on a worker that
     reports it registered; off, it reads only when chosen. libdvdcss comes
     first for a DVD whatever this says. Saving a MakeMKV registration key
     in Scryer switches it on, and removing that key switches it off
     (step 2). `ejectAfterRead`: the tray opens after a successful read.
     Changes go through `UpdateOpticalSettings.graphql` with all three
     fields.
   - A worker's `enabled` is Scryer's own switch for it
     (`SetOpticalWorkerEnabled.graphql`). Its `reading` is what the worker
     reports: `OFF` means disc reading is off in the worker's own
     configuration, which the operator changes on that host;
     `NOT_UNDERSTOOD` means the worker reports it in a form this Scryer does
     not read;
     `DISCONNECTED` means it is not connected.
   - `doesDiscAndMenuWork: false`: the worker runs an outside ffmpeg, or a
     build of Scryer's that is too old, and reads no discs, draws no menus
     and makes no previews. It is null while the worker is not connected.
     The worker's own release comes with the right ffmpeg: the operator
     updates the worker on its host and starts it with no other ffmpeg set.
     On Scryer's own worker the ffmpeg is updated in the web UI under
     **Settings → Transcoding → This machine**: **Install now** replaces an
     ffmpeg that is too old. Newer releases install themselves there unless
     **Update automatically** was turned off.

2. **Key files (optional).** For FreeMKV only; a DVD read with libdvdcss
   needs none, and a released worker comes with FindVUK's key file, so a
   Blu-ray needs one only when that file lacks its key. FreeMKV asks the
   operator's files first; they add to the worker's own.
   `OpticalKeyFiles.graphql` lists the files the operator added and
   `heldBy`, how many workers hold each. The operator adds a file in the web UI: **Settings → Transcoding → Optical discs →
   Your key files → Add key file**. You do not upload, open or read key
   files. Removing one is `RemoveOpticalKeyFile.graphql`. A file whose
   `state` is `UNRECORDED` is in Scryer's key folder but not in its
   database, for example after an older backup was restored: workers are not
   sent it, it has no `name` or `createdAt`, and it may be the only copy.
   Scryer keeps it; remove it only when the operator says so.

   **MakeMKV registration key (optional).** Not needed for a DVD that
   libdvdcss reads. `makemkvKeySet` in
   `OpticalSettings` says whether Scryer keeps one; the key itself is never
   returned. The operator enters or replaces it in the web UI: **Settings →
   Transcoding → Optical discs → MakeMKV registration key**. Saving one also
   turns `autoFallback` on, so give the network note first; the operator can
   turn it off again. Then re-read
   `OpticalWorkers.graphql`: a worker that took it shows `SCRYER`. Removing
   it is `RemoveOpticalMakemkvKey.graphql`; workers holding it drop it, and
   `autoFallback` turns off. Agree on both before removing it: a worker with a
   registration of its own needs `autoFallback` turned on again
   (`UpdateOpticalSettings.graphql`).

3. **Pick the drive.** `OpticalDrives.graphql`. A drive is usable when
   `state` is `READY`. Show worker name, label and formats. `discKind` is
   what the worker found on the disc: `DVD_VIDEO`, `BLURAY_VIDEO` and
   `UHD_BLURAY_VIDEO` can be imported. `AUDIO_CD` and `OTHER` hold no video
   Scryer imports: say so and leave them. `UNKNOWN` or null means the worker
   did not say, and inspecting the disc tells. `finishedImportId` names the
   import that already took this disc in: show that one, and inspect the disc
   again only when the operator asks for it.
   `OpticalDiscsWaiting.graphql` counts the drives with a film or series disc
   nobody has imported or is importing; a disc put back in while its import
   is open is not counted. The web UI shows it beside **Optical discs**.

4. **Inspect the disc.** `InspectOpticalDisc.graphql` with `driveId`
   returns the import id at once. Re-read `OpticalImport.graphql` every 15
   seconds or so until `readPhase` leaves `NAVIGATING`. `NAVIGATION_FAILED`
   carries `attentionCode`, with the worker's own words in `readDetail` and
   the `kind` and `file` of what failed in `readCause` where the worker gave
   them. A disc has one open import. When the inspection ends `CANCELLED`
   with `sameDiscImportId`, this disc's import was already open: go on with
   that id.
   In the web UI, **Import** on the disc does this. While a drive holds a
   disc it is listed on the **Activity** page, under **Activity**, **Optical
   discs**, and at the top of **Settings → Transcoding → Optical discs**.

5. **Know the disc's titles.**
   - `OpticalDiscTitles.graphql` pages the titles (50 a page, follow
     `endCursor`). For a film it lists the titles long enough to be the
     film, longest first; `automaticTitleId` is the main title Scryer
     picked. For a series it lists, in disc order, the titles at least
     half as long as the series' shortest episode outside season 0 whose
     runtime Scryer knows, or of 5 minutes or more when it knows none.
     `sameClipsAs` names titles that play the same clips.
   - For a series, `OpticalTitlesNotOffered.graphql` lists the titles that
     long which are left out, each with a `reason` and `durationSeconds`:
     `OPTICAL_TITLE_NAVIGATION_UNSUPPORTED` (Scryer cannot follow what
     `navigation` names, so it does not know what the title plays),
     `OPTICAL_TITLE_UNSUPPORTED` (the disc reader could not describe it, for
     what `unsupportedCauses` names: `CLIP_TRACKS_DIFFER`, its clips do not
     all have the same tracks; `CLIP_FORMATS_DIFFER`, nor the same format;
     `CLIP_DESCRIPTION_UNUSABLE`, the disc's description of a clip is of an
     unknown kind, damaged or unreadable; `CLIP_UNSUPPORTED`, a clip's
     format; `HOLDS_ON_STILL`; or `UNKNOWN`), `OPTICAL_TITLE_STILL` or
     `OPTICAL_TITLE_REPEATS_CLIP`. When an episode seems to be missing,
     tell the operator about these; they cannot be chosen. A title whose
     length the disc does not give is in neither list.
   - A series play-all is often listed with one title per episode after it:
     those have `partOf` (the play-all's id and the item, from 0), and the
     play-all has `partCount`. Choose the episode titles. A title with
     `playAll: true` plays three or more listed titles one after another,
     or two that the disc's menu starts together and each on its own. It
     is refused with `OPTICAL_TITLE_PLAY_ALL`; give its episodes to the
     titles it plays. One with `possiblePlayAll: true` plays two and the
     menu does not settle it: it is a play-all of two episodes or one long episode the disc also lists in
     two halves, so ask which. Either way a title is refused beside a title
     it plays.
   - One title that holds several episodes is split where the buttons of the
     disc's menu say its episodes start. Each episode is listed after the
     title as a run of its chapters, with an id such as `1.6-10` and
     `partOf` with the `chapters`; choose, preview, confirm and retry it by
     that id like any title. `pieceOrigin` is `MENU`, and `unusedChapters`
     on the title are in no run and are not copied, usually credits or a
     logo. `splitStatus` on a title says what the menu told: `SPLIT`,
     `NO_MENU`, `MENU_NOT_READ` (list again once `OpticalDiscMenu.graphql`
     says `AVAILABLE`), `NO_CHAPTER_BUTTONS`, `STARTS_UNCLEAR`,
     `SEPARATE_TITLES` (the disc also has the episodes as titles) or
     `NOT_SPLITTABLE`. Scryer never splits a title by running times, and
     neither do you.
   - When the menu does not split a title that holds several episodes, or
     splits it wrongly, the operator says at which chapters episodes start:
     pass `pieces`, one entry for each title, with its `titleId`, the
     `firstChapters` and, when the end is not used, the `lastChapter`. An
     empty `firstChapters` keeps the title whole. `chapters` lists each
     chapter's `start` in seconds and its `cut`: `CLEAN`,
     `INSIDE_VIDEO_OBJECT` (allowed; show the operator a preview of the run
     first) or `NOT_POSSIBLE`. `pieces` only lists: the runs are chosen by
     their ids. Runs are made only when the whole disc is read.
   - Before the read starts the import has no library title yet: pass the
     intended one as `titleId` to list the titles for it, and to
     `OpticalEpisodeSuggestions.graphql` too.
   - A shorter title is not listed but can still be chosen: pass its id in
     `ids` to see its facts.
   - `OpticalDiscMenu.graphql` (when `status` is `AVAILABLE`) says which
     titles the menu's buttons play. A target with `playAll: true` plays
     several titles in a row; do not choose it beside the titles it plays.
     Once the import is for a series, a button to a chapter leads to the run
     of chapters that holds it; before that, to the title and the `chapter`.
     The worker that has the disc draws every menu, whatever its kind, and
     reads the text on it. `pagesOutcome` says how that went: `PARTIAL`
     means pages, items or pictures may be missing, as `stopReason` says, and
     `FAILED` gives its reason in `failure`. It is null before a worker told.
     `status` is `NOT_READY` until a worker told of the menu. It is `JAVA`
     when the worker said the menu is a Java program that gave no page, and
     `AVAILABLE` once its pages came: the operator can click them
     in the web UI as any other menu's. A DVD page's `aspect` is the shape it
     is shown in there: `WIDE` is 16:9 and `STANDARD` 4:3, whatever the size
     of its still; null means the still's own shape. `wideFit` only says how
     the disc lets a `WIDE` page be shown on a 4:3 screen. `written` is the text a Java menu's
     program put on a button. A
     button with an `edge` only moves to another page. A button often says
     only "Play", with the episode's name elsewhere on the page: ask the
     operator which episode it is. A button whose target is
     `UNRESOLVED` assigns nothing: the menu does not settle which title it is.
     `byRunning` is true when the worker found the target by running the
     disc's commands; such a target is as good as any other.
     A target's `audio`, `subtitle` and `angle` are the numbers of the
     streams and the angle the button newly selects. Null means it selects
     none, not that there is none. Buttons that play one title with different
     numbers are different choices. `subtitle` does not say that subtitles
     are shown.
     On a DVD `dependsOn` says why: what the button does hangs on the title
     that was playing (`RESUME`), on what was chosen or played before
     (`BEFORE`), on chance (`RANDOM`), on a timer (`TIMER`), on the button
     selected on another page (`SELECTION`), or on how far a title was played
     (`POSITION`); or a part of the menu could not be read (`UNREAD`), it
     leads nowhere on the disc (`NOWHERE`), its commands are more than the
     worker follows (`LIMIT`), or the worker gave a reason this Scryer does
     not know (`UNKNOWN`). Ask the operator what the button plays.
   - Find the library title: `FindTitle.graphql`. The read uses the
     quality profile the title resolves to: its own `qualityProfileId`, or
     the one it inherits from its library, facet or the global setting. For a series, `OpticalTitleEpisodes.graphql`
     lists its episodes.
   - For a series, `OpticalEpisodeSuggestions.graphql` pages the series
     episode (`episodeId`) suggested for each title (50 a page, follow
     `endCursor`), once a library title is chosen. `sources` says what
     suggests it: `THE_DISC_DB` (TheDiscDB's record, Blu-ray only),
     `MENU_TEXT` (the text of the menu buttons that play the title),
     `MENU_PAGE_LINK` (the text of the buttons that open a page which plays
     only that title), or several. A title they place on different episodes gets no suggestion.
     `status` is about TheDiscDB alone: `OFF` while the TheDiscDB lookup
     setting is off (nothing is sent), `NOT_SERIES`, `NO_RECORD`, `NO_COMPARABLE_ID` (Scryer holds no
     TMDB or IMDb id for the series, so nothing is sent), `OTHER_TITLE` (the
     disc is known, but not as this series by its TMDB or IMDb id),
     `UNAVAILABLE` (asked again next time) or `AVAILABLE`. Scryer reads the
     record's season and episode as it reads a release's, through the
     series' own numbering and its stored alternate order (DVD, alternate or
     community), and keeps a title only when the record's episode name
     agrees with that episode's title; a title it cannot place that way
     gets no suggestion, so link it by hand.
     `menuText` is about the menu's text, whatever `status` says: the
     worker that draws the menu reads it, which may be before the disc is
     read (step 7), and Scryer matches it with the series' episode titles, and with their
     names in the menu's language when that is not the series' metadata
     language. A button whose text fits no episode title, or two equally
     well, or different episodes in the two languages, suggests nothing.
     `NOT_READY` means the menu's pages have not come yet, `UNAVAILABLE`
     that the worker that drew the menu read no text, `NO_MENU` that there is no menu Scryer
     reads, `NO_TITLES` that the text was read but which title any button
     plays is not known, `FAILED` that the text
     could not be read, `READ` that its suggestions are listed.
     A suggestion is only a suggestion: show it, and link nothing the
     operator has not accepted.

   - What is picked before the start is kept with the import, in `draft` on
     `OpticalImport.graphql`: the library title, the quality profile, the
     titles with their episodes, and the splits. The web UI's dialog and you
     share it, so read it first and go on from what is there. A null
     `titleId` beside titles or splits means the key's user may not see the
     library title picked: say so, and pick another only when the operator
     asks for it.
     `SetOpticalImportTarget.graphql`, `EditOpticalImportTitles.graphql` and
     `SetOpticalImportPieces.graphql` change it; none of them starts
     anything. Use them when the operator wants to stop midway or go on in
     the web UI; a start that sends everything does not need them. Set the
     library title before the episodes: an episode that is not one of its own
     is refused with `OPTICAL_EPISODE_NOT_IN_TITLE`. In
     `titles`, `origin` `SUGGESTED` was filled in by Scryer and not yet
     confirmed by anybody, `CLEARED` was left out on purpose, and `REMOVED`
     was taken off the import: a start leaves it out even when it is sent,
     until it is `CHOSEN` again.

6. **Choose, answer and start.** Agree on the titles as in step 8 before the
   start, and on these answers, so nothing waits for the operator unless
   something goes wrong. They can be given with the start, or before it with
   `AnswerOpticalImport.graphql`:
   - `acceptUnvouched`: rarely needed. After a whole DVD is read, its worker
     checks the bytes of every title, and a title that passes is used
     whichever reader read it. The answer is for what stays unconfirmed: a
     title the checks cannot settle, and whole-disc reads the worker does not
     check (Blu-rays, an older worker) by a reader that cannot confirm its
     files, as MakeMKV cannot. Do not ask when the start check's `copyMode`
     is `SELECTED_TITLES`: a title MakeMKV wrote by itself is confirmed by
     that. `true` uses those when nothing is
     known to be wrong. It never covers damage, titles still scrambled or cut
     short, or a file two attempts at the read got different bytes of.
     `answers.acceptUnvouchedDefault` in `OpticalImport.graphql` is what to
     propose: `true` when the drive's worker has MakeMKV with a registration,
     null once it was answered, and then leave the saved answer. It matters
     only for a whole-disc read that brings no findings of its own (Blu-rays,
     an older worker): a whole DVD's titles are judged by their
     check, whatever it says. Nothing is accepted by the default itself. Send `true` only on the operator's own
     yes; Scryer keeps who and when.
   - `existingFiles`: needed when a chosen episode or film has a file.
     `REPLACE` replaces it as an upgrade does, once the new file is in
     place; `KEEP` holds that disc title with `OPTICAL_EXISTING_FILE_KEPT`
     until the answer changes.
   - The quality profile, when not the title's own.

   Run `OpticalStartCheck.graphql` with exactly what the start will send. It
   changes nothing. `copyMode` is what the read would copy, `readBytes` how
   much it takes from the disc and `plannedWork` whether the titles are kept
   as a `REMUX` or go through a `TRANSCODE`, with the transcode profile
   `transcodeProfileName`; say so before the start.
   `chosenTitlesBytes` is about what the files of a `REMUX` come to. The
   size after a `TRANSCODE` is not known before it: give none.
   `refusalCode` is why the start would be refused (null: it would start). `titleIdsWithFiles` are chosen titles whose episode or
   film has a file: ask about `existingFiles`. `titleIdsLosingDolbyVision`
   are titles whose Dolby Vision the profile would lose: agree on a profile
   that copies the video unchanged, or leave them out. `warnings` stop
   nothing: `TRANSCODING_PAUSED`, or `OUTSIDE_SCHEDULE` with `opensAt` (null
   when it never opens) for the schedule of the worker that has the disc,
   mean the disc is read and its titles wait. Show it all, then start with
   the same variables and tell the operator the import can be left alone.

   When `copyMode` is `SELECTED_TITLES`, MakeMKV has to list the disc's
   titles before the read, and the start does that by itself: give the
   network note before it. `startWaiting` is then `true` and `titleScan`
   `SCANNING`, about a minute, 30 at most. The read is queued once the scan
   ends, also when nobody watches and after Scryer restarted, so do not start
   again. What stands in `draft` when the scan ends is what is read. When the
   scan is `FAILED`, with `titleScanCode`, the whole disc is read. When the
   start cannot go on after the scan, `startWaiting` is `false`, `readPhase`
   is still `NONE` and `attentionCode` says why: `OPTICAL_START_FAILED` when
   no other code names it. Settle that, then start again. The library title
   and the quality profile cannot change while a start waits
   (`OPTICAL_SELECTION_LOCKED`).
   To know before the start which titles can be read alone,
   `ScanOpticalTitles.graphql` scans without starting: re-read
   `OpticalImport.graphql` until `titleScan` leaves `SCANNING`, then run
   `OpticalStartCheck.graphql` again. `OpticalTitlesNotOffered.graphql`, with
   `scanned` true, then lists the titles that cannot be read alone, each with
   a `reason`.

   `StartOpticalImport.graphql` with the import, the library title, the
   `titles` and the `answers`. It returns the import. Titles sent with the
   start are confirmed by it, so skip step 8. Always send them: a first start
   without `titles` takes those `CHOSEN` in `draft`, and with none there reads
   the whole disc, whatever is wanted of it. The title's own or
   inherited quality profile is used unless `qualityProfileId` names
   another; a disc read again keeps the profile it was started with. A
   refused start starts nothing.

   Another quality profile for this import only goes in as
   `qualityProfileId`: one that names no transcode profile keeps the titles
   as a remux. `OPTICAL_PROFILE_NOT_FOUND`, on the start check, the start or a
   held title, means the quality profile, or the transcode profile it names,
   was deleted: agree on another and start with it.

   To force one reader for this
   read, `SelectOpticalReader.graphql` first (`null` returns to the default
   order: libdvdcss for a DVD, then MakeMKV when it is registered and
   `autoFallback` is on, then FreeMKV). `DVD_CSS` can be named for a DVD
   only; otherwise the choice is refused with `OPTICAL_READER_UNAVAILABLE`.
   A named reader is the only one tried.
   Follow `readPhase` (`QUEUED`, `READING`, then `READY`). While
   `readerPhase` is `PREPARING`, the worker's reader is opening the disc,
   which can take a minute, and no byte count moves. While it is `READING`, the worker's reader is still reading the
   disc, `readerReadBytes` of `readerTotalBytes` (MakeMKV reads it all on
   the worker before Scryer receives a byte). While it is `CHECKING`, the
   worker checks what was read before sending it, and the same two counts
   are the check's; it can go back to `READING` when the check has the disc
   read again. Once it is `FINISHED`, which
   can be short of `readerTotalBytes`, follow `receivedBytes` of
   `totalBytes`, the copy to Scryer. `totalBytes` is the disc's size for a
   whole-disc read; for `SELECTED_TITLES` it is what the chosen titles take
   of the disc, or the most they may take where MakeMKV writes them as
   files. A DVD's files are checked on the worker
   before they are sent, so `receivedBytes` stays 0 until its reader ended,
   whichever reader it is; at the end of a whole-disc read it is
   `totalBytes`. `readerKind` names the reader that runs: from the moment
   the read is given to its worker when only one can run, otherwise once the
   worker says so, and is null while that is not known. With `discPlace`
   `WORKER`, whether the whole disc is read or the parts the chosen titles
   play, nothing is copied then, and the read ends with its reader. Both are
   written as they move, at least about once a minute, and a read that
   `FAILED` keeps them as they were when it stopped. What reached Scryer of
   a whole-disc read is kept with the import: reading the same disc again
   (`StartOpticalImport.graphql` with the same import) goes on from there,
   so `receivedBytes` can start above 0.

   When the reader fails (`lastFailure` is `OPTICAL_DRIVE_READ_ERROR`,
   `OPTICAL_READ_HASH_MISMATCH`, `OPTICAL_READER_STALLED`,
   `OPTICAL_READER_FAILED` or `OPTICAL_DISC_UNREADABLE`), Scryer reads the
   disc again by itself, three attempts in all. `readAttempts` tells where
   that stands: `attempt` of `mostAttempts`, `finishedFiles` of
   `totalFiles` kept so far, and `retryAt`, when the next attempt starts,
   while `readPhase` is `QUEUED`. Leave the disc in the drive and start
   nothing yourself meanwhile. After the third failure `readPhase` is
   `PAUSED`, with the reason in `attentionCode`: the operator can clean the
   disc and start the read again (`StartOpticalImport.graphql` with the same
   import and library title, or `RetryOpticalTitles.graphql` with
   `discTitleId: null` when nothing given before changes: three new attempts
   that go on from the kept files) or cancel the import (step 10). Ask which. The titles, the
   `answers` and the quality profile stay as they were given, through every
   attempt and the pause: send only what the operator wants changed. A start
   after a pause is checked like the first, so run `OpticalStartCheck.graphql`
   again; it can be refused, for example with
   `OPTICAL_EXISTING_FILES_UNANSWERED` when an episode got a file meanwhile
   and nobody answered for it (`AnswerOpticalImport.graphql`, then start).

   `readersTried` lists each reader's
   `endCode` and how far it got, `readBytes` of `totalBytes` (both null when
   it did not start to read or that is not known). `readDetail` holds the worker's own words on a read that did
   not end well, untranslated: quote it to the operator beside the reason,
   and decide nothing from it. Each reader's `cause`, or `readCause` when no
   reader took part, gives the same as data: a `kind` and its facts, such as
   the first `file` affected, `expectedBytes` and `actualBytes`, or for
   `READ_UPLOAD_FAILED` the `uploadFault`, `uploadStatus` and
   `uploadRefusal` (`UPLOAD_STORE_FULL`: Scryer's transcode scratch folder
   needs room; `UPLOAD_STORE_FAILED`: Scryer could not read or write there;
   the others: read again). `READ_UNVOUCHED` is no
   damage: the read was clean, and its reader cannot confirm its files, so
   the titles' own findings or `acceptUnvouched` decide. A reader with
   `READ_READER_NOT_STARTED` was never run. The `READ_DVD_` kinds say why
   libdvdcss gave way: the DVD could not be opened (`READ_DVD_NOT_OPENED`),
   no key was found for its video (`READ_DVD_KEY_NOT_FOUND`) or the key did
   not fit (`READ_DVD_KEY_WRONG`), some of the video stayed scrambled
   (`READ_DVD_STILL_SCRAMBLED`), the disc does not say where all of its
   video lies (`READ_DVD_NOT_PLACED`), a sector could not be read
   (`READ_DVD_SECTOR_NOT_READ`), or the titles failed their check
   (`READ_DVD_CHECKS_FAILED`). `hashesUnverified: true` means the disc's checksums could not
   be checked on this read. `discRelease` says whether the disc can leave
   the drive: `NEEDED` while the import may still read it, `REMOVABLE`
   once the read ended, `EJECTED` when Scryer ejected it after the read
   (`ejectAfterRead`), `EJECT_FAILED` with `discEjectCode` when that eject
   failed; the disc can then be removed by hand. `HELD_FOR_DISC` means the disc left the drive,
   or another took its place, during the read: ask the operator to put the
   same disc back. Scryer checks the disc it finds and starts the read
   again only for that disc; `attentionCode` says why it still waits
   (`OPTICAL_DISC_REMOVED`, `OPTICAL_DISC_CHANGED`,
   `OPTICAL_ANOTHER_DISC_IN_DRIVE`, or `OPTICAL_DISC_UNREADABLE` when the
   disc put back could not be checked; take it out and put it back).

7. **Previews and menus, to tell titles apart.** Where the worker has a
   registered MakeMKV and its library, stills of the disc's titles come soon
   after the inspection, before any read. `OpticalEarlyPreviews.graphql`
   lists them for each title, up to six, with where each lies in the title:
   `atMs`, and the `chapter` that starts there. While `running` is true more
   may come. `state` says how it ended (`COMPLETE`, `PARTIAL`, `FAILED`) and
   `cause` why not all came: `SCRAMBLED` means the disc's copy protection
   keeps them back until it is read, `NO_REGISTRATION` and `LIBRARY_MISSING`
   that the worker has no registered MakeMKV or not its library,
   `LIBRARY_NOT_LOADED` that its system would not load that library,
   `NOT_SUPPORTED` that the worker is too old for it. `missing` gives a
   `cause` for one still. None of this stops an import. They stay after the
   read started.

   Longer previews are made from the read. A title
   can be previewed once every file it plays has arrived in Scryer's copy,
   which may be before the read is `READY`:
   `OpticalPreviewAvailability.graphql` answers `AVAILABLE` or
   `NOT_COPIED_YET` for each title, or `DISC_ON_WORKER` for all of them when
   `discPlace` is `WORKER`, because what is read never comes to Scryer. The
   worker draws the menu at the end of the read, and it is `NOT_READY` until then. Where the worker has a registered
   MakeMKV and its library, a disc's menu is fetched and drawn right after
   the inspection, before any read: `fetchingAhead` is true while that runs,
   which takes minutes as a rule (`status` can be `AVAILABLE` already), and up to two and a half hours for a
   protected menu in a slow drive. With `aheadFetchProgress` the worker
   reads a copy-protected menu from the disc (`READING_PROTECTED_MENU`) and
   has `readBytes` of the `totalBytes` it needs; it is null again once the
   menu is read and the worker draws it. `aheadFetch` says how the fetch ended
   (`NO_REGISTRATION`, `LIBRARY_MISSING`, `LIBRARY_NOT_LOADED` when the
   library is there and the worker's system would not load it,
   `WORKER_FFMPEG_UNSUPPORTED` when
   the worker's ffmpeg does no menu work, `SCRAMBLED` when the disc's copy
   protection kept the worker from reading the menu early, `STALLED` when
   the disc gave no more data for ten minutes, `NO_ROOM` when
   the worker's scratch folder is too full for the menu's files, and so on).
   `aheadFetchCause` says why, where the worker told: with `NO_ROOM` the
   `expectedBytes` needed and the `actualBytes` free, else the `file` it
   failed at and `ioFault`, how the worker's system failed there. It is null
   again once Scryer restarted. A failed early fetch never fails the read,
   and the menu then comes with the read.
   When no page came, `pagesOutcome` says why with `failure`, and its `cause`
   names the `file` at fault where the worker told; that one stays after a
   restart.
   `origin` says what the menu was drawn from: `LIBRARY_FETCH`, `PARTIAL_READ` or `FULL_READ`. Ask again after the
   read: buttons can change if the whole disc differs from the early files.
   `RequestOpticalPreview.graphql` asks a worker for `chapterFrames` or
   `scrubStrip` of a title, or a `clip` from `startMs`.
   `OpticalPreviews.graphql` shows when each is `READY`.
   Pictures and clips are for the operator's eyes: point them to the
   import in the web UI, at `/activity/optical?open=<import id>`, where
   **Preview** on a title shows its stills and what was made since, until the choice is confirmed, and again after
   **Change** or, for a film, when another title is picked. Previews are a
   selection aid only; they change nothing. For a series, a click on a menu
   button that plays a title opens the episode picker for that title. A
   play-all button opens none. Everything picked there is saved to the import's
   `draft` at once and is there again when the dialog is opened later or on
   another device. The dialog fills in the episodes Scryer
   suggests by itself, marks them, and never replaces what was chosen there;
   the operator starts the read with them, or confirms them with **Confirm
   choice** once the disc is read, the same as step 8.

8. **Choose and confirm.** Agree on the titles in plain terms, and send them
   with the start (step 6). When the read was started without them, or to
   change them before a title runs, `ConfirmOpticalImport.graphql`, which
   takes `answers` too:
   - **Film:** each chosen title (the film, or each version wanted) with
     `episodeIds: []`.
   - **Series:** each chosen title with the episodes it holds, all from one
     season, and no episode in two titles. Runs of one title's chapters
     may not share a chapter, and none goes beside the whole title.
   Confirming copies nothing at once; copies queue once the read is ready.
   `AnswerOpticalImport.graphql` changes the answers alone while the import
   is open; `answers` on `OpticalImport.graphql` shows them, with who
   accepted an unvouched read and when.

9. **Follow the import.** `progress` on `OpticalImport.graphql` tells where
   the whole import stands. Its `state` is `RUNNING` (it goes on by itself),
   `NEEDS_YOU` (some of it waits for the operator: see `attentionCode` and
   the titles), `DONE` (every title not cancelled is in the library) or
   `ENDED`. Its `stageCounts` counts the chosen titles at each stage.
   `OpticalImportTitles.graphql` gives each title's `state` (`PENDING`,
   `RUNNING`, `PLACED`, `HELD`, `FAILED`, `CANCELLED`), its `reasonCode`,
   and `progress`: its `stage` (`WAITING_FOR_DISC`, `QUEUED`, `PAUSED`,
   `COPYING`, `ENCODING`, `JOINING`, `PLACING`, then `PLACED`, `HELD`,
   `FAILED` or `CANCELLED`) and, while its job runs, `copy` with how far
   that stage is: `done` of `total` in the `unit` it names. A stage can have
   several passes, each counted from the start: while it is `COPYING`, each
   part of the disc is copied and then added to the title's file, and adding
   it is counted in bytes, as `JOINING` is. An import that ended has `state`
   `COMPLETED`, `CANCELLED`, `EXPIRED` or `FAILED`. A held, failed or cancelled title can
   be tried again with `RetryOpticalTitles.graphql` (`discTitleId: null`
   for all of them). While `readPhase` is `PAUSED` or `FAILED`, that starts
   the read again instead, and is refused as a start is. A title held with a `files` fact in `reasonFacts` plays
   files its read did not surely read whole: `OPTICAL_DISC_UNREADABLE` when
   the reader reported damage or the worker's checks found it,
   `OPTICAL_READ_NOT_DESCRAMBLED` when part of it is still scrambled and
   would not play, `OPTICAL_READ_INCOMPLETE_TITLE` when the files end before
   the title does, `OPTICAL_READS_DISAGREE` when two attempts at
   the read got different bytes of them, so neither copy is known to be
   right (`acceptUnvouched` never covers this), or `OPTICAL_READ_UNVOUCHED`
   when nothing is known to be wrong but nothing confirms them either (and
   `acceptUnvouched` was not answered).
   `evidence` is what the worker's checks found of the title, null when it
   did not check: `verdict` (`VOUCHED`, `DAMAGED`, `NOT_DESCRAMBLED`,
   `INCOMPLETE`, or `INCONCLUSIVE` with the cause in `undecided`), `checks`,
   `badSectors` of `expectedSectors`, `firstFault` with the `firstFile` and
   `firstSector` where it starts, and `reread`: the worker reads a disc once
   more by itself when a check fails, `SAME` means the second read was no
   better. `reasonFacts` gives `badSectors`, `bytes`, `firstBadFile` and
   `firstBadSector` for such a title. Say where it failed. Accepting a title
   that is still scrambled or cut short brings in a file that does not play
   whole: advise reading again. Only the
   titles that play such a file wait; the others go on. A title whose
   existing file is kept shows `OPTICAL_EXISTING_FILE_KEPT` instead,
   whatever its read was like. Show the files and ask: the operator can clean
   the disc and read it again (`StartOpticalImport.graphql` with the same
   import and library title, once no title is `RUNNING`; the choices are
   kept, and `SelectOpticalReader.graphql` may name another reader first),
   or accept the read as it is with
   `AcceptOpticalRead.graphql` (`discTitleId: null` for all of them). While
   the disc is read again nothing can be accepted. If that read fails before
   it delivers its files, the import goes back to the earlier read: `READY`
   with `earlierReadKept: true`, its titles held as before and still
   acceptable; `attentionCode` and `readersTried` tell of the read that
   failed. Trying
   such a title again holds it again; accepting releases it to be copied. After a read of `SELECTED_TITLES`
   every title that arrived goes on with nothing more asked. One that
   did not arrive is `HELD` with an `OPTICAL_TITLE_*` code: only another
   read brings it (`StartOpticalImport.graphql` again without `titles`, for
   those still missing).
   A title held with `OPTICAL_WORKER_COPY_GONE` or
   `OPTICAL_WORKER_COPY_DAMAGED` was to be made from a copy its worker no
   longer has whole: put the disc back and read it again
   (`StartOpticalImport.graphql` with the same import and library title).
   Trying the title again alone does not help.

10. **Cancel** (only on request): `CancelOpticalImport.graphql`. The read
    ends, the import closes `CANCELLED` and Scryer's copy of the disc is
    removed.
    `EjectOpticalDisc.graphql` opens the tray.
    In the web UI an open import is a row under **Activity**, **Optical
    discs**, with **Continue import**, **Cancel import**, which asks first,
    and **Eject**.

## Codes

`extensions.reason` on a refusal, or `attentionCode`, `endCode` or
`reasonCode` on the import, its titles or previews. Facts such as
`titleIds`, `episodeIds`, `driveId`, `files`, `requiredBytes` and
`availableBytes` come beside the code (`attentionFacts` on the import,
`reasonFacts` on a title).

- Setup: `OPTICAL_DISABLED` (turn on in step 1), `OPTICAL_WORKER_DISABLED`
  (Scryer's switch for the worker is off),
  `OPTICAL_WORKER_FFMPEG_UNSUPPORTED` (the worker does not run a recent
  enough build of Scryer's ffmpeg; `workerId` names it; see step 1),
  `OPTICAL_WORKER_PAUSED` (the worker is paused on its machine and starts no
  inspection or title scan; `workerId` names it; resume it there, then ask
  again; a queued read waits and starts by itself), `OPTICAL_SETTING_INVALID`.
- Drive and disc: `OPTICAL_DRIVE_NOT_FOUND`, `OPTICAL_DRIVE_BUSY` (another
  job holds it), `OPTICAL_DRIVE_PERMISSION_DENIED` (the worker cannot open
  the device; fix on its host), `OPTICAL_DISC_CHANGED`,
  `OPTICAL_DISC_REMOVED`, `OPTICAL_ANOTHER_DISC_IN_DRIVE`,
  `OPTICAL_DISC_UNREADABLE`, `OPTICAL_DISC_COPY_PROTECTED` (the drive
  refused to read the disc's information files because of its copy
  protection), `OPTICAL_DISC_FORMAT_UNSUPPORTED`, `OPTICAL_NAVIGATION_TOO_LARGE`,
  `OPTICAL_NAVIGATION_TIMED_OUT`, `OPTICAL_EJECT_FAILED`.
- Readers: `OPTICAL_READER_UNAVAILABLE` (the worker has no such reader
  ready, or libdvdcss was named for a disc that is no DVD),
  `OPTICAL_READER_KEYS_MISSING`
  (FreeMKV has no key for the disc; read it with a registered MakeMKV, or
  see step 2), `OPTICAL_READER_REGISTRATION_REQUIRED`
  (MakeMKV has no registration on that worker; see its `registration` and
  step 2), `OPTICAL_READER_CANNOT_OPEN`, `OPTICAL_READER_FAILED`,
  `OPTICAL_READER_AUTH_REFUSED` (the drive refused the reader; may be
  started again), `OPTICAL_READER_DRIVE_UNRESOLVED` (MakeMKV could not tell
  which drive holds the disc; start again or name another reader).
- Reading: `OPTICAL_DRIVE_READ_ERROR` (scratch, dirt or drive fault; clean
  the disc and start again), `OPTICAL_READ_HASH_MISMATCH` (start again),
  `OPTICAL_READER_STALLED` (the reader stopped making progress; clean the
  disc and start again), `OPTICAL_READS_DISAGREE` (two attempts read a file
  differently; read again or accept the read), `OPTICAL_READ_UPLOAD_FAILED` (a file did not reach
  Scryer from the worker; start again), `OPTICAL_READ_INCOMPLETE`,
  `OPTICAL_UPLOAD_VERIFICATION_FAILED`, `OPTICAL_WORKER_FAILED` (a fault of
  the worker's own; start again), `OPTICAL_WORKER_REFUSED` (the worker
  refused the read for a problem of its own; check the worker),
  `OPTICAL_WORKER_DISCONNECTED`, `OPTICAL_WORKER_BUSY` (the worker held
  another job; start again), `OPTICAL_WORKER_SCRATCH_INSUFFICIENT` and
  `OPTICAL_SCRATCH_INSUFFICIENT` (not enough space on the worker or on
  Scryer), `OPTICAL_PROFILE_NOT_FOUND` (the quality profile, or the
  transcode profile it names, no longer exists; see step 6).
- Reading chosen titles: `OPTICAL_TITLES_MODE_UNAVAILABLE` (the drive's
  worker has no MakeMKV that can do it; a start reads the whole disc),
  `OPTICAL_START_FAILED` (a start that waited for the disc's titles to be
  scanned could not go on; start again),
  `OPTICAL_TITLE_SCAN_TIMED_OUT` (scan again, or start and the whole disc is
  read),
  `OPTICAL_TITLE_NOT_OFFERED` (`titleIds` names chosen titles that cannot be
  read alone). Per title, it cannot be read alone:
  `OPTICAL_TITLE_NOT_LISTED`, `OPTICAL_TITLE_CLIP_NOT_OFFERED` (only as part
  of a longer title), `OPTICAL_TITLE_PART_OF_CLIP`,
  `OPTICAL_TITLE_LISTED_MORE_THAN_ONCE`, `OPTICAL_TITLE_CLIPS_DIFFER`,
  `OPTICAL_TITLE_CLIPS_UNKNOWN`, `OPTICAL_TITLE_OUTPUT_UNNAMED`,
  `OPTICAL_TITLE_NOT_MAPPED`: read the whole disc instead. Per title, the
  read did not deliver it: `OPTICAL_TITLE_READ_ERROR` (clean the disc),
  `OPTICAL_TITLE_HASH_MISMATCH`, `OPTICAL_TITLE_TOO_LARGE`,
  `OPTICAL_TITLE_READ_FAILED`, `OPTICAL_TITLE_READ_SKIPPED`,
  `OPTICAL_TITLE_NOT_READ`, `OPTICAL_TITLE_READ_STOPPED`,
  `OPTICAL_TITLE_READ_TIMED_OUT` (clean the disc), `OPTICAL_TITLE_SYNC_LOST`,
  `OPTICAL_TITLE_LIBRARY_ENDED`, `OPTICAL_TITLE_HELPER_FAILED`,
  `OPTICAL_TITLE_DISC_NOT_OPENED`: read again.
  `OPTICAL_TITLE_NOT_DECRYPTED` (part of the title is still scrambled) and
  `OPTICAL_TITLE_NOT_ON_DISC` (the disc does not have a part the title
  plays): read the whole disc instead. `OPTICAL_TITLE_DISC_CHANGED` (put the
  right disc back), `OPTICAL_TITLE_LIBRARY_MISSING` and
  `OPTICAL_TITLE_NO_REGISTRATION` (see the worker's MakeMKV, step 2),
  `OPTICAL_TITLE_LIBRARY_NOT_LOADED` (the worker's system would not load
  MakeMKV's library; the operator checks the MakeMKV installation there),
  `OPTICAL_TITLE_NO_ROOM` and `OPTICAL_TITLE_NOT_WRITTEN` (the worker's
  scratch folder is full or cannot be written).
- Import: `OPTICAL_IMPORT_NOT_FOUND`, `OPTICAL_IMPORT_NOT_READY` (too early
  for this step, a preview's files have not arrived yet, or a read is
  already queued or running),
  `OPTICAL_IMPORT_ENDED` (completed, expired or cancelled),
  `OPTICAL_IMPORT_CANCELLED`, `OPTICAL_READ_UNVOUCHED` (nothing is known to
  be wrong with the title's `files`, but nothing confirms them; accept the
  read or read again), `OPTICAL_READ_NOT_DESCRAMBLED` (part of the title is
  still scrambled; read again), `OPTICAL_READ_INCOMPLETE_TITLE` (the read
  ends before the title does; read again), `OPTICAL_EXISTING_FILES_UNANSWERED` (a chosen episode or film
  has a file; answer `existingFiles`), `OPTICAL_EXISTING_FILE_KEPT` (held
  because the answer was `KEEP`), `OPTICAL_DOLBY_VISION_LOST` (`titleIds`
  would lose Dolby Vision with this profile),
  `OPTICAL_PROFILE_NOT_ENCODABLE` (no connected worker encodes
  `videoFormat`, which `transcodeProfile` asks for), `OPTICAL_TITLE_FAILED`
  (a title failed with no cause recorded; try again),
  `OPTICAL_COPY_EXPIRED` (Scryer's copy of the
  disc expired; read it again), `OPTICAL_CURSOR_INVALID`.
- Selection: `OPTICAL_SELECTION_INVALID`, `OPTICAL_SELECTION_TOO_LARGE`,
  `OPTICAL_SELECTION_STALE`, `OPTICAL_SELECTION_LOCKED` (a chosen title
  already runs or was placed, a confirmed title would be removed, or the
  library title would change once a start waits or the disc is read), `OPTICAL_EPISODES_REQUIRED`,
  `OPTICAL_EPISODE_CHOSEN_TWICE`, `OPTICAL_EPISODE_NOT_IN_TITLE`,
  `OPTICAL_EPISODE_SEASONS_MIXED`, `OPTICAL_TITLE_PLAY_ALL`,
  `OPTICAL_TITLE_DUPLICATE`, `OPTICAL_TITLE_UNSUPPORTED` (the disc reader
  could not describe the title's contents, so it cannot be copied; leave
  it out), `OPTICAL_TITLE_NOT_RETRYABLE`, `OPTICAL_READ_NOT_ACCEPTABLE` (no
  chosen title is held for files its read could not read whole),
  `OPTICAL_TITLE_DELETED` (the library title was deleted first).
- Runs of chapters, with `titleIds`: `OPTICAL_PIECES_OVERLAP` (two chosen
  runs share chapters), `OPTICAL_PIECE_RANGE_INVALID` (not chapters of the
  title, or not in order), `OPTICAL_PIECE_CUT_INSIDE_CLIP` (the disc cannot
  be cut at that chapter; choose another), `OPTICAL_PIECE_MULTI_ANGLE` (a
  title with several camera angles is not split),
  `OPTICAL_PIECE_START_UNCLEAR` (the disc does not say where the chapter
  starts; choose another).
- Previews and menus: `OPTICAL_PREVIEW_UNAVAILABLE` (no connected worker
  can make previews; connect one that runs Scryer's ffmpeg), `OPTICAL_PREVIEW_LIMIT`, `OPTICAL_PREVIEW_NOT_FOUND`,
  `OPTICAL_PREVIEW_TIMED_OUT` (ask again),
  `OPTICAL_PREVIEW_CANNOT_BE_REMADE` (browsers cannot draw the kept
  preview, and the disc's copy it is made from is gone; a new import of
  the disc makes its own),
  `OPTICAL_MENU_PICTURE_NOT_FOUND`, `OPTICAL_PREVIEW_TICKET_INVALID` and
  `OPTICAL_PREVIEW_TICKET_EXPIRED` (the web player's short-lived access to
  a clip; reopening the clip asks for a new one). A failed preview's
  `reason` can also be `TRANSCODE_JOB_INPUT_SEEK_FAILED` (the worker's
  ffmpeg could not seek the disc copy to where the preview starts) or
  `TRANSCODE_JOB_INPUT_SEEK_LANDED_LATE` (its seek landed past the time
  asked for, twice); asking again may land differently.
- Making a title from its worker's own copy of the disc (`reasonCode` on
  its transcode job): `TRANSCODE_JOB_WAITING_FOR_DISC_COPY_WORKER` (the
  worker with the copy is away or off; the job goes on when it is back, and
  no other worker can take it), `TRANSCODE_JOB_WAITING_FOR_WORKER_SCRATCH`
  (that worker has no room for the title's file beside its copy; the job
  tries again by itself), `TRANSCODE_JOB_DISC_TITLE_CHANGED` (the title's
  file was not the same when the worker made it again after a restart;
  retry the import), `TRANSCODE_JOB_DISC_COPY_GONE` and
  `TRANSCODE_JOB_DISC_COPY_DAMAGED` (read the disc again, step 9). The
  import's title then carries `OPTICAL_WORKER_COPY_GONE` or
  `OPTICAL_WORKER_COPY_DAMAGED`.
- Copying a title (`reasonCode` on its transcode job): a DVD title whose
  play item has no video fails with `TRANSCODE_JOB_DISC_VIDEO_NOT_CARRIED`
  (`discItem` names the item); one whose audio tracks no play item carries
  fails with `TRANSCODE_JOB_DISC_AUDIO_NOT_CARRIED`. A track only some
  play items carry is kept, silent where it is missing.
- Key files: `OPTICAL_KEY_FILE_NAME_INVALID`, `OPTICAL_KEY_FILE_EMPTY`,
  `OPTICAL_KEY_FILE_TOO_LARGE`, `OPTICAL_KEY_FILE_LIMIT`,
  `OPTICAL_KEY_FILE_NOT_FOUND`, `OPTICAL_KEY_FILE_UPLOAD_BUSY` (another
  upload is running; try again after it).
- Registration key: `OPTICAL_MAKEMKV_KEY_INVALID` (what was entered cannot
  be a MakeMKV registration key; the operator checks it was copied whole).

A code not listed here: report it with the step it came from through
`scryer-report-bug`.

## Stop and ask

- Before every mutation.
- Before choosing MakeMKV, scanning for its titles, starting a read of
  `SELECTED_TITLES`, or turning on `autoFallback`, also by a registration key
  (give the network note first).
- When the operator asks for keys, a registration, or help reading a disc
  their readers cannot read: Scryer uses only the readers the worker has,
  the key file that came with it, and the key files and registration key the
  operator entered. Do not go further.
- When the choice of titles is unclear: show durations, chapters, tracks,
  `sameClipsAs` and the menu's buttons, and let the operator decide.
