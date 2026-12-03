import { CalendarDays, History, ListChecks } from "lucide-react";

import {
  AddConditionButton,
  ConditionRowCard,
  FilterSection,
  TriStateChips,
  type FilterOption,
} from "@/components/common/filter-builder";
import {
  CatalogConditionSections,
  DateConditionFields,
  TextConditionsSection,
} from "@/components/views/media-content/catalog-condition-sections";
import { useTranslate } from "@/lib/context/translate-context";
import { useFacets } from "@/lib/facets/use-facets";
import type { TitleCatalogAdvancedFilters } from "@/lib/utils/title-catalog-query";
import {
  newHistoryEventTimeRow,
  type CalendarEntryKind,
  type CalendarFilterState,
  type HistoryActorKind,
  type HistoryFilterState,
  type PageChoice,
  type WantedFilterState,
  type WantedItemType,
} from "@/lib/utils/page-filter-state";

const ICON_CLASS = "h-3.5 w-3.5 shrink-0";

/**
 * Options a page offers, plus any a saved filter already picks, so a choice
 * hidden since it was saved can still be cleared.
 */
function keepPicked<Value extends string>(
  options: { value: Value; label: string; offered: boolean }[],
  choice: PageChoice<Value>,
): FilterOption[] {
  return options
    .filter(
      (option) =>
        option.offered ||
        choice.include.includes(option.value) ||
        choice.exclude.includes(option.value),
    )
    .map(({ value, label }) => ({ value, label }));
}

function choiceCount(choice: PageChoice<string>): number {
  return (
    (choice.include.length > 0 ? 1 : 0) + (choice.exclude.length > 0 ? 1 : 0)
  );
}

/** The catalog's title conditions, over titles of every visible facet. */
function TitleConditions({
  libraryIds,
  title,
  onChange,
}: {
  libraryIds: string[];
  title: TitleCatalogAdvancedFilters;
  onChange: (title: TitleCatalogAdvancedFilters) => void;
}) {
  return (
    <CatalogConditionSections
      facet={null}
      libraryIds={libraryIds}
      filters={title}
      onFiltersChange={(updates) => onChange({ ...title, ...updates })}
    />
  );
}

/** Wanted's conditions: the kind of item, then the conditions on its title. */
export function WantedFilterSections({
  state,
  onChange,
  libraryIds,
}: {
  state: WantedFilterState;
  onChange: (next: WantedFilterState) => void;
  /** Libraries the value lists are drawn from. */
  libraryIds: string[];
}) {
  const t = useTranslate();
  const { isVisible } = useFacets();
  const series = isVisible("SERIES") || isVisible("ANIME");
  const options = keepPicked<WantedItemType>(
    [
      {
        value: "MOVIE",
        label: t("pageFilters.itemMovie"),
        offered: isVisible("MOVIE"),
      },
      {
        value: "EPISODE",
        label: t("pageFilters.itemEpisode"),
        offered: series,
      },
      {
        value: "SPECIAL",
        label: t("pageFilters.itemSpecial"),
        offered: series,
      },
    ],
    state.itemTypes,
  );
  return (
    <div>
      <FilterSection
        icon={<ListChecks className={ICON_CLASS} aria-hidden="true" />}
        title={t("pageFilters.sectionItem")}
        count={choiceCount(state.itemTypes)}
      >
        <TriStateChips
          label={t("pageFilters.itemType")}
          options={options}
          include={state.itemTypes.include}
          exclude={state.itemTypes.exclude}
          onChange={(include, exclude) =>
            onChange({
              ...state,
              itemTypes: {
                include: include as WantedItemType[],
                exclude: exclude as WantedItemType[],
              },
            })
          }
        />
      </FilterSection>
      <TitleConditions
        libraryIds={libraryIds}
        title={state.title}
        onChange={(title) => onChange({ ...state, title })}
      />
    </div>
  );
}

