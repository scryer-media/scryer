---
name: scryer-write-lifecycle-rules
description: Writes, validates, previews and saves Scryer lifecycle rules (Rego that decides, per title, season or episode, to unmonitor, delete files, delete titles, search, change quality profile, tag, move, fetch subtitles or notify after a grace period), puts them in dry run, and reads their candidates, holds and action runs through the GraphQL API, including how rules act on titles with more than one quality profile. Use it when an operator wants watched, old, unrequested, expired or space-hungry media cleaned up, wants titles tagged, moved or re-profiled automatically, wants to know what a lifecycle rule would delete or why a candidate is held, or wants to replace a cleanup tool with lifecycle rules.
---

# Write Scryer lifecycle rules

Complete `scryer-connect` first. All calls use its `gql.sh`:

```sh
C=path/to/skills/scryer-connect; R=path/to/skills/scryer-write-lifecycle-rules; O=$R/operations
gql() { "$C/scripts/gql.sh" "$@"; }
```

Importing Maintainerr rule groups is its own skill:
`scryer-migrate-from-maintainerr`.

## Rules for this skill

- Read-only steps run directly. Every write (save, edit, state change,
  evaluate now, exclusion): show a short summary, wait for a yes.
- **Deleting rules.** Before saving or putting in dry run any rule with a
  delete head, preview it and show the operator what it would act on: titles,
  seasons or episodes, file counts and sizes, and when. Never enable a rule
  that deletes; the operator arms it in the web UI after reviewing its
  candidates. Never change the instance switches. Never ask Scryer to act now
  (`runLifecycleActionHandlerNow`). Never run a rule against an instance
  without the operator’s go-ahead.
- Say “quality profile” for every profile, main or added. Never show or ask
  for a stored key.
- Read jq projections only. A rule’s source and a preview’s `facts` stay in
  files.
- Branch on `extensions.reason`, diagnostic `code`, `stateReason`,
  `stateCauseCode` and `holdReason`, never on message text.

## Permissions

| Step | Needs |
| --- | --- |
| Everything in this skill | `MANAGE_SYSTEM_SETTINGS` |
| A rule reading a person-targeted fact (save or preview) | also `MANAGE_PERMISSIONS`, else `LIFECYCLE_PERSON_TARGETING_PERMISSION_REQUIRED` |
| A preview’s `facts` document | also `MANAGE_PERMISSIONS` (null otherwise) |

## Rule model

- A lifecycle rule is one Rego module with a name, a library scope
  (`libraryIds`; empty means every library), a grace period, a schedule and,
  for deleting rules, `maxTitlesPerRun`. Rules are **created `DISABLED`**.
  `DRY_RUN` evaluates and records candidates but never acts; `ENABLED` acts.
- **Subjects and levels.** Each head has a level: bare heads act on the
  title, `_season` heads on one season, `_episode` heads on one episode. The
  rule is evaluated once per subject at each level its heads use.
  `input.facts` is always the title’s; `input.season` and `input.episode`
  hold the season’s or episode’s own facts at those levels.
- **Facts are observations**: known, absent (Scryer looked, no value) or
  unknown (could not find out). A rule reading an unknown fact is held
  (`UNKNOWN`) and acts on nothing.
- **Candidates.** A match opens a candidate (`OBSERVING`). After the grace
  period it is due; an `ENABLED` rule’s next run re-evaluates it and runs its
  actions, at most `maxTitlesPerRun` titles a run. A subject that stops
  matching cancels its candidate. Exclusions keep a title, season or episode
  out of one rule or all.
- **Nothing acts** unless the instance’s lifecycle switch is on, actions are
  not paused, and the rule is `ENABLED`.
- The built-in rule “Expired request leases” (`systemOwned`) deletes titles
  whose request lease expired; its name and source are fixed.
- Rego is v1 with the Rust regex engine: no lookaround, no backreferences
  (`../scryer-write-rules/references/regex.md`). `days_since(ts)` gives whole
  days to the evaluation time.

Every head, conflict, sequence and state: `references/actions.md`. Every
input field: `references/input-fields.md`. Every code: `references/codes.md`.

## Titles with more than one quality profile

A library can add quality profiles beside each title’s main one. Rules then
act on each quality profile’s files separately:

- A title with only its main quality profile is evaluated once, and that
  evaluation decides every head.
- A title with added quality profiles that are switched on is evaluated once
  for the whole title, over all its files, and once for each quality profile,
  main included, over that quality profile’s files alone. File facts
  (`has_file`, `file_count`, `files`, …) follow.
- **Whole-title heads** are decided once, by the whole-title evaluation:
  `delete_title`, `move_to_library`, `move_to_root`, `add_tags`,
  `remove_tags`, `monitor`, `unmonitor` and their season and episode forms,
  and `notify` and its forms. An `unmonitor` written beside
  `delete_files` is still a whole-title head: it unmonitors the title when
  the whole-title evaluation matches, apart from any one quality profile.
