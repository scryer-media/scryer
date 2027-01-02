import { Ban, Info, TriangleAlert } from "lucide-react";
import type { ReactNode } from "react";
import type { Translate } from "@/components/root/types";
import { STATUS_TONE_CLASS } from "@/components/views/settings/transcoding/transcode-section-card";
import { useUiDateTimeFormat } from "@/lib/context/ui-settings-context";
import type { OpticalDrive } from "@/lib/graphql/optical";
import type {
  TranscodeWorker,
  TranscodeWorkerFfmpegBuild,
  TranscodeWorkerFfmpegSource,
} from "@/lib/graphql/transcoding";
import { cn } from "@/lib/utils";
import { formatBytes } from "@/lib/utils/activity-utils";
import { formatUiDateTime } from "@/lib/utils/date-format";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  OPTICAL_DISC_FORMAT_KEYS,
  OPTICAL_DRIVE_STATE_KEYS,
  opticalDriveTone,
} from "@/lib/utils/optical-drives";
import {
  transcodeWorkerDispatchRefusalMessage,
  transcodeWorkerHealthMessage,
  transcodeWorkerProblemMessage,
} from "@/lib/utils/transcode-error-message";
import {
  TRANSCODE_WORKER_PAUSED,
  TRANSCODE_WORKER_PROBING,
  workerIsPaused,
  workerIsProbing,
  workerReportedProblems,
} from "@/lib/utils/transcode-worker-state";

const FFMPEG_SOURCE_KEYS: Record<TranscodeWorkerFfmpegSource, string> = {
  BUNDLED: "transcoding.workers.ffmpegSource.BUNDLED",
  OPERATOR: "transcoding.workers.ffmpegSource.OPERATOR",
  PATH: "transcoding.workers.ffmpegSource.PATH",
  JELLYFIN: "transcoding.workers.ffmpegSource.JELLYFIN",
  UNKNOWN: "transcoding.workers.ffmpegSource.UNKNOWN",
};

/** Whose build the ffmpeg is; nothing is said while it is not known. */
const FFMPEG_BUILD_KEYS: Record<TranscodeWorkerFfmpegBuild, string | null> = {
  CURRENT: "transcoding.workers.ffmpegBuild.CURRENT",
  OUTDATED: "transcoding.workers.ffmpegBuild.OUTDATED",
  OUTSIDE: "transcoding.workers.ffmpegBuild.OUTSIDE",
  UNKNOWN: null,
};

function Fact({ label, value }: { label: string; value: string | null }) {
  if (!value) return null;
  return (
    <div className="min-w-0 space-y-1">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="break-words text-sm text-[var(--scry-ink2)]">{value}</dd>
    </div>
  );
}

/** A worker's optical drives as the worker detail lists them. */
export type WorkerOpticalDrive = Pick<
  OpticalDrive,
  "id" | "state" | "formats" | "label"
>;

/** The worker's optical drives: what each holds and what it reads. */
function OpticalDrives({
  drives,
  idPrefix,
  t,
}: {
  drives: readonly WorkerOpticalDrive[];
  idPrefix: string;
  t: Translate;
}) {
  return (
    <div id={selectorId(idPrefix, "optical-drives")} className="space-y-1">
      <div className="text-xs text-muted-foreground">
        {t("optical.workerDrives")}
      </div>
      <ul className="space-y-1">
        {drives.map((drive, index) => {
          const tone = opticalDriveTone(drive.state);
          const formats = drive.formats
            .filter((format) => format !== "UNKNOWN")
            .map((format) => t(OPTICAL_DISC_FORMAT_KEYS[format]))
            .join(", ");
          return (
            <li
              key={drive.id}
              id={selectorId(idPrefix, "optical-drive", String(index))}
              data-state={drive.state}
              className="flex flex-wrap items-baseline gap-x-2 text-sm text-[var(--scry-ink2)]"
            >
              <span className="font-medium">
                {drive.label ?? t("optical.driveNumber", { number: index + 1 })}
              </span>
              <span className={cn(tone ? STATUS_TONE_CLASS[tone] : null)}>
                {t(OPTICAL_DRIVE_STATE_KEYS[drive.state])}
              </span>
              {formats ? (
                <span className="text-xs text-muted-foreground">{formats}</span>
              ) : null}
            </li>
          );
        })}
      </ul>
    </div>
  );
}

/** Whether the worker has anything wrong to show in its detail. */
export function workerHasProblems(worker: TranscodeWorker): boolean {
  return (
    !worker.acceptsDispatch ||
    worker.problems.length > 0 ||
    workerReportedProblems(worker).length > 0
  );
}

