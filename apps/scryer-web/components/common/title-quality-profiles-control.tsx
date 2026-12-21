import * as React from "react";
import { useClient } from "urql";

import { Layers } from "lucide-react";

import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { SettingsRow } from "@/components/common/title-options-settings-grid";
import { Switch } from "@/components/ui/switch";
import { TextActionButton } from "@/components/ui/text-action-button";
import { useSessionUser } from "@/lib/hooks/use-auth";
import { useTranslate } from "@/lib/context/translate-context";
import {
  clearTitleQualityProfileChoiceMutation,
  setTitleQualityProfileChoiceMutation,
} from "@/lib/graphql/mutations";
import {
  qualityProfileDisplayName,
  type TitleQualityProfile,
} from "@/lib/types/title-quality-profiles";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  canManageCatalogSettingsPages,
  hasLibraryPermission,
  LIBRARY_PERMISSIONS,
} from "@/lib/utils/permissions";
import { qualityProfileRefusalMessage } from "@/lib/utils/quality-profile-refusal";

/**
 * The quality profiles a title's library adds, one row each in the title's
 * settings table, right under its main quality profile, with a switch for
 * this title alone. Renders nothing for a title whose library adds none, so
 * such a title's settings look as they always have.
 */
export function TitleQualityProfileSettingsRows({
  titleId,
  libraryId,
  qualityProfiles,
  onChanged,
}: {
  titleId: string;
  libraryId: string | null;
  qualityProfiles: readonly TitleQualityProfile[] | null | undefined;
  onChanged: () => Promise<void> | void;
}) {
  const client = useClient();
  const t = useTranslate();
  const user = useSessionUser();
  const [pendingKey, setPendingKey] = React.useState<string | null>(null);
  const [error, setError] = React.useState<string | null>(null);
  // Turning a profile off cancels its wanted items and pending releases, so
  // it is confirmed first; turning one on is not.
  const [confirmingOff, setConfirmingOff] =
    React.useState<TitleQualityProfile | null>(null);
  const added = (qualityProfiles ?? []).filter((profile) => !profile.isMain);
  if (added.length === 0) {
    return null;
  }
  // Choices for one title are library settings: the server asks for Manage
  // Library on the title's library, or the catalog settings permission.
  const canChange =
    canManageCatalogSettingsPages(user) ||
    hasLibraryPermission(user, libraryId, LIBRARY_PERMISSIONS.manageLibrary);

  const run = async (key: string, request: () => Promise<unknown>) => {
    setPendingKey(key);
    setError(null);
    const mutationError = await request();
    setPendingKey(null);
    if (mutationError) {
      setError(
        qualityProfileRefusalMessage(
          mutationError,
          qualityProfiles,
          t("qualityProfiles.title.saveFailed"),
          t,
        ),
      );
      return;
    }
    await onChanged();
  };

  const setEnabled = (profile: TitleQualityProfile, enabled: boolean) =>
    run(profile.key, async () => {
      const { error: mutationError } = await client
        .mutation(setTitleQualityProfileChoiceMutation, {
          input: { titleId, key: profile.key, enabled },
        })
        .toPromise();
      return mutationError;
    });

  const clearChoice = (profile: TitleQualityProfile) =>
    run(profile.key, async () => {
      const { error: mutationError } = await client
        .mutation(clearTitleQualityProfileChoiceMutation, {
          titleId,
          key: profile.key,
        })
        .toPromise();
      return mutationError;
    });

  return (
    <>
      {added.map((profile, index) => {
        const switchId = selectorId(
          "title-quality-profile-enabled",
          titleId,
          profile.key,
        );
        const name = qualityProfileDisplayName(profile, t);
        const last = index === added.length - 1;
        return (
          <SettingsRow
            key={profile.key}
            icon={Layers}
            label={t("qualityProfiles.addedFallback")}
            help={t("qualityProfiles.title.help")}
            rowAttributes={{
              "data-ui": "title-quality-profile-row",
              "data-title-id": titleId,
              "data-quality-profile-key": profile.key,
              "data-quality-profile-enabled": String(profile.enabled),
              "data-quality-profile-title-choice": String(
                profile.hasTitleChoice,
              ),
            }}
            effective={
              <div className="space-y-1">
                <label htmlFor={switchId}>{name}</label>
                <div className="text-xs text-muted-foreground">
                  {profile.hasTitleChoice
                    ? t("qualityProfiles.title.ownChoice")
                    : t("qualityProfiles.title.fromLibrary")}
                </div>
                {last && error ? (
                  <p
                    role="alert"
                    className="text-xs text-[var(--scry-danger-text)]"
                  >
                    {error}
                  </p>
                ) : null}
              </div>
            }
          >
            <div className="flex items-center justify-end gap-3">
              {profile.hasTitleChoice && canChange ? (
                <TextActionButton
                  id={selectorId(
                    "title-quality-profile-clear",
                    titleId,
                    profile.key,
                  )}
                  disabled={pendingKey !== null}
                  onClick={() => void clearChoice(profile)}
                >
                  {t("qualityProfiles.title.useLibrary")}
                </TextActionButton>
              ) : null}
              <Switch
                id={switchId}
                aria-label={t("qualityProfiles.title.keepFiles", { name })}
                checked={profile.enabled}
                disabled={!canChange || pendingKey !== null}
                onCheckedChange={(checked) => {
                  if (checked) {
                    void setEnabled(profile, true);
                  } else {
                    setConfirmingOff(profile);
                  }
                }}
              />
            </div>
            {last ? (
              <ConfirmDialog
                open={confirmingOff !== null}
                title={
                  confirmingOff
                    ? t("qualityProfiles.title.offTitle", {
                        name: qualityProfileDisplayName(confirmingOff, t),
                      })
                    : ""
                }
                description={
                  confirmingOff
                    ? t("qualityProfiles.title.offDescription", {
                        name: qualityProfileDisplayName(confirmingOff, t),
                      })
                    : ""
                }
                confirmLabel={t("qualityProfiles.title.offConfirm")}
                cancelLabel={t("label.cancel")}
                confirmButtonId={selectorId(
                  "title-quality-profile-off-confirm",
                  titleId,
                  confirmingOff?.key ?? "",
                )}
                isBusy={pendingKey !== null}
                onConfirm={() => {
                  const target = confirmingOff;
                  setConfirmingOff(null);
                  if (target) {
                    void setEnabled(target, false);
                  }
                }}
                onCancel={() => setConfirmingOff(null)}
              />
            ) : null}
          </SettingsRow>
        );
      })}
    </>
  );
}
