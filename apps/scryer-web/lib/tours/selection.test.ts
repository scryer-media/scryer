import assert from "node:assert/strict";
import test from "node:test";

import en from "../i18n/locales/en.ts";
import { resolveAppRoute } from "../utils/routing.ts";
import { TOUR_REGISTRY } from "./registry.ts";
import {
  MAX_TOURS_PER_RECORD,
  compareReleases,
  nextTourToOffer,
  registryProblems,
  stepRoute,
  stepStops,
  toursSettledBy,
  visibleSteps,
} from "./selection.ts";
import type {
  TourDefinition,
  TourGateContext,
  TourPath,
  TourStep,
} from "./types.ts";

const dictionary = en as Record<string, string>;

function step(id: string, extra: Partial<TourStep> = {}): TourStep {
  return { id, titleKey: "label.back", bodyKey: "label.close", ...extra };
}

const pathTo = (...routes: string[]): TourPath => ({
  section: "catalogs",
  hops: routes.map((route) => ({
    labelKey: "nav.:catalog",
    target: ["root-sidebar-nav", ":catalog"],
    route,
  })),
});

const context = {
  isMobile: false,
  catalogView: "movies",
  transcodingAvailable: false,
  permissions: { canRequestMedia: true, canManageConfig: false },
} as unknown as TourGateContext;

const onboarding: TourDefinition = {
  id: "onboarding",
  kind: "onboarding",
  steps: [step("welcome")],
};
const highlights = (
  release: string,
  steps = [step("new")],
): TourDefinition => ({
  id: `release-${release}`,
  kind: "highlights",
  release,
  steps,
});

test("the shipped registry is sound", () => {
  assert.deepEqual(
    registryProblems(TOUR_REGISTRY, (key) => key in dictionary),
    [],
  );
});

test("registry problems name bad ids, duplicates, missing keys and releases", () => {
  const problems = registryProblems(
    [
      { id: "Bad Id", kind: "onboarding", steps: [step("a"), step("a")] },
      {
        id: "dup",
        kind: "highlights",
        steps: [step("b", { titleKey: "tours.absent" })],
      },
      { id: "dup", kind: "onboarding", steps: [] },
    ],
    (key) => key in dictionary,
  );
  assert.deepEqual(problems, [
    'tour id "Bad Id" is not a valid id',
    "tour Bad Id repeats step a",
    "highlights tour dup names no release",
    "tour dup step b uses missing key tours.absent",
    "tour id dup is used twice",
    "tour dup has no steps",
    "2 onboarding tours; there is one",
  ]);
});

test("releases compare numerically", () => {
  assert.ok(compareReleases("0.10.0", "0.9.9") > 0);
  assert.ok(compareReleases("0.23.0", "0.23.0") === 0);
  assert.ok(compareReleases(undefined, "0.1.0") < 0);
});

test("a new account is offered onboarding before any highlights", () => {
  const registry = [highlights("0.23.0"), onboarding];
  assert.equal(nextTourToOffer(registry, new Set(), context)?.id, "onboarding");
});

test("an onboarded account is offered only the newest unseen highlights", () => {
  const registry = [onboarding, highlights("0.9.0"), highlights("0.10.0")];
  assert.equal(
    nextTourToOffer(registry, new Set(["onboarding"]), context)?.id,
    "release-0.10.0",
  );
  assert.equal(
    nextTourToOffer(
      registry,
      new Set(["onboarding", "release-0.10.0", "release-0.9.0"]),
      context,
    ),
    null,
  );
});

test("gated steps and tours are left out, and a tour with no usable step is not offered", () => {
  const configOnly = step("rules", {
    when: ({ permissions }) => permissions.canManageConfig,
  });
  const tour = highlights("0.23.0", [step("open"), configOnly]);
  assert.deepEqual(
    visibleSteps(tour, context).map((visible) => visible.id),
    ["open"],
  );
  const onlyConfig = highlights("0.24.0", [configOnly]);
  const hidden: TourDefinition = { ...highlights("0.25.0"), when: () => false };
  assert.equal(
    nextTourToOffer(
      [tour, onlyConfig, hidden],
      new Set(["onboarding"]),
      context,
    )?.id,
    "release-0.23.0",
  );
});

