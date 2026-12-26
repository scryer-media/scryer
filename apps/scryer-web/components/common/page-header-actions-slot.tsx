import { useEffect, useState } from "react";
import { cn } from "@/lib/utils";

/** DOM id of the page header's action area that a page's own content fills. */
export const PAGE_HEADER_ACTIONS_SLOT_ID = "settings-header-actions";

/**
 * The spot in a page header where the page's content can place its buttons.
 * It takes no room until something is placed in it.
 */
export function PageHeaderActionsSlot({ className }: { className?: string }) {
  return (
    <div
      id={PAGE_HEADER_ACTIONS_SLOT_ID}
      className={cn(
        "flex max-w-full flex-wrap sm:shrink-0 items-center justify-end gap-2 empty:hidden",
        className,
      )}
    />
  );
}

/**
 * The header slot once the page has rendered: `undefined` before the first
 * effect, `null` when the page has no slot.
 */
export function usePageHeaderActionsTarget(): HTMLElement | null | undefined {
  const [target, setTarget] = useState<HTMLElement | null | undefined>(
    undefined,
  );
  useEffect(() => {
    setTarget(document.getElementById(PAGE_HEADER_ACTIONS_SLOT_ID));
  }, []);
  return target;
}
