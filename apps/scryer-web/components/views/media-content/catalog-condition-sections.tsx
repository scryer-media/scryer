import * as React from "react";
import {
  CalendarRange,
  Globe2,
  HardDrive,
  LibraryBig,
  Ruler,
  Star,
  Type,
  X,
} from "lucide-react";
import { useClient } from "urql";

import {
  AddConditionButton,
  ChoiceChips,
  ConditionInput,
  ConditionRowCard,
  FilterCheckbox,
  FilterMatchToggle,
  FilterSection,
  FilterSelect,
  IncludeExcludeField,
  TriStateChips,
  type FilterListOption,
  type FilterOption,
} from "@/components/common/filter-builder";
import type { Translate } from "@/components/root/types";
import { getSubtitleLanguage } from "@/lib/constants/subtitle-languages";
import { useTranslate } from "@/lib/context/translate-context";
import {
  titleCatalogQualityProfileOptionsQuery,
  titleCatalogValueOptionsQuery,
} from "@/lib/graphql/queries";
import type { Facet } from "@/lib/types";
import { catalogFilterRowId } from "@/lib/utils/catalog-filter-persistence";
import { formatLanguage } from "@/lib/utils/media-info-format";
import {
  TITLE_CATALOG_MAX_CONDITIONS_PER_KIND,
  TITLE_CATALOG_MONITORED_SHARES,
  TITLE_CATALOG_NUMBER_OPERATORS,
  TITLE_CERTIFICATION_LEVELS,
  TITLE_CATALOG_RATING_OPERATORS,
  TITLE_CATALOG_RATING_SCALES,
  TITLE_CATALOG_TEXT_FIELDS,
  TITLE_CATALOG_TEXT_OPERATORS,
  TITLE_CATALOG_DATE_OPERATORS,
  titleCatalogDateInput,
  titleCatalogNumberInput,
  titleCatalogRatingInput,
  titleCatalogTextInput,
  type TitleCatalogAdvancedFilters,
  type TitleCatalogDateKind,
  type TitleCatalogDateOperator,
  type TitleCatalogDateRow,
  type TitleCatalogMatch,
  type TitleCatalogMonitoredShare,
  type TitleCatalogNumberField,
  type TitleCatalogNumberOperator,
  type TitleCatalogNumberRow,
  type TitleCatalogRatingOperator,
  type TitleCatalogRatingRow,
  type TitleCatalogTextField,
  type TitleCatalogTextOperator,
  type TitleCatalogTextRow,
  type TitleCatalogValueField,
  type TitleCatalogValueSelection,
} from "@/lib/utils/title-catalog-query";
import { ratingSourceInfo } from "@/lib/utils/title-ratings";

type FiltersChange = (updates: Partial<TitleCatalogAdvancedFilters>) => void;

const ICON_CLASS = "h-3.5 w-3.5 shrink-0";

const MOVIE_RATING_SOURCES = [
  "imdb",
  "tomatoes",
  "audience",
  "metacritic",
  "mcuser",
  "letterboxd",
  "tmdb",
  "tvdb",
  "trakt",
  "mdblist",
] as const;
const ANIME_RATING_SOURCES = [
  "imdb",
  "tmdb",
  "tvdb",
  "trakt",
  "mal",
  "anilist",
  "anidb",
  "mdblist",
] as const;

const MOVIE_DATE_KINDS: TitleCatalogDateKind[] = [
  "RELEASE",
  "DIGITAL_RELEASE",
  "ADDED",
];
const SERIES_DATE_KINDS: TitleCatalogDateKind[] = [
  "FIRST_AIRED",
  "EPISODE_AIRED",
  "RELEASE",
  "ADDED",
];
const ALL_DATE_KINDS: TitleCatalogDateKind[] = [
  "RELEASE",
  "DIGITAL_RELEASE",
  "FIRST_AIRED",
  "EPISODE_AIRED",
  "ADDED",
];
const MOVIE_NUMBER_FIELDS: TitleCatalogNumberField[] = [
  "SIZE_ON_DISK",
  "RUNTIME",
  "CERTIFICATION_LEVEL",
  "MINIMUM_AGE",
];
const SERIES_NUMBER_FIELDS: TitleCatalogNumberField[] = [
  "SIZE_ON_DISK",
  "AVERAGE_EPISODE_SIZE",
  "SEASON_COUNT",
  "EPISODE_PROGRESS",
  "RUNTIME",
  "CERTIFICATION_LEVEL",
  "MINIMUM_AGE",
];

function ratingSourceDisplay(source: string) {
  // "audience" is the Rotten Tomatoes audience score, shown as Popcornmeter.
  return ratingSourceInfo(source === "audience" ? "popcornmeter" : source);
}

function ratingSourceOption(source: string) {
  const { label, logoSrc } = ratingSourceDisplay(source);
  return {
    value: source,
    label,
    icon: logoSrc ? (
      <img
        src={logoSrc}
        alt=""
        aria-hidden="true"
        className="h-4 w-4 shrink-0 object-contain"
        loading="lazy"
      />
    ) : undefined,
  };
}

function ratingUnit(source: string): string {
  const scale = TITLE_CATALOG_RATING_SCALES[source];
  if (source === "tomatoes" || source === "audience") return "%";
  return scale === undefined ? "" : `/ ${scale}`;
}

function ratingPlaceholder(source: string): string {
  const scale = TITLE_CATALOG_RATING_SCALES[source] ?? 10;
  return String((scale * 7) / 10);
}

function ratingOperatorOptions(t: Translate): FilterOption[] {
  const labels: Record<TitleCatalogRatingOperator, string> = {
    AT_LEAST: t("filterBuilder.atLeast"),
    AT_MOST: t("filterBuilder.atMost"),
    BETWEEN: t("filterBuilder.between"),
  };
  return TITLE_CATALOG_RATING_OPERATORS.map((value) => ({
    value,
    label: labels[value],
  }));
}

