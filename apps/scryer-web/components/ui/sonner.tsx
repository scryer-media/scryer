import * as React from "react";
import {
  CircleCheckIcon,
  InfoIcon,
  OctagonXIcon,
  TriangleAlertIcon,
} from "lucide-react";
import { useTheme } from "next-themes";
/* eslint-disable no-restricted-imports -- this module is the wrapper */
import {
  Toaster as Sonner,
  toast as sonnerToast,
  type ExternalToast,
  type ToasterProps,
  type ToastT,
} from "sonner";
/* eslint-enable no-restricted-imports */
import {
  notificationCenter,
  type NotificationTitleCard,
  type NotificationTone,
} from "@/lib/notification-center";
import { isDarkTheme } from "@/lib/theme";
import {
  toastPlacementForModal,
  type ToastPlacement,
  type ToastSide,
} from "@/lib/utils/modal-toast-placement";
import { LoadingMark } from "@/components/common/loading-mark";

// Sonner's phone offset ignores the notch and home indicator.
const MOBILE_TOAST_OFFSET = {
  top: "calc(env(safe-area-inset-top) + 16px)",
  right: "16px",
  bottom: "calc(env(safe-area-inset-bottom) + 16px)",
  left: "16px",
};

// An open modal: a dialog, sheet, confirm or tour card. Popovers are dialogs
// too but never lock the page.
const OPEN_MODAL_SELECTOR =
  '[role="dialog"][data-state="open"]:not([data-slot="popover-content"]), [role="alertdialog"][data-state="open"]';
// A modal's header, and the close button its content draws in the corner.
const MODAL_HEADER_SELECTOR =
  '[data-slot="dialog-header"], [data-slot="sheet-header"]';
const MODAL_CLOSE_SELECTOR =
  ':scope > [data-slot="dialog-close"], :scope > [data-slot="sheet-close"]';
// A row of buttons a sheet keeps right under its header.
const MODAL_ACTIONS_SELECTOR = '[data-slot="sheet-actions"]';

/**
 * The lower edge of a modal's first header, its corner close button and the
 * row of actions under the header, whichever is lowest, if it has them.
 */
function modalHeaderBottom(modal: HTMLElement): number | null {
  const edges = [
    modal.querySelector<HTMLElement>(MODAL_HEADER_SELECTOR),
    modal.querySelector<HTMLElement>(MODAL_CLOSE_SELECTOR),
    modal.querySelector<HTMLElement>(MODAL_ACTIONS_SELECTOR),
  ]
    .filter((element): element is HTMLElement => element !== null)
    .map((element) => element.getBoundingClientRect().bottom);
  return edges.length > 0 ? Math.max(...edges) : null;
}

/**
 * Where this toaster's toasts go while a modal is open. Toasts stay above
 * every modal, so a dialog's own error is never hidden; this only moves them
 * off the modal's buttons. Nothing is observed beyond the page's scroll lock
 * until a modal opens.
 */
function useModalToastPlacement(preferred: ToastSide): ToastPlacement {
  const [placement, setPlacement] = React.useState<ToastPlacement>({
    side: preferred,
    topOffset: null,
  });
  React.useEffect(() => {
    if (typeof document === "undefined") {
      return;
    }
    const body = document.body;
    let frame = 0;
    let disposed = false;
    let watched: HTMLElement | null = null;
    // The modal whose opening animations or transitions are being waited on.
    let settling: HTMLElement | null = null;
    const resize =
      typeof ResizeObserver === "undefined"
        ? null
        : new ResizeObserver(() => schedule());
    const update = (next: ToastPlacement) =>
      setPlacement((current) =>
        current.side === next.side && current.topOffset === next.topOffset
          ? current
          : next,
      );
    const measure = () => {
      frame = 0;
      const modals = body.hasAttribute("data-scroll-locked")
        ? document.querySelectorAll<HTMLElement>(OPEN_MODAL_SELECTOR)
        : [];
      const modal = modals.length > 0 ? modals[modals.length - 1] : null;
      if (modal !== watched) {
        if (watched) resize?.unobserve(watched);
        if (modal) resize?.observe(modal);
        watched = modal;
      }
      if (!modal) {
        update(
          toastPlacementForModal(preferred, window.innerHeight, null, null),
        );
        return;
      }
      // The opening zoom or slide scales or moves the box, and no resize is
      // reported for it: its laid-out box comes once every running animation
      // and transition on it has finished, so measure again then.
      const running = modal
        .getAnimations()
        .filter((animation) => animation.playState === "running");
      if (running.length > 0) {
        if (settling !== modal) {
          settling = modal;
          void Promise.allSettled(
            running.map((animation) => animation.finished),
          ).then(() => {
            if (settling === modal) settling = null;
            if (!disposed && watched === modal) schedule();
          });
        }
        return;
      }
      update(
        toastPlacementForModal(
          preferred,
          window.innerHeight,
          modal.getBoundingClientRect(),
          modalHeaderBottom(modal),
        ),
      );
    };
    function schedule() {
      if (!disposed && frame === 0)
        frame = window.requestAnimationFrame(measure);
    }
    const lock = new MutationObserver(schedule);
    lock.observe(body, {
      attributes: true,
      attributeFilter: ["data-scroll-locked"],
    });
    window.addEventListener("resize", schedule);
    schedule();
    return () => {
      disposed = true;
      watched = null;
      settling = null;
      lock.disconnect();
      resize?.disconnect();
      window.removeEventListener("resize", schedule);
      if (frame !== 0) window.cancelAnimationFrame(frame);
    };
  }, [preferred]);
  return placement;
}

