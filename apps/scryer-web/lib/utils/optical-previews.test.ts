import assert from "node:assert/strict";
import type { OpticalPreviewAvailability } from "@/lib/graphql/optical";
import test from "node:test";

import {
  type OpticalPreviewView,
  backgroundPreview,
  backgroundWanted,
  clipStartMs,
  OpticalFileError,
  fetchOpticalFile,
  opticalFileGone,
  PREVIEWS_UNAVAILABLE_KEYS,
  previewCanRemake,
  previewRequestsBlocked,
  opticalFilePath,
  opticalTicketUrl,
  previewsPending,
  previewsUnavailable,
  titlePreviewsUnavailable,
  titlesToAskAbout,
  ticketLapsed,
  titlePreview,
} from "./optical-previews.ts";

function preview(extra: Partial<OpticalPreviewView>): OpticalPreviewView {
  return {
    kind: "CLIP",
    page: null,
    titleId: null,
    state: "READY",
    reasonCode: null,
    files: [],
    ...extra,
  };
}

test("the latest preview of a page or title is found, a request asked again last", () => {
  const previews = [
    preview({ kind: "BACKGROUND", page: 1 }),
    preview({ kind: "CHAPTER_FRAMES", titleId: "00801", state: "READY" }),
    preview({ kind: "CLIP", titleId: "00801", state: "FAILED" }),
    preview({ kind: "CLIP", titleId: "00801", state: "WAITING" }),
  ];
  assert.equal(backgroundPreview(previews, 1)?.kind, "BACKGROUND");
  assert.equal(backgroundPreview(previews, 2), null);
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

test("a background is asked for once, and again when its menu was replaced", () => {
  const background = (reasonCode: string | null) => [
    {
      kind: "BACKGROUND" as const,
      page: 1,
      titleId: null,
      state: "FAILED" as const,
      reasonCode,
      files: [],
    },
  ];
  assert.equal(backgroundWanted([], 1), true);
  assert.equal(
    backgroundWanted(background("OPTICAL_PREVIEW_TIMED_OUT"), 1),
    false,
  );
  assert.equal(
    backgroundWanted(background("OPTICAL_IMPORT_NOT_READY"), 1),
    true,
  );
});
