import type {
  SubtitleLanguageProfile,
  SubtitleProfileItem,
} from "../types/settings.ts";

type OrderedItems = Pick<
  SubtitleLanguageProfile,
  "items" | "cutoff" | "cutoffPosition"
>;

/**
 * Moves one language of a subtitle profile to another place in the order they
 * are tried. A cutoff names a position, so it follows the language it was set
 * on.
 */
export function moveSubtitleProfileItem(
  { items, cutoff, cutoffPosition }: OrderedItems,
  from: number,
  to: number,
): OrderedItems {
  const moved = items[from];
  if (!moved || to < 0 || to >= items.length || from === to) {
    return { items, cutoff, cutoffPosition };
  }
  const order = items.map((_, index) => index);
  order.splice(from, 1);
  order.splice(to, 0, from);
  return {
    items: order.map((index) => items[index]!),
    cutoff,
    cutoffPosition:
      cutoffPosition === null || !items[cutoffPosition]
        ? cutoffPosition
        : order.indexOf(cutoffPosition),
  };
}

/** One key per row that stays with its language when the rows are reordered. */
export function subtitleProfileItemKeys(
  items: readonly SubtitleProfileItem[],
): string[] {
  const seen = new Map<string, number>();
  return items.map(({ language: { code } }) => {
    const occurrence = seen.get(code) ?? 0;
    seen.set(code, occurrence + 1);
    return `${code}:${occurrence}`;
  });
}
