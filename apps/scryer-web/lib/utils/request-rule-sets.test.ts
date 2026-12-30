import test from "node:test";
import assert from "node:assert/strict";

import { readdirSync } from "node:fs";

import en from "../i18n/locales/en.ts";
import {
  REQUEST_FALLBACKS,
  REQUEST_HOLD_REASONS,
  type RequestShaping,
} from "../types/request-rule-sets.ts";
import {
  approvalDisabledQualityProfileKeys,
  approvalSwitchedOffKeys,
  loadedApprovalProfileChoice,
  REQUEST_STARTER_SOURCE,
  updatedApprovalProfileChoice,
  partitionRequestVotes,
  requestApprovalPrefill,
  requestDecisionOutcomeText,
  requestFallbackText,
  requestHoldReasonText,
  requestLeaseBadge,
  requestReasonsText,
  requestVoteLabelKey,
  requestDeclaredActionEntries,
  requestRuleReadsRequester,
  requestShapingConflicts,
  requestShapingEntries,
  titleClaimStateLabelKey,
} from "./request-rule-sets.ts";

test("a reason that is a sentence ends with one full stop in every language", async () => {
  const locales = readdirSync(
    new URL("../i18n/locales/", import.meta.url),
  ).filter((file) => file.endsWith(".ts"));
  assert.ok(locales.length >= 25);
  for (const file of locales) {
    const { default: dictionary } = (await import(
      `../i18n/locales/${file}`
    )) as { default: Record<string, string> };
    for (const fallback of REQUEST_FALLBACKS) {
      const reason = requestFallbackText(
        { fallback, fallbackReason: null },
        (key) => dictionary[key] ?? key,
      );
      const line = dictionary["requests.preflightReason"]?.replace(
        "{{reason}}",
        reason ?? "",
      );
      assert.doesNotMatch(
        line ?? "..",
        /[.。]\s*[.。]$/u,
        `${file} ${fallback}`,
      );
    }
  }
});

test("a matcher reading requester fields raises the permission hint", () => {
  assert.equal(
    requestRuleReadsRequester(
      'deny if {\n  input.requester.username == "sample-member"\n}',
    ),
    true,
  );
  assert.equal(
    requestRuleReadsRequester(
      'approve if {\n  "auto_approve" in input["requester"].library_permissions\n}',
    ),
    true,
  );
});

test("requester mentioned only in a comment or another field does not", () => {
  assert.equal(
    requestRuleReadsRequester(
      '# input.requester is not read here\napprove if {\n  input.request.origin == "web"\n}',
    ),
    false,
  );
  assert.equal(
    requestRuleReadsRequester(
      'manual if {\n  input.request.origin == "api"\n}',
    ),
    false,
  );
});

// ── Declared actions, shaping and the approver's prefill ──────────────

const FORMAT = {
  leaseDays: (days: number) => (days === 0 ? "forever" : `${days}d`),
  monitor: (value: string) => `monitor:${value}`,
  seasons: (numbers: number[]) => `seasons:${numbers.join("+")}`,
  languages: (codes: string[]) => codes.join("+"),
};

function shaping(overrides: Partial<RequestShaping> = {}): RequestShaping {
  return {
    qualityProfile: null,
    leaseDays: null,
    monitor: null,
    monitorSeasons: null,
    requiredAudioLanguages: null,
    preferredAudioLanguages: null,
    notifications: [],
    conflicts: [],
    ...overrides,
  };
}

