import * as React from "react";
import { createPortal } from "react-dom";
import {
  CheckIcon,
  ChevronRightIcon,
  EllipsisVertical,
  type LucideIcon,
} from "lucide-react";
import { DropdownMenu as MenuPrimitive } from "radix-ui";

import { IconButton } from "@/components/ui/icon-button";
import { useBackLayer } from "@/lib/hooks/use-back-layer";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  LONG_PRESS_MS,
  menuPointFor,
  movedPastSlop,
  pointOutside,
  wantsNativeMenu,
  type MenuAnchor,
  type MenuPoint,
} from "@/lib/utils/item-menu";

/**
 * One line of an item's menu. A screen describes its menu as data, so the
 * same list serves a right click, a held finger and a "more" button.
 */
export type ItemMenuEntry =
  | {
      kind: "action";
      id: string;
      label: string;
      /**
       * The icon this action's button carries on the same screen, passed as
       * that same component, so the menu and the button never disagree.
       */
      icon?: LucideIcon;
      tone?: "default" | "danger";
      disabled?: boolean;
      onSelect: () => void;
    }
  | {
      /** One value picked from a few, in a list beside the menu. */
      kind: "choice";
      id: string;
      label: string;
      icon?: LucideIcon;
      disabled?: boolean;
      /** The value held now: ticked in the list and named on the row. */
      current?: string;
      options: readonly { value: string; label: string; disabled?: boolean }[];
      onSelect: (value: string) => void;
    }
  | {
      /** Further entries in a list beside the menu. */
      kind: "group";
      id: string;
      label: string;
      icon?: LucideIcon;
      disabled?: boolean;
      entries: readonly ItemMenuEntry[];
    }
  | { kind: "separator" };

export interface ItemMenuRequest {
  anchor: MenuAnchor;
  /** What the menu is of, for a screen reader. */
  label: string;
  /** Shown at the menu's head: an item's name, or how many are selected. */
  heading?: string;
  entries: readonly ItemMenuEntry[];
  /** Takes focus back when the menu closes. */
  opener?: HTMLElement | null;
  /** Asked for from the keyboard, so the first entry takes focus. */
  byKeyboard?: boolean;
}

export interface ItemMenu {
  open: (request: ItemMenuRequest) => void;
  close: () => void;
  isOpen: boolean;
  /** Render once, anywhere in the screen that owns the menu. */
  element: React.ReactNode;
}

const SURFACE_CLASS = cn(
  "z-[100] min-w-[13.5rem] max-w-[min(20rem,calc(100vw-1rem))] overflow-x-hidden overflow-y-auto overscroll-contain rounded-[12px] border border-[var(--scry-border2)] bg-[var(--scry-bg)] p-1 text-[var(--scry-ink2)] outline-none",
  "shadow-[0_2px_6px_rgba(0,0,0,0.14),0_18px_42px_rgba(0,0,0,0.38)]",
  "data-[state=open]:animate-in data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:fade-in-0 data-[state=closed]:zoom-out-95 data-[state=open]:zoom-in-95",
  "no-hover:min-w-[15rem] no-hover:p-1.5",
);

const ROW_CLASS = cn(
  "group/row relative flex min-h-8 cursor-default select-none items-center gap-2.5 rounded-[8px] px-2.5 py-1.5 text-[13px] leading-5 outline-none",
  "data-[disabled]:pointer-events-none data-[disabled]:opacity-50",
  "no-hover:min-h-11 no-hover:gap-3 no-hover:px-3 no-hover:text-sm",
);

const ROW_TONE_CLASS = {
  default:
    "text-[var(--scry-ink2)] data-[highlighted]:bg-[var(--scry-hover)] data-[highlighted]:text-[var(--scry-ink)] data-[state=open]:bg-[var(--scry-hover)] data-[state=open]:text-[var(--scry-ink)]",
  danger:
    "text-[var(--scry-danger-text)] data-[highlighted]:bg-[var(--scry-danger-bg)]",
} as const;

