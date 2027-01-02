/** The columns a viewer may hide; the rest always show. */
export const OPTIONAL_LIBRARY_FILE_COLUMNS = [
  "video",
  "audio",
  "added",
] as const;

export type OptionalLibraryFileColumn =
  (typeof OPTIONAL_LIBRARY_FILE_COLUMNS)[number];

/** The optional columns a viewer turned on or off; the rest follow the width. */
export type LibraryFileColumnChoices = Partial<
  Record<OptionalLibraryFileColumn, boolean>
>;

/** Read stored column choices, dropping anything that is not one. */
export function parseLibraryFileColumnChoices(
  stored: string | null,
): LibraryFileColumnChoices {
  if (stored === null) return {};
  try {
    const parsed: unknown = JSON.parse(stored);
    if (typeof parsed !== "object" || parsed === null) return {};
    const entries = new Map<string, unknown>(Object.entries(parsed));
    const choices: LibraryFileColumnChoices = {};
    for (const column of OPTIONAL_LIBRARY_FILE_COLUMNS) {
      const visible = entries.get(column);
      if (typeof visible === "boolean") choices[column] = visible;
    }
    return choices;
  } catch {
    return {};
  }
}

export type LibraryFileColumn =
  | "select"
  | "title"
  | "episode"
  | "version"
  | "quality"
  | "releaseGroup"
  | "languages"
  | "size"
  | "menu"
  | OptionalLibraryFileColumn;

/**
 * Pixels a column needs, and the most it takes when there is room. `header`
 * is what a heading longer than the cells needs to be read in full. The title
 * has no limit: it takes whatever the others leave.
 */
const COLUMN_WIDTH = {
  select: { min: 40, max: 48 },
  title: { min: 100, max: Infinity },
  episode: { min: 88, max: 220 },
  version: { min: 104, max: 124 },
  quality: { min: 98, max: 170 },
  releaseGroup: { min: 96, header: 150, max: 170 },
  video: { min: 104, max: 220 },
  audio: { min: 92, max: 130 },
  languages: { min: 100, max: 180 },
  size: { min: 80, max: 104 },
  added: { min: 100, max: 120 },
  menu: { min: 48, max: 56 },
} satisfies Record<
  LibraryFileColumn,
  { min: number; header?: number; max: number }
>;

/** The title width Audio and Added must leave to show without being asked for. */
const COMFORTABLE_TITLE_WIDTH = 220;

/** The title width the other columns leave alone: a file name is long. */
const READABLE_TITLE_WIDTH = 440;

type ColumnContext = {
  /** Whether the files are of episodes. */
  hasEpisodes: boolean;
  /** Whether the rows have checkboxes. */
  selectable: boolean;
  /** Whether the viewer may see which group released any of the files. */
  showReleaseGroup: boolean;
};

/**
 * The columns the table shows, in order. The last two stay at the right edge
 * while a table wider than its frame scrolls.
 */
export function shownLibraryFileColumns(
  { hasEpisodes, selectable, showReleaseGroup }: ColumnContext,
  hidden: ReadonlySet<OptionalLibraryFileColumn>,
): LibraryFileColumn[] {
  const columns: LibraryFileColumn[] = [];
  if (selectable) columns.push("select");
  columns.push("title");
  if (hasEpisodes) columns.push("episode");
  columns.push("version", "quality");
  if (showReleaseGroup) columns.push("releaseGroup");
  if (!hidden.has("video")) columns.push("video");
  if (!hidden.has("audio")) columns.push("audio");
  columns.push("languages");
  if (!hidden.has("added")) columns.push("added");
  columns.push("size", "menu");
  return columns;
}

function minimumWidth(columns: readonly LibraryFileColumn[]): number {
  return columns.reduce((sum, column) => sum + COLUMN_WIDTH[column].min, 0);
}

/** Whether a table this wide holds the columns that always show. */
export function libraryFilesTableFits(
  tableWidth: number,
  context: ColumnContext,
): boolean {
  return (
    minimumWidth(
      shownLibraryFileColumns(context, new Set(OPTIONAL_LIBRARY_FILE_COLUMNS)),
    ) <= tableWidth
  );
}

/** The columns to hide in a table of this width unless the viewer chose. */
export function defaultHiddenLibraryFileColumns(
  tableWidth: number,
  context: ColumnContext,
): OptionalLibraryFileColumn[] {
  const everything = minimumWidth(shownLibraryFileColumns(context, new Set()));
  if (
    everything - COLUMN_WIDTH.title.min + COMFORTABLE_TITLE_WIDTH <=
    tableWidth
  ) {
    return [];
  }
  const withVideo = minimumWidth(
    shownLibraryFileColumns(context, new Set(["audio", "added"])),
  );
  return withVideo <= tableWidth
    ? ["audio", "added"]
    : ["video", "audio", "added"];
}

/** The optional columns hidden once the viewer's own choices are applied. */
export function hiddenLibraryFileColumns(
  choices: LibraryFileColumnChoices,
  hiddenByDefault: readonly OptionalLibraryFileColumn[],
): Set<OptionalLibraryFileColumn> {
  return new Set(
    OPTIONAL_LIBRARY_FILE_COLUMNS.filter(
      (column) => !(choices[column] ?? !hiddenByDefault.includes(column)),
    ),
  );
}

/**
 * Share a table's width out: every column gets what it needs, then what its
 * heading needs, then the title grows until a file name can be read. Half of
 * the rest goes to the title, and the other half to the columns that can use
 * more. The widths add up to the table's, or to more when the columns cannot
 * fit.
 */
export function libraryFileColumnWidths(
  columns: readonly LibraryFileColumn[],
  tableWidth: number,
): { column: LibraryFileColumn; width: number }[] {
  const others = columns.filter((column) => column !== "title");
  let spare = Math.max(0, tableWidth - minimumWidth(columns));
  const starts = new Map<LibraryFileColumn, number>();
  for (const column of others) {
    const size: { min: number; header?: number } = COLUMN_WIDTH[column];
    const forHeader = Math.min(spare, (size.header ?? size.min) - size.min);
    starts.set(column, size.min + forHeader);
    spare -= forHeader;
  }
  spare = Math.max(0, spare - (READABLE_TITLE_WIDTH - COLUMN_WIDTH.title.min));
  const startOf = (column: LibraryFileColumn) =>
    starts.get(column) ?? COLUMN_WIDTH[column].min;
  const growth = others.reduce(
    (sum, column) => sum + COLUMN_WIDTH[column].max - startOf(column),
    0,
  );
  const share = growth === 0 ? 0 : Math.min(1, spare / 2 / growth);
  const widths = new Map<LibraryFileColumn, number>(
    others.map((column) => {
      const start = startOf(column);
      const { max } = COLUMN_WIDTH[column];
      return [column, start + Math.floor((max - start) * share)] as const;
    }),
  );
  const taken = [...widths.values()].reduce((sum, width) => sum + width, 0);
  return columns.map((column) => ({
    column,
    width:
      widths.get(column) ??
      Math.max(COLUMN_WIDTH.title.min, tableWidth - taken),
  }));
}
