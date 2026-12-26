/** A code a table names: a closed set the compiler checks literals against. */
export type CodeOf<T extends object> = Extract<keyof T, string>;

/**
 * The one step from a code as it was sent to one this client knows: `code`
 * when `table` names it, null for any other. Everything after it compares and
 * switches on the table's own codes.
 */
export function knownCode<T extends object>(
  table: T,
  code: string | null | undefined,
): CodeOf<T> | null {
  return code !== null && code !== undefined && Object.hasOwn(table, code)
    ? (code as CodeOf<T>)
    : null;
}