function numberOperatorOptions(t: Translate): FilterOption[] {
  const labels: Record<TitleCatalogNumberOperator, string> = {
    AT_LEAST: t("filterBuilder.atLeast"),
    AT_MOST: t("filterBuilder.atMost"),
    EXACTLY: t("filterBuilder.exactly"),
    BETWEEN: t("filterBuilder.between"),
  };
  return TITLE_CATALOG_NUMBER_OPERATORS.map((value) => ({
    value,
    label: labels[value],
  }));
}

function dateOperatorOptions(t: Translate): FilterOption[] {
  const labels: Record<TitleCatalogDateOperator, string> = {
    IN_NEXT: t("filterBuilder.inNext"),
    IN_LAST: t("filterBuilder.inLast"),
    NOT_IN_NEXT: t("filterBuilder.notInNext"),
    NOT_IN_LAST: t("filterBuilder.notInLast"),
    BEFORE: t("filterBuilder.before"),
    AFTER: t("filterBuilder.after"),
    BETWEEN: t("filterBuilder.between"),
  };
  return TITLE_CATALOG_DATE_OPERATORS.map((value) => ({
    value,
    label: labels[value],
  }));
}

function textOperatorOptions(t: Translate): FilterOption[] {
  const labels: Record<TitleCatalogTextOperator, string> = {
    CONTAINS: t("filterBuilder.contains"),
    DOES_NOT_CONTAIN: t("filterBuilder.doesNotContain"),
    STARTS_WITH: t("filterBuilder.startsWith"),
    DOES_NOT_START_WITH: t("filterBuilder.doesNotStartWith"),
    ENDS_WITH: t("filterBuilder.endsWith"),
    DOES_NOT_END_WITH: t("filterBuilder.doesNotEndWith"),
    IS: t("filterBuilder.is"),
    IS_NOT: t("filterBuilder.isNot"),
  };
  return TITLE_CATALOG_TEXT_OPERATORS.map((value) => ({
    value,
    label: labels[value],
  }));
}

function dateKindLabel(t: Translate, kind: TitleCatalogDateKind): string {
  switch (kind) {
    case "RELEASE":
      return t("title.catalogFilters.dateRelease");
    case "DIGITAL_RELEASE":
      return t("title.catalogFilters.dateDigitalRelease");
    case "FIRST_AIRED":
      return t("title.catalogFilters.dateFirstAired");
    case "EPISODE_AIRED":
      return t("title.catalogFilters.dateEpisodeAired");
    case "ADDED":
      return t("title.catalogFilters.dateAdded");
  }
}

function textFieldLabel(t: Translate, field: TitleCatalogTextField): string {
  switch (field) {
    case "TITLE":
      return t("title.catalogFilters.textTitle");
    case "PATH":
      return t("title.catalogFilters.textPath");
    case "RELEASE_GROUP":
      return t("title.catalogFilters.releaseGroup");
    case "FILE_NAME":
      return t("title.catalogFilters.textFileName");
  }
}

function numberFieldLabel(
  t: Translate,
  field: TitleCatalogNumberField,
): string {
  switch (field) {
    case "SIZE_ON_DISK":
      return t("title.catalogFilters.sizeOnDisk");
    case "AVERAGE_EPISODE_SIZE":
      return t("title.catalogFilters.averageEpisodeSize");
    case "SEASON_COUNT":
      return t("title.catalogFilters.seasonCount");
    case "EPISODE_PROGRESS":
      return t("title.catalogFilters.episodeProgress");
    case "RUNTIME":
      return t("title.catalogFilters.runtime");
    case "MINIMUM_AGE":
      return t("title.catalogFilters.minimumAge");
    case "CERTIFICATION_LEVEL":
      return t("title.catalogFilters.certificationLevel");
  }
}

/** Each certification level, named by the labels it holds. */
const CERTIFICATION_LEVEL_OPTIONS: FilterOption[] =
  TITLE_CERTIFICATION_LEVELS.map(({ level, labels }) => ({
    value: String(level),
    label: labels.join(" · "),
  }));

function numberFieldUnit(t: Translate, field: TitleCatalogNumberField): string {
  switch (field) {
    case "SIZE_ON_DISK":
    case "AVERAGE_EPISODE_SIZE":
      return "GiB";
    case "EPISODE_PROGRESS":
      return "%";
    case "RUNTIME":
      return t("filterBuilder.unitMinutes");
    case "MINIMUM_AGE":
      return t("unit.years");
    case "SEASON_COUNT":
    case "CERTIFICATION_LEVEL":
      return "";
  }
}

let regionNames: Intl.DisplayNames | null | undefined;

function countryLabel(code: string): string {
  if (!/^[A-Za-z]{2}$/.test(code)) return code;
  try {
    regionNames ??= new Intl.DisplayNames(undefined, { type: "region" });
    return regionNames.of(code.toUpperCase()) ?? code;
  } catch {
    regionNames = null;
    return code;
  }
}

function languageLabel(code: string): string {
  return getSubtitleLanguage(code.toLowerCase())?.name ?? formatLanguage(code);
}

function valueLabel(
  t: Translate,
  field: TitleCatalogValueField,
  value: string,
): string {
  switch (field) {
    case "ORIGINAL_LANGUAGE":
      return languageLabel(value);
    case "COUNTRY":
      return countryLabel(value);
    case "MINIMUM_AVAILABILITY": {
      const key = value.toLowerCase();
      return key === "announced" || key === "in_cinemas" || key === "released"
        ? t(`settings.minAvailability.${key}`)
        : value;
    }
    default:
      return value;
  }
}

/** The server's cap on one field's choices; a list this long may be cut. */
const VALUE_OPTION_LIMIT = 2000;

/** One choice: the value sent to the server and, for ids, a display name. */
export type ValueChoice = { value: string; name?: string };

type ChoiceCache = {
  loaded: Map<string, ValueChoice[]>;
  pending: Set<string>;
};

