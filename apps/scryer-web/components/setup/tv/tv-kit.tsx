import * as React from "react";
import { Check, type LucideIcon } from "lucide-react";

import { useSetupIntroTarget } from "@/components/setup/setup-intro";
import { useTranslate } from "@/lib/context/translate-context";
import { publicAssetUrl } from "@/lib/runtime-config";
import {
  nextFocusIndex,
  TV_SETUP_PROGRESS,
  TV_STAGE_WIDTH,
  tvFullWindow,
  tvStagePlacement,
  type FocusBox,
  type TvWindow,
  TV_SETUP_PROGRESS_KEYS,
  type FocusDirection,
} from "@/lib/utils/tv-setup";

/** What a remote can land on. Everything the flow offers is one of these. */
const FOCUSABLE = "button[data-tvf], input[data-tvf]";
/** The choice a screen marks as where the remote starts. */
const LANDING =
  "button[data-tvf][data-tvf-auto], input[data-tvf][data-tvf-auto]";

const DIRECTIONS: Readonly<Record<string, FocusDirection>> = {
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
};

/** Items that stand in a row or a grid; a screen marks others itself. */
const STRIP =
  ".tva-strip, .tva-grid, .tva-actions, .tva-chips, [data-tvf-strip]";
/** What stands beside a strip's own items. */
const ASIDE = "[data-tvf-aside]";

/** Where each choice is drawn, and which strip it is part of. */
function focusBoxes(items: readonly HTMLElement[]): FocusBox[] {
  const strips = new Map<Element, number>();
  return items.map((item) => {
    const { left, top, right, bottom } = item.getBoundingClientRect();
    const box: FocusBox = { left, top, right, bottom };
    const strip = item.closest(STRIP);
    if (strip) {
      const known = strips.get(strip) ?? strips.size;
      strips.set(strip, known);
      box.strip = known;
    }
    if (item.matches(ASIDE)) box.aside = true;
    if (item.closest("[data-tvf-edge]")) box.edge = true;
    return box;
  });
}

/** Room a nudge takes, in stage units, and how long it lasts. */
const NUDGE = 12;
const NUDGE_MS = 200;
const NUDGES: Readonly<Record<FocusDirection, string>> = {
  up: `translateY(-${NUDGE}px)`,
  down: `translateY(${NUDGE}px)`,
  left: `translateX(-${NUDGE}px)`,
  right: `translateX(${NUDGE}px)`,
};

/** Show that nothing lies that way: what the remote is on gives a little. */
export function nudge(item: HTMLElement, direction: FocusDirection) {
  if (item.getAnimations().some((running) => running.id === "tvf-nudge")) {
    return;
  }
  const still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  item.animate(
    still
      ? [{ opacity: 1 }, { opacity: 0.6 }, { opacity: 1 }]
      : [
          { transform: "none" },
          { transform: NUDGES[direction] },
          { transform: "none" },
        ],
    { id: "tvf-nudge", duration: NUDGE_MS, easing: "ease-out" },
  );
}

function focusables(stage: HTMLElement): HTMLElement[] {
  return Array.from(stage.querySelectorAll<HTMLElement>(FOCUSABLE));
}

/** What the remote can reach: the menu open over the screen, or all of it. */
function reach(stage: HTMLElement): HTMLElement {
  return stage.querySelector<HTMLElement>("[data-tvf-trap]") ?? stage;
}

function land(target: HTMLElement) {
  target.focus({ preventScroll: true });
  // A long folder list scrolls inside its own box; nothing else moves.
  if (target.closest("[data-tvf-scroll]")) {
    target.scrollIntoView({ block: "nearest" });
    return;
  }
  // What stands over a page's list scrolls away with it, so landing there
  // brings the top of the page back.
  target.closest(".tva-lib")?.scrollTo({ top: 0 });
}

/** Put the remote on the screen's first choice unless it is already on one. */
export function focusFirst(root: HTMLElement | null, fresh = false) {
  if (!root) return;
  const stage = reach(root);
  const active = document.activeElement;
  // A screen that just opened lands on its own first choice, even when the
  // remote was left on a control the new screen happens to reuse. Under an
  // open menu the remote stays where it is in the menu.
  if (
    (!fresh || stage !== root) &&
    active instanceof HTMLElement &&
    stage.contains(active)
  ) {
    if (active.matches(FOCUSABLE)) return;
  }
  // A screen with nothing of its own to choose leaves the remote on the
  // side menu, at the entry for that screen.
  const target =
    stage.querySelector<HTMLElement>(LANDING) ??
    focusables(stage).find((item) => !item.closest("[data-tvf-edge]")) ??
    stage.querySelector<HTMLElement>(
      "[data-tvf-edge] button[data-tvf][aria-current]",
    ) ??
    stage.querySelector<HTMLElement>(FOCUSABLE);
  if (target) land(target);
}

