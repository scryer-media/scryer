import { Check, X } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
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
import { Label } from "@/components/ui/label";
import {
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  SECTION_TABLE_ROW_CLASS,
  SectionTableHead,
  SectionTableHeadRow,
  TranscodeSectionCard,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  approveTranscodeWorkerPairingMutation,
  denyTranscodeWorkerPairingMutation,
  transcodeWorkerPairingsChangedSubscription,
  transcodeWorkerPairingsQuery,
  type ListedTranscodeWorker,
  type TranscodeWorkerPairing,
} from "@/lib/graphql/transcoding";
import { useRefreshAt } from "@/lib/hooks/use-refresh-at";
import {
  usePageVisible,
  useRefreshOnChange,
} from "@/lib/hooks/use-refresh-on-change";
import { selectorId } from "@/lib/utils/dom-ids";
import { focusesFieldOnOpen } from "@/lib/utils/open-focus";
import { transcodeErrorMessage } from "@/lib/utils/transcode-error-message";
import {
  WORKER_NAME_MAX_CHARS,
  groupedPairingCode,
  nextPairingExpiry,
  pairingLabel,
  pairingPlatformName,
  pairingTimeLeft,
  suggestedWorkerName,
} from "@/lib/utils/transcode-worker-pairing";

const PAIRING_COLUMNS = 6;
const CODE_CLASS =
  "whitespace-nowrap font-mono text-2xl font-semibold tabular-nums tracking-wider text-[var(--scry-ink2)]";

/** Counts down on its own, so the rest of the table does not. */
function TimeLeft({ expiresAt }: { expiresAt: string }) {
  const visible = usePageVisible();
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    if (!visible) return;
    const timer = window.setInterval(() => setNow(Date.now()), 1_000);
    return () => window.clearInterval(timer);
  }, [visible]);
  return (
    <span className="tabular-nums">{pairingTimeLeft(expiresAt, now)}</span>
  );
}

/**
 * The workers that asked to connect from their own app. Each shows a code
 * that its app shows too; approving one registers it as a worker.
 */
