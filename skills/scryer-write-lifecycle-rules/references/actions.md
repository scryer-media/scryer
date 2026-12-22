# Lifecycle rule heads and actions

A rule says what to do only through these rule names; anything else is your
own helper. A rule must define at least one head (`RULE_ACTION_REQUIRED`).
Valued heads take a plain literal: `add_tags := ["stale"] if {…}`.

## Heads

The suffix sets the level. A rule is evaluated at every level its heads use:
title heads once per title, `_season` heads once per season (specials
included), `_episode` heads once per episode.

| Title head | Season head | Episode head | Value | Does |
| --- | --- | --- | --- | --- |
| `unmonitor` | `unmonitor_season` | `unmonitor_episode` | yes | Stop monitoring the subject and what is under it. |
| `monitor` | `monitor_season` | `monitor_episode` | yes | Monitor the subject. |
| `delete_files` | `delete_season_files` | `delete_episode_files` | yes | Unmonitor, then delete the subject's files. **Deletes.** |
| `delete_title` | | | yes | Delete the title and its files. **Deletes.** |
| `fetch_subtitles` | `fetch_season_subtitles` | `fetch_episode_subtitles` | yes | Search for subtitles. |
| `notify` | `notify_season` | `notify_episode` | text, at most 500 bytes | Send a notification naming the rule and subject. |
| `search` | | | yes | Search for the title. |
| `set_quality_profile` | | | quality profile name | Change the title's quality profile. |
| `add_tags`, `remove_tags` | | | tag list | Add or remove tags; a tag must be defined. |
| `move_to_library` | | | library name | Move the title into another library of the same facet. |
| `move_to_root` | | | root folder path | Move the title to another root folder of its library. |
| `transcode_keep` | `transcode_season_keep` | `transcode_episode_keep` | transcode profile name | Queue a transcode of the subject's files; the original stays. |
| `transcode_replace` | `transcode_season_replace` | `transcode_episode_replace` | transcode profile name | Queue a transcode of the subject's files; the original goes to the recycle bin once the transcode is placed. **Deletes.** |

A transcode head always names its choice: a bare `transcode` head is refused
(`RULE_TRANSCODE_CHOICE_REQUIRED`). A file the profile already made at its
current revision, or one with an open transcode job of that profile, is not
queued again. A Remux profile copies Blu-ray and DVD discs only: no media file
gets a job under it, so `transcode_replace` naming one never recycles anything.

Names in `set_quality_profile`, `move_to_library`, `move_to_root` and the
transcode heads are checked when saving: `LIFECYCLE_QUALITY_PROFILE_NOT_FOUND`,
`LIFECYCLE_MOVE_LIBRARY_NOT_FOUND`, `LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH`,
`LIFECYCLE_MOVE_ROOT_NOT_FOUND`, `LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND`. A
transcode profile name must match exactly.

`reasons contains "code" if {…}` adds stable reason codes to a match; they
show on previews and candidates.

## Conflicts

One rule cannot apply these together to a title and any part of it:

- a `monitor*` head with an `unmonitor*`, `delete*` or `delete_title` head;
- `move_to_library` with `move_to_root` or any delete;
- `move_to_root` with any delete;
- a `transcode*_keep` head with a `transcode*_replace` head
  (`RULE_TRANSCODE_KEEP_AND_REPLACE` when both sit at one level).

A candidate caught in such a pair is held (`actions_conflict`, and
`actionsConflict` on the candidate names the other side) and runs nothing.
A transcode is also held with `actions_conflict` when the file's quality
profile, or another rule's open job, already transcodes it with the same
profile and the other keep or replace choice. A delete or move decided for
the same subject replaces its transcode: the transcode is dropped.

## Order and sequences

Decided heads run in this order: add tags, remove tags, set quality profile,
monitor, search, fetch subtitles, move to library, move to root, transcode,
unmonitor, delete files, delete title, notify.

When a candidate opens, its decided heads are fixed as an ordered step
sequence (`UNMONITOR`, `DELETE_FILES`, `CHANGE_QUALITY_PROFILE`, `SEARCH`,
`ADD_TAGS`, `REMOVE_TAGS`, `DELETE_TITLE_AND_FILES`, `MONITOR`,
`FETCH_SUBTITLES`, `MOVE_TO_LIBRARY`, `MOVE_TO_ROOT`, `TRANSCODE_KEEP`,
`TRANSCODE_REPLACE`). A `DELETE_FILES` step
always follows an `UNMONITOR` step for the same subject. At execution the
rule is evaluated again; a subject that no longer matches, or now decides
different actions, is held rather than acted on with stale steps.

## Grace, schedule, cap

- `graceDays` (0 to 3650, default 0): a subject must match continuously this
  long before its actions are due. It belongs to the revision. A subject that
  stops matching cancels its candidate; matching again starts a new clock.
- `schedule`: when the rule evaluates and then acts. Omitted means every 8
  hours. Kinds: `MANUAL`, `INTERVAL` (`everySeconds`, at least 60), `DAILY`
  and `WEEKLY` (`timeLocal` `HH:MM`, `days`), `CRON` (`expression`), in host
  local time.
- `maxTitlesPerRun`: the most titles acted on in one run; the rest wait for
  the next run. Required for a rule that deletes
  (`LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED`), and it cannot be cleared on
  one.

## States and gates

- Rule `state`: `DISABLED` (stored, never evaluated; every new rule),
  `DRY_RUN` (evaluates and records candidates, never acts), `ENABLED`
  (acts on due candidates).
- Enabling a rule that deletes needs a confirmation of the reviewed revision,
  library scope and current candidate count. The operator does that in the
  web UI.
- Editing the source or scope of an enabled rule that deletes drops it to
  `DRY_RUN` (`editedSinceEnabled: true`) until it is enabled again.
- Instance gates: `enabled` (rules are evaluated and candidates shown at all)
  and `actionsPaused` (no rule acts). A fresh instance has lifecycle off and
  actions paused. Nothing acts unless lifecycle is on, actions are not
  paused, and the rule is `ENABLED`.
