import * as React from "react";

import {
  Popover,
  PopoverAnchor,
  PopoverContent,
} from "@/components/ui/popover";
import { useTranslate } from "@/lib/context/translate-context";
import {
  qualityProfileDisplayName,
  selectableQualityProfiles,
  type TitleQualityProfile,
} from "@/lib/types/title-quality-profiles";

/** What the search control the menu wraps needs from it. */
export type QualityProfileSearchTrigger = {
  onClick: () => void;
  /** Set while the title has more than one profile to choose from. */
  expanded?: boolean;
  controlsId?: string;
};

/**
 * An automatic search acts for one quality profile. A title that keeps files
 * under more than one opens a list under the search control to pick which;
 * a title with only its main profile searches for it straight away.
 */
export function QualityProfileSearchMenu({
  id,
  qualityProfiles,
  onSearch,
  anchorClassName = "grid min-w-0",
  children,
}: {
  /** Unique on the page; names the list for the control's `aria-controls`. */
  id: string;
  qualityProfiles: readonly TitleQualityProfile[] | null | undefined;
  /** `undefined` for the main quality profile. */
  onSearch: (qualityProfileKey: string | undefined) => void;
  /** Layout of the box around the control, so it sits as the control did. */
  anchorClassName?: string;
  children: (trigger: QualityProfileSearchTrigger) => React.ReactNode;
}) {
  const t = useTranslate();
  const [open, setOpen] = React.useState(false);
  const profiles = selectableQualityProfiles(qualityProfiles);

  if (profiles.length < 2) {
    return <>{children({ onClick: () => onSearch(undefined) })}</>;
  }

  const listId = `${id}-quality-profiles`;
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverAnchor asChild>
        <div className={anchorClassName}>
          {children({
            onClick: () => setOpen((current) => !current),
            expanded: open,
            controlsId: listId,
          })}
        </div>
      </PopoverAnchor>
      <PopoverContent
        id={listId}
        side="bottom"
        align="center"
        className="w-64 p-1"
        aria-label={t("qualityProfiles.autoSearch.menuLabel")}
      >
        <p className="px-2 pb-1 pt-1.5 text-xs font-medium text-muted-foreground">
          {t("qualityProfiles.autoSearch.menuLabel")}
        </p>
        <ul className="flex flex-col">
          {profiles.map((profile) => (
            <li key={profile.key || "main"}>
              <button
                type="button"
                id={`${id}-quality-profile-${profile.key || "main"}`}
                className="flex w-full items-center justify-between gap-2 rounded-sm px-2 py-1.5 text-left text-sm hover:bg-accent hover:text-accent-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-[var(--scry-focus)]"
                onClick={() => {
                  setOpen(false);
                  onSearch(profile.isMain ? undefined : profile.key);
                }}
              >
                <span className="truncate">
                  {qualityProfileDisplayName(profile, t)}
                </span>
                {profile.isMain ? (
                  <span className="shrink-0 text-xs text-muted-foreground">
                    {t("qualityProfiles.mainBadge")}
                  </span>
                ) : null}
              </button>
            </li>
          ))}
        </ul>
      </PopoverContent>
    </Popover>
  );
}
