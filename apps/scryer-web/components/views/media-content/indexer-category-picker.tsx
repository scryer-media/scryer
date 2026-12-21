import * as React from "react";
import { createPortal } from "react-dom";
import { useTranslate } from "@/lib/context/translate-context";
import { Button } from "@/components/ui/button";
import { selectTriggerClassName } from "@/components/ui/select";
import { Checkbox } from "@/components/ui/checkbox";
import {
  Input,
  integerInputProps,
  sanitizeDigits,
} from "@/components/ui/input";
import { resolveFloatingPanelPlacement } from "@/lib/floating-panel";
import { selectorId } from "@/lib/utils/dom-ids";
import { overlayCapsCategories } from "@/lib/utils/indexer-caps-categories";
import type { IndexerCapsCategory } from "@/lib/types/indexers";
import { ChevronDown } from "lucide-react";

export type ViewCategoryId = "MOVIE" | "SERIES" | "ANIME";
type CategoryPickerScope = ViewCategoryId | "RAW";

export type IndexerCategoryDefinition = {
  code: string;
  labelKey: keyof typeof indexerCategoryLabelMap;
};

export type IndexerCategoryGroupDefinition = {
  labelKey: keyof typeof indexerCategoryGroupLabelMap;
  code: string;
  categories: IndexerCategoryDefinition[];
};

export const indexerCategoryGroupLabelMap = {
  series: "settings.indexerCategorySeries",
  movies: "settings.indexerCategoryMovies",
  other: "settings.indexerCategoryOther",
  foreign: "settings.indexerCategoryForeign",
  sd: "settings.indexerCategorySd",
  hd: "settings.indexerCategoryHd",
  uhd: "settings.indexerCategoryUhd",
  anime: "settings.indexerCategoryAnime",
  documentary: "settings.indexerCategoryDocumentary",
  sport: "settings.indexerCategorySport",
  bluRay: "settings.indexerCategoryBluRay",
  threeD: "settings.indexerCategoryThreeD",
  misc: "settings.indexerCategoryMisc",
} as const;

export const indexerCategoryLabelMap: Record<string, string> = {
  "5020": "settings.indexerCategoryForeign",
  "5030": "settings.indexerCategorySd",
  "5040": "settings.indexerCategoryHd",
  "5045": "settings.indexerCategoryUhd",
  "5050": "settings.indexerCategoryOther",
  "5060": "settings.indexerCategorySport",
  "5070": "settings.indexerCategoryAnime",
  "5080": "settings.indexerCategoryDocumentary",
  "8010": "settings.indexerCategoryMisc",
  "2010": "settings.indexerCategoryForeign",
  "2020": "settings.indexerCategoryOther",
  "2030": "settings.indexerCategorySd",
  "2040": "settings.indexerCategoryHd",
  "2045": "settings.indexerCategoryUhd",
  "2050": "settings.indexerCategoryBluRay",
  "2060": "settings.indexerCategoryThreeD",
};

export const INDEXER_CATEGORY_DEFINITIONS: Record<
  string,
  IndexerCategoryGroupDefinition
> = {
  series: {
    labelKey: "series",
    code: "5000",
    categories: [
      { code: "5020", labelKey: "settings.indexerCategoryForeign" },
      { code: "5030", labelKey: "settings.indexerCategorySd" },
      { code: "5040", labelKey: "settings.indexerCategoryHd" },
      { code: "5045", labelKey: "settings.indexerCategoryUhd" },
      { code: "5050", labelKey: "settings.indexerCategoryOther" },
      { code: "5060", labelKey: "settings.indexerCategorySport" },
      { code: "5070", labelKey: "settings.indexerCategoryAnime" },
      { code: "5080", labelKey: "settings.indexerCategoryDocumentary" },
    ],
  },
  movies: {
    labelKey: "movies",
    code: "2000",
    categories: [
      { code: "2010", labelKey: "settings.indexerCategoryForeign" },
      { code: "2020", labelKey: "settings.indexerCategoryOther" },
      { code: "2030", labelKey: "settings.indexerCategorySd" },
      { code: "2040", labelKey: "settings.indexerCategoryHd" },
      { code: "2045", labelKey: "settings.indexerCategoryUhd" },
      { code: "2050", labelKey: "settings.indexerCategoryBluRay" },
      { code: "2060", labelKey: "settings.indexerCategoryThreeD" },
    ],
  },
  other: {
    labelKey: "other",
    code: "8000",
    categories: [{ code: "8010", labelKey: "settings.indexerCategoryMisc" }],
  },
};

