# What moves, and how

Tell the operator this before any change, counts filled from `summary.json`.

## Moved by the setup wizard's import (step d)

- Every title in a mapped root folder, with or without files. Titles with files on disk: library scan finds them. Import passes arr's monitored state and scan hints so the scan matches them to the right title.
- Library numbering of anime with a community layout: a title's first scan reads it from the file names and saves Official or Community seasons to match, without moving a file. When the names could be either, the scan links none of that title's files and leaves one pending import with reason `library_layout_choice_required`; the operator chooses the numbering on that pending import in the web UI.
- New files and previously scanned files without acquisition provenance or prior Arr evidence can receive available release names, groups, source, Remux classification, edition and revision. Linked download history can supply missing release details. Scryer uses its own measurements after a successful scan and keeps the stored resolution or video codec when the probe cannot determine it.
- Titles with no files (usually not released yet): added to the mapped library at the end of its scan, under arr's folder path. Scryer records the path and does not create the folder. They take the library's default quality profile and tags. A title arr gives no usable TMDB, IMDb or TVDB id for is not added and counts as a failed entry in the scan's warning.
- Monitored state: applied to every imported title, down to single seasons and episodes. A series added while its metadata could not be fetched gets its season and episode state when Scryer first fetches it.
- Import run again: adds arr titles Scryer does not have, with arr's monitored state. Titles already in that library before the run keep the monitored state they have in Scryer (title, seasons, episodes), whatever arr says, also when the first import missed them. A title deleted in Scryer but still in arr is added again. Scryer records this per library since 0.24.1: in a library last imported with an older version, the first run after the upgrade sets arr's state on every matched title once more, so say so before running it.
- Root folders: each arr root folder (and each folder titles actually live in) maps to a Scryer library root. Paths may differ when Scryer runs in a container.
- Libraries: created per facet where none exists, each with the quality profile and scoring persona chosen in the wizard's Quality step. Existing library only gains roots.
- Library settings: rename on or off, NFO and plexmatch writing, Linux permissions (chmod, chown group), specials monitoring, and the default quality profile when it matches one Scryer profile without ambiguity.
- Download clients: created in Scryer for the ones the operator selects. Arr masks secrets as `********`, so a client whose password or API key is needed asks for it again (`requiresPasswordOverride`, `apiKeyPresent: false`).
- Indexers: same as download clients. With Prowlarr connected, its indexers are offered instead.

## Handled by this skill (each step asks first)

- Custom formats and their scores: Scryer reads them from arr and saves one disabled rule set per format, scored from the arr quality profiles; formats it cannot translate are listed, not saved (`custom-formats.md`)
- Quality profiles: copy a Scryer profile, set tiers, cutoff and score floors (`manual-areas.md`)
- Delay profiles: `UpsertDelayProfile`
- Naming templates: `UpdateMediaSettings`, rewritten in Scryer's template syntax
- Tags: `CreateTitleTagDefinition`, then `UpdateTitleTags`
- Notifications: `CreateNotificationChannel` plus one subscription per event type
- Sonarr release profiles: rewritten as a rule set with `scryer-write-rules`
- Remote path mappings: download client's `remote_path_mappings`, through `scryer-configure-acquisition`

## Manual or unsupported

- Import lists: no arr equivalent to map to automatically. Operator sets up Scryer lists in the web UI.
- Import list exclusions (Radarr): no API to import them.
- Auto-tagging rules: no equivalent.
- History and blocklist: not imported. Arr keeps its own.
- Quality definitions (size limits per quality): Scryer scores sizes itself. Use a rule (`scryer-write-rules`) for hard size limits.
- Arr naming tokens: not translated by the import. This skill rewrites them by hand.

## Where the import runs

Operator skips first-run setup and creates an API key in the browser. Agent
then re-enters setup through the API, as **Settings → General → Run setup
wizard** does, and runs the wizard's import in wizard order, ending with
`completeSetup` for the import run, which erases the copy of client and
indexer secrets stored for that run. This skill only adds roots, never removes
one.
