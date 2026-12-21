import * as React from "react";
import { Input } from "@/components/ui/input";
import { cn } from "@/lib/utils";

/** A run of template text: a token the template knows, or anything else. */
export type TemplateTextSegment = {
  text: string;
  isToken: boolean;
};

export type TemplateTokenSuggestion = {
  key: string;
  /** The suggestion as it reads in the template, e.g. `{title}`. */
  code: string;
  label: string;
  /** What choosing it writes over `start` to `end` of the value. */
  insert: {
    text: string;
    start: number;
    end: number;
    /** What is selected afterwards; the end of the inserted text if absent. */
    selectionStart?: number;
    selectionEnd?: number;
  };
};

export type TemplateTokenSuggestions = {
  /** Names what is being completed; Escape hides the list until it changes. */
  key: string;
  items: TemplateTokenSuggestion[];
};

/** Sets a controlled input's value as if it had been typed, and its selection. */
export function updateInputValue(
  input: HTMLInputElement,
  nextValue: string,
  selectionStart: number,
  selectionEnd = selectionStart,
) {
  const nativeInputValueSetter = Object.getOwnPropertyDescriptor(
    HTMLInputElement.prototype,
    "value",
  )?.set;
  if (!nativeInputValueSetter) {
    return;
  }
  nativeInputValueSetter.call(input, nextValue);
  input.dispatchEvent(new Event("input", { bubbles: true }));
  requestAnimationFrame(() => {
    input.setSelectionRange(selectionStart, selectionEnd);
    input.focus();
  });
}

type TemplateTokenInputProps = Omit<
  React.ComponentProps<typeof Input>,
  "ref" | "value"
> & {
  inputRef?: React.RefObject<HTMLInputElement | null>;
  value: string;
  /** Splits the value for highlighting; the parts join back to the value. */
  getSegments: (value: string) => TemplateTextSegment[];
  /** What can complete the token the cursor is in, or null outside one. */
  getSuggestions: (
    value: string,
    cursor: number,
  ) => TemplateTokenSuggestions | null;
};

/**
 * A one-line template field: known tokens are highlighted, and typing one
 * lists the tokens that complete it. Arrow keys move through the list, Enter
 * or Tab takes a suggestion, and Escape hides them.
 */
