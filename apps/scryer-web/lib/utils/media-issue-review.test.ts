import assert from "node:assert/strict";
import test from "node:test";

import {
  MEDIA_ISSUE_HARD_LINKED_COPY_REASON,
  mediaIssueReasonKey,
  mediaIssueRecycleApprovalVariables,
  mediaIssueRecycleOffered,
  mediaIssueRefusalKey,
} from "./media-issue-review.ts";

const issue = {
  id: "report-1",
  status: "PENDING",
  authorizedRemediation: null,
  executionStatus: "NONE",
} as const;
const preview = { fingerprint: "reviewed-fingerprint", mediaCount: 1 };

test("recycle submits the preview fingerprint", () => {
  assert.deepEqual(mediaIssueRecycleApprovalVariables(issue, preview, true), {
    issueId: issue.id,
    previewFingerprint: preview.fingerprint,
  });
  assert.equal(mediaIssueRecycleApprovalVariables(issue, null, true), null);
  assert.equal(
    mediaIssueRecycleApprovalVariables(
      issue,
      { ...preview, fingerprint: "" },
      true,
    ),
    null,
  );
  assert.equal(
    mediaIssueRecycleApprovalVariables(
      issue,
      { ...preview, mediaCount: 2 },
      true,
    )?.previewFingerprint,
    preview.fingerprint,
  );
  for (const mediaCount of [0, 3]) {
    assert.equal(
      mediaIssueRecycleApprovalVariables(
        issue,
        { ...preview, mediaCount },
        true,
      ),
      null,
    );
  }
});

test("recycle needs an open report and an available bin", () => {
  assert.equal(
    mediaIssueRecycleApprovalVariables(
      { ...issue, status: "APPROVED" },
      preview,
      true,
    ),
    null,
  );
  assert.equal(mediaIssueRecycleApprovalVariables(issue, preview, false), null);
});

test("recycle is offered for a report already marked bad and a failed recycle", () => {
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
  assert.equal(mediaIssueRecycleOffered(issue), true);
  assert.equal(mediaIssueRecycleOffered(markedBad), true);
  assert.equal(mediaIssueRecycleOffered(failed), true);
  assert.deepEqual(
    mediaIssueRecycleApprovalVariables(markedBad, preview, true),
    {
      issueId: "report-1",
      previewFingerprint: "reviewed-fingerprint",
    },
  );
  // The recycle is already under way, or the report was rejected.
  assert.equal(
    mediaIssueRecycleOffered({ ...failed, executionStatus: "SEARCHING" }),
    false,
  );
  assert.equal(
    mediaIssueRecycleOffered({ ...issue, status: "REJECTED" }),
    false,
  );
});

test("refusal codes map to messages and unknown codes fall back", () => {
  assert.equal(
    mediaIssueRefusalKey("MEDIA_RECYCLE_HARDLINKED_FILE"),
    "error.reason.MEDIA_RECYCLE_HARDLINKED_FILE",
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

test("a hard-linked download copy is recycled only as an explicit pair", () => {
  const pair = { ...preview, mediaCount: 2 };
  assert.deepEqual(
    mediaIssueRecycleApprovalVariables(
      issue,
      pair,
      true,
      MEDIA_ISSUE_HARD_LINKED_COPY_REASON,
    ),
    {
      issueId: issue.id,
      previewFingerprint: pair.fingerprint,
      recycleBothNames: true,
    },
  );
  assert.equal(
    "recycleBothNames" in
      (mediaIssueRecycleApprovalVariables(issue, pair, true) ?? {}),
    false,
  );
  // The pair is the reported file and its one other name.
  assert.equal(
    mediaIssueRecycleApprovalVariables(
      issue,
      preview,
      true,
      MEDIA_ISSUE_HARD_LINKED_COPY_REASON,
    ),
    null,
  );
  // A reason this client does not know is never confirmed.
  assert.equal(
    mediaIssueRecycleApprovalVariables(
      issue,
      pair,
      true,
      "MEDIA_SOMETHING_NEW",
    ),
    null,
  );
  assert.equal(
    mediaIssueRefusalKey(MEDIA_ISSUE_HARD_LINKED_COPY_REASON),
    "error.reason.MEDIA_RECYCLE_HARDLINKED_DOWNLOAD_COPY",
  );
});
