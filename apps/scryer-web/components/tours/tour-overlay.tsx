import { LifecycleRulesIcon } from "@/components/common/lifecycle-rules-icon";
import * as React from "react";
import { Dialog as DialogPrimitive } from "radix-ui";
import {
  Activity,
  Bell,
  CalendarDays,
  ChevronRight,
  Compass,
  Gavel,
  Library,
  ListChecks,
  Puzzle,
  Search,
  Server,
  Settings,
  Sparkles,
  Users,
  Wand2,
  type LucideIcon,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { useTranslate } from "@/lib/context/translate-context";
import { useBackLayer } from "@/lib/hooks/use-back-layer";
import { cn } from "@/lib/utils";
import { DIALOG_MAX_HEIGHT_CLASS } from "@/lib/utils/panel-styles";
import {
  TOUR_DOCK_MARGIN,
  coveredShare,
  spotlightRect,
  tourCardRect,
  type TourRect,
  type TourSize,
} from "@/lib/tours/placement";
import { stepStops } from "@/lib/tours/selection";
import { tourArrow, type TourArrow } from "@/lib/tours/arrow";
import type { TourIcon, TourPath, TourStep } from "@/lib/tours/types";
import { ignoringToasts } from "@/lib/utils/modal-toast-clicks";
import { useTourTarget } from "./use-tour-target";

const TOUR_ICONS: Record<TourIcon, LucideIcon> = {
  sparkles: Sparkles,
  search: Search,
  library: Library,
  requests: Wand2,
  activity: Activity,
  calendar: CalendarDays,
  settings: Settings,
  rules: Gavel,
  maintenance: LifecycleRulesIcon,
  lists: ListChecks,
  discover: Compass,
  system: Server,
  users: Users,
  notifications: Bell,
  plugins: Puzzle,
};

export type TourOverlayProps = {
  steps: readonly TourStep[];
  index: number;
  /**
   * How many of the step's stops (`stepStops`) have been opened; the next one
   * is pointed at until all have, and then the step's own target is.
   */
  hop: number;
  onOpenHop: () => void;
  /** Keeps the card at the bottom of the screen instead of its middle. */
  docked: boolean;
  /** The last step leads on to something, which takes the focus when it ends. */
  leadsOn: boolean;
  reduceMotion: boolean;
  onBack: () => void;
  onNext: () => void;
  onSkip: () => void;
};

/**
 * A tour: the page dimmed behind a spotlight on the step's target, and a card
 * that says what it is. The card keeps one size and one place for the whole
 * tour, so a viewer can click through it without moving the pointer. Escape
 * and the phone's back button skip the tour; the arrow keys step through it. The
 * page underneath is not interactive while a tour is open.
 */
export default function TourOverlay({
  steps,
  index,
  hop,
  onOpenHop,
  docked,
  leadsOn,
  reduceMotion,
  onBack,
  onNext,
  onSkip,
}: TourOverlayProps) {
  const t = useTranslate();
  useBackLayer(true, onSkip);
  const viewport = useViewportSize();
  // A callback ref: the portal mounts the card after this component does.
  const [card, setCard] = React.useState<HTMLDivElement | null>(null);
  const cardSize = useElementSize(card);
  const cardRect = cardSize ? tourCardRect(viewport, cardSize, docked) : null;
  const nextButtonRef = React.useRef<HTMLButtonElement>(null);

  const step = steps[index];
  const entry = stepStops(step)[hop];
  const menuMotion = reduceMotion ? "instant" : "smooth";
  const { rect, elementId } = useTourTarget(entry ?? step?.target, {
    fallback: entry ? undefined : step?.fallbackTarget,
    coveredShareOf: (target) =>
      cardRect ? coveredShare(cardRect, target, viewport) : 0,
    menuMotion,
  });
  // The menu entry that was opened last stays lit beside the target, so the
  // viewer sees where to find the page again. While the next entry is pointed
  // at, the menu scrolls to that one instead.
  const via = useTourTarget(step?.path?.hops[hop - 1]?.target, {
    menuMotion: entry ? "none" : menuMotion,
  });

  // Each stop is held long enough for the arrow to land on it, counted
  // from when its menu has finished opening; then its page opens, whether or
  // not the entry was ever on screen.
  const openHop = React.useEffectEvent(onOpenHop);
  const hopKey = entry && step ? `${step.id}/${hop}` : null;
  const hopPlace = rect
    ? `${Math.round(rect.left)},${Math.round(rect.top)}`
    : null;
  React.useEffect(() => {
    if (hopKey === null) return;
    const timer = window.setTimeout(openHop, HOP_DWELL_MS);
    return () => window.clearTimeout(timer);
  }, [hopKey, hopPlace]);

  if (!step) return null;

  const spot = rect ? spotlightRect(rect, viewport) : null;
  const viaSpot = via.rect ? spotlightRect(via.rect, viewport) : null;
  const isLast = index === steps.length - 1 && !leadsOn;
  const Icon = TOUR_ICONS[step.icon ?? "sparkles"];
  // While the way to the page is being shown, Next goes straight along it.
  const goNext = entry ? onOpenHop : onNext;
  const goBack = () => {
    // The first step has no Back button to keep the focus.
    if (index === 1) nextButtonRef.current?.focus();
    onBack();
  };

  return (
    <DialogPrimitive.Root
      open
      onOpenChange={(open) => {
        if (!open) onSkip();
      }}
    >
      <DialogPrimitive.Portal>
        <TourBackdrop
          lightbox={!step.target}
          spot={spot}
          viaSpot={viaSpot}
          reduceMotion={reduceMotion}
        />
        {cardRect && spot ? (
          <TourArrowLayer
            // Redrawn from the start whenever the spotlight lands on a new
            // element.
            key={`${step.id}/${hop}/${elementId}`}
            arrow={tourArrow(cardRect, spot, step.id)}
            reduceMotion={reduceMotion}
          />
        ) : null}
        <DialogPrimitive.Content
          ref={setCard}
          data-slot="tour-card"
          data-testid="guided-tour-dialog"
          data-tour-step={step.id}
          onPointerDownOutside={ignoringToasts((event) =>
            event.preventDefault(),
          )}
          onCloseAutoFocus={(event) => {
            if (leadsOn && index === steps.length - 1) event.preventDefault();
          }}
          onInteractOutside={ignoringToasts((event) => event.preventDefault())}
          onKeyDown={(event) => {
            if (event.key === "ArrowRight") {
              event.preventDefault();
              goNext();
            } else if (event.key === "ArrowLeft" && index > 0) {
              event.preventDefault();
              goBack();
            }
          }}
          // Centered by auto margins, never by a translate: iOS Safari can
          // draw a translated scrolling panel's contents shifted a second time.
          className={cn(
            "fixed inset-x-0 z-[91] mx-auto flex w-[min(28rem,calc(100vw-2rem))] flex-col gap-4 overflow-y-auto rounded-xl border border-border bg-card p-6 text-card-foreground shadow-2xl outline-none",
            DIALOG_MAX_HEIGHT_CLASS,
            !docked && "inset-y-0 my-auto h-fit",
          )}
          style={docked ? { bottom: TOUR_DOCK_MARGIN } : undefined}
        >
          <div className="flex items-start gap-4">
            <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-muted text-primary">
              <Icon className="size-5" aria-hidden="true" />
            </span>
            {/* Every step's text is laid out in the same cell and only the
                current one shows, so the card is as tall as its longest step
                in any language and never changes size. */}
            <div className="grid min-w-0 flex-1">
              {steps.map((other, otherIndex) =>
                otherIndex === index ? null : (
                  <div key={other.id} className={STEP_TEXT_SIZER} aria-hidden>
                    <p className={STEP_COUNT_TEXT}>
                      {t("tours.stepOf", {
                        current: otherIndex + 1,
                        total: steps.length,
                      })}
                    </p>
                    <TourTrail path={other.path} opened={0} />
                    <p className={STEP_TITLE_TEXT}>{t(other.titleKey)}</p>
                    <p className={STEP_BODY_TEXT}>{t(other.bodyKey)}</p>
                  </div>
                ),
              )}
              <div className={STEP_TEXT_CELL} aria-live="polite">
                <p className={STEP_COUNT_TEXT}>
                  {t("tours.stepOf", {
                    current: index + 1,
                    total: steps.length,
                  })}
                </p>
                <TourTrail path={step.path} opened={hop} />
                <DialogPrimitive.Title className={STEP_TITLE_TEXT}>
                  {t(step.titleKey)}
                </DialogPrimitive.Title>
                <DialogPrimitive.Description className={STEP_BODY_TEXT}>
                  {t(step.bodyKey)}
                </DialogPrimitive.Description>
              </div>
            </div>
          </div>

          <div className="flex items-center gap-1.5" aria-hidden="true">
            {steps.map((dot, dotIndex) => (
              <span
                key={dot.id}
                className={cn(
                  "h-1.5 rounded-full",
                  !reduceMotion && "motion-safe:transition-all",
                  dotIndex === index
                    ? "w-5 bg-primary"
                    : dotIndex < index
                      ? "w-1.5 bg-primary/50"
                      : "w-1.5 bg-muted-foreground/30",
                )}
              />
            ))}
          </div>

          <div className="flex flex-wrap items-center justify-between gap-2">
            <Button
              variant="ghost"
              size="sm"
              className="text-muted-foreground"
              onClick={onSkip}
              data-testid="guided-tour-skip"
            >
              {t("tours.skip")}
            </Button>
            <div className="flex flex-wrap items-center gap-2">
              {/* Keeps its place on the first step, where there is no going
                  back, so the row never reflows. */}
              <Button
                variant="outline"
                size="sm"
                className={cn(index === 0 && "invisible")}
                onClick={goBack}
                data-testid="guided-tour-back"
              >
                {t("tours.back")}
              </Button>
              <Button
                ref={nextButtonRef}
                size="sm"
                onClick={goNext}
                autoFocus
                data-testid="guided-tour-next"
              >
                {/* Both labels share a cell: the button is as wide as the
                    longer one on every step. */}
                <span className="grid">
                  <span
                    className={cn(LABEL_CELL, isLast && "invisible")}
                    aria-hidden={isLast}
                  >
                    {t("tours.next")}
                  </span>
                  <span
                    className={cn(LABEL_CELL, !isLast && "invisible")}
                    aria-hidden={!isLast}
                  >
                    {t("tours.done")}
                  </span>
                </span>
              </Button>
            </div>
          </div>
        </DialogPrimitive.Content>
      </DialogPrimitive.Portal>
    </DialogPrimitive.Root>
  );
}

/** How long a menu entry is pointed at; its arrow lands after about 500 ms. */
const HOP_DWELL_MS = 1000;

/**
 * The way to the step's page, in the menu's own words: its section, then each
 * entry, with the one being pointed at or last opened picked out.
 */
function TourTrail({
  path,
  opened,
}: {
  path: TourPath | undefined;
  opened: number;
}) {
  const t = useTranslate();
  if (!path) return null;
  const current = Math.min(opened, path.hops.length - 1);
  return (
    <p
      className="flex flex-wrap items-center gap-x-1 text-xs font-medium text-muted-foreground"
      data-slot="tour-trail"
    >
      {path.section ? <span>{t(`nav.group.${path.section}`)}</span> : null}
      {path.hops.map((hop, hopIndex) => (
        <React.Fragment key={hop.route}>
          {path.section || hopIndex > 0 ? (
            <ChevronRight className="size-3 shrink-0" aria-hidden="true" />
          ) : null}
          <span className={cn(hopIndex === current && "text-primary")}>
            {t(hop.labelKey)}
          </span>
        </React.Fragment>
      ))}
    </p>
  );
}

const STEP_TEXT_CELL = "col-start-1 row-start-1 min-w-0 space-y-1.5";
const STEP_TEXT_SIZER = `${STEP_TEXT_CELL} invisible`;
const STEP_COUNT_TEXT = "text-xs font-medium text-muted-foreground";
const STEP_TITLE_TEXT = "text-lg font-semibold leading-snug";
const STEP_BODY_TEXT = "text-sm leading-relaxed text-muted-foreground";
const LABEL_CELL = "col-start-1 row-start-1";

/**
 * Dims the page. The target, and the navigation entry that leads to its page,
 * show through rounded cutouts ringed in the highlight color. A step with
 * nothing to point at blurs the page too, so the card reads as a lightbox; a
 * step whose page is still loading is only dimmed until its target shows.
 */
function TourBackdrop({
  lightbox,
  spot,
  viaSpot,
  reduceMotion,
}: {
  lightbox: boolean;
  spot: TourRect | null;
  viaSpot: TourRect | null;
  reduceMotion: boolean;
}) {
  const maskId = React.useId();
  if (lightbox) {
    return (
      <div
        data-slot="tour-backdrop"
        className="fixed inset-0 z-[90] bg-black/60 backdrop-blur-sm"
      />
    );
  }
  const shape = (rect: TourRect) => ({
    x: rect.left,
    y: rect.top,
    width: rect.width,
    height: rect.height,
    rx: 10,
  });
  const motion = reduceMotion
    ? undefined
    : "motion-safe:transition-all motion-safe:duration-200 motion-safe:ease-out";
  return (
    <svg
      data-slot="tour-backdrop"
      className="fixed inset-0 z-[90] h-full w-full"
      aria-hidden="true"
    >
      <defs>
        <mask id={maskId}>
          <rect width="100%" height="100%" fill="white" />
          {viaSpot ? (
            <rect
              key="via"
              {...shape(viaSpot)}
              className={motion}
              fill="black"
            />
          ) : null}
          {spot ? (
            <rect
              key="target"
              {...shape(spot)}
              className={motion}
              fill="black"
            />
          ) : null}
        </mask>
      </defs>
      <rect
        width="100%"
        height="100%"
        fill="rgb(0 0 0 / 0.6)"
        mask={`url(#${maskId})`}
      />
      {viaSpot ? (
        <rect
          key="via"
          {...shape(viaSpot)}
          data-slot="tour-via-spotlight"
          className={cn("stroke-primary", motion)}
          fill="none"
          strokeWidth={1.5}
          strokeOpacity={0.7}
        />
      ) : null}
      {spot ? (
        <rect
          key="target"
          {...shape(spot)}
          data-slot="tour-spotlight"
          className={cn("stroke-primary", motion)}
          fill="none"
          strokeWidth={2}
        />
      ) : null}
    </svg>
  );
}

const ARROW_KEYFRAMES = `
@keyframes tour-arrow-draw { from { stroke-dashoffset: 1; } to { stroke-dashoffset: 0; } }
@media (prefers-reduced-motion: reduce) {
  [data-slot="tour-arrow"] path { animation: none !important; stroke-dashoffset: 0 !important; }
}`;

/**
 * A hand-drawn arrow from the card to the spotlight, sketched in stroke by
 * stroke: the curve, a lighter second pass, then the head. It sits over the
 * dimmed page and under the card, and never takes a click.
 */
function TourArrowLayer({
  arrow,
  reduceMotion,
}: {
  arrow: TourArrow | null;
  reduceMotion: boolean;
}) {
  if (!arrow) return null;
  const stroke = (delayMs: number, durationMs: number) =>
    reduceMotion
      ? undefined
      : {
          strokeDasharray: 1,
          strokeDashoffset: 1,
          animation: `tour-arrow-draw ${durationMs}ms ease-out ${delayMs}ms forwards`,
        };
  return (
    <svg
      data-slot="tour-arrow"
      className="pointer-events-none fixed inset-0 z-[91] h-full w-full text-primary"
      aria-hidden="true"
    >
      {reduceMotion ? null : <style>{ARROW_KEYFRAMES}</style>}
      <g
        fill="none"
        stroke="currentColor"
        strokeLinecap="round"
        strokeLinejoin="round"
      >
        <path
          d={arrow.body}
          pathLength={1}
          strokeWidth={3}
          style={stroke(80, 320)}
        />
        <path
          d={arrow.sketch}
          pathLength={1}
          strokeWidth={1.5}
          opacity={0.5}
          style={stroke(140, 320)}
        />
        <path
          d={arrow.head}
          pathLength={1}
          strokeWidth={3}
          style={stroke(360, 140)}
        />
      </g>
    </svg>
  );
}

function useElementSize(element: HTMLElement | null): TourSize | null {
  const [size, setSize] = React.useState<TourSize | null>(null);
  React.useLayoutEffect(() => {
    if (!element) return;
    const observer = new ResizeObserver(([entry]) => {
      const box = entry.target.getBoundingClientRect();
      setSize((current) =>
        current && current.width === box.width && current.height === box.height
          ? current
          : { width: box.width, height: box.height },
      );
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, [element]);
  return size;
}

function useViewportSize(): TourSize {
  return React.useSyncExternalStore(
    subscribeToViewport,
    readViewport,
    readViewport,
  );
}

let viewportSnapshot: TourSize = { width: 0, height: 0 };

function readViewport(): TourSize {
  if (typeof window === "undefined") return viewportSnapshot;
  const { innerWidth: width, innerHeight: height } = window;
  if (viewportSnapshot.width !== width || viewportSnapshot.height !== height) {
    viewportSnapshot = { width, height };
  }
  return viewportSnapshot;
}

function subscribeToViewport(onChange: () => void): () => void {
  window.addEventListener("resize", onChange);
  return () => window.removeEventListener("resize", onChange);
}
