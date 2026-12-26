import type {
  TourDefinition,
  TourGate,
  TourGateContext,
  TourStep,
  TourTarget,
} from "./types.ts";

/** A gate lets a step or tour through only when it answers `true`. */
function passes(gate: TourGate | undefined, context: TourGateContext): boolean {
  return gate ? gate(context) === true : true;
}

/** The server accepts this many tour ids in one progress update. */
export const MAX_TOURS_PER_RECORD = 32;

/** Tour ids the server accepts: 1 to 64 lowercase letters, digits, dots or hyphens. */
const TOUR_ID_PATTERN = /^[a-z0-9][a-z0-9.-]{0,63}$/;

/** Stands for the viewer's first catalog in a step's path. */
const CATALOG_PARAM = ":catalog";

function pathNamesCatalog(step: TourStep): boolean {
  return (
    step.path?.hops.some((hop) => hop.route.includes(CATALOG_PARAM)) ?? false
  );
}

function withCatalog(step: TourStep, catalogView: string): TourStep {
  if (!step.path) return step;
  const fill = (text: string) => text.replace(CATALOG_PARAM, catalogView);
  return {
    ...step,
    path: {
      ...step.path,
      hops: step.path.hops.map((hop) => ({
        ...hop,
        labelKey: fill(hop.labelKey),
        target: hop.target.map(fill),
        route: fill(hop.route),
      })),
    },
  };
}

/** A request-only viewer has a flat menu and no automation to read about. */
function forRequester(step: TourStep): TourStep {
  return {
    ...step,
    bodyKey: step.requesterBodyKey ?? step.bodyKey,
    path: step.path && {
      hops: step.path.hops.map((hop) => ({
        ...hop,
        labelKey: hop.requesterLabelKey ?? hop.labelKey,
      })),
    },
  };
}

/** The page a step is about, or undefined for one that stays where it is. */
export function stepRoute(step: TourStep | undefined): string | undefined {
  return step?.path?.hops.at(-1)?.route;
}

/**
 * What a step lights on the way to its target, in order: the menu entries that
 * lead to its page, then the control that opens its panel.
 */
export function stepStops(step: TourStep | undefined): readonly TourTarget[] {
  return [
    ...(step?.path?.hops.map((hop) => hop.target) ?? []),
    ...(step?.panel?.opener ? [step.panel.opener] : []),
  ];
}

/**
 * The steps of a tour this viewer can use, in order, each pointing at the
 * element this viewer's layout has: on a phone, `mobileTarget` when it has
 * one. A step about a catalog is left out for a viewer who sees none.
 */
export function visibleSteps(
  tour: TourDefinition,
  context: TourGateContext,
): TourStep[] {
  return tour.steps
    .filter(
      (step) =>
        passes(step.when, context) &&
        (context.catalogView !== null || !pathNamesCatalog(step)),
    )
    .map((step) => withCatalog(step, context.catalogView ?? ""))
    .map((step) =>
      context.permissions.requestOnly ? forRequester(step) : step,
    )
    .map((step) =>
      context.isMobile && step.mobileTarget
        ? { ...step, target: step.mobileTarget }
        : step,
    );
}

function isOfferable(tour: TourDefinition, context: TourGateContext): boolean {
  return passes(tour.when, context) && visibleSteps(tour, context).length > 0;
}

/** Orders `0.9.0` before `0.10.0`; a missing release sorts first. */
export function compareReleases(left?: string, right?: string): number {
  const parts = (value?: string) =>
    (value ?? "").split(".").map((part) => Number.parseInt(part, 10) || 0);
  const a = parts(left);
  const b = parts(right);
  for (let index = 0; index < Math.max(a.length, b.length); index += 1) {
    const difference = (a[index] ?? 0) - (b[index] ?? 0);
    if (difference !== 0) return difference;
  }
  return 0;
}

/**
 * The one tour to offer now, or null. Onboarding comes first for an account
 * that has not had it; otherwise the newest unseen highlights tour, so an
 * account that skipped several releases sees one tour, not a queue of them.
 */
export function nextTourToOffer(
  registry: readonly TourDefinition[],
  recorded: ReadonlySet<string>,
  context: TourGateContext,
): TourDefinition | null {
  const unseen = registry.filter(
    (tour) => !recorded.has(tour.id) && isOfferable(tour, context),
  );
  const onboarding = unseen.find((tour) => tour.kind === "onboarding");
  if (onboarding) return onboarding;
  const highlights = unseen
    .filter((tour) => tour.kind === "highlights")
    .sort((left, right) => compareReleases(right.release, left.release));
  return highlights[0] ?? null;
}