test("declared request heads carry the values the API lists for them, each head once", () => {
  const entries = requestDeclaredActionEntries(
    {
      heads: [
        "APPROVE",
        "SET_LEASE_DAYS",
        "SET_MONITOR",
        "SET_MONITOR_SEASONS",
        "SET_REQUIRED_AUDIO_LANGUAGES",
        "DISABLE_QUALITY_PROFILES",
        "ADD_TAGS",
        "APPROVE",
        "ARCHIVE",
      ],
      qualityProfiles: [],
      leaseDays: [0, 30],
      monitors: ["FUTURE_EPISODES"],
      monitorSeasons: [1, 2],
      requiredAudioLanguages: ["eng", "jpn"],
      preferredAudioLanguages: [],
      disabledQualityProfiles: ["Sample Extra"],
      addTags: ["sample-tag"],
      notifications: [],
    },
    FORMAT,
  );
  assert.deepEqual(entries, [
    { head: "APPROVE", values: [] },
    { head: "SET_LEASE_DAYS", values: ["forever", "30d"] },
    { head: "SET_MONITOR", values: ["monitor:FUTURE_EPISODES"] },
    { head: "SET_MONITOR_SEASONS", values: ["seasons:1+2"] },
    { head: "SET_REQUIRED_AUDIO_LANGUAGES", values: ["eng+jpn"] },
    { head: "DISABLE_QUALITY_PROFILES", values: ["Sample Extra"] },
    { head: "ADD_TAGS", values: ["sample-tag"] },
    // A head the API has no value field for yet is listed bare.
    { head: "ARCHIVE", values: [] },
  ]);
  assert.deepEqual(requestDeclaredActionEntries(null, FORMAT), []);
});

test("shaping lists each shaped value with the rule that set it, and conflicts once each", () => {
  const value = shaping({
    qualityProfile: { value: "Sample Profile", ruleSetName: "Sample rule" },
    leaseDays: { value: 0 },
    monitorSeasons: { value: [1], ruleSetName: "Season rule" },
    requiredAudioLanguages: { value: ["eng"], ruleSetName: "Sample rule" },
    notifications: [{ value: "Sample notice", ruleSetName: "Other rule" }],
    conflicts: ["SET_MONITOR", "SET_MONITOR", "SET_PREFERRED_AUDIO_LANGUAGES"],
  });
  assert.deepEqual(requestShapingEntries(value, FORMAT), [
    {
      head: "SET_QUALITY_PROFILE",
      value: "Sample Profile",
      ruleSetName: "Sample rule",
    },
    { head: "SET_LEASE_DAYS", value: "forever", ruleSetName: null },
    {
      head: "SET_MONITOR_SEASONS",
      value: "seasons:1",
      ruleSetName: "Season rule",
    },
    {
      head: "SET_REQUIRED_AUDIO_LANGUAGES",
      value: "eng",
      ruleSetName: "Sample rule",
    },
    { head: "NOTIFY", value: "Sample notice", ruleSetName: "Other rule" },
  ]);
  assert.deepEqual(requestShapingConflicts(value), [
    "SET_MONITOR",
    "SET_PREFERRED_AUDIO_LANGUAGES",
  ]);
  assert.deepEqual(requestShapingEntries(null, FORMAT), []);
  assert.deepEqual(requestShapingConflicts(undefined), []);
});

const PROFILES = [
  { id: "profile-1", name: "Sample Profile" },
  { id: "profile-2", name: "Other Profile" },
];

test("a request held for review prefills the approver's form and marks each suggestion's rule", () => {
  const prefill = requestApprovalPrefill(
    {
      effectiveOutcome: "MANUAL_REVIEW",
      shaping: shaping({
        qualityProfile: {
          value: "Sample Profile",
          ruleSetName: "Profile rule",
        },
        leaseDays: { value: 30, ruleSetName: "Lease rule" },
        monitor: { value: "FUTURE_EPISODES" },
        requiredAudioLanguages: {
          value: ["eng"],
          ruleSetName: "Language rule",
        },
        preferredAudioLanguages: { value: ["jpn", "eng"] },
      }),
    },
    "SERIES",
    PROFILES,
  );
  assert.deepEqual(prefill, {
    qualityProfileId: "profile-1",
    monitorType: "FUTURE_EPISODES",
    lease: { forever: false, days: 30 },
    requiredAudioLanguages: ["eng"],
    preferredAudioLanguages: ["jpn", "eng"],
    suggested: {
      SET_QUALITY_PROFILE: "Profile rule",
      SET_MONITOR: "",
      SET_LEASE_DAYS: "Lease rule",
      SET_REQUIRED_AUDIO_LANGUAGES: "Language rule",
      SET_PREFERRED_AUDIO_LANGUAGES: "",
    },
  });
});

