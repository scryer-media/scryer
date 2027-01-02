# Request rule codes

## Validation diagnostics (`diagnostics[].code`)

Returned by `validateRequestRule`, and inside `extensions.diagnostics` when a
save is refused with `REQUEST_RULE_RULE_VALIDATION_FAILED`.

| Code | Fix |
| --- | --- |
| `RULE_VOTE_REQUIRED` | Define a vote, a shaping head or `add_tags`. |
| `RULE_ACTION_VALUE_NOT_LITERAL` | Write the head's value as a literal; move the logic into the body. |
| `RULE_ACTION_VALUE_INVALID` | The literal breaks the head's shape or limit (`references/heads.md`). |
| `RULE_HEAD_DEFINED_AS_FUNCTION`, `RULE_ACTION_HEAD_FUNCTION` | A head is a rule, not a function: no arguments. |
| `RULE_MIXES_REPORT_AND_REQUEST_HEADS` | Split into a request rule and a report rule. |
| `RULE_QUALITY_PROFILE_UNKNOWN` / `_AMBIGUOUS` | `set_quality_profile` names no quality profile, or two share the name. |
| `RULE_ADDED_QUALITY_PROFILE_UNKNOWN` | A `disable_quality_profiles` name is added by no library in the rule's scope. |
| `RULE_ADDED_QUALITY_PROFILE_AMBIGUOUS` | One library in the scope adds two quality profiles with that name. |
| `RULE_MONITOR_UNSUPPORTED` | No library in the scope accepts that monitor type. |
| `RULE_MONITOR_SEASONS_INVALID` | Season list empty, too long, or not whole numbers. |
| `RULE_MONITOR_SEASONS_UNSUPPORTED` | The scope has only movie libraries. |
| `RULE_AUDIO_LANGUAGE_UNKNOWN` | Not an audio language code Scryer knows. |
| `RULE_UNKNOWN_INPUT_PATH`, `RULE_DYNAMIC_INPUT_PATH` | Read a documented path, written out (`references/input-fields.md`). |
| `RULE_FOREIGN_DATA_REFERENCE`, `RULE_INPUT_IMPORT_UNSUPPORTED`, `RULE_WITH_TARGET_NOT_ALLOWED` | Read only `input`; no `data.`, no `import input`, no `with`. |
| `RULE_TARGETS_PERSON` | The rule reads `input.requester` and the key lacks `MANAGE_PERMISSIONS`. |
| `RULE_PACKAGE_REQUIRED` | Start the source with `package rules`. |
| `RULE_COMPILATION_ERROR` | Rego syntax; see `line` and `column`. |
| `RULE_UNREFERENCED_RULE` | Warning only: a helper nothing uses. |

## Refusal reasons (`extensions.reason`)

| Reason | Meaning |
| --- | --- |
| `REQUEST_RULE_RULE_VALIDATION_FAILED` | Save refused; read `extensions.diagnostics`. |
| `REQUEST_RULE_COMPILE_FAILED` | Source does not compile. |
| `REQUEST_RULE_PERSON_TARGETING_PERMISSION_REQUIRED` | Reads `input.requester` without `MANAGE_PERMISSIONS`. Ask the operator; do not drop the condition silently. |
| `REQUEST_RULE_LIBRARY_NOT_FOUND` | A scope library id is wrong. |
| `REQUEST_RULE_SET_NOT_FOUND` | Wrong rule id. |
| `REQUEST_RULE_FIELD_REQUIRED` | A required input field is empty. |
| `REQUEST_RULE_SAMPLE_REQUESTER_NOT_FOUND` / `REQUEST_RULE_SAMPLE_LIBRARY_NOT_FOUND` | Preview sample names no such user or library. |
| `REQUEST_RULE_TAG_*` | An `add_tags` value breaks the tag rules. |
| `REQUEST_RULE_DECISION_READ_FORBIDDEN` | The key may not read that decision. |
| `MEDIA_REQUEST_NO_LONGER_PENDING` | Someone already decided the request. |
| `MEDIA_REQUEST_TITLE_BEING_MODIFIED`, `MEDIA_REQUEST_TITLE_CHANGED_DURING_APPROVAL` | The title changed under the approval; read the request again, then ask before retrying. |
| `MEDIA_REQUEST_QUALITY_PROFILE_UNKNOWN`, `MEDIA_REQUEST_REQUESTED_QUALITY_PROFILE_NOT_ALLOWED_LIBRARY` | Pick another quality profile. |
| `MEDIA_REQUEST_ONLY_DISMISSED_MEDIA_REQUEST_REOPENED` | Only a declined request can be reopened. |
| `PROFILE_SLOTS_UNKNOWN_KEY` | A key in `disabledQualityProfileKeys` is not one the library adds; look the keys up again. |
| `PROFILE_SLOTS_INVALID_KEY` | An empty or malformed key; rebuild the list from `libraryAddedQualityProfiles`. |

## Decision fallback (`fallbackReason`)

Null when a rule's own `approve` or `deny` decided. `fallback` is the same
answer as an enum (`RULE_MANUAL`, `HELD`, ...). A decision's `reasons` carry
`kind`: `RULE` for a code the rule wrote, `HOLD` for a fact Scryer could not
read, with `holdReason` naming which.

| Value | Meaning |
| --- | --- |
| `rule_manual` | A rule voted `manual`. |
| `held` | A rule read a fact Scryer could not observe. |
| `error` | A rule failed; its vote's `error` says why. |
| `no_rule_matched` | No rule voted and the requester may not skip review. |
| `library_permission` | No rule voted; the requester's permission to skip review approved it. |
| `shaping_conflict` | Two rules set one head to different values. |
| `shaping_invalid` | A shaped value cannot apply to this request. |
| `report_conflict` | Report rules disagreed on a bad-file report. |