/**
 * The tours to record when `tour` ends, finished or skipped. Onboarding also
 * settles every highlights tour, since a new account has nothing to catch up
 * on; a highlights tour also settles the older ones it supersedes.
 */
export function toursSettledBy(
  tour: TourDefinition,
  registry: readonly TourDefinition[],
  recorded: ReadonlySet<string>,
): string[] {
  const settled = registry.filter(
    (candidate) =>
      candidate.id !== tour.id &&
      !recorded.has(candidate.id) &&
      candidate.kind === "highlights" &&
      (tour.kind === "onboarding" ||
        compareReleases(candidate.release, tour.release) <= 0),
  );
  return [tour.id, ...settled.map((candidate) => candidate.id)].slice(
    0,
    MAX_TOURS_PER_RECORD,
  );
}

/**
 * Mistakes in a tour registry, as sentences for a test to print. An empty list
 * means the registry is sound. `hasKey` reports whether a translation exists.
 */
export function registryProblems(
  registry: readonly TourDefinition[],
  hasKey: (key: string) => boolean,
): string[] {
  const problems: string[] = [];
  const ids = new Set<string>();
  let onboardingTours = 0;
  for (const tour of registry) {
    if (!TOUR_ID_PATTERN.test(tour.id)) {
      problems.push(`tour id ${JSON.stringify(tour.id)} is not a valid id`);
    }
    if (ids.has(tour.id)) {
      problems.push(`tour id ${tour.id} is used twice`);
    }
    ids.add(tour.id);
    if (tour.kind === "onboarding") onboardingTours += 1;
    if (tour.kind === "highlights" && !tour.release) {
      problems.push(`highlights tour ${tour.id} names no release`);
    }
    if (tour.steps.length === 0) {
      problems.push(`tour ${tour.id} has no steps`);
    }
    const stepIds = new Set<string>();
    for (const step of tour.steps) {
      if (stepIds.has(step.id)) {
        problems.push(`tour ${tour.id} repeats step ${step.id}`);
      }
      stepIds.add(step.id);
      const keys = [step.titleKey, step.bodyKey];
      if (step.requesterBodyKey) keys.push(step.requesterBodyKey);
      if (step.path) {
        if (step.path.section) keys.push(`nav.group.${step.path.section}`);
        // A catalog's own label is checked for the first of them.
        for (const hop of withCatalog(step, "movies").path?.hops ?? []) {
          keys.push(hop.labelKey);
          if (hop.requesterLabelKey) keys.push(hop.requesterLabelKey);
        }
      }
      for (const key of keys) {
        if (!hasKey(key)) {
          problems.push(
            `tour ${tour.id} step ${step.id} uses missing key ${key}`,
          );
        }
      }
      if (step.target && step.target.length === 0) {
        problems.push(`tour ${tour.id} step ${step.id} has an empty target`);
      }
      if (step.fallbackTarget && step.fallbackTarget.length === 0) {
        problems.push(
          `tour ${tour.id} step ${step.id} has an empty fallback target`,
        );
      }
      if (step.fallbackTarget && !step.target) {
        problems.push(
          `tour ${tour.id} step ${step.id} has a fallback but no target`,
        );
      }
      if (step.path) {
        if (step.path.hops.length === 0) {
          problems.push(`tour ${tour.id} step ${step.id} has an empty path`);
        }
        if (step.path.hops.some((hop) => hop.target.length === 0)) {
          problems.push(
            `tour ${tour.id} step ${step.id} has a hop with no target`,
          );
        }
        if (!step.load) {
          problems.push(
            `tour ${tour.id} step ${step.id} opens ${stepRoute(step)} without loading it ahead`,
          );
        }
      }
      if (step.panel?.opener?.length === 0) {
        problems.push(
          `tour ${tour.id} step ${step.id} has a panel with an empty opener`,
        );
      }
      if (step.mobileTarget && step.mobileTarget.length === 0) {
        problems.push(
          `tour ${tour.id} step ${step.id} has an empty mobile target`,
        );
      }
    }
  }
  if (onboardingTours > 1) {
    problems.push(`${onboardingTours} onboarding tours; there is one`);
  }
  return problems;
}
