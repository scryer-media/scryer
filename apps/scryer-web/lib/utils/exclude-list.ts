/**
 * An include and exclude field's second list: `closed` offers the link that
 * opens it, `empty` is open with nothing picked and can be closed again,
 * `filled` holds values and closes once the last one is removed.
 */
export type ExcludeListState = "closed" | "empty" | "filled";

export function excludeListState(
  asked: boolean,
  excludedCount: number,
): ExcludeListState {
  if (excludedCount > 0) return "filled";
  return asked ? "empty" : "closed";
}
