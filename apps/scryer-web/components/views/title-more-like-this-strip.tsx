import * as React from "react";
import { Plus, Send, Sparkles, type LucideIcon } from "lucide-react";

import { HorizontalRail } from "@/components/common/horizontal-scroll-fade";
import {
  TitleWorkspaceSectionCard,
  TitleWorkspaceSectionHeader,
} from "@/components/views/media-content/title-workspace-primitives";
import { TitleCard } from "@/components/title-card";
import {
  ITEM_MENU_HOLD_CLASS,
  ItemMenuButton,
  useItemMenu,
  useItemMenuGesture,
  type ItemMenuEntry,
} from "@/components/ui/item-menu";
import { useTranslate } from "@/lib/context/translate-context";
import type { CatalogDiscoveryItem } from "@/lib/types/discovery";
import { discoveryItemDisplayTitle } from "@/lib/utils/discovery-display";
import { cn } from "@/lib/utils";
import { selectPosterVariantUrl } from "@/lib/utils/poster-images";

export type TitleMoreLikeThisStripActions = {
  canAddItem?: (item: CatalogDiscoveryItem) => boolean;
  canRequestItem?: (item: CatalogDiscoveryItem) => boolean;
  onOpenResolved?: (item: CatalogDiscoveryItem) => void;
  /**
   * Opens any card's details, owned or not. When given, clicking a card opens
   * it and its add or request action keeps its own button.
   */
  onOpenItem?: (item: CatalogDiscoveryItem) => void;
  onAction?: (item: CatalogDiscoveryItem) => void;
};

type Props = TitleMoreLikeThisStripActions & {
  items: CatalogDiscoveryItem[];
  fallbackYearLabel: string;
  /** The strip's heading; "More like this" when omitted. */
  title?: string;
  icon?: LucideIcon;
};

/** The menu is a card's; the space around the cards keeps the browser's. */
const STRIP_MENU_ITEMS = { items: "[data-more-like-this-id]" };

export function TitleMoreLikeThisStrip({
  items,
  fallbackYearLabel,
  title,
  icon = Sparkles,
  canAddItem,
  canRequestItem,
  onOpenResolved,
  onOpenItem,
  onAction,
}: Props) {
  const t = useTranslate();
  const itemMenu = useItemMenu();
  const openItemMenu = itemMenu.open;
  const itemsById = React.useMemo(
    () => new Map(items.map((item) => [item.id, item])),
    [items],
  );

  const itemActions = (item: CatalogDiscoveryItem) => {
    const addable = !item.ownedInInput && (canAddItem?.(item) ?? false);
    const requestable =
      !item.ownedInInput && !addable && (canRequestItem?.(item) ?? false);
    return {
      addable,
      requestable,
      onAct: addable || requestable ? () => onAction?.(item) : undefined,
      onOpen: onOpenItem
        ? () => onOpenItem(item)
        : item.resolvedTitleId && onOpenResolved
          ? () => onOpenResolved(item)
          : undefined,
    };
  };
  // A card that can be added or requested does that when clicked; any other
  // card opens its title.
  const menuContentsFor = (item: CatalogDiscoveryItem) => {
    const { addable, onAct, onOpen } = itemActions(item);
    const entries: ItemMenuEntry[] = [];
    if (onAct) {
      entries.push({
        kind: "action",
        id: addable ? "add" : "request",
        label: t(addable ? "discovery.add" : "discovery.request"),
        icon: addable ? Plus : Send,
        onSelect: onAct,
      });
    }
    if (onOpen && (!onAct || onOpenItem)) {
      entries.push({
        kind: "action",
        id: "open",
        label: t("title.menuOpen"),
        onSelect: onOpen,
      });
    }
    return { heading: discoveryItemDisplayTitle(item), entries };
  };
  const menuGesture = useItemMenuGesture((ask) => {
    const element = ask.target.closest("[data-more-like-this-id]");
    const id = element?.getAttribute("data-more-like-this-id");
    const item = id ? itemsById.get(id) : undefined;
    if (!element || !item) return;
    openItemMenu({
      ...menuContentsFor(item),
      label: t("title.menuActionsFor", {
        name: discoveryItemDisplayTitle(item),
      }),
      anchor: ask.anchor,
      byKeyboard: ask.byKeyboard,
      opener: element.querySelector("button"),
    });
  }, STRIP_MENU_ITEMS);

  if (items.length === 0) {
    return null;
  }

  return (
    <TitleWorkspaceSectionCard className="rounded-[14px] bg-[var(--scry-surf)]">
      <TitleWorkspaceSectionHeader
        icon={icon}
        title={title ?? t("title.contextMoreLikeThis")}
      />
      {itemMenu.element}
      <div {...menuGesture}>
        <HorizontalRail className="flex gap-[11px] overflow-x-auto pb-1">
          {items.map((item) => {
            const year =
              typeof item.year === "number" && Number.isFinite(item.year)
                ? String(item.year)
                : fallbackYearLabel;
            const { addable, requestable, onAct, onOpen } = itemActions(item);
            const hasMenu = onAct !== undefined || onOpen !== undefined;
            return (
              <div
                key={item.id}
                data-more-like-this-id={hasMenu ? item.id : undefined}
                className={cn("w-28 shrink-0", hasMenu && ITEM_MENU_HOLD_CLASS)}
              >
                <TitleCard
                  title={discoveryItemDisplayTitle(item)}
                  year={year}
                  posterUrl={selectPosterVariantUrl(item.posterUrl, "w250")}
                  isAdult={item.isAdult}
                  addable={addable}
                  requestable={requestable}
                  onAdd={addable ? onAct : undefined}
                  onRequest={requestable ? onAct : undefined}
                  onOpen={onOpen}
                  openOnClick={onOpenItem !== undefined}
                  menuControl={
                    onAct ? (
                      <ItemMenuButton
                        menu={{ open: openItemMenu }}
                        label={t("title.menuActionsFor", {
                          name: discoveryItemDisplayTitle(item),
                        })}
                        request={() => menuContentsFor(item)}
                        className="h-7 w-7 bg-[var(--scry-bg)] no-hover:h-9 no-hover:w-9"
                      />
                    ) : null
                  }
                  compact
                />
              </div>
            );
          })}
        </HorizontalRail>
      </div>
    </TitleWorkspaceSectionCard>
  );
}
