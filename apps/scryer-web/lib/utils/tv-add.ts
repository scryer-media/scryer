import type { ViewCategoryId } from "../types/quality-profiles.ts";
import type { CatalogAudioLanguageDraft } from "./catalog-audio-languages.ts";
import { topOrderedRatingSource } from "./title-ratings.ts";

/**
 * The screens of adding a title on a TV: the options, and one for each
 * option that is chosen from a list. Each is a step in the history, so BACK
 * returns to the one before.
 */
export const TV_ADD_STEPS = [
  "options",
  "library",
  "profile",
  "extraProfiles",
  "folder",
  "availability",
  "monitor",
  "seasons",
  "requiredAudio",
  "preferredAudio",
  "fileShare",
] as const;
export type TvAddStep = (typeof TV_ADD_STEPS)[number];

/** The step a history entry names, or null when it names none. */
export function tvAddStep(value: unknown): TvAddStep | null {
  return TV_ADD_STEPS.find((step) => step === value) ?? null;
}

type TvQualityProfileSettings = {
  globalProfileId?: string | null;
  profiles?: ReadonlyArray<{ id: string }> | null;
  categorySelections?: ReadonlyArray<{
    scope: ViewCategoryId;
    effectiveProfileId?: string | null;
  }> | null;
};

/**
 * The quality profile a title in this scope gets when neither it nor its
 * library names one: the scope's effective profile, as the server resolved
 * it, else the instance's, else the first there is. One that no longer
 * exists is passed over.
 */
export function tvDefaultQualityProfileId(
  scope: ViewCategoryId,
  settings: TvQualityProfileSettings | null | undefined,
): string {
  const known = new Set(
    (settings?.profiles ?? []).map((profile) => profile.id),
  );
  const candidates = [
    settings?.categorySelections?.find((selection) => selection.scope === scope)
      ?.effectiveProfileId,
    settings?.globalProfileId,
  ];
  for (const candidate of candidates) {
    const id = candidate?.trim();
    if (id && known.has(id)) return id;
  }
  return settings?.profiles?.[0]?.id ?? "";
}

/** `list` with `item` taken out if it is there, added last if it is not. */
export function tvToggled<T>(list: readonly T[], item: T): T[] {
  return list.includes(item)
    ? list.filter((held) => held !== item)
    : [...list, item];
}

/**
 * Ticking a required language chooses languages; unticking the last one
 * goes back to inheriting, which is what an empty choice sends anyway.
 */
export function tvRequiredAudioTicked(
  draft: CatalogAudioLanguageDraft,
  code: string,
): CatalogAudioLanguageDraft {
  const required = tvToggled(draft.required, code);
  return {
    ...draft,
    required,
    requiredMode: required.length > 0 ? "choose" : "inherit",
  };
}

/** The same for preferred languages, kept in the order they were ticked. */
export function tvPreferredAudioTicked(
  draft: CatalogAudioLanguageDraft,
  code: string,
): CatalogAudioLanguageDraft {
  const preferred = tvToggled(draft.preferred, code);
  return {
    ...draft,
    preferred,
    preferredMode: preferred.length > 0 ? "choose" : "inherit",
  };
}

/**
 * A long list with the likely choices moved to its top, in the order given;
 * the rest keep their own order. A code named twice counts once, and one the
 * list does not hold is passed over.
 */
export function tvLikelyFirst<T extends { code: string }>(
  options: readonly T[],
  likely: ReadonlyArray<string | null | undefined>,
): T[] {
  const byCode = new Map(options.map((option) => [option.code, option]));
  const top = new Map<string, T>();
  for (const code of likely) {
    const option = code ? byCode.get(code) : undefined;
    if (option) top.set(option.code, option);
  }
  return [
    ...top.values(),
    ...options.filter((option) => !top.has(option.code)),
  ];
}

/**
 * The one rating shown beside a found title, out of ten: that of the source
 * the rest of the app puts first. Null when nobody has rated it.
 */
export function tvRatingOfTen(
  ratings: ReadonlyArray<{ source: string; normalized: number }>,
): number | null {
  const source = topOrderedRatingSource(ratings.map((entry) => entry.source));
  const found = ratings.find((entry) => entry.source.trim() === source);
  if (!found || !(found.normalized > 0)) return null;
  return found.normalized <= 1 ? found.normalized * 10 : found.normalized;
}
