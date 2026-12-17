import * as React from "react";

/** A row of a title's settings panel that another control can send the user to. */
export type TitleSettingsFocusRow = "artwork";

/**
 * A request to open a title's settings panel and bring one row into view. A new
 * `nonce` asks again, so the same row can be requested twice in a row.
 */
export type TitleSettingsFocusRequest = {
  row: TitleSettingsFocusRow;
  nonce: number;
};

/**
 * Holds the overview's request to open its settings panel at a row. The
 * request belongs to one title: moving to another drops it, and the row clears
 * it once it has shown itself, so reopening the panel later does not repeat it.
 */
export function useTitleSettingsFocusRequest(titleId: string) {
  const nonceRef = React.useRef(0);
  const [state, setState] = React.useState<
    (TitleSettingsFocusRequest & { titleId: string }) | null
  >(null);

  const request: TitleSettingsFocusRequest | null =
    state && state.titleId === titleId
      ? { row: state.row, nonce: state.nonce }
      : null;

  const focusRow = React.useCallback(
    (row: TitleSettingsFocusRow) => {
      nonceRef.current += 1;
      setState({ row, nonce: nonceRef.current, titleId });
    },
    [titleId],
  );

  const handled = React.useCallback((nonce: number) => {
    setState((current) => (current?.nonce === nonce ? null : current));
  }, []);

  return { request, focusRow, handled };
}
