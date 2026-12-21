# Request rule heads

A rule says what it wants only through these rule names. Any other rule name
is your own helper and means nothing to Scryer. A rule must define a vote, a
shaping head or `add_tags` (`RULE_VOTE_REQUIRED`).

Every valued head takes a **plain literal**, never a computed value
(`RULE_ACTION_VALUE_NOT_LITERAL`). Conditions go in the body:

```rego
set_lease_days := 30 if { input.library.facet == "movie" }
disable_quality_profiles := ["Ultra-HD"] if { quiet_storage }
reasons contains "family_rated" if { family_rated }
```

## Votes

| Head | Shape | Effect |
| --- | --- | --- |
| `approve` | `approve if {…}` | Vote to approve. |
| `deny` | `deny if {…}` | Vote to refuse. Beats every other vote. |
| `manual` | `manual if {…}` | Leave the request for a person. Beats `approve`. |

No vote is an abstention.

## Shaping (what an approval creates)

Collected from every rule that ran and was not held. Two rules that set one
head to different values turn an auto-approval into manual review
(`shaping_conflict`, head listed in `shaping.conflicts`). A value that cannot
apply to this request does the same (`shaping_invalid`, head in
`shaping.invalid`).

| Head | Value | Checked when saving |
| --- | --- | --- |
| `set_quality_profile` | one quality profile name, e.g. `"HD-1080p"` | `RULE_QUALITY_PROFILE_UNKNOWN`, `RULE_QUALITY_PROFILE_AMBIGUOUS` |
| `set_lease_days` | number 0 to 3650; `0` keeps the title forever | range |
| `set_monitor` | one monitor type the scope's libraries accept, e.g. `"futureEpisodes"` | `RULE_MONITOR_UNSUPPORTED`; never with `set_monitor_seasons` |
| `set_monitor_seasons` | non-empty number list, at most 1000, e.g. `[1, 2]` | `RULE_MONITOR_SEASONS_INVALID`; `RULE_MONITOR_SEASONS_UNSUPPORTED` when the scope has only movie libraries |
| `set_required_audio_languages` | at most 16 codes, `[A-Za-z_-]+`, 32 bytes each, e.g. `["eng"]` | `RULE_AUDIO_LANGUAGE_UNKNOWN` |
| `set_preferred_audio_languages` | as above, in order | `RULE_AUDIO_LANGUAGE_UNKNOWN` |
| `disable_quality_profiles` | at most 16 non-blank quality profile names, e.g. `["Ultra-HD"]` | `RULE_ADDED_QUALITY_PROFILE_UNKNOWN`, `RULE_ADDED_QUALITY_PROFILE_AMBIGUOUS` |

`set_lease_days` is marked destructive: a shorter lease than the requester
asked for can make the title due for lease-expiry deletion sooner.

### `disable_quality_profiles`

Names quality profiles a library adds beside the title's main one; the
approval creates the title with those switched off.

- **Saving and validating** check every name against the libraries in the
  rule's scope: `RULE_ADDED_QUALITY_PROFILE_UNKNOWN` when no library in the
  scope adds a quality profile of that name, and
  `RULE_ADDED_QUALITY_PROFILE_AMBIGUOUS` when one library in the scope adds two
  with that name. On `validateRequestRule` they are diagnostics with
  `valid: false`. On save they arrive as reason
  `REQUEST_RULE_RULE_VALIDATION_FAILED` with `extensions.diagnostics[].code`.
  Changing the scope with `updateRequestRuleMetadata` checks them again.
- **At a request**, names map to the request library's added quality
  profiles. A name another library in the scope adds, but this one does not,
  is skipped. A name no library in the scope adds any more, or one that has
  become ambiguous, makes the head invalid: the request goes to manual review
  with `shaping_invalid`.
- The main quality profile can never be switched off.
- The resolved choice is stamped on the request. Approving without
  `disabledQualityProfileKeys` applies it.

## Tags, notices, reasons

| Head | Value | Notes |
| --- | --- | --- |
| `add_tags` | at most 16 tags, 64 characters, `[A-Za-z0-9._ -]+` | Applied only on approval. A tag with no definition is dropped (`undefinedTags` in a preview). The prefix `scryer:` is refused. Codes `REQUEST_RULE_TAG_*`. |
| `notify` | text, at most 500 bytes | Added to the notification sent when the request is submitted. |
| `reasons` | `reasons contains "code" if {…}`, at most 32 codes of 120 bytes | Stable codes shown to approvers and to the requester. |

## Report rules

`mark_bad` and `reject_report` decide bad-file reports. A rule uses them or
the heads above, never both (`RULE_MIXES_REPORT_AND_REQUEST_HEADS`). Report
rules are not covered by this skill.