// Choices load once per page session for each field and scope, per client so
// a new sign-in starts empty.
const choiceCaches = new WeakMap<object, ChoiceCache>();

function choiceCacheFor(client: object): ChoiceCache {
  let cache = choiceCaches.get(client);
  if (!cache) {
    cache = { loaded: new Map(), pending: new Set() };
    choiceCaches.set(client, cache);
  }
  return cache;
}

/** Loads one field's choices; undefined when the load failed. */
export type ValueChoiceLoader = (
  client: ReturnType<typeof useClient>,
  field: TitleCatalogValueField,
) => Promise<ValueChoice[] | undefined>;

/**
 * The values one scope holds for each field. A list field loads when its
 * picker first opens; chip fields load with their section and follow a change
 * of scope. Nothing loads twice for the same field and scope.
 */
export function useValueOptions(scopeKey: string, loader: ValueChoiceLoader) {
  const client = useClient();
  const cache = choiceCacheFor(client);
  const [, refresh] = React.useReducer((count: number) => count + 1, 0);
  const watched = React.useRef(new Set<TitleCatalogValueField>());
  const loaderRef = React.useRef(loader);
  React.useLayoutEffect(() => {
    loaderRef.current = loader;
  });
  const load = React.useCallback(
    (field: TitleCatalogValueField) => {
      const key = `${field}|${scopeKey}`;
      if (cache.loaded.has(key) || cache.pending.has(key)) return;
      cache.pending.add(key);
      void loaderRef
        .current(client, field)
        .then((choices) => {
          // A failed load stays unloaded, so the next open tries again.
          if (!choices) return;
          cache.loaded.set(key, choices);
          refresh();
        })
        .catch(() => undefined)
        .finally(() => {
          cache.pending.delete(key);
        });
    },
    [cache, client, scopeKey],
  );
  React.useEffect(() => {
    for (const field of watched.current) load(field);
  }, [load]);
  const watch = React.useCallback(
    (field: TitleCatalogValueField) => {
      watched.current.add(field);
      load(field);
    },
    [load],
  );
  const choicesFor = (field: TitleCatalogValueField): FieldChoices => {
    const choices = cache.loaded.get(`${field}|${scopeKey}`);
    return {
      choices: choices ?? [],
      incomplete: (choices?.length ?? 0) >= VALUE_OPTION_LIMIT,
      load: () => load(field),
    };
  };
  return { watch, choicesFor };
}

/** The catalog's choices for one field, within its facet and libraries. */
function catalogValueChoices(
  facet: Facet | null,
  libraryIds: string[],
): ValueChoiceLoader {
  return (client, field) => {
    const variables = {
      facet,
      libraryIds: libraryIds.length > 0 ? libraryIds : null,
    };
    return field === "QUALITY_PROFILE"
      ? client
          .query<{
            titleCatalogQualityProfileOptions?: {
              id: string;
              name: string;
            }[];
          }>(titleCatalogQualityProfileOptionsQuery, variables, {
            requestPolicy: "network-only",
          })
          .toPromise()
          .then((result) =>
            result.data?.titleCatalogQualityProfileOptions?.map((profile) => ({
              value: profile.id,
              name: profile.name,
            })),
          )
      : client
          .query<{ titleCatalogValueOptions?: string[] }>(
            titleCatalogValueOptionsQuery,
            { field, ...variables },
            { requestPolicy: "network-only" },
          )
          .toPromise()
          .then((result) =>
            result.data?.titleCatalogValueOptions?.map((value) => ({
              value,
            })),
          );
  };
}

export type FieldChoices = {
  choices: ValueChoice[];
  /** The list reached the server's cap, so some values are missing. */
  incomplete: boolean;
  load: () => void;
};

/** Choices plus anything already chosen, so a saved pick can be cleared. */
function withSelected(
  choices: ValueChoice[],
  selection: { include: string[]; exclude: string[] } | undefined,
): ValueChoice[] {
  const seen = new Set(choices.map((choice) => choice.value.toLowerCase()));
  const extra = [
    ...(selection?.include ?? []),
    ...(selection?.exclude ?? []),
  ].filter((value) => !seen.has(value.toLowerCase()));
  return [...choices, ...[...new Set(extra)].map((value) => ({ value }))];
}

function updateRows<Row extends { id: string }>(
  rows: Row[],
  id: string,
  patch: Partial<Row>,
): Row[] {
  return rows.map((row) => (row.id === id ? { ...row, ...patch } : row));
}

type SectionProps = {
  /** Null for a page that lists titles of every facet, such as Wanted. */
  facet: Facet | null;
  libraryIds: string[];
  filters: TitleCatalogAdvancedFilters;
  onFiltersChange: FiltersChange;
};

/** Every rating source the catalog offers on any facet. */
export const ALL_RATING_SOURCES: readonly string[] = [
  ...new Set<string>([...MOVIE_RATING_SOURCES, ...ANIME_RATING_SOURCES]),
];

/** The rating rows, their match and unrated choice, and a legacy minimum. */
export type RatingConditionsFilters = {
  ratings: TitleCatalogRatingRow[];
  ratingsMatch: TitleCatalogMatch;
  ratingsIncludeUnrated: boolean;
  /** A single minimum from before rating rows; shown so it can be cleared. */
  minimumRating?: number | null;
};

function RatingSection({ facet, filters, onFiltersChange }: SectionProps) {
  return (
    <RatingConditionsSection
      sources={
        facet === null
          ? ALL_RATING_SOURCES
          : facet === "ANIME"
            ? ANIME_RATING_SOURCES
            : MOVIE_RATING_SOURCES
      }
      filters={filters}
      onFiltersChange={onFiltersChange}
    />
  );
}

