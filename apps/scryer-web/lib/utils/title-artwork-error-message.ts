import type { Translate } from "@/components/root/types";
import {
  graphQlErrorExtension,
  userFacingGraphQlErrorMessage,
} from "../graphql/error-message.ts";

/**
 * The server names why it refused an artwork pick in `extensions.reason`,
 * beside its English sentence. Each reason listed here is said in the viewer's
 * language; any other failure shows the server's sentence.
 */
export const TITLE_ARTWORK_REFUSAL_KEYS: Readonly<Record<string, string>> = {
  TITLE_ARTWORK_NOT_FOUND: "titleArtwork.refusal.notFound",
  TITLE_ARTWORK_UNAVAILABLE: "titleArtwork.refusal.unavailable",
  TITLE_ARTWORK_FETCH_FAILED: "titleArtwork.refusal.fetchFailed",
};

/** Coarse codes an artwork refusal can travel under. */
const REFUSAL_CODES = [
  "VALIDATION_ERROR",
  "NOT_FOUND",
  "TEMPORARY_UNAVAILABLE",
];

/** The artwork refusal reason the server named, when this client knows it. */
export function titleArtworkRefusalReason(error: unknown): string | null {
  for (const code of REFUSAL_CODES) {
    const reason = graphQlErrorExtension(error, code, "reason");
    if (reason !== null && Object.hasOwn(TITLE_ARTWORK_REFUSAL_KEYS, reason)) {
      return reason;
    }
  }
  return null;
}

/**
 * What to show for a failed artwork request: the translated reason when the
 * server named one this client knows, otherwise the server's own sentence, and
 * `fallback` when the failure carries no usable sentence.
 */
export function titleArtworkErrorMessage(
  error: unknown,
  t: Translate,
  fallback: string,
): string {
  const reason = titleArtworkRefusalReason(error);
  return reason
    ? t(TITLE_ARTWORK_REFUSAL_KEYS[reason])
    : userFacingGraphQlErrorMessage(error, fallback, t);
}
