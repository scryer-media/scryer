import { titleDeleteErrorMessage } from "@/lib/utils/title-delete-error-message";
import * as React from "react";
import type { Client } from "urql";
import {
  addListExclusionMutation,
  deleteTitlesMutation,
} from "@/lib/graphql/mutations";
import {
  deleteTitlesPreviewQuery,
  listExclusionTitleQuery,
} from "@/lib/graphql/queries";
import type { JobRun, TitleRecord } from "@/lib/types";
import type {
  DeletePreview,
  DeleteTitlesPreview,
  LinkedFilmChoice,
  LinkedFilmOtherTitlePreview,
} from "@/lib/types/delete-preview";
import { linkedFilmOthersRemovable } from "@/lib/types/delete-preview";
import { normalizeJobRun } from "@/lib/utils/job-runs";
import {
  exclusionInputFromTitle,
  type AddListExclusionInput,
} from "@/lib/utils/lists";
import { selectedTitleIdsKey } from "@/lib/utils/title-selection";
import type { Translate } from "@/components/root/types";
import type { SetGlobalStatus } from "@/lib/context/global-status-context";

type UseBulkDeleteArgs = {
  selectedTitles: TitleRecord[];
  bulkActionBusy: boolean;
  setBulkActionBusy: React.Dispatch<React.SetStateAction<boolean>>;
  /** Whether the dialog offers to exclude the removed titles from lists. */
  canExcludeFromLists: boolean;
  client: Client;
  t: Translate;
  setGlobalStatus: SetGlobalStatus;
  registerInteractiveJobRun: (run: JobRun) => void;
  /** Hides the queued titles and follows the deletion job in the catalog. */
  trackQueuedTitleDeletion: (
    acceptedTitleIds: readonly string[],
    run: JobRun | null,
  ) => void;
  setSelectedTitleIds: React.Dispatch<React.SetStateAction<Set<string>>>;
  batchFailureDetail: (error: unknown) => string | null;
  withFailureDetail: (message: string, detail: string | null) => string;
  aggregateDeletePreviews: (previews: DeletePreview[]) => DeletePreview | null;
};

