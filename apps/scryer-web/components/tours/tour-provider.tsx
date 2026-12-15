import * as React from "react";
import { useLocation, useNavigate } from "react-router";
import { useClient } from "urql";
import { toast } from "@/components/ui/sonner";
import { useTranslate } from "@/lib/context/translate-context";
import { useUiSettings } from "@/lib/context/ui-settings-context";
import { recordMyUiToursMutation } from "@/lib/graphql/mutations";
import type { AuthUser } from "@/lib/hooks/use-auth";
import {
  ROOT_SHELL_MOBILE_BREAKPOINT,
  useIsMobile,
} from "@/lib/hooks/use-mobile";
import { usePermissions } from "@/lib/hooks/use-permissions";
import { useSearchContext } from "@/lib/context/search-context";
import { useCatalogFacets } from "@/lib/facets/use-facets";
import { TOUR_REGISTRY } from "@/lib/tours/registry";
import {
  nextTourToOffer,
  stepRoute,
  toursSettledBy,
  visibleSteps,
} from "@/lib/tours/selection";
import type { TourDefinition, TourGateContext } from "@/lib/tours/types";
import type {
  RecordMyUiToursInput,
  UiSettings,
  UiTourOutcome,
} from "@/lib/types/settings";

// Only an account with a tour to see downloads the overlay.
const TourOverlay = React.lazy(() => import("./tour-overlay"));

type ToursContextValue = {
  /** Opens a tour from its first step, e.g. from a "Replay the tour" menu item. */
  startTour: (tourId: string) => void;
  /** The tour on screen, or null. */
  activeTourId: string | null;
  /** A tour has just left the viewer at the search, which says so. */
  isSearchInvited: boolean;
};

/**
 * Where the viewer is: the step, and how many menu entries of its path have
 * been opened. All of them opened means the step is on its page.
 */
const NO_POSITION = { tourId: "", index: 0, hop: 0 };

const ToursContext = React.createContext<ToursContextValue | null>(null);

export function useTours(): ToursContextValue {
  const value = React.useContext(ToursContext);
  if (!value) throw new Error("useTours must be used within TourProvider");
  return value;
}

/**
 * Offers the guided tours of `registry` to the signed-in account: onboarding
 * to a new account, then each release's highlights once. What the account has
 * finished or skipped is stored on the server, so a tour seen on one device
 * is not offered on another.
 */
