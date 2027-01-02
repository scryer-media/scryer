import * as React from "react";
import { useClient } from "urql";
import { Calculator } from "lucide-react";
import { Button } from "@/components/ui/button";
import { IconButton } from "@/components/ui/icon-button";
import type { ItemMenuEntry } from "@/components/ui/item-menu";
import { LoadingMark } from "@/components/common/loading-mark";
import { useJobRunToasts } from "@/components/root/job-run-provider";
import { JOB_RUN_FIELDS } from "@/lib/graphql/queries";
import { useTranslate } from "@/lib/context/translate-context";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { normalizeJobRun } from "@/lib/utils/job-runs";

type Selection =
  | { fileIds: string[] }
  | { episodeIds: string[] }
  | { seasonIds: string[] }
  | { titleIds: string[] };
const refresh = `mutation RefreshFileScores($selection: FileScoreSelectionInput!) {
  refreshFileScores(selection: $selection) { ${JOB_RUN_FIELDS} }
}`;
const cancel = `mutation CancelFileScoreRefresh($id: ID!) { cancelFileScoreRefresh(runId: $id) }`;

/** One place's score refresh: its button and its menu entry share it. */
export function useScoreRefresh() {
  const t = useTranslate();
  const client = useClient();
  const setStatus = useGlobalStatus();
  const { registerInteractiveJobRun, runs } = useJobRunToasts();
  const [pending, setPending] = React.useState(false);
  const [runId, setRunId] = React.useState<string | null>(null);
  const active = runs.some((run) => run.id === runId && !run.completedAt);
  const start = React.useCallback(
    async (selection: Selection) => {
      setPending(true);
      try {
        const result = await client
          .mutation(refresh, { selection })
          .toPromise();
        if (result.error) throw result.error;
        const run = normalizeJobRun(result.data?.refreshFileScores);
        if (!run) throw new Error(t("scoring.refreshFailed"));
        setRunId(run.id);
        registerInteractiveJobRun(run);
      } catch {
        setStatus(t("scoring.refreshFailed"), { level: "ERROR" });
      } finally {
        setPending(false);
      }
    },
    [client, registerInteractiveJobRun, setStatus, t],
  );
  const cancelRun = React.useCallback(() => {
    void client
      .mutation(cancel, { id: runId })
      .toPromise()
      .then((result) => {
        if (result.error)
          setStatus(t("scoring.refreshFailed"), { level: "ERROR" });
      });
  }, [client, runId, setStatus, t]);
  return React.useMemo(
    () => ({ start, cancel: cancelRun, pending, active }),
    [active, cancelRun, pending, start],
  );
}

export type ScoreRefresh = ReturnType<typeof useScoreRefresh>;

/** What `RefreshScoresButton` offers for several files, as menu entries. */
export function scoreRefreshMenuEntries(
  t: ReturnType<typeof useTranslate>,
  scoreRefresh: ScoreRefresh,
  selection: Selection,
  disabled = false,
): ItemMenuEntry[] {
  const { start, cancel: cancelRun, pending, active } = scoreRefresh;
  const entries: ItemMenuEntry[] = [
    {
      kind: "action",
      id: "refresh-scores",
      label: t("scoring.refreshSelected"),
      icon: Calculator,
      disabled: disabled || pending || active,
      onSelect: () => void start(selection),
    },
  ];
  if (active) {
    entries.push({
      kind: "action",
      id: "refresh-scores-cancel",
      label: t("label.cancel"),
      onSelect: cancelRun,
    });
  }
  return entries;
}

/**
 * `text` is the bulk-selection button, and `icon` sits among a header's or
 * a file row's icon actions.
 */
export function RefreshScoresButton({
  selection,
  disabled = false,
  single = false,
  appearance = "text",
  size = "sm",
  id,
  className,
  refresh: shared,
}: {
  selection: Selection;
  disabled?: boolean;
  single?: boolean;
  appearance?: "text" | "icon";
  size?: "sm" | "default";
  id?: string;
  className?: string;
  /** Given when a menu offers the same refresh; otherwise the button has its own. */
  refresh?: ScoreRefresh;
}) {
  const t = useTranslate();
  const own = useScoreRefresh();
  const { start, cancel: cancelRun, pending, active } = shared ?? own;
  const label = t(single ? "scoring.refreshOne" : "scoring.refreshSelected");
  const blocked =
    disabled || pending || active || !Object.values(selection)[0].length;
  const icon =
    pending || active ? (
      <LoadingMark className="h-4 w-4" />
    ) : (
      <Calculator className="h-4 w-4" />
    );
  return (
    <span
      className="inline-flex items-center gap-1"
      onClick={(event) => event.stopPropagation()}
      onKeyDown={(event) => event.stopPropagation()}
    >
      {appearance === "icon" ? (
        <IconButton
          id={id}
          label={label}
          className={className}
          disabled={blocked}
          onClick={() => void start(selection)}
        >
          {icon}
        </IconButton>
      ) : (
        <Button
          size={size}
          variant="outline"
          id={id}
          className={className}
          disabled={blocked}
          onClick={() => void start(selection)}
        >
          {icon}
          {label}
        </Button>
      )}
      {active ? (
        <Button size="sm" variant="ghost" onClick={cancelRun}>
          {t("label.cancel")}
        </Button>
      ) : null}
    </span>
  );
}

/** Reuse the existing job stream to reload visible file data after a score job finishes. */
export function useScoreRefreshUpdates(reload: () => Promise<void> | void) {
  const { runs } = useJobRunToasts();
  const terminal = runs
    .filter((run) => run.jobKey === "MEDIA_FILE_RESCORE" && run.completedAt)
    .map((run) => run.id)
    .sort()
    .join(",");
  const previous = React.useRef(new Set(terminal ? terminal.split(",") : []));
  React.useEffect(() => {
    const current = new Set(terminal ? terminal.split(",") : []);
    const newlyCompleted = [...current].some((id) => !previous.current.has(id));
    previous.current = current;
    if (newlyCompleted) {
      void reload();
    }
  }, [terminal, reload]);
}
