import assert from "node:assert/strict";
import type {
  OpticalEarlyPreviews,
  OpticalEarlyStill,
  OpticalPreviewAvailability,
} from "@/lib/graphql/optical";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import {
  type OpticalPreviewView,
  clipStartMs,
  EARLY_PREVIEW_CAUSE_KEYS,
  earlyStills,
  earlyStillsAwaited,
  OpticalFileError,
  fetchOpticalFile,
  opticalFileGone,
  PREVIEWS_UNAVAILABLE_KEYS,
  previewCanRemake,
  previewRequestsBlocked,
  opticalFilePath,
  opticalTicketUrl,
  previewsNoticeKey,
  previewsPending,
  previewsUnavailable,
  titlePreviewsNoticeKey,
  titlePreviewsUnavailable,
  titlesToAskAbout,
  ticketLapsed,
  titlePreview,
} from "./optical-previews.ts";

function preview(extra: Partial<OpticalPreviewView>): OpticalPreviewView {
  return {
    kind: "CLIP",
    titleId: "00801",
    state: "READY",
    reasonCode: null,
    files: [],
    ...extra,
  };
}

test("the latest preview of a title is found, a request asked again last", () => {
  const previews = [
    preview({ kind: "CHAPTER_FRAMES", titleId: "00801", state: "READY" }),
    preview({ kind: "CLIP", titleId: "00801", state: "FAILED" }),
    preview({ kind: "CLIP", titleId: "00801", state: "WAITING" }),
  ];
  assert.equal(titlePreview(previews, "CLIP", "00801")?.state, "WAITING");
  assert.equal(titlePreview(previews, "SCRUB_STRIP", "00801"), null);
  assert.equal(titlePreview(previews, "CHAPTER_FRAMES", "00802"), null);
});

test("previews are read again only while one waits or runs", () => {
  assert.equal(previewsPending([]), false);
  assert.equal(
    previewsPending([{ state: "READY" }, { state: "FAILED" }]),
    false,
  );
  assert.equal(
    previewsPending([{ state: "READY" }, { state: "RUNNING" }]),
    true,
  );
  assert.equal(previewsPending([{ state: "WAITING" }]), true);
});

test("a clip starts a third of the way in, on a whole second", () => {
  assert.equal(clipStartMs(null), 0);
  assert.equal(clipStartMs(0), 0);
  assert.equal(clipStartMs(Number.NaN), 0);
  assert.equal(clipStartMs(1_320.9), 440_000);
});

test("files are fetched under the base path with the token in a header", async () => {
  assert.equal(
    opticalFilePath("/api/optical/imports/a/previews/1/0", "/scryer/"),
    "/scryer/api/optical/imports/a/previews/1/0",
  );
  const calls: { url: string; headers: unknown }[] = [];
  const fetchFile = (async (url: string, init?: RequestInit) => {
    calls.push({ url, headers: init?.headers });
    return new Response(new Uint8Array([1, 2, 3]), { status: 200 });
  }) as typeof fetch;
  const blob = await fetchOpticalFile(
    "/api/optical/imports/a/menu/0/normal",
    "token",
    new AbortController().signal,
    fetchFile,
  );
  assert.equal(blob.size, 3);
  assert.deepEqual(calls, [
    {
      url: "/api/optical/imports/a/menu/0/normal",
      headers: { Authorization: "Bearer token" },
    },
  ]);
  const refused = (async () =>
    new Response("", { status: 404 })) as typeof fetch;
  await assert.rejects(
    fetchOpticalFile("/x", null, new AbortController().signal, refused),
    (error: unknown) =>
      error instanceof OpticalFileError &&
      error.status === 404 &&
      error.reason === null,
  );
});

test("a dropped preview's refusal carries its code, which offers a remake", async () => {
  const dropped = (async () =>
    new Response(
      JSON.stringify({
        error: "the preview is no longer kept",
        reason: "OPTICAL_PREVIEW_NOT_FOUND",
      }),
      { status: 404, headers: { "content-type": "application/json" } },
    )) as typeof fetch;
  let caught: unknown = null;
  try {
    await fetchOpticalFile("/x", null, new AbortController().signal, dropped);
  } catch (error) {
    caught = error;
  }
  assert.ok(caught instanceof OpticalFileError);
  assert.equal(caught.reason, "OPTICAL_PREVIEW_NOT_FOUND");
  assert.equal(opticalFileGone(caught.reason), true);
  assert.equal(opticalFileGone("HTTP_OPTICAL_PREVIEW_NOT_FOUND"), true);
  assert.equal(
    opticalFileGone("HTTP_OPTICAL_PREVIEW_PERMISSION_DENIED"),
    false,
  );
  assert.equal(opticalFileGone(null), false);
});

