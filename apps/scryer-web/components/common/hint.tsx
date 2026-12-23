import type { ComponentProps } from "react";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { useNoHover } from "@/lib/hooks/use-no-hover";
import { cn } from "@/lib/utils";

/**
 * Text or an icon with more to say about it: a tooltip under a mouse, a tap
 * where nothing can be hovered. Renders a plain span when there is no hint.
 * Never put one inside a link or button; it is a button itself on touch.
 */
export function Hint({
  hint,
  className,
  children,
  ...data
}: {
  hint?: string | null;
  className?: string;
  children: ComponentProps<"span">["children"];
  style?: ComponentProps<"span">["style"];
  "aria-label"?: string;
  [data: `data-${string}`]: string | undefined;
}) {
  const noHover = useNoHover();
  if (!hint || !noHover) {
    return (
      <span
        className={className}
        title={hint || undefined}
        // An icon alone is an image to a screen reader; text reads as itself.
        role={data["aria-label"] ? "img" : undefined}
        {...data}
      >
        {children}
      </span>
    );
  }
  return (
    <Popover>
      <PopoverTrigger asChild>
        <button
          type="button"
          className={cn("touch-target text-left", className)}
          {...data}
        >
          {children}
        </button>
      </PopoverTrigger>
      <PopoverContent className="w-auto max-w-[min(20rem,calc(100vw-1rem))] px-3 py-2 text-sm break-words">
        {hint}
      </PopoverContent>
    </Popover>
  );
}
