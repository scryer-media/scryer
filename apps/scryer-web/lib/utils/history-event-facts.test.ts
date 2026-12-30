import assert from "node:assert/strict";
import test from "node:test";

import { AVAILABLE_LANGUAGES, loadLocaleDictionary } from "../i18n/index.ts";
import {
  historyEventEnvelopeData,
  historyEventFacts,
  SEEDING_OUTCOME_KEYS,
  SEEDING_REASON_KEYS,
} from "./history-event-facts.ts";

const GRAB = {
  type: "release_grabbed",
  data: {
    title: { title_name: "Example Show", facet: "anime" },
    download_id: "7a7084a3",
    episode_ids: ["a48599c4"],
    release_facts: {
      quality: "1080P",
      release_group: "Example",
      audio_languages: ["ja", "en"],
      size_bytes: 1024 ** 3,
      protocol: "usenet",
    },
  },
};

test("a grab's payload is told as named facts, without ids or codes", async () => {
  const facts = historyEventFacts(GRAB, new Set());
  assert.deepEqual(
    facts.map((fact) => fact.labelKey),
    [
      "episode.quality",
      "mediaInfo.releaseGroup",
      "requests.approvedAudioLanguages",
      "mediaInfo.size",
      "indexerSearch.facet.protocol",
    ],
  );
  const shown = JSON.stringify(facts);
  for (const raw of ["release_grabbed", "a48599c4", "7a7084a3", "title_name"]) {
    assert.ok(!shown.includes(raw), raw);
  }
  for (const { code } of AVAILABLE_LANGUAGES) {
    const dictionary = await loadLocaleDictionary(code);
    for (const { labelKey } of facts) {
      assert.ok(dictionary[labelKey], `${code}: ${labelKey}`);
    }
  }
});

test("a file's path is told unless the event already shows it", () => {
  const event = {
    type: "media_file_deleted",
    data: { media_updates: [{ path: "/m/a.mkv" }, { path: "/m/b.mkv" }] },
  };
  assert.deepEqual(historyEventFacts(event, new Set(["/m/a.mkv"])), [
    { labelKey: "mediaInfo.path", value: "/m/b.mkv" },
  ]);
});

test("a seeding event tells its outcome and reason, and an unknown code as it is", async () => {
  const seeding = (action: string, reason: string) =>
    historyEventFacts(
      { type: "seeding_completed", data: { action, reason } },
      new Set(),
    ).map((fact) => [fact.value, fact.valueKey]);
  assert.deepEqual(seeding("handed_off", "profile_goal_met"), [
    ["handed_off", "history.seedingOutcome.handedOff"],
    ["profile_goal_met", "queue.seeding.stateGoalMet"],
  ]);
  assert.deepEqual(seeding("later_action", "later_reason"), [
    ["later_action", undefined],
    ["later_reason", undefined],
  ]);
  for (const { code } of AVAILABLE_LANGUAGES) {
    const dictionary = await loadLocaleDictionary(code);
    for (const key of [
      ...SEEDING_OUTCOME_KEYS.values(),
      ...SEEDING_REASON_KEYS.values(),
    ]) {
      assert.ok(dictionary[key], `${code}: ${key}`);
    }
  }
});

test("a payload recorded bare has no envelope", () => {
  assert.equal(historyEventEnvelopeData({ old_tvdb_id: "1" }), null);
  assert.deepEqual(historyEventFacts(null, new Set()), []);
});