export function TranscodeWorkerPairings({
  workers,
}: {
  workers: readonly ListedTranscodeWorker[];
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  /** Null until the list was read once. */
  const [pairings, setPairings] = useState<TranscodeWorkerPairing[] | null>(
    null,
  );
  const [loadError, setLoadError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [approving, setApproving] = useState<{
    pairing: TranscodeWorkerPairing;
    name: string;
  } | null>(null);

  const load = useCallback(async () => {
    const { data, error } = await client
      .query<{ transcodeWorkerPairings?: TranscodeWorkerPairing[] }>(
        transcodeWorkerPairingsQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise();
    if (error) {
      setLoadError(
        transcodeErrorMessage(error, t, t("transcoding.pairing.loadFailed")),
      );
      return;
    }
    setLoadError(null);
    setPairings(data?.transcodeWorkerPairings ?? []);
  }, [client, t]);

  const refresh = useRefreshOnChange({
    subscription: transcodeWorkerPairingsChangedSubscription,
    requestKey: "transcodeWorkerPairingsChanged.waiting",
    refresh: load,
  });

  // A worker stops waiting without anything ringing.
  useRefreshAt(nextPairingExpiry(pairings ?? []), refresh);

  /** Null when it was refused, and the refusal is on screen. */
  const decide = async <Data,>(
    mutation: string,
    variables: Record<string, string>,
  ): Promise<Data | null> => {
    setBusy(true);
    try {
      const { data, error } = await client
        .mutation<Data>(mutation, variables)
        .toPromise();
      if (error) throw error;
      return data ?? null;
    } catch (error) {
      setGlobalStatus(
        transcodeErrorMessage(error, t, t("status.failedToUpdate")),
        { level: "ERROR" },
      );
      return null;
    } finally {
      setBusy(false);
    }
  };

  const approve = async () => {
    if (!approving) return;
    const data = await decide<{
      approveTranscodeWorkerPairing: { id: string; name: string };
    }>(approveTranscodeWorkerPairingMutation, {
      id: approving.pairing.id,
      name: approving.name.trim(),
    });
    if (!data) return;
    setApproving(null);
    setGlobalStatus(
      t("transcoding.pairing.approved", {
        name: data.approveTranscodeWorkerPairing.name,
      }),
      { level: "SUCCESS" },
    );
  };

  // One that is gone from the list can no longer be approved.
  const approvingGone =
    approving !== null &&
    pairings !== null &&
    !busy &&
    !pairings.some((pairing) => pairing.id === approving.pairing.id);

  return (
    <TranscodeSectionCard
      id="settings-transcoding-pairings"
      title={t("transcoding.pairing.title")}
      help={t("transcoding.pairing.help")}
    >
      <Table stacked id="settings-transcoding-pairings-table">
        <TableHeader>
          <SectionTableHeadRow>
            <SectionTableHead>{t("label.name")}</SectionTableHead>
            <SectionTableHead>{t("transcoding.pairing.code")}</SectionTableHead>
            <SectionTableHead>
              {t("transcoding.pairing.address")}
            </SectionTableHead>
            <SectionTableHead>{t("label.version")}</SectionTableHead>
            <SectionTableHead>
              {t("transcoding.pairing.timeLeft")}
            </SectionTableHead>
            <SectionTableHead className="w-56 text-right">
              {t("label.actions")}
            </SectionTableHead>
          </SectionTableHeadRow>
        </TableHeader>
        <TableBody aria-live="polite">
          {loadError ? (
            <TableRow className={SECTION_TABLE_ROW_CLASS}>
              <TableCell colSpan={PAIRING_COLUMNS}>
                <div className="flex flex-wrap items-center gap-3">
                  <span
                    id="settings-transcoding-pairings-error"
                    role="alert"
                    className="text-destructive"
                  >
                    {loadError}
                  </span>
                  <Button
                    id="settings-transcoding-pairings-retry"
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() => void refresh()}
                  >
                    {t("label.retry")}
                  </Button>
                </div>
              </TableCell>
            </TableRow>
          ) : pairings === null ? (
            <TableRow className={SECTION_TABLE_ROW_CLASS}>
              <TableCell colSpan={PAIRING_COLUMNS}>
                <span className="flex items-center gap-2 text-muted-foreground">
                  <LoadingMark className="h-4 w-4" />
                  {t("label.loading")}
                </span>
              </TableCell>
            </TableRow>
          ) : pairings.length === 0 ? (
            <TableRow className={SECTION_TABLE_ROW_CLASS}>
              <TableCell
                id="settings-transcoding-no-pairings"
                colSpan={PAIRING_COLUMNS}
                className="text-muted-foreground"
              >
                {t("transcoding.pairing.empty")}
              </TableCell>
            </TableRow>
          ) : (
            pairings.map((pairing) => {
              const idPrefix = selectorId(
                "settings-transcoding-pairing",
                pairing.id,
              );
              const label = pairingLabel(pairing);
              return (
                <TableRow
                  key={pairing.id}
                  id={idPrefix}
                  className={SECTION_TABLE_ROW_CLASS}
                >
                  <TableCell className="font-medium text-[var(--scry-ink2)]">
                    <div className="space-y-1">
                      <div>{label}</div>
                      {pairing.name ? (
                        <div className="text-xs text-muted-foreground">
                          {pairingPlatformName(pairing.platform)}
                        </div>
                      ) : null}
                    </div>
                  </TableCell>
                  <TableCell data-label={t("transcoding.pairing.code")}>
                    <span
                      id={selectorId(idPrefix, "code")}
                      className={CODE_CLASS}
                    >
                      {groupedPairingCode(pairing.code)}
                    </span>
                  </TableCell>
                  <TableCell data-label={t("transcoding.pairing.address")}>
                    {pairing.address ?? "—"}
                  </TableCell>
                  <TableCell data-label={t("label.version")}>
                    {pairing.version}
                  </TableCell>
                  <TableCell
                    data-label={t("transcoding.pairing.timeLeft")}
                    aria-live="off"
                  >
                    <TimeLeft expiresAt={pairing.expiresAt} />
                  </TableCell>
                  <TableCell className="text-right">
                    <div className="flex justify-end gap-2">
                      <Button
                        id={selectorId(idPrefix, "deny")}
                        type="button"
                        variant="outline"
                        size="sm"
                        aria-label={`${t("uiText.deny")}: ${label}`}
                        disabled={busy}
                        onClick={() =>
                          void decide(denyTranscodeWorkerPairingMutation, {
                            id: pairing.id,
                          })
                        }
                      >
                        <X className="h-4 w-4" aria-hidden="true" />
                        {t("uiText.deny")}
                      </Button>
                      <Button
                        id={selectorId(idPrefix, "approve")}
                        type="button"
                        size="sm"
                        aria-label={`${t("requests.approve")}: ${label}`}
                        disabled={busy}
                        onClick={() =>
                          setApproving({
                            pairing,
                            name: suggestedWorkerName(
                              pairing,
                              workers.map((worker) => worker.name),
                            ),
                          })
                        }
                      >
                        <Check className="h-4 w-4" aria-hidden="true" />
                        {t("requests.approve")}
                      </Button>
                    </div>
                  </TableCell>
                </TableRow>
              );
            })
          )}
        </TableBody>
      </Table>

      <Dialog
        open={approving !== null}
        onOpenChange={(open) => {
          if (!open && !busy) setApproving(null);
        }}
      >
        <DialogContent id="settings-transcoding-approve-pairing-dialog">
          <DialogHeader>
            <DialogTitle>{t("transcoding.pairing.approveTitle")}</DialogTitle>
            <DialogDescription>
              {t("transcoding.pairing.approveHelp")}
            </DialogDescription>
          </DialogHeader>
          {approving ? (
            <form
              className="space-y-4"
              onSubmit={(event) => {
                event.preventDefault();
                void approve();
              }}
            >
              <div className="text-center">
                <span className={CODE_CLASS}>
                  {groupedPairingCode(approving.pairing.code)}
                </span>
              </div>
              {approvingGone ? (
                <p role="alert" className="text-sm text-destructive">
                  {t("transcoding.refusal.pairingNotFound")}
                </p>
              ) : null}
              <div className="space-y-1.5">
                <Label htmlFor="settings-transcoding-approve-pairing-name">
                  {t("label.name")}
                </Label>
                <Input
                  id="settings-transcoding-approve-pairing-name"
                  value={approving.name}
                  maxLength={WORKER_NAME_MAX_CHARS}
                  autoFocus={focusesFieldOnOpen()}
                  onChange={(event) =>
                    setApproving({ ...approving, name: event.target.value })
                  }
                />
              </div>
              <DialogFooter>
                <Button
                  type="button"
                  variant="ghost"
                  disabled={busy}
                  onClick={() => setApproving(null)}
                >
                  {t("label.cancel")}
                </Button>
                <Button
                  id="settings-transcoding-approve-pairing-submit"
                  type="submit"
                  disabled={
                    busy || approvingGone || approving.name.trim() === ""
                  }
                >
                  {t("requests.approve")}
                </Button>
              </DialogFooter>
            </form>
          ) : null}
        </DialogContent>
      </Dialog>
    </TranscodeSectionCard>
  );
}
