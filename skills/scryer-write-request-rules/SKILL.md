---
name: scryer-write-request-rules
description: Writes, validates, previews, saves and enables Scryer request rules (Rego that approves, denies or holds media requests and shapes what an approval creates), and approves or declines pending requests through the GraphQL API, including which added quality profiles an approval switches off. Use it when an operator wants rules to approve or refuse requests by rating, requester, library, storage or any other request fact, wants approvals to set a quality profile, lease, monitoring, audio languages, tags or switched-off quality profiles, asks why a request was approved, denied or left for review, or wants to approve or decline requests.
---

# Write Scryer request rules

Complete `scryer-connect` first. All calls use its `gql.sh`:

```sh
C=path/to/skills/scryer-connect; R=path/to/skills/scryer-write-request-rules; O=$R/operations
gql() { "$C/scripts/gql.sh" "$@"; }
```

## Rules for this skill

- Read-only steps run directly. Every write (save, edit, enable, approve,
  decline): show a short summary, wait for a yes.
- Say “quality profile”, never anything else, for the profiles a library adds.
  Never show the operator a stored key, and never ask them for one: they name
  quality profiles, you look the keys up (step 8).
- Read jq projections only, never a whole response. `inputDocument` and a
  rule’s source stay in files.
- Branch on `extensions.code`, `extensions.reason` and diagnostic `code`,
  never on message text.

## Permissions

| Step | Needs |
| --- | --- |
| List, read, validate, preview, save, edit, enable rules; read decisions | `MANAGE_CATALOG_SETTINGS` |
| A rule that reads `input.requester.*` (save or preview) | also `MANAGE_PERMISSIONS`, else `REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED` |
| List pending requests, approve, decline | `MANAGE_TITLES` on the request’s library |
| Approve with your own switched-off quality profiles | also `MANAGE_LIBRARY` on that library, or `MANAGE_CATALOG_SETTINGS` |
| Look up a library’s added quality profiles | `MANAGE_LIBRARY` on that library |

## Rule model

- A request rule is one Rego module with a name, a library scope
  (`libraryIds`; empty means every library) and an `enabled` flag. Rules are
  **created disabled**; enabling is a second call. There is no instance switch.
- Rules run when a request is submitted or edited, while the requester waits
  (100 ms budget), and in the requester’s pre-flight before submitting. Every
  enabled rule whose scope covers the request’s library runs. Approving later
  does not run them again.
- Each rule votes `approve`, `deny`, `manual`, or nothing (abstain).
  **deny beats manual beats approve.** A rule Scryer held (it read an unknown
  fact) or one that errored counts as `manual`.
- When no rule votes (none covers the library, or every one abstains), the
  requester’s library permission to skip review decides:
  approved with it (`library_permission`), manual review without it
  (`no_rule_matched`). A rule that is held or errors is never an abstention.
- Valued heads (`set_quality_profile`, `set_lease_days`,
  `disable_quality_profiles`, …) shape what an approval creates. They are
  collected from every rule that ran and was not held. Two rules setting
  different values for one head turn an auto-approval into manual review
  (`shaping_conflict`); a value that cannot apply to this request does the same
  (`shaping_invalid`).
- A rule decides media requests or bad-file reports, never both.
- Rego is v1 with the Rust regex engine: no lookaround, no backreferences
  (`../scryer-write-rules/references/regex.md`).

Every head and its value shape: `references/heads.md`. Every input field:
`references/input-fields.md`. Every code: `references/codes.md`.

## Workflow

### 1. Agree the intent

Restate it in one sentence with concrete values and the libraries, e.g.
“approve requests in Quiet Harbor Films rated PG-13 or lower; others wait for
review; approvals there switch off the Ultra-HD quality profile”. Ask only if a
value or the scope is unclear.

```sh
gql "$O/RuleLibraries.graphql" > libs.json
jq -c '.data.libraries[] | {id, name, facet}' libs.json
gql "$O/RequestRuleSets.graphql" > rules.json
jq -c '.data.requestRuleSets[] | {id, name, enabled, libraryIds, heads: .declaredActions.heads}' rules.json
```

Read existing rules first: an enabled rule with `deny` in the same scope wins
over anything new.

### 2. Draft the source

Write `rule.rego`. Start from `examples/`:

