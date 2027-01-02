import type { Translate } from "@/components/root/types";
import type { OpticalTitleNotOffered } from "@/lib/graphql/optical";
import type { MediaUnsupportedTitleCause } from "@/lib/types/media-analysis";
import { opticalRefusalMessage } from "@/lib/utils/optical-error-message";
import { dvdNavigationWarningKey } from "@/lib/utils/probe-warning";

/** Null where the reason alone says all that is known. */
const UNSUPPORTED_CAUSE_KEYS: Readonly<
  Record<MediaUnsupportedTitleCause, string | null>
> = {
  HOLDS_ON_STILL: "optical.unsupportedCause.HOLDS_ON_STILL",
  CLIP_TRACKS_DIFFER: "optical.unsupportedCause.CLIP_TRACKS_DIFFER",
  CLIP_DESCRIPTION_UNUSABLE:
    "optical.unsupportedCause.CLIP_DESCRIPTION_UNUSABLE",
  CLIP_FORMATS_DIFFER: "optical.unsupportedCause.CLIP_FORMATS_DIFFER",
  CLIP_UNSUPPORTED: "optical.unsupportedCause.CLIP_UNSUPPORTED",
  UNKNOWN: null,
};

/** The sentence for a cause; null for one not known here. */
function unsupportedCauseKey(cause: MediaUnsupportedTitleCause): string | null {
  return Object.hasOwn(UNSUPPORTED_CAUSE_KEYS, cause)
    ? UNSUPPORTED_CAUSE_KEYS[cause]
    : null;
}

/**
 * Why a title is not offered: what of its navigation could not be followed
 * where the server names it, else what its reason says, and after it why the
 * title could not be read where the server names that.
 */
export function withheldTitleReason(
  title: Pick<
    OpticalTitleNotOffered,
    "reason" | "navigation" | "unsupportedCauses"
  >,
  t: Translate,
): string {
  const sentences = (keys: (string | null)[]) =>
    keys.flatMap((key) => (key ? [t(key)] : []));
  const navigation = sentences(title.navigation.map(dvdNavigationWarningKey));
  if (navigation.length > 0) return navigation.join(" ");
  return [
    opticalRefusalMessage(title.reason, t),
    ...sentences(title.unsupportedCauses.map(unsupportedCauseKey)),
  ].join(" ");
}
