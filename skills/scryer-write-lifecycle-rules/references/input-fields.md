# Lifecycle rule input

The document a lifecycle rule reads for one subject. A preview's `facts`
field returns it per subject (needs `MANAGE_PERMISSIONS`); read single paths
with jq, never print it whole.

## Known, absent, unknown

Every fact is an observation:

- `input.observations.<fact>` is the envelope: `{"status": "known", "value": …}`,
  `{"status": "absent", "reason": …}` (Scryer looked; there is no value) or
  `{"status": "unknown", "reason": …}` (Scryer could not find out).
- `input.facts.<fact>` is the known value alone; absent and unknown are both a
  missing key there.

A rule that reads a fact which is **unknown** for this subject is held:
outcome `UNKNOWN`, its reason codes are the observation's reasons, and
nothing is acted on. There is no need to write a hold. So
`not input.facts.active_downloads` never matches because downloads could not
be read. Absent is an answer: `series_movies` is absent on a movie, so a rule
reading it there sees a missing key and is not held. A rule may also define
`unknown if {…}` to hold on a condition of its own.

`days_since(ts)` is a host helper: whole days from an RFC3339 timestamp to
`input.evaluation_time`. Undefined when its argument is.

## Fixed sections

| Path | Meaning |
| --- | --- |
| `input.schema_version` | `2` |
| `input.evaluation_time` | RFC3339, one clock for the whole pass |
| `input.subject.{subject_id, collection_id, kind, title_id, season_number, episode_id, facet, name, year}` | what is evaluated; `kind` is `title`, `season` or `episode`; `facet` lowercase |
| `input.library.{id, name}` | the title's library |
| `input.quality_profile.{id, name, main, evaluation}` | the quality profile this evaluation is for (below) |
| `input.facts`, `input.observations` | the **title's** facts, at every level |
| `input.season.{id, collection_id, season_number, facts, observations}` | present only when a season head is decided |
| `input.episode.{id, collection_id, season_number, episode_number, facts, observations}` | present only when an episode head is decided |

A title head reads `input.facts`. A season head may also read `input.season`,
an episode head `input.episode`. A head that reads the other level's section
is refused (`RULE_ACTION_READS_OTHER_LEVEL`).

### `input.quality_profile`

- `main`: whether this is the title's main quality profile.
- `evaluation`: `title` for the evaluation that decides whole-title heads,
  `quality_profile` for one quality profile's own evaluation.
- `id`, `name`: may be missing when the title names a quality profile Scryer
  cannot resolve; a comparison on them is then simply false.

A title with one quality profile gets a single `title` evaluation with
`main: true`. See SKILL.md, "Titles with more than one quality profile".

## Facts (`input.facts.<name>`, and the same names under season and episode)

In a quality profile's own evaluation, file facts (`has_file`, `file_count`,
`total_file_size_bytes`, `files`, `max_video_height`, the episode file counts)
describe that quality profile's files only.

- **Monitoring and provenance:** `monitored`, `tags`, `quality_profile_id`,
  `added_at`, `added_by_user_id`, `added_by_username`, `requested`,
  `requested_by_user_ids`, `requested_by_usernames`, `requested_at`,
  `days_since_added`.
- **Files:** `first_imported_at`, `last_upgraded_at`, `has_file`,
  `file_count`, `total_file_size_bytes`, `max_video_height`, `files[]`
  (`is_3d`, `size_bytes`, `quality`, `video_codec`, `video_width`,
  `video_height`, `video_bit_depth`, `video_hdr_format`,
  `video_bitrate_kbps`, `audio_codec`, `audio_channels`,
  `audio_bitrate_kbps`, `audio_languages`, `subtitle_languages`,
  `added_at`, `transcoded`, `transcode_profile`, `source`),
  `active_downloads`. `transcoded` is true for a file Scryer's transcoding
  made, and `transcode_profile` names the profile that made it. `source`
  (`quality`, `video_codec`, `video_height`, `video_bit_depth`,
  `video_hdr_format`, `audio_codec`, `audio_channels`, `size_bytes`)
  describes the file it was made from; for a file not transcoded it is the
  file itself.
- **Episodes and seasons:** `episode_count`, `episode_file_count`,
  `monitored_episode_count`, `policy_skipped_episode_count`,
  `episode_position_by_air_date`, `season_position_by_air_date`,
  `season_count`, `aired_episode_count`, `unaired_episode_count`,
  `missing_episode_count`, `aired_episode_file_percent`,
  `latest_season_number`, `latest_aired_episode_date`,
  `next_episode_air_date`.
- **Watching (anonymous):** `last_watched_at`, `watched_by_anyone`,
  `last_watched_by_anyone_at`, `play_count_total`.
- **Watching (person-targeted):** `watched_by_user_ids`,
  `watched_by_usernames`, `watched_by_users[]` (`user_id`, `username`,
  `last_played_at`, `play_count`), `watched_by_any_requester`,
  `watched_by_all_requesters`, `season_progress`,
  `requester_furthest_season_number`, `requester_furthest_episode_number`,
  `requester_furthest_season_progress_percent`,
  `requester_last_watched_season_number`,
  `requester_last_watched_episode_number`, `watch_progress_by_user`.
- **Watchlists and favourites:** `watchlisted_by_anyone`,
  `watchlist_added_at`, `watchlist_origins`, `favorited_by_anyone`
  (anonymous); `watchlisted_by_user_ids`, `watchlisted_by_usernames`,
  `watchlisted_by_any_requester`, `favorited_by_user_ids`,
  `favorited_by_usernames`, `favorited_by_any_requester`
  (person-targeted). Favourites are not read from Plex.
- **Leases:** `request_lease_state` (`none`, `dormant`, `active`, `expired`),
  `request_lease_expires_at`, `active_retention_claims`.
- **Lists:** `lists_added_by_list`, `lists_on_enabled_list`, `lists_names`,
  `lists_left_all`, `lists_left_at`, `lists_last_list_name`,
  `lists_enabled_ids`, `lists_public_count`, `lists_personal_count`,
  `lists_first_seen_at`, `lists_last_seen_at`, `lists_days_on_list`,
  `lists_best_rank`, `lists_on_leave`, `lists_left_handled`,
  `lists_membership_states`, `request_origin`, `request_list_name`.
- **Storage:** `storage_roots[]` (`root_id`, `path`, `available_bytes`,
  `total_bytes`, `available_percent`), the roots the subject's files are on.
  Unknown as a whole when any root has no usable figure
  (`storage_not_sampled`, `storage_sample_stale`,
  `storage_capacity_unavailable`).
- **Linked movies:** `series_movies[]` (`link_id`, `name`, `year`,
  `monitored`, `has_file`, `tags`); absent on a movie.
- **Metadata:** `runtime_minutes`, `original_language`, `series_status`,
  `first_aired`, `network`, `studio`, `country`, `popularity`,
  `release_date`, `genres`, `rating`, `ratings[]` (`source`, `value`,
  `normalized`, `votes`), `age_rating`, `certifications`,
  `certification_label`, `certification_rank`, `award_count`, `awards`.
  `theatrical_release_date`, `digital_release_date` and
  `physical_release_date` are retired: always unknown (`fact_retired`), so a
  rule reading them is always held.

## Person-targeted facts

`added_by_*`, `requested_by_*`, and every fact above marked person-targeted
name who did something. Saving or previewing a rule that reads one needs
`MANAGE_PERMISSIONS` (`LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED`). Prefer
the anonymous facts when the operator's intent allows.
