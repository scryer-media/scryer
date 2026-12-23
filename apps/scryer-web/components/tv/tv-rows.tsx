import * as React from "react";

import { tvTopPart } from "@/lib/utils/tv-home";

/** Space kept above the row drawn at the top, in stage pixels. */
const ROW_AIR = 34;

/** One row of cards inside `TvRows`: a heading and a strip. */
export function TvCardRow({ children }: { children: React.ReactNode }) {
  return <section data-tva-row="">{children}</section>;
}

function rowsOf(box: HTMLElement): HTMLElement[] {
  return Array.from(box.querySelectorAll<HTMLElement>("[data-tva-row]"));
}

/**
 * A screen of rows, scrolled so that no row is cut by the top edge; what
 * stands over the rows comes back when the remote returns to it. The stage
 * moves the remote (see `useRemoteFocus`); this only scrolls after it.
 */
export function TvRows({
  className,
  ref,
  children,
}: {
  className: string;
  ref?: React.Ref<HTMLDivElement>;
  children: React.ReactNode;
}) {
  const frame = React.useRef(0);
  React.useEffect(() => () => window.cancelAnimationFrame(frame.current), []);

  const onFocus = (event: React.FocusEvent<HTMLDivElement>) => {
    const box = event.currentTarget;
    const row = event.target.closest<HTMLElement>("[data-tva-row]");
    window.cancelAnimationFrame(frame.current);
    // After the remote's own scrolling, which knows cards but not rows.
    frame.current = window.requestAnimationFrame(() => {
      if (!row) {
        box.scrollTo({ top: 0 });
        return;
      }
      const rows = rowsOf(box);
      const at = rows.indexOf(row);
      if (at < 0) return;
      // What stands over the rows is the first part.
      const tops = [
        0,
        ...rows.map((item) => Math.max(0, item.offsetTop - ROW_AIR)),
      ];
      const part = tvTopPart(
        tops,
        row.offsetTop + row.offsetHeight,
        at + 1,
        box.clientHeight,
      );
      box.scrollTo({ top: tops[part] });
    });
  };

  return (
    <div ref={ref} className={className} data-tvf-scroll="" onFocus={onFocus}>
      {children}
    </div>
  );
}
