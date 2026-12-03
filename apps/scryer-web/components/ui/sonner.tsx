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
  type NotificationTone,
} from "@/lib/notification-center";
import { isDarkTheme } from "@/lib/theme";
import { LoadingMark } from "@/components/common/loading-mark";

// Sonner's phone offset ignores the notch and home indicator.
const MOBILE_TOAST_OFFSET = {
  top: "calc(env(safe-area-inset-top) + 16px)",
  right: "16px",
  bottom: "calc(env(safe-area-inset-bottom) + 16px)",
  left: "16px",
};

const Toaster = ({ style, toastOptions, ...props }: ToasterProps) => {
  const { resolvedTheme } = useTheme();
  const isDark = isDarkTheme(resolvedTheme);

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
      theme={isDark ? "dark" : "light"}
      richColors
      className="toaster group"
      mobileOffset={MOBILE_TOAST_OFFSET}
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
      style={{ ...themeStyle, ...style } as React.CSSProperties}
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
      title: React.ReactNode;
      description?: React.ReactNode;
      tone?: NotificationTone;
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

function resolveNode(
  node: React.ReactNode | (() => React.ReactNode),
): React.ReactNode {
  return typeof node === "function" ? node() : node;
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
        id: shown.id,
        tone: history.tone ?? toneOf(shown.type) ?? "neutral",
        title: history.title,
        description: history.description,
      });
      return;
    }
    // A loading toast that is dismissed without an outcome said nothing
    // worth keeping, and a custom toast has no text to list.
    const tone = toneOf(shown.type);
    const title = resolveNode(shown.title);
    if (tone === null || shown.jsx || title == null || title === "") {
      return;
    }
    notificationCenter.recordDismissed({
      id: shown.id,
      tone,
      title,
      description: resolveNode(shown.description) ?? undefined,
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
