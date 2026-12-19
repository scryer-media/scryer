import type { Translate } from "@/components/root/types";
import {
  ERROR_REASON_KEYS,
  graphQlErrorExtension,
  userFacingGraphQlErrorMessage,
} from "../graphql/error-message.ts";

/**
 * Poster overlay and Plex collection refusals the server names with
 * `extensions.reason` (`crates/scryer-application/src/overlays/reasons.rs`).
 * Each is said in the viewer's language; any other failure shows the
 * server's sentence. A refusal whose sentence names what is wrong in a
 * template or sample is left out, so its sentence is shown.
 */
export const OVERLAY_REFUSAL_KEYS: Readonly<Record<string, string>> = {
  OVERLAY_UNAVAILABLE: "settings.overlays.refusal.unavailable",
  OVERLAY_RECONCILE_INTERVAL_TOO_SHORT:
    "settings.overlays.refusal.reconcileIntervalTooShort",
  OVERLAY_TEMPLATE_NAME_EMPTY: "settings.overlays.refusal.templateNameEmpty",
  OVERLAY_PREVIEW_FACET_UNKNOWN:
    "settings.overlays.refusal.previewFacetUnknown",
  OVERLAY_PUSH_PROVIDER_UNSUPPORTED:
    "settings.overlays.refusal.pushProviderUnsupported",
  OVERLAY_PUSH_FORMAT_UNSUPPORTED:
    "settings.overlays.refusal.pushFormatUnsupported",
  OVERLAY_PUSH_IMAGE_TOO_LARGE: "settings.overlays.refusal.pushImageTooLarge",
  OVERLAY_PLEX_COLLECTIONS_UNAVAILABLE:
    "settings.overlays.refusal.plexCollectionsUnavailable",
  OVERLAY_COLLECTION_LIST_NOT_PUBLIC:
    "settings.overlays.refusal.collectionListNotPublic",
  OVERLAY_COLLECTION_NOT_SHOWN: "settings.overlays.refusal.collectionNotShown",
  OVERLAY_COLLECTION_PROVIDER_NOT_SHOWN:
    "settings.overlays.refusal.collectionProviderNotShown",
  OVERLAY_COLLECTION_COLOUR_INVALID:
    "settings.overlays.refusal.collectionColourInvalid",
  OVERLAY_COLLECTION_TEXT_TOO_LONG:
    "settings.overlays.refusal.collectionTextTooLong",
  OVERLAY_COLLECTION_LOGO_TOO_LARGE:
    "settings.overlays.refusal.collectionLogoTooLarge",
  OVERLAY_COLLECTION_LOGO_UNSUPPORTED:
    "settings.overlays.refusal.collectionLogoUnsupported",
  OVERLAY_COLLECTION_LOGO_SOURCE_UNKNOWN:
    "settings.overlays.refusal.collectionLogoSourceUnknown",
  OVERLAY_EPISODE_FACET_UNSUPPORTED:
    "settings.overlays.refusal.episodeFacetUnsupported",
  OVERLAY_EPISODE_STILL_FETCH_FAILED:
    "settings.overlays.refusal.episodeStillFetchFailed",
  OVERLAY_TEMPLATE_SHAPE_MISMATCH:
    "settings.overlays.refusal.templateShapeMismatch",
  OVERLAY_TEMPLATE_DEFAULT_UNDELETABLE:
    "settings.overlays.refusal.templateDefaultUndeletable",
  OVERLAY_LIBRARY_NOT_FOUND: "settings.overlays.refusal.libraryNotFound",
  OVERLAY_TEMPLATE_NOT_FOUND: "settings.overlays.refusal.templateNotFound",
  OVERLAY_PUSH_CONNECTION_NOT_FOUND:
    "settings.overlays.refusal.pushConnectionNotFound",
  OVERLAY_COLLECTION_LIST_NOT_FOUND:
    "settings.overlays.refusal.collectionListNotFound",
};

/**
 * The translation key for why episode stills failed to fetch. A failed
 * fetch carries an overlay reason or the reason of the artwork fetch it
 * went through; a code this client does not know reads as a failed fetch.
 */
export function episodeStillFailureKey(
  reason: string | null | undefined,
): string {
  return (
    overlayReasonKey(reason) ??
    (reason && Object.hasOwn(ERROR_REASON_KEYS, reason)
      ? ERROR_REASON_KEYS[reason]
      : null) ??
    OVERLAY_REFUSAL_KEYS.OVERLAY_EPISODE_STILL_FETCH_FAILED
  );
}

/** The translation key for a reason code, if this client knows it. */
export function overlayReasonKey(
  reason: string | null | undefined,
): string | null {
  return reason && Object.hasOwn(OVERLAY_REFUSAL_KEYS, reason)
    ? OVERLAY_REFUSAL_KEYS[reason]
    : null;
}

/** The translation key for an overlay refusal, if this client knows it. */
export function overlayRefusalKey(error: unknown): string | null {
  return overlayReasonKey(
    graphQlErrorExtension(error, "VALIDATION_ERROR", "reason"),
  );
}

/**
 * What to show for a failed overlay request: the translated reason when the
 * server named one this client knows, else the server's own sentence, else
 * `fallback`.
 */
export function overlayErrorMessage(
  error: unknown,
  t: Translate,
  fallback: string,
): string {
  const key = overlayRefusalKey(error);
  return key ? t(key) : userFacingGraphQlErrorMessage(error, fallback, t);
}

/**
 * A refusal returned as data, such as a template preview's: the translated
 * reason when this client knows it, else the server's sentence.
 */
export function overlayPayloadError(
  reason: string | null | undefined,
  message: string | null,
  t: Translate,
): string | null {
  const key = overlayReasonKey(reason);
  return key ? t(key) : message;
}