const SEPARATOR_CLASS =
  "-mx-1 my-1 h-px bg-[var(--scry-border2)] no-hover:-mx-1.5";

function hasIcons(entries: readonly ItemMenuEntry[]): boolean {
  return entries.some(
    (entry) => entry.kind !== "separator" && entry.icon !== undefined,
  );
}

/** An entry's icon and wording; every row keeps the icon's place when any has one. */
function RowLabel({
  label,
  icon: Icon,
  icons,
  danger = false,
}: {
  label: string;
  icon?: LucideIcon;
  icons: boolean;
  danger?: boolean;
}) {
  return (
    <>
      {icons ? (
        <span
          aria-hidden="true"
          className={cn(
            "flex size-4 shrink-0 items-center justify-center",
            !danger &&
              "text-[var(--scry-faint)] group-data-[highlighted]/row:text-[var(--scry-ink2)] group-data-[state=open]/row:text-[var(--scry-ink2)]",
          )}
        >
          {Icon ? <Icon className="size-4" /> : null}
        </span>
      ) : null}
      <span className="min-w-0 truncate">{label}</span>
    </>
  );
}

function Entries({
  entries,
  onClose,
}: {
  entries: readonly ItemMenuEntry[];
  onClose: () => void;
}) {
  const icons = hasIcons(entries);
  return entries.map((entry, index) => {
    switch (entry.kind) {
      case "separator":
        return (
          <MenuPrimitive.Separator
            key={`separator-${index}`}
            className={SEPARATOR_CLASS}
          />
        );
      case "action": {
        const danger = entry.tone === "danger";
        return (
          <MenuPrimitive.Item
            key={entry.id}
            id={selectorId("item-menu-item", entry.id)}
            disabled={entry.disabled}
            onSelect={() => {
              onClose();
              entry.onSelect();
            }}
            className={cn(
              ROW_CLASS,
              ROW_TONE_CLASS[danger ? "danger" : "default"],
            )}
          >
            <RowLabel
              label={entry.label}
              icon={entry.icon}
              icons={icons}
              danger={danger}
            />
          </MenuPrimitive.Item>
        );
      }
      case "choice":
      case "group": {
        const held =
          entry.kind === "choice"
            ? entry.options.find((option) => option.value === entry.current)
                ?.label
            : undefined;
        return (
          <MenuPrimitive.Sub key={entry.id}>
            <MenuPrimitive.SubTrigger
              id={selectorId("item-menu-item", entry.id)}
              disabled={entry.disabled}
              className={cn(ROW_CLASS, ROW_TONE_CLASS.default)}
            >
              <RowLabel label={entry.label} icon={entry.icon} icons={icons} />
              <span className="ml-auto flex min-w-0 shrink-0 items-center gap-1.5 pl-4">
                {held === undefined ? null : (
                  <span className="max-w-24 truncate text-xs text-[var(--scry-faint)]">
                    {held}
                  </span>
                )}
                <ChevronRightIcon
                  aria-hidden="true"
                  className="size-3.5 shrink-0 text-[var(--scry-faint)]"
                />
              </span>
            </MenuPrimitive.SubTrigger>
            <MenuPrimitive.Portal>
              <MenuPrimitive.SubContent
                data-slot="dropdown-menu-content"
                sideOffset={-3}
                alignOffset={-5}
                collisionPadding={8}
                className={cn(
                  SURFACE_CLASS,
                  "max-h-[var(--radix-dropdown-menu-content-available-height)] min-w-[10.5rem] origin-[var(--radix-dropdown-menu-content-transform-origin)]",
                )}
              >
                {entry.kind === "group" ? (
                  <Entries entries={entry.entries} onClose={onClose} />
                ) : (
                  <MenuPrimitive.RadioGroup
                    value={entry.current}
                    onValueChange={(value) => {
                      onClose();
                      entry.onSelect(value);
                    }}
                  >
                    {entry.options.map((option) => (
                      <MenuPrimitive.RadioItem
                        key={option.value}
                        id={selectorId(
                          "item-menu-option",
                          entry.id,
                          option.value || "none",
                        )}
                        value={option.value}
                        disabled={option.disabled}
                        className={cn(ROW_CLASS, ROW_TONE_CLASS.default)}
                      >
                        <span
                          aria-hidden="true"
                          className="flex size-4 shrink-0 items-center justify-center"
                        >
                          <MenuPrimitive.ItemIndicator>
                            <CheckIcon className="size-4 text-[var(--scry-accent)]" />
                          </MenuPrimitive.ItemIndicator>
                        </span>
                        <span className="min-w-0 truncate">{option.label}</span>
                      </MenuPrimitive.RadioItem>
                    ))}
                  </MenuPrimitive.RadioGroup>
                )}
              </MenuPrimitive.SubContent>
            </MenuPrimitive.Portal>
          </MenuPrimitive.Sub>
        );
      }
    }
  });
}

