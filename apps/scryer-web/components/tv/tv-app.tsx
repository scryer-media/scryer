import * as React from "react";
import {
  CalendarDays,
  Download,
  Home,
  Image,
  Search,
  SlidersHorizontal,
  type LucideIcon,
} from "lucide-react";
import { Navigate, useLocation, useNavigate } from "react-router";

import {
  Choice,
  focusFirst,
  nudge,
  TvStageProvider,
  useRemoteFocus,
  useStageFit,
} from "@/components/setup/tv/tv-kit";
import "@/components/setup/tv/tv-setup.css";
import { hasAnyPrivilegedLibraryAccess } from "@/lib/utils/permissions";
import { useTranslate } from "@/lib/context/translate-context";
import { facetForView } from "@/lib/facets/registry";
import { useCatalogFacets } from "@/lib/facets/use-facets";
import type { AuthUser } from "@/lib/hooks/use-auth";
import { publicAssetUrl } from "@/lib/runtime-config";
import {
  parseTvRoute,
  TV_ACTIVITY_PATH,
  TV_APP_ROOT,
  tvLibraryPath,
} from "@/lib/utils/tv-app";
import { TV_CALENDAR_PATH } from "@/lib/utils/tv-calendar";
import { TV_SEARCH_PATH } from "@/lib/utils/tv-search";
import { TV_SETTINGS_PATH } from "@/lib/utils/tv-settings";
import type { FocusDirection } from "@/lib/utils/tv-setup";

import { TvActivity } from "./tv-activity";
import { TvCalendar } from "./tv-calendar";
import { TvHome } from "./tv-home";
import { TvLibrary } from "./tv-library";
import { TvSearch } from "./tv-search";
import { TvSettings } from "./tv-settings";
import {
  TvArtIconProvider,
  TvToastProvider,
  TvToastView,
  type TvToast,
} from "./tv-parts";
import { TvShareSetup } from "./tv-share-setup";
import { TvTitleScreen } from "./tv-title";
import "./tv-app.css";

/** The full app's settings; the TV has no screens of its own for them yet. */
const FULL_APP_PATH = "/settings";

function Clock({ language }: { language: string }) {
  const [now, setNow] = React.useState(() => new Date());
  React.useEffect(() => {
    const timer = window.setInterval(() => setNow(new Date()), 20_000);
    return () => window.clearInterval(timer);
  }, []);
  const text = React.useMemo(
    () =>
      new Intl.DateTimeFormat(language.replace("_", "-"), {
        hour: "numeric",
        minute: "2-digit",
      }).format(now),
    [language, now],
  );
  return <div className="tva-clock">{text}</div>;
}

function RailItem({
  icon: Icon,
  name,
  current,
  onClick,
}: {
  icon: LucideIcon;
  name: string;
  current: boolean;
  onClick: () => void;
}) {
  return (
    <Choice
      className="tva-rail-item tva-focus"
      aria-current={current ? "page" : undefined}
      aria-label={name}
      onClick={onClick}
    >
      <Icon size={30} strokeWidth={1.8} aria-hidden="true" />
      <span>{name}</span>
    </Choice>
  );
}

/** What the arrows do while the remote is on the rail. */
const RAIL_KEYS: Readonly<Record<string, FocusDirection | undefined>> = {
  ArrowUp: "up",
  ArrowDown: "down",
  ArrowLeft: "left",
  ArrowRight: "right",
};