- `examples/rated-approve-with-profile-off.rego`: approve by certification
  rank, `disable_quality_profiles`, a reason code
- `examples/storage-and-lease.rego`: a deny with a reason, a held fact,
  `set_lease_days`

Start the file with `package rules` and `import rego.v1`; the server replaces
the package. Write every valued head as a plain literal: `head := value if {…}`.

### 3. Validate (read-only, runs directly)

Send the library scope you will save with: it decides which quality profile
names and monitoring policies are valid.

```sh
jq -n --rawfile s rule.rego --argjson libs '["<library id>"]' \
  '{input: {regoSource: $s, libraryIds: $libs}}' > v-vars.json
gql "$O/ValidateRequestRule.graphql" v-vars.json > v.json
jq -c '.data.validateRequestRule | {valid, d: [.diagnostics[] | [.line, .column, .code, .message]], w: [.warnings[] | [.line, .code]], heads: .declaredActions.heads}' v.json
```

Fix each diagnostic by `code` (`references/codes.md`) until `valid` is true.
`RULE_ADDED_QUALITY_PROFILE_UNKNOWN`: no library in the scope adds a quality
profile of that name; check the spelling with the operator or widen the
scope. `RULE_ADDED_QUALITY_PROFILE_AMBIGUOUS`: one library in the scope adds
two quality profiles with that name; the operator renames one in Settings.

### 4. Preview against real requests (read-only)

A preview runs one rule against a sample and saves nothing. Take samples from
pending requests:

```sh
jq -n --arg lib "<library id>" '{libraryIds: [$lib], limit: 20}' > p-vars.json
gql "$O/PendingMediaRequests.graphql" p-vars.json > pending.json
jq -c '.data.mediaRequests[] | {id, title, year, facet, requester: .requesters[0].username, outcome: .decision.policyOutcome}' pending.json
```

Build a sample from one request and preview the draft (or a saved rule with
`ruleSetId` instead of `regoSource`):

```sh
jq --arg id "<request id>" --rawfile s rule.rego '.data.mediaRequests[] | select(.id == $id)
  | {input: {regoSource: $s, sample: {userId: .createdByUserId, libraryId: .libraryId,
      externalIds: [.externalIds[] | {source, kind, value}],
      qualityProfileId: .requestedQualityProfileId, monitorType: .requestedMonitorType,
      leaseDays: .requestedLeaseDays}}}' pending.json > pv-vars.json
gql "$O/PreviewRequestRule.graphql" pv-vars.json > pv.json
jq -c '.data.previewRequestRule | {outcome: .decision.policyOutcome, fallback: .decision.fallbackReason,
  vote: .decision.votes[0] | {vote, held, reasonCodes, error}, shaping: .decision.shaping,
  partial: .metadataPartial, undefinedTags}' pv.json
```

Show the operator a short table: request, outcome, reason codes, what the
approval would set. `held: true` means a fact was unknown (the rule counts as
`manual`); `metadataPartial: true` says some metadata facts were unknown for
this sample. `undefinedTags` lists `add_tags` values no tag definition exists
for; they are dropped at approval until the operator defines them in Settings.
To see why a fact held, read one value from the file, never the whole document:
`jq '.data.previewRequestRule.inputDocument.observations.certification_rank' pv.json`.

### 5. Save (side effect: confirm first)

Show name, scope and heads; wait for a yes. The rule is saved disabled.

```sh
jq -n --rawfile s rule.rego --arg name "Family titles in Quiet Harbor" --argjson libs '["<library id>"]' \
  '{input: {name: $name, description: "", regoSource: $s, libraryIds: $libs}}' > c.json
gql "$O/CreateRequestRuleSet.graphql" c.json > created.json
jq -c '.data.createRequestRuleSet.ruleSet | {id, name, enabled, revision: .currentRevisionNumber}' created.json
```

A refusal with reason `REQUEST_RULE_RULE_VALIDATION_FAILED` carries
`extensions.diagnostics[]` (`code`, `line`); fix and repeat from step 3.

### 6. Enable, disable, edit (side effects: confirm each)

- **Enable / disable:** `SetRequestRuleEnabled.graphql` with
  `ruleSetId` and `enabled` true or false. Tell the operator first that every
  new request in the scope is decided by it from then on, and name its heads.
  A rule with `set_lease_days` can give titles a shorter lease, which makes
  them due for lease-expiry deletion sooner; say so.