function anchorStyle(anchor: MenuAnchor): React.CSSProperties {
  const box =
    anchor.kind === "point"
      ? { left: anchor.at.x, top: anchor.at.y, width: 0, height: 0 }
      : anchor.rect;
  return { position: "fixed", pointerEvents: "none", ...box };
}

/**
 * A screen's one menu. Any item on the screen opens it with its own entries,
 * so a long or virtualized list carries no menu per row.
 */
export function useItemMenu(): ItemMenu {
  const [request, setRequest] = React.useState<ItemMenuRequest | null>(null);
  const [isOpen, setIsOpen] = React.useState(false);
  // A new request while one is shown starts a fresh menu at the new place.
  const [generation, setGeneration] = React.useState(0);
  const contentRef = React.useRef<HTMLDivElement | null>(null);

  const open = React.useCallback((next: ItemMenuRequest) => {
    setRequest(next);
    setGeneration((value) => value + 1);
    setIsOpen(true);
  }, []);
  const close = React.useCallback(() => setIsOpen(false), []);

  // The menu is pinned to where it was asked for, so what is under it must
  // not move away while it is open.
  React.useEffect(() => {
    if (!isOpen) return;
    const onScroll = (event: Event) => {
      const target = event.target;
      if (target instanceof Node && target instanceof Element) {
        if (target.closest('[data-slot="dropdown-menu-content"]')) return;
      }
      setIsOpen(false);
    };
    const onLeave = () => setIsOpen(false);
    window.addEventListener("scroll", onScroll, true);
    window.addEventListener("resize", onLeave);
    window.addEventListener("blur", onLeave);
    return () => {
      window.removeEventListener("scroll", onScroll, true);
      window.removeEventListener("resize", onLeave);
      window.removeEventListener("blur", onLeave);
    };
  }, [isOpen]);

  useBackLayer(isOpen, () => setIsOpen(false), "menu");

  // Asked for from the keyboard, the menu starts on its first entry.
  const byKeyboard = request?.byKeyboard === true;
  React.useEffect(() => {
    if (!isOpen || !byKeyboard) return;
    const frame = window.requestAnimationFrame(() => {
      contentRef.current
        ?.querySelector<HTMLElement>('[role^="menuitem"]:not([data-disabled])')
        ?.focus();
    });
    return () => window.cancelAnimationFrame(frame);
  }, [isOpen, byKeyboard, generation]);

  const element =
    request === null
      ? null
      : createPortal(
          <MenuPrimitive.Root
            key={generation}
            open={isOpen}
            onOpenChange={setIsOpen}
            modal={false}
          >
            <MenuPrimitive.Trigger asChild>
              <span
                aria-hidden="true"
                tabIndex={-1}
                style={anchorStyle(request.anchor)}
              />
            </MenuPrimitive.Trigger>
            <MenuPrimitive.Portal>
              <MenuPrimitive.Content
                ref={contentRef}
                id="item-menu"
                data-slot="dropdown-menu-content"
                aria-label={request.label}
                side="bottom"
                align={request.anchor.kind === "point" ? "start" : "end"}
                sideOffset={request.anchor.kind === "point" ? 0 : 4}
                collisionPadding={8}
                onContextMenu={(event) => event.preventDefault()}
                onCloseAutoFocus={(event) => {
                  event.preventDefault();
                  // An entry that opened a dialog has moved focus already.
                  const active = document.activeElement;
                  if (active === null || active === document.body) {
                    request.opener?.focus({ preventScroll: true });
                  }
                }}
                className={cn(
                  SURFACE_CLASS,
                  "max-h-[var(--radix-dropdown-menu-content-available-height)] origin-[var(--radix-dropdown-menu-content-transform-origin)]",
                )}
              >
                {request.heading === undefined ? null : (
                  <>
                    <MenuPrimitive.Label className="truncate px-2.5 pt-1.5 pb-2 text-xs text-[var(--scry-muted)] no-hover:px-3 no-hover:text-[13px]">
                      {request.heading}
                    </MenuPrimitive.Label>
                    <div
                      aria-hidden="true"
                      className={cn(SEPARATOR_CLASS, "mt-0")}
                    />
                  </>
                )}
                <Entries entries={request.entries} onClose={close} />
              </MenuPrimitive.Content>
            </MenuPrimitive.Portal>
          </MenuPrimitive.Root>,
          document.body,
        );

  return { open, close, isOpen, element };
}