/**
 * The remote's arrows move between the choices on the stage by where they
 * are drawn, so a screen needs no focus order of its own.
 */
export function useRemoteFocus(stage: React.RefObject<HTMLElement | null>) {
  React.useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const direction = DIRECTIONS[event.key];
      const root = stage.current;
      if (!direction || !root) return;
      // In a field with text, left and right move through the text.
      const active = document.activeElement;
      if (
        active instanceof HTMLInputElement &&
        active.value !== "" &&
        (direction === "left" || direction === "right")
      ) {
        return;
      }
      event.preventDefault();
      // A menu down the side is entered sideways only: running off the top
      // or bottom of a screen stays on the screen.
      const sideways = direction === "left" || direction === "right";
      const items = focusables(reach(root)).filter(
        (item) =>
          sideways || item === active || !item.closest("[data-tvf-edge]"),
      );
      const from = items.findIndex((item) => item === active);
      if (from < 0) {
        focusFirst(root);
        return;
      }
      const next = nextFocusIndex(focusBoxes(items), from, direction);
      if (next != null) land(items[next]);
      // A key held down runs into the end of a list; one press says so.
      else if (!event.repeat) nudge(items[from], direction);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [stage]);
}

const windowNow = (): TvWindow => ({
  width: window.innerWidth,
  height: window.innerHeight,
});

/**
 * The stage's place in the window, kept as the window changes. A keyboard
 * covers the bottom of the stage; the field being typed in stays above it.
 */
export function useStageFit(stage: React.RefObject<HTMLElement | null>) {
  const [fit, setFit] = React.useState(() => {
    const now = windowNow();
    const placed = tvStagePlacement(now, now, null);
    return `translate(${placed.x}px, ${placed.y}px) scale(${placed.scale})`;
  });
  React.useEffect(() => {
    // The window with no keyboard up, as far as this stage has seen.
    let seen: TvWindow | null = null;
    const place = () => {
      const now = windowNow();
      const full = tvFullWindow(seen, now);
      seen = full;
      const root = stage.current;
      const active = document.activeElement;
      let fieldBottom: number | null = null;
      if (root && active instanceof HTMLInputElement && root.contains(active)) {
        // Both boxes are measured as drawn; divide the scale back out.
        const box = root.getBoundingClientRect();
        const scale = box.width / TV_STAGE_WIDTH;
        if (scale > 0) {
          fieldBottom =
            (active.getBoundingClientRect().bottom - box.top) / scale;
        }
      }
      const placed = tvStagePlacement(now, full, fieldBottom);
      setFit(`translate(${placed.x}px, ${placed.y}px) scale(${placed.scale})`);
    };
    place();
    window.addEventListener("resize", place);
    window.addEventListener("focusin", place);
    return () => {
      window.removeEventListener("resize", place);
      window.removeEventListener("focusin", place);
    };
  }, [stage]);
  return fit;
}

const StageContext = React.createContext<React.RefObject<HTMLElement | null>>({
  current: null,
});
export const TvStageProvider = StageContext.Provider;

/** How long a screen is given to become able to take the remote, in frames. */
const LANDING_FRAMES = 600;

/**
 * Land the remote on this screen's first choice whenever `key` changes. The
 * screen may not take focus yet (its choices are still loading, or the
 * opening animation holds it), so this tries each frame until it does.
 */
export function useLanding(key: unknown) {
  const stage = React.useContext(StageContext);
  React.useEffect(() => {
    let frame = 0;
    let left = LANDING_FRAMES;
    let fresh = true;
    const attempt = () => {
      const root = stage.current;
      focusFirst(root, fresh);
      fresh = false;
      const active = document.activeElement;
      const landed =
        root != null && active instanceof HTMLElement && root.contains(active);
      left -= 1;
      if (!landed && left > 0) frame = window.requestAnimationFrame(attempt);
    };
    frame = window.requestAnimationFrame(attempt);
    return () => window.cancelAnimationFrame(frame);
  }, [key, stage]);
}

type ChoiceProps = Omit<
  React.ButtonHTMLAttributes<HTMLButtonElement>,
  "disabled" | "type"
