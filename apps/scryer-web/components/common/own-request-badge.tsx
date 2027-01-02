import { Check, Clock, Library, X, type LucideIcon } from "lucide-react";

import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import {
  OWN_TITLE_STATE_LABEL_KEY,
  type OwnTitleState,
} from "@/lib/utils/own-request-state";

/** Places the badge on a title card, on the row under its facet badge. */
export const OWN_REQUEST_BADGE_CARD_CLASS =
  "pointer-events-none absolute left-2.5 top-10 z-10 max-w-[calc(100%-3.5rem)]";

/**
 * The same on a search card, which is narrower and has one control at its top
 * right: the badge starts below that control and may use the whole width.
 */
export const OWN_REQUEST_BADGE_SEARCH_CARD_CLASS =
  "pointer-events-none absolute left-2.5 top-10 z-10 max-w-[calc(100%-1.25rem)] no-hover:top-12";

const PRESENTATION: Record<OwnTitleState, { Icon: LucideIcon; tone: string }> =
  {
    IN_LIBRARY: {
      Icon: Library,
      tone: "border-[var(--scry-success-border)] text-[var(--scry-success-text-soft)]",
    },
    PENDING: {
      Icon: Clock,
      tone: "border-[var(--scry-warning-border)] text-[#ffd98a]",
    },
    APPROVED: {
      Icon: Check,
      tone: "border-[var(--scry-success-border)] text-[var(--scry-success-text-soft)]",
    },
    REJECTED: {
      Icon: X,
      tone: "border-[var(--scry-danger-border)] text-[#ffb4b4]",
    },
  };

/** A title's state for a requester, on a dark chip that reads over artwork. */
export function OwnRequestBadge({
  state,
  className,
}: {
  state: OwnTitleState;
  className?: string;
}) {
  const t = useTranslate();
  const { Icon, tone } = PRESENTATION[state];
  const label = t(OWN_TITLE_STATE_LABEL_KEY[state]);
  return (
    <span
      data-own-title-state={state}
      title={label}
      className={cn(
        "inline-flex max-w-full items-center gap-1 rounded-[8px] border bg-[rgba(4,6,12,0.82)] px-2 py-0.5 text-[10.5px] font-semibold",
        tone,
        className,
      )}
    >
      <Icon className="h-3 w-3 shrink-0" aria-hidden="true" />
      <span className="truncate">{label}</span>
    </span>
  );
}
