import { Plus, CircleMinus } from "lucide-react";
import { useEffect, useState } from "react";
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
import { Input } from "@/components/ui/input";
import { IconButton } from "@/components/ui/icon-button";
import {
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  SECTION_FOOTER_CLASS,
  SECTION_FRAME_CLASS,
  SECTION_TABLE_ROW_CLASS,
  STATUS_TONE_CLASS,
  SectionTableHead,
  SectionTableHeadRow,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useTranslate } from "@/lib/context/translate-context";
import {
  setTranscodeStorageMappingsMutation,
  transcodeStorageMappingsQuery,
  type TranscodeExecutorKind,
  type TranscodeStorageMapping,
} from "@/lib/graphql/transcoding";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  transcodeErrorMessage,
  transcodeRefusalMappingIndex,
} from "@/lib/utils/transcode-error-message";
import { storageMappingsLoad } from "@/lib/utils/transcode-storage-mappings-load";

/** The most mappings the server keeps for one worker or SSH host. */
const MAX_MAPPINGS = 64;
/** The longest path the server keeps on either side. */
const MAX_PATH_CHARS = 4096;

/** A row being edited; `key` keeps React rows stable as rows are removed. */
type Row = TranscodeStorageMapping & { key: number };

/**
 * One worker's or SSH host's storage mappings: where Scryer's media storage
 * is mounted on that machine, so it reads the source there instead of over
 * the link. The whole list is saved at once.
 */
