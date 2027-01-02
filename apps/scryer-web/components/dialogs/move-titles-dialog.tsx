import { publicAssetUrl } from "@/lib/runtime-config";
import * as React from "react";
import { useClient } from "urql";
import {
  ArrowRight,
  HardDrive,
  Library,
  Merge,
  TriangleAlert,
  User,
  X,
} from "lucide-react";

import { Badge } from "@/components/ui/badge";
import {
  Table,
  TableHeader,
  TableBody,
  TableRow,
  TableHead,
  TableCell,
} from "@/components/ui/table";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { locationOperationPreviewQuery } from "@/lib/graphql/queries";
import {
  LocationDialogDismissButton,
  LocationDialogPrimaryButton,
  LocationOperationErrorNotice,
  LocationOperationStartedPanel,
  ViewOperationButton,
  useLocationOperationStart,
} from "@/components/dialogs/location-operation-start";
import {
  ambiguousCandidates,
  blockingTitleRows,
  classBlocksStart,
  classificationLabelKey,
  classifiedTitlePlacement,
  crossLibraryDestinations,
  destinationLibraryDisabledReasonKey,
  eligibleSameLibraryRoots,
  facetConversionSummary,
  initialMoveStep,
  moveWizardRequestMode,
  isAmbiguousDestinationBlock,
  isCrossLibraryDestination,
  isSameNameWarning,
  mergePreviewsBySourceTitle,
  mergeRoleGroupKey,
  mergeSummaryPresentation,
  movesThroughWizard,
  moveWizardCanAdvance,
  nextMoveStep,
  offersModeSelection,
  orderedPlanKindCounts,
  orderedPlanSections,
  planKindLabelKey,
  populatedClassificationGroups,
  previewCanStart,
  previousMoveStep,
  remainingSelection,
  sameNamedDestinationTitle,
  settledDestinationPick,
  startModeInput,
  toCount,
  transferStatement,
  typedConfirmationSatisfied,
  type ClassifiedTitlePlacement,
  type FacetConversionSummary,
  type LocationClassifiedTitle,
  type LocationOperationPreview,
  type LocationPlanItem,
  type MergeSummaryPresentation,
  type MoveDestinationKind,
  type MoveWizardStep,
  type RequestableMoveMode,
  type TitleLocationClass,
} from "@/lib/location-operations";
import { formatByteCount } from "@/lib/utils/activity-utils";
import type { LibraryRootRecord } from "@/lib/types/titles";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import { LoadingMark } from "@/components/common/loading-mark";
import { facetBadgeLabelKey } from "@/lib/facets/helpers";
import { useFacets } from "@/lib/facets/use-facets";
import {
  useMoveDestinationLibraries,
  type MoveDestinationLibrary,
} from "./use-move-destination-libraries";

const NO_LIBRARIES: MoveDestinationLibrary[] = [];

/** A title the move workflow was opened for. */
export type MoveTitleRef = {
  id: string;
  name: string;
  libraryId: string;
  libraryName?: string | null;
  rootFolderId?: string | null;
  rootFolderPath?: string | null;
};

type Props = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  titles: MoveTitleRef[];
  /** Libraries the caller already read; left out, the dialog reads them. */
  libraries?: MoveDestinationLibrary[];
  /** Root the destination control opens on, when the caller already picked one. */
  initialRootId?: string | null;
  /** Fires with the accepted operation id after a successful confirm. */
  onStarted?: (operationId: string) => void;
};

function sortRoots(roots: LibraryRootRecord[]): LibraryRootRecord[] {
  return [...roots].sort((left, right) => {
    if (left.isDefault !== right.isDefault) {
      return left.isDefault ? -1 : 1;
    }
    return left.path.localeCompare(right.path);
  });
}

/**
 * Choose a destination and who moves the files before requesting a plan.
 * A preselected destination opens at the method step. Manual instructions
 * use catalog data; only the managed preview discovers files.
 */