/** Calendar's conditions: the kind of entry, its episode title, its title. */
export function CalendarFilterSections({
  state,
  onChange,
  libraryIds,
}: {
  state: CalendarFilterState;
  onChange: (next: CalendarFilterState) => void;
  libraryIds: string[];
}) {
  const t = useTranslate();
  const kindOptions: FilterOption[] = (
    [
      ["SERIES_PREMIERE", "pageFilters.kindSeriesPremiere"],
      ["SEASON_PREMIERE", "pageFilters.kindSeasonPremiere"],
      ["SEASON_FINALE", "pageFilters.kindSeasonFinale"],
      ["SPECIAL", "pageFilters.kindSpecial"],
    ] as const
  ).map(([value, key]) => ({ value, label: t(key) }));
  return (
    <div>
      <FilterSection
        icon={<CalendarDays className={ICON_CLASS} aria-hidden="true" />}
        title={t("pageFilters.sectionEntry")}
        count={choiceCount(state.kinds)}
      >
        <TriStateChips
          label={t("pageFilters.entryKind")}
          options={kindOptions}
          include={state.kinds.include}
          exclude={state.kinds.exclude}
          onChange={(include, exclude) =>
            onChange({
              ...state,
              kinds: {
                include: include as CalendarEntryKind[],
                exclude: exclude as CalendarEntryKind[],
              },
            })
          }
        />
      </FilterSection>
      <TextConditionsSection
        title={t("pageFilters.episodeTitle")}
        fields={[
          { value: "EPISODE_TITLE", label: t("pageFilters.episodeTitle") },
        ]}
        rows={state.episodeTitles}
        onRowsChange={(episodeTitles) => onChange({ ...state, episodeTitles })}
      />
      <TitleConditions
        libraryIds={libraryIds}
        title={state.title}
        onChange={(title) => onChange({ ...state, title })}
      />
    </div>
  );
}

/**
 * History's conditions: who started an event, when it happened, and the
 * conditions on its title.
 */
export function HistoryFilterSections({
  state,
  onChange,
  libraryIds,
}: {
  state: HistoryFilterState;
  onChange: (next: HistoryFilterState) => void;
  libraryIds: string[];
}) {
  const t = useTranslate();
  const actorOptions: FilterOption[] = (
    [
      ["USER", "pageFilters.actorUser"],
      ["ANONYMOUS", "pageFilters.actorAnonymous"],
      ["SYSTEM", "pageFilters.actorSystem"],
    ] as const
  ).map(([value, key]) => ({ value, label: t(key) }));
  const row = state.eventTime;
  return (
    <div>
      <FilterSection
        icon={<History className={ICON_CLASS} aria-hidden="true" />}
        title={t("pageFilters.sectionEvent")}
        count={choiceCount(state.actorKinds) + (row ? 1 : 0)}
      >
        <TriStateChips
          label={t("pageFilters.startedBy")}
          options={actorOptions}
          include={state.actorKinds.include}
          exclude={state.actorKinds.exclude}
          onChange={(include, exclude) =>
            onChange({
              ...state,
              actorKinds: {
                include: include as HistoryActorKind[],
                exclude: exclude as HistoryActorKind[],
              },
            })
          }
        />
        {row ? (
          <ConditionRowCard
            heading={
              <span className="text-[12.5px] font-semibold text-[var(--scry-text2)]">
                {t("pageFilters.eventTime")}
              </span>
            }
            onRemove={() => onChange({ ...state, eventTime: null })}
          >
            <DateConditionFields
              row={row}
              onChange={(patch) =>
                onChange({ ...state, eventTime: { ...row, ...patch } })
              }
            />
          </ConditionRowCard>
        ) : (
          <AddConditionButton
            label={t("pageFilters.addEventTime")}
            onClick={() =>
              onChange({ ...state, eventTime: newHistoryEventTimeRow() })
            }
          />
        )}
      </FilterSection>
      <TitleConditions
        libraryIds={libraryIds}
        title={state.title}
        onChange={(title) => onChange({ ...state, title })}
      />
    </div>
  );
}
