import { useCallback, useEffect, useState } from "react";
import { CircleMinus } from "lucide-react";
import { Link } from "react-router";
import { useClient } from "urql";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import { SingleSelectField } from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import {
  hasGraphQlErrorReason,
  userFacingGraphQlErrorMessage,
} from "@/lib/graphql/error-message";
import { viewFromFacet } from "@/lib/facets/helpers";
import type { Facet } from "@/lib/types/titles";
import { buildViewPath } from "@/lib/utils/routing";
import {
  removeLibraryAddedQualityProfileMutation,
  setLibraryAddedQualityProfileMutation,
} from "@/lib/graphql/mutations";
import { libraryAddedQualityProfilesQuery } from "@/lib/graphql/queries";
import type { ParsedQualityProfile } from "@/lib/types/quality-profiles";
import { qualityProfileDisplayName } from "@/lib/types/title-quality-profiles";
import { selectorId } from "@/lib/utils/dom-ids";

type AddedQualityProfileRow = {
  key: string;
  qualityProfileId: string;
  qualityProfileName: string | null;
};

type AddedQualityProfilesResult = {
  libraryAddedQualityProfiles?: AddedQualityProfileRow[] | null;
};

type SetAddedQualityProfileResult = {
  setLibraryAddedQualityProfile?: AddedQualityProfileRow[] | null;
};

type RemoveAddedQualityProfileResult = {
  removeLibraryAddedQualityProfile?: AddedQualityProfileRow[] | null;
};

/**
 * The quality profiles a library adds beside each title's main one. Every
 * change saves at once; it is not part of the library draft. Added profiles
 * keep their files in the title's own folder, so the library's file name
 * template has to tell them apart.
 */
/** The refusal whose fix is on the facet's Renaming page. */
const TEMPLATE_LACKS_TOKEN_REASON =
  "PROFILE_SLOTS_SAME_FOLDER_TEMPLATE_LACKS_QUALITY_PROFILE";