test("a rule's seasons prefill an advanced selection, but never on a movie", () => {
  const decision = {
    effectiveOutcome: "MANUAL_REVIEW",
    shaping: shaping({
      monitorSeasons: { value: [1, 3], ruleSetName: "Season rule" },
    }),
  };
  assert.deepEqual(requestApprovalPrefill(decision, "SERIES", PROFILES), {
    monitorSeasons: [1, 3],
    suggested: { SET_MONITOR_SEASONS: "Season rule" },
  });
  assert.deepEqual(requestApprovalPrefill(decision, "MOVIE", PROFILES), {
    suggested: {},
  });
});

test("a zero-day lease prefills forever", () => {
  const prefill = requestApprovalPrefill(
    {
      effectiveOutcome: "MANUAL_REVIEW",
      shaping: shaping({ leaseDays: { value: 0 } }),
    },
    "MOVIE",
    PROFILES,
  );
  assert.deepEqual(prefill.lease, { forever: true });
  assert.equal(prefill.suggested.SET_LEASE_DAYS, "");
});

test("the prefill leaves out what it cannot offer instead of guessing", () => {
  const prefill = requestApprovalPrefill(
    {
      effectiveOutcome: "MANUAL_REVIEW",
      shaping: shaping({
        qualityProfile: { value: "Missing Profile" },
        // A movie library offers no episode monitoring.
        monitor: { value: "FUTURE_EPISODES" },
        leaseDays: { value: 99999 },
      }),
    },
    "MOVIE",
    PROFILES,
  );
  assert.deepEqual(prefill, { suggested: {} });
});

test("only a request held for review is prefilled", () => {
  const value = shaping({ qualityProfile: { value: "Sample Profile" } });
  for (const effectiveOutcome of ["APPROVED", "DENIED"])
    assert.deepEqual(
      requestApprovalPrefill(
        { effectiveOutcome, shaping: value },
        "SERIES",
        PROFILES,
      ),
      { suggested: {} },
    );
  assert.deepEqual(requestApprovalPrefill(null, "SERIES", PROFILES), {
    suggested: {},
  });
});

test("the starter source shapes with add_tags and never the retired tag check", () => {
  assert.match(REQUEST_STARTER_SOURCE, /\badd_tags\b/);
  assert.doesNotMatch(REQUEST_STARTER_SOURCE, /tags contains/);
  assert.equal(REQUEST_STARTER_SOURCE.includes("package "), false);
  assert.equal(REQUEST_STARTER_SOURCE.includes("import rego.v1"), false);
});

test("every fallback a decision can carry is said in words", () => {
  const t = (key: string) => (en as Record<string, string>)[key] ?? key;
  for (const fallback of REQUEST_FALLBACKS) {
    const text = requestFallbackText(
      { fallback, fallbackReason: fallback.toLowerCase() },
      t,
    );
    assert.ok(text && !text.startsWith("requests."), fallback);
    assert.notEqual(text, fallback.toLowerCase());
  }
  assert.equal(
    requestFallbackText({ fallback: null, fallbackReason: "newer" }, t),
    "newer",
  );
  assert.equal(
    requestFallbackText({ fallback: null, fallbackReason: null }, t),
    null,
  );
});

