import assert from "node:assert/strict";
import test from "node:test";

import {
  MEDIA_ISSUE_HARD_LINKED_COPY_REASON,
  mergeRequestQueue,
  mediaIssueReasonKey,
  mediaIssueDeleteVariables,
  mediaIssueDeleteOffered,
  mediaIssueRefusalKey,
} from "./media-issue-review.ts";

const issue = {
  id: "report-1",
  status: "PENDING",
  authorizedRemediation: null,
  executionStatus: "NONE",
} as const;
const preview = { fingerprint: "reviewed-fingerprint", mediaCount: 1 };

test("the queue interleaves both types and deduplicates overlapping report pages", () => {
  const request = { id: "shared", createdAt: "2026-12-01T08:30:00Z" };
  const olderReport = { id: "old", createdAt: "2026-12-01T08:00:00Z" };
  const newerReport = { id: "shared", createdAt: "2026-12-01T09:00:00Z" };
  assert.deepEqual(
    mergeRequestQueue([request], [newerReport, olderReport, olderReport]),
    [
      { kind: "report", record: newerReport },
      { kind: "request", record: request },
      { kind: "report", record: olderReport },
    ],
  );
});

test("delete submits the preview fingerprint", () => {
  assert.deepEqual(mediaIssueDeleteVariables(issue, preview), {
    issueId: issue.id,
    previewFingerprint: preview.fingerprint,
  });
  assert.equal(mediaIssueDeleteVariables(issue, null), null);
  assert.equal(
    mediaIssueDeleteVariables(issue, { ...preview, fingerprint: "" }),
    null,
  );
  assert.equal(
    mediaIssueDeleteVariables(issue, { ...preview, mediaCount: 2 })
      ?.previewFingerprint,
    preview.fingerprint,
  );
  for (const mediaCount of [0, 3]) {
    assert.equal(
      mediaIssueDeleteVariables(issue, { ...preview, mediaCount }),
      null,
    );
  }
});

test("delete needs an open report", () => {
  assert.equal(
    mediaIssueDeleteVariables({ ...issue, status: "APPROVED" }, preview),
    null,
  );
});

test("delete is offered for a report already marked bad and a failed delete", () => {
  const markedBad = {
    ...issue,
    status: "APPROVED",
    authorizedRemediation: "MARK_BAD",
    executionStatus: "BLOCKED",
  } as const;
  const failed = {
    ...issue,
    status: "APPROVED",
    authorizedRemediation: "RECYCLE_AND_SEARCH",
    executionStatus: "RECYCLE_FAILED",
  } as const;
  assert.equal(mediaIssueDeleteOffered(issue), true);
  assert.equal(mediaIssueDeleteOffered(markedBad), true);
  assert.equal(mediaIssueDeleteOffered(failed), true);
  assert.deepEqual(mediaIssueDeleteVariables(markedBad, preview), {
    issueId: "report-1",
    previewFingerprint: "reviewed-fingerprint",
  });
  // The delete is already under way, or the report was rejected.
  assert.equal(
    mediaIssueDeleteOffered({ ...failed, executionStatus: "SEARCHING" }),
    false,
  );
  assert.equal(
    mediaIssueDeleteOffered({ ...issue, status: "REJECTED" }),
    false,
  );
});

test("refusal codes map to messages and unknown codes fall back", () => {
  assert.equal(
    mediaIssueRefusalKey("MEDIA_RECYCLE_HARDLINKED_FILE"),
    "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE",
  );
  assert.equal(
    mediaIssueRefusalKey("LIBRARY_RECYCLE_BIN_PATH_UNSAFE"),
    "mediaIssue.recycleBinUnavailable",
  );
  assert.equal(mediaIssueRefusalKey("MEDIA_SOMETHING_NEW"), undefined);
  assert.equal(mediaIssueRefusalKey(null), undefined);
});

test("an unknown report reason reads as other", () => {
  assert.equal(
    mediaIssueReasonKey("wrong_language"),
    "mediaIssue.reason.wrongLanguage",
  );
  assert.equal(mediaIssueReasonKey("bad_media"), "mediaIssue.reason.other");
});

test("a hard-linked download copy is deleted only as an explicit pair", () => {
  const pair = { ...preview, mediaCount: 2 };
  assert.deepEqual(
    mediaIssueDeleteVariables(issue, pair, MEDIA_ISSUE_HARD_LINKED_COPY_REASON),
    {
      issueId: issue.id,
      previewFingerprint: pair.fingerprint,
      recycleBothNames: true,
    },
  );
  assert.equal(
    "recycleBothNames" in (mediaIssueDeleteVariables(issue, pair) ?? {}),
    false,
  );
  // The pair is the reported file and its one other name.
  assert.equal(
    mediaIssueDeleteVariables(
      issue,
      preview,
      MEDIA_ISSUE_HARD_LINKED_COPY_REASON,
    ),
    null,
  );
  // A reason this client does not know is never confirmed.
  assert.equal(
    mediaIssueDeleteVariables(issue, pair, "MEDIA_SOMETHING_NEW"),
    null,
  );
  assert.equal(
    mediaIssueRefusalKey(MEDIA_ISSUE_HARD_LINKED_COPY_REASON),
    "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY",
  );
});
