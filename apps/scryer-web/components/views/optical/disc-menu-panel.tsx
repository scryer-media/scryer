import {
  ArrowDown,
  ArrowLeft,
  ArrowRight,
  ArrowUp,
  CornerDownLeft,
  Disc3,
  type LucideIcon,
} from "lucide-react";
import { type ReactNode, useEffect, useMemo, useState } from "react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import type { Translate } from "@/components/root/types";
import { useTranslate } from "@/lib/context/translate-context";
import { useOpticalFileUrl } from "@/lib/hooks/use-optical-file-url";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { formatLanguage } from "@/lib/utils/media-info-format";
import { discTitleName, parseDiscTitleId } from "@/lib/utils/optical-pieces";
import { opticalFileGone } from "@/lib/utils/optical-previews";
import {
  type DiscMenu,
  type DiscMenuStop,
  type JavaMenuItem,
  MENU_TIMED_OUT,
  type MenuButton,
  type MenuButtonChoice,
  type MenuButtonPlace,
  type MenuNavState,
  type MenuPage,
  type MenuRect,
  type MenuRectPercent,
  type RemoteKey,
  choicePages,
  javaMenuItems,
  javaMenuKey,
  keySteps,
  menuButtonChoice,
  menuChoiceActive,
  menuNavBack,
  menuNavOpen,
  menuNavReconcile,
  menuNavStart,
  menuPageByNumber,
  menuPicture,
  menuRectPercent,
  menuWaitKey,
} from "@/lib/utils/optical-menu";

/** A disc title the form offers, as the panel names it to the operator. */
export type DiscMenuTitle = { id: string; label: string };

/**
 * A choice the panel acts on: a title the form offers, or a page. With
 * `reachesUnlisted`, a title the form does not list yet is still chosen,
 * so the form can list it.
 */
function effectiveChoice(
  choice: MenuButtonChoice,
  offered: ReadonlySet<string>,
  reachesUnlisted: boolean,
): MenuButtonChoice | { kind: "NOT_OFFERED" } {
  if (
    choice.kind === "TITLE" &&
    !reachesUnlisted &&
    !offered.has(choice.titleId)
  ) {
    return { kind: "NOT_OFFERED" };
  }
  return choice;
}

/** What a button would select, in words, for its tooltip and label. */
function describeChoice(
  choice: MenuButtonChoice | { kind: "NOT_OFFERED" },
  labels: ReadonlyMap<string, string>,
  pages: readonly Pick<MenuPage, "number">[],
  t: Translate,
): string {
  switch (choice.kind) {
    case "TITLE": {
      const title =
        labels.get(choice.titleId) ?? discTitleName(choice.titleId, t);
      // A run of chapters is named by its title's own chapter numbers.
      const run = parseDiscTitleId(choice.titleId);
      const before = run.kind === "CHAPTERS" ? run.first - 1 : 0;
      return choice.chapter !== null
        ? t("optical.menu.selectsTitleChapter", {
            title,
            chapter: before + choice.chapter,
          })
        : t("optical.menu.selectsTitle", { title });
    }
    case "PLAY_ALL": {
      // A disc's play-all is most often one title that plays the others.
      const only = choice.titleIds.length === 1 ? choice.titleIds[0] : null;
      return only !== null
        ? t("optical.menu.playAllAs", {
            title: labels.get(only) ?? discTitleName(only, t),
          })
        : t("optical.menu.playAll", { count: choice.titleIds.length });
    }
    case "PAGE": {
      const index = pages.findIndex((page) => page.number === choice.page);
      return t("optical.menu.opensPage", { number: index + 1 });
    }
    case "NOT_OFFERED":
      return t("optical.menu.titleNotOffered");
    case "NONE":
      return t("optical.menu.selectsNothing");
  }
}

/** The picture of a state: the button's own, or its place in the page's composite. */
type ButtonPicture = { path: string; crop: MenuRectPercent | null };

function buttonPicture(
  button: MenuButton,
  page: MenuPage,
  state: "NORMAL" | "SELECTED",
  place: MenuRectPercent,
): ButtonPicture | null {
  const own = menuPicture(button.pictures, state);
  if (own) return { path: own.url, crop: null };
  const composite = menuPicture(page.composites, state);
  if (composite && place.width > 0 && place.height > 0) {
    return { path: composite.url, crop: place };
  }
  return null;
}

