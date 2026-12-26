import * as React from "react";
import {
  addBackLayer,
  type BackLayerKind,
} from "@/lib/navigation/browser-back-layers";

/** While `open`, Back calls `onBack` instead of leaving the page. */
export function useBackLayer(
  open: boolean,
  onBack: () => void,
  kind: BackLayerKind = "panel",
): void {
  const onBackRef = React.useRef(onBack);
  React.useLayoutEffect(() => {
    onBackRef.current = onBack;
  });
  React.useLayoutEffect(() => {
    if (!open) return;
    return addBackLayer({ back: () => onBackRef.current() }, kind);
  }, [open, kind]);
}

/** On the focused element, as a keyboard's would be. */
function pressEscape() {
  (document.activeElement ?? document).dispatchEvent(
    new KeyboardEvent("keydown", {
      key: "Escape",
      code: "Escape",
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
 * Ties a dialog, sheet or menu to the back button. Back does what Escape does, so
 * what lies on top closes first and a dialog that refuses Escape while it
 * works stays open. Returns the state to give the dialog's root.
 */
export function useDialogOnBack(
  { open, defaultOpen = false, onOpenChange }: DialogState,
  kind?: BackLayerKind,
): Required<Pick<DialogState, "open" | "onOpenChange">> {
  const [ownOpen, setOwnOpen] = React.useState(defaultOpen);
  const isOpen = open ?? ownOpen;
  useBackLayer(isOpen, pressEscape, kind);
  return {
    open: isOpen,
    onOpenChange: (next) => {
      setOwnOpen(next);
      onOpenChange?.(next);
    },
  };
}
