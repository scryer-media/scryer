import type {
  MediaDvdNavigationWarning,
  MediaProbeWarning,
} from "@/lib/types/media-analysis";

const DVD_NAVIGATION_KEYS: Record<MediaDvdNavigationWarning, string> = {
  DYNAMIC_NAVIGATION: "mediaInfo.dvdNavigation.DYNAMIC_NAVIGATION",
  PROGRAM_CHAINS_NOT_LINKED:
    "mediaInfo.dvdNavigation.PROGRAM_CHAINS_NOT_LINKED",
  PROGRAM_CHAIN_REVISITED: "mediaInfo.dvdNavigation.PROGRAM_CHAIN_REVISITED",
  PROGRAM_CHAIN_LOOP: "mediaInfo.dvdNavigation.PROGRAM_CHAIN_LOOP",
  PROGRAM_CHAIN_ANGLES: "mediaInfo.dvdNavigation.PROGRAM_CHAIN_ANGLES",
  PROGRAM_CHAIN_STREAMS_DIFFER:
    "mediaInfo.dvdNavigation.PROGRAM_CHAIN_STREAMS_DIFFER",
  INTERACTIVE_PROGRAM_CHAIN:
    "mediaInfo.dvdNavigation.INTERACTIVE_PROGRAM_CHAIN",
  PROGRAM_CHAIN_COMMANDS: "mediaInfo.dvdNavigation.PROGRAM_CHAIN_COMMANDS",
  INTERLEAVED_ANGLES: "mediaInfo.dvdNavigation.INTERLEAVED_ANGLES",
  CELL_NAVIGATION: "mediaInfo.dvdNavigation.CELL_NAVIGATION",
};

/**
 * The sentence for a part of a DVD title's navigation that could not be
 * followed; null for one not known here.
 */
export function dvdNavigationWarningKey(
  warning: MediaDvdNavigationWarning,
): string | null {
  return Object.hasOwn(DVD_NAVIGATION_KEYS, warning)
    ? DVD_NAVIGATION_KEYS[warning]
    : null;
}

/**
 * What a probe warning says: its translation when its cause is known here,
 * the server's sentence otherwise.
 */
export function probeWarningText(
  warning: Pick<MediaProbeWarning, "message" | "dvdNavigation">,
  t: (key: string) => string,
): string {
  const key =
    warning.dvdNavigation && dvdNavigationWarningKey(warning.dvdNavigation);
  return key ? t(key) : warning.message;
}
