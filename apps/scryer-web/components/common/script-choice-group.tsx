import type * as React from "react";
import * as ToggleGroupPrimitive from "@radix-ui/react-toggle-group";

import { InfoHelp } from "@/components/common/info-help";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { cn } from "@/lib/utils";

export type ScriptChoiceOption = {
  value: string;
  label: string;
  /** A mark shown ahead of the label, such as a language logo. */
  icon?: React.ReactNode;
  /** The value exposed on the option element when it differs from `value`. */
  dataValue?: string;
  /** The element id of the option, when a page or test addresses it directly. */
  id?: string;
};

/**
 * A segmented single choice. Each option carries its value in `data-value`
 * and its selection in `aria-checked`, so the current choice is readable
 * without opening a menu.
 */
export function ScriptChoiceGroup({
  id,
  label,
  labelHidden,
  help,
  value,
  options,
  onValueChange,
  disabled,
  className,
}: {
  id: string;
  label: string;
  /** Keeps the label for assistive technology only, when a heading already names the group. */
  labelHidden?: boolean;
  /** Explains the choice from an info icon beside the label. */
  help?: string;
  value: string;
  options: readonly ScriptChoiceOption[];
  onValueChange: (value: string) => void;
  disabled?: boolean;
  className?: string;
}) {
  const labelId = `${id}-label`;
  return (
    <div className={cn("min-w-0 space-y-1.5", className)}>
      {labelHidden ? (
        <Label id={labelId} className="sr-only">
          {label}
        </Label>
      ) : (
        // A fixed height keeps neighbouring groups level whether or not one has help.
        <div className="flex h-5 items-center gap-1.5">
          <Label id={labelId} className="block">
            {label}
          </Label>
          {help ? <InfoHelp text={help} ariaLabel={label} /> : null}
        </div>
      )}
      <ToggleGroupPrimitive.Root
        id={id}
        type="single"
        aria-labelledby={labelId}
        // Wraps instead of overflowing when the options outgrow a narrow form.
        // On touch, wrapped lines stand apart so their tap areas do not meet.
        className="inline-flex max-w-full flex-wrap pointer-coarse:gap-y-3 rounded-md border border-border p-1"
        value={value}
        disabled={disabled}
        onValueChange={(next) => {
          // A single toggle group clears its value when the active item is
          // clicked again; a choice always keeps one option selected.
          if (next) onValueChange(next);
        }}
      >
        {options.map((option) => (
          <ToggleGroupPrimitive.Item
            key={option.value}
            id={option.id}
            value={option.value}
            data-value={option.dataValue ?? option.value}
            asChild
          >
            <Button
              type="button"
              size="sm"
              variant={option.value === value ? "default" : "ghost"}
              // The button's own tighter icon padding only sees inline SVGs,
              // and these marks are images and text.
              className={option.icon ? "px-2.5" : undefined}
            >
              {option.icon}
              {option.label}
            </Button>
          </ToggleGroupPrimitive.Item>
        ))}
      </ToggleGroupPrimitive.Root>
    </div>
  );
}