/** Rating conditions, each on its source's own scale. */
export function RatingConditionsSection({
  sources,
  filters,
  onFiltersChange,
}: {
  sources: readonly string[];
  filters: RatingConditionsFilters;
  onFiltersChange: (updates: Partial<RatingConditionsFilters>) => void;
}) {
  const t = useTranslate();
  const sourceOptions = React.useMemo(() => {
    const known = sources.map(ratingSourceOption);
    // A saved row may name a source this facet does not list.
    const extra = filters.ratings
      .filter((row) => !sources.includes(row.source))
      .map((row) => ratingSourceOption(row.source));
    return [
      ...known,
      ...extra.filter(
        (option, index) =>
          extra.findIndex((other) => other.value === option.value) === index,
      ),
    ];
  }, [filters.ratings, sources]);
  const operators = ratingOperatorOptions(t);
  const rows = filters.ratings;
  const setRows = (ratings: TitleCatalogRatingRow[]) =>
    onFiltersChange({ ratings });
  const legacy = filters.minimumRating ?? null;
  const count = rows.length + (legacy !== null && legacy > 0 ? 1 : 0);
  return (
    <FilterSection
      icon={<Star className={ICON_CLASS} aria-hidden="true" />}
      title={t("title.catalogFilters.sectionRatings")}
      count={count}
      action={
        rows.length > 1 ? (
          <FilterMatchToggle
            value={filters.ratingsMatch}
            onChange={(ratingsMatch) => onFiltersChange({ ratingsMatch })}
          />
        ) : null
      }
    >
      {legacy !== null && legacy > 0 ? (
        <button
          type="button"
          onClick={() => onFiltersChange({ minimumRating: null })}
          className="touch-target mb-2 inline-flex max-w-full items-center gap-2 rounded-[8px] border border-[rgba(var(--scry-accent-rgb),0.34)] bg-[rgba(var(--scry-accent-rgb),0.15)] px-2.5 py-1 text-xs font-semibold text-[var(--scry-accent-text)]"
        >
          <span className="truncate">
            {t("title.catalogFilters.legacyMinimumRating", { value: legacy })}
          </span>
          <X className="h-3.5 w-3.5 opacity-75" aria-hidden="true" />
        </button>
      ) : null}
      <div className="grid gap-2">
        {rows.map((row) => {
          const typed =
            row.value.trim() !== "" ||
            (row.operator === "BETWEEN" && row.maximum.trim() !== "") ||
            (row.minimumVotes ?? "").trim() !== "";
          const invalid = typed && titleCatalogRatingInput(row) === null;
          return (
            <ConditionRowCard
              key={row.id}
              onRemove={() =>
                setRows(rows.filter((other) => other.id !== row.id))
              }
              heading={
                <FilterSelect
                  value={row.source}
                  options={sourceOptions}
                  ariaLabel={t("title.catalogFilters.ratingSource")}
                  onChange={(source) =>
                    setRows(updateRows(rows, row.id, { source }))
                  }
                />
              }
            >
              <div className="w-[104px] shrink-0">
                <FilterSelect
                  value={row.operator}
                  options={operators}
                  ariaLabel={t("filterBuilder.operatorAria")}
                  onChange={(operator) =>
                    setRows(
                      updateRows(rows, row.id, {
                        operator: operator as TitleCatalogRatingOperator,
                      }),
                    )
                  }
                />
              </div>
              <ConditionInput
                value={row.value}
                ariaLabel={t("filterBuilder.value")}
                placeholder={ratingPlaceholder(row.source)}
                invalid={invalid}
                className="w-14"
                onChange={(value) =>
                  setRows(updateRows(rows, row.id, { value }))
                }
              />
              {row.operator === "BETWEEN" ? (
                <>
                  <span>{t("filterBuilder.to")}</span>
                  <ConditionInput
                    value={row.maximum}
                    ariaLabel={t("filterBuilder.maximum")}
                    invalid={invalid}
                    className="w-14"
                    onChange={(maximum) =>
                      setRows(updateRows(rows, row.id, { maximum }))
                    }
                  />
                </>
              ) : null}
              <span>{ratingUnit(row.source)}</span>
              <span className="ml-auto inline-flex items-center gap-1.5">
                {row.minimumVotes === null ? (
                  <button
                    type="button"
                    onClick={() =>
                      setRows(updateRows(rows, row.id, { minimumVotes: "" }))
                    }
                    className="font-medium text-[var(--scry-accent-ring)]"
                  >
                    {t("filterBuilder.minimumVotes")}
                  </button>
                ) : (
                  <>
                    <ConditionInput
                      value={row.minimumVotes}
                      inputMode="numeric"
                      ariaLabel={t("filterBuilder.minimumVotesAria")}
                      invalid={invalid}
                      className="w-[88px]"
                      onChange={(minimumVotes) =>
                        setRows(updateRows(rows, row.id, { minimumVotes }))
                      }
                    />
                    <span>{t("filterBuilder.votesSuffix")}</span>
                    <button
                      type="button"
                      aria-label={t("filterBuilder.removeMinimumVotes")}
                      title={t("filterBuilder.removeMinimumVotes")}
                      onClick={() =>
                        setRows(
                          updateRows(rows, row.id, { minimumVotes: null }),
                        )
                      }
                      className="text-[var(--scry-muted2)]"
                    >
                      <X className="h-3 w-3" aria-hidden="true" />
                    </button>
                  </>
                )}
              </span>
            </ConditionRowCard>
          );
        })}
      </div>
      <AddConditionButton
        label={t("title.catalogFilters.addRating")}
        disabled={rows.length >= TITLE_CATALOG_MAX_CONDITIONS_PER_KIND}
        onClick={() =>
          setRows([
            ...rows,
            {
              id: catalogFilterRowId(),
              source:
                sources.find(
                  (source) => !rows.some((row) => row.source === source),
                ) ?? sources[0],
              operator: "AT_LEAST",
              value: "",
              maximum: "",
              minimumVotes: null,
            },
          ])
        }
      />
      {rows.length > 0 ? (
        <FilterCheckbox
          checked={!filters.ratingsIncludeUnrated}
          onChange={(hide) => onFiltersChange({ ratingsIncludeUnrated: !hide })}
        >
          {t("title.catalogFilters.hideUnrated")}
        </FilterCheckbox>
      ) : null}
    </FilterSection>
  );
}

