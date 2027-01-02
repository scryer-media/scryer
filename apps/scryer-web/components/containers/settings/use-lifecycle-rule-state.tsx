import { userFacingGraphQlErrorMessage } from "@/lib/graphql/error-message";
import { useCallback, useRef, useState } from "react";
import { useClient } from "urql";
import { ConfirmDialog } from "@/components/common/confirm-dialog";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import { lifecycleArmingCandidatesQuery } from "@/lib/graphql/queries";
import { setLifecycleRuleStateMutation } from "@/lib/graphql/mutations";
import type {
  LifecycleRuleSetRecord,
  LifecycleRuleState,
} from "@/lib/types/lifecycle-rule-sets";
import {
  armingCandidateLabel,
  openedArming,
  withArmingPage,
  withRefusedArmingCount,
  type LifecycleArmingCandidate,
  type PendingArming,
} from "@/lib/utils/lifecycle-arming";
import { LIFECYCLE_CANDIDATE_PAGE_SIZE } from "@/lib/utils/lifecycle-candidate-pages";
import {
  LIFECYCLE_NON_TERMINAL_CANDIDATE_STATES,
  parseAcknowledgedCandidateCountMismatch,
  ruleStateNeedsConfirmation,
  setLifecycleRuleStateVariables,
} from "@/lib/utils/lifecycle-rule-sets";

type LifecycleArmingCandidatesData = {
  lifecycleCandidates?: LifecycleArmingCandidate[] | null;
  lifecycleCandidateCount?: number | null;
};

