import type {
  DelayProfileDraft,
  DelayProfileFacet,
  ParsedDelayProfile,
} from "@/lib/types/delay-profiles";

export const DELAY_PROFILE_CATALOG_KEY = "acquisition.delay_profiles";

const FACET_OPTIONS: readonly DelayProfileFacet[] = [
  "MOVIE",
  "SERIES",
  "ANIME",
];

export type DelayProfileProtocolMode =
  "preferUsenet" | "preferTorrent" | "onlyUsenet" | "onlyTorrent";

export const DELAY_PROFILE_PROTOCOL_MODES: readonly DelayProfileProtocolMode[] =
  ["preferUsenet", "preferTorrent", "onlyUsenet", "onlyTorrent"];

export function delayProfileProtocolMode(
  profile: Pick<
    DelayProfileDraft,
    "enable_usenet" | "enable_torrent" | "preferred_protocol"
  >,
): DelayProfileProtocolMode {
  if (!profile.enable_usenet) return "onlyTorrent";
  if (!profile.enable_torrent) return "onlyUsenet";
  return profile.preferred_protocol === "USENET"
    ? "preferUsenet"
    : "preferTorrent";
}

export function applyDelayProfileProtocolMode(
  profile: DelayProfileDraft,
  mode: DelayProfileProtocolMode,
): DelayProfileDraft {
  switch (mode) {
    case "preferUsenet":
      return {
        ...profile,
        enable_usenet: true,
        enable_torrent: true,
        preferred_protocol: "USENET",
      };
    case "preferTorrent":
      return {
        ...profile,
        enable_usenet: true,
        enable_torrent: true,
        preferred_protocol: "TORRENT",
      };
    case "onlyUsenet":
      return {
        ...profile,
        enable_usenet: true,
        enable_torrent: false,
        preferred_protocol: "USENET",
      };
    case "onlyTorrent":
      return {
        ...profile,
        enable_usenet: false,
        enable_torrent: true,
        preferred_protocol: "TORRENT",
      };
  }
}

export function buildDelayProfileTemplate(
  existing: ParsedDelayProfile[],
): DelayProfileDraft {
  const maxPriority = existing.reduce((max, p) => Math.max(max, p.priority), 0);
  return {
    id: "",
    name: "",
    usenet_delay_minutes: 0,
    torrent_delay_minutes: 0,
    enable_usenet: true,
    enable_torrent: true,
    preferred_protocol: "USENET",
    min_age_minutes: 0,
    bypass_score_threshold: null,
    bypass_if_highest_quality: false,
    applies_to_facets: [],
    facets_unreadable: false,
    tags: [],
    library_ids: [],
    priority: maxPriority + 1,
    enabled: true,
  };
}

export function createDelayProfileId(
  name: string,
  existing: ParsedDelayProfile[],
): string {
  const base = name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
  const slug = base || "profile";
  const ids = new Set(existing.map((p) => p.id));
  if (!ids.has(slug)) return slug;
  for (let i = 2; ; i++) {
    const candidate = `${slug}-${i}`;
    if (!ids.has(candidate)) return candidate;
  }
}

/**
 * Whether the profile's stored facets cannot be read and no facets were chosen
 * in their place. It then applies to nothing and cannot be turned on.
 */
export function delayProfileNeedsFacets(
  profile: Pick<DelayProfileDraft, "applies_to_facets" | "facets_unreadable">,
): boolean {
  return profile.facets_unreadable && profile.applies_to_facets.length === 0;
}

export function validateDelayProfileDraft(
  profile: DelayProfileDraft,
): string | null {
  if (!profile.name.trim()) {
    return "Delay profile name is required.";
  }
  if (profile.id && !profile.id.trim()) {
    return "Delay profile id must not be blank.";
  }
  if (profile.usenet_delay_minutes < 0 || profile.torrent_delay_minutes < 0) {
    return "Delay minutes must be zero or greater.";
  }
  if (profile.min_age_minutes < 0) {
    return "Minimum usenet age must be zero or greater.";
  }
  if (
    profile.bypass_score_threshold != null &&
    profile.bypass_score_threshold < 0
  ) {
    return "Bypass score threshold must be zero or greater.";
  }
  return null;
}

export { FACET_OPTIONS };
