# Request rule input

The document a request rule reads. `requestRuleInputReference` (a query
returning JSON) lists every fact with its type; read it only for a fact not
named here, and project the one entry you need.

## Known, absent, unknown

Each fact is observed three ways:

- `input.observations.<fact>` is the full envelope:
  `{"status": "known", "value": …}`, `{"status": "absent", "reason": …}` (Scryer
  looked and there is no value) or `{"status": "unknown", "reason": …}`
  (Scryer could not find out).
- `input.facts.<fact>` is the known value alone. Absent and unknown are both a
  missing key there.

A rule that reads a fact which is **unknown** for this request is held by
Scryer and counts as `manual`; its vote shows `held: true`. Absent is an
answer, not a hold. So `not input.facts.is_adult` is true only when
`is_adult` is absent or false, never because it could not be read. To act on
absence explicitly, read `input.observations.<fact>.status == "absent"`.

## Fixed sections

| Path | Meaning |
| --- | --- |
| `input.schema_version` | `1` |
| `input.evaluation_time` | RFC3339, one clock for the whole evaluation |
| `input.now.weekday`, `input.now.hour_utc` | lowercase weekday and hour, UTC |
| `input.library.{id, name, facet, is_default}` | the request's library; `facet` is `movie`, `series` or `anime` |
| `input.request.origin` | `manual`, `public_list` or `personal_list` |
| `input.request.{title, year, external_ids}` | what was requested |
| `input.request.{quality_profile_id, quality_profile_name}` | the quality profile asked for |
| `input.request.{monitor_type, monitor_selection_season_count, monitor_selection_seasons}` | monitoring asked for |
| `input.request.{lease_forever, lease_days}` | lease asked for |
| `input.request.{required_audio_languages, preferred_audio_languages}` | audio asked for |
| `input.request.list.{subscription_id, name, scope, mode, provider, owner_is_requester, owner_list_policy, rank, is_watchlist, source_type}` | set for a list request only |

### Requester (person-targeted)

`input.requester.{user_id, username, account_kind, app_permissions,
library_permissions, linked_providers, created_at, last_login_at,
account_age_days}`. Reading anything under `input.requester` makes the rule
person-targeted: saving or previewing it needs `MANAGE_PERMISSIONS`
(`REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED`).

## Facts (`input.facts.<name>`)

Ratings:

- `age_rating`, `certifications`, `certification_label`
- `certification_rank`: 0 G, TV-Y, TV-Y7, TV-G; 1 PG, TV-PG; 2 PG-13, TV-14;
  3 R; 4 NC-17, TV-MA
- `commonsense_recommended`

Metadata: `genres`, `canonical_tag_keys`, `themes`, `is_adult`, `rating`,
`ratings_by_source` (read with `object.get`), `tmdb_vote_average`,
`tmdb_vote_count`, `popularity`, `runtime_minutes`, `original_language`,
`country`, `network`, `studio`, `content_status`, `release_date`,
`first_aired`, `release_age_days`, `award_count`, `awards`.

Requested quality profile: `quality_profile_tiers`,
`quality_profile_max_resolution`, `quality_profile_allows_upgrades`.

Catalog and history: `exists_in_library_ids`, `previous_request_count`,
`previously_denied`, `previously_approved`, `pending_request_count`,
`approved_last_30d`, `denied_last_30d`, `total_approved`,
`active_lease_count`, `days_since_last_request`, `library_title_count`.

Series and anime only: `season_count`, `episode_count`,
`aired_episode_count`, `unaired_episode_count`, `next_episode_air_date`.

Movies only: `theatrical_release_date`, `digital_release_date`,
`physical_release_date`, `home_release_available`, `days_until_release`.

Demand and lists: `other_requester_count`, `pending_by_other_requester`,
`on_requester_watchlist`, `requester_watchlist_days`, `list_excluded`,
`requester_titles_in_library_count`.

Storage of the library's root: `storage_root_id`, `storage_available_bytes`,
`storage_total_bytes`, `storage_available_percent`.

A preview's `inputDocument` is the exact document one sample saw. Read single
paths from it with jq; never print it whole.