- **Per-quality-profile heads** are decided by each quality profile’s own
  evaluation: `delete_files`, `delete_season_files`, `delete_episode_files`,
  `search`, `set_quality_profile`, `fetch_subtitles`, `transcode_keep`,
  `transcode_replace`, and their season and episode forms.
- `input.quality_profile` limits a rule to one quality profile:
  `input.quality_profile.name == "Ultra-HD"` and
  `not input.quality_profile.main` (see
  `examples/added-profile-space-saver.rego`). The whole-title evaluation
  describes the main quality profile with `evaluation: "title"`.
- **Main quality profile’s `delete_files`:** unmonitors the title and deletes
  the main quality profile’s files, as before.
- **Added quality profile’s `delete_files`** (title level): switches that
  quality profile off for the title instead of unmonitoring, then deletes its
  files. Monitoring and the other quality profiles are left alone.
- **Season and episode deletes for an added quality profile** are refused
  with `LIFECYCLE_QUALITY_PROFILE_PARTIAL_DELETE_UNSUPPORTED`. Delete an added
  quality profile’s files at title level only.
- When the whole-title evaluation is in conflict or unknown, every quality
  profile’s evaluation of that title holds too (`actions_conflict`,
  `unknown_at_execution`).

**Warn the operator about this pair.** After the main quality profile’s
`delete_files` runs, the title is unmonitored and may still hold another
quality profile’s files. A separate rule with `delete_title` that matches
“unmonitored and has files” will then delete the whole title, those files
included, after its grace period. Before enabling either rule of such a pair,
preview both against the same titles and show the operator the result.

## Workflow

### 1. Agree the intent

Restate it in one sentence with concrete values, level, grace period and
scope, e.g. “in Quiet Harbor Films, delete the files of movies someone
watched over 60 days ago that nobody requested, after 14 days, at most 10 a
run”.

```sh
gql "$O/RuleLibraries.graphql" > libs.json
jq -c '.data.libraries[] | {id, name, facet}' libs.json
gql "$O/LifecycleRules.graphql" > rules.json
jq -c '.data.lifecycleRuleSets[] | {id, name, state, libraryIds, graceDays, heads: .declaredActions.heads, destructive: .declaredActions.destructive, loadRefusal}' rules.json
gql "$O/LifecycleGates.graphql" | jq -c .data.lifecycleInstanceGates
```

Check for an existing rule doing the same; two rules acting on one title act
independently.

### 2. Draft the source

Write `rule.rego`, starting from `examples/`:

- `examples/watched-movies-delete-files.rego`: title-level `delete_files`,
  `days_since`, a reason
- `examples/added-profile-space-saver.rego`: an added quality profile’s
  `delete_files`, `storage_roots`
- `examples/watched-episodes-delete.rego`: `delete_episode_files` reading
  `input.episode`

Start with `package rules` and `import rego.v1`. Valued heads take literals.

### 3. Validate (read-only)

```sh
jq -n --rawfile s rule.rego '{input: {regoSource: $s}}' > v-vars.json
gql "$O/ValidateLifecycleRule.graphql" v-vars.json > v.json
jq -c '.data.validateLifecycleRule | {valid, d: [.diagnostics[] | [.line, .column, .code, .message]], w: [.warnings[] | [.line, .code]], actions: .declaredActions}' v.json
```

Fix each diagnostic by `code` until `valid` is true.

### 4. Preview (read-only, acts on nothing)

Preview the draft against a library’s first titles (at most 50) or chosen
titles (`FindTitles.graphql` finds ids):

```sh
jq -n --rawfile s rule.rego --arg lib "<library id>" \
  '{input: {regoSource: $s, libraryIds: [$lib], graceDays: 14, libraryId: $lib, limit: 50}}' > pv-vars.json
gql "$O/PreviewLifecycleRule.graphql" pv-vars.json > pv.json
jq -r '.data.previewLifecycleRule.titles[] | select(.outcome != "NO_MATCH")
  | [.outcome, .titleName, .subjectLabel, .fileCount, .totalSizeBytes, (.dueAt // ""), (.actions.heads // [] | join(",")), (.reasonCodes | join(",")), (.errorCode // ""), (if .excluded then "excluded" else "" end)] | @tsv' pv.json
```

For a saved rule send `ruleSetId` instead of `regoSource`. Show the operator
a short table. `MATCH` would be acted on at `dueAt` (`dueAtIsEstimate` true
for a new match); `UNKNOWN` is held, its reason codes say which fact could
not be observed; `errorCode` means the rule failed for that subject.

