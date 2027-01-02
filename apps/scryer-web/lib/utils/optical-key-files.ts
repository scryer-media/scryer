import type { OpticalRefusalReason } from "./optical-error-message.ts";

/** The largest key file Scryer keeps: 256 MiB. */
export const OPTICAL_KEY_FILE_MAX_BYTES = 256 * 1024 * 1024;
/** How many key files Scryer keeps at most. */
export const OPTICAL_KEY_FILE_MAX_COUNT = 16;
/** The longest key file name, in UTF-8 bytes. */
const OPTICAL_KEY_FILE_NAME_MAX_BYTES = 255;

/**
 * Whether a name is a plain file name as the server takes it: not empty, at
 * most 255 bytes, not `.` or `..`, no space at either end, and no folder
 * separator, colon or control character.
 */
export function opticalKeyFileNameValid(name: string): boolean {
  return (
    name !== "" &&
    new TextEncoder().encode(name).length <= OPTICAL_KEY_FILE_NAME_MAX_BYTES &&
    name !== "." &&
    name !== ".." &&
    name.trim() === name &&
    // eslint-disable-next-line no-control-regex -- control characters are refused
    !/[\u0000-\u001f\u007f-\u009f/\\:]/u.test(name)
  );
}

/**
 * The refusal the server would give a key file before it is sent, or null
 * when it would take it. Mirrors the server's checks so a file it refuses is
 * never uploaded; the server still checks every file.
 */
export function opticalKeyFileRefusal(
  file: { name: string; size: number },
  keptCount: number,
): OpticalRefusalReason | null {
  if (!opticalKeyFileNameValid(file.name)) {
    return "OPTICAL_KEY_FILE_NAME_INVALID";
  }
  if (file.size === 0) return "OPTICAL_KEY_FILE_EMPTY";
  if (file.size > OPTICAL_KEY_FILE_MAX_BYTES) {
    return "OPTICAL_KEY_FILE_TOO_LARGE";
  }
  if (keptCount >= OPTICAL_KEY_FILE_MAX_COUNT) return "OPTICAL_KEY_FILE_LIMIT";
  return null;
}

/** A refused or failed upload, with the server's reason code when it sent one. */
export class OpticalKeyFileUploadError extends Error {
  readonly reason: string | null;

  constructor(message: string, reason: string | null) {
    super(message);
    this.name = "OpticalKeyFileUploadError";
    this.reason = reason;
  }
}

/** The reason and sentence of a refusal body, `{ error, reason }`. */
export function opticalKeyFileUploadRefusal(
  body: string,
  fallback: string,
): OpticalKeyFileUploadError {
  try {
    const parsed = JSON.parse(body) as { error?: unknown; reason?: unknown };
    const message =
      typeof parsed.error === "string" && parsed.error.trim()
        ? parsed.error.trim()
        : fallback;
    const reason = typeof parsed.reason === "string" ? parsed.reason : null;
    return new OpticalKeyFileUploadError(message, reason);
  } catch {
    return new OpticalKeyFileUploadError(fallback, null);
  }
}
