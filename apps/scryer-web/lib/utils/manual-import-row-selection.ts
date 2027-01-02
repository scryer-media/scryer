/**
 * Row selection in the Manual Import dialog: which files a bulk action works
 * on, and which files the Queue button sends. With no row selected every row
 * that has a target is queued; with rows selected only those of them that
 * have a target are.
 */

/** The dialog's rows, in list order. */
type Rows = readonly { candidateId: string; fileName: string }[];

/** `selected` with `candidateId` added, or removed when it is already in. */
export function toggledRowSelection(
  selected: ReadonlySet<string>,
  candidateId: string,
): Set<string> {
  const next = new Set(selected);
  if (next.has(candidateId)) {
    next.delete(candidateId);
  } else {
    next.add(candidateId);
  }
  return next;
}

/** Every listed row. */
export function allRowsSelected(rows: Rows): Set<string> {
  return new Set(rows.map((row) => row.candidateId));
}

/** The listed rows that are not selected now. */
export function invertedRowSelection(
  rows: Rows,
  selected: ReadonlySet<string>,
): Set<string> {
  return new Set(
    rows
      .map((row) => row.candidateId)
      .filter((candidateId) => !selected.has(candidateId)),
  );
}

/**
 * `selected` plus the rows whose file name contains `text`, ignoring case.
 * Blank text selects nothing more.
 */
export function withRowsMatching(
  rows: Rows,
  selected: ReadonlySet<string>,
  text: string,
): Set<string> {
  const needle = text.trim().toLocaleLowerCase();
  const next = new Set(selected);
  if (!needle) {
    return next;
  }
  for (const row of rows) {
    if (row.fileName.toLocaleLowerCase().includes(needle)) {
      next.add(row.candidateId);
    }
  }
  return next;
}

/**
 * The rows a bulk action works on: the selected rows when any are selected,
 * otherwise every row.
 */
export function rowsForBulkAction<Row extends { candidateId: string }>(
  rows: readonly Row[],
  selected: ReadonlySet<string>,
): Row[] {
  if (selected.size === 0) {
    return [...rows];
  }
  return rows.filter((row) => selected.has(row.candidateId));
}

/**
 * `mappings` with each of `rows` set to `targetOf(row)`. A row for which
 * `targetOf` returns `null` keeps its target. Returns the same object when
 * nothing changes. `same` compares targets that are not plain values.
 */
export function withRowTargets<Row extends { candidateId: string }, Target>(
  mappings: Readonly<Record<string, Target>>,
  rows: readonly Row[],
  targetOf: (row: Row) => Target | null,
  same: (left: Target, right: Target) => boolean = Object.is,
): Record<string, Target> {
  let next: Record<string, Target> | null = null;
  for (const row of rows) {
    const target = targetOf(row);
    if (target === null || same(mappings[row.candidateId], target)) {
      continue;
    }
    next ??= { ...mappings };
    next[row.candidateId] = target;
  }
  return next ?? (mappings as Record<string, Target>);
}

/**
 * The `[candidateId, target]` pairs the Queue button sends: every row with a
 * target when no row is selected, otherwise only the selected rows with one.
 * `unassigned` is the target value of a row that is skipped.
 */
export function mappingsToQueue<Target>(
  mappings: Readonly<Record<string, Target>>,
  selected: ReadonlySet<string>,
  unassigned: Target,
  same: (left: Target, right: Target) => boolean = Object.is,
): [string, Target][] {
  return Object.entries(mappings).filter(
    ([candidateId, target]) =>
      !same(target, unassigned) &&
      (selected.size === 0 || selected.has(candidateId)),
  );
}

/**
 * The state after skipping `rows`: each of them set to `unassigned`, and the
 * selection cleared, so the Queue button goes back to every row that still
 * has a target instead of counting the rows just skipped.
 */
export function afterSkippingRows<Row extends { candidateId: string }, Target>(
  mappings: Readonly<Record<string, Target>>,
  rows: readonly Row[],
  unassigned: Target,
  same: (left: Target, right: Target) => boolean = Object.is,
): { mappings: Record<string, Target>; selected: Set<string> } {
  return {
    mappings: withRowTargets(mappings, rows, () => unassigned, same),
    selected: new Set(),
  };
}