export function TemplateTokenInput({
  inputRef,
  value,
  getSegments,
  getSuggestions,
  className,
  onBlur,
  onChange,
  onClick,
  onFocus,
  onKeyDown,
  onScroll,
  onSelect,
  ...props
}: TemplateTokenInputProps) {
  const ownRef = React.useRef<HTMLInputElement>(null);
  const ref = inputRef ?? ownRef;
  const listId = React.useId();
  const [scrollLeft, setScrollLeft] = React.useState(0);
  const [isFocused, setIsFocused] = React.useState(false);
  const [cursor, setCursor] = React.useState(0);
  const [dismissedKey, setDismissedKey] = React.useState<string | null>(null);
  const [highlighted, setHighlighted] = React.useState({ key: "", index: 0 });

  const syncCursor = () => {
    const input = ref.current;
    if (input) setCursor(input.selectionStart ?? input.value.length);
  };

  const found = isFocused ? getSuggestions(value, cursor) : null;
  const isOpen =
    found !== null && found.items.length > 0 && found.key !== dismissedKey;
  const suggestions = isOpen ? found.items : [];
  const listKey = isOpen ? found.key : "";
  const highlightedIndex =
    highlighted.key === listKey && highlighted.index < suggestions.length
      ? highlighted.index
      : 0;
  // Escape hides one list; leaving the token forgets that.
  if (dismissedKey !== null && found?.key !== dismissedKey) {
    setDismissedKey(null);
  }

  const apply = (suggestion: TemplateTokenSuggestion) => {
    const input = ref.current;
    if (!input) return;
    const { text, start, end, selectionStart, selectionEnd } =
      suggestion.insert;
    const from = selectionStart ?? start + text.length;
    updateInputValue(
      input,
      value.slice(0, start) + text + value.slice(end),
      from,
      selectionEnd ?? from,
    );
  };

  const handleSuggestionKey = (key: string): boolean => {
    const count = suggestions.length;
    if (count === 0) return false;
    switch (key) {
      case "ArrowDown":
        setHighlighted({ key: listKey, index: (highlightedIndex + 1) % count });
        return true;
      case "ArrowUp":
        setHighlighted({
          key: listKey,
          index: (highlightedIndex - 1 + count) % count,
        });
        return true;
      case "Enter":
      case "Tab":
        apply(suggestions[highlightedIndex]);
        return true;
      case "Escape":
        setDismissedKey(listKey);
        return true;
      default:
        return false;
    }
  };

  const showOverlay = value.length > 0;
  return (
    <div className="relative">
      {showOverlay ? (
        <div
          aria-hidden="true"
          className={cn(
            "pointer-events-none absolute inset-0 z-10 flex items-center overflow-hidden rounded-md px-3 py-1 text-base md:text-sm",
            props.disabled && "opacity-50",
          )}
        >
          <div
            className="min-w-full whitespace-pre"
            style={{ transform: `translateX(-${scrollLeft}px)` }}
          >
            {getSegments(value).map((segment, index) => (
              <span
                key={`${index}-${segment.text}`}
                className={
                  segment.isToken
                    ? "text-[var(--scry-accent-text)]"
                    : "text-foreground"
                }
              >
                {segment.text}
              </span>
            ))}
          </div>
        </div>
      ) : null}
      <Input
        {...props}
        ref={ref}
        value={value}
        role="combobox"
        aria-autocomplete="list"
        aria-expanded={isOpen}
        aria-controls={isOpen ? listId : undefined}
        aria-activedescendant={
          isOpen ? `${listId}-${highlightedIndex}` : undefined
        }
        className={cn(
          showOverlay &&
            "text-transparent caret-foreground selection:text-transparent",
          className,
        )}
        onScroll={(event) => {
          setScrollLeft(event.currentTarget.scrollLeft);
          onScroll?.(event);
        }}
        onChange={(event) => {
          onChange?.(event);
          requestAnimationFrame(syncCursor);
        }}
        onFocus={(event) => {
          setIsFocused(true);
          syncCursor();
          onFocus?.(event);
        }}
        onBlur={(event) => {
          setIsFocused(false);
          onBlur?.(event);
        }}
        onClick={(event) => {
          syncCursor();
          onClick?.(event);
        }}
        onSelect={(event) => {
          syncCursor();
          onSelect?.(event);
        }}
        onKeyDown={(event) => {
          if (handleSuggestionKey(event.key)) {
            event.preventDefault();
            return;
          }
          onKeyDown?.(event);
        }}
      />
      {isOpen ? (
        <div className="absolute left-0 right-0 top-[calc(100%+0.375rem)] z-20 rounded-md border border-border/80 bg-popover shadow-lg">
          <div
            id={listId}
            role="listbox"
            className="max-h-56 overflow-auto p-1"
          >
            {suggestions.map((item, index) => {
              const isActive = index === highlightedIndex;
              return (
                <button
                  key={item.key}
                  id={`${listId}-${index}`}
                  // The list scrolls with the arrow keys.
                  ref={isActive ? scrollIntoList : undefined}
                  type="button"
                  role="option"
                  aria-selected={isActive}
                  tabIndex={-1}
                  className={cn(
                    "flex w-full items-center justify-between gap-3 rounded-sm px-2 py-1.5 text-left text-sm transition-colors",
                    isActive
                      ? "bg-accent text-accent-foreground"
                      : "text-popover-foreground hover:bg-accent/70",
                  )}
                  onMouseDown={(event) => {
                    event.preventDefault();
                    apply(item);
                  }}
                >
                  <code className="font-[family-name:var(--font-code)] text-[var(--scry-accent-text)]">
                    {item.code}
                  </code>
                  <span className="min-w-0 flex-1 truncate text-xs text-muted-foreground">
                    {item.label}
                  </span>
                </button>
              );
            })}
          </div>
        </div>
      ) : null}
    </div>
  );
}

/** Scrolls the list, and only the list, so the option shows. */
function scrollIntoList(option: HTMLElement | null) {
  const list = option?.parentElement;
  if (!option || !list) return;
  const top = option.offsetTop;
  const bottom = top + option.offsetHeight;
  if (top < list.scrollTop) list.scrollTop = top;
  else if (bottom > list.scrollTop + list.clientHeight) {
    list.scrollTop = bottom - list.clientHeight;
  }
}
