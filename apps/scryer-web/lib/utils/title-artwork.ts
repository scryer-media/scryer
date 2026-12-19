import type {
  TitleArtworkOptionRecord,
  TitleArtworkPayloadRecord,
} from "../types/title-artwork.ts";

/** The language filter that shows every option. */
export const TITLE_ARTWORK_ALL_LANGUAGES = "*";

/** The language key of artwork that carries no text. */
export const TITLE_ARTWORK_NO_TEXT = "";

/** Codes that say an artwork carries no language rather than naming one. */
const NO_LANGUAGE_CODES = new Set(["", "und", "zxx", "xx"]);

/** The key an option's language is grouped and filtered by. */
export function titleArtworkLanguageKey(language: string | null): string {
  const normalized = language?.trim().toLowerCase() ?? "";
  return NO_LANGUAGE_CODES.has(normalized) ? TITLE_ARTWORK_NO_TEXT : normalized;
}

export type TitleArtworkLanguageChip = {
  /** A language key, or {@link TITLE_ARTWORK_NO_TEXT}. */
  key: string;
  count: number;
};

/**
 * One chip per language the options carry, with how many options each holds.
 * Languages keep the order of their best option, so the language the title is
 * shown in comes first; artwork without text comes last.
 */
export function titleArtworkLanguageChips(
  options: readonly Pick<TitleArtworkOptionRecord, "language">[],
): TitleArtworkLanguageChip[] {
  const counts = new Map<string, number>();
  for (const option of options) {
    const key = titleArtworkLanguageKey(option.language);
    counts.set(key, (counts.get(key) ?? 0) + 1);
  }
  const chips: TitleArtworkLanguageChip[] = [];
  let noText: TitleArtworkLanguageChip | null = null;
  for (const [key, count] of counts) {
    if (key === TITLE_ARTWORK_NO_TEXT) {
      noText = { key, count };
    } else {
      chips.push({ key, count });
    }
  }
  return noText ? [...chips, noText] : chips;
}

/**
 * The filter to apply: the requested one while some option still has that
 * language, otherwise every option.
 */
export function effectiveTitleArtworkLanguageFilter(
  chips: readonly TitleArtworkLanguageChip[],
  filter: string,
): string {
  return filter !== TITLE_ARTWORK_ALL_LANGUAGES &&
    chips.some((chip) => chip.key === filter)
    ? filter
    : TITLE_ARTWORK_ALL_LANGUAGES;
}

/** The options a language filter shows, in their original order. */
export function filterTitleArtworkOptions<
  T extends Pick<TitleArtworkOptionRecord, "language">,
>(options: readonly T[], filter: string): T[] {
  if (filter === TITLE_ARTWORK_ALL_LANGUAGES) {
    return [...options];
  }
  return options.filter(
    (option) => titleArtworkLanguageKey(option.language) === filter,
  );
}

/** The option the picker starts on: the user's saved pick, if any. */
export function initialTitleArtworkSelection(
  payload: Pick<TitleArtworkPayloadRecord, "options">,
): string | null {
  return payload.options.find((option) => option.chosen)?.id ?? null;
}

export type TitleArtworkOptionState = {
  /** The option can be picked. */
  selectable: boolean;
  /** The option is the pending selection, shown with the selected ring. */
  selected: boolean;
  /** Automatic resolves to this option. */
  automatic: boolean;
  /** The image host refused it; shown dimmed. */
  unavailable: boolean;
  /** The user's saved pick, which the metadata no longer lists. */
  noLongerListed: boolean;
};

/** How one option shows, given the pending selection. */
export function titleArtworkOptionState(
  option: Pick<
    TitleArtworkOptionRecord,
    "id" | "automatic" | "chosen" | "unavailable" | "listed"
  >,
  pendingId: string | null,
): TitleArtworkOptionState {
  return {
    selectable: !option.unavailable,
    selected: pendingId !== null && option.id === pendingId,
    automatic: option.automatic,
    unavailable: option.unavailable,
    noLongerListed: option.chosen && !option.listed,
  };
}

/**
 * Whether applying the pending selection would change anything: it names a
 * pickable option that is not already the saved pick.
 */
export function canApplyTitleArtworkSelection(
  payload: Pick<TitleArtworkPayloadRecord, "options">,
  pendingId: string | null,
): boolean {
  if (pendingId === null) {
    return false;
  }
  const option = payload.options.find((entry) => entry.id === pendingId);
  return option !== undefined && !option.unavailable && !option.chosen;
}

/** The option's size when both sides are known. */
export function titleArtworkResolution(
  option: Pick<TitleArtworkOptionRecord, "width" | "height">,
): { width: number; height: number } | null {
  return typeof option.width === "number" &&
    typeof option.height === "number" &&
    option.width > 0 &&
    option.height > 0
    ? { width: option.width, height: option.height }
    : null;
}
