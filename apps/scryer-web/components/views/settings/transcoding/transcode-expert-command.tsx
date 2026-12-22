import { CircleCheck, CircleX, XCircle, FlaskConical } from "lucide-react";
import { useCallback, useEffect, useRef, useState } from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { useTranslate } from "@/lib/context/translate-context";
import {
  cancelTranscodeArgumentsTestMutation,
  testTranscodeArgumentsMutation,
  transcodeCommandPreviewQuery,
  transcodeTestMachinesQuery,
  type TranscodeArgumentsTest,
  type TranscodeCommandSegment,
  type TranscodeExpert,
  type TranscodeTestMachineKind,
} from "@/lib/graphql/transcoding";
import { cn } from "@/lib/utils";
import { graphQlErrorExtension } from "@/lib/graphql/error-message";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  TRANSCODE_REFUSAL_KEYS,
  transcodeErrorMessage,
  transcodeExpertRefusalMessage,
} from "@/lib/utils/transcode-error-message";
import { STATUS_TONE_CLASS } from "./transcode-section-card";
import {
  formatTestNumbers,
  sameExpertArguments,
} from "@/lib/utils/transcode-profile-form";

/** How long typing has to pause before the command line is asked for again. */
const PREVIEW_DEBOUNCE_MS = 400;

export type TestMachine = {
  value: string;
  kind: TranscodeTestMachineKind;
  id: string | null;
  name: string;
};

type MachinesResult = {
  transcodeManagedFfmpeg?: { enabled: boolean } | null;
  transcodeSshHosts?: { id: string; name: string; isEnabled: boolean }[] | null;
  transcodeWorkers?: {
    workers: { id: string; name: string; connected: boolean }[];
  } | null;
};

/**
 * The command line shown: the last one the server returned stays on screen,
 * dimmed, while the next is asked for. A coded refusal of the arguments
 * blocks Test; a failure to reach the server can be retried.
 */
type Preview = {
  segments: TranscodeCommandSegment[] | null;
  state: "loading" | "ready" | "refused" | "failed";
  message: string | null;
};

type TestOutcome = { sentWith: TranscodeExpert; machine: string } & (
  | { state: "running" }
  | { state: "done"; result: TranscodeArgumentsTest }
  | { state: "failed"; message: string }
);

/**
 * The machines a test or a comparison can run on: Scryer's own ffmpeg when
 * it is on, enabled SSH hosts and connected workers. Read once on mount.
 */
export function useTranscodeTestMachines(): {
  machines: TestMachine[] | null;
  failed: boolean;
} {
  const t = useTranslate();
  const client = useClient();
  const [machines, setMachines] = useState<TestMachine[] | null>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let live = true;
    void client
      .query<MachinesResult>(
        transcodeTestMachinesQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data, error }) => {
        if (!live) return;
        if (error || !data) {
          setFailed(true);
          return;
        }
        const found: TestMachine[] = [];
        if (data.transcodeManagedFfmpeg?.enabled) {
          found.push({
            value: "SCRYER_FFMPEG",
            kind: "SCRYER_FFMPEG",
            id: null,
            name: t("transcoding.expert.scryerFfmpeg"),
          });
        }
        for (const host of data.transcodeSshHosts ?? []) {
          if (!host.isEnabled) continue;
          found.push({
            value: `SSH_HOST:${host.id}`,
            kind: "SSH_HOST",
            id: host.id,
            name: host.name,
          });
        }
        for (const worker of data.transcodeWorkers?.workers ?? []) {
          if (!worker.connected) continue;
          found.push({
            value: `REMOTE_WORKER:${worker.id}`,
            kind: "REMOTE_WORKER",
            id: worker.id,
            name: worker.name,
          });
        }
        setMachines(found);
      });
    return () => {
      live = false;
    };
  }, [client, t]);
  return { machines, failed };
}

/**
 * The command line Scryer would run for an Expert profile's arguments, with
 * Scryer's own parts muted, and a short test encode on a chosen machine.
 */