- **Edit the source:** read it with `RequestRuleSet.graphql` into a file,
  change it, validate and preview again, then `UpdateRequestRuleSource.graphql`
  with `{input: {ruleSetId, regoSource}}`. Each save appends a revision.
- **Rename or re-scope:** `UpdateRequestRuleMetadata.graphql` with
  `{input: {ruleSetId, name, description, libraryIds}}`. Send the description
  back: an omitted one is cleared. A new scope is checked again, so
  `disable_quality_profiles` names may now be refused.

Deleting a rule is not part of this skill; disable it instead.

### 7. Explain a decision (read-only)

`PendingMediaRequests.graphql` carries each request’s `decision`. For one
request: `RequestRuleDecision.graphql` with its `requestId`. Recent
decisions across requests: `RecentRequestDecisions.graphql` with
`limit` and an `outcome` such as `MANUAL_REVIEW`.

```sh
gql "$O/RequestRuleDecision.graphql" d-vars.json > d.json
jq -c '.data.requestRuleDecision | {effectiveOutcome, policyOutcome, fallbackReason,
  votes: [.votes[] | {ruleSetName, vote, held, reasonCodes, error}], shaping}' d.json
```

`fallbackReason` (`references/codes.md`) says why no rule’s own approve or deny
decided. `policyOutcome` is what the rules concluded; `effectiveOutcome` is
what happened.

### 8. Approve or decline a pending request (side effects: confirm each)

**Decline:** `DismissMediaRequest.graphql` with its `requestId`. The
request becomes `REJECTED`; nothing is added to the library.
`reopenMediaRequest` puts it back if the operator changes their mind.

**Approve:** `ApproveMediaRequest.graphql`. The approval applies what you send,
not the rules’ other shaped values: pass the quality profile, lease and
monitoring the operator agrees to. Default to what the request asked for
(`requestedQualityProfileId`, `requestedMonitorType`); offer the rules’ shaped
values from `decision.shaping` where they differ. For quality profile ids by
name, `QualityProfiles.graphql`.

Switched-off quality profiles:

- Leave `disabledQualityProfileKeys` out (or null) to apply what the rules
  chose (`decision.shaping.disabledQualityProfiles.value`, by name). Say which
  quality profiles that switches off.
- To use the operator’s own choice instead, map the names they give to keys
  and send the list; `[]` switches none off. This needs the extra permission
  above. The main quality profile cannot be switched off.

```sh
jq -n --arg lib "<request libraryId>" '{libraryId: $lib}' > aq-vars.json
gql "$O/LibraryAddedQualityProfiles.graphql" aq-vars.json > added.json
jq -r '.data.libraryAddedQualityProfiles[].qualityProfileName' added.json   # names only, to show
jq --argjson names '["Ultra-HD"]' '[.data.libraryAddedQualityProfiles[]
  | select(.qualityProfileName as $n | $names | index($n)) | .key]' added.json > keys.json
jq -n --arg r "<request id>" --arg q "<quality profile id>" --slurpfile k keys.json \
  '{input: {requestId: $r, qualityProfileId: $q, disabledQualityProfileKeys: $k[0]}}' > ap.json
gql "$O/ApproveMediaRequest.graphql" ap.json > approved.json
jq -c '.data.approveMediaRequest | {titleId, searchError, claimError}' approved.json
```

Check that every name the operator gave matched one entry before sending; a
name with no match is not added by that library, so say so. A title already in
the library keeps its own quality profile choices; the list is ignored for it.
`searchError` or `claimError` set means the title was added but its first
search or its lease record failed; report it, do not retry the approval.

## When something fails

- `gql.sh` exit 1 prints `code [reason]`; look the reason up in
  `references/codes.md`, then `scryer-connect/references/errors.md`.
- `MEDIA_REQUEST_NO_LONGER_PENDING`: someone else decided it; re-list.
- `MFA_STEP_UP_REQUIRED`: see `scryer-connect`. Ask the operator; do not work
  around it.

## Where the operator sees this

Rules: the Rules page’s request pane, `/automation/rules/request`, with its
`/try` and `/decisions` panes. Requests: `/requests`.