/** Where on an item its menu was asked for, and how. */
export interface ItemMenuAsk {
  anchor: MenuAnchor;
  /** The element the handlers are on. */
  opener: HTMLElement;
  /** The element under the pointer, for a list that finds its row from it. */
  target: HTMLElement;
  byKeyboard: boolean;
}

export interface ItemMenuGestureOptions {
  /**
   * The menu stands in for the browser's on links too. It must then offer
   * what the browser's did: open in a new tab, and copy the link.
   */
  overLinks?: boolean;
  /**
   * For handlers spread on a list: a selector for its items. Anywhere else
   * in the list (a header, an empty state) the gesture does nothing, so the
   * browser's menu and a long press there behave as they always did.
   */
  items?: string;
}

/**
 * Presses and right clicks an inner item already took. A list inside an
 * item with a menu of its own (files inside a season) keeps its own menu.
 */
const claimed = new WeakSet<Event>();

const EDITABLE = "input, textarea, select, [contenteditable]";

function selectionCovers(target: Node): boolean {
  const selection = window.getSelection();
  if (selection === null || selection.isCollapsed) return false;
  return selection.containsNode(target, true);
}

/**
 * The handlers that ask for an item's menu: a right click, the keyboard's
 * menu key, and a held finger. Spread them on the item, or on a list that
 * finds its row from the ask's target.
 *
 * The browser's own menu is left alone where it is the better one: with
 * shift held, in a text field, over selected text, and on a link.
 */