export function MoveTitlesDialog({
  open,
  onOpenChange,
  titles,
  libraries: suppliedLibraries,
  initialRootId,
  onStarted,
}: Props) {
  const client = useClient();
  const t = useTranslate();
  const { isVisible } = useFacets();
  const loadsLibraries = suppliedLibraries === undefined;
  const loaded = useMoveDestinationLibraries(open && loadsLibraries);
  const libraries = suppliedLibraries ?? loaded.libraries ?? NO_LIBRARIES;
  const librariesPending = loadsLibraries && loaded.libraries === null;

  const sourceLibraryIds = React.useMemo(
    () => Array.from(new Set(titles.map((title) => title.libraryId))),
    [titles],
  );
  const soleSourceLibraryId =
    sourceLibraryIds.length === 1 ? sourceLibraryIds[0] : null;
  const initialLibraryId =
    libraries.find((library) =>
      library.roots.some((root) => root.id === initialRootId),
    )?.id ??
    soleSourceLibraryId ??
    "";

  // A preselected root skips destination selection, never method selection.
  const throughWizard = movesThroughWizard(initialRootId);
  const [step, setStep] = React.useState<MoveWizardStep>(() =>
    initialMoveStep(initialRootId),
  );
  const [kind, setKind] = React.useState<MoveDestinationKind | null>(null);
  const [libraryId, setLibraryId] = React.useState<string>(initialLibraryId);
  const [rootId, setRootId] = React.useState<string>(initialRootId ?? "");
  const mode = moveWizardRequestMode(open, step);
  const chosenMethod = React.useRef<RequestableMoveMode | null>(null);
  const [deselected, setDeselected] = React.useState<Set<string>>(new Set());
  const [preview, setPreview] = React.useState<LocationOperationPreview | null>(
    null,
  );
  // The title ids exactly as the preview in hand was requested. The planner
  // keeps submission order, and the fingerprint covers its items in that order,
  // so start has to resubmit this list rather than `preview.selection`, which
  // the header sorts: a selection the user made in any other order would
  // otherwise be refused as a stale plan on every attempt.
  const previewedTitleIds = React.useRef<string[]>([]);
  const [previewLoading, setPreviewLoading] = React.useState(false);
  const [previewError, setPreviewError] = React.useState<string | null>(null);
  const [typedConfirmation, setTypedConfirmation] = React.useState("");
  // Bumped to force a fresh preview when nothing else about the request changed
  // (a refused confirmation, or the user asking to re-preview).
  const [previewNonce, setPreviewNonce] = React.useState(0);

  // The preview effect always fetches network-only; the nonce is what makes it
  // run again when the request itself is unchanged.
  const refreshPreview = React.useCallback(
    () => setPreviewNonce((current) => current + 1),
    [],
  );
  const {
    starting,
    startError,
    planChanged,
    startedOperationId,
    start,
    clearStartError,
    resetAll: resetStartAll,
    clearPlanChanged,
  } = useLocationOperationStart({
    failedMessage: t("move.startFailed"),
    onNeedsFreshPreview: refreshPreview,
    onStarted,
  });

  const titleById = React.useMemo(
    () => new Map(titles.map((title) => [title.id, title])),
    [titles],
  );
  const libraryById = React.useMemo(
    () => new Map(libraries.map((library) => [library.id, library])),
    [libraries],
  );
  const destinationRoots = React.useMemo(
    () => sortRoots(libraryById.get(libraryId)?.roots ?? []),
    [libraryById, libraryId],
  );
  // The wizard's two destination shapes: the source library's other roots, and
  // every library that is not the source one.
  const sameLibraryRoots = React.useMemo(
    () =>
      eligibleSameLibraryRoots(
        sortRoots(libraryById.get(soleSourceLibraryId ?? "")?.roots ?? []),
        titles.map((title) => title.rootFolderId ?? null),
      ),
    [libraryById, soleSourceLibraryId, titles],
  );
  const otherLibraries = React.useMemo(
    () => crossLibraryDestinations(libraries, soleSourceLibraryId, isVisible),
    [isVisible, libraries, soleSourceLibraryId],
  );
  const rootPathById = React.useMemo(() => {
    const paths = new Map<string, string>();
    for (const library of libraries) {
      for (const root of library.roots) {
        paths.set(root.id, root.path);
      }
    }
    return paths;
  }, [libraries]);

  // Reopening on a different selection must never inherit the previous plan.
  React.useEffect(() => {
    chosenMethod.current = null;
    if (!open) {
      return;
    }
    setStep(initialMoveStep(initialRootId));
    setKind(null);
    setLibraryId(initialLibraryId);
    setRootId(initialRootId ?? "");
    setDeselected(new Set());
    setPreview(null);
    setPreviewError(null);
    setTypedConfirmation("");
    setPreviewNonce(0);
    resetStartAll();
  }, [open, initialLibraryId, initialRootId, resetStartAll]);

  const selection = React.useMemo(
    () =>
      remainingSelection(
        titles.map((title) => title.id),
        deselected,
      ),
    [deselected, titles],
  );
  const selectionKey = selection.join(",");

  // Every destination or selection change voids the previous fingerprint, so
  // the preview is re-read rather than patched (FR-016, FR-086).
  React.useEffect(() => {
    // The wizard's earlier steps are picks, not requests: nothing is planned
    // until the destination is settled and the plan step is on screen.
    // On reopen, the previous step may render before its reset takes effect.
    // Only an explicit choice in this wizard session can start discovery.
    if (
      !mode ||
      chosenMethod.current !== mode ||
      !rootId ||
      selection.length === 0
    ) {
      setPreview(null);
      setPreviewLoading(false);
      return undefined;
    }
    let active = true;
    setPreview(null);
    setPreviewLoading(true);
    setPreviewError(null);
    clearStartError();
    const requestedTitleIds = selection;
    client
      .query(
        locationOperationPreviewQuery,
        {
          input: {
            titleIds: requestedTitleIds,
            destination: {
              libraryId: libraryId || null,
              rootId,
            },
            // The mode chooses which plan gets built, so it is part of the
            // request, not a flag applied afterwards (FR-050, FR-051).
            mode,
          },
        },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (!active) {
          return;
        }
        if (error) {
          setPreview(null);
          setPreviewError(
            userFacingGraphQlErrorMessage(error, t("move.previewFailed"), t),
          );
          return;
        }
        const next = data?.locationOperationPreview as
          LocationOperationPreview | undefined;
        if (!next) {
          setPreview(null);
          setPreviewError(t("move.previewFailed"));
          return;
        }
        previewedTitleIds.current = requestedTitleIds;
        setPreview(next);
        clearPlanChanged();
      })
      .catch((error: unknown) => {
        if (!active) {
          return;
        }
        setPreview(null);
        setPreviewError(
          userFacingGraphQlErrorMessage(error, t("move.previewFailed"), t),
        );
      })
      .finally(() => {
        if (active) {
          setPreviewLoading(false);
        }
      });
    return () => {
      active = false;
    };
    // `selectionKey` stands in for `selection`: the identity changes on every
    // render, the contents do not.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [
    client,
    libraryId,
    mode,
    open,
    previewNonce,
    rootId,
    selectionKey,
    step,
    t,
  ]);

  // Only the classes this selection actually falls into; an empty class is
  // omitted, not shown as an empty box.
  const groups = React.useMemo(
    () => populatedClassificationGroups(preview?.classification),
    [preview],
  );
  const classifiedById = React.useMemo(
    () =>
      new Map(
        groups.flatMap((group) =>
          group.titles.map((entry) => [entry.titleId, entry] as const),
        ),
      ),
    [groups],
  );
  const conversion = React.useMemo(
    () => facetConversionSummary(preview?.classification),
    [preview],
  );
  // The titles the classification refuses, which the user must deselect before
  // the plan can start (FR-086).
  const blocked = React.useMemo(() => blockingTitleRows(preview), [preview]);
  const planKindCounts = React.useMemo(
    () => orderedPlanKindCounts(preview?.counts),
    [preview],
  );
  const sections = React.useMemo(
    () => orderedPlanSections(preview?.sections ?? []),
    [preview],
  );
  // FR-071: the plan carries one summary per merging title, so a merging row
  // can state exactly what the engine would do rather than a generic warning.
  const mergesByTitle = React.useMemo(
    () => mergePreviewsBySourceTitle(preview),
    [preview],
  );
  // FR-012's "current library/root/folder" rides on the classification payload
  // itself, so a no-op or catalog-only title states its placement too. These
  // plan-item folders are the fallback for the moving titles, whose calculated
  // destination folder only the plan knows.
  const foldersByTitle = React.useMemo(() => {
    const folders = new Map<
      string,
      { source: string | null; destination: string | null }
    >();
    for (const section of preview?.sections ?? []) {
      for (const item of section.items) {
        if (!item.titleId) {
          continue;
        }
        const existing = folders.get(item.titleId);
        folders.set(item.titleId, {
          source: existing?.source ?? item.sourcePath,
          destination: existing?.destination ?? item.destinationPath,
        });
      }
    }
    for (const folder of preview?.folders ?? [])
      folders.set(folder.titleId, folder);
    return folders;
  }, [preview]);

  const filesByTitle = React.useMemo(() => {
    const stats = new Map<string, { files: number; bytes: number }>();
    for (const section of preview?.sections ?? []) {
      if (section.kind !== "MOVE" && section.kind !== "RENAME") {
        continue;
      }
      for (const item of section.items) {
        if (!item.titleId) {
          continue;
        }
        const current = stats.get(item.titleId) ?? { files: 0, bytes: 0 };
        stats.set(item.titleId, {
          files: current.files + 1,
          bytes: current.bytes + toCount(item.sizeBytes),
        });
      }
    }
    return stats;
  }, [preview]);

  const deselect = React.useCallback((titleId: string) => {
    setDeselected((current) => {
      const next = new Set(current);
      next.add(titleId);
      return next;
    });
  }, []);

  const restoreSelection = React.useCallback(() => {
    setDeselected(new Set());
  }, []);

  const canStart =
    previewCanStart(preview) &&
    !previewLoading &&
    !starting &&
    typedConfirmationSatisfied(preview?.confirmation, typedConfirmation);

  const handleStart = React.useCallback(async () => {
    if (!preview || !rootId) {
      return;
    }
    await start({
      titleIds: previewedTitleIds.current,
      destination: { libraryId: libraryId || null, rootId },
      // Read off the preview, not off the control: a confirmation states the
      // mode the plan in hand was built from, so a mode the user changed after
      // previewing meets the fingerprint refusal rather than starting the
      // other workflow.
      mode: startModeInput(preview),
      planFingerprint: preview.planFingerprint,
      typedConfirmation:
        preview.confirmation.requirement === "TYPED" ? typedConfirmation : null,
    });
  }, [libraryId, preview, rootId, start, typedConfirmation]);

  const rePreview = React.useCallback(() => {
    clearPlanChanged();
    refreshPreview();
  }, [clearPlanChanged, refreshPreview]);

  const destinationDisabledReasonKey = React.useMemo(
    () => destinationLibraryDisabledReasonKey(sourceLibraryIds),
    [sourceLibraryIds],
  );
  // A selection spanning several libraries has no single library to stay
  // inside, so "another root" is not a move it can express (FR-017).
  const mixedSourceLibraries = sourceLibraryIds.length > 1;
  // A library with no other root has nowhere to move the selection inside
  // itself; the kind step says so up front instead of leading to an empty
  // picker one click later.
  const noOtherRoots = !mixedSourceLibraries && sameLibraryRoots.length === 0;
  const rootKindUnavailable = mixedSourceLibraries || noOtherRoots;

  const chooseKind = React.useCallback(
    (value: MoveDestinationKind) => {
      setKind(value);
      // Staying inside the library pins the destination library to the source;
      // leaving it starts from no library at all, so the picker is a choice.
      setLibraryId(value === "root" ? (soleSourceLibraryId ?? "") : "");
      setRootId("");
    },
    [soleSourceLibraryId],
  );

  const goNext = React.useCallback(() => {
    setStep((current) => nextMoveStep(current));
  }, []);

  const chooseKindAndAdvance = (value: MoveDestinationKind) => {
    chooseKind(value);
    goNext();
  };

  const [manualPage, setManualPage] = React.useState(0);
  const [manualMappingChanged, setManualMappingChanged] = React.useState(false);
  React.useEffect(() => {
    if (open && step === "manual" && planChanged) {
      setManualMappingChanged(true);
      setPreview(null);
      clearPlanChanged();
      refreshPreview();
    }
  }, [open, step, planChanged, clearPlanChanged, refreshPreview]);
  const chooseMethod = (selected: RequestableMoveMode) => {
    chosenMethod.current = selected;
    setPreview(null);
    setPreviewError(null);
    setManualPage(0);
    setManualMappingChanged(false);
    setStep(selected === "USER_MOVED_FILES" ? "manual" : "plan");
  };

  const goBack = React.useCallback(() => {
    setStep((current) => {
      const previous = previousMoveStep(current);
      if (previous === "kind") {
        // Going back past the destination step discards the destination; the
        // kind itself stays selected, because that is the step's own control.
        // The library follows the kind the way `chooseKind` set it, so a
        // transfer never comes back with the source library silently pinned.
        setLibraryId(kind === "root" ? (soleSourceLibraryId ?? "") : "");
        setRootId("");
      }
      return previous;
    });
  }, [kind, soleSourceLibraryId]);

  const canAdvance = moveWizardCanAdvance(step, { kind, libraryId, rootId });
  // The destination step's root list: the source library's other roots for a
  // same-library move, the chosen library's roots for a transfer.
  const wizardRoots = kind === "root" ? sameLibraryRoots : destinationRoots;

  // What each destination picker actually offers. The defaults below read from
  // these, so a default can never be a value its own list lacks.
  const libraryOptions =
    step === "destination" && kind === "library" ? otherLibraries : libraries;
  const rootOptions = step === "destination" ? wizardRoots : destinationRoots;
  const pickingDestination = open && step === "destination";

  // The pickers open on a usable destination instead of a placeholder: the
  // first library on offer, then that library's first root. This settles
  // whenever the options change rather than only at open, because `libraries`
  // can arrive after the dialog is already up, and because changing the
  // library clears the root to be refilled from the new library.
  React.useEffect(() => {
    if (!pickingDestination) {
      return;
    }
    setLibraryId((current) => settledDestinationPick(libraryOptions, current));
  }, [libraryOptions, pickingDestination]);

  React.useEffect(() => {
    if (!pickingDestination) {
      return;
    }
    setRootId((current) => settledDestinationPick(rootOptions, current));
  }, [pickingDestination, rootOptions]);

  // Naming the destination library is what makes a cross-library transfer
  // readable: every row otherwise states only paths (FR-016, US6).
  const libraryName = React.useCallback(
    (candidateLibraryId: string) =>
      libraryById.get(candidateLibraryId)?.name ?? null,
    [libraryById],
  );
  const titleName = React.useCallback(
    (titleId: string) => titleById.get(titleId)?.name ?? null,
    [titleById],
  );
  const crossLibrary = isCrossLibraryDestination(libraryId, sourceLibraryIds);

  const totalFiles = toCount(preview?.counts.filesTotal);
  const totalBytes = toCount(preview?.counts.bytesTotal);
  const freeSpace = preview?.freeSpace ?? null;
  // The free-space block appears only when it has a figure or a caveat to
  // state: a same-volume rename that probed fine has nothing to say, and a
  // plan that moves no files has no space to need.
  const freeSpaceNote =
    freeSpace &&
    totalFiles > 0 &&
    (!freeSpace.sameVolumeMove ||
      freeSpace.sufficient === false ||
      !freeSpace.probed ||
      freeSpace.recycleOnOtherVolume)
      ? freeSpace
      : null;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        id="move-titles-dialog"
        className="sm:max-w-4xl"
        aria-describedby={undefined}
      >
        <DialogHeader>
          <DialogTitle className="flex flex-wrap items-center gap-2">
            {t("move.dialogTitle")}
            <Badge id="move-titles-beta" tone="warning" className="text-[11px]">
              {t("settings.pluginBeta")}
            </Badge>
          </DialogTitle>
        </DialogHeader>

        {startedOperationId ? (
          <LocationOperationStartedPanel
            idPrefix="move-titles"
            heading={t("move.startedHeading")}
          />
        ) : librariesPending ? (
          <div
            id="move-titles-libraries-pending"
            className="flex min-h-48 flex-col items-center justify-center gap-4"
          >
            {loaded.error ? (
              <>
                <LocationOperationErrorNotice
                  id="move-titles-libraries-error"
                  message={userFacingGraphQlErrorMessage(
                    loaded.error,
                    t("status.failedToLoad"),
                    t,
                  )}
                />
                <Button variant="outline" onClick={loaded.reload}>
                  {t("label.retry")}
                </Button>
              </>
            ) : (
              <LoadingMark size="full" className="h-9 w-9 text-primary" />
            )}
          </div>
        ) : step === "kind" ? (
          <div className="grid grid-cols-1 min-h-48 content-center gap-3 sm:grid-cols-2">
            <Button
              variant="outline"
              className="h-auto flex-col gap-3 whitespace-normal p-6 text-base has-[>svg]:px-6"
              id="move-titles-kind-root"
              disabled={rootKindUnavailable}
              onClick={() => chooseKindAndAdvance("root")}
            >
              <HardDrive
                aria-hidden="true"
                className="size-10 text-[var(--scry-muted2)]"
              />
              {t("move.kindRootHeading")}
              {mixedSourceLibraries ? (
                <span
                  id="move-titles-mixed-libraries"
                  className="text-xs text-[var(--scry-warning-text)]"
                >
                  {t("move.destinationMixedSourceLibraries")}
                </span>
              ) : noOtherRoots ? (
                <span
                  id="move-titles-no-other-roots"
                  className="text-xs text-[var(--scry-warning-text)]"
                >
                  {t("move.noOtherRoots")}
                </span>
              ) : null}
            </Button>
            <Button
              variant="outline"
              className="h-auto flex-col gap-3 whitespace-normal p-6 text-base has-[>svg]:px-6"
              id="move-titles-kind-library"
              disabled={otherLibraries.length === 0}
              onClick={() => chooseKindAndAdvance("library")}
            >
              <Library
                aria-hidden="true"
                className="size-10 text-[var(--scry-muted2)]"
              />
              {t("move.kindLibraryHeading")}
              {otherLibraries.length === 0 ? (
                <span
                  id="move-titles-no-other-libraries"
                  className="text-xs text-[var(--scry-warning-text)]"
                >
                  {t("move.noOtherLibraries")}
                </span>
              ) : null}
            </Button>
          </div>
        ) : step === "destination" ? (
          /* Step 2: where. Same-library moves pick a root the selection is not
             already on; cross-library moves pick the library first, because the
             roots on offer belong to it. */
          <div className="space-y-3">
            {kind === "library" ? (
              <div className="min-w-0">
                <label
                  className="mb-1 block text-xs font-medium text-muted-foreground"
                  htmlFor="move-titles-destination-library"
                >
                  {t("move.destinationLibrary")}
                </label>
                <Select
                  value={libraryId}
                  onValueChange={(value) => {
                    setLibraryId(value);
                    setRootId("");
                  }}
                >
                  <SelectTrigger
                    id="move-titles-destination-library"
                    className="h-9 w-full"
                  >
                    <SelectValue placeholder={t("move.destinationLibrary")} />
                  </SelectTrigger>
                  <SelectContent>
                    {otherLibraries.map((library) => (
                      <SelectItem
                        key={library.id}
                        id={selectorId(
                          "move-titles-destination-library-option",
                          library.name,
                        )}
                        value={library.id}
                        disabled={destinationDisabledReasonKey !== null}
                      >
                        {destinationDisabledReasonKey === null
                          ? library.name
                          : `${library.name} — ${t(destinationDisabledReasonKey)}`}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
                {mixedSourceLibraries ? (
                  <p
                    id="move-titles-mixed-libraries"
                    className="mt-1 text-xs text-[var(--scry-warning-text)]"
                  >
                    {t("move.destinationMixedSourceLibraries")}
                  </p>
                ) : null}
                {crossLibrary ? (
                  <p
                    id="move-titles-cross-library-notice"
                    className="mt-1 text-xs text-muted-foreground"
                  >
                    {t("move.destinationCrossLibraryNotice", {
                      library: libraryName(libraryId) ?? libraryId,
                    })}
                  </p>
                ) : null}
              </div>
            ) : null}

            <div className="min-w-0">
              <label
                className="mb-1 block text-xs font-medium text-muted-foreground"
                htmlFor="move-titles-destination-root"
              >
                {t("move.destinationRoot")}
              </label>
              <Select
                value={rootId}
                onValueChange={setRootId}
                disabled={wizardRoots.length === 0}
              >
                <SelectTrigger
                  id="move-titles-destination-root"
                  className="h-9 w-full font-[family-name:var(--font-code)] text-sm"
                >
                  <SelectValue
                    placeholder={t("move.destinationRootPlaceholder")}
                  />
                </SelectTrigger>
                <SelectContent>
                  {wizardRoots.map((root) => (
                    <SelectItem
                      key={root.id}
                      id={selectorId(
                        "move-titles-destination-root-option",
                        root.path,
                      )}
                      value={root.id}
                    >
                      {root.path}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
              {/* The honest answer when the library has nowhere else to put the
                  selection, rather than an empty picker that does nothing. */}
              {kind === "root" && wizardRoots.length === 0 ? (
                <p
                  id="move-titles-no-other-roots"
                  className="mt-1 text-xs text-[var(--scry-warning-text)]"
                >
                  {t("move.noOtherRoots")}
                </p>
              ) : null}
            </div>
          </div>
        ) : step === "method" ? (
          /* Who does the work, given a face each: Scryer's own mark against a
             person. `has-[>svg]:px-6` restates the padding the button's default
             size tightens as soon as it holds an icon -- without it the manual
             card, whose icon is an svg, would sit narrower than the managed
             one, whose icon is an img. */
          <div className="grid grid-cols-1 min-h-48 content-center gap-3 sm:grid-cols-2">
            <Button
              variant="outline"
              className="h-auto flex-col gap-3 whitespace-normal p-6 text-base has-[>svg]:px-6"
              id="move-titles-method-managed"
              onClick={() => chooseMethod("MOVE_WITH_SCRYER")}
            >
              <img
                src={publicAssetUrl("scryer-icon-192.png")}
                alt=""
                aria-hidden="true"
                className="size-10"
              />
              {t("move.methodManaged")}
            </Button>
            <Button
              variant="outline"
              className="h-auto flex-col gap-3 whitespace-normal p-6 text-base has-[>svg]:px-6"
              id="move-titles-method-manual"
              onClick={() => chooseMethod("USER_MOVED_FILES")}
            >
              <User
                aria-hidden="true"
                className="size-10 text-[var(--scry-muted2)]"
              />
              {t("move.methodManual")}
            </Button>
          </div>
        ) : previewLoading ? (
          <div
            role="status"
            aria-live="polite"
            className="flex min-h-64 flex-col items-center justify-center gap-4"
          >
            <LoadingMark size="full" className="h-9 w-9 text-primary" />
            <p className="text-sm text-muted-foreground">
              {t(
                step === "manual" ? "move.manualLoading" : "move.gatheringInfo",
              )}
            </p>
          </div>
        ) : step === "manual" ? (
          <div
            id="move-titles-manual"
            className="max-h-[65dvh] min-h-64 space-y-4 overflow-y-auto"
          >
            <p className="font-medium">{t("move.manualInstructions")}</p>
            <p className="text-sm text-muted-foreground">
              {t("move.manualStructure")}
            </p>
            {conversion ? <FacetConversionNotice summary={conversion} /> : null}
            <LocationOperationErrorNotice
              id="move-manual-preview-error"
              message={previewError ?? startError}
            />
            {manualMappingChanged && (
              <p
                role="status"
                className="text-sm text-[var(--scry-warning-text)]"
              >
                {t("move.manualMappingChanged")}
              </p>
            )}
            {(previewError || planChanged) && (
              <Button variant="outline" onClick={rePreview}>
                {t("move.retryInstructions")}
              </Button>
            )}
            <Table stacked>
              <TableHeader>
                <TableRow>
                  <TableHead>{t("label.title")}</TableHead>
                  <TableHead>{t("move.manualSource")}</TableHead>
                  <TableHead>{t("move.manualDestination")}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {selection
                  .slice(manualPage * 50, (manualPage + 1) * 50)
                  .map((id) => {
                    const folders = foldersByTitle.get(id);
                    const summary = mergesByTitle.get(id);
                    const entry = classifiedById.get(id);
                    return (
                      <React.Fragment key={id}>
                        <TableRow>
                          <TableCell>{titleName(id) ?? id}</TableCell>
                          <TableCell
                            data-label={t("move.manualSource")}
                            className="break-all"
                          >
                            {folders?.source ?? entry?.sourceFolderPath ?? "—"}
                          </TableCell>
                          <TableCell
                            data-label={t("move.manualDestination")}
                            id={selectorId(
                              "move-titles-manual-destination",
                              id,
                            )}
                            className="break-all"
                          >
                            {folders?.destination ??
                              (entry?.class === "NO_OP"
                                ? entry.sourceFolderPath
                                : null) ??
                              "—"}
                          </TableCell>
                        </TableRow>
                        {summary && entry && (
                          <TableRow>
                            <TableCell colSpan={3}>
                              <MergeNote
                                summary={mergeSummaryPresentation(
                                  entry,
                                  summary,
                                  { resolveTitleName: titleName },
                                )}
                                t={t}
                              />
                            </TableCell>
                          </TableRow>
                        )}
                      </React.Fragment>
                    );
                  })}
              </TableBody>
            </Table>
            {selection.length > 50 && (
              <div className="flex items-center justify-between text-sm">
                <Button
                  variant="outline"
                  disabled={manualPage === 0}
                  onClick={() => setManualPage((page) => page - 1)}
                >
                  {t("move.transferPrevious")}
                </Button>
                <span>
                  {manualPage * 50 + 1}–
                  {Math.min((manualPage + 1) * 50, selection.length)} /{" "}
                  {selection.length}
                </span>
                <Button
                  variant="outline"
                  disabled={(manualPage + 1) * 50 >= selection.length}
                  onClick={() => setManualPage((page) => page + 1)}
                >
                  {t("move.transferNext")}
                </Button>
              </div>
            )}
            {preview?.warnings.map((warning) => (
              <p
                key={warning}
                className="text-sm text-[var(--scry-warning-text)]"
              >
                {warning}
              </p>
            ))}
            {blocked.map((row) => (
              <p
                key={row.titleId}
                className="text-sm text-[var(--scry-danger-text)]"
              >
                {row.reason}
              </p>
            ))}
          </div>
        ) : (
          <div className="max-h-[65dvh] min-h-64 space-y-4 overflow-y-auto pr-1">
            <div className="flex items-start justify-between gap-4 rounded-lg border border-border p-3">
              <div className="min-w-0 text-sm">
                <p className="font-medium">
                  {libraryName(libraryId) ?? libraryId}
                </p>
                <p className="break-all text-muted-foreground">
                  {rootPathById.get(rootId) ?? rootId}
                </p>
              </div>
              <Button
                variant="outline"
                size="sm"
                disabled={starting}
                onClick={() => {
                  setPreview(null);
                  setKind(
                    libraryId === soleSourceLibraryId ? "root" : "library",
                  );
                  setStep("destination");
                }}
              >
                {t("move.changeDestination")}
              </Button>
            </div>

            {preview && !offersModeSelection(preview) ? (
              <p
                id="move-titles-catalog-only"
                className="rounded-lg border border-border bg-muted/20 px-3 py-3 text-sm text-muted-foreground"
              >
                {t("move.catalogOnlyFastPath")}
              </p>
            ) : null}

            {!rootId ? (
              <p className="rounded-lg border border-border px-3 py-6 text-sm text-muted-foreground">
                {t("move.selectDestinationPrompt")}
              </p>
            ) : null}

            {previewLoading ? (
              <p className="flex items-center gap-2 text-sm text-muted-foreground">
                <LoadingMark className="h-4 w-4" />
                {t("move.previewLoading")}
              </p>
            ) : null}

            <LocationOperationErrorNotice
              id="move-titles-preview-error"
              message={previewError}
            />

            {planChanged ? (
              <div
                id="move-titles-plan-changed"
                className="flex items-start justify-between gap-3 rounded-lg border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] px-3 py-3 text-sm text-[var(--scry-warning-text)]"
              >
                <span>{t("move.planChanged")}</span>
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  onClick={rePreview}
                >
                  {t("move.rePreview")}
                </Button>
              </div>
            ) : null}

            {preview ? (
              <>
                <dl className="grid grid-cols-1 gap-2 rounded-lg border border-border bg-muted/20 px-3 py-3 text-sm sm:grid-cols-3">
                  <SummaryCell
                    label={t("move.summaryTitles")}
                    value={String(toCount(preview.counts.titlesTotal))}
                  />
                  {totalFiles > 0 ? (
                    <>
                      <SummaryCell
                        label={t("move.summaryFiles")}
                        value={String(totalFiles)}
                      />
                      <SummaryCell
                        label={t("move.summarySize")}
                        value={formatByteCount(totalBytes)}
                      />
                    </>
                  ) : null}
                </dl>

                {conversion ? (
                  <FacetConversionNotice summary={conversion} />
                ) : null}

                {planKindCounts.length > 0 ? (
                  <div className="flex flex-wrap gap-2">
                    {planKindCounts.map((entry) => (
                      <Badge key={entry.kind} tone="outline">
                        {t(planKindLabelKey(entry.kind))} · {entry.count}
                      </Badge>
                    ))}
                  </div>
                ) : null}

                {blocked.length > 0 ? (
                  <div
                    id="move-titles-blocked"
                    className="space-y-2 rounded-lg border border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)] px-3 py-3"
                  >
                    <p className="flex items-center gap-2 text-sm font-medium text-[var(--scry-danger-text)]">
                      <TriangleAlert className="h-4 w-4 shrink-0" />
                      {t("move.blockedHeading", { count: blocked.length })}
                    </p>
                    <p className="text-xs text-[var(--scry-danger-text)]">
                      {t("move.blockedHelp")}
                    </p>
                    <ul className="space-y-1">
                      {blocked.map((row) => (
                        <li
                          key={row.titleId}
                          className="space-y-1 text-sm text-[var(--scry-danger-text)]"
                        >
                          <span className="flex items-center justify-between gap-2">
                            <span className="min-w-0 truncate">
                              {titleById.get(row.titleId)?.name ?? row.titleId}
                              {row.reason ? ` — ${row.reason}` : ""}
                            </span>
                            <Button
                              type="button"
                              variant="outline"
                              size="sm"
                              id={`move-titles-deselect-${row.titleId}`}
                              onClick={() => deselect(row.titleId)}
                              disabled={starting}
                            >
                              <X className="mr-1 h-3.5 w-3.5" />
                              {t("move.deselect")}
                            </Button>
                          </span>
                          {row.entry ? (
                            <BlockedIdentityDetail
                              entry={row.entry}
                              titleName={titleName}
                              t={t}
                            />
                          ) : null}
                        </li>
                      ))}
                    </ul>
                  </div>
                ) : null}

                {deselected.size > 0 ? (
                  <p className="flex items-center justify-between gap-3 rounded-lg border border-border px-3 py-2 text-xs text-muted-foreground">
                    <span>
                      {t("move.deselectedCount", { count: deselected.size })}
                    </span>
                    <Button
                      type="button"
                      variant="outline"
                      size="sm"
                      onClick={restoreSelection}
                      disabled={starting}
                    >
                      {t("move.restoreSelection")}
                    </Button>
                  </p>
                ) : null}

                {/* Only the classes with titles in them; the group counts still
                  sum to the selection, so nothing reads as dropped. */}
                {groups.length > 0 ? (
                  <div className="space-y-2">
                    {groups.map((group) => (
                      <ClassificationGroup
                        key={group.class}
                        groupClass={group.class}
                        count={toCount(group.count)}
                        entries={group.titles}
                        titleName={(titleId) =>
                          titleById.get(titleId)?.name ?? titleId
                        }
                        currentLibraryName={(entry) =>
                          libraryById.get(entry.sourceLibraryId)?.name ??
                          titleById.get(entry.titleId)?.libraryName ??
                          null
                        }
                        placement={(entry) =>
                          classifiedTitlePlacement(entry, {
                            planFolders: foldersByTitle,
                            rootPathById,
                          })
                        }
                        files={filesByTitle}
                        destinationLibraryName={libraryName}
                        mergeSummary={(entry) =>
                          mergeSummaryPresentation(
                            entry,
                            mergesByTitle.get(entry.titleId) ?? null,
                            { resolveTitleName: titleName },
                          )
                        }
                        onDeselect={deselect}
                        deselectDisabled={starting}
                        t={t}
                      />
                    ))}
                  </div>
                ) : null}

                {sections.length > 0 ? (
                  <div className="space-y-2">
                    {sections.map((section) => (
                      <details
                        key={section.kind}
                        className="rounded-lg border border-border bg-muted/10 px-3 py-2"
                      >
                        <summary className="cursor-pointer text-sm text-foreground">
                          {t(planKindLabelKey(section.kind))} ·{" "}
                          {toCount(section.itemsTotal)} ·{" "}
                          {formatByteCount(toCount(section.bytesTotal))}
                          {section.complete
                            ? ""
                            : ` · ${t("move.sampledItems")}`}
                        </summary>
                        <ul className="mt-2 space-y-1">
                          {section.items.map((item, index) => (
                            <PlanItemRow
                              key={`${section.kind}-${index}`}
                              item={item}
                            />
                          ))}
                        </ul>
                      </details>
                    ))}
                  </div>
                ) : null}

                {freeSpaceNote ? (
                  <div className="flex items-start gap-2 rounded-lg border border-border bg-muted/20 px-3 py-3 text-sm">
                    <HardDrive className="mt-0.5 h-4 w-4 shrink-0 text-muted-foreground" />
                    <div className="min-w-0 space-y-0.5">
                      {freeSpaceNote.sameVolumeMove ? null : (
                        <p className="text-foreground">
                          {t("move.freeSpaceRequired", {
                            required: formatByteCount(
                              toCount(
                                freeSpaceNote.destinationTotalRequiredBytes,
                              ),
                            ),
                            available:
                              freeSpaceNote.destinationAvailableBytes === null
                                ? t("move.freeSpaceUnknown")
                                : formatByteCount(
                                    toCount(
                                      freeSpaceNote.destinationAvailableBytes,
                                    ),
                                  ),
                          })}
                        </p>
                      )}
                      {freeSpaceNote.sufficient === false ? (
                        <p className="text-xs text-[var(--scry-danger-text)]">
                          {t("move.freeSpaceInsufficient")}
                        </p>
                      ) : null}
                      {!freeSpaceNote.probed ? (
                        <p className="text-xs text-muted-foreground">
                          {t("move.freeSpaceNotProbed")}
                        </p>
                      ) : null}
                      {freeSpaceNote.recycleOnOtherVolume ? (
                        <p className="text-xs text-muted-foreground">
                          {t("move.freeSpaceRecycleOtherVolume", {
                            required: formatByteCount(
                              toCount(freeSpaceNote.recycleRequiredBytes),
                            ),
                          })}
                        </p>
                      ) : null}
                    </div>
                  </div>
                ) : null}

                {preview.warnings.length > 0 ? (
                  <ul
                    id="move-titles-warnings"
                    className="space-y-1 rounded-lg border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] px-3 py-3 text-sm text-[var(--scry-warning-text)]"
                  >
                    {preview.warnings.map((warning) => (
                      <li key={warning} className="flex items-start gap-2">
                        <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0" />
                        <span>{warning}</span>
                      </li>
                    ))}
                  </ul>
                ) : null}

                {preview.confirmation.requirement === "TYPED" ? (
                  <div className="space-y-1">
                    <label
                      className="block text-xs font-medium text-muted-foreground"
                      htmlFor="move-titles-typed-confirmation"
                    >
                      {preview.confirmation.typedPrompt ??
                        t("move.typedConfirmationPrompt")}
                    </label>
                    <Input
                      id="move-titles-typed-confirmation"
                      value={typedConfirmation}
                      onChange={(event) =>
                        setTypedConfirmation(event.target.value)
                      }
                      placeholder={preview.confirmation.typedPhrase ?? ""}
                      disabled={starting}
                    />
                  </div>
                ) : null}
              </>
            ) : null}

            <LocationOperationErrorNotice
              id="move-titles-start-error"
              message={startError}
            />
          </div>
        )}

        <DialogFooter>
          <LocationDialogDismissButton
            id="move-titles-dismiss"
            label={startedOperationId ? t("label.close") : t("label.cancel")}
            disabled={starting}
            onDismiss={() => onOpenChange(false)}
          />
          {startedOperationId ? (
            <ViewOperationButton
              id="move-titles-view-operation"
              operationId={startedOperationId}
              label={t("move.viewInActivity")}
              onNavigated={() => onOpenChange(false)}
            />
          ) : (
            <>
              {/* Back exists wherever there is a step behind this one: always on
                  the destination step, and on the plan step only when the
                  wizard is what got us there (a bulk edit opened on the plan). */}
              {step === "destination" ||
              step === "plan" ||
              step === "manual" ||
              (step === "method" && throughWizard) ? (
                <Button
                  id="move-titles-back"
                  type="button"
                  variant="outline"
                  onClick={goBack}
                  disabled={starting}
                >
                  {t("move.back")}
                </Button>
              ) : null}
              {step === "plan" || step === "manual" ? (
                <LocationDialogPrimaryButton
                  id="move-titles-confirm"
                  label={t(step === "manual" ? "move.next" : "move.confirm")}
                  busy={starting}
                  disabled={!canStart}
                  onClick={() => void handleStart()}
                />
              ) : step === "destination" ? (
                <Button
                  id="move-titles-next"
                  type="button"
                  variant="primary"
                  onClick={goNext}
                  disabled={!canAdvance}
                >
                  {t("move.next")}
                </Button>
              ) : null}
            </>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function SummaryCell({ label, value }: { label: string; value: string }) {
  return (
    <div className="min-w-0">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="truncate text-foreground">{value}</dd>
    </div>
  );
}

/** That the move changes the titles' media type, and what that does to them. */
function FacetConversionNotice({
  summary,
}: {
  summary: FacetConversionSummary;
}) {
  const t = useTranslate();
  return (
    <div
      id="move-titles-facet-conversion"
      className="space-y-2 rounded-lg border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] px-3 py-3 text-sm text-[var(--scry-warning-text)]"
    >
      <p className="flex items-start gap-2 font-medium">
        <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
        {t("move.facetConversion", {
          from: t(facetBadgeLabelKey(summary.fromFacet)),
          to: t(facetBadgeLabelKey(summary.toFacet)),
        })}
      </p>
      {summary.effects.map(({ headingKey, settings }) => (
        <div key={headingKey}>
          <p>{t(headingKey)}</p>
          <ul className="list-disc pl-5">
            {settings.map(({ setting, labelKey, label }) => (
              <li key={setting}>{labelKey ? t(labelKey) : label}</li>
            ))}
          </ul>
        </div>
      ))}
      {summary.sampled ? (
        <p className="text-xs">{t("move.facetConversionSampled")}</p>
      ) : null}
    </div>
  );
}

/** Plan item reasons the dialog explains in the reader's language. */
const PLAN_ITEM_REASON_KEYS: Record<string, string> = {
  merge_quality_profile_not_on_destination:
    "qualityProfiles.merge.planItemBlocked",
};

function PlanItemRow({ item }: { item: LocationPlanItem }) {
  const t = useTranslate();
  const reasonKey = item.reasonCode
    ? PLAN_ITEM_REASON_KEYS[item.reasonCode]
    : undefined;
  const detail = reasonKey ? t(reasonKey) : item.detail;
  return (
    <li className="min-w-0 text-xs text-muted-foreground">
      <span className="font-[family-name:var(--font-code)] break-all">
        {item.sourcePath ?? "—"}
      </span>
      {item.destinationPath ? (
        <>
          {" → "}
          <span className="font-[family-name:var(--font-code)] break-all text-foreground">
            {item.destinationPath}
          </span>
        </>
      ) : null}
      {detail ? <span className="block">{detail}</span> : null}
    </li>
  );
}

type ClassificationGroupProps = {
  groupClass: TitleLocationClass;
  count: number;
  entries: LocationClassifiedTitle[];
  titleName: (titleId: string) => string;
  currentLibraryName: (entry: LocationClassifiedTitle) => string | null;
  placement: (entry: LocationClassifiedTitle) => ClassifiedTitlePlacement;
  files: Map<string, { files: number; bytes: number }>;
  destinationLibraryName: (libraryId: string) => string | null;
  mergeSummary: (
    entry: LocationClassifiedTitle,
  ) => MergeSummaryPresentation | null;
  onDeselect: (titleId: string) => void;
  deselectDisabled: boolean;
  t: (key: string, values?: Record<string, string | number>) => string;
};

/** Titles a classification group renders before asking to show more. */
const CLASSIFICATION_GROUP_WINDOW = 100;

function ClassificationGroup({
  groupClass,
  count,
  entries,
  titleName,
  currentLibraryName,
  placement,
  files,
  destinationLibraryName,
  mergeSummary,
  onDeselect,
  deselectDisabled,
  t,
}: ClassificationGroupProps) {
  const blocking = classBlocksStart(groupClass);
  // A bulk selection can hold thousands of titles in one class. The server
  // sends a sample of a large group (every title needing attention plus some
  // of the rest), and the group renders a bounded window of what it received,
  // growing it on request. The badge and the "showing" line keep the complete
  // count, so a sampled group still says how many titles it holds.
  const [visible, setVisible] = React.useState(CLASSIFICATION_GROUP_WINDOW);
  const shown = entries.slice(0, visible);
  const remaining = count - shown.length;
  const remainingReceived = entries.length - shown.length;
  return (
    <div
      id={`move-titles-group-${groupClass}`}
      data-count={count}
      className={cn(
        "rounded-lg border px-3 py-2",
        blocking && count > 0
          ? "border-[var(--scry-danger-border)] bg-[var(--scry-danger-bg)]"
          : "border-border bg-muted/10",
      )}
    >
      <p className="flex items-center justify-between gap-2 text-sm font-medium text-foreground">
        <span>{t(classificationLabelKey(groupClass))}</span>
        <Badge tone={blocking ? "negative" : "info"}>{count}</Badge>
      </p>
      <ul className="mt-1 space-y-1">
        {shown.map((entry) => {
          const stats = files.get(entry.titleId);
          const where = placement(entry);
          return (
            <li key={entry.titleId} className="min-w-0 text-xs">
              <span className="flex items-center justify-between gap-2">
                <span className="min-w-0 truncate text-foreground">
                  {titleName(entry.titleId)}
                </span>
                {blocking ? (
                  <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() => onDeselect(entry.titleId)}
                    disabled={deselectDisabled}
                  >
                    {t("move.deselect")}
                  </Button>
                ) : null}
              </span>
              <span className="block text-muted-foreground">
                {currentLibraryName(entry) ?? "—"}
                {" · "}
                <span className="font-[family-name:var(--font-code)] break-all">
                  {where.source ?? "—"}
                </span>
                <ArrowRight
                  aria-hidden="true"
                  className="mx-1 inline h-3 w-3 align-[-1px]"
                />
                <span className="font-[family-name:var(--font-code)] break-all text-foreground">
                  {where.destination ?? "—"}
                </span>
              </span>
              {stats ? (
                <span className="block text-muted-foreground">
                  {t("move.titleFileSummary", {
                    files: stats.files,
                    size: formatByteCount(stats.bytes),
                  })}
                </span>
              ) : null}
              <TransferNote
                entry={entry}
                destinationLibraryName={destinationLibraryName}
                t={t}
              />
              <MergeNote summary={mergeSummary(entry)} t={t} />
              <SameNameWarning
                entry={entry}
                destinationLibraryName={destinationLibraryName}
                t={t}
              />
              {entry.reason ? (
                <span className="block text-muted-foreground">
                  {entry.reason}
                </span>
              ) : null}
            </li>
          );
        })}
      </ul>
      {remaining > 0 ? (
        <p className="mt-2 flex items-center justify-between gap-2 text-xs text-muted-foreground">
          <span>
            {t("move.groupShowing", {
              shown: shown.length,
              total: count,
            })}
          </span>
          {remainingReceived > 0 ? (
            <Button
              id={selectorId("move-titles-group-show-more", groupClass)}
              type="button"
              variant="outline"
              size="sm"
              onClick={() =>
                setVisible((current) => current + CLASSIFICATION_GROUP_WINDOW)
              }
            >
              {t("move.groupShowMore", {
                count: Math.min(remainingReceived, CLASSIFICATION_GROUP_WINDOW),
              })}
            </Button>
          ) : null}
        </p>
      ) : null}
    </div>
  );
}

/**
 * FR-016: a title crossing libraries says so in words, naming the library it
 * lands in. The paths above it change root; only this line changes library.
 */
function TransferNote({
  entry,
  destinationLibraryName,
  t,
}: {
  entry: LocationClassifiedTitle;
  destinationLibraryName: (libraryId: string) => string | null;
  t: (key: string, values?: Record<string, string | number>) => string;
}) {
  const statement = transferStatement(entry, destinationLibraryName);
  if (!statement) {
    return null;
  }
  return (
    <span
      id={`move-titles-transfer-note-${entry.titleId}`}
      className="block text-foreground"
    >
      {t("move.transferIntoLibrary", {
        library:
          statement.destinationLibraryName ?? statement.destinationLibraryId,
      })}
    </span>
  );
}

/**
 * FR-055 never merges by name. When the destination already holds a title with
 * the same name but no shared identity, the transfer still happens — and the
 * user has to see, before confirming, that they are about to end up with two
 * same-named titles rather than one merged one.
 */
function SameNameWarning({
  entry,
  destinationLibraryName,
  t,
}: {
  entry: LocationClassifiedTitle;
  destinationLibraryName: (libraryId: string) => string | null;
  t: (key: string, values?: Record<string, string | number>) => string;
}) {
  if (!isSameNameWarning(entry)) {
    return null;
  }
  const sameNamed = sameNamedDestinationTitle(entry);
  const library =
    destinationLibraryName(entry.destinationLibraryId) ??
    entry.destinationLibraryId;
  return (
    <span
      id={`move-titles-same-name-warning-${entry.titleId}`}
      className="flex items-start gap-1 text-[var(--scry-warning-text)]"
    >
      <TriangleAlert aria-hidden="true" className="mt-0.5 h-3 w-3 shrink-0" />
      <span>
        {t("move.sameNameWarning", {
          library,
          title: sameNamed?.name ?? sameNamed?.titleId ?? "",
        })}
      </span>
    </span>
  );
}

/**
 * FR-071: a merging row says, in words, that the two titles become one.
 *
 * This is the destructive-adjacent case in the whole workflow — the moving
 * title's identity is absorbed and the destination's settings win — so the
 * statement is always visible, and everything the engine would actually do
 * (what the surviving title takes over, every role change, and how much retires
 * with the merging title) sits one disclosure below it.
 */
function MergeNote({
  summary,
  t,
}: {
  summary: MergeSummaryPresentation | null;
  t: (key: string, values?: Record<string, string | number>) => string;
}) {
  if (!summary) {
    return null;
  }
  const titleId = summary.statement.sourceTitleId;
  const destination =
    summary.statement.destinationTitleName ??
    summary.statement.destinationTitleId;
  return (
    <div className="space-y-1">
      <p
        id={`move-titles-merge-statement-${titleId}`}
        className="flex items-start gap-1 text-[var(--scry-warning-text)]"
      >
        <Merge aria-hidden="true" className="mt-0.5 h-3 w-3 shrink-0" />
        <span>{t("move.mergeStatement", { title: destination })}</span>
      </p>

      {summary.blocked ? (
        <div
          id={`move-titles-merge-blocked-${titleId}`}
          className="space-y-0.5 text-[var(--scry-danger-text)]"
        >
          <p>{t("move.mergeBlockedHeading")}</p>
          {summary.blockedRecords.map((record) => (
            <p key={`${record.table}-${record.sourceId}`} className="ml-3">
              {record.detail}
            </p>
          ))}
        </div>
      ) : null}

      {summary.qualityProfileBlocks.length > 0 ? (
        <div
          id={`move-titles-merge-quality-profile-blocks-${titleId}`}
          className="space-y-0.5 text-[var(--scry-danger-text)]"
        >
          <p>{t("qualityProfiles.merge.blockedHeading")}</p>
          {summary.qualityProfileBlocks.map((block) => (
            <p
              key={block.fileId}
              className="ml-3 break-all font-[family-name:var(--font-code)]"
            >
              {block.fileName ?? t("qualityProfiles.merge.unnamedFile")}
            </p>
          ))}
        </div>
      ) : null}

      {summary.empty ? (
        <p
          id={`move-titles-merge-empty-${titleId}`}
          className="text-muted-foreground"
        >
          {t("move.mergeNoDetails")}
        </p>
      ) : (
        <details
          id={`move-titles-merge-summary-${titleId}`}
          className="rounded-lg border border-border bg-muted/10 px-2 py-1"
        >
          <summary className="cursor-pointer text-foreground">
            {t("move.mergeSummaryHeading")}
          </summary>
          <div className="mt-1 space-y-1.5">
            <p id={`move-titles-merge-carried-${titleId}`}>
              {t("move.mergeCarried", {
                files: summary.mediaFilesRepointed,
                history: summary.historyRowsCarried,
              })}
            </p>

            {/* FR-070: every role change is named, and a demotion says so.
                The reason is said once per group; the files are listed under
                it by episode and name, the way a person would read them. */}
            {summary.roleChangeGroups.length > 0 ? (
              <div
                id={`move-titles-merge-role-changes-${titleId}`}
                className="space-y-1"
              >
                <p className="text-foreground">
                  {summary.demotionCount > 0
                    ? t("move.mergeRoleChangesHeading", {
                        demotions: summary.demotionCount,
                      })
                    : t("move.mergeRoleChangesHeadingPlain")}
                </p>
                {summary.roleChangeGroups.map((group) => (
                  <div
                    key={`${group.reason}-${group.titleSlot ? "title" : "episode"}`}
                    className={
                      group.demotion
                        ? "text-[var(--scry-warning-text)]"
                        : undefined
                    }
                  >
                    <p>{t(mergeRoleGroupKey(group), { title: destination })}</p>
                    <ul className="ml-4 list-disc text-muted-foreground">
                      {group.lines.map((change) => (
                        <li
                          key={change.fileId}
                          id={`move-titles-merge-role-change-${titleId}-${change.fileId}`}
                        >
                          {change.episodeLabel ? (
                            <span className="text-foreground">
                              {change.episodeLabel}
                              {" · "}
                            </span>
                          ) : null}
                          {change.fileName ??
                            t("move.mergeRoleUnnamedFile", {
                              id: change.fileId,
                            })}
                        </li>
                      ))}
                    </ul>
                  </div>
                ))}
              </div>
            ) : null}

            {/* FR-064: everything else on the merging title goes with it. */}
            {summary.sourceRecordsDropped > 0 ? (
              <p
                id={`move-titles-merge-dropped-${titleId}`}
                className="text-[var(--scry-warning-text)]"
              >
                {t("move.mergeDropped", {
                  count: summary.sourceRecordsDropped,
                })}
              </p>
            ) : null}
          </div>
        </details>
      )}
    </div>
  );
}

/**
 * The one identity outcome that still stops a transfer from starting: several
 * destination titles share this title's identity and Scryer will not guess.
 *
 * The candidates are named here with the identities they share, which is what
 * makes them tellable apart — but there is no input for picking one yet, so the
 * row's only affordance stays the Deselect the blocked list already offers and
 * the prose says to resolve the identity in the destination library first.
 */
function BlockedIdentityDetail({
  entry,
  titleName,
  t,
}: {
  entry: LocationClassifiedTitle;
  titleName: (titleId: string) => string | null;
  t: (key: string, values?: Record<string, string | number>) => string;
}) {
  if (!isAmbiguousDestinationBlock(entry)) {
    return null;
  }
  const candidates = ambiguousCandidates(entry, titleName);
  return (
    <div
      id={`move-titles-ambiguous-${entry.titleId}`}
      className="space-y-1 text-xs text-[var(--scry-danger-text)]"
    >
      <p>{t("move.ambiguousDestinationHelp")}</p>
      {candidates.length === 0 ? null : (
        <ul className="ml-4 list-disc space-y-0.5">
          {candidates.map((candidate) => (
            <li
              key={candidate.titleId}
              id={`move-titles-ambiguous-candidate-${entry.titleId}-${candidate.titleId}`}
            >
              {candidate.name ? (
                <>
                  <span>{candidate.name}</span>{" "}
                  <span className="font-[family-name:var(--font-code)] break-all opacity-80">
                    {candidate.titleId}
                  </span>
                </>
              ) : (
                <span className="font-[family-name:var(--font-code)] break-all">
                  {candidate.titleId}
                </span>
              )}
              {candidate.sharedIdentities.length > 0 ? (
                <span
                  id={`move-titles-ambiguous-shared-${entry.titleId}-${candidate.titleId}`}
                  className="block font-[family-name:var(--font-code)] break-all opacity-80"
                >
                  {t("move.ambiguousCandidateShared", {
                    identities: candidate.sharedIdentities.join(", "),
                  })}
                </span>
              ) : null}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