A title with added quality profiles can appear on several rows, one per
evaluation, and a row does not name its quality profile. With
`MANAGE_PERMISSIONS`, `PreviewLifecycleRuleFacts.graphql` tells them apart:

```sh
gql "$O/PreviewLifecycleRuleFacts.graphql" pv-vars.json | jq -c '.data.previewLifecycleRule.titles[]
  | select(.outcome == "MATCH") | {titleId, subjectId, profile: .facts.quality_profile}'
```

Without it, say which heads each row decided and that the quality profile
is not shown.

### 5. Save (side effect: confirm first)

Show name, scope, grace period, schedule, heads, `maxTitlesPerRun` and, for a
deleting rule, the preview’s matches. The rule is saved `DISABLED`.

```sh
jq -n --rawfile s rule.rego --arg name "Watched movies in Quiet Harbor" --arg lib "<library id>" \
  '{input: {name: $name, description: "", regoSource: $s, graceDays: 14, libraryIds: [$lib], maxTitlesPerRun: 10}}' > c.json
gql "$O/CreateLifecycleRule.graphql" c.json | jq -c '.data.createLifecycleRuleSet.ruleSet'
```

`maxTitlesPerRun` is required for a rule that deletes. Omitting `schedule`
means every 8 hours.

### 6. Dry run and watch (side effects: confirm each)

- **Dry run:** `SetLifecycleRuleState.graphql` with
  `ruleSetId` and `state` `DRY_RUN`. It records candidates on its
  schedule and never acts.
- **Evaluate now** (optional, records candidates, acts on nothing):
  `RunLifecycleEvaluationNow.graphql` with `ruleSetId`. `started`
  false with a `message` means a switch, a disabled rule or a running pass
  stopped it.
- **Read candidates:**

```sh
jq -n --arg r "<id>" '{ruleSetId: $r, limit: 50}' > cand-vars.json
gql "$O/LifecycleCandidates.graphql" cand-vars.json | jq -r '.data.lifecycleCandidates[]
  | [.state, .titleName, .subjectLabel, .dueAt, (.heldSince // ""), .stateReason, (.stateCauseCode // ""), (.actions.heads // [] | join(","))] | @tsv'
```

  Candidates are empty while the instance’s lifecycle switch is off; say so.
- **Evaluation passes:** `LifecycleEvaluationRuns.graphql` with
  `ruleSetId` and `limit`: matched, unknown and error counts.
- **Action attempts** (once enabled): `LifecycleActionRuns.graphql`, by rule
  or `candidateId`; `status` is running, succeeded, already_satisfied, failed
  or held, with `holdReason` and `causeCode`.

Hold and failure reasons: `references/codes.md`.

### 7. Enable

- A rule with no delete head: `SetLifecycleRuleState.graphql` with
  `state` `ENABLED` after a yes. Say what it will do and to how many
  titles, and whether actions are paused on the instance.
- A rule that deletes: the operator arms it on the lifecycle rules page,
  which asks them to confirm its revision, library scope and current
  candidate count. This skill’s call is refused for it. Point them to the
  candidates first.

### 8. Edit, exclude, disable (side effects: confirm each)

- **Edit the source or grace period:** read it with `LifecycleRule.graphql`
  into a file, change, validate and preview again, then
  `UpdateLifecycleRuleSource.graphql` with `{input: {id, regoSource,
  graceDays}}`. Send `graceDays` every time: an omitted one resets to 0.
  An enabled deleting rule drops to `DRY_RUN` (`editedSinceEnabled`).
- **Rename, re-scope, reschedule, change the cap:**
  `UpdateLifecycleRuleMetadata.graphql` with `{input: {id, name,
  description, libraryIds}}`, plus `schedule` or `maxTitlesPerRun` to change
  them. Send the description back: an omitted one is cleared.
- **Exclude:** `ExcludeLifecycleSubject.graphql` with `titleId`,
  `subjectKind` (`TITLE`, `SEASON`, `EPISODE`), `subjectId` for a season or
  episode, `ruleSetId` (omit for every rule) and a reason. It applies at the
  next evaluation. List with `LifecycleExclusions.graphql`.
- **Disable:** `SetLifecycleRuleState.graphql` with `state` `DISABLED`.
  Deleting rules is not part of this skill.

## When something fails

- `gql.sh` exit 1 prints `code [reason]`; look the reason up in
  `references/codes.md`, then `scryer-connect/references/errors.md`.
- `MFA_STEP_UP_REQUIRED`: see `scryer-connect`. Ask the operator; do not work
  around it.

## Where the operator sees this

The Rules page’s lifecycle pane, `/automation/rules/lifecycle`, with its
`/try`, `/candidates` (exclusions too) and `/history` panes. The instance
switches head every pane.