/** A worker's state in a few words, with the tone to show it in. */
export function transcodeWorkerStatus(
  worker: TranscodeWorker,
  t: Translate,
): { text: string; tone: keyof typeof STATUS_TONE_CLASS | null } {
  switch (worker.status) {
    case "SEEN":
      if (!worker.connected)
        return {
          text: t("transcoding.workers.disconnected"),
          tone: "muted",
        };
      if (workerIsProbing(worker))
        return { text: t("transcoding.workers.startingUp"), tone: "muted" };
      if (worker.acceptsDispatch && workerIsPaused(worker))
        return { text: t("jobs.status.paused"), tone: "muted" };
      if (!worker.takesJobs || !worker.acceptsDispatch)
        return { text: t("transcoding.workers.takesNoJobs"), tone: "warn" };
      return worker.busy
        ? { text: t("transcoding.workers.busy"), tone: "ok" }
        : { text: t("transcoding.workers.idle"), tone: null };
    case "REVOKED":
      return {
        text: t("transcoding.workers.status.REVOKED"),
        tone: "bad",
      };
    case "ENROLMENT_EXPIRED":
      return {
        text: t("transcoding.workers.status.ENROLMENT_EXPIRED"),
        tone: "warn",
      };
    case "AWAITING_ENROLMENT":
      return {
        text: t(
          worker.approved
            ? "transcoding.workers.approvedWaiting"
            : "transcoding.workers.status.AWAITING_ENROLMENT",
        ),
        tone: "muted",
      };
    default:
      return {
        text: t(`transcoding.workers.status.${worker.status}`),
        tone: "muted",
      };
  }
}

/**
 * What a worker last reported: the problems Scryer and the worker found,
 * then its version and link, machine, ffmpeg and encoders, then the actions
 * given.
 */
