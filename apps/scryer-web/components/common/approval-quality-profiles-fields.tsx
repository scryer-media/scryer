import * as React from "react";
import { useClient } from "urql";

import { Switch } from "@/components/ui/switch";
import { useSessionUser } from "@/lib/hooks/use-auth";
import { useTranslate } from "@/lib/context/translate-context";
import { approvalAddedQualityProfilesQuery } from "@/lib/graphql/queries";
import { qualityProfileDisplayName } from "@/lib/types/title-quality-profiles";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  canManageCatalogSettingsPages,
  hasLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";

export type AddedQualityProfileRow = {
  key: string;
  qualityProfileName: string | null;
};

type AddedQualityProfilesResult = {
  libraryAddedQualityProfiles?: AddedQualityProfileRow[] | null;
};

/**
 * The quality profiles the request's library adds, each with a switch for the
 * title the approval creates. Renders nothing while loading, for a library
 * that adds none, or for an approver who cannot read the library's quality
 * profiles; the approval then sends no choice and the request's rules decide.
 * A title already in the library keeps its own choices.
 */
export function ApprovalQualityProfilesFields({
  libraryId,
  value,
  onLoaded,
  onChange,
  disabled,
  children,
}: {
  libraryId: string;
  /// Keys switched off.
  value: readonly string[];
  /// Called once the library's added quality profiles load, never on a
  /// failed load.
  onLoaded: (rows: AddedQualityProfileRow[]) => void;
  onChange: (keys: string[]) => void;
  disabled?: boolean;
  /// Shown under the switches, such as the rule that suggested them.
  children?: React.ReactNode;
}) {
  const client = useClient();
  const t = useTranslate();
  const user = useSessionUser();
  const [rows, setRows] = React.useState<AddedQualityProfileRow[]>([]);
  // The server reads a library's quality profiles for Manage Library on it or
  // the catalog settings permission; an approver with neither is not asked.
  const canRead =
    canManageCatalogSettingsPages(user) ||
    hasLibraryPermission(user, libraryId, LIBRARY_PERMISSIONS.manageLibrary);
  // The load reads the latest callback without reloading when the parent
  // re-renders.
  const loadedRef = React.useRef(onLoaded);
  React.useEffect(() => {
    loadedRef.current = onLoaded;
  });

  React.useEffect(() => {
    setRows([]);
    if (!canRead) return;
    let current = true;
    void client
      .query<AddedQualityProfilesResult>(
        approvalAddedQualityProfilesQuery,
        { libraryId },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (!current || error) return;
        const loaded = data?.libraryAddedQualityProfiles ?? [];
        setRows(loaded);
        loadedRef.current(loaded);
      });
    return () => {
      current = false;
    };
  }, [canRead, client, libraryId]);

  if (rows.length === 0) return null;
  const off = new Set(value);
  return (
    <div
      id={selectorId("approve-media-request-quality-profiles")}
      className="space-y-2"
    >
      <span className="block text-sm font-medium text-card-foreground">
        {t("qualityProfiles.title.heading")}
      </span>
      <p className="text-xs text-muted-foreground">
        {t("qualityProfiles.title.help")}
      </p>
      <ul className="space-y-1.5">
        {rows.map((row) => {
          const switchId = selectorId(
            "approve-media-request-quality-profile",
            row.key,
          );
          const name = qualityProfileDisplayName(
            { isMain: false, qualityProfileName: row.qualityProfileName },
            t,
          );
          return (
            <li
              key={row.key}
              className="flex flex-wrap items-center justify-between gap-2"
            >
              <label htmlFor={switchId} className="text-sm">
                {name}
              </label>
              <Switch
                id={switchId}
                aria-label={t("qualityProfiles.title.keepFiles", { name })}
                checked={!off.has(row.key)}
                disabled={disabled}
                onCheckedChange={(checked) =>
                  onChange(
                    checked
                      ? value.filter((key) => key !== row.key)
                      : [...value, row.key],
                  )
                }
              />
            </li>
          );
        })}
      </ul>
      {children}
    </div>
  );
}