function MenuImage({
  path,
  crop,
  className,
  onGone,
  onUndrawable,
}: {
  path: string;
  crop: MenuRectPercent | null;
  className?: string;
  /** The route says the file is no longer kept. */
  onGone?: () => void;
  /** The file came, but the browser cannot draw it. */
  onUndrawable?: () => void;
}) {
  const file = useOpticalFileUrl(path);
  const [undrawable, setUndrawable] = useState<string | null>(null);
  const gone = file.state === "failed" && opticalFileGone(file.reason);
  useEffect(() => {
    if (gone) onGone?.();
  }, [gone, onGone]);
  if (file.state !== "ready" || file.url === undrawable) return null;
  return (
    <img
      src={file.url}
      alt=""
      draggable={false}
      onError={() => {
        setUndrawable(file.url);
        onUndrawable?.();
      }}
      className={cn(
        "pointer-events-none absolute object-fill",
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
 * What shows a button beside its title: its own picture, or, when that has no
 * words on it, the part of the page's background they were painted into; null
 * while there is neither.
 */
function thumbnailPicture(
  { page, button }: MenuButtonPlace,
  backgroundPath: (page: MenuPage) => string | null,
): (ButtonPicture & { rect: MenuRect }) | null {
  const rect = button.backgroundArea ?? button.rect;
  if (rect.width <= 0 || rect.height <= 0) return null;
  const place = menuRectPercent(rect, page);
  if (button.backgroundArea) {
    const path = backgroundPath(page);
    return path ? { path, crop: place, rect } : null;
  }
  const picture = buttonPicture(button, page, "NORMAL", place);
  return picture ? { ...picture, rect } : null;
}

/** Whether there is a picture of a button to show beside its title. */
export function hasMenuButtonThumbnail(
  place: MenuButtonPlace,
  backgroundPath: (page: MenuPage) => string | null,
) {
  return thumbnailPicture(place, backgroundPath) !== null;
}

/**
 * The picture of the menu button that leads to a title, as small as a table
 * row; nothing while the page's background it is a part of is not made yet.
 */
export function MenuButtonThumbnail({
  id,
  place,
  label,
  backgroundPath,
  onBackgroundGone,
}: {
  id: string;
  place: MenuButtonPlace;
  /** What the picture shows, for assistive technology. */
  label: string;
  /** A page's background still, once its preview is ready. */
  backgroundPath: (page: MenuPage) => string | null;
  /** The background still is no longer kept. */
  onBackgroundGone?: (page: MenuPage) => void;
}) {
  const picture = thumbnailPicture(place, backgroundPath);
  if (!picture) return null;
  const { rect } = picture;
  return (
    <div
      id={id}
      role="img"
      aria-label={label}
      className="relative max-w-full overflow-hidden rounded-[2px] bg-black/80"
      style={{
        aspectRatio: `${rect.width} / ${rect.height}`,
        width: `${(2 * rect.width) / rect.height}rem`,
      }}
    >
      <MenuImage
        path={picture.path}
        crop={picture.crop}
        onGone={
          place.button.backgroundArea && onBackgroundGone
            ? () => onBackgroundGone(place.page)
            : undefined
        }
      />
    </div>
  );
}

/** Each key's name, and the sign that stands for it where it has one. */
const REMOTE_KEYS: Record<
  RemoteKey,
  { name: string; sign: LucideIcon | null }
> = {
  UP: { name: "optical.menu.key.up", sign: ArrowUp },
  DOWN: { name: "optical.menu.key.down", sign: ArrowDown },
  LEFT: { name: "optical.menu.key.left", sign: ArrowLeft },
  RIGHT: { name: "optical.menu.key.right", sign: ArrowRight },
  ENTER: { name: "optical.menu.key.enter", sign: CornerDownLeft },
  POPUP: { name: "optical.menu.key.popup", sign: null },
  TOP_MENU: { name: "optical.menu.key.topMenu", sign: null },
};

/**
 * The item of a disc's Java menu that plays a title: its picture as the menu
 * highlights it, or its text where it has none, and the keys that reach it.
 */
export function JavaMenuItemAid({
  id,
  item,
  label,
}: {
  id: string;
  item: JavaMenuItem;
  /** What the picture shows, for assistive technology. */
  label: string;
}) {
  const t = useTranslate();
  const steps = keySteps(item.keys);
  const names = steps
    .map(({ key, times }) => {
      const name = t(REMOTE_KEYS[key].name);
      return times > 1 ? `${name} ×${times}` : name;
    })
    .join(", ");
  const picture = item.picture;
  return (
    <span
      id={id}
      className="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1"
    >
      {picture ? (
        <span
          id={selectorId(id, "picture")}
          role="img"
          aria-label={label}
          className="relative block max-w-full overflow-hidden rounded-[2px] bg-black/80"
          style={{
            aspectRatio: `${picture.rect.width} / ${picture.rect.height}`,
            width: `${(2 * picture.rect.width) / picture.rect.height}rem`,
          }}
        >
          <MenuImage path={picture.url} crop={null} />
        </span>
      ) : item.texts.length > 0 ? (
        <span className="min-w-0 truncate text-sm">{item.texts.join(" ")}</span>
      ) : null}
      {steps.length > 0 ? (
        <span
          id={selectorId(id, "keys")}
          role="img"
          aria-label={t("optical.menu.keyPath", { keys: names })}
          title={t("optical.menu.keyPath", { keys: names })}
          className="flex flex-wrap items-center gap-1"
        >
          {steps.map(({ key, times }, index) => {
            const { name, sign: Sign } = REMOTE_KEYS[key];
            return (
              <Badge key={index} className="px-1.5 tabular-nums">
                {Sign ? <Sign aria-hidden="true" /> : t(name)}
                {times > 1 ? `×${times}` : null}
              </Badge>
            );
          })}
        </span>
      ) : null}
    </span>
  );
}

/**
 * One menu page at any width: the frame it is drawn over, when there is
 * one, with its buttons over it. A button shows its selected look on hover
 * and focus, and while what it selects is selected in the form; its hot zone
 * is outlined on hover, because the disc may draw a button's text into the
 * video and leave its own picture empty. A button that selects nothing is
 * drawn but inert, with a tooltip that says so.
 */
export function DiscMenuPageView({
  page,
  backgroundPath: backgroundFile,
  onBackgroundGone,
  idPrefix,
  choices,
  describe,
  active,
  playAllActs = false,
  badge,
  onChoose,
}: {
  page: MenuPage;
  /** The page's background still, once its preview is ready. */
  backgroundPath: string | null;
  /** The background still is no longer kept. */
  onBackgroundGone?: () => void;
  idPrefix: string;
  choices: ReadonlyMap<number, MenuButtonChoice | { kind: "NOT_OFFERED" }>;
  describe: (button: MenuButton) => string;
  active: (button: MenuButton) => boolean;
  /** A play-all button can be chosen, so the form can explain it. */
  playAllActs?: boolean;
  /** What the form has put on, or suggests for, a button's title. */
  badge?: (button: MenuButton) => readonly MenuButtonBadge[] | null;
  onChoose: (button: MenuButton) => void;
}) {
  const t = useTranslate();
  // A background the browser cannot draw is none: the page is shown from its
  // buttons' pictures, as before the background came.
  const [undrawable, setUndrawable] = useState<string | null>(null);
  const backgroundPath = backgroundFile === undrawable ? null : backgroundFile;
  const normalComposite = menuPicture(page.composites, "NORMAL");
  return (
    <div
      id={idPrefix}
      className="relative w-full overflow-hidden rounded-[12px] border border-[var(--scry-border2)] bg-black"
      style={{ aspectRatio: `${page.width} / ${page.height}` }}
    >
      {backgroundPath ? (
        <MenuImage
          path={backgroundPath}
          crop={null}
          onGone={onBackgroundGone}
          onUndrawable={() => setUndrawable(backgroundPath)}
        />
      ) : null}
      {!backgroundPath && normalComposite ? (
        <MenuImage path={normalComposite.url} crop={null} />
      ) : null}
      {page.buttons.map((button, index) => {
        const place = menuRectPercent(button.rect, page);
        const choice = choices.get(button.number) ?? { kind: "NONE" };
        const acts =
          choice.kind === "TITLE" ||
          choice.kind === "PAGE" ||
          (playAllActs && choice.kind === "PLAY_ALL");
        const isActive = active(button);
        const label = describe(button);
        const normal = buttonPicture(button, page, "NORMAL", place);
        const selected = buttonPicture(button, page, "SELECTED", place);
        // Without a background the composite is all that shows the page, so
        // the normal pictures are drawn from it as a whole below.
        const drawNormal = normal && !(normal.crop && !backgroundPath);
        return (
          <button
            key={button.number}
            id={selectorId(idPrefix, "button", index)}
            type="button"
            title={label}
            aria-label={t("optical.menu.buttonLabel", {
              number: index + 1,
              action: label,
            })}
            aria-disabled={!acts || undefined}
            aria-pressed={
              acts && choice.kind === "TITLE" ? isActive : undefined
            }
            onClick={() => {
              if (acts) onChoose(button);
            }}
            className={cn(
              // Square enough that a button a few pixels tall keeps its corners.
              "group absolute overflow-hidden rounded-[2px] outline-none",
              "hover:ring-1 hover:ring-white/80 focus-visible:ring-2 focus-visible:ring-[var(--scry-accent-ring)]",
              acts ? "cursor-pointer" : "cursor-not-allowed",
              isActive && "ring-2 ring-[var(--scry-accent-ring)]",
            )}
            style={{
              left: `${place.left}%`,
              top: `${place.top}%`,
              width: `${place.width}%`,
              height: `${place.height}%`,
            }}
          >
            {drawNormal ? (
              <MenuImage
                path={normal.path}
                crop={normal.crop}
                className={cn(
                  selected &&
                    acts &&
                    "group-hover:opacity-0 group-focus-visible:opacity-0",
                  selected && isActive && "opacity-0",
                )}
              />
            ) : null}
            {selected && acts ? (
              <MenuImage
                path={selected.path}
                crop={selected.crop}
                className={cn(
                  "opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100",
                  isActive && "opacity-100",
                )}
              />
            ) : null}
            <MenuButtonTag
              id={selectorId(idPrefix, "badge", index)}
              tags={badge?.(button) ?? []}
            />
          </button>
        );
      })}
    </div>
  );
}

/**
 * What a button's title holds or is suggested, inside the button's own box:
 * the disc puts its buttons side by side, so nothing is drawn over a
 * neighbour. It shrinks with the button; the button's label says it whole.
 */
function MenuButtonTag({
  id,
  tags,
}: {
  id: string;
  tags: readonly MenuButtonBadge[];
}) {
  const [first, ...others] = tags;
  if (!first) return null;
  const text =
    others.length > 0 ? `${first.text} +${others.length}` : first.text;
  return (
    <span
      id={id}
      aria-hidden="true"
      className="pointer-events-none absolute inset-0 flex items-end justify-end overflow-hidden [container-type:size]"
    >
      <Badge
        tone={first.suggested ? "outline" : "accent"}
        data-suggested={first.suggested || undefined}
        className={cn(
          "h-[min(100cqh,1.125rem)] max-w-full shrink rounded-xs bg-background px-0.5 py-0 leading-none tabular-nums",
          first.suggested && "border-dashed",
        )}
        // As large as the button's height and width leave room for.
        style={{
          fontSize: `min(11px, 78cqh, (100cqw - 6px) / ${(text.length * 0.72).toFixed(2)})`,
        }}
      >
        <span className="truncate">{text}</span>
      </Badge>
    </span>
  );
}

/** What the panel says when there is no menu page to show. */
export function DiscMenuNotice({
  menu,
  drawing = false,
  stopped = null,
}: {
  menu: Pick<
    DiscMenu,
    "status" | "fetchingAhead" | "aheadFetch" | "javaMenu"
  > | null;
  /** The menu is being drawn: the wait is not a failure. */
  drawing?: boolean;
  /** The menu's last read was refused. */
  stopped?: DiscMenuStop | null;
}) {
  const t = useTranslate();
  if (stopped && !drawing && (menu === null || menu.status === "NOT_READY")) {
    return (
      <div
        role="status"
        className="flex items-start gap-2 text-sm text-[var(--scry-warning-text)]"
      >
        <Disc3 className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
        <p>{stopped.message}</p>
      </div>
    );
  }
  if (drawing) {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoadingMark className="h-4 w-4" />
        {t("optical.menu.drawing")}
      </div>
    );
  }
  if (menu === null || menu.status === "NOT_READY") {
    return (
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        <LoadingMark className="h-4 w-4" />
        {t(menuWaitKey(menu))}
      </div>
    );
  }
  if (menu.status === "JAVA" && menu.fetchingAhead && !menu.javaMenu) {
    return (
      <div
        role="status"
        className="flex items-center gap-2 text-sm text-muted-foreground"
      >
        <LoadingMark className="h-4 w-4" />
        {t(javaMenuKey(menu))}
      </div>
    );
  }
  const key =
    menu.status === "JAVA"
      ? javaMenuKey(menu)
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

/** A badge on a menu button: an episode its title holds or is suggested. */
export type MenuButtonBadge = { text: string; suggested: boolean };

/**
 * The disc's menu beside the import form, as an aid to choosing its titles.
 * Only pages that offer a choice are shown. Choosing a button that plays one
 * title the form offers reports it, so the form can select or highlight it;
 * a button that opens another page moves the panel there, with Back to
 * return. `selected` names the titles the form has selected or highlighted,
 * whose buttons are drawn in their selected look. A Java menu has no pages:
 * where the form has no rows to show its items beside, `listsJavaItems` has
 * the panel list those that play a title the form offers.
 */
export function DiscMenuPanel({
  menu,
  drawing = false,
  stopped = null,
  titles,
  selected,
  backgroundPath,
  idPrefix = "optical-disc-menu",
  reachesUnlisted = false,
  listsJavaItems = false,
  onPageShown,
  onBackgroundGone,
  tags,
  suggestedTags,
  hint,
  status,
  onChoosePlayAll,
  onChooseTitle,
}: {
  /** Null while it is first read. */
  menu: DiscMenu | null;
  /** The server is drawing the menu, and answers once it is drawn. */
  drawing?: boolean;
  /**
   * The menu's last read was refused; a menu shown before stays, with a
   * line saying why its pages may be incomplete.
   */
  stopped?: DiscMenuStop | null;
  titles: readonly DiscMenuTitle[];
  selected: ReadonlySet<string>;
  /** The background still of a page, once its preview is ready. */
  backgroundPath: (page: MenuPage) => string | null;
  idPrefix?: string;
  listsJavaItems?: boolean;
  /**
   * A button that selects a title not in `titles` still chooses it: the
   * form lists it once chosen.
   */
  reachesUnlisted?: boolean;
  /** A page is shown: its background can be asked for. */
  onPageShown?: (page: MenuPage) => void;
  /** A shown page's background is no longer kept. */
  onBackgroundGone?: (page: MenuPage) => void;
  /**
   * What the form has put on each title, by title id: shown on the buttons
   * leading to it and read out with their labels.
   */
  tags?: ReadonlyMap<string, readonly string[]>;
  /**
   * The tag of the episode suggested for each title that does not hold it
   * yet, by title id: shown apart from `tags`, on the buttons leading to it.
   */
  suggestedTags?: ReadonlyMap<string, string>;
  /** The line under the page, in place of the general hint. */
  hint?: string;
  /**
   * What the last click did. Under the page, like every line that comes and
   * goes, so the page's buttons stay where the operator is clicking.
   */
  status?: ReactNode;
  /**
   * With this, a play-all button can be chosen, so the form can say why it
   * takes nothing; without it, the button is inert.
   */
  onChoosePlayAll?: (titleIds: readonly string[]) => void;
  onChooseTitle: (titleId: string, chapter: number | null) => void;
}) {
  const t = useTranslate();
  const available = menu?.status === "AVAILABLE" ? menu : null;
  const pages = useMemo(
    () => (available ? choicePages(available) : []),
    [available],
  );
  const [nav, setNav] = useState<MenuNavState>(() =>
    menuNavStart(available ?? { pages: [] }),
  );

  useEffect(() => {
    setNav((current) => menuNavReconcile(current, available ?? { pages: [] }));
  }, [available]);

  const labels = useMemo(
    () => new Map(titles.map((title) => [title.id, title.label])),
    [titles],
  );
  const offered = useMemo(() => new Set(labels.keys()), [labels]);
  const page = available ? menuPageByNumber(available, nav.page) : null;

  useEffect(() => {
    if (page) onPageShown?.(page);
  }, [page, onPageShown]);

  const choices = useMemo(() => {
    const map = new Map<number, MenuButtonChoice | { kind: "NOT_OFFERED" }>();
    if (!page || !available) return map;
    for (const button of page.buttons) {
      map.set(
        button.number,
        effectiveChoice(
          menuButtonChoice(button, available),
          offered,
          reachesUnlisted,
        ),
      );
    }
    return map;
  }, [page, available, offered, reachesUnlisted]);

  if (!available || !page || pages.length === 0) {
    const items =
      listsJavaItems && menu?.status === "JAVA"
        ? [...javaMenuItems(menu)].filter(([titleId]) => offered.has(titleId))
        : [];
    return (
      <div id={idPrefix} className="space-y-2">
        <DiscMenuNotice
          menu={available ? { status: "NONE" } : menu}
          drawing={drawing && !available}
          stopped={available ? null : stopped}
        />
        {items.map(([titleId, item]) => {
          const title = labels.get(titleId) ?? discTitleName(titleId, t);
          return (
            <Button
              key={titleId}
              id={selectorId(idPrefix, "item", titleId)}
              type="button"
              variant="outline"
              aria-pressed={selected.has(titleId)}
              onClick={() => onChooseTitle(titleId, null)}
              className={cn(
                "h-auto w-full flex-wrap justify-start gap-x-3 gap-y-1 py-2 text-left whitespace-normal",
                selected.has(titleId) &&
                  "ring-2 ring-[var(--scry-accent-ring)]",
              )}
            >
              <span>{title}</span>
              <JavaMenuItemAid
                id={selectorId(idPrefix, "item", titleId, "aid")}
                item={item}
                label={t("optical.mapping.menuButton", { title })}
              />
            </Button>
          );
        })}
      </div>
    );
  }

  const pageIndex = pages.indexOf(page);
  const backgroundGoneHere = onBackgroundGone
    ? () => onBackgroundGone(page)
    : undefined;
  const choiceOf = (button: MenuButton) =>
    choices.get(button.number) ?? { kind: "NONE" as const };

  const choose = (button: MenuButton) => {
    const choice = choiceOf(button);
    if (choice.kind === "TITLE") {
      onChooseTitle(choice.titleId, choice.chapter);
    } else if (choice.kind === "PAGE") {
      setNav((current) => menuNavOpen(current, available, choice.page));
    } else if (choice.kind === "PLAY_ALL") {
      onChoosePlayAll?.(choice.titleIds);
    }
  };
  const tagsOf = (button: MenuButton): readonly string[] | null => {
    const choice = choiceOf(button);
    return choice.kind === "TITLE" ? (tags?.get(choice.titleId) ?? null) : null;
  };
  const suggestionOf = (button: MenuButton): string | null => {
    const choice = choiceOf(button);
    return choice.kind === "TITLE"
      ? (suggestedTags?.get(choice.titleId) ?? null)
      : null;
  };
  const badgesOf = (button: MenuButton): readonly MenuButtonBadge[] => {
    const suggestion = suggestionOf(button);
    return [
      ...(tagsOf(button) ?? []).map((text) => ({ text, suggested: false })),
      ...(suggestion
        ? [
            {
              text: t("optical.suggestions.badge", { tag: suggestion }),
              suggested: true,
            },
          ]
        : []),
    ];
  };

  return (
    <div id={idPrefix} className="space-y-2 text-sm">
      {/* As tall with Back as without it. */}
      <div className="flex h-6 items-center justify-between gap-2">
        <span className="min-w-0 truncate text-xs text-muted-foreground">
          {t("optical.menu.page", {
            number: pageIndex + 1,
            count: pages.length,
          })}
          {available.language ? (
            <>
              {" · "}
              {t("optical.menu.language", {
                language: formatLanguage(available.language),
              })}
            </>
          ) : null}
        </span>
        {nav.history.length > 0 ? (
          <Button
            id={selectorId(idPrefix, "back")}
            type="button"
            variant="ghost"
            size="xs"
            onClick={() => setNav(menuNavBack)}
          >
            <ArrowLeft aria-hidden="true" />
            {t("label.back")}
          </Button>
        ) : null}
      </div>
      <DiscMenuPageView
        page={page}
        backgroundPath={backgroundPath(page)}
        onBackgroundGone={backgroundGoneHere}
        idPrefix={selectorId(idPrefix, "page")}
        choices={choices}
        describe={(button) => {
          const action = describeChoice(choiceOf(button), labels, pages, t);
          const held = tagsOf(button);
          const described =
            held && held.length > 0
              ? t("optical.assign.buttonHolds", {
                  action,
                  episodes: held.join(", "),
                })
              : action;
          const suggestion = suggestionOf(button);
          return suggestion
            ? t("optical.suggestions.buttonSuggests", {
                action: described,
                episode: suggestion,
              })
            : described;
        }}
        active={(button) => {
          const choice = choiceOf(button);
          return (
            choice.kind !== "NOT_OFFERED" && menuChoiceActive(choice, selected)
          );
        }}
        playAllActs={onChoosePlayAll !== undefined}
        badge={tags || suggestedTags ? badgesOf : undefined}
        onChoose={choose}
      />
      <p className="text-xs text-muted-foreground">
        {hint ?? t("optical.menu.hint")}
      </p>
      {status}
      {stopped ? (
        <p
          id={selectorId(idPrefix, "stopped")}
          role="status"
          className="text-xs text-[var(--scry-warning-text)]"
        >
          {stopped.reason === MENU_TIMED_OUT
            ? t("optical.menu.restNotDrawn")
            : stopped.message}
        </p>
      ) : null}
    </div>
  );
}