test("a failed preview is made again unless its import or copy ended", () => {
  for (const reasonCode of [
    "OPTICAL_READ_INCOMPLETE",
    "OPTICAL_WORKER_DISCONNECTED",
    null,
  ]) {
    assert.equal(previewCanRemake({ state: "FAILED", reasonCode }), true);
  }
  for (const reasonCode of [
    "OPTICAL_IMPORT_ENDED",
    "OPTICAL_COPY_EXPIRED",
    "OPTICAL_PREVIEW_CANNOT_BE_REMADE",
  ]) {
    assert.equal(previewCanRemake({ state: "FAILED", reasonCode }), false);
  }
  assert.equal(previewCanRemake({ state: "READY", reasonCode: null }), false);
});

test("a refusal that holds for the whole import blocks further preview requests", () => {
  for (const reason of [
    "OPTICAL_IMPORT_ENDED",
    "OPTICAL_COPY_EXPIRED",
    "OPTICAL_PREVIEW_CANNOT_BE_REMADE",
    "TRANSCODE_DISABLED_BY_ENVIRONMENT",
  ]) {
    assert.equal(previewRequestsBlocked(reason), true, reason);
  }
  // A worker not yet connected, a busy limit or a missed deadline pass.
  for (const reason of [
    "OPTICAL_PREVIEW_UNAVAILABLE",
    "OPTICAL_PREVIEW_LIMIT",
    "OPTICAL_PREVIEW_TIMED_OUT",
    null,
  ]) {
    assert.equal(previewRequestsBlocked(reason), false, String(reason));
  }
});

test("a preview that passed its deadline can be made again", () => {
  assert.equal(
    previewCanRemake({
      state: "FAILED",
      reasonCode: "OPTICAL_PREVIEW_TIMED_OUT",
    }),
    true,
  );
});

test("a ticket is the only thing a preview file's URL carries", () => {
  assert.equal(
    opticalTicketUrl("/api/optical/imports/a/previews/3/0", "AbC-_9"),
    "/api/optical/imports/a/previews/3/0?ticket=AbC-_9",
  );
  assert.equal(
    opticalTicketUrl(
      "/api/optical/imports/a/previews/3/0",
      "a+b/c=",
      "/scryer/",
    ),
    "/scryer/api/optical/imports/a/previews/3/0?ticket=a%2Bb%2Fc%3D",
  );
});

test("a ticket has lapsed from its expiry on, and when its expiry is unreadable", () => {
  const expiresAt = Date.parse("2026-12-19T15:05:00Z");
  assert.equal(ticketLapsed(expiresAt, expiresAt - 1), false);
  assert.equal(ticketLapsed(expiresAt, expiresAt), true);
  assert.equal(ticketLapsed(Number.NaN, 0), true);
});

test("previews say why they cannot be asked for", () => {
  for (const phase of [
    "NONE",
    "NAVIGATING",
    "QUEUED",
    "HELD_FOR_DISC",
    "WAITING_FOR_WORKER",
  ] as const) {
    assert.equal(
      previewsUnavailable(phase, false, "SCRYER"),
      "NOT_READ_YET",
      phase,
    );
  }
  for (const phase of ["NAVIGATION_FAILED", "FAILED"] as const) {
    assert.equal(
      previewsUnavailable(phase, false, "SCRYER"),
      "READ_FAILED",
      phase,
    );
  }
  // While the disc is copied each title answers for itself.
  assert.equal(previewsUnavailable("READING", false, "SCRYER"), null);
  assert.equal(previewsUnavailable("READY", false, "SCRYER"), null);
});

test("while the disc is copied a title waits for its own files", () => {
  const availability = new Map<string, OpticalPreviewAvailability>([
    ["here", "AVAILABLE"],
    ["later", "NOT_COPIED_YET"],
    ["failed", "READ_FAILED"],
    ["chosen", "SELECTED_TITLES_ONLY"],
    ["away", "DISC_ON_WORKER"],
    ["ended", "IMPORT_ENDED"],
  ]);
  for (const [id, expected] of [
    ["here", null],
    ["later", "TITLE_NOT_COPIED_YET"],
    ["failed", "READ_FAILED"],
    ["chosen", "SELECTED_TITLES_ONLY"],
    ["away", "DISC_ON_WORKER"],
    ["ended", null],
    // Not answered for yet.
    ["unknown", "TITLE_NOT_COPIED_YET"],
  ] as const) {
    assert.equal(titlePreviewsUnavailable(null, availability, id), expected);
    // What holds for every title is said for each of them.
    assert.equal(
      titlePreviewsUnavailable("READ_FAILED", availability, id),
      "READ_FAILED",
    );
    // The whole disc is here.
    assert.equal(titlePreviewsUnavailable(null, null, id), null);
  }
  assert.deepEqual(
    titlesToAskAbout(["here", "later", "unknown"], availability),
    ["later", "unknown"],
  );
});

