/**
 * Conditions a film file shared by a movie and a series movie reports, as a
 * refused request or as the reason a pair is broken. Each is said in the
 * viewer's language; a reason this client does not know shows the server's
 * sentence.
 */
export const FILM_LINK_REFUSAL_KEYS: Readonly<Record<string, string>> = {
  FILM_LINK_NOT_SAME_FILM: "error.reason.FILM_LINK_NOT_SAME_FILM",
  FILM_LINK_ALREADY_PAIRED: "error.reason.FILM_LINK_ALREADY_PAIRED",
  FILM_LINK_BOTH_SIDES_HAVE_FILES:
    "error.reason.FILM_LINK_BOTH_SIDES_HAVE_FILES",
  FILM_LINK_AMBIGUOUS_FILES: "error.reason.FILM_LINK_AMBIGUOUS_FILES",
  FILM_LINK_CROSS_VOLUME: "error.reason.FILM_LINK_CROSS_VOLUME",
  FILM_LINK_NOT_SUPPORTED: "error.reason.FILM_LINK_NOT_SUPPORTED",
  FILM_LINK_UNVERIFIABLE: "error.reason.FILM_LINK_UNVERIFIABLE",
  FILM_LINK_DESTINATION_OCCUPIED: "error.reason.FILM_LINK_DESTINATION_OCCUPIED",
  FILM_LINK_PLACEMENT_FAILED: "error.reason.FILM_LINK_PLACEMENT_FAILED",
  FILM_LINK_RECORD_FAILED: "error.reason.FILM_LINK_RECORD_FAILED",
  FILM_LINK_OTHER_SIDE_DECLINED: "error.reason.FILM_LINK_OTHER_SIDE_DECLINED",
  FILM_LINK_FACET_DISABLED: "error.reason.FILM_LINK_FACET_DISABLED",
  FILM_LINK_MOVED_ACROSS_VOLUMES: "error.reason.FILM_LINK_MOVED_ACROSS_VOLUMES",
  FILM_LINK_NOT_SHARED: "error.reason.FILM_LINK_NOT_SHARED",
  FILM_LINK_DELETE_CHOICE_REQUIRED:
    "error.reason.FILM_LINK_DELETE_CHOICE_REQUIRED",
  FILM_LINK_DELETE_OTHER_PERMISSION_DENIED:
    "error.reason.FILM_LINK_DELETE_OTHER_PERMISSION_DENIED",
  FILM_LINK_SECOND_DELETE_FAILED: "error.reason.FILM_LINK_SECOND_DELETE_FAILED",
  FILM_LINK_OTHER_TITLE_BUSY: "error.reason.FILM_LINK_OTHER_TITLE_BUSY",
  FILM_LINK_SHARING_UNKNOWN: "error.reason.FILM_LINK_SHARING_UNKNOWN",
  FILM_LINK_PERMISSION_DENIED: "error.reason.FILM_LINK_PERMISSION_DENIED",
  FILM_LINK_NOT_FOUND: "error.reason.FILM_LINK_NOT_FOUND",
  FILM_LINK_UNEXPECTED_FAILURE: "error.reason.FILM_LINK_UNEXPECTED_FAILURE",
  // A follow into the paired title stops at that title's bad files, and the
  // pair is broken with the bad-file workflow's own reason.
  MEDIA_UPGRADE_REPLACES_BAD_FILE:
    "error.reason.MEDIA_UPGRADE_REPLACES_BAD_FILE",
  MEDIA_IMPORT_MATCHES_BAD_FILE: "error.reason.MEDIA_IMPORT_MATCHES_BAD_FILE",
  MEDIA_BAD_FILE_LOOKUP_FAILED: "error.reason.MEDIA_BAD_FILE_LOOKUP_FAILED",
};

/** The localized sentence for a stored or refused film-link reason, or null for one this client does not know. */
export function filmLinkReasonText(
  reason: string | null | undefined,
  t: (key: string) => string,
): string | null {
  return reason && Object.hasOwn(FILM_LINK_REFUSAL_KEYS, reason)
    ? t(FILM_LINK_REFUSAL_KEYS[reason])
    : null;
}
