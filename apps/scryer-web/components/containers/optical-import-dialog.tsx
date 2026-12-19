import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  useOpticalDiscMenu,
  useOpticalPreviews,
} from "@/components/containers/optical-disc-menu";
import { DiscMenuPanel } from "@/components/views/optical/disc-menu-panel";
import { OpticalTitlePreviews } from "@/components/views/optical/optical-title-previews";
import {
  OpticalFilmTitleList,
  OpticalReadBanner,
  OpticalTargetSummary,
} from "@/components/views/optical/optical-film-import";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  opticalDiscTitlesQuery,
  opticalImportChangedSubscription,
  opticalImportQuery,
  startOpticalImportMutation,
  type OpticalImport,
} from "@/lib/graphql/optical";
import type {
  ManualDiscFolder,
  ManualDiscSelection,
} from "@/lib/utils/manual-import-video-facts";
import { useRefreshOnChange } from "@/lib/hooks/use-refresh-on-change";
import { discFolderTitleLabel } from "@/lib/utils/disc-review";
import { opticalErrorMessage } from "@/lib/utils/optical-error-message";
import {
  opticalImportAwaitsStart,
  opticalImportCanCancel,
  opticalImportFacts,
  opticalImportPresentation,
  opticalReadProgress,
} from "@/lib/utils/optical-import-status";

type ImportResult = { opticalImport?: OpticalImport | null };
type TitlesResult = { opticalDiscTitles?: ManualDiscFolder | null };
type TargetResult = {
  title?: {
    name: string;
    year: number | null;
    posterUrl: string | null;
  } | null;
};

const targetTitleQuery = `query OpticalImportTarget($id: ID!) {
  title(id: $id) {
    name
    year
    posterUrl
  }
}`;

/** Reads the import again whenever `opticalImportChanged` rings. */
function OpticalImportWatcher({ refresh }: { refresh: () => Promise<void> }) {
  useRefreshOnChange({
    subscription: opticalImportChangedSubscription,
    requestKey: "opticalImportChanged.opticalImport",
    refresh,
  });
  return null;
}

/**
 * One optical import: where its read stands, the library title it is read
 * for, and the disc's titles to choose the film from. With `startForTitleId`
 * the read starts for that title as soon as the disc is inspected.
 */
