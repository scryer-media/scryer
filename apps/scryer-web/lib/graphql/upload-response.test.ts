import test from "node:test";
import assert from "node:assert/strict";

import { userFacingGraphQlErrorMessage } from "./error-message.ts";
import { uploadResult } from "./upload-response.ts";

const TOO_LARGE = { reason: "SUBTITLES_UPLOAD_TOO_LARGE" };

function thrown(run: () => unknown): unknown {
  try {
    run();
  } catch (error) {
    return error;
  }
  assert.fail("expected the upload to fail");
}

test("a proxy's HTML 413 reads as the upload-too-large refusal", () => {
  const error = thrown(() =>
    uploadResult(
      413,
      false,
      "<html><body>413 Request Entity Too Large</body></html>",
      "Fallback",
      TOO_LARGE,
    ),
  );
  assert.ok(!(error instanceof SyntaxError));
  assert.equal(
    userFacingGraphQlErrorMessage(error, "Fallback", (key) => key),
    "error.reason.SUBTITLES_UPLOAD_TOO_LARGE",
  );
});

test("a response that is not JSON falls back to the translated message", () => {
  const error = thrown(() =>
    uploadResult(502, false, "<html>Bad Gateway</html>", "Fallback", TOO_LARGE),
  );
  assert.ok(!(error instanceof SyntaxError));
  assert.equal(
    userFacingGraphQlErrorMessage(error, "Fallback", (key) => key),
    "Fallback",
  );
});

test("the server's own coded refusal is kept, a 413 included", () => {
  const body = JSON.stringify({
    data: null,
    errors: [
      {
        message: "the subtitle is over the size limit",
        extensions: {
          code: "VALIDATION_ERROR",
          reason: "SUBTITLES_UPLOAD_UNREADABLE",
        },
      },
    ],
  });
  const error = thrown(() =>
    uploadResult(413, false, body, "Fallback", TOO_LARGE),
  );
  assert.equal(
    userFacingGraphQlErrorMessage(error, "Fallback", (key) => key),
    "error.reason.SUBTITLES_UPLOAD_UNREADABLE",
  );
});

test("a successful upload returns its data", () => {
  const body = JSON.stringify({ data: { uploadSubtitle: { id: "1" } } });
  assert.deepEqual(uploadResult(200, true, body, "Fallback", TOO_LARGE), {
    uploadSubtitle: { id: "1" },
  });
});
