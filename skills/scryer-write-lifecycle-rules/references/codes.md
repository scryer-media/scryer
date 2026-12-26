# Lifecycle rule codes

## Validation diagnostics (`diagnostics[].code`)

Common ones from `validateLifecycleRule`, and inside
`extensions.diagnostics` when a save is refused with
`LIFECYCLE_RULE_VALIDATION_FAILED`. The diagnostic names shared with request
rules (`RULE_UNKNOWN_INPUT_PATH`, `RULE_ACTION_VALUE_NOT_LITERAL`,
`RULE_COMPILATION_ERROR`, …) mean the same as in
`../scryer-write-request-rules/references/codes.md`.

| Code | Fix |
| --- | --- |
| `RULE_ACTION_REQUIRED` | Define at least one head (`references/actions.md`). |
| `RULE_ACTION_READS_OTHER_LEVEL` | A title head reads `input.season` or `input.episode`, or a season head reads `input.episode`, or the reverse. Read only the head's own level and `input.facts`. |
| `RULE_PACKAGE_REQUIRED` | Start the source with `package rules`. |
| `RULE_TRANSCODE_CHOICE_REQUIRED` | A bare `transcode` head; write `transcode_keep` or `transcode_replace`. |
| `RULE_TRANSCODE_KEEP_AND_REPLACE` | Keep and replace at one level; pick one. |

## Refusal reasons (`extensions.reason`)

Saving and validating:

| Reason | Meaning |
| --- | --- |
| `LIFECYCLE_RULE_VALIDATION_FAILED`, `LIFECYCLE_RULE_COMPILE_FAILED`, `LIFECYCLE_RULE_SOURCE_INVALID` | Fix the source; read `extensions.diagnostics`. |
| `LIFECYCLE_ACTION_HEAD_REQUIRED` | The source defines no head. |
| `LIFECYCLE_FIELD_REQUIRED` | A required input field is empty. |
| `LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED` | Reads a person-targeted fact without `MANAGE_PERMISSIONS`. Ask the operator; do not drop the condition silently. |
| `LIFECYCLE_GRACE_PERIOD_INVALID`, `LIFECYCLE_GRACE_PERIOD_OUT_OF_RANGE` | `graceDays` must be 0 to 3650. |
| `LIFECYCLE_RULE_MAX_TITLES_PER_RUN_REQUIRED` | The rule deletes; send `maxTitlesPerRun` (extension `destructiveActions` lists the heads). |
| `LIFECYCLE_RULE_MAX_TITLES_PER_RUN_INVALID` | At least 1. |
| `LIFECYCLE_QUALITY_PROFILE_NOT_FOUND`, `LIFECYCLE_MOVE_LIBRARY_NOT_FOUND`, `LIFECYCLE_MOVE_LIBRARY_FACET_MISMATCH`, `LIFECYCLE_MOVE_ROOT_NOT_FOUND`, `LIFECYCLE_TRANSCODE_PROFILE_NOT_FOUND` | A name in a valued head matches nothing usable. |
| `LIFECYCLE_RULE_REVISION_CONFLICT` | Someone saved in between; read the rule again. |
| `LIFECYCLE_RULE_SET_NOT_FOUND` | Wrong rule id. |
| `LIFECYCLE_SYSTEM_RULE_READ_ONLY`, `LIFECYCLE_SYSTEM_RULE_RENAME_REFUSED`, `LIFECYCLE_SYSTEM_RULE_DELETE_REFUSED` | The built-in rule's name and source are fixed. |
| `LIFECYCLE_RULE_DELETE_HAS_ACTION_HISTORY` | The rule has acted; disable it instead. A rule that never acted is deleted with its candidates. |
| `LIFECYCLE_RULE_DELETE_HAS_ACTIVE_CANDIDATES` | The rule is acting on a title right now; disable it, then delete it once that action finishes. |

Preview:

| Reason | Meaning |
| --- | --- |
| `LIFECYCLE_PREVIEW_TITLE_LIMIT_EXCEEDED`, `LIFECYCLE_PREVIEW_SUBJECT_COUNT_OUT_OF_RANGE` | At most 50 titles per preview. |
| `LIFECYCLE_PREVIEW_SUBJECT_OUTSIDE_LIBRARIES` | A title is outside the rule's libraries. |
| `LIFECYCLE_PREVIEW_NO_DECISION` | A subject got neither a decision nor an error from the rule. |
| `LIFECYCLE_SUBJECT_NOT_FOUND`, `LIFECYCLE_SUBJECT_ID_REQUIRED`, `LIFECYCLE_SUBJECT_KIND_INVALID`, `LIFECYCLE_MOVIE_HAS_NO_EPISODES` | A subject in the selection or exclusion is wrong. |