/**
 * Lets a toaster's toasts time out again after it changes position. Sonner
 * holds every close timer while the pointer is over its list or pressed on a
 * toast, and draws a new list for a new position; the old one goes without
 * the pointer leaving or being released, so the hold would never end. A
 * pointer resting on the new list takes hold again on its next move.
 */
function useReleaseOnMove(position: string) {
  const section = React.useRef<HTMLElement>(null);
  const placedAt = React.useRef(position);
  React.useEffect(() => {
    if (placedAt.current === position) return;
    placedAt.current = position;
    const list = section.current?.querySelector("[data-sonner-toaster]");
    // The list's own handlers for these clear the press and the hover.
    list?.dispatchEvent(new PointerEvent("pointerup", { bubbles: true }));
    list?.dispatchEvent(new Event("dragend", { bubbles: true }));
  }, [position]);
  return section;
}

const Toaster = ({
  style,
  toastOptions,
  position = "bottom-right",
  offset,
  mobileOffset,
  ...props
}: ToasterProps) => {
  const { resolvedTheme } = useTheme();
  const isDark = isDarkTheme(resolvedTheme);
  const [preferredSide, horizontal] = position.split("-") as [
    ToastSide,
    string,
  ];
  const placement = useModalToastPlacement(preferredSide);
  const placedPosition = `${placement.side}-${horizontal}` as NonNullable<
    ToasterProps["position"]
  >;
  const section = useReleaseOnMove(placedPosition);
  const lowered =
    placement.topOffset === null ? null : `${placement.topOffset}px`;

  const themeStyle = (
    isDark
      ? {
          "--normal-bg": "var(--background)",
          "--normal-text": "var(--popover-foreground)",
          "--normal-border": "var(--border-color)",
          "--normal-bg-hover": "var(--background)",
          "--normal-border-hover": "var(--border-color)",
          "--success-bg": "var(--scry-success-bg)",
          "--success-border": "var(--scry-success-border)",
          "--success-text": "var(--scry-success-text)",
          "--error-bg": "var(--scry-danger-bg)",
          "--error-border": "var(--scry-danger-border)",
          "--error-text": "var(--scry-danger-text)",
          "--warning-bg": "var(--scry-warning-bg)",
          "--warning-border": "var(--scry-warning-border)",
          "--warning-text": "var(--scry-warning-text)",
          "--info-bg": "var(--scry-info-bg)",
          "--info-border": "var(--scry-info-border)",
          "--info-text": "var(--scry-info-text)",
          "--border-radius": "var(--radius)",
        }
      : {
          "--normal-bg": "var(--background)",
          "--normal-text": "var(--popover-foreground)",
          "--normal-border": "var(--border-color)",
          "--normal-bg-hover": "var(--background)",
          "--normal-border-hover": "var(--border-color)",
          "--success-bg": "var(--scry-success-bg)",
          "--success-border": "var(--scry-success-border)",
          "--success-text": "var(--scry-success-text)",
          "--error-bg": "var(--scry-danger-bg)",
          "--error-border": "var(--scry-danger-border)",
          "--error-text": "var(--scry-danger-text)",
          "--warning-bg": "var(--scry-warning-bg)",
          "--warning-border": "var(--scry-warning-border)",
          "--warning-text": "var(--scry-warning-text)",
          "--info-bg": "var(--scry-info-bg)",
          "--info-border": "var(--scry-info-border)",
          "--info-text": "var(--scry-info-text)",
          "--border-radius": "var(--radius)",
        }
  ) as React.CSSProperties;

  return (
    <Sonner
      ref={section}
      theme={isDark ? "dark" : "light"}
      richColors
      className="toaster group"
      position={placedPosition}
      offset={lowered ? { top: lowered } : offset}
      mobileOffset={
        lowered
          ? { ...MOBILE_TOAST_OFFSET, top: lowered }
          : (mobileOffset ?? MOBILE_TOAST_OFFSET)
      }
      toastOptions={{
        className: "shadow-[0_18px_48px_rgba(0,0,0,0.34)]",
        classNames: {
          toast:
            "rounded-[12px] border border-[var(--scry-border2)] !bg-[var(--background)]",
          success:
            "border-[var(--scry-success-border)] !bg-[var(--background)] text-[var(--scry-success-text)]",
          error:
            "border-[var(--scry-danger-border)] !bg-[var(--background)] text-[var(--scry-danger-text)]",
          // Every variant paints the same opaque surface. The earlier
          // `bg-[linear-gradient(...),var(--scry-bg)]` compiled to
          // `background-image`, where a bare colour is not a valid layer, so the
          // whole declaration was dropped and Sonner's translucent rich colour
          // showed through. `!` is what beats rich colours.
          warning:
            "border-[var(--scry-warning-border)] !bg-[var(--background)] text-[var(--scry-warning-text)]",
          info: "border-[var(--scry-info-border)] !bg-[var(--background)] text-[var(--scry-info-text)]",
        },
        ...toastOptions,
      }}
      icons={{
        success: <CircleCheckIcon className="size-4" />,
        info: <InfoIcon className="size-4" />,
        warning: <TriangleAlertIcon className="size-4" />,
        error: <OctagonXIcon className="size-4" />,
        loading: <LoadingMark className="size-4" />,
      }}
      style={
        {
          ...themeStyle,
          // An open modal turns pointer events off on the page; toasts stay
          // clickable, and `ignoringToasts` keeps the click from closing it.
          pointerEvents: "auto",
          ...style,
        } as React.CSSProperties
      }
      {...props}
    />
  );
};

