import { ArrowLeft, Disc3 } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import type { Translate } from "@/components/root/types";
import { useTranslate } from "@/lib/context/translate-context";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  type DiscMenu,
  type MenuButton,
  type MenuButtonResolution,
  type MenuDiscTitle,
  type MenuLink,
  type MenuNavState,
  type MenuPage,
  type MenuRectPercent,
  menuNavBack,
  menuNavOpen,
  menuNavReconcile,
  menuNavStart,
  menuPageById,
  menuRectPercent,
  resolveMenuButton,
} from "@/lib/utils/optical-menu";

/** A disc title as the panel names it to the operator. */
export type DiscMenuTitle = MenuDiscTitle & { label: string };

function describeMenuLink(link: MenuLink, t: Translate): string {
  switch (link.kind) {
    case "TOP_MENU":
      return t("optical.menu.opensTopMenu");
    case "FIRST_PLAY":
      return t("optical.menu.firstPlay");
    case "MENU":
      return link.titleSet
        ? t("optical.menu.opensTitleSetMenu", { number: link.titleSet })
        : t("optical.menu.opensDiscMenu");
  }
}

/** What a button leads to, in words, for its label and the result line. */
function describeResolution(
  resolution: MenuButtonResolution,
  labels: ReadonlyMap<string, string>,
  pages: readonly Pick<MenuPage, "id">[],
  t: Translate,
): string {
  if (resolution.titleIds.length > 0) {
    return t("optical.menu.playsTitles", {
      titles: resolution.titleIds
        .map((id) => {
          const label = labels.get(id) ?? "";
          const chapter = resolution.chapters[id];
          return label && chapter !== undefined
            ? t("optical.menu.titleChapter", { title: label, chapter })
            : label;
        })
        .filter(Boolean)
        .join(", "),
    });
  }
  if (resolution.pageIds.length > 0) {
    const index = pages.findIndex((page) => page.id === resolution.pageIds[0]);
    return t("optical.menu.opensPage", { number: index + 1 });
  }
  if (resolution.menus.length > 0) {
    return describeMenuLink(resolution.menus[0], t);
  }
  if (resolution.unresolved.length > 0) return t("optical.menu.unresolved");
  return t("optical.menu.noTarget");
}

type ChosenButton = { pageId: number; buttonId: number };

/** A button's picture: its own, or its place cut from a page composite. */
type ButtonPicture = { src: string; crop: MenuRectPercent | null };

function buttonPicture(
  own: string | null,
  composite: string | null,
  place: MenuRectPercent,
): ButtonPicture | null {
  if (own) return { src: own, crop: null };
  if (composite && place.width > 0 && place.height > 0) {
    return { src: composite, crop: place };
  }
  return null;
}

function ButtonPictureImage({
  picture,
  className,
}: {
  picture: ButtonPicture;
  className: string;
}) {
  const { crop } = picture;
  return (
    <img
      src={picture.src}
      alt=""
      draggable={false}
      className={cn(
        "absolute object-fill",
        !crop && "inset-0 h-full w-full",
        className,
      )}
      style={
        crop
          ? {
              width: `${(100 / crop.width) * 100}%`,
              height: `${(100 / crop.height) * 100}%`,
              left: `${(-crop.left / crop.width) * 100}%`,
              top: `${(-crop.top / crop.height) * 100}%`,
              maxWidth: "none",
            }
          : undefined
      }
    />
  );
}

/**
 * One menu page drawn at any width: its background with its buttons over it,
 * each a hot zone that shows its selected picture on hover and focus and its
 * activated picture while pressed. A button without a picture of its own for
 * a state shows its place in the page's composite for that state.
 */
export function DiscMenuPageView({
  page,
  idPrefix,
  chosenButtonId,
  describe,
  onChoose,
}: {
  page: MenuPage;
  idPrefix: string;
  chosenButtonId: number | null;
  describe: (button: MenuButton) => string;
  onChoose: (button: MenuButton) => void;
}) {
  const t = useTranslate();
  return (
    <div
      id={idPrefix}
      className="relative w-full overflow-hidden rounded-md border border-[var(--scry-border2)] bg-black"
      style={{ aspectRatio: `${page.width} / ${page.height}` }}
    >
      {(page.backgroundUrl ?? page.composites.normal) ? (
        <img
          src={page.backgroundUrl ?? page.composites.normal ?? undefined}
          alt=""
          className="absolute inset-0 h-full w-full object-fill"
          draggable={false}
        />
      ) : null}
      {page.buttons.map((button, index) => {
        const place = menuRectPercent(button.rect, page);
        const chosen = chosenButtonId === button.id;
        const normal = buttonPicture(
          button.imageUrl,
          page.backgroundUrl ? page.composites.normal : null,
          place,
        );
        const selected = buttonPicture(
          button.selectedImageUrl,
          page.composites.selected,
          place,
        );
        const activated = buttonPicture(
          button.activatedImageUrl,
          page.composites.activated,
          place,
        );
        return (
          <button
            key={button.id}
            id={selectorId(idPrefix, "button", index)}
            type="button"
            aria-pressed={chosen}
            aria-label={t("optical.menu.buttonLabel", {
              number: index + 1,
              action: describe(button),
            })}
            onClick={() => onChoose(button)}
            className={cn(
              "group absolute overflow-hidden rounded-sm outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-accent-ring)]",
              chosen && "ring-2 ring-[var(--scry-accent-ring)]",
            )}
            style={{
              left: `${place.left}%`,
              top: `${place.top}%`,
              width: `${place.width}%`,
              height: `${place.height}%`,
            }}
          >
            {normal ? (
              <ButtonPictureImage
                picture={normal}
                className={cn(
                  selected &&
                    "group-hover:opacity-0 group-focus-visible:opacity-0",
                  selected && chosen && "opacity-0",
                  activated && "group-active:opacity-0",
                )}
              />
            ) : null}
            {selected ? (
              <ButtonPictureImage
                picture={selected}
                className={cn(
                  "opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100",
                  chosen && "opacity-100",
                  activated && "group-active:opacity-0",
                )}
              />
            ) : null}
            {activated ? (
              <ButtonPictureImage
                picture={activated}
                className="opacity-0 group-active:opacity-100"
              />
            ) : null}
          </button>
        );
      })}
    </div>
  );
}

