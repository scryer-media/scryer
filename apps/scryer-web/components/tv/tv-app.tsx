import * as React from "react";
import {
  CalendarDays,
  Download,
  Home,
  Search,
  SlidersHorizontal,
  type LucideIcon,
} from "lucide-react";
import { Navigate, useLocation, useNavigate } from "react-router";

import {
  Choice,
  TvStageProvider,
  useRemoteFocus,
} from "@/components/setup/tv/tv-kit";
import "@/components/setup/tv/tv-setup.css";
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

import { TvActivity } from "./tv-activity";
import { TvCalendar } from "./tv-calendar";
import { TvHome } from "./tv-home";
import { TvLibrary } from "./tv-library";
import { TvSearch } from "./tv-search";
import { TvSettings } from "./tv-settings";
import { TvToastProvider, type TvToast } from "./tv-parts";
import { TvShareSetup } from "./tv-share-setup";
import { TvTitleScreen } from "./tv-title";
import "./tv-app.css";

const STAGE_WIDTH = 1920;
const STAGE_HEIGHT = 1080;
/** How long a line at the bottom of the screen stays. */
const TOAST_MS = 4500;
/** The full app's settings; the TV has no screens of its own for them yet. */
const FULL_APP_PATH = "/settings";

function stageFit() {
  const scale = Math.min(
    window.innerWidth / STAGE_WIDTH,
    window.innerHeight / STAGE_HEIGHT,
  );
  const x = (window.innerWidth - STAGE_WIDTH * scale) / 2;
  const y = (window.innerHeight - STAGE_HEIGHT * scale) / 2;
  return `translate(${x}px, ${y}px) scale(${scale})`;
}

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
      className="tva-rail-item"
      aria-current={current ? "page" : undefined}
      aria-label={name}
      onClick={onClick}
    >
      <Icon size={30} strokeWidth={1.8} aria-hidden="true" />
      <span>{name}</span>
    </Choice>
  );
}

/** The app as a television shows it: a rail, and one screen beside it. */
export function TvApp({
  user,
  language,
}: {
  user: AuthUser;
  language: string;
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
  const [fit, setFit] = React.useState(stageFit);
  React.useEffect(() => {
    const onResize = () => setFit(stageFit());
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, []);

  // Once a screen is scrolled, its artwork and the clock step back.
  const [scrolled, setScrolled] = React.useState(false);
  React.useEffect(() => {
    const root = stage.current;
    if (!root) return;
    const onScroll = (event: Event) => {
      const target = event.target;
      if (target instanceof HTMLElement && target.matches(".tva-scroll")) {
        setScrolled(target.scrollTop > 60);
      }
    };
    root.addEventListener("scroll", onScroll, true);
    return () => root.removeEventListener("scroll", onScroll, true);
  }, []);
  React.useEffect(() => setScrolled(false), [location.pathname]);

  // Inside the rail the arrows walk its own list; only RIGHT leaves it.
  const rail = React.useRef<HTMLElement | null>(null);
  const onRailKey = (event: React.KeyboardEvent<HTMLElement>) => {
    if (event.key !== "ArrowUp" && event.key !== "ArrowDown") {
      if (event.key === "ArrowLeft") {
        event.preventDefault();
        event.stopPropagation();
      }
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    const items = Array.from(
      rail.current?.querySelectorAll<HTMLElement>("button[data-tvf]") ?? [],
    );
    const at = items.indexOf(document.activeElement as HTMLElement);
    const next = items[at + (event.key === "ArrowDown" ? 1 : -1)];
    next?.focus({ preventScroll: true });
  };
  // Coming in from a screen, the rail opens on the place you are.
  const onRailFocus = (event: React.FocusEvent<HTMLElement>) => {
    const from = event.relatedTarget;
    if (from instanceof Node && rail.current?.contains(from)) return;
    const current = rail.current?.querySelector<HTMLElement>(
      'button[aria-current="page"]',
    );
    if (current && current !== event.target) {
      current.focus({ preventScroll: true });
    }
  };

  const [toast, setToast] = React.useState<TvToast | null>(null);
  React.useEffect(() => {
    if (!toast) return;
    const timer = window.setTimeout(() => setToast(null), TOAST_MS);
    return () => window.clearTimeout(timer);
  }, [toast]);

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
            <main className="tva-screen">
              {route.kind === "home" ? (
                <TvHome onOpenFullApp={openFullApp} />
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
                  <TvShareSetup
                    onAdded={(share) => {
                      setToast({ text: `//${share.host}/${share.share}` });
                      navigate(TV_APP_ROOT, { replace: true });
                    }}
                  />
                </div>
              ) : null}
            </main>
            <Clock language={language} />
            <nav
              ref={rail}
              className="tva-rail"
              data-tvf-edge=""
              aria-label={t("tvApp.rail")}
              onKeyDown={onRailKey}
              onFocus={onRailFocus}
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
                onClick={() => navigate(TV_APP_ROOT)}
              />
              <RailItem
                icon={Search}
                name={t("label.search")}
                current={route.kind === "search"}
                onClick={() => navigate(TV_SEARCH_PATH)}
              />
              {facets.facets.map((facet) => (
                <RailItem
                  key={facet.id}
                  icon={facet.icon}
                  name={t(facet.navLabelKey)}
                  current={currentView === facet.viewId}
                  onClick={() => navigate(tvLibraryPath(facet.viewId))}
                />
              ))}
              <RailItem
                icon={CalendarDays}
                name={t("nav.calendar")}
                current={route.kind === "calendar"}
                onClick={() => navigate(TV_CALENDAR_PATH)}
              />
              <RailItem
                icon={Download}
                name={t("nav.activity")}
                current={route.kind === "activity"}
                onClick={() => navigate(TV_ACTIVITY_PATH)}
              />
              <div className="tva-rail-grow" />
              <RailItem
                icon={SlidersHorizontal}
                name={t("nav.settings")}
                current={route.kind === "settings"}
                onClick={() => navigate(TV_SETTINGS_PATH)}
              />
            </nav>
            {toast ? (
              <div
                className={`tva-toast${toast.bad ? " is-bad" : ""}`}
                role="status"
              >
                {toast.text}
              </div>
            ) : null}
          </TvToastProvider>
        </TvStageProvider>
      </div>
    </div>
  );
}