State changes:

| Reason | Meaning |
| --- | --- |
| `LIFECYCLE_ARM_CONFIRMATION_STALE`, `LIFECYCLE_ARM_COUNT_MISMATCH` (extension `currentCount`), `LIFECYCLE_RULE_CHANGED_WHILE_CONFIRMING` | Arming a deleting rule needs a fresh confirmation; the operator re-reviews in the web UI. |
| `LIFECYCLE_RULE_HAS_NO_EFFECT` | The rule's actions never change anything; it can only run as a dry run. |
| `LIFECYCLE_RULE_ACTIONS_UNREADABLE` | Saved before rules declared actions; save the source again. |
| `LIFECYCLE_ACTION_RUN_RULE_REQUIRED` | Acting now needs a rule; this skill never acts now. |

Rule `loadRefusal`: `LIFECYCLE_RULE_ACTIONS_UNREADABLE`, or
`LIFECYCLE_RULE_ARMED_WITHOUT_MAX_TITLES_PER_RUN` (enabled, deletes, no cap:
it evaluates but does not act until a cap is set).

## Execution (`stateCauseCode`, action run `causeCode`)

| Code | Meaning |
| --- | --- |
| `LIFECYCLE_QUALITY_PROFILE_PARTIAL_DELETE_UNSUPPORTED` | A season or episode delete for an added quality profile, or one whose quality profile cannot be resolved. Refused. |
| `LIFECYCLE_WHOLE_TITLE_FILE_DELETE_REFUSED` | A whole-title evaluation never deletes files; a quality profile's evaluation does. |
| `LIFECYCLE_FILE_COVERAGE_AMBIGUOUS`, `LIFECYCLE_FILE_TARGETS_CHANGED`, `LIFECYCLE_FILE_OWNERSHIP_CHANGED` | The files changed or cannot be attributed safely; nothing deleted. |
| `LIFECYCLE_SEQUENCE_STEP_PARAMETERS_INVALID`, `LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISSING`, `LIFECYCLE_DELETE_FILES_UNMONITOR_STEP_MISMATCH` | The stored step sequence is not runnable. |

## Hold and outcome reasons (`stateReason`, action run `holdReason`)

| Reason | Meaning |
| --- | --- |
| `no_match_at_execution`, `actions_changed_at_execution` | Re-evaluated at execution: no longer matches, or decides different actions. |
| `unknown_at_execution` | A fact became unknown at execution, or the whole-title evaluation is unknown for a quality profile's candidate. |
| `actions_conflict` | Conflicting heads across title and part, or a whole-title evaluation in conflict for a quality profile's candidate. |
| `playback_hold`, `playback_unknown` | A media server is playing the title, or could not be asked (holds deleting work only). |
| `watch_recheck_*` | Before acting on a watch or favourite fact, the media server showed a newer play or favourite, or could not be read back. |
| `active_acquisition`, `acquisition_unknown` | A download is in flight or cannot be checked. |
| `storage_deletion_in_progress`, `location_operation_hold` | Another file operation holds the title. |
| `pass_action_step_budget`, `pass_high_risk_step_budget` | This run's budget is spent; waits for the next. |
| `retry_pending`, `action_failed` | A step failed; retried or terminal. |
| `rule_not_eligible`, `action_not_declared`, `actions_not_runnable`, `action_not_fully_supported` | The rule's state or source no longer allows the step. |
| `title_missing`, `quality_profile_gone`, `quality_profile_unresolved` | The title or its quality profile is gone or cannot be resolved. |
| `tag_not_defined`, `tag_patch_conflict`, `monitoring_conflict`, `ambiguous_episode_file_coverage` | The change cannot be applied safely. |
| `move_library_unresolved`, `move_library_facet_mismatch`, `move_root_not_in_library`, `move_refused` | A move cannot go ahead. |
| `transcode_profile_unresolved` | No transcode profile has the name the rule gives any more. |
| `transcode_refused` | A file could not be queued for the transcode; `causeCode` is the first file's refusal code. The step retries. With `causeCode` `TRANSCODE_DISABLED_BY_ENVIRONMENT`, the server's host set `SCRYER_DISABLE_TRANSCODING`: nothing is queued until the host unsets it and restarts Scryer. |
| `lease_reclaimed` | A worker stopped mid-attempt; the attempt was closed out and the candidate picked up again. |
| `action_succeeded`, `already_satisfied` | Done, or nothing to do. |

Reason codes on a preview row or candidate (`reasonCodes`) are the rule's own
`reasons`, or, for `UNKNOWN`, the reasons the facts could not be observed.
