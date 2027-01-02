/**
 * `items` with those whose label starts with `query` ahead of the rest, each
 * group in its own order. Case does not matter; a blank query changes nothing.
 */
export function prefixMatchesFirst<Item>(
  items: readonly Item[],
  query: string,
  labelOf: (item: Item) => string,
): Item[] {
  const prefix = query.trim().toLocaleLowerCase();
  if (!prefix) {
    return [...items];
  }
  const starting: Item[] = [];
  const others: Item[] = [];
  for (const item of items) {
    (labelOf(item).toLocaleLowerCase().startsWith(prefix)
      ? starting
      : others
    ).push(item);
  }
  return [...starting, ...others];
}
