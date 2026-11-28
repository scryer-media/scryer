import * as React from "react";

import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { useTranslate } from "@/lib/context/translate-context";
import {
  linkedFilmBothNamesAllowed,
  type LinkedFilmChoice,
  type LinkedFilmPreview,
} from "@/lib/types/delete-preview";

type ChoiceProps = {
  /** A title delete removes the other title; a file delete only its film file. */
  target: "file" | "title";
  choice: LinkedFilmChoice | null;
  onChoiceChange: (choice: LinkedFilmChoice) => void;
  disabled?: boolean;
};

/**
 * The choice a delete needs when its film file is shared with another title:
 * remove this name only, or both names. Both names is offered only when every
 * other side may be removed by this user.
 */
export function LinkedFilmDeleteChoice({
  linked,
  ...props
}: ChoiceProps & { linked: LinkedFilmPreview }) {
  const t = useTranslate();
  const names = linked.others
    .map(
      (other) => other.titleName ?? t("deletePreview.linkedFilm.anotherTitle"),
    )
    .join(", ");
  const bothPaths =
    props.target === "file"
      ? linked.bothNames.paths.filter(
          (path) => !linked.thisNameOnly.paths.includes(path),
        )
      : linked.bothNames.paths;
  return (
    <LinkedFilmChoiceRadios
      {...props}
      names={names}
      bothAllowed={linkedFilmBothNamesAllowed(linked)}
      bothPaths={bothPaths}
    />
  );
}

/** The two choices, for a delete whose shared names are already described. */
export function LinkedFilmChoiceRadios({
  names,
  target,
  choice,
  onChoiceChange,
  disabled,
  bothAllowed,
  bothPaths = [],
}: ChoiceProps & {
  names: string;
  bothAllowed: boolean;
  bothPaths?: readonly string[];
}) {
  const t = useTranslate();
  const id = React.useId();
  return (
    <div className="space-y-2 rounded border border-border bg-background/80 p-2">
      <p className="text-xs font-medium text-foreground">
        {t("deletePreview.linkedFilm.heading", { names })}
      </p>
      <RadioGroup
        value={choice ?? ""}
        onValueChange={(value) => onChoiceChange(value as LinkedFilmChoice)}
        className="space-y-2"
        disabled={disabled}
      >
        <label
          className="flex items-start gap-2 text-xs"
          htmlFor={`${id}-this`}
        >
          <RadioGroupItem
            id={`${id}-this`}
            value="THIS_NAME_ONLY"
            className="mt-0.5"
          />
          <span>
            <span className="block text-foreground">
              {t("deletePreview.linkedFilm.thisNameOnly")}
            </span>
            <span className="block text-muted-foreground">
              {t("deletePreview.linkedFilm.thisNameOnlyHint", { names })}
            </span>
          </span>
        </label>
        {bothAllowed ? (
          <label
            className="flex items-start gap-2 text-xs"
            htmlFor={`${id}-both`}
          >
            <RadioGroupItem
              id={`${id}-both`}
              value="BOTH_NAMES"
              className="mt-0.5"
            />
            <span className="min-w-0">
              <span className="block text-foreground">
                {t("deletePreview.linkedFilm.bothNames")}
              </span>
              <span className="block text-muted-foreground">
                {target === "title"
                  ? t("deletePreview.linkedFilm.bothNamesTitleHint", { names })
                  : t("deletePreview.linkedFilm.bothNamesFileHint", { names })}
              </span>
              {bothPaths.map((path) => (
                <span
                  key={path}
                  className="block break-all font-[family-name:var(--font-code)] text-[11px] text-muted-foreground"
                >
                  {path}
                </span>
              ))}
            </span>
          </label>
        ) : null}
      </RadioGroup>
      {!bothAllowed ? (
        <p className="text-xs text-muted-foreground">
          {t("deletePreview.linkedFilm.otherHidden")}
        </p>
      ) : null}
    </div>
  );
}