export const INDEXER_CATEGORY_GROUPS_BY_SCOPE: Record<
  CategoryPickerScope,
  Array<"movies" | "series" | "other">
> = {
  MOVIE: ["movies", "other"],
  SERIES: ["series", "other"],
  ANIME: ["series", "other"],
  RAW: ["movies", "series", "other"],
};

export function sortCategoryCodes(values: string[]): string[] {
  return [...values].sort((left, right) => {
    const leftNumber = Number.parseInt(left, 10);
    const rightNumber = Number.parseInt(right, 10);

    if (Number.isNaN(leftNumber) || Number.isNaN(rightNumber)) {
      if (Number.isNaN(leftNumber) && Number.isNaN(rightNumber)) {
        return left.localeCompare(right, undefined, {
          numeric: true,
          sensitivity: "base",
        });
      }
      return Number.isNaN(leftNumber) ? 1 : -1;
    }

    return leftNumber === rightNumber
      ? left.localeCompare(right, undefined, {
          numeric: true,
          sensitivity: "base",
        })
      : leftNumber - rightNumber;
  });
}

export function normalizeCategoryCodes(values: string[]): string[] {
  const seen = new Set<string>();
  const next: string[] = [];
  for (const value of values) {
    const normalized = value.trim();
    if (!normalized || seen.has(normalized)) {
      continue;
    }
    seen.add(normalized);
    next.push(normalized);
  }
  return next;
}

function formatTagsInput(tags: string[]): string {
  return tags.join(", ");
}

export function formatCategoryCodeList(codes: string[]): string {
  return formatTagsInput(sortCategoryCodes(normalizeCategoryCodes(codes)));
}

export function getSortedCategoryCodesByScope(
  scope: CategoryPickerScope,
  values: string[],
) {
  const normalized = normalizeCategoryCodes(values);
  const scopeGroups = INDEXER_CATEGORY_GROUPS_BY_SCOPE[scope]
    .map((groupKey) => {
      const group = INDEXER_CATEGORY_DEFINITIONS[groupKey];
      return [group.code, ...group.categories.map((category) => category.code)];
    })
    .flat();
  const orderedKnownCodes = scopeGroups.filter((code) =>
    normalized.includes(code),
  );
  const unknownCodes = normalized.filter((code) => !scopeGroups.includes(code));
  return [...orderedKnownCodes, ...unknownCodes];
}

function knownCategoryCodesForScope(scope: CategoryPickerScope): Set<string> {
  return new Set(
    INDEXER_CATEGORY_GROUPS_BY_SCOPE[scope].flatMap((groupKey) => {
      const group = INDEXER_CATEGORY_DEFINITIONS[groupKey];
      return [group.code, ...group.categories.map((category) => category.code)];
    }),
  );
}

/**
 * Codes the routing entry carries that neither the standard newznab tree nor
 * the indexer's caps document lists for this scope: ids typed by hand, or
 * stale ones the indexer no longer advertises.
 */
export function customCategoryCodes(
  scope: CategoryPickerScope,
  values: string[],
  offeredCodes: ReadonlySet<string> = new Set(),
): string[] {
  const known = knownCategoryCodesForScope(scope);
  return normalizeCategoryCodes(values).filter(
    (code) => !known.has(code) && !offeredCodes.has(code),
  );
}

/**
 * Normalize a typed custom code. Newznab and torznab take numeric ids in the
 * `cat` parameter, so a name such as "Movies-DE" would be sent verbatim and
 * silently match nothing; only digits are accepted.
 */
export function parseCustomCategoryCode(raw: string): string | null {
  const trimmed = raw.trim();
  if (trimmed === "" || !/^\d+$/.test(trimmed)) {
    return null;
  }
  const withoutLeadingZeros = trimmed.replace(/^0+(?=\d)/, "");
  return withoutLeadingZeros;
}

type IndexerCategoryPickerProps = {
  value: string[];
  scope: CategoryPickerScope;
  disabled: boolean;
  /** Categories the indexer advertises in its caps document, if known. */
  capsCategories?: readonly IndexerCapsCategory[];
  triggerId?: string;
  panelId?: string;
  categoryIdPrefix?: string;
  categoriesLabel?: string;
  onChange: (categories: string[]) => void;
};