test("onboarding settles every highlights tour; highlights settle older ones only", () => {
  const registry = [
    onboarding,
    highlights("0.9.0"),
    highlights("0.10.0"),
    highlights("0.11.0"),
  ];
  assert.deepEqual(toursSettledBy(onboarding, registry, new Set()), [
    "onboarding",
    "release-0.9.0",
    "release-0.10.0",
    "release-0.11.0",
  ]);
  assert.deepEqual(
    toursSettledBy(
      registry[2],
      registry,
      new Set(["onboarding", "release-0.9.0"]),
    ),
    ["release-0.10.0"],
  );
});

test("one record never names more tours than the server accepts", () => {
  const many = Array.from({ length: 40 }, (_, index) =>
    highlights(`0.${index}.0`),
  );
  assert.equal(
    toursSettledBy(onboarding, [onboarding, ...many], new Set()).length,
    MAX_TOURS_PER_RECORD,
  );
});

test("a phone spotlights a step's mobile target and keeps the rest", () => {
  const tour: TourDefinition = {
    id: "onboarding",
    kind: "onboarding",
    steps: [
      step("search", { target: ["desktop"], mobileTarget: ["phone"] }),
      step("plain", { target: ["desktop"] }),
    ],
  };
  const targets = (isMobile: boolean) =>
    visibleSteps(tour, { ...context, isMobile }).map((item) => item.target);
  assert.deepEqual(targets(false), [["desktop"], ["desktop"]]);
  assert.deepEqual(targets(true), [["phone"], ["desktop"]]);
});

test("onboarding shows each account only the stops it can open", () => {
  const tour = TOUR_REGISTRY.find((item) => item.kind === "onboarding");
  assert.ok(tour);
  const stepIds = (
    permissions: Record<string, boolean>,
    isMobile = false,
  ): string[] =>
    visibleSteps(tour, {
      isMobile,
      catalogView: "movies",
      permissions,
    } as unknown as TourGateContext).map((item) => item.id);

  const admin = {
    canViewCatalog: true,
    canRequestMedia: true,
    canManageTitle: true,
    canAccessActivity: true,
    canAccessLists: true,
    canManageSystemSettings: true,
    canManageCatalogSettings: true,
  };
  assert.deepEqual(stepIds(admin), [
    "welcome",
    "search",
    "libraries",
    "discover",
    "lists",
    "activity",
    "indexers",
    "media-servers",
    "quality-profiles",
    "rules",
    "notifications",
    "plugins",
  ]);
  assert.deepEqual(
    stepIds({
      canViewCatalog: true,
      canRequestMedia: true,
      canAccessLists: true,
    }),
    ["welcome", "search", "libraries", "discover", "lists"],
  );
  // Each stop opens its own page, so a phone gets the same tour.
  assert.deepEqual(stepIds(admin, true), stepIds(admin));
});

test("the 0.24.0 tour shows each account only the additions it can use", () => {
  const tour = TOUR_REGISTRY.find((item) => item.id === "release-0.24.0");
  assert.ok(tour);
  const stepIds = (
    permissions: Record<string, boolean>,
    transcodingAvailable = false,
  ): string[] =>
    visibleSteps(tour, {
      isMobile: false,
      catalogView: "movies",
      transcodingAvailable,
      permissions,
    } as unknown as TourGateContext).map((item) => item.id);
  const manager = {
    canViewCatalog: true,
    canAccessActivity: true,
    canViewLibraryInternals: true,
    canManageLibrarySettings: true,
    canManageCatalogSettings: true,
  };
  assert.deepEqual(stepIds(manager, true), [
    "welcome",
    "quality-profiles",
    "filters",
    "overlays",
    "transcoding",
    "jobs",
    "notifications",
    "appearance",
  ]);
  assert.ok(
    !stepIds(manager, false).includes("transcoding"),
    "transcoding is shown only where it is offered",
  );
  assert.ok(
    !stepIds({ canViewCatalog: true }, true).includes("transcoding"),
    "transcoding needs catalog settings management",
  );
  assert.ok(
    !stepIds({ canAccessActivity: true }).includes("jobs"),
    "someone who only resolves imports never sees the running jobs",
  );
  assert.deepEqual(stepIds({ canViewCatalog: true }), [
    "welcome",
    "filters",
    "notifications",
    "appearance",
  ]);
});

