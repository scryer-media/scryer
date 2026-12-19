import assert from "node:assert/strict";
import test from "node:test";

import {
  type OpticalPreviewView,
  backgroundPreview,
  clipStartMs,
  fetchOpticalFile,
  opticalFilePath,
  previewsPending,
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
  );
});