export function OpticalImportDialog({
  importId,
  startForTitleId = null,
  cancelling,
  onCancel,
  onClose,
}: {
  importId: string | null;
  startForTitleId?: string | null;
  cancelling: boolean;
  onCancel: (row: OpticalImport) => void;
  onClose: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [row, setRow] = useState<OpticalImport | null>(null);
  const [folder, setFolder] = useState<ManualDiscFolder | null>(null);
  const [target, setTarget] = useState<TargetResult["title"]>(null);
  const [selection, setSelection] = useState<ManualDiscSelection | null>(null);

  const load = useCallback(
    async (id: string) => {
      try {
        const { data, error } = await client
          .query<ImportResult>(
            opticalImportQuery,
            { id },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error) throw error;
        setRow(data?.opticalImport ?? null);
      } catch (error) {
        setGlobalStatus(
          opticalErrorMessage(error, t, t("status.failedToLoad")),
          { level: "ERROR" },
        );
      }
    },
    [client, setGlobalStatus, t],
  );

  // Each import is started at most once from here, whatever the outcome.
  const started = useRef(new Set<string>());
  useEffect(() => {
    if (!row || !startForTitleId || !opticalImportAwaitsStart(row)) return;
    if (started.current.has(row.id)) return;
    started.current.add(row.id);
    const id = row.id;
    void client
      .mutation(startOpticalImportMutation, {
        importId: id,
        titleId: startForTitleId,
      })
      .toPromise()
      .then(({ error }) => {
        if (error) {
          setGlobalStatus(
            opticalErrorMessage(error, t, t("status.failedToUpdate")),
            { level: "ERROR" },
          );
        }
        return load(id);
      });
  }, [client, load, row, setGlobalStatus, startForTitleId, t]);

  useEffect(() => {
    if (importId === null) {
      setRow(null);
      setFolder(null);
      setTarget(null);
      setSelection(null);
    }
  }, [importId]);

  // The disc's titles come from its navigation files, which an inspection
  // reads once; the read replaces them once it is ready.
  const titlesKnown =
    row !== null &&
    row.readPhase !== "NAVIGATING" &&
    row.readPhase !== "NAVIGATION_FAILED";
  const titlesImportId = titlesKnown ? row.id : null;
  const titlesFromRead = row?.readPhase === "READY";
  useEffect(() => {
    if (!titlesImportId) return;
    let current = true;
    void client
      .query<TitlesResult>(
        opticalDiscTitlesQuery,
        { importId: titlesImportId },
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (!current) return;
        if (error) {
          setGlobalStatus(
            opticalErrorMessage(error, t, t("status.failedToLoad")),
            { level: "ERROR" },
          );
          return;
        }
        setFolder(data?.opticalDiscTitles ?? null);
      });
    return () => {
      current = false;
    };
  }, [client, titlesImportId, titlesFromRead, setGlobalStatus, t]);

  const titleId = row?.titleId ?? null;
  useEffect(() => {
    if (!titleId) {
      setTarget(null);
      return;
    }
    let current = true;
    void client
      .query<TargetResult>(targetTitleQuery, { id: titleId })
      .toPromise()
      .then(({ data }) => {
        if (current) setTarget(data?.title ?? null);
      });
    return () => {
      current = false;
    };
  }, [client, titleId]);

  const menu = useOpticalDiscMenu(titlesImportId, titlesFromRead);
  const previews = useOpticalPreviews(row?.id ?? null, titlesFromRead);
  const menuTitles = useMemo(
    () =>
      folder
        ? folder.titles.map((title) => ({
            id: title.id,
            label: discFolderTitleLabel(title, folder, t),
          }))
        : [],
    [folder, t],
  );
  const selectedTitles = useMemo(
    () => new Set(selection?.titleId ? [selection.titleId] : []),
    [selection],
  );
  const selectedTitle =
    folder?.titles.find((title) => title.id === selection?.titleId) ?? null;

  const facts = useMemo(() => (row ? opticalImportFacts(row) : null), [row]);
  const presentation = facts ? opticalImportPresentation(facts) : null;
  const progress = facts ? opticalReadProgress(facts) : null;

  return (
    <Dialog
      open={importId !== null}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
    >
      <DialogContent
        id="optical-import-dialog"
        className="sm:max-w-3xl"
        aria-describedby={undefined}
      >
        <DialogHeader>
          <DialogTitle>
            {row?.discLabel ?? t("optical.importView.title")}
          </DialogTitle>
        </DialogHeader>
        {row === null || presentation === null ? (
          <div className="flex items-center gap-2 text-sm text-muted-foreground">
            <LoadingMark className="h-4 w-4" />
            {t("label.loading")}
          </div>
        ) : (
          <div className="space-y-4 text-sm">
            {target ? (
              <OpticalTargetSummary
                id="optical-import-target"
                title={target.name}
                year={target.year}
                posterUrl={target.posterUrl}
                qualityProfile={null}
              />
            ) : null}
            <OpticalReadBanner
              id="optical-import-read"
              presentation={presentation}
              progress={progress}
            />
            {folder ? (
              <OpticalFilmTitleList
                id="optical-import-titles"
                folder={folder}
                value={selection}
                onChange={setSelection}
              />
            ) : null}
            {folder ? (
              <section id="optical-import-menu" className="space-y-2">
                <h3 className="text-xs font-medium text-muted-foreground">
                  {t("optical.menu.heading")}
                </h3>
                <DiscMenuPanel
                  idPrefix="optical-import-menu-panel"
                  menu={menu}
                  titles={menuTitles}
                  selected={selectedTitles}
                  backgroundPath={previews.backgroundPath}
                  onPageShown={previews.requestBackground}
                  onChooseTitle={(titleId) =>
                    setSelection({ titleId, episodeMappings: [] })
                  }
                />
              </section>
            ) : null}
            {selectedTitle && titlesFromRead ? (
              <OpticalTitlePreviews
                id="optical-import-title-previews"
                titleId={selectedTitle.id}
                durationSeconds={selectedTitle.durationSeconds}
                previews={previews}
              />
            ) : null}
          </div>
        )}
        {importId ? (
          <OpticalImportWatcher refresh={() => load(importId)} />
        ) : null}
        <DialogFooter>
          {row && opticalImportCanCancel(row) ? (
            <Button
              id="optical-import-cancel"
              type="button"
              variant="outline"
              disabled={cancelling}
              onClick={() => onCancel(row)}
            >
              {cancelling ? <LoadingMark className="h-3.5 w-3.5" /> : null}
              {t("label.cancel")}
            </Button>
          ) : null}
          <Button id="optical-import-close" type="button" onClick={onClose}>
            {t("label.close")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
