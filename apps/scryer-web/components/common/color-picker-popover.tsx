import * as React from "react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";

const ColorPicker = React.lazy(() => import("./color-picker"));

/**
 * The color picker in a popover opened by `children`. Colors are previewed as
 * they are picked; closing the popover without applying cancels.
 */
export function ColorPickerPopover({
  title,
  idPrefix,
  value,
  align = "end",
  onPreview,
  onApply,
  onCancel,
  children,
}: {
  title: string;
  idPrefix: string;
  value: string;
  /** The edge of the button the popover lines up with. */
  align?: "start" | "end";
  onPreview: (value: string) => void;
  onApply: (value: string) => void;
  /** Takes back what was previewed. */
  onCancel: () => void;
  /** The button that opens the picker. */
  children: React.ReactElement;
}) {
  const [open, setOpen] = React.useState(false);
  const cancel = () => {
    onCancel();
    setOpen(false);
  };
  return (
    <Popover
      open={open}
      onOpenChange={(next) => (next ? setOpen(true) : cancel())}
    >
      <PopoverTrigger asChild>{children}</PopoverTrigger>
      <PopoverContent
        align={align}
        sideOffset={8}
        className="w-[min(22rem,calc(100vw-2rem))] border-primary/45 bg-[var(--scry-card2)] p-4"
      >
        <React.Suspense
          fallback={
            <div className="flex h-64 items-center justify-center">
              <LoadingMark className="h-5 w-5 text-[var(--scry-muted3)]" />
            </div>
          }
        >
          <ColorPicker
            title={title}
            idPrefix={idPrefix}
            value={value}
            onPreview={onPreview}
            onApply={(color) => {
              onApply(color);
              setOpen(false);
            }}
            onCancel={cancel}
          />
        </React.Suspense>
      </PopoverContent>
    </Popover>
  );
}

/** A form field that shows a `#rrggbb` color and opens the picker on it. */
export function ColorField({
  id,
  label,
  value,
  disabled,
  onChange,
}: {
  id: string;
  label: string;
  value: string;
  disabled?: boolean;
  /** Called with each previewed color, and with the old one on cancel. */
  onChange: (value: string) => void;
}) {
  // The color from before the picker changed it.
  const [original, setOriginal] = React.useState<string | null>(null);
  return (
    <ColorPickerPopover
      title={label}
      idPrefix={id}
      value={value}
      align="start"
      onPreview={(color) => {
        setOriginal((current) => current ?? value);
        onChange(color);
      }}
      onApply={(color) => {
        setOriginal(null);
        if (color !== value.toLowerCase()) onChange(color);
      }}
      onCancel={() => {
        if (original !== null) onChange(original);
        setOriginal(null);
      }}
    >
      <Button
        id={id}
        type="button"
        variant="outline"
        disabled={disabled}
        aria-label={`${label}: ${value}`}
        className="h-9 w-full justify-start gap-2 px-2"
      >
        <span
          className="size-5 shrink-0 rounded-[6px] border border-[var(--scry-border2)]"
          style={{ backgroundColor: value }}
        />
        <span className="font-mono text-xs uppercase">{value}</span>
      </Button>
    </ColorPickerPopover>
  );
}