test("decision outcomes, votes and claim states read in words, newer ones as sent", () => {
  const t = (key: string) => (en as Record<string, string>)[key] ?? key;
  assert.equal(
    requestDecisionOutcomeText("AUTO_APPROVE", t),
    "Approved by rule",
  );
  assert.equal(
    requestDecisionOutcomeText("MANUAL_REVIEW", t),
    "Sent for review",
  );
  assert.equal(requestDecisionOutcomeText("DENY", t), "Denied by rule");
  assert.equal(requestDecisionOutcomeText("ESCALATE", t), "ESCALATE");
  assert.equal(requestDecisionOutcomeText("toString", t), "toString");
  assert.equal(requestVoteLabelKey("MANUAL"), "requests.voteManual");
  assert.equal(requestVoteLabelKey("NEWER"), null);
  assert.equal(titleClaimStateLabelKey("ACTIVE"), "requests.claimStateActive");
  assert.equal(titleClaimStateLabelKey("NEWER"), null);
});

test("every hold Scryer records is said in words", () => {
  const t = (key: string) => (en as Record<string, string>)[key] ?? key;
  for (const holdReason of REQUEST_HOLD_REASONS) {
    const text = requestHoldReasonText({ holdReason }, t);
    assert.ok(text && !text.startsWith("requests."), holdReason);
  }
  assert.equal(requestHoldReasonText({ holdReason: null }, t), null);
});

test("a reasons line translates holds once and keeps an author's code", () => {
  const t = (key: string) => (en as Record<string, string>)[key] ?? key;
  assert.equal(
    requestReasonsText(
      [
        { code: "storage_not_sampled", holdReason: "STORAGE_NOT_SAMPLED" },
        // A rule's author may spell a code like one of Scryer's own.
        { code: "storage_not_sampled", holdReason: null },
        { code: "adult_content", holdReason: null },
        { code: "storage_sample_stale", holdReason: "STORAGE_SAMPLE_STALE" },
      ],
      t,
    ),
    "free space unknown, storage_not_sampled, adult_content",
  );
  assert.equal(requestReasonsText([], t), "");
});

test("votes sort approve, deny, review, then failed, each by name, with the rest apart", () => {
  const vote = (
    ruleSetName: string,
    v: string | null,
    error: string | null = null,
  ) => ({
    ruleSetName,
    vote: v,
    error,
  });
  const { signal, rest } = partitionRequestVotes([
    vote("zeta", "ABSTAIN"),
    vote("broken", null, "boom"),
    vote("beta", "MANUAL"),
    vote("alpha", null),
    vote("omega", "APPROVE"),
    vote("delta", "DENY"),
    vote("gamma", "APPROVE"),
  ]);
  assert.deepEqual(
    signal.map((v) => v.ruleSetName),
    ["gamma", "omega", "delta", "beta", "broken"],
  );
  assert.deepEqual(
    rest.map((v) => v.ruleSetName),
    ["alpha", "zeta"],
  );
});

test("a rule's switched-off quality profiles are listed and prefill the approver's form", () => {
  const value = shaping({
    disabledQualityProfiles: {
      value: ["Sample Extra", "Other Extra"],
      ruleSetName: "Profile rule",
    },
  });
  assert.deepEqual(requestShapingEntries(value, FORMAT), [
    {
      head: "DISABLE_QUALITY_PROFILES",
      value: "Sample Extra, Other Extra",
      ruleSetName: "Profile rule",
    },
  ]);
  const prefill = requestApprovalPrefill(
    { effectiveOutcome: "MANUAL_REVIEW", shaping: value },
    "MOVIE",
    PROFILES,
  );
  assert.deepEqual(prefill.disabledQualityProfiles, [
    "Sample Extra",
    "Other Extra",
  ]);
  assert.equal(prefill.suggested.DISABLE_QUALITY_PROFILES, "Profile rule");
});

