import * as React from "react";

import { SingleSelectField } from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import {
  hasAddedQualityProfiles,
  qualityProfileDisplayName,
  qualityProfileKeyFromSelectValue,
  qualityProfileSelectValue,
  selectableQualityProfiles,
  type TitleQualityProfile,
} from "@/lib/types/title-quality-profiles";

/**
 * Which of a title's quality profiles its searches look for. The main one is
 * chosen until the operator picks another; a choice the title no longer has
 * falls back to the main one.
 */
export function useQualityProfileSearchChoice(
  titleId: string | null | undefined,
  qualityProfiles: readonly TitleQualityProfile[] | null | undefined,
): {
  /** Undefined for the main quality profile, so requests stay as before. */
  qualityProfileKey: string | undefined;
  picker: React.ReactNode;
} {
  const t = useTranslate();
  const [choice, setChoice] = React.useState<{
    titleId: string | null | undefined;
    key: string;
  }>({ titleId, key: "" });
  const options = selectableQualityProfiles(qualityProfiles);
  const key =
    choice.titleId === titleId &&
    options.some((profile) => profile.key === choice.key)
      ? choice.key
      : "";

  const picker =
    titleId && hasAddedQualityProfiles(qualityProfiles) ? (
      <div className="mb-3 max-w-xs">
        <SingleSelectField
          id={`title-search-quality-profile-${titleId}`}
          label={t("qualityProfiles.search.label")}
          size="sm"
          value={qualityProfileSelectValue(key)}
          onValueChange={(value) =>
            setChoice({
              titleId,
              key: qualityProfileKeyFromSelectValue(value),
            })
          }
          options={options.map((profile) => ({
            value: qualityProfileSelectValue(profile.key),
            label: qualityProfileDisplayName(profile, t),
          }))}
        />
      </div>
    ) : null;

  return { qualityProfileKey: key === "" ? undefined : key, picker };
}