function selectionCount(
  filters: TitleCatalogAdvancedFilters,
  fields: TitleCatalogValueField[],
): number {
  return fields.filter((field) => {
    const selection = filters.values[field];
    return (
      !!selection &&
      (selection.include.length > 0 || selection.exclude.length > 0)
    );
  }).length;
}

function choiceLabel(
  t: Translate,
  field: TitleCatalogValueField,
  choice: ValueChoice,
): string {
  if (choice.name !== undefined) return choice.name;
  // A profile id that is not among the choices: deleted, or not yet loaded.
  if (field === "QUALITY_PROFILE")
    return t("title.catalogFilters.unknownProfile");
  return valueLabel(t, field, choice.value);
}

/** The value selections a panel holds, keyed by field. */
type ValueSelections = Partial<
  Record<TitleCatalogValueField, TitleCatalogValueSelection>
>;

type ValueFieldProps = {
  field: TitleCatalogValueField;
  label: string;
  choices: FieldChoices;
  filters: { values: ValueSelections };
  onFiltersChange: (updates: { values: ValueSelections }) => void;
};

/** An include and exclude picker over one field's stored values. */
export function ValueListField({
  field,
  label,
  choices,
  filters,
  onFiltersChange,
  showCode,
}: ValueFieldProps & { showCode?: boolean }) {
  const t = useTranslate();
  const selection = filters.values[field];
  const options = React.useMemo<FilterListOption[]>(
    () =>
      withSelected(choices.choices, selection).map((choice) => {
        const name = choiceLabel(t, field, choice);
        return { code: choice.value, name, nativeName: name };
      }),
    [choices.choices, field, selection, t],
  );
  return (
    <IncludeExcludeField
      label={label}
      options={options}
      include={selection?.include ?? []}
      exclude={selection?.exclude ?? []}
      showCode={showCode}
      onOpen={choices.load}
      note={choices.incomplete ? t("filterBuilder.listIncomplete") : undefined}
      onChange={(include, exclude) =>
        onFiltersChange({
          values: { ...filters.values, [field]: { include, exclude } },
        })
      }
    />
  );
}

/** Include and exclude chips over one field's few stored values. */
export function ValueChipsField({
  field,
  label,
  choices,
  filters,
  onFiltersChange,
}: ValueFieldProps) {
  const t = useTranslate();
  const selection = filters.values[field];
  return (
    <TriStateChips
      label={label}
      options={withSelected(choices.choices, selection).map((choice) => ({
        value: choice.value,
        label: choiceLabel(t, field, choice),
      }))}
      include={selection?.include ?? []}
      exclude={selection?.exclude ?? []}
      onChange={(include, exclude) =>
        onFiltersChange({
          values: { ...filters.values, [field]: { include, exclude } },
        })
      }
    />
  );
}

type ChoiceProps = {
  choicesFor: (field: TitleCatalogValueField) => FieldChoices;
  /** Loads a chip field's choices now and again when the scope changes. */
  watch: (field: TitleCatalogValueField) => void;
};

function AboutSection(props: SectionProps & ChoiceProps) {
  const { facet, filters, onFiltersChange, choicesFor, watch } = props;
  const t = useTranslate();
  const companyFields: TitleCatalogValueField[] =
    facet === null
      ? ["STUDIO", "NETWORK"]
      : facet === "MOVIE"
        ? ["STUDIO"]
        : ["NETWORK"];
  const fields: TitleCatalogValueField[] = [
    "ORIGINAL_LANGUAGE",
    "COUNTRY",
    ...companyFields,
    "AGE_RATING",
  ];
  return (
    <FilterSection
      icon={<Globe2 className={ICON_CLASS} aria-hidden="true" />}
      title={t("title.catalogFilters.sectionAbout")}
      count={selectionCount(filters, fields)}
      onOpen={() => watch("AGE_RATING")}
    >
      <ValueListField
        field="ORIGINAL_LANGUAGE"
        label={t("title.catalogFilters.originalLanguage")}
        choices={choicesFor("ORIGINAL_LANGUAGE")}
        filters={filters}
        onFiltersChange={onFiltersChange}
        showCode
      />
      <ValueListField
        field="COUNTRY"
        label={t("title.catalogFilters.country")}
        choices={choicesFor("COUNTRY")}
        filters={filters}
        onFiltersChange={onFiltersChange}
      />
      {companyFields.map((field) => (
        <ValueListField
          key={field}
          field={field}
          label={
            field === "STUDIO"
              ? t("title.catalogFilters.studio")
              : t("title.catalogFilters.network")
          }
          choices={choicesFor(field)}
          filters={filters}
          onFiltersChange={onFiltersChange}
        />
      ))}
      <ValueChipsField
        field="AGE_RATING"
        label={t("title.catalogFilters.ageRating")}
        choices={choicesFor("AGE_RATING")}
        filters={filters}
        onFiltersChange={onFiltersChange}
      />
    </FilterSection>
  );
}

/** The fields of one date row once a row's kind is chosen. */
type DateConditionRow = Pick<
  TitleCatalogDateRow,
  "operator" | "days" | "date" | "endDate"
>;

/**
 * A date row's operator and its day count or dates. A row typed but not yet
 * valid is marked, and is not sent until it is.
 */
