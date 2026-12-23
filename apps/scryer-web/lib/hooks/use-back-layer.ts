import * as React from "react";
import { addBackLayer } from "@/lib/navigation/browser-back-layers";

/** While `open`, the phone's back button calls `onBack` instead of leaving the page. */
export function useBackLayer(open: boolean, onBack: () => void): void {
  const onBackRef = React.useRef(onBack);
  React.useLayoutEffect(() => {
    onBackRef.current = onBack;
  });
  React.useLayoutEffect(() => {
    if (!open) return;
    return addBackLayer({ back: () => onBackRef.current() });
  }, [open]);
}

function pressEscape() {
  document.dispatchEvent(
    new KeyboardEvent("keydown", {
      key: "Escape",
      bubbles: true,
      cancelable: true,
    }),
  );
}

type DialogState = {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
};

/**
 * Ties a dialog or sheet to the back button. Back does what Escape does, so
 * what lies on top closes first and a dialog that refuses Escape while it
 * works stays open. Returns the state to give the dialog's root.
 */
export function useDialogOnBack({
  open,
  defaultOpen = false,
  onOpenChange,
}: DialogState): Required<Pick<DialogState, "open" | "onOpenChange">> {
  const [ownOpen, setOwnOpen] = React.useState(defaultOpen);
  const isOpen = open ?? ownOpen;
  useBackLayer(isOpen, pressEscape);
  return {
    open: isOpen,
    onOpenChange: (next) => {
      setOwnOpen(next);
      onOpenChange?.(next);
    },
  };
}