/// The per-rule Disabled / Dry run / Enabled control, including the reviewed
/// confirmation that enabling a rule which deletes files requires. Every
/// surface that moves a rule's state goes through this, so none of them can
/// skip the confirmation.
export function useLifecycleRuleState({
  onChanged,
  setBusyRuleSetId,
}: {
  onChanged: () => Promise<void>;
  setBusyRuleSetId: (id: string | null) => void;
}) {
  const setGlobalStatus = useGlobalStatus();
  const t = useTranslate();
  const client = useClient();
  const [pendingArming, setPendingArming] = useState<PendingArming | null>(
    null,
  );
  // Only the newest read may answer: a page asked for before the dialog was
  // closed or opened for another rule must not join that rule's list.
  const newestReadRef = useRef(0);
  const closeArming = useCallback(() => {
    newestReadRef.current += 1;
    setPendingArming(null);
  }, []);

  const applyRuleState = useCallback(
    async (
      record: LifecycleRuleSetRecord,
      state: LifecycleRuleState,
      candidateCount?: number,
    ): Promise<
      { ok: true } | { ok: false; message: string; error: unknown }
    > => {
      const { error } = await client
        .mutation(
          setLifecycleRuleStateMutation,
          setLifecycleRuleStateVariables(record, state, candidateCount),
        )
        .toPromise();
      if (error) {
        return {
          ok: false,
          message: userFacingGraphQlErrorMessage(
            error,
            t("status.failedToUpdate"),
            t,
          ),
          error,
        };
      }
      await onChanged();
      return { ok: true };
    },
    [client, onChanged, t],
  );

  /// Reads one page of what the rule could act on once enabled, and how many
  /// there are in all. Answers the error text to show, null when the page
  /// joined the list, or undefined when a newer read took over.
  const loadArmingPage = useCallback(
    async (
      record: LifecycleRuleSetRecord,
      offset: number,
    ): Promise<string | null | undefined> => {
      const read = ++newestReadRef.current;
      const { data, error } = await client
        .query<LifecycleArmingCandidatesData>(
          lifecycleArmingCandidatesQuery,
          {
            ruleSetId: record.id,
            states: LIFECYCLE_NON_TERMINAL_CANDIDATE_STATES,
            limit: LIFECYCLE_CANDIDATE_PAGE_SIZE,
            offset,
          },
          { requestPolicy: "network-only" },
        )
        .toPromise();
      if (newestReadRef.current !== read) return undefined;
      if (error) {
        return userFacingGraphQlErrorMessage(
          error,
          t("status.failedToLoad"),
          t,
        );
      }
      setPendingArming((prev) =>
        prev
          ? withArmingPage(prev, {
              rows: data?.lifecycleCandidates ?? [],
              total: data?.lifecycleCandidateCount ?? 0,
              offset,
            })
          : prev,
      );
      return null;
    },
    [client, t],
  );

  /// The dialog counts every candidate and lists them a page at a time; it
  /// sends the count it showed.
  const openDestructiveArming = useCallback(
    async (record: LifecycleRuleSetRecord) => {
      setPendingArming(openedArming(record));
      const failure = await loadArmingPage(record, 0);
      if (failure) {
        closeArming();
        setGlobalStatus(failure, { level: "ERROR" });
      }
    },
    [closeArming, loadArmingPage, setGlobalStatus],
  );

  /// Reads another page into the open dialog. A failed read keeps the
  /// candidates already listed.
  const extendArmingList = useCallback(
    async (record: LifecycleRuleSetRecord, offset: number) => {
      setPendingArming((prev) =>
        prev ? { ...prev, listLoading: true, listError: null } : prev,
      );
      const failure = await loadArmingPage(record, offset);
      if (failure) {
        setPendingArming((prev) =>
          prev ? { ...prev, listLoading: false, listError: failure } : prev,
        );
      }
    },
    [loadArmingPage],
  );

  const setRuleState = useCallback(
    (record: LifecycleRuleSetRecord, state: LifecycleRuleState) => {
      if (state === record.state) return;
      if (ruleStateNeedsConfirmation(record, state)) {
        void openDestructiveArming(record);
        return;
      }
      void (async () => {
        setBusyRuleSetId(record.id);
        const result = await applyRuleState(record, state);
        setBusyRuleSetId(null);
        setGlobalStatus(
          result.ok
            ? t("settings.lifecycleRuleStateUpdated", { name: record.name })
            : result.message,
          { level: result.ok ? "SUCCESS" : "ERROR" },
        );
      })();
    },
    [
      applyRuleState,
      openDestructiveArming,
      setBusyRuleSetId,
      setGlobalStatus,
      t,
    ],
  );

  /// The server rejects a stale acknowledgement and reports the count it holds.
  /// Rather than dropping the operator back to the table, the dialog adopts
  /// that count, clears the acknowledgement, and asks again against the real
  /// number, with the list read anew.
  const confirmDestructiveArming = useCallback(async () => {
    if (!pendingArming || !pendingArming.acknowledged) return;
    const { record, candidateCount } = pendingArming;
    // A page still on its way must not answer a dialog that is being sent.
    newestReadRef.current += 1;
    setPendingArming((prev) =>
      prev ? { ...prev, loading: true, listLoading: false } : prev,
    );
    const result = await applyRuleState(record, "ENABLED", candidateCount);
    if (result.ok) {
      closeArming();
      setGlobalStatus(
        t("settings.lifecycleRuleStateUpdated", { name: record.name }),
        { level: "SUCCESS" },
      );
      return;
    }
    const serverCount = parseAcknowledgedCandidateCountMismatch(result.error);
    if (serverCount === null) {
      closeArming();
      setGlobalStatus(
        userFacingGraphQlErrorMessage(result, t("status.apiError"), t),
        { level: "ERROR" },
      );
      await onChanged();
      return;
    }
    setPendingArming((prev) =>
      prev ? withRefusedArmingCount(prev, serverCount) : prev,
    );
    await extendArmingList(record, 0);
  }, [
    applyRuleState,
    closeArming,
    extendArmingList,
    onChanged,
    pendingArming,
    setGlobalStatus,
    t,
  ]);

  const nextArmingOffset = pendingArming?.pages.nextOffset ?? null;

  const armingDialog = (
    <ConfirmDialog
      open={pendingArming !== null}
      contentId="settings-lifecycle-arming-confirm"
      title={t("settings.lifecycleArmDestructiveTitle")}
      description={
        pendingArming
          ? t("settings.lifecycleArmDestructiveIntro", {
              name: pendingArming.record.name,
            })
          : ""
      }
      confirmLabel={t("settings.lifecycleArmDestructiveConfirm")}
      cancelLabel={t("label.cancel")}
      isBusy={pendingArming?.loading ?? false}
      confirmDisabled={!pendingArming?.acknowledged}
      onConfirm={() => void confirmDestructiveArming()}
      onCancel={closeArming}
    >
      {pendingArming ? (
        <div className="space-y-2 text-xs">
          {pendingArming.loading && pendingArming.candidateCount === 0 ? (
            <p className="text-muted-foreground">
              {t("settings.lifecycleArmDestructiveLoading")}
            </p>
          ) : (
            <>
              {pendingArming.countChanged ? (
                <p
                  id="settings-lifecycle-arming-count-changed"
                  className="rounded border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] px-2 py-1.5 text-[var(--scry-warning-text)]"
                >
                  {t("settings.lifecycleArmDestructiveCountChanged", {
                    count: pendingArming.candidateCount,
                  })}
                </p>
              ) : null}
              <p id="settings-lifecycle-arming-count" className="font-semibold">
                {pendingArming.candidateCount === 0
                  ? t("settings.lifecycleArmDestructiveNoCandidates")
                  : t("settings.lifecycleArmDestructiveCount", {
                      count: pendingArming.candidateCount,
                    })}
              </p>
              {pendingArming.pages.rows.length > 0 ? (
                <ul
                  id="settings-lifecycle-arming-candidates"
                  className="max-h-48 list-disc space-y-0.5 overflow-y-auto pl-5 text-muted-foreground"
                >
                  {pendingArming.pages.rows.map((candidate) => (
                    <li key={candidate.id}>
                      {armingCandidateLabel(candidate)}
                    </li>
                  ))}
                </ul>
              ) : null}
              {nextArmingOffset !== null ? (
                <div className="flex items-center gap-2">
                  <p className="text-[var(--scry-muted3)]">
                    {t("move.groupShowing", {
                      shown: pendingArming.pages.rows.length,
                      total: pendingArming.candidateCount,
                    })}
                  </p>
                  <Button
                    id="settings-lifecycle-arming-load-more"
                    type="button"
                    variant="secondary"
                    size="sm"
                    disabled={
                      pendingArming.loading || pendingArming.listLoading
                    }
                    onClick={() =>
                      void extendArmingList(
                        pendingArming.record,
                        nextArmingOffset,
                      )
                    }
                  >
                    {t("label.loadMore")}
                  </Button>
                </div>
              ) : null}
              {pendingArming.listError ? (
                <p role="alert" className="text-[var(--scry-danger-text)]">
                  {pendingArming.listError}
                </p>
              ) : null}
              <label className="flex items-start gap-2 pt-1">
                <Checkbox
                  id="settings-lifecycle-arming-acknowledge"
                  checked={pendingArming.acknowledged}
                  onCheckedChange={(value) =>
                    setPendingArming((prev) =>
                      prev ? { ...prev, acknowledged: value === true } : prev,
                    )
                  }
                />
                <span>
                  {t("settings.lifecycleArmDestructiveAcknowledge", {
                    count: pendingArming.candidateCount,
                  })}
                </span>
              </label>
            </>
          )}
        </div>
      ) : null}
    </ConfirmDialog>
  );

  return { setRuleState, armingDialog };
}