/** The app as a television shows it: a rail, and one screen beside it. */
export function TvApp({
  user,
  language,
  error,
  onErrorShown,
}: {
  user: AuthUser;
  language: string;
  /** A failure from outside the app, shown once as its message. */
  error: string | null;
  onErrorShown: () => void;
}) {
  const t = useTranslate();
  const location = useLocation();
  const navigate = useNavigate();
  const facets = useCatalogFacets();
  const route = parseTvRoute(
    location.pathname,
    facets.viewIds,
    (view) => facetForView(view) != null,
  );

  const stage = React.useRef<HTMLDivElement | null>(null);
  useRemoteFocus(stage);
  const fit = useStageFit(stage);

  // Once a screen is scrolled, its artwork and the clock step back.
  const [scrolled, setScrolled] = React.useState(false);
  React.useEffect(() => {
    const root = stage.current;
    if (!root) return;
    const onScroll = (event: Event) => {
      const target = event.target;
      if (
        target instanceof HTMLElement &&
        target.matches(".tva-scroll, .tva-lib")
      ) {
        setScrolled(target.scrollTop > 60);
      }
    };
    root.addEventListener("scroll", onScroll, true);
    return () => root.removeEventListener("scroll", onScroll, true);
  }, []);
  React.useEffect(() => setScrolled(false), [location.pathname]);

  // The rail opens when the remote goes to it, not when a screen with
  // nothing to choose leaves the remote there: that screen stays readable.
  const rail = React.useRef<HTMLElement | null>(null);
  const screen = React.useRef<HTMLElement | null>(null);
  const [railOpen, setRailOpen] = React.useState(false);
  const lastOnScreen = React.useRef<HTMLElement | null>(null);
  React.useEffect(() => setRailOpen(false), [location.key]);

  /** Back to the screen, where the remote was; false when it has no place. */
  const leaveRail = () => {
    setRailOpen(false);
    const last = lastOnScreen.current;
    if (last && screen.current?.contains(last)) {
      last.focus({ preventScroll: true });
    }
    if (rail.current?.contains(document.activeElement)) {
      focusFirst(stage.current, true);
    }
    return !rail.current?.contains(document.activeElement);
  };
  // Inside the rail the arrows walk its own list; only RIGHT leaves it.
  const onRailKey = (event: React.KeyboardEvent<HTMLElement>) => {
    const direction = RAIL_KEYS[event.key];
    if (!direction) return;
    event.preventDefault();
    event.stopPropagation();
    const active = document.activeElement;
    if (!(active instanceof HTMLElement)) return;
    if (direction === "right") {
      if (!leaveRail() && !railOpen && !event.repeat) nudge(active, "right");
      return;
    }
    if (direction === "left") {
      if (!railOpen) setRailOpen(true);
      else if (!event.repeat) nudge(active, "left");
      return;
    }
    setRailOpen(true);
    const items = Array.from(
      rail.current?.querySelectorAll<HTMLElement>("button[data-tvf]") ?? [],
    );
    const next =
      items[
        items.findIndex((item) => item === active) +
          (direction === "down" ? 1 : -1)
      ];
    if (next) next.focus({ preventScroll: true });
    else if (!event.repeat) nudge(active, direction);
  };
  // Coming in from a screen, the rail opens on the place you are.
  const onRailFocus = (event: React.FocusEvent<HTMLElement>) => {
    const from = event.relatedTarget;
    if (from instanceof Node && rail.current?.contains(from)) return;
    if (from instanceof Node && screen.current?.contains(from)) {
      setRailOpen(true);
    }
    const current = rail.current?.querySelector<HTMLElement>(
      'button[aria-current="page"]',
    );
    if (current && current !== event.target) {
      current.focus({ preventScroll: true });
    }
  };
  const onRailBlur = (event: React.FocusEvent<HTMLElement>) => {
    const to = event.relatedTarget;
    if (!(to instanceof Node && rail.current?.contains(to))) setRailOpen(false);
  };
  const onScreenFocus = (event: React.FocusEvent<HTMLElement>) => {
    if (event.target instanceof HTMLElement) {
      lastOnScreen.current = event.target;
    }
  };
  /** Open a place from the rail; choosing the one in view goes back to it. */
  const go = (path: string) => {
    if (location.pathname !== path || location.state != null) {
      navigate(path);
    } else if (railOpen) {
      leaveRail();
    } else {
      setRailOpen(true);
    }
  };

  const [toast, setToast] = React.useState<TvToast | null>(null);
  const clearToast = React.useCallback(() => setToast(null), []);
  React.useEffect(() => {
    if (error === null) return;
    setToast({ text: error, bad: true });
    onErrorShown();
  }, [error, onErrorShown]);

  const openFullApp = React.useCallback(
    () => navigate(FULL_APP_PATH),
    [navigate],
  );

  if (route.kind === "unknown") {
    // A hidden library's address goes to the first one that is shown.
    const parts = location.pathname.split("/").filter(Boolean);
    const hiddenLibrary =
      parts.length === 2 && facetForView(parts[1].toLowerCase()) != null;
    const first = facets.viewIds[0];
    return (
      <Navigate
        to={hiddenLibrary && first ? tvLibraryPath(first) : TV_APP_ROOT}
        replace
      />
    );
  }

  const titleFacet =
    route.kind === "title" ? facetForView(route.view) : undefined;
  const libraryFacet =
    route.kind === "library" ? facetForView(route.view) : undefined;
  const artIcon = (titleFacet ?? libraryFacet)?.icon ?? Image;
  const currentView =
    route.kind === "library" || route.kind === "title" ? route.view : null;

  return (
    <div className="tvs-root">
      <div
        ref={stage}
        className={`tvs-stage tva-stage${scrolled ? " is-scrolled" : ""}`}
        style={{ transform: fit }}
      >
        <TvStageProvider value={stage}>
          <TvToastProvider value={setToast}>
            <main ref={screen} className="tva-screen" onFocus={onScreenFocus}>
              <TvArtIconProvider value={artIcon}>
                {route.kind === "home" ? (
                  <TvHome
                    onSearch={
                      hasAnyPrivilegedLibraryAccess(user)
                        ? () => navigate(TV_SEARCH_PATH)
                        : undefined
                    }
                  />
                ) : route.kind === "library" && libraryFacet ? (
                  <TvLibrary key={libraryFacet.id} facet={libraryFacet} />
                ) : route.kind === "title" && titleFacet ? (
                  <TvTitleScreen
                    key={route.id}
                    id={route.id}
                    facet={titleFacet}
                    user={user}
                    language={language}
                  />
                ) : route.kind === "activity" ? (
                  <TvActivity />
                ) : route.kind === "settings" ? (
                  <TvSettings user={user} onOpenFullApp={openFullApp} />
                ) : route.kind === "calendar" ? (
                  <TvCalendar language={language} />
                ) : route.kind === "search" ? (
                  <TvSearch user={user} language={language} />
                ) : route.kind === "share" ? (
                  <div className="tva-share">
                    <TvShareSetup />
                  </div>
                ) : null}
              </TvArtIconProvider>
            </main>
            <Clock language={language} />
            <div
              className={`tva-rail-scrim${railOpen ? " is-shown" : ""}`}
              aria-hidden="true"
            />
            <nav
              ref={rail}
              className={`tva-rail${railOpen ? " is-open" : ""}`}
              data-tvf-edge=""
              aria-label={t("tvApp.rail")}
              onKeyDown={onRailKey}
              onFocus={onRailFocus}
              onBlur={onRailBlur}
            >
              <img
                className="tva-rail-mark"
                src={publicAssetUrl("/scryer-icon-192.png")}
                alt=""
              />
              <RailItem
                icon={Home}
                name={t("uiText.home")}
                current={route.kind === "home"}
                onClick={() => go(TV_APP_ROOT)}
              />
              <RailItem
                icon={Search}
                name={t("label.search")}
                current={route.kind === "search"}
                onClick={() => go(TV_SEARCH_PATH)}
              />
              {facets.facets.map((facet) => (
                <RailItem
                  key={facet.id}
                  icon={facet.icon}
                  name={t(facet.navLabelKey)}
                  current={currentView === facet.viewId}
                  onClick={() => go(tvLibraryPath(facet.viewId))}
                />
              ))}
              <RailItem
                icon={CalendarDays}
                name={t("nav.calendar")}
                current={route.kind === "calendar"}
                onClick={() => go(TV_CALENDAR_PATH)}
              />
              <RailItem
                icon={Download}
                name={t("nav.activity")}
                current={route.kind === "activity"}
                onClick={() => go(TV_ACTIVITY_PATH)}
              />
              <div className="tva-rail-grow" />
              <RailItem
                icon={SlidersHorizontal}
                name={t("nav.settings")}
                current={route.kind === "settings"}
                onClick={() => go(TV_SETTINGS_PATH)}
              />
            </nav>
            {toast ? (
              <TvToastView toast={toast} stage={stage} onDone={clearToast} />
            ) : null}
          </TvToastProvider>
        </TvStageProvider>
      </div>
    </div>
  );
}