test("switched-off names match the library's added quality profiles by name, never by guess", () => {
  const rows = [
    { key: "q00000000000000a1", qualityProfileName: "Sample Extra" },
    { key: "q00000000000000a2", qualityProfileName: " Other Extra " },
    { key: "q00000000000000a3", qualityProfileName: null },
  ];
  assert.deepEqual(
    approvalSwitchedOffKeys(rows, ["Other Extra", "Unknown Extra", ""]),
    ["q00000000000000a2"],
  );
  assert.deepEqual(approvalSwitchedOffKeys(rows, undefined), []);
  assert.deepEqual(approvalSwitchedOffKeys(rows, []), []);
});

test("a name two added quality profiles share preselects neither", () => {
  const rows = [
    { key: "q00000000000000a1", qualityProfileName: "Sample Extra" },
    { key: "q00000000000000a2", qualityProfileName: " Sample Extra" },
    { key: "q00000000000000a3", qualityProfileName: "Other Extra" },
  ];
  assert.deepEqual(
    approvalSwitchedOffKeys(rows, ["Sample Extra", "Other Extra"]),
    ["q00000000000000a3"],
  );
});

test("an approval sends no quality profile choice until its switches load", () => {
  const rows = [
    { key: "q00000000000000a1", qualityProfileName: "Sample Extra" },
    { key: "q00000000000000a2", qualityProfileName: "Other Extra" },
  ];
  // Not loaded yet, or the load failed: nothing is sent.
  assert.equal(
    approvalDisabledQualityProfileKeys(null, "request-1"),
    undefined,
  );
  assert.equal(
    updatedApprovalProfileChoice(null, "request-1", ["q00000000000000a1"]),
    null,
  );
  // A library that adds none has nothing to choose.
  assert.equal(
    loadedApprovalProfileChoice("request-1", [], ["Sample Extra"]),
    null,
  );

  // Loaded: the rule's names start switched off, and an empty choice is sent
  // as one.
  const loaded = loadedApprovalProfileChoice("request-1", rows, [
    "Sample Extra",
  ]);
  assert.deepEqual(approvalDisabledQualityProfileKeys(loaded, "request-1"), [
    "q00000000000000a1",
  ]);
  const cleared = updatedApprovalProfileChoice(loaded, "request-1", []);
  assert.deepEqual(
    approvalDisabledQualityProfileKeys(cleared, "request-1"),
    [],
  );

  // The approver's toggles stay with their request, never another's.
  const toggled = updatedApprovalProfileChoice(loaded, "request-1", [
    "q00000000000000a2",
  ]);
  assert.deepEqual(approvalDisabledQualityProfileKeys(toggled, "request-1"), [
    "q00000000000000a2",
  ]);
  assert.equal(
    approvalDisabledQualityProfileKeys(toggled, "request-2"),
    undefined,
  );
  assert.equal(updatedApprovalProfileChoice(toggled, "request-2", []), toggled);
});

test("monitoring values are spelled the way the request fact reports them", async () => {
  const { requestMonitorTypeFactValue, REQUEST_SHAPING_MONITOR_TYPES } =
    await import("./request-rule-sets.ts");
  assert.deepEqual(
    REQUEST_SHAPING_MONITOR_TYPES.map(requestMonitorTypeFactValue),
    [
      "monitored",
      "unmonitored",
      "futureepisodes",
      "missingandfutureepisodes",
      "allepisodes",
      "firstseason",
      "pilot",
      "allseasonpilots",
      "none",
    ],
  );
});

test("a request that keeps nothing is not shown as kept forever", () => {
  for (const status of ["REJECTED", "CANCELED"] as const) {
    assert.equal(requestLeaseBadge({ status, requestedLeaseDays: null }), null);
    assert.deepEqual(requestLeaseBadge({ status, requestedLeaseDays: 30 }), {
      variant: "requested",
      days: 30,
    });
  }
  for (const status of ["PENDING", "APPROVED"] as const) {
    assert.deepEqual(requestLeaseBadge({ status, requestedLeaseDays: null }), {
      variant: "forever",
    });
  }
});
