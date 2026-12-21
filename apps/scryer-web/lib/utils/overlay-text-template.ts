/**
 * The `{{field}}` placeholders of a poster overlay's text, as the editor
 * highlights and completes them. The server reads them the same way: from
 * `{{` to the next `}}`, with spaces around the field name ignored.
 */

export type OverlayTextSegment = { text: string; isToken: boolean };

/** Splits text at its placeholders; only one naming a known field is a token. */
export function splitOverlayText(
  text: string,
  knownFields: ReadonlySet<string>,
): OverlayTextSegment[] {
  const segments: OverlayTextSegment[] = [];
  const push = (part: string, isToken: boolean) => {
    if (part === "") return;
    const last = segments.at(-1);
    if (last && !last.isToken && !isToken) last.text += part;
    else segments.push({ text: part, isToken });
  };
  let from = 0;
  while (from < text.length) {
    const open = text.indexOf("{{", from);
    const close = open < 0 ? -1 : text.indexOf("}}", open + 2);
    if (close < 0) break;
    push(text.slice(from, open), false);
    const field = text.slice(open + 2, close).trim();
    push(text.slice(open, close + 2), knownFields.has(field));
    from = close + 2;
  }
  push(text.slice(from), false);
  return segments;
}

export type OverlayFieldQuery = {
  /** Where the placeholder opens, which tells one from the next. */
  open: number;
  /** What has been typed of the field name, in lower case. */
  query: string;
  /** The span a chosen field's whole placeholder replaces. */
  start: number;
  end: number;
};

/** The placeholder being typed at the cursor, or null outside one. */
export function overlayFieldAtCursor(
  text: string,
  cursor: number,
): OverlayFieldQuery | null {
  const before = text.slice(0, cursor);
  const open = before.lastIndexOf("{{");
  if (open < 0) return null;
  const typed = before.slice(open + 2);
  if (!/^\s*\w*$/.test(typed)) return null;
  // The rest of the name and its closing braces are replaced with it, so
  // completing inside a placeholder never leaves a piece of the old one.
  const rest = /^\w*(\s*\}\}?)?/.exec(text.slice(cursor))?.[0] ?? "";
  return {
    open,
    query: typed.trim().toLowerCase(),
    start: open,
    end: cursor + rest.length,
  };
}

/** The fields containing the query: those starting with it first, else as listed. */
export function matchOverlayFields<T extends { field: string }>(
  fields: readonly T[],
  query: string,
): T[] {
  const matching = fields.filter(({ field }) => field.includes(query));
  return [
    ...matching.filter(({ field }) => field.startsWith(query)),
    ...matching.filter(({ field }) => !field.startsWith(query)),
  ];
}