export function DateConditionFields({
  row,
  onChange,
}: {
  row: DateConditionRow;
  onChange: (patch: Partial<DateConditionRow>) => void;
}) {
  const t = useTranslate();
  const relative =
    row.operator === "IN_NEXT" ||
    row.operator === "IN_LAST" ||
    row.operator === "NOT_IN_NEXT" ||
    row.operator === "NOT_IN_LAST";
  const typed = relative
    ? row.days.trim() !== ""
    : row.date !== "" || (row.operator === "BETWEEN" && row.endDate !== "");
  const invalid =
    typed && titleCatalogDateInput({ ...row, id: "", kind: "ADDED" }) === null;
  return (
    <>
      <div className="w-[136px] shrink-0">
        <FilterSelect
          value={row.operator}
          options={dateOperatorOptions(t)}
          ariaLabel={t("filterBuilder.operatorAria")}
          onChange={(operator) =>
            onChange({ operator: operator as TitleCatalogDateOperator })
          }
        />
      </div>
      {relative ? (
        <>
          <ConditionInput
            value={row.days}
            inputMode="numeric"
            ariaLabel={t("filterBuilder.dayCount")}
            invalid={invalid}
            className="w-16"
            onChange={(days) => onChange({ days })}
          />
          <span>{t("filterBuilder.days")}</span>
        </>
      ) : (
        <>
          <ConditionInput
            type="date"
            value={row.date}
            ariaLabel={t("filterBuilder.date")}
            invalid={invalid}
            className="w-[140px] text-left"
            onChange={(date) => onChange({ date })}
          />
          {row.operator === "BETWEEN" ? (
            <>
              <span>{t("filterBuilder.and")}</span>
              <ConditionInput
                type="date"
                value={row.endDate}
                ariaLabel={t("filterBuilder.endDate")}
                invalid={invalid}
                className="w-[140px] text-left"
                onChange={(endDate) => onChange({ endDate })}
              />
            </>
          ) : null}
        </>
      )}
    </>
  );
}

function DateSection({ facet, filters, onFiltersChange }: SectionProps) {
  const t = useTranslate();
  const kinds =
    facet === null
      ? ALL_DATE_KINDS
      : facet === "MOVIE"
        ? MOVIE_DATE_KINDS
        : SERIES_DATE_KINDS;
  const kindOptions = [
    ...kinds,
    // A saved row may name a kind this facet does not list.
    ...filters.dates
      .map((row) => row.kind)
      .filter(
        (kind, index, all) =>
          !kinds.includes(kind) && all.indexOf(kind) === index,
      ),
  ].map((kind) => ({ value: kind, label: dateKindLabel(t, kind) }));
  const rows = filters.dates;
  const setRows = (dates: TitleCatalogDateRow[]) => onFiltersChange({ dates });
  return (
    <FilterSection
      icon={<CalendarRange className={ICON_CLASS} aria-hidden="true" />}
      title={t("title.catalogFilters.sectionDates")}
      count={rows.length}
    >
      <div className="grid gap-2">
        {rows.map((row) => {
          return (
            <ConditionRowCard
              key={row.id}
              onRemove={() =>
                setRows(rows.filter((other) => other.id !== row.id))
              }
              heading={
                <FilterSelect
                  value={row.kind}
                  options={kindOptions}
                  ariaLabel={t("filterBuilder.fieldAria")}
                  onChange={(kind) =>
                    setRows(
                      updateRows(rows, row.id, {
                        kind: kind as TitleCatalogDateKind,
                      }),
                    )
                  }
                />
              }
            >
              <DateConditionFields
                row={row}
                onChange={(patch) =>
                  setRows(updateRows<TitleCatalogDateRow>(rows, row.id, patch))
                }
              />
            </ConditionRowCard>
          );
        })}
      </div>
      <AddConditionButton
        label={t("title.catalogFilters.addDate")}
        disabled={rows.length >= TITLE_CATALOG_MAX_CONDITIONS_PER_KIND}
        onClick={() =>
          setRows([
            ...rows,
            {
              id: catalogFilterRowId(),
              kind: kinds[0],
              operator: "IN_LAST",
              days: "",
              date: "",
              endDate: "",
            },
          ])
        }
      />
    </FilterSection>
  );
}

function FilesSection(props: SectionProps & ChoiceProps) {
  const { filters, onFiltersChange, choicesFor } = props;
  const t = useTranslate();
  const fields: TitleCatalogValueField[] = [
    "RESOLUTION",
    "HDR_FORMAT",
    "AUDIO_CODEC",
  ];
  return (
    <FilterSection
      icon={<HardDrive className={ICON_CLASS} aria-hidden="true" />}
      title={t("title.catalogFilters.sectionFiles")}
      count={selectionCount(filters, fields)}
    >
      {/* File values read every file in scope, so each list loads when its
          picker opens rather than with the section. */}
      <ValueListField
        field="RESOLUTION"
        label={t("title.catalogFilters.resolution")}
        choices={choicesFor("RESOLUTION")}
        filters={filters}
        onFiltersChange={onFiltersChange}
      />
      <ValueListField
        field="HDR_FORMAT"
        label={t("title.catalogFilters.hdrFormat")}
        choices={choicesFor("HDR_FORMAT")}
        filters={filters}
        onFiltersChange={onFiltersChange}
      />
      <ValueListField
        field="AUDIO_CODEC"
        label={t("title.catalogFilters.audioCodec")}
        choices={choicesFor("AUDIO_CODEC")}
        filters={filters}
        onFiltersChange={onFiltersChange}
      />
    </FilterSection>
  );
}

function shareOptions(t: Translate): FilterOption[] {
  const labels: Record<TitleCatalogMonitoredShare, string> = {
    ALL: t("title.catalogFilters.monitoredAll"),
    SOME: t("title.catalogFilters.monitoredSome"),
    NONE: t("title.catalogFilters.monitoredNone"),
  };
  return TITLE_CATALOG_MONITORED_SHARES.map((value) => ({
    value,
    label: labels[value],
  }));
}

