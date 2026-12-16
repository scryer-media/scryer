import { CircleCheck, CircleX, Play } from "lucide-react";
import { useEffect, useState } from "react";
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
  testTranscodeArgumentsMutation,
  transcodeCommandPreviewQuery,
  transcodeTestMachinesQuery,
  type TranscodeArgumentsTest,
  type TranscodeCommandSegment,
  type TranscodeExpert,
  type TranscodeTestMachineKind,
} from "@/lib/graphql/transcoding";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  TRANSCODE_REFUSAL_KEYS,
  transcodeErrorMessage,
} from "@/lib/utils/transcode-error-message";

/** How long typing has to pause before the command line is asked for again. */
const PREVIEW_DEBOUNCE_MS = 400;

type TestMachine = {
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

type Preview =
  | { state: "loading" }
  | { state: "ready"; segments: TranscodeCommandSegment[] }
  | { state: "refused"; message: string };

type TestOutcome =
  | { state: "running"; machine: string }
  | { state: "done"; machine: string; result: TranscodeArgumentsTest }
  | { state: "failed"; machine: string; message: string };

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
  const [preview, setPreview] = useState<Preview>({ state: "loading" });
  const [machines, setMachines] = useState<TestMachine[] | null>(null);
  const [machine, setMachine] = useState<string>("");
  const [test, setTest] = useState<TestOutcome | null>(null);
  const { videoArguments, audioArguments } = expert;

  useEffect(() => {
    let current = true;
    setPreview({ state: "loading" });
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
          if (!current) return;
          if (error) {
            setPreview({
              state: "refused",
              message: transcodeErrorMessage(
                error,
                t,
                t("status.failedToLoad"),
              ),
            });
            return;
          }
          setPreview({
            state: "ready",
            segments: data?.transcodeCommandPreview?.segments ?? [],
          });
        });
    }, PREVIEW_DEBOUNCE_MS);
    return () => {
      current = false;
      window.clearTimeout(timer);
    };
  }, [client, t, videoArguments, audioArguments]);

  useEffect(() => {
    let current = true;
    void client
      .query<MachinesResult>(
        transcodeTestMachinesQuery,
        {},
        { requestPolicy: "network-only" },
      )
      .toPromise()
      .then(({ data }) => {
        if (!current) return;
        const found: TestMachine[] = [];
        if (data?.transcodeManagedFfmpeg?.enabled) {
          found.push({
            value: "SCRYER_FFMPEG",
            kind: "SCRYER_FFMPEG",
            id: null,
            name: t("transcoding.expert.scryerFfmpeg"),
          });
        }
        for (const host of data?.transcodeSshHosts ?? []) {
          if (!host.isEnabled) continue;
          found.push({
            value: `SSH_HOST:${host.id}`,
            kind: "SSH_HOST",
            id: host.id,
            name: host.name,
          });
        }
        for (const worker of data?.transcodeWorkers?.workers ?? []) {
          if (!worker.connected) continue;
          found.push({
            value: `REMOTE_WORKER:${worker.id}`,
            kind: "REMOTE_WORKER",
            id: worker.id,
            name: worker.name,
          });
        }
        setMachines(found);
        setMachine((chosen) =>
          found.some((entry) => entry.value === chosen)
            ? chosen
            : (found[0]?.value ?? ""),
        );
      });
    return () => {
      current = false;
    };
  }, [client, t]);

  const runTest = async () => {
    const chosen = machines?.find((entry) => entry.value === machine);
    if (!chosen) return;
    setTest({ state: "running", machine: chosen.name });
    try {
      const { data, error } = await client
        .mutation<{ testTranscodeArguments?: TranscodeArgumentsTest | null }>(
          testTranscodeArgumentsMutation,
          {
            expert: { videoArguments, audioArguments },
            machine: { kind: chosen.kind, id: chosen.id },
          },
        )
        .toPromise();
      if (error) throw error;
      const result = data?.testTranscodeArguments;
      if (!result) throw new Error("no result");
      setTest({ state: "done", machine: chosen.name, result });
    } catch (error) {
      setTest({
        state: "failed",
        machine: chosen.name,
        message: transcodeErrorMessage(error, t, t("status.failedToUpdate")),
      });
    }
  };

  const testId = selectorId(idPrefix, "test");

  return (
    <div className="overflow-hidden rounded-[12px] border border-[var(--scry-line2)] bg-[var(--scry-card2)]">
      <div className="px-4 py-3 text-sm font-semibold text-[var(--scry-ink2)]">
        {t("transcoding.expert.commandLine")}
      </div>
      <pre
        id={selectorId(idPrefix, "command")}
        className="m-0 min-h-[3.25rem] border-t border-[var(--scry-border3)] bg-[var(--scry-inset)] p-4 font-mono text-xs leading-[1.7] whitespace-pre-wrap text-[var(--scry-ink2)] [overflow-wrap:anywhere]"
      >
        {preview.state === "loading" ? (
          <LoadingMark className="h-4 w-4" />
        ) : preview.state === "refused" ? (
          <span role="status" className="font-sans text-sm text-destructive">
            {preview.message}
          </span>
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
      <div className="flex flex-wrap items-center gap-3 border-t border-[var(--scry-border3)] px-4 py-3">
        {machines === null ? (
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
                preview.state === "refused"
              }
              onClick={() => void runTest()}
            >
              {test?.state === "running" ? (
                <LoadingMark className="h-4 w-4" />
              ) : (
                <Play className="h-4 w-4" />
              )}
              {t("transcoding.expert.test")}
            </Button>
          </>
        )}
        {/* Always present, so a result is announced when it arrives. */}
        <div
          id={selectorId(testId, "result")}
          role="status"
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

function TestResult({ test }: { test: TestOutcome }) {
  const t = useTranslate();
  if (test.state === "running") return null;
  if (test.state === "done" && test.result.passed) {
    return (
      <p className="inline-flex items-center gap-2 text-sm text-[var(--scry-success-text-soft)]">
        <CircleCheck className="h-4 w-4" />
        {t("transcoding.expert.testPassed", {
          machine: test.machine,
          frames: test.result.frames ?? 0,
          seconds: (test.result.seconds ?? 0).toFixed(1),
        })}
      </p>
    );
  }
  const reason = test.state === "done" ? test.result.reason : null;
  const message =
    test.state === "failed"
      ? test.message
      : reason && Object.hasOwn(TRANSCODE_REFUSAL_KEYS, reason)
        ? t(TRANSCODE_REFUSAL_KEYS[reason])
        : t("transcoding.expert.testFailed", { machine: test.machine });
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