export function useItemMenuGesture(
  onAsk: (ask: ItemMenuAsk) => void,
  { overLinks = false, items }: ItemMenuGestureOptions = {},
) {
  const onItem = (target: HTMLElement, opener: HTMLElement) => {
    if (items === undefined) return true;
    const item = target.closest(items);
    return item !== null && opener.contains(item);
  };
  const press = React.useRef<{
    timer: number;
    start: MenuPoint;
    opened: boolean;
  } | null>(null);
  const lastPointer = React.useRef<string>("mouse");
  // A hold ends with the finger lifting, which must not also click the item.
  const swallowClick = React.useRef(false);

  const endPress = () => {
    if (press.current === null) return;
    window.clearTimeout(press.current.timer);
    press.current = null;
  };
  React.useEffect(
    () => () => {
      if (press.current !== null) window.clearTimeout(press.current.timer);
    },
    [],
  );

  const native = (
    target: HTMLElement,
    opener: HTMLElement,
    shiftKey: boolean,
  ) => {
    const link = target.closest("a[href]");
    return wantsNativeMenu({
      shiftKey,
      onEditable: target.closest(EDITABLE) !== null,
      onLink: !overLinks && link !== null && opener.contains(link),
      onSelectedText: selectionCovers(target),
    });
  };

  return {
    onPointerDownCapture: (event: React.PointerEvent<HTMLElement>) => {
      lastPointer.current = event.pointerType;
      swallowClick.current = false;
    },
    onKeyDownCapture: () => {
      // The menu key and shift+F10 arrive as a right click with no pointer.
      lastPointer.current = "keyboard";
    },
    onPointerDown: (event: React.PointerEvent<HTMLElement>) => {
      endPress();
      if (event.pointerType === "mouse") return;
      const opener = event.currentTarget;
      const target = event.target as HTMLElement;
      if (claimed.has(event.nativeEvent)) return;
      if (!onItem(target, opener) || native(target, opener, false)) return;
      claimed.add(event.nativeEvent);
      const start = { x: event.clientX, y: event.clientY };
      const timer = window.setTimeout(() => {
        if (press.current === null) return;
        press.current.opened = true;
        swallowClick.current = true;
        onAsk({
          anchor: { kind: "point", at: start },
          opener,
          target,
          byKeyboard: false,
        });
      }, LONG_PRESS_MS);
      press.current = { timer, start, opened: false };
    },
    onPointerMove: (event: React.PointerEvent<HTMLElement>) => {
      const held = press.current;
      if (held === null || held.opened) return;
      if (movedPastSlop(held.start, { x: event.clientX, y: event.clientY })) {
        endPress();
      }
    },
    onPointerUp: endPress,
    onPointerCancel: endPress,
    onClickCapture: (event: React.MouseEvent<HTMLElement>) => {
      if (!swallowClick.current) return;
      swallowClick.current = false;
      event.preventDefault();
      event.stopPropagation();
    },
    onContextMenu: (event: React.MouseEvent<HTMLElement>) => {
      const opener = event.currentTarget;
      const target = event.target as HTMLElement;
      if (claimed.has(event.nativeEvent)) return;
      if (!onItem(target, opener)) return;
      claimed.add(event.nativeEvent);
      if (
        lastPointer.current !== "mouse" &&
        lastPointer.current !== "keyboard" &&
        press.current !== null
      ) {
        // A phone reports its own hold as a right click; ours has it.
        event.preventDefault();
        return;
      }
      if (native(target, opener, event.shiftKey)) return;
      event.preventDefault();
      const point = { x: event.clientX, y: event.clientY };
      const box = (
        target === opener || opener.contains(target) ? target : opener
      ).getBoundingClientRect();
      const byKeyboard =
        lastPointer.current === "keyboard" ||
        pointOutside(point, opener.getBoundingClientRect());
      onAsk({
        anchor: {
          kind: "point",
          at: byKeyboard ? menuPointFor(point, box) : point,
        },
        opener,
        target,
        byKeyboard,
      });
    },
  };
}

/** Put on an item with a hold gesture, so a phone shows no callout over it. */
export const ITEM_MENU_HOLD_CLASS =
  "[-webkit-touch-callout:none] no-hover:select-none";

/**
 * The visible way into an item's menu, for people who do not right click:
 * the same entries, hanging from a "more" button.
 */
export function ItemMenuButton({
  menu,
  label,
  request,
  className,
  ...props
}: Omit<
  React.ComponentProps<typeof IconButton>,
  "label" | "onClick" | "children"
> & {
  menu: Pick<ItemMenu, "open">;
  /** Names the button, such as "Actions for Dune". */
  label: string;
  /** The menu's contents, read when the button is pressed. */
  request: () => Pick<ItemMenuRequest, "heading" | "entries">;
}) {
  return (
    <IconButton
      label={label}
      aria-haspopup="menu"
      className={className}
      onClick={(event) => {
        const opener = event.currentTarget;
        const box = opener.getBoundingClientRect();
        menu.open({
          ...request(),
          label,
          opener,
          byKeyboard: event.detail === 0,
          anchor: {
            kind: "rect",
            rect: {
              left: box.left,
              top: box.top,
              width: box.width,
              height: box.height,
            },
          },
        });
      }}
      {...props}
    >
      <EllipsisVertical className="size-4" />
    </IconButton>
  );
}
