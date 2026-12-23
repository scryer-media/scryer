import type { CatalogAudioLanguageDraft } from "./catalog-audio-languages.ts";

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
    scope: string;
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
  scope: string,
  settings: TvQualityProfileSettings | null | undefined,
): string {
  const known = new Set((settings?.profiles ?? []).map((profile) => profile.id));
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
