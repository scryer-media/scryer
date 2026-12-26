import * as React from "react";
import { Check, type LucideIcon } from "lucide-react";

import { Choice } from "@/components/setup/tv/tv-kit";
import { useBackLayer } from "@/lib/hooks/use-back-layer";

import "./tv-title.css";

export type TvMenuItem = {
  key: string;
  name: string;
  icon: LucideIcon;
  /** Set on an item that turns something on and off; such an item stays open. */
  checked?: boolean;
  /** Shown, but pressing it does nothing for now. */
  busy?: boolean;
  onSelect: () => void;
};

const ITEMS = "button[data-tvf]";

/**
 * A short list over the screen. The remote stays inside it: up and down move,
 * OK chooses, and Back closes it and returns to what opened it.
 */
export function TvMenu({
  title,
  note,
  items,
  onClose,
}: {
  title: string;
  note?: string | null;
  items: readonly TvMenuItem[];
  onClose: () => void;
}) {
  const menu = React.useRef<HTMLDivElement | null>(null);
  const heading = React.useId();
  const close = React.useEffectEvent(onClose);
  useBackLayer(true, onClose, "menu");

  React.useEffect(() => {
    const opener = document.activeElement;
    menu.current
      ?.querySelector<HTMLElement>(ITEMS)
      ?.focus({ preventScroll: true });
    // The arrows are the stage's own, which `data-tvf-trap` keeps in here.
    const onKey = (event: KeyboardEvent) => {
      switch (event.key) {
        case "Enter":
          // The press that opened the menu may still be held down.
          if (event.repeat) event.preventDefault();
          return;
        case "Escape":
          event.preventDefault();
          event.stopPropagation();
          close();
          return;
        case "Tab":
          event.preventDefault();
          event.stopPropagation();
          return;
        default:
          return;
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => {
      window.removeEventListener("keydown", onKey, true);
      if (opener instanceof HTMLElement && opener.isConnected) {
        opener.focus({ preventScroll: true });
      }
    };
  }, []);

  return (
    <div className="tva-menu-over" onClick={onClose}>
      <div className="tva-menu" onClick={(event) => event.stopPropagation()}>
        <h2 id={heading} className="tva-menu-title">
          {title}
        </h2>
        {note ? <p className="tva-menu-note">{note}</p> : null}
        <div
          ref={menu}
          className="tva-menu-list"
          role="menu"
          data-tvf-trap=""
          data-tvf-scroll=""
          aria-labelledby={heading}
        >
          {items.map(({ key, name, icon: Icon, checked, busy, onSelect }) => (
            <Choice
              key={key}
              className="tva-focus tva-menu-item"
              role={checked === undefined ? "menuitem" : "menuitemcheckbox"}
              aria-checked={checked}
              unavailable={busy}
              onClick={() => {
                if (checked === undefined) onClose();
                onSelect();
              }}
            >
              <Icon size={30} aria-hidden="true" />
              <span className="tva-menu-name">{name}</span>
              {checked === undefined ? null : (
                <span
                  className={`tva-menu-check${checked ? " is-on" : ""}`}
                  aria-hidden="true"
                >
                  {checked ? <Check size={24} strokeWidth={3} /> : null}
                </span>
              )}
            </Choice>
          ))}
        </div>
      </div>
    </div>
  );
}