> & {
  /** Where the remote starts on this screen. */
  first?: boolean;
  /** Shown, but pressing it does nothing; it keeps the remote's place. */
  unavailable?: boolean;
};

/** One thing the remote can choose. */
export function Choice({
  first,
  unavailable,
  onClick,
  children,
  ...rest
}: ChoiceProps) {
  return (
    <button
      type="button"
      data-tvf=""
      data-tvf-auto={first ? "" : undefined}
      aria-disabled={unavailable ? true : undefined}
      onClick={unavailable ? undefined : onClick}
      {...rest}
    >
      {children}
    </button>
  );
}

type ButtonKind = "plain" | "primary" | "solid";

export function TvButton({
  kind = "plain",
  icon: Icon,
  className,
  children,
  ...rest
}: ChoiceProps & { kind?: ButtonKind; icon?: LucideIcon }) {
  const kindClass =
    kind === "primary" ? " is-primary" : kind === "solid" ? " is-solid" : "";
  return (
    <Choice
      className={`tvs-btn${kindClass}${className ? ` ${className}` : ""}`}
      {...rest}
    >
      {Icon ? <Icon size={26} aria-hidden="true" /> : null}
      {children}
    </Choice>
  );
}

export function TvRow({
  icon: Icon,
  name,
  note,
  end,
  endTone,
  chosen,
  ...rest
}: ChoiceProps & {
  icon: LucideIcon;
  name: string;
  note: string;
  end?: string;
  endTone?: "warn" | "ok";
  chosen?: boolean;
}) {
  return (
    <Choice className={`tvs-row${chosen ? " is-chosen" : ""}`} {...rest}>
      <span className="tvs-row-icon">
        <Icon size={40} strokeWidth={1.7} aria-hidden="true" />
      </span>
      <span className="tvs-row-text">
        <span className="tvs-row-name">{name}</span>
        <span className="tvs-row-sub">{note}</span>
      </span>
      {end ? (
        <span className={`tvs-row-end${endTone ? ` is-${endTone}` : ""}`}>
          {end}
        </span>
      ) : null}
    </Choice>
  );
}

/** What a screen can ask of a field it holds. */
export type TvFieldHandle = {
  /** Open the field for typing, as OK on it does. */
  edit: () => void;
};

/**
 * A line of text the remote can land on. At rest it is a choice like any
 * other, so landing on it opens no keyboard; OK opens it for typing, and the
 * keyboard's own enter key does `onEnter`. A real keyboard types straight in.
 */
export function TvField({
  label,
  first,
  onEnter,
  onChange,
  startOver,
  ref,
  value,
  type,
  placeholder,
  disabled,
  ...rest
}: Omit<React.ComponentProps<"input">, "onChange" | "ref" | "value"> & {
  label: string;
  value: string;
  first?: boolean;
  onEnter?: () => void;
  onChange: (value: string) => void;
  /**
   * OK on a filled field opens it empty, with what it held shown faintly;
   * typing replaces that, and closing without typing keeps it. For a field
   * that is retyped rather than corrected: a remote has no quick way to clear
   * one, and a TV keyboard ignores a selection.
   */
  startOver?: boolean;
  ref?: React.Ref<TvFieldHandle>;
}) {
  const [editing, setEditing] = React.useState(false);
  const input = React.useRef<HTMLInputElement | null>(null);
  const resting = React.useRef<HTMLButtonElement | null>(null);
  // The keyboard's enter key closes the field and leaves the remote on it.
  const returning = React.useRef(false);
  const [fresh, setFresh] = React.useState(false);
  React.useImperativeHandle(ref, () => ({ edit: () => setEditing(true) }), []);
  React.useEffect(() => {
    if (editing) {
      input.current?.focus({ preventScroll: true });
    } else if (returning.current) {
      returning.current = false;
      resting.current?.focus({ preventScroll: true });
    }
  }, [editing]);
  const shown = type === "password" ? "•".repeat(value.length) : value;
  return (
    <label className="tvs-field">
      <span>{label}</span>
      {editing ? (
        <input
          ref={input}
          data-tvf=""
          data-tvf-auto={first ? "" : undefined}
          autoCapitalize="none"
          autoComplete="off"
          spellCheck={false}
          enterKeyHint="go"
          type={type}
          value={fresh ? "" : value}
          placeholder={fresh ? value : placeholder}
          disabled={disabled}
          onChange={(event) => {
            setFresh(false);
            onChange(event.target.value);
          }}
          onBlur={() => {
            setFresh(false);
            setEditing(false);
          }}
          onKeyDown={(event) => {
            if (event.key !== "Enter") return;
            event.preventDefault();
            returning.current = true;
            setEditing(false);
            onEnter?.();
          }}
          {...rest}
        />
      ) : (
        <button
          ref={resting}
          type="button"
          className="tvs-field-rest"
          data-tvf=""
          data-tvf-auto={first ? "" : undefined}
          aria-disabled={disabled ? true : undefined}
          onClick={
            disabled
              ? undefined
              : () => {
                  setFresh(startOver === true && value !== "");
                  setEditing(true);
                }
          }
          onKeyDown={(event) => {
            if (disabled || event.ctrlKey || event.metaKey || event.altKey) {
              return;
            }
            // A real keyboard needs no OK first.
            if (event.key.length === 1) {
              event.preventDefault();
              onChange(value + event.key);
              setEditing(true);
            } else if (event.key === "Backspace" && value !== "") {
              event.preventDefault();
              onChange(value.slice(0, -1));
              setEditing(true);
            }
          }}
        >
          {shown !== "" ? shown : <span>{placeholder}</span>}
        </button>
      )}
    </label>
  );
}