export function TranscodeStorageMappingsDialog({
  executorKind,
  executorId,
  executorName,
  canManage,
  onClose,
}: {
  executorKind: TranscodeExecutorKind;
  executorId: string;
  executorName: string;
  canManage: boolean;
  onClose: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const [rows, setRows] = useState<Row[] | null>(null);
  const [nextKey, setNextKey] = useState(0);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [errorRow, setErrorRow] = useState<number | null>(null);
  // Set when the stored list could not be read: nothing is editable or
  // saved then, so a save cannot replace the stored list with an empty one.
  const [loadError, setLoadError] = useState<string | null>(null);
  const [loadAttempt, setLoadAttempt] = useState(0);
  const idPrefix = selectorId("settings-transcoding-mappings", executorId);

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      const loaded = storageMappingsLoad(
        await client
          .query<{
            transcodeStorageMappings?: TranscodeStorageMapping[] | null;
          }>(
            transcodeStorageMappingsQuery,
            { executorKind, executorId },
            { requestPolicy: "network-only" },
          )
          .toPromise(),
      );
      if (cancelled) return;
      if (!loaded.ok) {
        setLoadError(
          transcodeErrorMessage(loaded.error, t, t("status.failedToLoad")),
        );
        return;
      }
      setRows(loaded.mappings.map((mapping, key) => ({ ...mapping, key })));
      setNextKey(loaded.mappings.length);
    })();
    return () => {
      cancelled = true;
    };
  }, [client, executorId, executorKind, loadAttempt, t]);

  const retryLoad = () => {
    setLoadError(null);
    setLoadAttempt((attempt) => attempt + 1);
  };

  const editRow = (key: number, change: Partial<TranscodeStorageMapping>) =>
    setRows((current) =>
      current
        ? current.map((row) => (row.key === key ? { ...row, ...change } : row))
        : current,
    );

  const addRow = () => {
    setRows((current) => [
      ...(current ?? []),
      { key: nextKey, scryerPrefix: "", hostPrefix: "" },
    ]);
    setNextKey((key) => key + 1);
  };

  const save = async () => {
    if (!rows) return;
    setBusy(true);
    setError(null);
    setErrorRow(null);
    try {
      const { error: saveError } = await client
        .mutation(setTranscodeStorageMappingsMutation, {
          executorKind,
          executorId,
          mappings: rows.map(({ scryerPrefix, hostPrefix }) => ({
            scryerPrefix,
            hostPrefix,
          })),
        })
        .toPromise();
      if (saveError) throw saveError;
      onClose();
    } catch (failure) {
      setError(transcodeErrorMessage(failure, t, t("status.failedToUpdate")));
      setErrorRow(transcodeRefusalMappingIndex(failure));
    } finally {
      setBusy(false);
    }
  };

  const disabled = !canManage || busy || rows === null;

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open && !busy) onClose();
      }}
    >
      <DialogContent id={idPrefix} className="sm:max-w-[760px]">
        <DialogHeader>
          <DialogTitle>
            {t("transcoding.mappings.title", { name: executorName })}
          </DialogTitle>
          <DialogDescription>
            {t("transcoding.mappings.help")}
          </DialogDescription>
        </DialogHeader>
        <p className="text-xs text-muted-foreground">
          {t("transcoding.mappings.checkHelp")}
        </p>

        {rows === null && loadError ? (
          <div className="space-y-4">
            <div
              id={selectorId(idPrefix, "load-error")}
              role="alert"
              className={cn(
                "flex flex-wrap items-center gap-2 text-sm",
                STATUS_TONE_CLASS.bad,
              )}
            >
              <span className="min-w-0 flex-1">{loadError}</span>
              <Button
                id={selectorId(idPrefix, "retry")}
                type="button"
                variant="outline"
                size="sm"
                onClick={retryLoad}
              >
                {t("label.retry")}
              </Button>
            </div>
            <DialogFooter>
              <Button type="button" variant="ghost" onClick={onClose}>
                {t("label.cancel")}
              </Button>
            </DialogFooter>
          </div>
        ) : rows === null ? (
          <div className="flex items-center gap-2 text-sm text-muted-foreground">
            <LoadingMark className="h-4 w-4" />
            {t("label.loading")}
          </div>
        ) : (
          <form
            className="space-y-4"
            onSubmit={(event) => {
              event.preventDefault();
              void save();
            }}
          >
            <div className={SECTION_FRAME_CLASS}>
              <Table stacked id={selectorId(idPrefix, "table")}>
                <TableHeader>
                  <SectionTableHeadRow>
                    <SectionTableHead>
                      {t("transcoding.mappings.scryerPath")}
                    </SectionTableHead>
                    <SectionTableHead>
                      {t("transcoding.mappings.hostPath")}
                    </SectionTableHead>
                    <SectionTableHead className="w-12" />
                  </SectionTableHeadRow>
                </TableHeader>
                <TableBody>
                  {rows.length === 0 ? (
                    <TableRow className={SECTION_TABLE_ROW_CLASS}>
                      <TableCell
                        id={selectorId(idPrefix, "empty")}
                        colSpan={3}
                        className="text-muted-foreground"
                      >
                        {t("transcoding.mappings.empty")}
                      </TableCell>
                    </TableRow>
                  ) : (
                    rows.map((row, index) => {
                      const rowId = selectorId(
                        idPrefix,
                        "row",
                        String(row.key),
                      );
                      const invalid = errorRow === index;
                      return (
                        <TableRow
                          key={row.key}
                          id={rowId}
                          data-invalid={invalid ? "true" : undefined}
                          className={SECTION_TABLE_ROW_CLASS}
                        >
                          <TableCell
                            stack="wide"
                            data-label={t("transcoding.mappings.scryerPath")}
                            className="align-top"
                          >
                            <Input
                              id={selectorId(rowId, "scryer")}
                              aria-label={t("transcoding.mappings.scryerPath")}
                              aria-invalid={invalid || undefined}
                              value={row.scryerPrefix}
                              maxLength={MAX_PATH_CHARS}
                              placeholder="/media"
                              disabled={disabled}
                              className="font-mono text-xs"
                              onChange={(event) =>
                                editRow(row.key, {
                                  scryerPrefix: event.target.value,
                                })
                              }
                            />
                          </TableCell>
                          <TableCell
                            stack="wide"
                            data-label={t("transcoding.mappings.hostPath")}
                            className="align-top"
                          >
                            <Input
                              id={selectorId(rowId, "host")}
                              aria-label={t("transcoding.mappings.hostPath")}
                              aria-invalid={invalid || undefined}
                              value={row.hostPrefix}
                              maxLength={MAX_PATH_CHARS}
                              placeholder="/mnt/media"
                              disabled={disabled}
                              className="font-mono text-xs"
                              onChange={(event) =>
                                editRow(row.key, {
                                  hostPrefix: event.target.value,
                                })
                              }
                            />
                          </TableCell>
                          <TableCell className="text-right align-top">
                            <IconButton
                              id={selectorId(rowId, "remove")}
                              tone="delete"
                              label={t("transcoding.mappings.removeRow", {
                                row: index + 1,
                              })}
                              disabled={disabled}
                              onClick={() =>
                                setRows((current) =>
                                  current
                                    ? current.filter(
                                        (existing) => existing.key !== row.key,
                                      )
                                    : current,
                                )
                              }
                            >
                              <CircleMinus className="h-4 w-4" />
                            </IconButton>
                          </TableCell>
                        </TableRow>
                      );
                    })
                  )}
                </TableBody>
              </Table>
              <div className={SECTION_FOOTER_CLASS}>
                <Button
                  id={selectorId(idPrefix, "add")}
                  type="button"
                  variant="outline"
                  size="sm"
                  disabled={disabled || rows.length >= MAX_MAPPINGS}
                  onClick={addRow}
                >
                  <Plus className="h-4 w-4" />
                  {t("transcoding.mappings.add")}
                </Button>
              </div>
            </div>

            {error ? (
              <p
                id={selectorId(idPrefix, "error")}
                role="alert"
                className={cn("text-sm", STATUS_TONE_CLASS.bad)}
              >
                {error}
              </p>
            ) : null}

            <DialogFooter>
              <Button
                type="button"
                variant="ghost"
                disabled={busy}
                onClick={onClose}
              >
                {t("label.cancel")}
              </Button>
              <Button
                id={selectorId(idPrefix, "save")}
                type="submit"
                disabled={disabled}
              >
                {t("label.save")}
              </Button>
            </DialogFooter>
          </form>
        )}
      </DialogContent>
    </Dialog>
  );
}