/** What the panel says when there is no menu page to draw. */
export function DiscMenuNotice({
  menu,
}: {
  menu: Pick<DiscMenu, "status"> | null;
}) {
  const t = useTranslate();
  if (menu === null) {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoadingMark className="h-4 w-4" />
        {t("optical.menu.pending")}
      </div>
    );
  }
  const key =
    menu.status === "JAVA"
      ? "optical.menu.java"
      : menu.status === "UNREADABLE"
        ? "optical.menu.unreadable"
        : "optical.menu.none";
  return (
    <div className="flex items-start gap-2 text-sm text-muted-foreground">
      <Disc3 className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
      <p>{t(key)}</p>
    </div>
  );
}

/**
 * The disc menu panel of the series mapping screen. `menu` is null while the
 * disc is still being read. Choosing a button reports what it leads to, so
 * the table can highlight the title it starts; a button that opens another
 * page moves the panel there, with Back to return.
 */
export function DiscMenuPanel({
  menu,
  titles,
  idPrefix = "optical-disc-menu",
  onChoose,
}: {
  menu: DiscMenu | null;
  titles: readonly DiscMenuTitle[];
  idPrefix?: string;
  onChoose?: (resolution: MenuButtonResolution, button: MenuButton) => void;
}) {
  const t = useTranslate();
  const pages = menu?.status === "AVAILABLE" ? menu.pages : null;
  const [nav, setNav] = useState<MenuNavState>(() =>
    menuNavStart({ pages: pages ?? [] }),
  );
  const [chosen, setChosen] = useState<ChosenButton | null>(null);

  useEffect(() => {
    setNav((current) => menuNavReconcile(current, { pages: pages ?? [] }));
  }, [pages]);

  const labels = useMemo(
    () => new Map(titles.map((title) => [title.id, title.label])),
    [titles],
  );

  if (pages === null || pages.length === 0) {
    return (
      <div id={idPrefix}>
        <DiscMenuNotice
          menu={menu && menu.status === "AVAILABLE" ? { status: "NONE" } : menu}
        />
      </div>
    );
  }

  const menuPages = { pages };
  const page = menuPageById(menuPages, nav.pageId) ?? pages[0];
  const pageIndex = pages.indexOf(page);
  const resolve = (button: MenuButton) =>
    resolveMenuButton(button, titles, pages);
  const chosenButton =
    chosen && chosen.pageId === page.id
      ? (page.buttons.find((button) => button.id === chosen.buttonId) ?? null)
      : null;
  const chosenResolution = chosenButton ? resolve(chosenButton) : null;

  const choose = (button: MenuButton) => {
    const resolution = resolve(button);
    onChoose?.(resolution, button);
    if (resolution.titleIds.length === 0 && resolution.pageIds.length > 0) {
      setNav((current) =>
        menuNavOpen(current, menuPages, resolution.pageIds[0]),
      );
      setChosen(null);
      return;
    }
    setChosen({ pageId: page.id, buttonId: button.id });
  };

  return (
    <div id={idPrefix} className="space-y-2 text-sm">
      <div className="flex items-center justify-between gap-2">
        <span className="text-xs text-muted-foreground">
          {t("optical.menu.page", {
            number: pageIndex + 1,
            count: pages.length,
          })}
        </span>
        {nav.history.length > 0 ? (
          <Button
            id={selectorId(idPrefix, "back")}
            type="button"
            variant="ghost"
            size="xs"
            onClick={() => {
              setNav(menuNavBack);
              setChosen(null);
            }}
          >
            <ArrowLeft aria-hidden="true" />
            {t("label.back")}
          </Button>
        ) : null}
      </div>
      <DiscMenuPageView
        page={page}
        idPrefix={selectorId(idPrefix, "page")}
        chosenButtonId={chosenButton?.id ?? null}
        describe={(button) =>
          describeResolution(resolve(button), labels, pages, t)
        }
        onChoose={choose}
      />
      {chosenResolution ? (
        <div
          id={selectorId(idPrefix, "chosen")}
          className="flex flex-wrap items-center gap-2"
          aria-live="polite"
        >
          <span>{describeResolution(chosenResolution, labels, pages, t)}</span>
          {chosenResolution.unresolved.length > 0 &&
          (chosenResolution.titleIds.length > 0 ||
            chosenResolution.pageIds.length > 0 ||
            chosenResolution.menus.length > 0) ? (
            <Badge tone="warning">{t("optical.menu.unresolvedFlag")}</Badge>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}