test("an import of chosen titles has no previews, read or not", () => {
  for (const phase of ["NONE", "READING", "READY", "FAILED"] as const) {
    assert.equal(
      previewsUnavailable(phase, true, "SCRYER"),
      "SELECTED_TITLES_ONLY",
      phase,
    );
  }
});

test("a disc that stays on its worker has no previews, read or not", () => {
  for (const phase of ["QUEUED", "READING", "READY", "PAUSED"] as const) {
    assert.equal(
      previewsUnavailable(phase, false, "WORKER"),
      "DISC_ON_WORKER",
      phase,
    );
  }
});

test("each reason for having no previews has its own sentence", () => {
  const keys = Object.values(PREVIEWS_UNAVAILABLE_KEYS);
  assert.equal(new Set(keys).size, keys.length);
});

const still = (sample: number, chapter: number | null): OpticalEarlyStill => ({
  sample,
  atMs: sample * 1000,
  chapter,
  url: `/still/${sample}`,
});
const early = (
  over: Partial<OpticalEarlyPreviews> = {},
): OpticalEarlyPreviews => ({
  running: false,
  state: null,
  cause: null,
  titles: [],
  ...over,
});

test("a run of chapters shows the stills of its title that lie in it", () => {
  const previews = early({
    titles: [
      {
        discTitleId: "1",
        stills: [still(0, 1), still(1, 4), still(2, 6), still(3, null)],
        missing: [],
      },
    ],
  });
  const samples = (title: Parameters<typeof earlyStills>[1]) =>
    earlyStills(previews, title).map(({ sample }) => sample);
  assert.deepEqual(samples({ id: "1" }), [0, 1, 2, 3]);
  const run = { titleId: "1", item: 0, chapters: { first: 4, last: 6 } };
  assert.deepEqual(samples({ id: "1.4-6", partOf: run }), [1, 2]);
  assert.deepEqual(samples({ id: "2" }), []);
  assert.deepEqual(earlyStills(null, { id: "1" }), []);
});

test("stills are awaited while they come, but not for a title that failed", () => {
  const running = early({
    running: true,
    titles: [
      { discTitleId: "here", stills: [still(0, 1)], missing: [] },
      {
        discTitleId: "failed",
        stills: [],
        missing: [{ sample: 0, cause: "NOT_DECODED" }],
      },
    ],
  });
  assert.equal(earlyStillsAwaited(running, { id: "here" }), false);
  assert.equal(earlyStillsAwaited(running, { id: "failed" }), false);
  assert.equal(earlyStillsAwaited(running, { id: "later" }), true);
  assert.equal(earlyStillsAwaited(early(), { id: "later" }), false);
  assert.equal(earlyStillsAwaited(null, { id: "later" }), false);
});

test("why no stills came is said once nothing is here and nothing is coming", () => {
  const scrambled = early({ state: "FAILED", cause: "SCRAMBLED" });
  const cause = EARLY_PREVIEW_CAUSE_KEYS.SCRAMBLED;
  assert.equal(previewsNoticeKey("NOT_READ_YET", scrambled), cause);
  assert.equal(
    titlePreviewsNoticeKey("NOT_READ_YET", scrambled, { id: "1" }),
    cause,
  );
  // Previews can be asked for: what happened before no longer matters.
  assert.equal(previewsNoticeKey(null, scrambled), null);
  assert.equal(titlePreviewsNoticeKey(null, scrambled, { id: "1" }), null);
  // Nobody knows yet.
  assert.equal(previewsNoticeKey("NOT_READ_YET", null), null);
  assert.equal(
    previewsNoticeKey("NOT_READ_YET", { ...scrambled, running: true }),
    null,
  );
  // Some titles have stills; one that has none says why.
  const partial = early({
    state: "PARTIAL",
    cause: "NOT_DECODED",
    titles: [
      { discTitleId: "1", stills: [still(0, 1)], missing: [] },
      {
        discTitleId: "2",
        stills: [],
        missing: [{ sample: 0, cause: "TIMED_OUT" }],
      },
    ],
  });
  assert.equal(previewsNoticeKey("DISC_ON_WORKER", partial), null);
  assert.equal(
    titlePreviewsNoticeKey("NOT_READ_YET", partial, { id: "1" }),
    null,
  );
  assert.equal(
    titlePreviewsNoticeKey("NOT_READ_YET", partial, { id: "2" }),
    EARLY_PREVIEW_CAUSE_KEYS.TIMED_OUT,
  );
});

test("every reason stills did not come has an English sentence", () => {
  for (const key of Object.values(EARLY_PREVIEW_CAUSE_KEYS)) {
    assert.ok((en as Record<string, string>)[key], key);
  }
});