function isSameRect(previous: DOMRect | null, next: DOMRect): boolean {
  if (!previous) {
    return false;
  }
  return (
    previous.top === next.top &&
    previous.left === next.left &&
    previous.width === next.width &&
    previous.height === next.height &&
    previous.bottom === next.bottom &&
    previous.right === next.right
  );
}

const NO_CAPS_CATEGORIES: readonly IndexerCapsCategory[] = [];

export const IndexerCategoryPicker = React.memo(function IndexerCategoryPicker({
  value,
  scope,
  disabled,
  capsCategories = NO_CAPS_CATEGORIES,
  triggerId,
  panelId,
  categoryIdPrefix,
  onChange,
  categoriesLabel,
}: IndexerCategoryPickerProps) {
  const t = useTranslate();
  const pickerRef = React.useRef<HTMLDivElement>(null);
  const floatingPanelRef = React.useRef<HTMLDivElement>(null);
  const [isOpen, setIsOpen] = React.useState(false);
  const [draftCategories, setDraftCategories] = React.useState<string[]>(() =>
    getSortedCategoryCodesByScope(scope, value),
  );
  const [pickerRect, setPickerRect] = React.useState<DOMRect | null>(null);
  const panelScrollTopRef = React.useRef(0);

  // The panel is portalled, so any remount — a transient `disabled` flip while a
  // save is in flight, for instance — would otherwise drop the reader back at the
  // top of a long category list mid-selection.
  const attachFloatingPanel = React.useCallback(
    (node: HTMLDivElement | null) => {
      floatingPanelRef.current = node;
      if (node) {
        node.scrollTop = panelScrollTopRef.current;
      }
    },
    [],
  );

  const syncPickerRect = React.useCallback(() => {
    if (!pickerRef.current || typeof window === "undefined") {
      return;
    }
    const nextRect = pickerRef.current.getBoundingClientRect();
    setPickerRect((previous) =>
      isSameRect(previous, nextRect) ? previous : nextRect,
    );
  }, []);

  React.useEffect(() => {
    if (!isOpen) {
      panelScrollTopRef.current = 0;
      setDraftCategories(getSortedCategoryCodesByScope(scope, value));
      return;
    }
  }, [isOpen, scope, value]);

  React.useEffect(() => {
    if (!isOpen) {
      return;
    }
    syncPickerRect();
  }, [isOpen, scope, syncPickerRect]);

  React.useEffect(() => {
    if (!isOpen) {
      return;
    }
    const handlePointerDown = (event: MouseEvent) => {
      if (!pickerRef.current) {
        return;
      }
      if (
        !pickerRef.current?.contains(event.target as Node) &&
        !floatingPanelRef.current?.contains(event.target as Node)
      ) {
        setIsOpen(false);
      }
    };

    document.addEventListener("mousedown", handlePointerDown);
    window.addEventListener("scroll", syncPickerRect, true);
    window.addEventListener("resize", syncPickerRect, true);
    return () => {
      document.removeEventListener("mousedown", handlePointerDown);
      window.removeEventListener("scroll", syncPickerRect, true);
      window.removeEventListener("resize", syncPickerRect, true);
    };
  }, [isOpen, syncPickerRect]);

  const selectedSet = React.useMemo(
    () => new Set<string>(normalizeCategoryCodes(draftCategories)),
    [draftCategories],
  );
  const panelPlacement = React.useMemo(() => {
    if (!pickerRect) {
      return null;
    }
    return resolveFloatingPanelPlacement({
      anchorRect: pickerRect,
      desiredWidth: Math.max(260, Math.round(pickerRect.width)),
      desiredMaxHeight: 320,
    });
  }, [pickerRect]);

  // State updaters must stay pure: notifying the parent from inside one runs the
  // save twice under StrictMode and re-enters the parent mid-render.
  const toggleCategory = (code: string) => {
    if (disabled) {
      return;
    }
    const next = new Set(draftCategories.map((entry) => entry.trim()));
    if (next.has(code)) {
      next.delete(code);
    } else {
      next.add(code);
    }
    const sorted = getSortedCategoryCodesByScope(scope, Array.from(next));
    setDraftCategories(sorted);
    onChange(sorted);
  };

  const toggleCategoryHeader = (groupKey: "movies" | "series" | "other") => {
    toggleCategory(INDEXER_CATEGORY_DEFINITIONS[groupKey].code);
  };

  const capsOverlay = React.useMemo(
    () =>
      overlayCapsCategories(
        scope,
        capsCategories,
        knownCategoryCodesForScope(scope),
      ),
    [scope, capsCategories],
  );
  const capsOfferedCodes = React.useMemo(
    () => new Set(capsOverlay.extraCategories.map((category) => category.code)),
    [capsOverlay],
  );
  const [customCodeDraft, setCustomCodeDraft] = React.useState("");
  const customCodes = React.useMemo(
    () => customCategoryCodes(scope, draftCategories, capsOfferedCodes),
    [scope, draftCategories, capsOfferedCodes],
  );
  const parsedCustomCode = parseCustomCategoryCode(customCodeDraft);
  const canAddCustomCode =
    parsedCustomCode !== null && !selectedSet.has(parsedCustomCode);

  const addCustomCode = () => {
    if (!canAddCustomCode || parsedCustomCode === null) {
      return;
    }
    toggleCategory(parsedCustomCode);
    setCustomCodeDraft("");
  };

  // `disabled` deliberately does not gate this: it flips true for the moment a
  // routing save is in flight, and unmounting the portal on that blip is what made
  // the panel jump back to the top after every checkbox. Every control inside is
  // already disabled individually.
  const floatingPanel =
    isOpen && panelPlacement
      ? createPortal(
          <div
            id={panelId}
            ref={attachFloatingPanel}
            onScroll={(event) => {
              panelScrollTopRef.current = event.currentTarget.scrollTop;
            }}
            data-slot="floating-panel"
            className="z-50 overflow-y-auto rounded-xl border border-border bg-popover p-2"
            style={{
              position: "fixed",
              top: panelPlacement.top,
              left: panelPlacement.left,
              width: panelPlacement.width,
              maxHeight: panelPlacement.maxHeight,
            }}
          >
            {INDEXER_CATEGORY_GROUPS_BY_SCOPE[scope].map((groupKey) => {
              const group = INDEXER_CATEGORY_DEFINITIONS[groupKey];
              return (
                <div key={groupKey} className="mb-2 last:mb-0">
                  <label className="mb-1 flex items-center justify-between rounded-md px-2 py-1 text-sm capitalize text-foreground hover:bg-accent/60">
                    <span className="flex items-center gap-2">
                      <Checkbox
                        id={
                          categoryIdPrefix
                            ? selectorId(categoryIdPrefix, group.code)
                            : undefined
                        }
                        checked={selectedSet.has(group.code)}
                        onCheckedChange={() => toggleCategoryHeader(groupKey)}
                        aria-label={`${t("indexerCategory.labelCategory")}: ${t(group.labelKey)} ${group.code}`}
                        disabled={disabled}
                      />
                      {t(group.labelKey)}
                    </span>
                    <span className="text-xs font-[family-name:var(--font-code)] text-muted-foreground">
                      {group.code}
                    </span>
                  </label>
                  <div className="space-y-1 pl-3">
                    {group.categories.map((category) => (
                      <label
                        key={category.code}
                        className="flex items-center justify-between gap-3 rounded-md px-2 py-1 text-sm capitalize text-foreground hover:bg-accent/60"
                      >
                        <span className="flex items-center gap-2 text-foreground">
                          <Checkbox
                            id={
                              categoryIdPrefix
                                ? selectorId(categoryIdPrefix, category.code)
                                : undefined
                            }
                            checked={selectedSet.has(category.code)}
                            onCheckedChange={() =>
                              toggleCategory(category.code)
                            }
                            aria-label={`${t("indexerCategory.labelCategory")}: ${t(category.labelKey)} ${category.code}`}
                            disabled={disabled}
                          />
                          {t(category.labelKey)}
                          {capsOverlay.labelsByCode.has(category.code) ? (
                            <span className="truncate normal-case text-xs text-muted-foreground">
                              {capsOverlay.labelsByCode.get(category.code)}
                            </span>
                          ) : null}
                        </span>
                        <span className="text-xs font-[family-name:var(--font-code)] text-muted-foreground">
                          {category.code}
                        </span>
                      </label>
                    ))}
                  </div>
                </div>
              );
            })}
            {capsOverlay.extraCategories.length > 0 ? (
              <div className="mt-2 border-t border-border pt-2">
                <div className="mb-1 px-2 text-sm text-foreground">
                  {t("settings.indexerRoutingIndexerCategories")}
                </div>
                <div className="space-y-1 pl-3">
                  {capsOverlay.extraCategories.map((category) => (
                    <label
                      key={category.code}
                      className="flex items-center justify-between gap-3 rounded-md px-2 py-1 text-sm text-foreground hover:bg-accent/60"
                    >
                      <span className="flex min-w-0 items-center gap-2 text-foreground">
                        <Checkbox
                          id={
                            categoryIdPrefix
                              ? selectorId(categoryIdPrefix, category.code)
                              : undefined
                          }
                          checked={selectedSet.has(category.code)}
                          onCheckedChange={() => toggleCategory(category.code)}
                          aria-label={`${t("indexerCategory.labelCategory")}: ${category.label ?? category.code} ${category.code}`}
                          disabled={disabled}
                        />
                        <span className="truncate">
                          {category.label ?? category.code}
                        </span>
                      </span>
                      <span className="text-xs font-[family-name:var(--font-code)] text-muted-foreground">
                        {category.code}
                      </span>
                    </label>
                  ))}
                </div>
              </div>
            ) : null}
            <div className="mt-2 border-t border-border pt-2">
              <div className="mb-1 px-2 text-sm text-foreground">
                {t("settings.indexerRoutingCustomCategories")}
              </div>
              {customCodes.length > 0 ? (
                <div className="space-y-1 pl-3">
                  {customCodes.map((code) => (
                    <label
                      key={code}
                      className="flex items-center justify-between gap-3 rounded-md px-2 py-1 text-sm text-foreground hover:bg-accent/60"
                    >
                      <span className="flex items-center gap-2 text-foreground">
                        <Checkbox
                          id={
                            categoryIdPrefix
                              ? selectorId(categoryIdPrefix, code)
                              : undefined
                          }
                          checked={selectedSet.has(code)}
                          onCheckedChange={() => toggleCategory(code)}
                          aria-label={`${t("indexerCategory.labelCategory")}: ${code}`}
                          disabled={disabled}
                        />
                        {code}
                      </span>
                    </label>
                  ))}
                </div>
              ) : null}
              <form
                className="mt-1 flex items-center gap-2 px-2"
                onSubmit={(event) => {
                  event.preventDefault();
                  addCustomCode();
                }}
              >
                <Input
                  {...integerInputProps}
                  id={
                    categoryIdPrefix
                      ? selectorId(categoryIdPrefix, "custom-code")
                      : undefined
                  }
                  value={customCodeDraft}
                  onChange={(event) =>
                    setCustomCodeDraft(sanitizeDigits(event.target.value))
                  }
                  placeholder={t(
                    "settings.indexerRoutingCustomCategoryPlaceholder",
                  )}
                  aria-label={t("settings.indexerRoutingCustomCategories")}
                  disabled={disabled}
                  className="h-8 text-sm"
                />
                <Button
                  type="submit"
                  variant="secondary"
                  size="sm"
                  disabled={disabled || !canAddCustomCode}
                >
                  {t("settings.indexerRoutingCustomCategoryAdd")}
                </Button>
              </form>
            </div>
          </div>,
          document.body,
        )
      : null;

  return (
    <div ref={pickerRef} className="relative inline-block w-full">
      <button
        id={triggerId}
        type="button"
        data-slot="select-trigger"
        className={selectTriggerClassName({ className: "w-full" })}
        onClick={() => setIsOpen((previous) => !previous)}
        disabled={disabled}
        aria-label={categoriesLabel || t("settings.indexerRoutingCategories")}
      >
        <span
          className={`truncate text-left ${formatCategoryCodeList(draftCategories) ? "text-card-foreground" : "text-muted-foreground"}`}
        >
          {formatCategoryCodeList(draftCategories) ||
            t("settings.indexerRoutingCategoriesPlaceholder")}
        </span>
        <ChevronDown
          className={`h-4 w-4 shrink-0 text-[var(--scry-faint)] transition-transform ${isOpen ? "rotate-180" : ""}`}
        />
      </button>
      {floatingPanel}
    </div>
  );
});
