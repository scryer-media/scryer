/** Selected rows by key. A key is present only while its row is selected. */
export type SelectedKeys = Record<string, true>;

/** What a select-all checkbox shows, in the design system checkbox's terms. */
export type SelectAllState = boolean | "indeterminate";

export function selectAllState(
  selected: SelectedKeys,
  visibleKeys: readonly string[],
): SelectAllState {
  const selectedCount = visibleKeys.filter((key) => selected[key]).length;
  if (selectedCount === 0) return false;
  return selectedCount === visibleKeys.length ? true : "indeterminate";
}

/**
 * Selects every visible row, or clears them when all are already selected.
 * Rows that are not visible keep their selection either way.
 */
export function toggleAllVisible(
  selected: SelectedKeys,
  visibleKeys: readonly string[],
): SelectedKeys {
  if (visibleKeys.length === 0) return selected;
  if (selectAllState(selected, visibleKeys) === true) {
    const visible = new Set(visibleKeys);
    return Object.fromEntries(
      Object.entries(selected).filter(([key]) => !visible.has(key)),
    );
  }
  const next = { ...selected };
  for (const key of visibleKeys) next[key] = true;
  return next;
}