function LibrarySection(props: SectionProps & ChoiceProps) {
  const { facet, filters, onFiltersChange, choicesFor, watch } = props;
  const t = useTranslate();
  const movie = facet === "MOVIE";
  // Fields that belong to one kind of title are offered only on that kind's
  // own page; a page of every facet keeps to what all titles have.
  const series = facet === "SERIES" || facet === "ANIME";
  const valueFields: TitleCatalogValueField[] = movie
    ? ["QUALITY_PROFILE", "MINIMUM_AVAILABILITY", "RELEASE_GROUP"]
    : ["QUALITY_PROFILE", "RELEASE_GROUP"];
  const count =
    selectionCount(filters, valueFields) +
    (series
      ? (filters.seasonsMonitored.length > 0 ? 1 : 0) +
        (filters.episodesMonitored.length > 0 ? 1 : 0) +
        (filters.hasMissingSeason !== null ? 1 : 0)
      : 0);
  const shares = shareOptions(t);
  return (
    <FilterSection
      icon={<LibraryBig className={ICON_CLASS} aria-hidden="true" />}
      title={t("title.catalogFilters.sectionLibrary")}
      count={count}
      onOpen={() => {
        if (movie) watch("MINIMUM_AVAILABILITY");
        // Chosen profiles are ids; their names come with the choices.
        if (selectionCount(filters, ["QUALITY_PROFILE"]) > 0)
          choicesFor("QUALITY_PROFILE").load();
      }}
    >
      <ValueListField
        field="QUALITY_PROFILE"
        label={t("title.catalogFilters.qualityProfile")}
        choices={choicesFor("QUALITY_PROFILE")}
        filters={filters}
        onFiltersChange={onFiltersChange}
      />
      {movie ? (
        <ValueChipsField
          field="MINIMUM_AVAILABILITY"
          label={t("title.catalogFilters.minimumAvailability")}
          choices={choicesFor("MINIMUM_AVAILABILITY")}
          filters={filters}
          onFiltersChange={onFiltersChange}
        />
      ) : null}
      {series ? (
        <>
          <ChoiceChips
            label={t("title.catalogFilters.seasonsMonitored")}
            options={shares}
            selected={filters.seasonsMonitored}
            onChange={(selected) =>
              onFiltersChange({
                seasonsMonitored: selected as TitleCatalogMonitoredShare[],
              })
            }
          />
          <ChoiceChips
            label={t("title.catalogFilters.episodesMonitored")}
            options={shares}
            selected={filters.episodesMonitored}
            onChange={(selected) =>
              onFiltersChange({
                episodesMonitored: selected as TitleCatalogMonitoredShare[],
              })
            }
          />
          <ChoiceChips
            label={t("title.catalogFilters.hasMissingSeason")}
            options={[
              { value: "yes", label: t("filterBuilder.yes") },
              { value: "no", label: t("filterBuilder.no") },
            ]}
            selected={
              filters.hasMissingSeason === null
                ? []
                : [filters.hasMissingSeason ? "yes" : "no"]
            }
            onChange={(selected) => {
              // One answer at a time: the latest pick wins.
              const last = selected.at(-1);
              onFiltersChange({
                hasMissingSeason:
                  selected.length === 0 || last === undefined
                    ? null
                    : last === "yes",
              });
            }}
          />
        </>
      ) : null}
      <ValueListField
        field="RELEASE_GROUP"
        label={t("title.catalogFilters.releaseGroup")}
        choices={choicesFor("RELEASE_GROUP")}
        filters={filters}
        onFiltersChange={onFiltersChange}
      />
    </FilterSection>
  );
}

function NumberSection({ facet, filters, onFiltersChange }: SectionProps) {
  // The series fields include every movie field.
  const fields = facet === "MOVIE" ? MOVIE_NUMBER_FIELDS : SERIES_NUMBER_FIELDS;
  return (
    <NumberConditionsSection
      fields={fields}
      rows={filters.numbers}
      onRowsChange={(numbers) => onFiltersChange({ numbers })}
    />
  );
}

type NumberRowOf<Field extends TitleCatalogNumberField> = Omit<
  TitleCatalogNumberRow,
  "field"
> & { field: Field };

/**
 * Number conditions over `fields`. A certification level is picked from the
 * ladder; every other bound is typed.
 */
export function NumberConditionsSection<Field extends TitleCatalogNumberField>({
  fields,
  rows,
  onRowsChange,
}: {
  fields: readonly Field[];
  rows: NumberRowOf<Field>[];
  onRowsChange: (rows: NumberRowOf<Field>[]) => void;
}) {
  const t = useTranslate();
  const fieldOptions = [
    ...fields,
    ...rows
      .map((row) => row.field)
      .filter(
        (field, index, all) =>
          !fields.includes(field) && all.indexOf(field) === index,
      ),
  ].map((field) => ({ value: field, label: numberFieldLabel(t, field) }));
  const operators = numberOperatorOptions(t);
  const setRows = onRowsChange;
  const bound = (
    row: NumberRowOf<Field>,
    key: "value" | "maximum",
    ariaLabel: string,
    invalid: boolean,
  ) =>
    row.field === "CERTIFICATION_LEVEL" ? (
      <div className="w-[132px] shrink-0">
        <FilterSelect
          value={row[key]}
          options={CERTIFICATION_LEVEL_OPTIONS}
          ariaLabel={ariaLabel}
          placeholder={t("filterBuilder.choose")}
          onChange={(value) =>
            setRows(updateRows(rows, row.id, { [key]: value }))
          }
        />
      </div>
    ) : (
      <ConditionInput
        value={row[key]}
        ariaLabel={ariaLabel}
        invalid={invalid}
        className="w-16"
        onChange={(value) =>
          setRows(updateRows(rows, row.id, { [key]: value }))
        }
      />
    );
  return (
    <FilterSection
      icon={<Ruler className={ICON_CLASS} aria-hidden="true" />}
      title={t("title.catalogFilters.sectionNumbers")}
      count={rows.length}
    >
      <div className="grid gap-2">
        {rows.map((row) => {
          const typed =
            row.value.trim() !== "" ||
            (row.operator === "BETWEEN" && row.maximum.trim() !== "");
          const invalid = typed && titleCatalogNumberInput(row) === null;
          const unit = numberFieldUnit(t, row.field);
          return (
            <ConditionRowCard
              key={row.id}
              onRemove={() =>
                setRows(rows.filter((other) => other.id !== row.id))
              }
              heading={
                <FilterSelect
                  value={row.field}
                  options={fieldOptions}
                  ariaLabel={t("filterBuilder.fieldAria")}
                  onChange={(field) =>
                    // A bound typed for one field means nothing for another.
                    setRows(
                      updateRows(rows, row.id, {
                        field: field as Field,
                        ...((field === "CERTIFICATION_LEVEL") !==
                        (row.field === "CERTIFICATION_LEVEL")
                          ? { value: "", maximum: "" }
                          : {}),
                      }),
                    )
                  }
                />
              }
            >
              <div className="w-[104px] shrink-0">
                <FilterSelect
                  value={row.operator}
                  options={operators}
                  ariaLabel={t("filterBuilder.operatorAria")}
                  onChange={(operator) =>
                    setRows(
                      updateRows(rows, row.id, {
                        operator: operator as TitleCatalogNumberOperator,
                      }),
                    )
                  }
                />
              </div>
              {bound(row, "value", t("filterBuilder.value"), invalid)}
              {row.operator === "BETWEEN" ? (
                <>
                  <span>{t("filterBuilder.to")}</span>
                  {bound(row, "maximum", t("filterBuilder.maximum"), invalid)}
                </>
              ) : null}
              {unit ? <span>{unit}</span> : null}
            </ConditionRowCard>
          );
        })}
      </div>
      <AddConditionButton
        label={t("title.catalogFilters.addNumber")}
        disabled={rows.length >= TITLE_CATALOG_MAX_CONDITIONS_PER_KIND}
        onClick={() =>
          setRows([
            ...rows,
            {
              id: catalogFilterRowId(),
              field: fields[0],
              operator: "AT_LEAST",
              value: "",
              maximum: "",
            },
          ])
        }
      />
    </FilterSection>
  );
}

