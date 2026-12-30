import { FACET_IDS, facetById } from "../facets/registry.ts";
import type { Facet } from "@/lib/types/titles";

/** The facet fields of one installed pack rule. */
export type FacetScopedRule = {
  templateId: string;
  /** Facets the pack declares, in its lowercase spelling. Empty means all. */
  appliedFacets: readonly string[];
  /** Facets the rule is narrowed to. Empty means it is not narrowed. */
  facetScope: readonly Facet[];
};

export type FacetScopeChange = { templateId: string; facets: Facet[] };

/** The facets a rule may be narrowed to: those its pack declares. */
export function declaredFacets(rule: FacetScopedRule): Facet[] {
  const declared = rule.appliedFacets.flatMap((value) => {
    const facet = facetById(value.trim().toUpperCase());
    return facet ? [facet.id] : [];
  });
  return declared.length > 0
    ? FACET_IDS.filter((facet) => declared.includes(facet))
    : [...FACET_IDS];
}

/**
 * The facets a rule is evaluated for. Empty when a pack update left the
 * narrowing and the declared facets with nothing in common: the rule then
 * applies nowhere.
 */
export function effectiveFacets(rule: FacetScopedRule): Facet[] {
  const declared = declaredFacets(rule);
  return rule.facetScope.length > 0
    ? declared.filter((facet) => rule.facetScope.includes(facet))
    : declared;
}

/** The facets a rule currently selects, whether saved or by default. */
export function selectedFacets(rule: FacetScopedRule): Facet[] {
  return rule.facetScope.length > 0
    ? [...rule.facetScope]
    : declaredFacets(rule);
}

/**
 * The scope to save after one facet is switched on or off, or null when the
 * rule would be left with no facet to apply to. Selecting every declared facet
 * saves no scope, so facets a later pack version adds are included.
 */
export function toggledFacetScope(
  rule: FacetScopedRule,
  facet: Facet,
  selected: boolean,
): Facet[] | null {
  const declared = declaredFacets(rule);
  const next = selectedFacets(rule).filter((value) => value !== facet);
  if (selected) next.push(facet);
  if (!declared.some((value) => next.includes(value))) return null;
  return declared.every((value) => next.includes(value)) ? [] : next;
}

/** The facets that cannot be switched off: the last one a rule applies to. */
export function lockedFacets(rule: FacetScopedRule): Facet[] {
  return selectedFacets(rule).filter(
    (facet) => toggledFacetScope(rule, facet, false) === null,
  );
}

/**
 * The facets a whole pack can be narrowed by at once, or an empty list when
 * its rules declare different facets or only one.
 */
export function packWideFacets(rules: readonly FacetScopedRule[]): Facet[] {
  const [first, ...rest] = rules.map(declaredFacets);
  if (!first || first.length < 2 || rest.length === 0) return [];
  return rest.every(
    (declared) =>
      declared.length === first.length &&
      declared.every((facet) => first.includes(facet)),
  )
    ? first
    : [];
}

/** The facets every rule of a pack is evaluated for. */
export function packWideSelection(rules: readonly FacetScopedRule[]): Facet[] {
  const effective = rules.map(effectiveFacets);
  return FACET_IDS.filter(
    (facet) =>
      effective.length > 0 && effective.every((list) => list.includes(facet)),
  );
}

/**
 * One facet switched on or off for every rule of a pack, or null when a rule
 * would be left with no facet.
 */
export function toggledPackFacetScopes(
  rules: readonly FacetScopedRule[],
  facet: Facet,
  selected: boolean,
): FacetScopeChange[] | null {
  const changes: FacetScopeChange[] = [];
  for (const rule of rules) {
    const facets = toggledFacetScope(rule, facet, selected);
    if (facets === null) return null;
    changes.push({ templateId: rule.templateId, facets });
  }
  return changes;
}

/** The facets that cannot be switched off for the pack as a whole. */
export function lockedPackFacets(rules: readonly FacetScopedRule[]): Facet[] {
  return packWideSelection(rules).filter(
    (facet) => toggledPackFacetScopes(rules, facet, false) === null,
  );
}

/** The one facet two selections differ by, and whether `next` has it. */
export function facetToggle(
  current: readonly Facet[],
  next: readonly Facet[],
): { facet: Facet; selected: boolean } | null {
  const added = next.find((facet) => !current.includes(facet));
  if (added) return { facet: added, selected: true };
  const removed = current.find((facet) => !next.includes(facet));
  return removed ? { facet: removed, selected: false } : null;
}

/**
 * The facets an editable copy of a rule starts with. A copy has no scope of
 * its own and an empty list means every facet, so a rule that applies nowhere
 * keeps the facets it was narrowed to.
 */
export function copiedFacets(rule: FacetScopedRule): string[] {
  if (rule.facetScope.length === 0) return [...rule.appliedFacets];
  const effective = effectiveFacets(rule);
  return (effective.length > 0 ? effective : rule.facetScope).map((facet) =>
    facet.toLowerCase(),
  );
}
