import * as React from "react";

import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { Sheet, SheetContent, SheetTitle } from "@/components/ui/sheet";
import { useIsMobile } from "@/lib/hooks/use-mobile";
import { cn } from "@/lib/utils";

/** Tailwind's `sm` breakpoint; below it a panel opens as a bottom sheet. */
const SHEET_BREAKPOINT = 640;

/** Whether a panel that floats beside its button opens as a sheet instead. */
export function useOpensAsSheet(): boolean {
  return useIsMobile(SHEET_BREAKPOINT);
}

/** The phone form of a floating panel: a titled sheet at the bottom edge. */
export function BottomSheetContent({
  title,
  className,
  children,
}: {
  title: React.ReactNode;
  className?: string;
  children: React.ReactNode;
}) {
  return (
    <SheetContent
      side="bottom"
      aria-describedby={undefined}
      overlayClassName="z-[90]"
      className={cn(
        "z-[90] max-h-[80dvh] gap-0 rounded-t-xl p-3 pb-[max(0.75rem,env(safe-area-inset-bottom))]",
        className,
      )}
    >
      <SheetTitle className="mb-2 min-h-6 px-1 pr-10 text-sm">
        {title}
      </SheetTitle>
      {children}
    </SheetContent>
  );
}

/**
 * A button that opens a panel of controls: beside the button on desktop, and
 * as a bottom sheet on phones, where the panel would not fit under it.
 */
export function PopoverOrSheet({
  trigger,
  title,
  action,
  align,
  className,
  children,
}: {
  trigger: React.ReactElement;
  title: string;
  /** A control beside the title, e.g. "Clear all". */
  action?: React.ReactNode;
  align?: React.ComponentProps<typeof PopoverContent>["align"];
  /** Classes for the desktop panel. */
  className?: string;
  children: React.ReactNode;
}) {
  const sheet = useOpensAsSheet();
  const [open, setOpen] = React.useState(false);

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>{trigger}</PopoverTrigger>
      {sheet ? (
        <Sheet open={open} onOpenChange={setOpen}>
          <BottomSheetContent title={title}>
            <div className="min-h-0 overflow-y-auto overscroll-contain px-1 pb-1">
              {action ? <div className="mb-2 flex">{action}</div> : null}
              {children}
            </div>
          </BottomSheetContent>
        </Sheet>
      ) : (
        <PopoverContent align={align} sideOffset={8} className={className}>
          {action ? (
            <div className="mb-3 flex items-center justify-between gap-2">
              <span className="text-sm font-semibold text-[var(--scry-ink2)]">
                {title}
              </span>
              {action}
            </div>
          ) : null}
          {children}
        </PopoverContent>
      )}
    </Popover>
  );
}