export function TourProvider({
  user,
  registry = TOUR_REGISTRY,
  children,
}: {
  user: AuthUser;
  registry?: readonly TourDefinition[];
  children: React.ReactNode;
}) {
  const t = useTranslate();
  const client = useClient();
  const navigate = useNavigate();
  const location = useLocation();
  const { uiSettings, uiSettingsLoaded, setUiSettings } = useUiSettings();
  const permissions = usePermissions(user);
  const isMobile = useIsMobile(ROOT_SHELL_MOBILE_BREAKPOINT);
  // The catalog the tour opens: the first one this account has.
  const catalogView = useCatalogFacets().viewIds[0] ?? null;
  const gateContext = React.useMemo<TourGateContext>(
    () => ({ permissions, isMobile, catalogView }),
    [permissions, isMobile, catalogView],
  );

  // Tours ended in this page view, ahead of the server's answer, so a slow or
  // failed save never brings a dismissed tour straight back.
  const [endedHere, setEndedHere] = React.useState<ReadonlySet<string>>(
    () => new Set(),
  );
  const [replay, setReplay] = React.useState<string | null>(null);
  const [position, setPosition] = React.useState(NO_POSITION);

  // The invitation lasts until the search it opened is closed.
  const { isGlobalSearchPanelOpen, openGlobalSearchPanel } = useSearchContext();
  const [searchInvited, setSearchInvited] = React.useState(false);
  const [searchWasOpen, setSearchWasOpen] = React.useState(
    isGlobalSearchPanelOpen,
  );
  if (searchWasOpen !== isGlobalSearchPanelOpen) {
    setSearchWasOpen(isGlobalSearchPanelOpen);
    if (!isGlobalSearchPanelOpen) setSearchInvited(false);
  }

  const recorded = React.useMemo(() => {
    const ids = new Set(endedHere);
    for (const tour of uiSettings.tours) ids.add(tour.tourId);
    return ids;
  }, [endedHere, uiSettings.tours]);

  // Nothing is offered until the account's own settings have loaded: the
  // defaults stand in for a new account and would offer onboarding to anyone.
  const activeTour =
    (replay ? registry.find((tour) => tour.id === replay) : undefined) ??
    (uiSettingsLoaded
      ? nextTourToOffer(registry, recorded, gateContext)
      : null);
  const steps = React.useMemo(
    () => (activeTour ? visibleSteps(activeTour, gateContext) : []),
    [activeTour, gateContext],
  );
  const index =
    activeTour && position.tourId === activeTour.id
      ? Math.min(position.index, steps.length - 1)
      : 0;
  const step = steps[index];

  const hops = step?.path?.hops ?? [];
  const hop =
    activeTour && position.tourId === activeTour.id
      ? Math.min(position.hop, hops.length)
      : 0;

  // The next page's code loads while this step is read, so the page is there
  // when the viewer moves on.
  const loadNextPage = steps[index + 1]?.load;
  React.useEffect(() => {
    // A failed load is reported by the page itself when it opens.
    loadNextPage?.().catch(() => undefined);
  }, [loadNextPage]);

  const end = React.useCallback(
    (outcome: UiTourOutcome) => {
      if (!activeTour) return;
      const tourIds = toursSettledBy(activeTour, registry, recorded);
      setEndedHere((current) => new Set([...current, ...tourIds]));
      setReplay(null);
      setPosition(NO_POSITION);
      void client
        .mutation<
          { recordMyUiTours?: UiSettings },
          { input: RecordMyUiToursInput }
        >(recordMyUiToursMutation, { input: { tourIds, outcome } })
        .toPromise()
        .then((result) => {
          if (result.data?.recordMyUiTours) {
            setUiSettings(result.data.recordMyUiTours);
          } else {
            toast.error(t("tours.saveFailed"));
          }
        });
    },
    [activeTour, client, recorded, registry, setUiSettings, t],
  );

  const finish = () => {
    end("COMPLETED");
    if (activeTour?.finish !== "search") return;
    setSearchInvited(true);
    openGlobalSearchPanel(true);
  };

  // Forward, a step walks through the menu to its page. Going back, or on a
  // phone, where the menu is folded away, its page opens at once.
  const goTo = (nextIndex: number, walk: boolean) => {
    if (!activeTour) return;
    const next = steps[nextIndex];
    const route = stepRoute(next);
    const onPage = route === undefined || location.pathname === route;
    const direct = !walk || isMobile || onPage;
    setPosition({
      tourId: activeTour.id,
      index: nextIndex,
      hop: direct ? (next?.path?.hops.length ?? 0) : 0,
    });
    if (direct && route !== undefined && !onPage) navigate(route);
  };
  // Opens the menu entry the step is pointing at.
  const openHop = () => {
    const entry = hops[hop];
    if (!activeTour || !entry) return;
    setPosition({ tourId: activeTour.id, index, hop: hop + 1 });
    if (location.pathname !== entry.route) navigate(entry.route);
  };

  const contextValue = React.useMemo<ToursContextValue>(
    () => ({
      startTour: (tourId: string) => {
        setPosition({ ...NO_POSITION, tourId });
        setReplay(tourId);
      },
      activeTourId: activeTour?.id ?? null,
      isSearchInvited: searchInvited,
    }),
    [activeTour, searchInvited],
  );

  return (
    <ToursContext.Provider value={contextValue}>
      {children}
      {activeTour && step ? (
        <React.Suspense fallback={null}>
          <TourOverlay
            key={activeTour.id}
            steps={steps}
            index={index}
            reduceMotion={uiSettings.reduceMotion}
            hop={hop}
            onOpenHop={openHop}
            docked={isMobile}
            leadsOn={activeTour.finish !== undefined}
            onBack={() => goTo(Math.max(0, index - 1), false)}
            onNext={() =>
              index >= steps.length - 1 ? finish() : goTo(index + 1, true)
            }
            onSkip={() => end("SKIPPED")}
          />
        </React.Suspense>
      ) : null}
    </ToursContext.Provider>
  );
}
