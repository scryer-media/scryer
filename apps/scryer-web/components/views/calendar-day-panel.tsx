import {
  useCallback,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type ReactNode,
} from "react";
import { X } from "lucide-react";
import { IconButton } from "@/components/ui/icon-button";
import { useBackLayer } from "@/lib/hooks/use-back-layer";
import { useTranslate } from "@/lib/context/translate-context";

const PANEL_WIDTH = 288;
const PANEL_INSET = 8;

/** The panel's home: what it opens over and what it stays inside. */
function panelElements(calendar: HTMLElement, dateKey: string) {
  return {
    body: calendar.querySelector<HTMLElement>(".fc-scryer-daygrid-body"),
    cell: calendar.querySelector<HTMLElement>(
      `.fc-scryer-day-cell[data-date="${dateKey}"]`,
    ),
  };
}

/**
 * Every item of one day, opened over that day's cell. It lives inside the
 * calendar and never leaves the calendar's own grid.
 */
export function CalendarDayPanel({
  calendar,
  dateKey,
  onClose,
  children,
}: {
  calendar: HTMLElement;
  /** The day, as `YYYY-MM-DD`. */
  dateKey: string;
  onClose: () => void;
  children: ReactNode;
}) {
  const t = useTranslate();
  const titleId = useId();
  const panelRef = useRef<HTMLDivElement | null>(null);
  const [place, setPlace] = useState<{
    left: number;
    top: number;
    width: number;
    maxHeight: number;
  } | null>(null);

  const placePanel = useCallback(() => {
    const panel = panelRef.current;
    const { body, cell } = panelElements(calendar, dateKey);
    if (!panel || !body || !cell) {
      onClose();
      return;
    }
    const origin = calendar.getBoundingClientRect();
    const bounds = body.getBoundingClientRect();
    const day = cell.getBoundingClientRect();
    const width = Math.min(
      Math.max(PANEL_WIDTH, day.width),
      bounds.width - PANEL_INSET * 2,
    );
    const left = Math.max(
      bounds.left + PANEL_INSET,
      Math.min(
        day.left + (day.width - width) / 2,
        bounds.right - width - PANEL_INSET,
      ),
    );
    // On a phone the grid is taller than the screen, so the panel also keeps
    // to the part of the grid on screen.
    const floor = Math.min(bounds.bottom, window.innerHeight) - PANEL_INSET;
    const ceiling = bounds.top + PANEL_INSET;
    const maxHeight = Math.min(
      bounds.height - PANEL_INSET * 2,
      window.innerHeight * 0.7,
    );
    const list = panel.lastElementChild;
    const natural = list
      ? panel.offsetHeight - list.clientHeight + list.scrollHeight
      : panel.offsetHeight;
    const height = Math.min(natural, maxHeight);
    const top = Math.max(ceiling, Math.min(day.top, floor - height));
    setPlace({
      left: left - origin.left,
      top: top - origin.top,
      width,
      maxHeight,
    });
  }, [calendar, dateKey, onClose]);

  useLayoutEffect(() => placePanel(), [placePanel]);
  useBackLayer(true, onClose);

  useEffect(() => {
    const opener = document.activeElement;
    panelRef.current?.focus({ preventScroll: true });
    const { body } = panelElements(calendar, dateKey);
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target as Element | null;
      if (
        panelRef.current?.contains(target) ||
        target?.closest(".fc-scryer-hover-card, [role='menu']")
      ) {
        return;
      }
      onClose();
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      onClose();
      if (opener instanceof HTMLElement) opener.focus({ preventScroll: true });
    };
    document.addEventListener("pointerdown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    window.addEventListener("resize", onClose);
    // Scrolling away closes the panel. The calendar also moves its own scroll
    // position as it settles, and then the panel only follows its day.
    body?.addEventListener("wheel", onClose, { passive: true });
    body?.addEventListener("touchmove", onClose, { passive: true });
    body?.addEventListener("scroll", placePanel);
    return () => {
      document.removeEventListener("pointerdown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
      window.removeEventListener("resize", onClose);
      body?.removeEventListener("wheel", onClose);
      body?.removeEventListener("touchmove", onClose);
      body?.removeEventListener("scroll", placePanel);
    };
  }, [calendar, dateKey, onClose, placePanel]);

  const [year, month, day] = dateKey.split("-").map(Number);
  const label = new Intl.DateTimeFormat(t("calendar.locale"), {
    weekday: "long",
    month: "long",
    day: "numeric",
  }).format(new Date(year, month - 1, day));

  return (
    <div
      ref={panelRef}
      role="dialog"
      aria-labelledby={titleId}
      tabIndex={-1}
      className="fc-scryer-day-panel is-condensed"
      style={place ?? { visibility: "hidden", width: PANEL_WIDTH }}
    >
      <div className="fc-scryer-day-panel-header">
        <h3 id={titleId} className="fc-scryer-day-panel-title">
          {label}
        </h3>
        <IconButton
          label={t("label.close")}
          appearance="ghost"
          tooltip={false}
          onClick={onClose}
          className="size-7"
        >
          <X aria-hidden="true" />
        </IconButton>
      </div>
      <div className="fc-scryer-day-panel-list">{children}</div>
    </div>
  );
}