test("a catalog step opens the viewer's first catalog, and needs one", () => {
  const tour: TourDefinition = {
    id: "onboarding",
    kind: "onboarding",
    steps: [
      step("welcome"),
      step("library", { path: pathTo("/:catalog", "/:catalog/settings") }),
    ],
  };
  const routes = (catalogView: string | null) =>
    visibleSteps(tour, { ...context, catalogView }).map(stepRoute);
  assert.deepEqual(routes("anime"), [undefined, "/anime/settings"]);
  const [, library] = visibleSteps(tour, { ...context, catalogView: "anime" });
  assert.deepEqual(library?.path?.hops[0], {
    labelKey: "nav.anime",
    target: ["root-sidebar-nav", "anime"],
    route: "/anime",
  });
  assert.deepEqual(routes(null), [undefined]);
});

test("no shipped step stops at the sidebar instead of opening the page", () => {
  for (const tour of TOUR_REGISTRY) {
    for (const entry of tour.steps) {
      assert.ok(
        !entry.target?.[0]?.startsWith("root-sidebar"),
        `tour ${tour.id} step ${entry.id} only points at the sidebar`,
      );
    }
  }
});

test("a step's panel opens after its page, from the control that opens it", () => {
  const opener = ["notification-center-trigger"];
  const panel = { id: "notifications" as const, opener };
  assert.deepEqual(stepStops(step("bell", { panel })), [opener]);
  assert.deepEqual(stepStops(step("bell", { panel, path: pathTo("/lists") })), [
    ["root-sidebar-nav", ":catalog"],
    opener,
  ]);
  // A panel that is part of its page needs nothing to open it.
  assert.deepEqual(
    stepStops(step("running", { panel: { id: "runningJobs" } })),
    [],
  );
  assert.deepEqual(stepStops(step("plain")), []);
});

test("registry problems name a path that cannot be walked", () => {
  const load = async () => undefined;
  const problems = registryProblems(
    [
      {
        id: "onboarding",
        kind: "onboarding",
        steps: [
          step("a", { path: pathTo("/lists") }),
          step("b", { path: pathTo(), load }),
          step("c", {
            path: {
              section: "absent",
              hops: [{ labelKey: "nav.absent", target: [], route: "/lists" }],
            },
            load,
          }),
        ],
      },
    ],
    (key) => key in dictionary,
  );
  assert.deepEqual(problems, [
    "tour onboarding step a opens /lists without loading it ahead",
    "tour onboarding step b has an empty path",
    "tour onboarding step c uses missing key nav.group.absent",
    "tour onboarding step c uses missing key nav.absent",
    "tour onboarding step c has a hop with no target",
  ]);
});

test("registry problems name a fallback target with nothing to stand in for", () => {
  const problems = registryProblems(
    [
      {
        id: "onboarding",
        kind: "onboarding",
        steps: [
          step("a", { fallbackTarget: ["settings-plugins-panel-toggle"] }),
          step("b", { target: ["settings-plugins-panel"], fallbackTarget: [] }),
        ],
      },
    ],
    (key) => key in dictionary,
  );
  assert.deepEqual(problems, [
    "tour onboarding step a has a fallback but no target",
    "tour onboarding step b has an empty fallback target",
  ]);
});

// A redirect leaves the app shell for a moment, which would end the tour.
test("no shipped step opens a page that redirects", () => {
  for (const tour of TOUR_REGISTRY) {
    for (const item of tour.steps) {
      for (const hop of item.path?.hops ?? []) {
        const route = hop.route.replace(":catalog", "movies");
        assert.equal(
          resolveAppRoute(route).kind,
          "canonical",
          `${tour.id}/${item.id} opens ${route}`,
        );
      }
    }
  }
});

test("a request-only viewer's tour names the menu they have", () => {
  const onboardingTour = TOUR_REGISTRY.find((item) => item.id === "onboarding");
  assert.ok(onboardingTour);
  const stepsFor = (requestOnly: boolean) =>
    visibleSteps(onboardingTour, {
      ...context,
      permissions: { canRequestMedia: true, requestOnly },
    } as unknown as TourGateContext);

  const requester = stepsFor(true);
  assert.deepEqual(
    requester.map((item) => item.id),
    ["welcome", "search", "discover"],
  );
  for (const item of requester)
    assert.equal(item.bodyKey, item.requesterBodyKey);
  assert.equal(requester[2]?.path?.section, undefined);
  assert.equal(requester[2]?.path?.hops[0]?.labelKey, "nav.group.discover");

  const other = stepsFor(false);
  assert.equal(other[2]?.path?.section, "discover");
  assert.equal(other[2]?.path?.hops[0]?.labelKey, "nav.discovery");
  for (const item of other)
    assert.notEqual(item.bodyKey, item.requesterBodyKey);
});
