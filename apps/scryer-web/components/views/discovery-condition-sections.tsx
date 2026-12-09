import { Globe2 } from "lucide-react";

import { FilterSection } from "@/components/common/filter-builder";
import {
  ALL_RATING_SOURCES,
  NumberConditionsSection,
  RatingConditionsSection,
  TextConditionsSection,
  ValueChipsField,
  ValueListField,
  useValueOptions,
  type ValueChoiceLoader,
} from "@/components/views/media-content/catalog-condition-sections";
import { useTranslate } from "@/lib/context/translate-context";
import { discoveryValueOptionsQuery } from "@/lib/graphql/queries";
import type {
  DiscoveryHomeFilterOptionsInput,
  DiscoveryTextField,
} from "@/lib/types";
import {
  DISCOVERY_TEXT_FIELDS,
  DISCOVERY_VALUE_FIELDS,
  type DiscoveryFilterState,
} from "@/lib/utils/discovery-filter-state";
import { TITLE_CONTENT_RATING_NUMBER_FIELDS } from "@/lib/utils/title-catalog-query";

type ConditionsChange = (updates: Partial<DiscoveryFilterState>) => void;

/** Loads Discover's stored values for one field within the options scope. */
function discoveryValueChoices(
  input: DiscoveryHomeFilterOptionsInput,
): ValueChoiceLoader {
  return (client, field) =>
    client
      .query<{ discoveryValueOptions?: string[] }>(
        discoveryValueOptionsQuery,
        { field, input },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then((result) =>
        result.data?.discoveryValueOptions?.map((value) => ({ value })),
      );
}

/**
 * Discover's finer conditions: ratings, stored values about the title, text,
 * and numbers read from the content ratings. Each narrows what Discover shows
 * and never changes its order.
 */
export function DiscoveryConditionSections({
  state,
  optionsInput,
  onChange,
}: {
  state: DiscoveryFilterState;
  /** The scope Discover lists options in, which the value lists follow. */
  optionsInput: DiscoveryHomeFilterOptionsInput;
  onChange: ConditionsChange;
}) {
  const t = useTranslate();
  const { watch, choicesFor } = useValueOptions(
    JSON.stringify(["discover", optionsInput]),
    discoveryValueChoices(optionsInput),
  );
  const aboutCount = DISCOVERY_VALUE_FIELDS.filter((field) => {
    const selection = state.values[field];
    return (
      !!selection &&
      (selection.include.length > 0 || selection.exclude.length > 0)
    );
  }).length;
  const textFields = DISCOVERY_TEXT_FIELDS.map((field) => ({
    value: field,
    label: textFieldLabel(t, field),
  }));
  return (
    <div className="mt-5">
      <RatingConditionsSection
        sources={ALL_RATING_SOURCES}
        filters={state}
        onFiltersChange={onChange}
      />
      <FilterSection
        icon={<Globe2 className="h-3.5 w-3.5 shrink-0" aria-hidden="true" />}
        title={t("title.catalogFilters.sectionAbout")}
        count={aboutCount}
        onOpen={() => watch("AGE_RATING")}
      >
        <ValueListField
          field="ORIGINAL_LANGUAGE"
          label={t("title.catalogFilters.originalLanguage")}
          choices={choicesFor("ORIGINAL_LANGUAGE")}
          filters={state}
          onFiltersChange={onChange}
          showCode
        />
        <ValueListField
          field="COUNTRY"
          label={t("title.catalogFilters.country")}
          choices={choicesFor("COUNTRY")}
          filters={state}
          onFiltersChange={onChange}
        />
        <ValueChipsField
          field="AGE_RATING"
          label={t("title.catalogFilters.ageRating")}
          choices={choicesFor("AGE_RATING")}
          filters={state}
          onFiltersChange={onChange}
        />
      </FilterSection>
      <TextConditionsSection
        fields={textFields}
        rows={state.texts}
        onRowsChange={(texts) => onChange({ texts })}
      />
      <NumberConditionsSection
        fields={TITLE_CONTENT_RATING_NUMBER_FIELDS}
        rows={state.numbers}
        onRowsChange={(numbers) => onChange({ numbers })}
      />
    </div>
  );
}

function textFieldLabel(
  t: ReturnType<typeof useTranslate>,
  field: DiscoveryTextField,
): string {
  return field === "TITLE"
    ? t("title.catalogFilters.textTitle")
    : t("discovery.originalTitle");
}