export function TranscodeExpertCommand({
  idPrefix,
  expert,
  disabled,
}: {
  idPrefix: string;
  expert: TranscodeExpert;
  disabled: boolean;
}) {
  const t = useTranslate();
  const client = useClient();
  const [preview, setPreview] = useState<Preview>({
    segments: null,
    state: "loading",
    message: null,
  });
  const [previewRun, setPreviewRun] = useState(0);
  const { machines, failed: machinesFailed } = useTranscodeTestMachines();
  const [machine, setMachine] = useState<string>("");
  const [test, setTest] = useState<TestOutcome | null>(null);
  const { videoArguments, audioArguments } = expert;
  // The arguments as they stand now, for a test that ends after they change.
  const current = useRef<TranscodeExpert>(expert);

  // A result is only ever about the arguments it was sent with.
  useEffect(() => {
    current.current = { videoArguments, audioArguments };
    setTest((outcome) =>
      outcome &&
      !sameExpertArguments(outcome.sentWith, {
        videoArguments,
        audioArguments,
      })
        ? null
        : outcome,
    );
  }, [videoArguments, audioArguments]);

  useEffect(() => {
    let live = true;
    setPreview((last) => ({ ...last, state: "loading", message: null }));
    const timer = window.setTimeout(() => {
      void client
        .query<{
          transcodeCommandPreview?: {
            segments: TranscodeCommandSegment[];
          } | null;
        }>(
          transcodeCommandPreviewQuery,
          { expert: { videoArguments, audioArguments } },
          { requestPolicy: "network-only" },
        )
        .toPromise()
        .then(({ data, error }) => {
          if (!live) return;
          if (error) {
            const refused =
              graphQlErrorExtension(error, "VALIDATION_ERROR", "reason") !==
              null;
            setPreview({
              segments: null,
              state: refused ? "refused" : "failed",
              message: refused
                ? transcodeErrorMessage(error, t, t("status.failedToLoad"))
                : t("status.failedToLoad"),
            });
            return;
          }
          setPreview({
            segments: data?.transcodeCommandPreview?.segments ?? [],
            state: "ready",
            message: null,
          });
        });
    }, PREVIEW_DEBOUNCE_MS);
    return () => {
      live = false;
      window.clearTimeout(timer);
    };
  }, [client, t, videoArguments, audioArguments, previewRun]);

  useEffect(() => {
    if (!machines) return;
    setMachine((chosen) =>
      machines.some((entry) => entry.value === chosen)
        ? chosen
        : (machines[0]?.value ?? ""),
    );
  }, [machines]);

  const runTest = async () => {
    const chosen = machines?.find((entry) => entry.value === machine);
    if (!chosen) return;
    const sentWith = { videoArguments, audioArguments };
    const settle = (outcome: TestOutcome) =>
      // Arguments changed while it ran: the result is not about them.
      setTest(sameExpertArguments(sentWith, current.current) ? outcome : null);
    setTest({ state: "running", sentWith, machine: chosen.name });
    try {
      const { data, error } = await client
        .mutation<{ testTranscodeArguments?: TranscodeArgumentsTest | null }>(
          testTranscodeArgumentsMutation,
          {
            expert: sentWith,
            machine: { kind: chosen.kind, id: chosen.id },
          },
        )
        .toPromise();
      if (error) throw error;
      const result = data?.testTranscodeArguments;
      if (!result) throw new Error("no result");
      if (result.reason === "TRANSCODE_TEST_CANCELLED") {
        // Stopped on request: there is no verdict to show.
        setTest(null);
        return;
      }
      settle({ state: "done", sentWith, machine: chosen.name, result });
    } catch (error) {
      settle({
        state: "failed",
        sentWith,
        machine: chosen.name,
        message: transcodeErrorMessage(error, t, t("status.failedToUpdate")),
      });
    }
  };

  // The machine stops the test; the waiting test then answers as cancelled.
  const cancelTest = useCallback(
    () =>
      void client
        .mutation<{ cancelTranscodeArgumentsTest?: boolean | null }>(
          cancelTranscodeArgumentsTestMutation,
          {},
        )
        .toPromise(),
    [client],
  );
  // A test still running when the form goes away is stopped: nothing shows
  // its result, and it holds its machine.
  const testRunning = useRef(false);
  useEffect(() => {
    testRunning.current = test?.state === "running";
  }, [test]);
  useEffect(
    () => () => {
      if (testRunning.current) cancelTest();
    },
    [cancelTest],
  );

  const testId = selectorId(idPrefix, "test");

  return (
    <div className="overflow-hidden rounded-[12px] border border-[var(--scry-line2)] bg-[var(--scry-card2)]">
      <div className="px-4 py-3 text-sm font-semibold text-[var(--scry-ink2)]">
        {t("transcoding.expert.commandLine")}
      </div>
      {preview.segments !== null || preview.state === "loading" ? (
        <pre
          id={selectorId(idPrefix, "command")}
          aria-busy={preview.state === "loading"}
          className={`m-0 min-h-[3.25rem] border-t border-[var(--scry-border3)] bg-[var(--scry-inset)] p-4 font-mono text-xs leading-[1.7] whitespace-pre-wrap text-[var(--scry-ink2)] transition-opacity [overflow-wrap:anywhere]${
            preview.state === "loading" && preview.segments !== null
              ? " opacity-50"
              : ""
          }`}
        >
          {preview.segments === null ? (
            <LoadingMark className="h-4 w-4" />
          ) : (
            preview.segments.map((segment, index) => (
              <span
                key={index}
                className={segment.fixed ? "text-muted-foreground" : undefined}
              >
                {segment.text}
              </span>
            ))
          )}
        </pre>
      ) : null}
      {/* Only a refusal or a failure is announced, never each new command. */}
      <div
        id={selectorId(idPrefix, "command-problem")}
        role="status"
        className={
          preview.message
            ? "flex flex-wrap items-center gap-3 border-t border-[var(--scry-border3)] px-4 py-3"
            : undefined
        }
      >
        {preview.message ? (
          <>
            <span className="text-sm text-destructive">{preview.message}</span>
            {preview.state === "failed" ? (
              <Button
                id={selectorId(idPrefix, "command-retry")}
                type="button"
                variant="outline"
                size="sm"
                onClick={() => setPreviewRun((run) => run + 1)}
              >
                {t("label.retry")}
              </Button>
            ) : null}
          </>
        ) : null}
      </div>
      <div className="flex flex-wrap items-center gap-3 border-t border-[var(--scry-border3)] px-4 py-3">
        {machinesFailed ? (
          <p className="text-sm text-destructive">{t("status.failedToLoad")}</p>
        ) : machines === null ? (
          <LoadingMark className="h-4 w-4" />
        ) : machines.length === 0 ? (
          <p className="text-sm text-muted-foreground">
            {t("transcoding.expert.noTestMachine")}
          </p>
        ) : (
          <>
            <Select
              value={machine}
              disabled={disabled || test?.state === "running"}
              onValueChange={setMachine}
            >
              <SelectTrigger
                id={selectorId(testId, "machine")}
                aria-label={t("transcoding.expert.testMachine")}
                className="w-56"
              >
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {machines.map((entry) => (
                  <SelectItem
                    key={entry.value}
                    id={selectorId(testId, "machine", entry.value)}
                    value={entry.value}
                  >
                    {entry.name}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
            <Button
              id={testId}
              type="button"
              variant="outline"
              disabled={
                disabled ||
                test?.state === "running" ||
                // A failure to reach the server is no verdict on the arguments.
                preview.state === "loading" ||
                preview.state === "refused"
              }
              onClick={() => void runTest()}
            >
              {test?.state === "running" ? (
                <LoadingMark className="h-4 w-4" />
              ) : (
                <FlaskConical className="h-4 w-4" />
              )}
              {t("transcoding.expert.test")}
            </Button>
            {test?.state === "running" ? (
              <Button
                id={selectorId(testId, "cancel")}
                type="button"
                variant="outline"
                onClick={cancelTest}
              >
                <XCircle className="h-4 w-4" />
                {t("label.cancel")}
              </Button>
            ) : null}
          </>
        )}
        {/* Always present, so a result is announced when it arrives. */}
        <div
          id={selectorId(testId, "result")}
          role="status"
          data-state={testResultState(test)}
          data-reason={
            test?.state === "done" && test.result.reason
              ? test.result.reason
              : undefined
          }
          className={
            test?.state === "failed" ||
            (test?.state === "done" && !test.result.passed)
              ? "basis-full"
              : undefined
          }
        >
          {test ? <TestResult test={test} /> : null}
        </div>
      </div>
    </div>
  );
}

/** Where the last test stands, for the result's `data-state`. */
function testResultState(test: TestOutcome | null): string {
  if (!test) return "none";
  if (test.state === "running") return "running";
  if (test.state === "failed") return "error";
  return test.result.passed ? "passed" : "not-passed";
}

function TestResult({ test }: { test: TestOutcome }) {
  const t = useTranslate();
  if (test.state === "running") return null;
  if (test.state === "done" && test.result.passed) {
    const numbers = formatTestNumbers(
      test.result.frames ?? 0,
      test.result.seconds ?? 0,
      typeof document === "undefined"
        ? undefined
        : document.documentElement.lang || undefined,
    );
    return (
      <p
        className={cn(
          "inline-flex items-center gap-2 text-sm",
          STATUS_TONE_CLASS.ok,
        )}
      >
        <CircleCheck className="h-4 w-4" />
        {t("transcoding.expert.testPassed", {
          machine: test.machine,
          frames: numbers.frames,
          seconds: numbers.seconds,
        })}
      </p>
    );
  }
  const reason = test.state === "done" ? test.result.reason : null;
  const expertRefusal =
    test.state === "done" && reason
      ? transcodeExpertRefusalMessage(reason, test.result, t)
      : null;
  const message =
    test.state === "failed"
      ? test.message
      : (expertRefusal ??
        (reason && Object.hasOwn(TRANSCODE_REFUSAL_KEYS, reason)
          ? t(TRANSCODE_REFUSAL_KEYS[reason])
          : t("transcoding.expert.testFailed", { machine: test.machine })));
  const output = test.state === "done" ? test.result.errorOutput : null;
  return (
    <div className="space-y-2">
      <p className="inline-flex items-center gap-2 text-sm text-destructive">
        <CircleX className="h-4 w-4" />
        {message}
      </p>
      {output ? (
        <pre className="max-h-64 overflow-auto rounded-md border border-[var(--scry-border3)] bg-[var(--scry-inset)] p-3 font-mono text-xs whitespace-pre-wrap text-[var(--scry-ink2)] [overflow-wrap:anywhere]">
          {output}
        </pre>
      ) : null}
    </div>
  );
}
