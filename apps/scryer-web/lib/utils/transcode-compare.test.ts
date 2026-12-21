import assert from "node:assert/strict";
import test from "node:test";

import {
  clampFraction,
  comparisonAfterPoll,
  fetchTranscodeComparisonFile,
  fileNameOf,
  parseStartSeconds,
  transcodeComparisonFilePath,
} from "./transcode-compare.ts";

const ID = "compare-6f1c2a8e-3b0d-4c7e-9a51-2d4f8b7e0c13";

test("a comparison's files are served from the root or under the base path", () => {
  assert.equal(
    transcodeComparisonFilePath(ID, "source"),
    `/api/transcode-comparisons/${ID}/source`,
  );
  assert.equal(
    transcodeComparisonFilePath(ID, "encode", "/scryer/"),
    `/scryer/api/transcode-comparisons/${ID}/encode`,
  );
  assert.equal(
    transcodeComparisonFilePath("a/b", "source"),
    "/api/transcode-comparisons/a%2Fb/source",
  );
});

test("a comparison's file is fetched with the token in a header only", async () => {
  const calls: { url: string; init: RequestInit | undefined }[] = [];
  const fetchFile = (async (url: string, init?: RequestInit) => {
    calls.push({ url, init });
    return new Response(new Uint8Array([1, 2, 3]), {
      headers: { "content-type": "video/mp4" },
    });
  }) as typeof fetch;
  const blob = await fetchTranscodeComparisonFile(
    ID,
    "encode",
    "token-1",
    new AbortController().signal,
    fetchFile,
  );
  assert.equal(blob.size, 3);
  assert.equal(calls.length, 1);
  assert.equal(calls[0].url.includes("token-1"), false);
  assert.deepEqual(calls[0].init?.headers, {
    Authorization: "Bearer token-1",
  });

  const refused = (async () =>
    new Response(null, { status: 404 })) as unknown as typeof fetch;
  await assert.rejects(
    fetchTranscodeComparisonFile(
      ID,
      "source",
      "token-1",
      new AbortController().signal,
      refused,
    ),
  );
});

test("a file is shown by its name", () => {
  assert.equal(
    fileNameOf("/media/Films/Synthetic.Film.2024.mkv"),
    "Synthetic.Film.2024.mkv",
  );
  assert.equal(fileNameOf("D:\\Films\\Synthetic.mkv"), "Synthetic.mkv");
  assert.equal(fileNameOf("plain.mkv"), "plain.mkv");
});

test("the divider stays inside the frame", () => {
  assert.equal(clampFraction(-1), 0);
  assert.equal(clampFraction(2), 1);
  assert.equal(clampFraction(0.25), 0.25);
  assert.equal(clampFraction(Number.NaN), 0.5);
});

test("a start reads as seconds, minutes:seconds or hours:minutes:seconds", () => {
  assert.equal(parseStartSeconds("90"), 90);
  assert.equal(parseStartSeconds(" 12.5 "), 12.5);
  assert.equal(parseStartSeconds("1:30"), 90);
  assert.equal(parseStartSeconds("1:02:03"), 3723);
  assert.equal(parseStartSeconds(""), null);
  assert.equal(parseStartSeconds("-5"), null);
  assert.equal(parseStartSeconds("1:75"), null);
  assert.equal(parseStartSeconds("1:2:3:4"), null);
  assert.equal(parseStartSeconds("abc"), null);
});

test("a comparison's file is fetched without a header when there is no token", async () => {
  const calls: (RequestInit | undefined)[] = [];
  const fetchFile = (async (_url: string, init?: RequestInit) => {
    calls.push(init);
    return new Response(new Uint8Array([1, 2]));
  }) as typeof fetch;
  const blob = await fetchTranscodeComparisonFile(
    ID,
    "source",
    null,
    new AbortController().signal,
    fetchFile,
  );
  assert.equal(blob.size, 2);
  assert.deepEqual(calls[0]?.headers, {});
});

test("a poll keeps the dialog's comparison, and drops a running one that is gone", () => {
  const running = { id: "compare-a", state: "RUNNING" };
  const done = { id: "compare-a", state: "SUCCEEDED" };
  const other = { id: "compare-b", state: "RUNNING" };
  assert.deepEqual(comparisonAfterPoll(running, done), done);
  assert.equal(comparisonAfterPoll(running, null), null);
  assert.equal(comparisonAfterPoll(running, other), null);
  assert.equal(comparisonAfterPoll(done, null), done);
  assert.equal(comparisonAfterPoll(null, other), null);
});