export function useBulkDelete({
  selectedTitles,
  bulkActionBusy,
  setBulkActionBusy,
  canExcludeFromLists,
  client,
  t,
  setGlobalStatus,
  registerInteractiveJobRun,
  trackQueuedTitleDeletion,
  setSelectedTitleIds,
  batchFailureDetail,
  withFailureDetail,
  aggregateDeletePreviews,
}: UseBulkDeleteArgs) {
  const [bulkDeleteDialogOpen, setBulkDeleteDialogOpen] = React.useState(false);
  const [bulkDeleteFilesOnDisk, setBulkDeleteFilesOnDisk] =
    React.useState(false);
  const [bulkDeleteExcludeFromLists, setBulkDeleteExcludeFromLists] =
    React.useState(false);
  const [bulkDeleteTypedConfirmation, setBulkDeleteTypedConfirmation] =
    React.useState("");
  const [bulkDeletePreviewLoading, setBulkDeletePreviewLoading] =
    React.useState(false);
  const [bulkDeletePreviewError, setBulkDeletePreviewError] = React.useState<
    string | null
  >(null);
  const [bulkDeletePreviewsByTitleId, setBulkDeletePreviewsByTitleId] =
    React.useState<Record<string, DeletePreview>>({});
  // Selected titles whose film file is shared with a title outside the selection.
  const [bulkLinkedFilmTitleIds, setBulkLinkedFilmTitleIds] = React.useState<
    string[]
  >([]);
  const [bulkLinkedFilmChoice, setBulkLinkedFilmChoice] =
    React.useState<LinkedFilmChoice | null>(null);
  // The other titles a both-names delete also removes, listed before the
  // choice is offered.
  const [bulkLinkedFilmOthers, setBulkLinkedFilmOthers] = React.useState<
    LinkedFilmOtherTitlePreview[]
  >([]);
  const [
    bulkBothNamesRequiresTypedConfirmation,
    setBulkBothNamesRequiresTypedConfirmation,
  ] = React.useState(false);
  const resetBulkLinkedFilm = React.useCallback(() => {
    setBulkLinkedFilmTitleIds([]);
    setBulkLinkedFilmChoice(null);
    setBulkLinkedFilmOthers([]);
    setBulkBothNamesRequiresTypedConfirmation(false);
  }, []);

  const closeBulkDeleteDialog = React.useCallback(() => {
    setBulkDeleteDialogOpen(false);
    setBulkDeleteFilesOnDisk(false);
    setBulkDeleteExcludeFromLists(false);
    setBulkDeleteTypedConfirmation("");
    setBulkDeletePreviewLoading(false);
    setBulkDeletePreviewError(null);
    setBulkDeletePreviewsByTitleId({});
    resetBulkLinkedFilm();
  }, [resetBulkLinkedFilm]);

  React.useEffect(() => {
    if (!bulkDeleteFilesOnDisk) {
      setBulkDeleteTypedConfirmation("");
      setBulkDeletePreviewLoading(false);
      setBulkDeletePreviewError(null);
      setBulkDeletePreviewsByTitleId({});
      resetBulkLinkedFilm();
    }
  }, [bulkDeleteFilesOnDisk, resetBulkLinkedFilm]);

  // Catalog refreshes rebuild the titles array without changing the selection,
  // so the preview effect keys on the selected id set and reads the current
  // records through a ref. Depending on the array itself would restart the
  // preview — blanking the summary and remounting the typed-confirmation
  // input — on every background scan tick.
  const selectedTitlesKey = React.useMemo(
    () => selectedTitleIdsKey(selectedTitles),
    [selectedTitles],
  );
  const selectedTitlesRef = React.useRef(selectedTitles);
  // Declared before the preview effect so the ref is already current when the
  // preview effect below runs for a changed id set.
  React.useEffect(() => {
    selectedTitlesRef.current = selectedTitles;
  }, [selectedTitles]);

  React.useEffect(() => {
    if (!bulkDeleteDialogOpen || !bulkDeleteFilesOnDisk) {
      return;
    }

    const targets = [...selectedTitlesRef.current];
    if (targets.length === 0) {
      setBulkDeletePreviewLoading(false);
      setBulkDeletePreviewError(null);
      setBulkDeletePreviewsByTitleId({});
      return;
    }

    let cancelled = false;
    setBulkDeletePreviewLoading(true);
    setBulkDeletePreviewError(null);

    const loadPreviews = async () => {
      try {
        const result = await client
          .query<{ deleteTitlesPreview: DeleteTitlesPreview }>(
            deleteTitlesPreviewQuery,
            { input: { titleIds: targets.map((title) => title.id) } },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (cancelled) {
          return;
        }

        if (result.error || !result.data?.deleteTitlesPreview) {
          throw result.error ?? new Error("delete title preview failed");
        }
        const payload = result.data.deleteTitlesPreview;
        const nextPreviewsByTitleId: Record<string, DeletePreview> = {};
        const failedTitles: string[] = [];

        for (const item of payload.items) {
          if (item.preview) {
            nextPreviewsByTitleId[item.titleId] = item.preview;
          } else {
            const title = targets.find((target) => target.id === item.titleId);
            failedTitles.push(title?.name ?? item.titleId);
          }
        }

        setBulkDeletePreviewsByTitleId(nextPreviewsByTitleId);
        setBulkLinkedFilmTitleIds(payload.linkedFilmTitleIds ?? []);
        setBulkLinkedFilmChoice(null);
        setBulkLinkedFilmOthers(payload.linkedFilmOthers ?? []);
        setBulkBothNamesRequiresTypedConfirmation(
          payload.bothNamesRequiresTypedConfirmation ?? false,
        );
        if (payload.failedCount > 0) {
          setBulkDeletePreviewError(
            withFailureDetail(
              t("status.bulkDeletePreviewFailed", {
                failed: payload.failedCount,
              }),
              failedTitles.slice(0, 5).join(", "),
            ),
          );
        } else {
          setBulkDeletePreviewError(null);
        }
      } catch (error) {
        if (cancelled) {
          return;
        }
        setBulkDeletePreviewsByTitleId({});
        setBulkDeletePreviewError(
          withFailureDetail(
            t("status.bulkDeletePreviewFailed", { failed: targets.length }),
            batchFailureDetail(error),
          ),
        );
      } finally {
        if (!cancelled) {
          setBulkDeletePreviewLoading(false);
        }
      }
    };

    void loadPreviews();
    return () => {
      cancelled = true;
    };
  }, [
    batchFailureDetail,
    bulkDeleteDialogOpen,
    bulkDeleteFilesOnDisk,
    client,
    selectedTitlesKey,
    t,
    withFailureDetail,
  ]);

  const bulkLinkedFilmBothAllowed =
    linkedFilmOthersRemovable(bulkLinkedFilmOthers);
  const bulkDeletePreview = React.useMemo(() => {
    const preview = aggregateDeletePreviews(
      Object.values(bulkDeletePreviewsByTitleId).filter(Boolean),
    );
    // Both names also deletes the other titles, so their files count toward
    // the typed confirmation.
    if (
      preview &&
      bulkLinkedFilmChoice === "BOTH_NAMES" &&
      bulkBothNamesRequiresTypedConfirmation
    ) {
      return { ...preview, requiresTypedConfirmation: true };
    }
    return preview;
  }, [
    aggregateDeletePreviews,
    bulkBothNamesRequiresTypedConfirmation,
    bulkDeletePreviewsByTitleId,
    bulkLinkedFilmChoice,
  ]);
  const bulkLinkedFilmPending =
    bulkDeleteFilesOnDisk &&
    bulkLinkedFilmTitleIds.length > 0 &&
    (bulkLinkedFilmChoice === null ||
      (bulkLinkedFilmChoice === "BOTH_NAMES" && !bulkLinkedFilmBothAllowed));
  const bulkDeletePreviewMissing =
    bulkDeleteFilesOnDisk &&
    selectedTitles.some((title) => !bulkDeletePreviewsByTitleId[title.id]);
  const bulkDeleteConfirmDisabled =
    bulkActionBusy ||
    selectedTitles.length === 0 ||
    (bulkDeleteFilesOnDisk &&
      (bulkDeletePreviewLoading ||
        !!bulkDeletePreviewError ||
        bulkDeletePreviewMissing ||
        bulkLinkedFilmPending ||
        !bulkDeletePreview ||
        (bulkDeletePreview.requiresTypedConfirmation &&
          bulkDeleteTypedConfirmation.trim() !== "DELETE")));

  const confirmBulkDeleteTitles = React.useCallback(async () => {
    const targets = [...selectedTitles];
    if (targets.length === 0 || bulkActionBusy) {
      return;
    }

    const excludeFromLists = canExcludeFromLists && bulkDeleteExcludeFromLists;
    setBulkActionBusy(true);
    try {
      // Catalog rows may not carry external ids, so read them while the titles
      // still exist. The exclusions themselves are only sent after the delete.
      const exclusionsByTitleId = new Map<
        string,
        AddListExclusionInput | null
      >();
      if (excludeFromLists) {
        for (const title of targets) {
          let exclusion = exclusionInputFromTitle(title);
          if (!exclusion) {
            const lookup = await client
              .query(
                listExclusionTitleQuery,
                { id: title.id },
                { requestPolicy: "network-only" },
              )
              .toPromise()
              .catch(() => null);
            const found = lookup?.data?.title as TitleRecord | null | undefined;
            exclusion = found ? exclusionInputFromTitle(found) : null;
          }
          exclusionsByTitleId.set(title.id, exclusion);
        }
      }
      const items = targets.map((title) => {
        const preview = bulkDeletePreviewsByTitleId[title.id];
        if (bulkDeleteFilesOnDisk && !preview) {
          throw new Error("Delete preview is not ready yet.");
        }
        return {
          titleId: title.id,
          ...(bulkDeleteFilesOnDisk
            ? { previewFingerprint: preview?.fingerprint }
            : {}),
        };
      });
      const result = await client
        .mutation<{
          deleteTitles?: {
            acceptedTitleIds?: string[];
            jobRun?: unknown;
          };
        }>(deleteTitlesMutation, {
          input: {
            items,
            deleteFilesOnDisk: bulkDeleteFilesOnDisk,
            ...(bulkDeleteFilesOnDisk && bulkDeleteTypedConfirmation.trim()
              ? { typedConfirmation: bulkDeleteTypedConfirmation.trim() }
              : {}),
            ...(bulkDeleteFilesOnDisk &&
            bulkLinkedFilmTitleIds.length > 0 &&
            bulkLinkedFilmChoice
              ? {
                  linkedFilmChoice: bulkLinkedFilmChoice,
                  ...(bulkLinkedFilmChoice === "BOTH_NAMES"
                    ? {
                        linkedFilmOthers: bulkLinkedFilmOthers.flatMap(
                          (other) =>
                            other.titleId && other.previewFingerprint
                              ? [
                                  {
                                    id: other.titleId,
                                    previewFingerprint:
                                      other.previewFingerprint,
                                  },
                                ]
                              : [],
                        ),
                      }
                    : {}),
                }
              : {}),
          },
        })
        .toPromise();
      if (result.error) {
        throw result.error;
      }
      const acceptedIds = result.data?.deleteTitles?.acceptedTitleIds ?? [];
      const run = normalizeJobRun(result.data?.deleteTitles?.jobRun);
      trackQueuedTitleDeletion(acceptedIds, run);
      if (run) {
        registerInteractiveJobRun(run);
      }
      setSelectedTitleIds(new Set());
      closeBulkDeleteDialog();
      setGlobalStatus(
        `Queued deletion for ${acceptedIds.length} title${acceptedIds.length === 1 ? "" : "s"}.`,
        { level: "SUCCESS" },
      );

      // Separate requests made only after the delete was accepted, so they can
      // never change what the delete removes.
      if (excludeFromLists) {
        let withoutIds = 0;
        let failed = 0;
        for (const titleId of acceptedIds) {
          const exclusion = exclusionsByTitleId.get(titleId);
          if (!exclusion) {
            withoutIds += 1;
            continue;
          }
          const exclusionFailed = await client
            .mutation(addListExclusionMutation, { input: exclusion })
            .toPromise()
            .then((exclusionResult) => Boolean(exclusionResult.error))
            .catch(() => true);
          if (exclusionFailed) failed += 1;
        }
        if (withoutIds > 0) {
          setGlobalStatus(
            t("lists.exclusions.bulkDeleteNoIds", { count: withoutIds }),
            { level: "WARNING" },
          );
        }
        if (failed > 0) {
          setGlobalStatus(
            t("lists.exclusions.bulkDeleteFailed", { count: failed }),
            { level: "ERROR" },
          );
        }
      }
    } catch (error) {
      setGlobalStatus(
        titleDeleteErrorMessage(error, t, t("status.bulkTitleDeleteFailed")),
        { level: "ERROR" },
      );
    } finally {
      setBulkActionBusy(false);
    }
  }, [
    bulkActionBusy,
    bulkDeleteExcludeFromLists,
    bulkDeleteFilesOnDisk,
    bulkDeletePreviewsByTitleId,
    bulkDeleteTypedConfirmation,
    bulkLinkedFilmChoice,
    bulkLinkedFilmOthers,
    bulkLinkedFilmTitleIds,
    canExcludeFromLists,
    client,
    closeBulkDeleteDialog,
    registerInteractiveJobRun,
    selectedTitles,
    setBulkActionBusy,
    setGlobalStatus,
    setSelectedTitleIds,
    t,
    trackQueuedTitleDeletion,
  ]);

  const openBulkTitleDelete = React.useCallback(() => {
    // The selection may span libraries: the server checks delete rights on
    // every title's library before it accepts the job.
    if (selectedTitles.length === 0 || bulkActionBusy) {
      return;
    }
    setBulkDeleteFilesOnDisk(false);
    setBulkDeleteExcludeFromLists(false);
    setBulkDeleteTypedConfirmation("");
    setBulkDeletePreviewLoading(false);
    setBulkDeletePreviewError(null);
    setBulkDeletePreviewsByTitleId({});
    resetBulkLinkedFilm();
    setBulkDeleteDialogOpen(true);
  }, [bulkActionBusy, resetBulkLinkedFilm, selectedTitles.length]);

  return {
    bulkDeleteDialogOpen,
    setBulkDeleteDialogOpen,
    bulkDeleteFilesOnDisk,
    setBulkDeleteFilesOnDisk,
    bulkDeleteExcludeFromLists,
    setBulkDeleteExcludeFromLists,
    bulkDeleteTypedConfirmation,
    setBulkDeleteTypedConfirmation,
    bulkDeletePreviewLoading,
    setBulkDeletePreviewLoading,
    bulkDeletePreviewError,
    setBulkDeletePreviewError,
    bulkDeletePreviewsByTitleId,
    setBulkDeletePreviewsByTitleId,
    closeBulkDeleteDialog,
    bulkDeletePreview,
    bulkDeleteConfirmDisabled,
    confirmBulkDeleteTitles,
    openBulkTitleDelete,
    bulkLinkedFilmTitleIds,
    bulkLinkedFilmChoice,
    setBulkLinkedFilmChoice,
    bulkLinkedFilmOthers,
    bulkLinkedFilmBothAllowed,
  };
}