export function Bullet({ children }: { children: React.ReactNode }) {
  return (
    <div className="tvs-bullet">
      <span className="tvs-dot">
        <Check size={20} strokeWidth={2.6} aria-hidden="true" />
      </span>
      <span>{children}</span>
    </div>
  );
}

function Brand() {
  // Where the opening animation's logo comes to rest.
  const mark = useSetupIntroTarget<HTMLImageElement>();
  return (
    <div className="tvs-brand">
      <img ref={mark} src={publicAssetUrl("/scryer-icon-192.png")} alt="" />
      <span>SCRYER</span>
    </div>
  );
}

function Progress({ index }: { index: number }) {
  const t = useTranslate();
  return (
    <ol className="tvs-progress">
      {TV_SETUP_PROGRESS.map((step, i) => {
        const name = t(TV_SETUP_PROGRESS_KEYS[step]);
        if (i < index) {
          return (
            <li key={step} className="is-done">
              <Check size={20} strokeWidth={2.8} aria-hidden="true" />
              {name}
            </li>
          );
        }
        if (i === index) {
          return (
            <li key={step} className="is-now" aria-current="step">
              <span>{i + 1}</span>
              {name}
            </li>
          );
        }
        return (
          <li key={step} className="is-next" aria-label={name}>
            {i + 1}
          </li>
        );
      })}
    </ol>
  );
}

export type RemoteHint = {
  keys: "ok" | "back" | "sides" | "updown" | "right";
  does: string;
};

const ARROWS: Record<Exclude<RemoteHint["keys"], "ok" | "back">, string> = {
  sides: "◀ ▶",
  updown: "▲ ▼",
  right: "▶",
};

/** What the remote does on this screen. */
export function Hints({ hints }: { hints: RemoteHint[] }) {
  const t = useTranslate();
  return (
    <div className="tvs-hints">
      {hints.map((hint) => (
        <span key={hint.keys}>
          <span className="tvs-key">
            {hint.keys === "ok"
              ? t("tvSetup.keyOk")
              : hint.keys === "back"
                ? t("tvSetup.keyBack")
                : ARROWS[hint.keys]}
          </span>
          {hint.does}
        </span>
      ))}
    </div>
  );
}

/**
 * The frame every step shares: the brand and the progress track on top, the
 * step in the middle, what the remote does along the bottom.
 */
export function Frame({
  progress,
  top,
  hints,
  children,
}: {
  /** The step in hand on the track; null for a screen off it. */
  progress: number | null;
  /** Shown in the track's place on a screen off it. */
  top?: React.ReactNode;
  hints: RemoteHint[];
  children: React.ReactNode;
}) {
  return (
    <>
      <div className="tvs-glow" aria-hidden="true" />
      <main className="tvs-main">
        <div className="tvs-head">
          <Brand />
          {progress != null ? <Progress index={progress} /> : top}
        </div>
        {children}
        <div className="tvs-grow" />
        <Hints hints={hints} />
      </main>
    </>
  );
}

export function Title({
  children,
  sub,
}: {
  children: React.ReactNode;
  sub?: React.ReactNode;
}) {
  return (
    <>
      <h1 className="tvs-h" style={{ marginTop: 40 }}>
        {children}
      </h1>
      {sub ? (
        <p className="tvs-p" style={{ marginTop: 16, maxWidth: 1300 }}>
          {sub}
        </p>
      ) : null}
    </>
  );
}

export { Brand as TvBrand };