export function LibraryAddedQualityProfiles({
  libraryId,
  facet,
  mainQualityProfileId,
  qualityProfiles,
  disabled,
}: {
  libraryId: string;
  /** The library's facet, whose Renaming page holds its rename template. */
  facet: Facet;
  /** The library's effective main quality profile, left out of the choices. */
  mainQualityProfileId: string | null;
  qualityProfiles: readonly ParsedQualityProfile[];
  disabled?: boolean;
}) {
  const t = useTranslate();
  const client = useClient();
  const view = viewFromFacet(facet);
  const [rows, setRows] = useState<AddedQualityProfileRow[] | null>(null);
  const [loadFailed, setLoadFailed] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [templateLacksToken, setTemplateLacksToken] = useState(false);
  const [newProfileId, setNewProfileId] = useState<string | null>(null);
  const [removing, setRemoving] = useState<AddedQualityProfileRow | null>(null);

  const load = useCallback(async () => {
    setRows(null);
    setLoadFailed(false);
    const { data, error: queryError } = await client
      .query<AddedQualityProfilesResult>(
        libraryAddedQualityProfilesQuery,
        { libraryId },
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (queryError) {
      setLoadFailed(true);
      return;
    }
    setRows(data?.libraryAddedQualityProfiles ?? []);
  }, [client, libraryId]);

  useEffect(() => {
    void load();
  }, [load]);

  const nameOf = (row: AddedQualityProfileRow) =>
    qualityProfileDisplayName(
      {
        isMain: false,
        qualityProfileName:
          row.qualityProfileName ??
          qualityProfiles.find((profile) => profile.id === row.qualityProfileId)
            ?.name ??
          null,
      },
      t,
    );

  const takenIds = new Set([
    ...(mainQualityProfileId ? [mainQualityProfileId] : []),
    ...(rows ?? []).map((row) => row.qualityProfileId),
  ]);
  const addChoices = qualityProfiles.filter(
    (profile) => !takenIds.has(profile.id),
  );
  const selectedNewId =
    newProfileId && addChoices.some((profile) => profile.id === newProfileId)
      ? newProfileId
      : (addChoices[0]?.id ?? null);

  const save = async (qualityProfileId: string, key?: string) => {
    setBusy(true);
    setError(null);
    setTemplateLacksToken(false);
    const { data, error: mutationError } = await client
      .mutation<SetAddedQualityProfileResult>(
        setLibraryAddedQualityProfileMutation,
        { input: { libraryId, qualityProfileId, ...(key ? { key } : {}) } },
      )
      .toPromise();
    setBusy(false);
    if (mutationError || !data?.setLibraryAddedQualityProfile) {
      setTemplateLacksToken(
        hasGraphQlErrorReason(
          mutationError,
          TEMPLATE_LACKS_TOKEN_REASON,
          "VALIDATION_ERROR",
        ),
      );
      setError(
        userFacingGraphQlErrorMessage(
          mutationError,
          t("qualityProfiles.library.saveFailed"),
          t,
        ),
      );
      return;
    }
    setRows(data.setLibraryAddedQualityProfile);
    setNewProfileId(null);
  };

  const remove = async (row: AddedQualityProfileRow) => {
    setBusy(true);
    setError(null);
    setTemplateLacksToken(false);
    const { data, error: mutationError } = await client
      .mutation<RemoveAddedQualityProfileResult>(
        removeLibraryAddedQualityProfileMutation,
        { libraryId, key: row.key },
      )
      .toPromise();
    setBusy(false);
    setRemoving(null);
    if (mutationError || !data?.removeLibraryAddedQualityProfile) {
      setError(
        userFacingGraphQlErrorMessage(
          mutationError,
          t("qualityProfiles.library.saveFailed"),
          t,
        ),
      );
      return;
    }
    setRows(data.removeLibraryAddedQualityProfile);
  };

  if (loadFailed) {
    return (
      <p className="text-xs text-[var(--scry-danger-text)]">
        {t("qualityProfiles.library.loadFailed")}
      </p>
    );
  }
  if (rows === null) {
    return null;
  }

  const controlsDisabled = disabled || busy;
  return (
    <div
      className="space-y-3"
      id={selectorId("library-quality-profiles", libraryId)}
      data-library-id={libraryId}
    >
      {rows.length === 0 ? (
        <p className="text-xs text-[var(--scry-muted3)]">
          {t("qualityProfiles.library.empty")}
        </p>
      ) : (
        <ul className="space-y-2">
          {rows.map((row) => (
            <li key={row.key} className="flex items-end gap-2">
              <div className="min-w-0 flex-1">
                <SingleSelectField
                  id={selectorId("library-quality-profile", libraryId, row.key)}
                  label={t("qualityProfiles.library.profileLabel")}
                  value={row.qualityProfileId}
                  disabled={controlsDisabled}
                  onValueChange={(value) => {
                    if (value !== row.qualityProfileId) {
                      void save(value, row.key);
                    }
                  }}
                  options={qualityProfiles
                    .filter(
                      (profile) =>
                        profile.id === row.qualityProfileId ||
                        !takenIds.has(profile.id),
                    )
                    .map((profile) => ({
                      value: profile.id,
                      label: profile.name,
                    }))}
                />
              </div>
              <IconButton
                id={selectorId(
                  "library-quality-profile-remove",
                  libraryId,
                  row.key,
                )}
                label={t("qualityProfiles.library.remove", {
                  name: nameOf(row),
                })}
                disabled={controlsDisabled}
                onClick={() => setRemoving(row)}
              >
                <CircleMinus className="h-4 w-4" />
              </IconButton>
            </li>
          ))}
        </ul>
      )}
      {addChoices.length > 0 ? (
        <div className="flex items-end gap-2">
          <div className="min-w-0 flex-1">
            <SingleSelectField
              id={selectorId("library-quality-profile-new", libraryId)}
              label={t("qualityProfiles.library.addLabel")}
              value={selectedNewId ?? undefined}
              disabled={controlsDisabled}
              onValueChange={setNewProfileId}
              options={addChoices.map((profile) => ({
                value: profile.id,
                label: profile.name,
              }))}
            />
          </div>
          <Button
            id={selectorId("library-quality-profile-add", libraryId)}
            type="button"
            variant="secondary"
            disabled={controlsDisabled || selectedNewId === null}
            onClick={() => {
              if (selectedNewId) void save(selectedNewId);
            }}
          >
            {t("label.add")}
          </Button>
        </div>
      ) : null}
      {error ? (
        <p role="alert" className="text-xs text-[var(--scry-danger-text)]">
          {error}
          {templateLacksToken && view ? (
            <>
              {" "}
              <Link
                id="library-added-quality-profiles-open-renaming"
                to={buildViewPath(view, undefined, "renaming")}
                className="font-medium underline underline-offset-2"
              >
                {t("qualityProfiles.library.openRenaming")}
              </Link>
            </>
          ) : null}
        </p>
      ) : null}
      <ConfirmDialog
        open={removing !== null}
        title={t("qualityProfiles.library.removeTitle")}
        description={
          removing
            ? t("qualityProfiles.library.removeDescription", {
                name: nameOf(removing),
              })
            : ""
        }
        confirmLabel={t("label.remove")}
        cancelLabel={t("label.cancel")}
        confirmButtonId={selectorId(
          "library-quality-profile-remove-confirm",
          libraryId,
        )}
        isBusy={busy}
        onConfirm={() => (removing ? remove(removing) : undefined)}
        onCancel={() => setRemoving(null)}
      />
    </div>
  );
}