/**
 * How a toast is listed in the header's notification flyout once it leaves
 * the screen. Custom toasts are only listed when they pass one; `false` keeps
 * a toast out of the list.
 */
export type ToastHistory =
  | false
  | {
      title: string;
      description?: string;
      tone?: NotificationTone;
      /** The title the toast shows, listed as the same poster card. */
      card?: NotificationTitleCard;
    };

type ToastOptions = ExternalToast & { history?: ToastHistory };
type ToastMessage = Parameters<typeof sonnerToast>[0];

function toneOf(type: ToastT["type"]): NotificationTone | null {
  switch (type) {
    case "success":
    case "error":
    case "warning":
    case "info":
      return type;
    case "loading":
      return null;
    default:
      return "neutral";
  }
}

/** The node's text when it is plain text; the flyout keeps text only. */
function textOf(
  node: React.ReactNode | (() => React.ReactNode),
): string | undefined {
  const value = typeof node === "function" ? node() : node;
  if (typeof value === "string") {
    return value;
  }
  if (typeof value === "number") {
    return String(value);
  }
  return undefined;
}

// Sonner numbers its toasts from 1 on every page load, and the history is
// shared across loads and devices, so numeric ids get a per-load prefix.
const PAGE_LOAD_ID =
  globalThis.crypto?.randomUUID?.() ?? Math.random().toString(36).slice(2);

function historyKey(id: ToastT["id"]): string {
  return typeof id === "number" ? `${PAGE_LOAD_ID}:${id}` : id;
}

/** Adds the flyout hooks to a toast's options, keeping the caller's own. */
function withHistory(data?: ToastOptions): ExternalToast {
  const { history, ...options } = data ?? {};
  if (history === false) {
    return options;
  }
  const record = (shown: ToastT) => {
    if (history) {
      notificationCenter.recordDismissed({
        key: historyKey(shown.id),
        tone: history.tone ?? toneOf(shown.type) ?? "neutral",
        title: history.title,
        description: history.description,
        card: history.card,
      });
      return;
    }
    // A loading toast that is dismissed without an outcome said nothing
    // worth keeping, and a custom toast or rich title has no text to list.
    const tone = toneOf(shown.type);
    const title = textOf(shown.title);
    if (tone === null || shown.jsx || title === undefined) {
      return;
    }
    notificationCenter.recordDismissed({
      key: historyKey(shown.id),
      tone,
      title,
      description: textOf(shown.description),
    });
  };
  return {
    ...options,
    onDismiss: (shown) => {
      record(shown);
      options.onDismiss?.(shown);
    },
    onAutoClose: (shown) => {
      record(shown);
      options.onAutoClose?.(shown);
    },
  };
}

/** Sonner's `toast`, recording each toast in the notification flyout. */
const toast = Object.assign(
  (message: ToastMessage, data?: ToastOptions) =>
    sonnerToast(message, withHistory(data)),
  {
    success: (message: ToastMessage, data?: ToastOptions) =>
      sonnerToast.success(message, withHistory(data)),
    info: (message: ToastMessage, data?: ToastOptions) =>
      sonnerToast.info(message, withHistory(data)),
    warning: (message: ToastMessage, data?: ToastOptions) =>
      sonnerToast.warning(message, withHistory(data)),
    error: (message: ToastMessage, data?: ToastOptions) =>
      sonnerToast.error(message, withHistory(data)),
    message: (message: ToastMessage, data?: ToastOptions) =>
      sonnerToast.message(message, withHistory(data)),
    loading: (message: ToastMessage, data?: ToastOptions) =>
      sonnerToast.loading(message, withHistory(data)),
    custom: (
      jsx: Parameters<typeof sonnerToast.custom>[0],
      data?: ToastOptions,
    ) => sonnerToast.custom(jsx, withHistory(data)),
    promise: sonnerToast.promise,
    dismiss: sonnerToast.dismiss,
    getHistory: sonnerToast.getHistory,
    getToasts: sonnerToast.getToasts,
  },
);

export { Toaster, toast };