function TextSection({ filters, onFiltersChange }: SectionProps) {
  const t = useTranslate();
  return (
    <TextConditionsSection
      fields={TITLE_CATALOG_TEXT_FIELDS.map((field) => ({
        value: field,
        label: textFieldLabel(t, field),
      }))}
      rows={filters.texts}
      onRowsChange={(texts) => onFiltersChange({ texts })}
    />
  );
}

/** A text condition row over one of a panel's text fields. */
export type TextConditionRow<Field extends string> = Omit<
  TitleCatalogTextRow,
  "field"
> & { field: Field };

/** Text conditions over the given fields; the first is a new row's field. */
export function TextConditionsSection<Field extends string>({
  title,
  fields,
  rows,
  onRowsChange,
}: {
  /** The section heading; the catalog's own when absent. */
  title?: string;
  fields: { value: Field; label: string }[];
  rows: TextConditionRow<Field>[];
  onRowsChange: (rows: TextConditionRow<Field>[]) => void;
}) {
  const t = useTranslate();
  const fieldOptions = fields;
  const operators = textOperatorOptions(t);
  const setRows = onRowsChange;
  return (
    <FilterSection
      icon={<Type className={ICON_CLASS} aria-hidden="true" />}
      title={title ?? t("title.catalogFilters.sectionText")}
      count={rows.length}
    >
      <div className="grid gap-2">
        {rows.map((row) => {
          const invalid =
            row.value.length > 0 && titleCatalogTextInput(row) === null;
          return (
            <ConditionRowCard
              key={row.id}
              onRemove={() =>
                setRows(rows.filter((other) => other.id !== row.id))
              }
              heading={
                <FilterSelect
                  value={row.field}
                  options={fieldOptions}
                  ariaLabel={t("filterBuilder.fieldAria")}
                  onChange={(field) =>
                    setRows(
                      updateRows(rows, row.id, {
                        field: field as Field,
                      }),
                    )
                  }
                />
              }
            >
              <div className="w-[150px] shrink-0">
                <FilterSelect
                  value={row.operator}
                  options={operators}
                  ariaLabel={t("filterBuilder.operatorAria")}
                  onChange={(operator) =>
                    setRows(
                      updateRows(rows, row.id, {
                        operator: operator as TitleCatalogTextOperator,
                      }),
                    )
                  }
                />
              </div>
              <ConditionInput
                value={row.value}
                inputMode="text"
                ariaLabel={t("filterBuilder.value")}
                invalid={invalid}
                className="min-w-[120px] flex-1 text-left"
                onChange={(value) =>
                  setRows(updateRows(rows, row.id, { value }))
                }
              />
            </ConditionRowCard>
          );
        })}
      </div>
      <AddConditionButton
        label={t("title.catalogFilters.addText")}
        disabled={rows.length >= TITLE_CATALOG_MAX_CONDITIONS_PER_KIND}
        onClick={() =>
          setRows([
            ...rows,
            {
              id: catalogFilterRowId(),
              field: fields[0].value,
              operator: "CONTAINS",
              value: "",
            },
          ])
        }
      />
    </FilterSection>
  );
}

/**
 * The catalog's finer conditions, grouped into collapsible sections. A list's
 * choices load when its picker first opens; chip choices load with their
 * section.
 */
export function CatalogConditionSections(props: SectionProps) {
  const { facet, libraryIds } = props;
  const { watch, choicesFor } = useValueOptions(
    `${facet ?? "*"}|${[...libraryIds].sort().join(",")}`,
    catalogValueChoices(facet, libraryIds),
  );
  return (
    <div>
      <RatingSection {...props} />
      <AboutSection {...props} watch={watch} choicesFor={choicesFor} />
      <DateSection {...props} />
      <FilesSection {...props} watch={watch} choicesFor={choicesFor} />
      <LibrarySection {...props} watch={watch} choicesFor={choicesFor} />
      <NumberSection {...props} />
      <TextSection {...props} />
    </div>
  );
}
