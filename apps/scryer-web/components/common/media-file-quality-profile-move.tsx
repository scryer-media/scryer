import * as React from "react";
import { useClient } from "urql";

import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { SingleSelectField } from "@/components/ui/select";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { moveMediaFileToQualityProfileMutation } from "@/lib/graphql/mutations";
import {
  qualityProfileDisplayName,
  qualityProfileKeyFromSelectValue,
  qualityProfileSelectValue,
  selectableQualityProfiles,
  type QualityProfileAssignment,
  type TitleQualityProfile,
} from "@/lib/types/title-quality-profiles";
import { mediaFileBaseName } from "@/lib/utils/media-info-format";
import { qualityProfileRefusalMessage } from "@/lib/utils/quality-profile-refusal";

/** The file an operator is moving to another quality profile. */
export type QualityProfileMoveTarget = {
  fileId: string;
  filePath: string;
  qualityProfile: QualityProfileAssignment | null | undefined;
};

type MoveMediaFileToQualityProfileData = {
  moveMediaFileToQualityProfile?: {
    file: { id: string };
    arrivedAsPrimary: boolean;
    leftPrimary: boolean;
  } | null;
};

/**
 * The "Move to another quality profile" flow for a library file: the operator
 * picks another of the title's quality profiles and confirms. The server
 * renames the file for that profile when the naming template asks for it; no
 * file is deleted.
 */
export function useQualityProfileMove({
  qualityProfiles,
  onMoved,
}: {
  qualityProfiles: readonly TitleQualityProfile[] | null | undefined;
  onMoved: (moved: QualityProfileMoveTarget) => Promise<void> | void;
}) {
  const client = useClient();
  const t = useTranslate();
  const setGlobalStatus = useGlobalStatus();
  const [target, setTarget] = React.useState<QualityProfileMoveTarget | null>(
    null,
  );
  const [destination, setDestination] = React.useState<string | null>(null);
  const [error, setError] = React.useState<string | null>(null);
  const [moving, setMoving] = React.useState(false);

  const currentKey = target?.qualityProfile?.key ?? "";
  const options = React.useMemo(
    () =>
      selectableQualityProfiles(qualityProfiles).filter(
        (profile) => profile.key !== currentKey,
      ),
    [currentKey, qualityProfiles],
  );

  const openMove = React.useCallback((next: QualityProfileMoveTarget) => {
    setTarget(next);
    setDestination(null);
    setError(null);
  }, []);

  const close = React.useCallback(() => {
    if (moving) return;
    setTarget(null);
  }, [moving]);

  const selectedKey = destination ?? options[0]?.key ?? null;
  const fileName = target
    ? (mediaFileBaseName(target.filePath) ?? target.filePath)
    : "";
  const nameOf = (key: string) => {
    const profile = (qualityProfiles ?? []).find(
      (candidate) => candidate.key === key,
    );
    return qualityProfileDisplayName(
      profile ?? { isMain: key === "", qualityProfileName: null },
      t,
    );
  };

  const confirm = async () => {
    if (!target || selectedKey === null) return;
    setMoving(true);
    setError(null);
    const { data, error: mutationError } = await client
      .mutation<MoveMediaFileToQualityProfileData>(
        moveMediaFileToQualityProfileMutation,
        {
          input: {
            mediaFileId: target.fileId,
            qualityProfileKey: selectedKey,
          },
        },
      )
      .toPromise();
    setMoving(false);
    const result = data?.moveMediaFileToQualityProfile;
    if (mutationError || !result) {
      setError(
        qualityProfileRefusalMessage(
          mutationError,
          qualityProfiles,
          t("qualityProfiles.move.failed"),
          t,
        ),
      );
      return;
    }
    const lines = [
      t("qualityProfiles.move.done", {
        file: fileName,
        name: nameOf(selectedKey),
      }),
    ];
    if (!result.arrivedAsPrimary) {
      lines.push(t("qualityProfiles.move.arrivedAsAdditional"));
    }
    if (result.leftPrimary) {
      lines.push(
        t("qualityProfiles.move.leftPrimary", { name: nameOf(currentKey) }),
      );
    }
    setGlobalStatus(lines.join(" "), { level: "SUCCESS" });
    setTarget(null);
    await onMoved(target);
  };

  const moveDialog = (
    <Dialog
      open={target !== null}
      onOpenChange={(open) => {
        if (!open) close();
      }}
    >
      <DialogContent id="media-file-quality-profile-move-dialog">
        <DialogHeader>
          <DialogTitle>{t("qualityProfiles.move.title")}</DialogTitle>
          <DialogDescription>
            {t("qualityProfiles.move.description", { file: fileName })}
          </DialogDescription>
        </DialogHeader>
        <div className="space-y-3 text-sm">
          <p
            id="media-file-quality-profile-move-file"
            className="break-all font-[family-name:var(--font-code)] text-xs text-[var(--scry-text2)]"
          >
            {fileName}
          </p>
          <SingleSelectField
            id="media-file-quality-profile-move-destination"
            label={t("qualityProfiles.move.destination")}
            chrome="dialog"
            value={
              selectedKey === null
                ? undefined
                : qualityProfileSelectValue(selectedKey)
            }
            onValueChange={(value) =>
              setDestination(qualityProfileKeyFromSelectValue(value))
            }
            disabled={moving || options.length === 0}
            options={options.map((profile) => ({
              value: qualityProfileSelectValue(profile.key),
              label: qualityProfileDisplayName(profile, t),
            }))}
          />
          <p className="text-xs text-muted-foreground">
            {t("qualityProfiles.move.nothingDeleted")}
          </p>
          {error ? (
            <p
              id="media-file-quality-profile-move-error"
              role="alert"
              className="text-xs text-[var(--scry-danger-text)]"
            >
              {error}
            </p>
          ) : null}
        </div>
        <DialogFooter>
          <Button
            type="button"
            variant="secondary"
            onClick={close}
            disabled={moving}
          >
            {t("label.cancel")}
          </Button>
          <Button
            id="media-file-quality-profile-move-confirm"
            type="button"
            onClick={() => void confirm()}
            disabled={moving || selectedKey === null}
          >
            {moving ? <LoadingMark className="mr-2 h-4 w-4" /> : null}
            {t("qualityProfiles.move.confirm")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );

  return { openMove, moveDialog };
}
