import { useRef, type ComponentProps, type ReactNode } from "react";
import { Dialog as DialogPrimitive } from "radix-ui";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import { useDialogOnBack } from "@/lib/hooks/use-back-layer";
import { DIALOG_MAX_HEIGHT_CLASS } from "@/lib/utils/panel-styles";

type ConfirmDialogProps = {
  open: boolean;
  title: string;
  description: string;
  confirmLabel: string;
  cancelLabel: string;
  contentClassName?: string;
  contentId?: string;
  confirmButtonId?: string;
  cancelButtonId?: string;
  confirmButtonVariant?: ComponentProps<typeof Button>["variant"];
  confirmButtonClassName?: string;
  isBusy?: boolean;
  confirmDisabled?: boolean;
  /** An extra choice shown between cancel and confirm. */
  secondaryAction?: {
    label: string;
    variant?: ComponentProps<typeof Button>["variant"];
    id?: string;
    onClick: () => Promise<void> | void;
  };
  children?: ReactNode;
  onConfirm: () => Promise<void> | void;
  onCancel: () => void;
};

// Built on the Radix dialog so a confirmation opened from inside another dialog
// joins its layer stack: it renders above it, receives pointer input and focus,
// and Escape closes only the confirmation.
export function ConfirmDialog({
  open,
  title,
  description,
  confirmLabel,
  cancelLabel,
  contentClassName,
  contentId,
  confirmButtonId,
  cancelButtonId,
  confirmButtonVariant = "destructive",
  confirmButtonClassName,
  isBusy = false,
  confirmDisabled = false,
  secondaryAction,
  children,
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  const contentRef = useRef<HTMLElement>(null);
  const restoreFocusRef = useRef<HTMLElement | null>(null);

  useDialogOnBack({ open });

  if (!open) {
    return null;
  }

  return (
    <DialogPrimitive.Root
      open
      onOpenChange={(nextOpen) => {
        if (!nextOpen) {
          onCancel();
        }
      }}
    >
      <DialogPrimitive.Portal>
        <DialogPrimitive.Overlay
          data-slot="confirm-overlay"
          className="fixed inset-0 z-[80] flex items-center justify-center bg-black/50 px-4"
        >
          <DialogPrimitive.Content
            asChild
            onOpenAutoFocus={(event) => {
              // Keep focus off the confirm button so a stray Enter cannot confirm.
              event.preventDefault();
              restoreFocusRef.current =
                document.activeElement instanceof HTMLElement
                  ? document.activeElement
                  : null;
              contentRef.current?.focus();
            }}
            onCloseAutoFocus={(event) => {
              event.preventDefault();
              const restoreTarget = restoreFocusRef.current;
              restoreFocusRef.current = null;
              if (restoreTarget?.isConnected) {
                restoreTarget.focus();
              }
            }}
            onPointerDownOutside={(event) => event.preventDefault()}
            onInteractOutside={(event) => event.preventDefault()}
          >
            <section
              ref={contentRef}
              id={contentId}
              data-slot="dialog-content"
              aria-modal="true"
              aria-label={title}
              {...(description ? {} : { "aria-describedby": undefined })}
              className={cn(
                "flex w-full max-w-md flex-col overflow-hidden rounded-lg border border-border bg-card p-4 shadow-lg outline-none",
                DIALOG_MAX_HEIGHT_CLASS,
                contentClassName,
              )}
            >
              <DialogPrimitive.Title className="mb-2 shrink-0 text-sm font-semibold wrap-break-word">
                {title}
              </DialogPrimitive.Title>
              {description ? (
                <DialogPrimitive.Description className="mb-3 shrink-0 text-xs text-muted-foreground wrap-break-word">
                  {description}
                </DialogPrimitive.Description>
              ) : null}
              {children ? (
                <div className="mb-4 min-h-0 overflow-y-auto overscroll-contain">
                  {children}
                </div>
              ) : null}
              <div className="flex shrink-0 flex-col-reverse gap-2 sm:flex-row sm:flex-wrap sm:justify-end">
                <Button
                  id={cancelButtonId}
                  type="button"
                  variant="secondary"
                  onClick={onCancel}
                  disabled={isBusy}
                >
                  {cancelLabel}
                </Button>
                {secondaryAction ? (
                  <Button
                    id={secondaryAction.id}
                    type="button"
                    variant={secondaryAction.variant ?? "outline"}
                    onClick={secondaryAction.onClick}
                    disabled={isBusy || confirmDisabled}
                  >
                    {secondaryAction.label}
                  </Button>
                ) : null}
                <Button
                  id={confirmButtonId}
                  type="button"
                  variant={confirmButtonVariant}
                  className={confirmButtonClassName}
                  onClick={onConfirm}
                  disabled={isBusy || confirmDisabled}
                >
                  {confirmLabel}
                </Button>
              </div>
            </section>
          </DialogPrimitive.Content>
        </DialogPrimitive.Overlay>
      </DialogPrimitive.Portal>
    </DialogPrimitive.Root>
  );
}