export function TranscodeWorkerDetail({
  worker,
  idPrefix,
  t,
  actions,
  opticalDrives = [],
  lastExit = null,
}: {
  worker: TranscodeWorker;
  idPrefix: string;
  t: Translate;
  actions: ReactNode;
  /** The worker's optical drives, while optical imports are on. */
  opticalDrives?: readonly WorkerOpticalDrive[];
  /** Why it last stopped, for a worker Scryer starts itself. */
  lastExit?: string | null;
}) {
  const dateTimeFormat = useUiDateTimeFormat();
  const checkIn = worker.checkIn;
  const probing = workerIsProbing(worker);
  const ffmpegBuildKey = FFMPEG_BUILD_KEYS[worker.ffmpegBuild];
  const scratch =
    checkIn?.scratchFreeBytes != null && checkIn.scratchTotalBytes != null
      ? t("transcoding.workers.scratchFreeOfTotal", {
          free: formatBytes(checkIn.scratchFreeBytes),
          total: formatBytes(checkIn.scratchTotalBytes),
        })
      : null;
  // What disc reads left there makes way for a job that needs the room.
  const scratchKept =
    Number(worker.scratchKeptBytes) > 0
      ? t("transcoding.workers.scratchKept", {
          kept: formatBytes(worker.scratchKeptBytes),
        })
      : null;
  const os = [checkIn?.osName, checkIn?.osVersion].filter(Boolean).join(" ");
  const cpu = checkIn?.cpuModel
    ? checkIn.cpuThreads
      ? t("transcoding.workers.cpuWithThreads", {
          model: checkIn.cpuModel,
          threads: checkIn.cpuThreads,
        })
      : checkIn.cpuModel
    : null;
  return (
    <div className="space-y-4">
      {worker.connected && probing ? (
        <p
          id={selectorId(idPrefix, "starting-up")}
          data-code={TRANSCODE_WORKER_PROBING}
          className={cn(
            "flex items-start gap-2 text-sm",
            STATUS_TONE_CLASS.muted,
          )}
        >
          <Info className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
          {transcodeWorkerHealthMessage(TRANSCODE_WORKER_PROBING, t)}
        </p>
      ) : null}
      {worker.connected && workerIsPaused(worker) ? (
        <p
          id={selectorId(idPrefix, "paused")}
          data-code={TRANSCODE_WORKER_PAUSED}
          className={cn(
            "flex items-start gap-2 text-sm",
            STATUS_TONE_CLASS.muted,
          )}
        >
          <Info className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
          {transcodeWorkerHealthMessage(TRANSCODE_WORKER_PAUSED, t)}
        </p>
      ) : null}
      {workerHasProblems(worker) ? (
        <ul id={selectorId(idPrefix, "health")} className="space-y-1">
          {!worker.acceptsDispatch ? (
            <li
              id={selectorId(idPrefix, "dispatch-refused")}
              data-code={worker.dispatchRefusalReason ?? undefined}
              className={cn(
                "flex items-start gap-2 text-sm font-medium",
                STATUS_TONE_CLASS.warn,
              )}
            >
              <Ban className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
              {worker.dispatchRefusalReason
                ? transcodeWorkerDispatchRefusalMessage(
                    worker.dispatchRefusalReason,
                    t,
                  )
                : t("transcoding.workers.takesNoJobs")}
            </li>
          ) : null}
          {worker.problems.map((problem) => (
            <li
              key={`scryer-${problem.code}`}
              data-code={problem.code}
              className={cn(
                "flex items-start gap-2 text-sm",
                STATUS_TONE_CLASS.warn,
              )}
            >
              <Ban className="mt-0.5 h-4 w-4 shrink-0" aria-hidden="true" />
              {transcodeWorkerProblemMessage(problem, t)}
            </li>
          ))}
          {workerReportedProblems(worker).map((code) => (
            <li
              key={code}
              data-code={code}
              className={cn(
                "flex items-start gap-2 text-sm",
                STATUS_TONE_CLASS.warn,
              )}
            >
              <TriangleAlert
                className="mt-0.5 h-4 w-4 shrink-0"
                aria-hidden="true"
              />
              {transcodeWorkerHealthMessage(code, t)}
            </li>
          ))}
        </ul>
      ) : null}
      {checkIn || worker.workerVersion || worker.lastSeenAt || lastExit ? (
        <dl className="grid gap-x-8 gap-y-3 sm:grid-cols-2 lg:grid-cols-4">
          <Fact label={t("label.version")} value={worker.workerVersion} />
          <Fact
            label={t("transcoding.workers.linkProtocol")}
            value={worker.protocolVersion?.toString() ?? null}
          />
          <Fact
            label={t("transcoding.workers.lastSeenLabel")}
            value={
              worker.lastSeenAt
                ? formatUiDateTime(worker.lastSeenAt, dateTimeFormat)
                : null
            }
          />
          <Fact
            label={t("transcoding.workers.health")}
            value={
              checkIn && !probing && !workerHasProblems(worker)
                ? t("transcoding.workers.healthOk")
                : null
            }
          />
          <Fact label={t("transcoding.workers.lastExit")} value={lastExit} />
        </dl>
      ) : null}
      {checkIn ? (
        <dl className="grid grid-cols-1 gap-x-8 gap-y-3 sm:grid-cols-2 lg:grid-cols-4">
          <Fact
            label={t("transcoding.workers.runtime")}
            value={t(`transcoding.workers.runtime.${checkIn.runtime}`)}
          />
          <Fact
            label={t("transcoding.workers.system")}
            value={[os, checkIn.architecture].filter(Boolean).join(" ") || null}
          />
          <Fact label={t("transcoding.workers.cpu")} value={cpu} />
          <Fact
            label={t("transcoding.workers.memory")}
            value={
              checkIn.memoryTotalBytes != null
                ? formatBytes(checkIn.memoryTotalBytes)
                : null
            }
          />
          <Fact
            label={t("transcoding.workers.scratch")}
            value={[scratch, scratchKept].filter(Boolean).join(" · ") || null}
          />
          <Fact
            label={t("transcoding.workers.ffmpeg")}
            value={
              checkIn.ffmpegFound
                ? [
                    worker.ffmpegRelease ??
                      t("transcoding.workers.ffmpegNoRelease"),
                    t(FFMPEG_SOURCE_KEYS[worker.ffmpegSource]),
                    ...(ffmpegBuildKey ? [t(ffmpegBuildKey)] : []),
                  ].join(" · ")
                : probing
                  ? null
                  : t("transcoding.workers.ffmpegNotFound")
            }
          />
          <Fact
            label={t("transcoding.workers.encoders")}
            value={
              checkIn.encodersOffered.length > 0
                ? checkIn.encodersOffered.join(", ")
                : null
            }
          />
          <Fact
            label={t("transcoding.workers.hardwareEncoders")}
            value={
              checkIn.hardwareEncodersPassed.length > 0
                ? checkIn.hardwareEncodersPassed.join(", ")
                : probing
                  ? null
                  : t("label.none")
            }
          />
        </dl>
      ) : null}
      {opticalDrives.length > 0 ? (
        <OpticalDrives drives={opticalDrives} idPrefix={idPrefix} t={t} />
      ) : null}
      <div className="flex flex-wrap gap-2">{actions}</div>
    </div>
  );
}
