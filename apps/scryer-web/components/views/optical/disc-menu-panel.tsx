import {
  ArrowLeft,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  ChevronUp,
  Disc3,
  Maximize2,
  Minimize2,
} from "lucide-react";
import {
  type ReactNode,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import type { Translate } from "@/components/root/types";
import { OpticalReadCauseLine } from "@/components/views/optical/optical-read-failure";
import { useTranslate } from "@/lib/context/translate-context";
import { useOpticalFileUrl } from "@/lib/hooks/use-optical-file-url";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { formatLanguage } from "@/lib/utils/media-info-format";
import { discTitleName, parseDiscTitleId } from "@/lib/utils/optical-pieces";
import {
  type DiscMenu,
  type DiscMenuStop,
  type MenuButton,
  type MenuButtonChoice,
  type MenuButtonPlace,
  type MenuNavState,
  type MenuPage,
  type MenuRect,
  type MenuRectPercent,
  type MenuTagSide,
  choicePages,
  menuButtonChoice,
  menuButtonSelection,
  menuChoiceActive,
  menuMissingKey,
  menuNavBack,
  menuNavOpen,
  menuNavReconcile,
  menuNavStart,
  menuNothingKey,
  menuPageByNumber,
  menuPageRatio,
  menuPicture,
  menuRectPercent,
  menuRectRatio,
  menuTagSide,
  menuWaitKey,
  protectedMenuRead,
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

/** The streams and the angle `button` plays its title with, in words. */
function describeSelection(button: MenuButton, t: Translate): string[] {
  const { audio, subtitle, angle } = menuButtonSelection(button);
  return [
    audio !== null ? t("optical.menu.audioTrack", { number: audio }) : null,
    subtitle !== null
      ? t("optical.menu.subtitleTrack", { number: subtitle })
      : null,
    angle !== null ? t("optical.menu.angle", { number: angle }) : null,
  ].filter((part) => part !== null);
}

/** What `button` would select, in words, for its tooltip and label. */
function describeChoice(
  button: MenuButton,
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
      const action =
        choice.chapter !== null
          ? t("optical.menu.selectsTitleChapter", {
              title,
              chapter: before + choice.chapter,
            })
          : t("optical.menu.selectsTitle", { title });
      return [action, ...describeSelection(button, t)].join(" · ");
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
      return t(menuNothingKey(button));
  }
}

function MenuImage({
  path,
  crop,
  className,
}: {
  path: string;
  crop: MenuRectPercent | null;
  className?: string;
}) {
  const file = useOpticalFileUrl(path);
  const [undrawable, setUndrawable] = useState<string | null>(null);
  if (file.state !== "ready" || file.url === undrawable) return null;
  return (
    <img
      src={file.url}
      alt=""
      draggable={false}
      onError={() => setUndrawable(file.url)}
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
 * What shows a button beside its title: its own picture, or, when its words
 * stand beside it or it has no picture, that part of the page's still; null
 * where there is neither.
 */
function thumbnailPicture({ page, button }: MenuButtonPlace): {
  path: string;
  crop: MenuRectPercent | null;
  rect: MenuRect;
} | null {
  const rect = button.wordsArea ?? button.rect;
  if (rect.width <= 0 || rect.height <= 0) return null;
  const own = button.wordsArea ? null : menuPicture(button.pictures, "NORMAL");
  if (own) return { path: own.url, crop: null, rect };
  const crop = menuRectPercent(rect, page);
  return page.still && crop.width > 0 && crop.height > 0
    ? { path: page.still.url, crop, rect }
    : null;
}

/** Whether there is a picture of a button to show beside its title. */
export function hasMenuButtonThumbnail(place: MenuButtonPlace) {
  return thumbnailPicture(place) !== null;
}

/** The picture of the menu button that leads to a title, as small as a table row. */
export function MenuButtonThumbnail({
  id,
  place,
  label,
}: {
  id: string;
  place: MenuButtonPlace;
  /** What the picture shows, for assistive technology. */
  label: string;
}) {
  const picture = thumbnailPicture(place);
  if (!picture) return null;
  const ratio = menuRectRatio(picture.rect, place.page);
  return (
    <div
      id={id}
      role="img"
      aria-label={label}
      className="relative max-w-full overflow-hidden rounded-[2px] bg-black/80"
      style={{
        aspectRatio: ratio,
        width: `${2 * ratio}rem`,
      }}
    >
      <MenuImage path={picture.path} crop={picture.crop} />
    </div>
  );
}

const EDGE_ICONS = {
  LEFT: ChevronLeft,
  RIGHT: ChevronRight,
  TOP: ChevronUp,
  BOTTOM: ChevronDown,
} as const;

/**
 * What a button without a picture of its own shows: the words a Java menu's
 * program wrote on it, or the way over the page's edge it stands for. The
 * button's label says both.
 */
function MenuButtonFace({
  id,
  button,
  page,
}: {
  id: string;
  button: MenuButton;
  page: MenuPage;
}) {
  const className =
    "pointer-events-none absolute inset-0 flex items-center justify-center overflow-hidden bg-black/60 text-white [container-type:size]";
  if (button.edge) {
    const Icon = EDGE_ICONS[button.edge];
    return (
      <span id={id} aria-hidden="true" className={className}>
        <Icon className="h-full max-h-6 w-full max-w-6" />
      </span>
    );
  }
  if (!button.written) return null;
  // As large as the button's height and width leave room for.
  const width = Math.max(1, [...button.written].length) * 0.62;
  return (
    <span id={id} aria-hidden="true" className={className}>
      <span
        className="max-w-full truncate leading-none"
        style={{
          fontSize: `clamp(6px, min(70cqh, 96cqw / ${width.toFixed(2)}), ${page.height}px)`,
        }}
      >
        {button.written}
      </span>
    </span>
  );
}

/**
 * One menu page at any width, in the shape the disc shows it in: its still, over the panel's own ground where
 * the page has no video frame, with a button's selected look laid over it on
 * hover and focus, and while what it selects is selected in the form. Its hot
 * zone is outlined on hover, because a menu may set a chosen button apart
 * only faintly. A button that selects nothing is drawn but inert, with a
 * tooltip that says so.
 */
export function DiscMenuPageView({
  page,
  idPrefix,
  choices,
  describe,
  active,
  playAllActs = false,
  opensPicker = false,
  enlarged = false,
  badge,
  onChoose,
}: {
  page: MenuPage;
  idPrefix: string;
  choices: ReadonlyMap<number, MenuButtonChoice | { kind: "NOT_OFFERED" }>;
  describe: (button: MenuButton) => string;
  active: (button: MenuButton) => boolean;
  /** A play-all button can be chosen, so the form can explain it. */
  playAllActs?: boolean;
  /** A button that plays a title opens a picker beside it. */
  opensPicker?: boolean;
  /** The page takes nearly the height of the window. */
  enlarged?: boolean;
  /** What the form has put on a button's title. */
  badge?: (button: MenuButton) => readonly MenuButtonBadge[] | null;
  /** `element` is the clicked button, for what opens beside it. */
  onChoose: (button: MenuButton, element: HTMLElement) => void;
}) {
  const t = useTranslate();
  const ratio = menuPageRatio(page);
  const places = useMemo(
    () => page.buttons.map((button) => menuRectPercent(button.rect, page)),
    [page],
  );
  return (
    <div
      id={idPrefix}
      className="relative mx-auto w-full overflow-hidden rounded-[12px] border border-[var(--scry-border2)] bg-black"
      // As wide as there is room for, while the whole page stays in view.
      style={{
        aspectRatio: ratio,
        maxWidth: `calc(${enlarged ? 82 : 62}dvh * ${ratio.toFixed(4)})`,
      }}
    >
      {page.still ? <MenuImage path={page.still.url} crop={null} /> : null}
      {page.buttons.map((button, index) => {
        const place = places[index];
        const choice = choices.get(button.number) ?? { kind: "NONE" };
        const acts =
          choice.kind === "TITLE" ||
          choice.kind === "PAGE" ||
          (playAllActs && choice.kind === "PLAY_ALL");
        const isActive = active(button);
        const action = describe(button);
        const label = button.written ? `${button.written} · ${action}` : action;
        // The still shows every button as it is while it is not chosen.
        const normal = page.still
          ? null
          : menuPicture(button.pictures, "NORMAL");
        const selected = menuPicture(button.pictures, "SELECTED");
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
            aria-haspopup={
              opensPicker && choice.kind === "TITLE" ? "dialog" : undefined
            }
            onClick={(event) => {
              if (acts) onChoose(button, event.currentTarget);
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
            {normal ? (
              <MenuImage
                path={normal.url}
                crop={null}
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
                path={selected.url}
                crop={null}
                className={cn(
                  "opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100",
                  isActive && "opacity-100",
                )}
              />
            ) : null}
            <MenuButtonFace
              id={selectorId(idPrefix, "face", index)}
              button={button}
              page={page}
            />
          </button>
        );
      })}
      {badge
        ? page.buttons.map((button, index) => (
            <MenuButtonTag
              key={button.number}
              id={selectorId(idPrefix, "badge", index)}
              place={places[index]}
              side={menuTagSide(places, index)}
              tags={badge(button) ?? []}
            />
          ))
        : null}
    </div>
  );
}

const TAG_SIDE_CLASSES: Record<MenuTagSide, string> = {
  RIGHT: "left-full top-1/2 ml-1 -translate-y-1/2",
  LEFT: "right-full top-1/2 mr-1 -translate-y-1/2",
  BELOW: "left-1/2 top-full mt-0.5 -translate-x-1/2",
  ABOVE: "bottom-full left-1/2 mb-0.5 -translate-x-1/2",
  INSIDE: "bottom-0 right-0",
};

/**
 * What a button's title holds, beside the button so that its words stay
 * readable. It takes no clicks; the button's label says the same.
 */
function MenuButtonTag({
  id,
  place,
  side,
  tags,
}: {
  id: string;
  place: MenuRectPercent;
  side: MenuTagSide;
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
      data-side={side}
      className="pointer-events-none absolute"
      style={{
        left: `${place.left}%`,
        top: `${place.top}%`,
        width: `${place.width}%`,
        height: `${place.height}%`,
      }}
    >
      <Badge
        tone={first.filled ? "outline" : "accent"}
        data-filled={first.filled || undefined}
        className={cn(
          "absolute rounded-sm bg-background px-1.5 py-0.5 text-xs leading-none whitespace-nowrap tabular-nums shadow-sm",
          first.filled && "border-dashed",
          TAG_SIDE_CLASSES[side],
        )}
      >
        {text}
      </Badge>
    </span>
  );
}

/** What the panel says when there is no menu page to show. */
export function DiscMenuNotice({
  menu,
  stopped = null,
  idPrefix,
}: {
  idPrefix: string;
  menu: Pick<
    DiscMenu,
    | "status"
    | "fetchingAhead"
    | "aheadFetchProgress"
    | "aheadFetch"
    | "aheadFetchCause"
    | "pagesOutcome"
  > | null;
  /** The menu's last read was refused. */
  stopped?: DiscMenuStop | null;
}) {
  const t = useTranslate();
  if (stopped && (menu === null || menu.status === "NOT_READY")) {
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
  if (menu === null || menu.status === "NOT_READY" || menu.fetchingAhead) {
    const cause = menu?.fetchingAhead
      ? null
      : (menu?.aheadFetchCause ?? menu?.pagesOutcome?.cause ?? null);
    return (
      <div
        role="status"
        className="flex items-start gap-2 text-sm text-muted-foreground"
      >
        {menu?.fetchingAhead ? (
          <LoadingMark className="mt-0.5 h-4 w-4 shrink-0" />
        ) : (
          <Disc3 className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
        )}
        <div className="min-w-0 space-y-1">
          <p>{t(menuWaitKey(menu), protectedMenuRead(menu) ?? undefined)}</p>
          <OpticalReadCauseLine id={`${idPrefix}-fetch-cause`} cause={cause} />
        </div>
      </div>
    );
  }
  return (
    <div className="flex items-start gap-2 text-sm text-muted-foreground">
      <Disc3 className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
      <div className="min-w-0 space-y-1">
        <p>{t(menuMissingKey(menu))}</p>
        <OpticalReadCauseLine
          id={`${idPrefix}-pages-cause`}
          cause={menu.pagesOutcome?.cause ?? null}
          factsOnly
        />
      </div>
    </div>
  );
}

/** A tag on a menu button: an episode its title holds, and who gave it. */
export type MenuButtonBadge = { text: string; filled: boolean };

/**
 * The disc's menu beside the import form, as an aid to choosing its titles.
 * Only pages that offer a choice are shown. Choosing a button that plays one
 * title the form offers reports it, so the form can select or highlight it;
 * a button that opens another page moves the panel there, with Back to
 * return. `selected` names the titles the form has selected or highlighted,
 * whose buttons are drawn in their selected look.
 */
export function DiscMenuPanel({
  menu,
  stopped = null,
  titles,
  selected,
  idPrefix = "optical-disc-menu",
  reachesUnlisted = false,
  tags,
  filled,
  opensPicker = false,
  enlarged = false,
  onEnlargedChange,
  initialNav = null,
  onNavChange,
  status,
  onChoosePlayAll,
  onChooseTitle,
}: {
  /** Null while it is first read. */
  menu: DiscMenu | null;
  /** The menu's last read was refused; a menu shown before stays. */
  stopped?: DiscMenuStop | null;
  titles: readonly DiscMenuTitle[];
  selected: ReadonlySet<string>;
  idPrefix?: string;
  /**
   * A button that selects a title not in `titles` still chooses it: the
   * form lists it once chosen.
   */
  reachesUnlisted?: boolean;
  /**
   * What the form has put on each title, by title id: shown on the buttons
   * leading to it and read out with their labels.
   */
  tags?: ReadonlyMap<string, readonly string[]>;
  /** The titles whose tags Scryer filled in: drawn apart from chosen ones. */
  filled?: ReadonlySet<string>;
  /** A button that plays a title opens a picker beside it. */
  opensPicker?: boolean;
  enlarged?: boolean;
  /** With this, the page can be made larger and small again. */
  onEnlargedChange?: (enlarged: boolean) => void;
  /** The page the panel opens on, as `onNavChange` last told it. */
  initialNav?: MenuNavState | null;
  onNavChange?: (nav: MenuNavState) => void;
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
  /** `element` is the clicked button, for what opens beside it. */
  onChooseTitle: (titleId: string, element: HTMLElement) => void;
}) {
  const t = useTranslate();
  const available = menu?.status === "AVAILABLE" ? menu : null;
  const pages = useMemo(
    () => (available ? choicePages(available) : []),
    [available],
  );
  const [nav, setNav] = useState<MenuNavState>(
    () => initialNav ?? menuNavStart(available ?? { pages: [] }),
  );
  const tellNav = useRef(onNavChange);
  useLayoutEffect(() => {
    tellNav.current = onNavChange;
  }, [onNavChange]);
  useEffect(() => tellNav.current?.(nav), [nav]);

  // Until the menu is here there is nothing to check the page against.
  useEffect(() => {
    if (available) setNav((current) => menuNavReconcile(current, available));
  }, [available]);

  const labels = useMemo(
    () => new Map(titles.map((title) => [title.id, title.label])),
    [titles],
  );
  const offered = useMemo(() => new Set(labels.keys()), [labels]);
  const page = available ? menuPageByNumber(available, nav.page) : null;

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
    return (
      <div id={idPrefix}>
        <DiscMenuNotice
          idPrefix={idPrefix}
          menu={available ? { status: "AVAILABLE" } : menu}
          stopped={available ? null : stopped}
        />
      </div>
    );
  }

  const pageIndex = pages.indexOf(page);
  const choiceOf = (button: MenuButton) =>
    choices.get(button.number) ?? { kind: "NONE" as const };

  const choose = (button: MenuButton, element: HTMLElement) => {
    const choice = choiceOf(button);
    if (choice.kind === "TITLE") {
      onChooseTitle(choice.titleId, element);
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
  const isFilled = (button: MenuButton): boolean => {
    const choice = choiceOf(button);
    return choice.kind === "TITLE" && (filled?.has(choice.titleId) ?? false);
  };
  const badgesOf = (button: MenuButton): readonly MenuButtonBadge[] =>
    (tagsOf(button) ?? []).map((text) => ({
      text,
      filled: isFilled(button),
    }));

  return (
    <div id={idPrefix} className="space-y-2 text-sm">
      <div className="flex min-h-7 items-center justify-between gap-2">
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
        <span className="flex shrink-0 items-center gap-2">
          {nav.history.length > 0 ? (
            <Button
              id={selectorId(idPrefix, "back")}
              type="button"
              variant="outline"
              size="xs"
              onClick={() => setNav(menuNavBack)}
            >
              <ArrowLeft aria-hidden="true" />
              {t("label.back")}
            </Button>
          ) : null}
          {onEnlargedChange ? (
            <Button
              id={selectorId(idPrefix, "enlarge")}
              type="button"
              variant="outline"
              size="xs"
              aria-pressed={enlarged}
              onClick={() => onEnlargedChange(!enlarged)}
            >
              {enlarged ? (
                <Minimize2 aria-hidden="true" />
              ) : (
                <Maximize2 aria-hidden="true" />
              )}
              {t("optical.menu.enlarge")}
            </Button>
          ) : null}
        </span>
      </div>
      <DiscMenuPageView
        page={page}
        idPrefix={selectorId(idPrefix, "page")}
        choices={choices}
        describe={(button) => {
          const action = describeChoice(
            button,
            choiceOf(button),
            labels,
            pages,
            t,
          );
          const held = tagsOf(button);
          const described =
            held && held.length > 0
              ? t("optical.assign.buttonHolds", {
                  action,
                  episodes: held.join(", "),
                })
              : action;
          return isFilled(button)
            ? `${described} · ${t("optical.suggestions.filled")}`
            : described;
        }}
        active={(button) => {
          const choice = choiceOf(button);
          return (
            choice.kind !== "NOT_OFFERED" && menuChoiceActive(choice, selected)
          );
        }}
        playAllActs={onChoosePlayAll !== undefined}
        opensPicker={opensPicker}
        enlarged={enlarged}
        badge={tags ? badgesOf : undefined}
        onChoose={choose}
      />
      {available.pagesOutcome?.state === "PARTIAL" ||
      available.pagesOutcome?.state === "UNKNOWN" ? (
        <p
          id={selectorId(idPrefix, "partial")}
          className="text-xs text-muted-foreground"
        >
          {t("optical.menu.partial")}
        </p>
      ) : null}
      {status}
      {stopped ? (
        <p
          id={selectorId(idPrefix, "stopped")}
          role="status"
          className="text-xs text-[var(--scry-warning-text)]"
        >
          {stopped.message}
        </p>
      ) : null}
    </div>
  );
}
