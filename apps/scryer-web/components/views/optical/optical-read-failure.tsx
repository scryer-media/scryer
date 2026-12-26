import { RotateCcw } from "lucide-react";
import { LoadingMark } from "@/components/common/loading-mark";
import { Button } from "@/components/ui/button";
import { RadioGroup, RadioGroupItem } from "@/components/ui/radio-group";
import { useTranslate } from "@/lib/context/translate-context";
import type {
  OpticalImport,
  OpticalReadCause,
  OpticalReaderKind,
} from "@/lib/graphql/optical";
import { selectorId } from "@/lib/utils/dom-ids";
import { opticalReasonMessage } from "@/lib/utils/optical-error-message";
import {
  opticalAttentionMessage,
  opticalReadStoppedAt,
} from "@/lib/utils/optical-import-status";
import { opticalReadCauseText } from "@/lib/utils/optical-read-cause";
import {
  type OpticalReadOutcome,
  opticalReadOutcome,
} from "@/lib/utils/optical-read-outcome";
import { opticalReaderOptions } from "@/lib/utils/optical-read-failure";

const READER_NAME_KEYS: Record<OpticalReaderKind, string> = {
  FREE_MKV: "optical.reader.freemkv",
  MAKE_MKV: "optical.reader.makemkv",
};

const AUTOMATIC = "AUTOMATIC";

/**
 * A read that stopped: what happened in plain words, each reader tried and
 * how it ended, the reader for the next read, and reading the disc again.
 * Nothing the disc held is lost; the read can simply run again, and one an
 * earlier read stands behind says that one can still be used.
 */
export function OpticalReadFailure({
  id,
  row,
  canReadAgain,
  canChooseReader,
  reading,
  choosing,
  onReadAgain,
  onChooseReader,
}: {
  id: string;
  row: Pick<
    OpticalImport,
    | "state"
    | "readPhase"
    | "titleId"
    | "readersTried"
    | "readerChoice"
    | "attentionCode"
    | "readDetail"
    | "readCause"
    | "readerReadBytes"
    | "readerTotalBytes"
    | "receivedBytes"
    | "totalBytes"
    | "earlierReadKept"
  >;
  canReadAgain: boolean;
  canChooseReader: boolean;
  /** A read again is being asked for. */
  reading: boolean;
  /** A reader choice is being saved. */
  choosing: boolean;
  onReadAgain: () => void;
  onChooseReader: (reader: OpticalReaderKind | null) => void;
}) {
  const t = useTranslate();
  const what =
    opticalAttentionMessage(row.attentionCode, t) ??
    t("optical.read.stoppedUnknown");
  // The bytes of a kept read are not how far the failed one got.
  const gotAsFar = row.earlierReadKept ? null : opticalReadStoppedAt(row, t);
  return (
    <section
      id={id}
      aria-live="polite"
      className="space-y-3 rounded-[12px] border border-[var(--scry-warning-border)] bg-[var(--scry-warning-bg)] p-3 text-sm"
    >
      <div className="space-y-1">
        <h3 className="font-medium text-[var(--scry-ink2)]">
          {t("optical.read.stoppedTitle")}
        </h3>
        <p id={selectorId(id, "what")} className="text-[var(--scry-ink2)]">
          {what}
        </p>
        {gotAsFar ? (
          <p id={selectorId(id, "got-as-far")} className="text-xs">
            {gotAsFar}
          </p>
        ) : null}
        <p className="text-xs text-muted-foreground">
          {row.earlierReadKept
            ? t("optical.read.earlierKept")
            : t("optical.read.nothingLost")}
        </p>
      </div>
      <OpticalReadOutcomeDetails id={id} outcome={opticalReadOutcome(row, t)} />
      <OpticalReadAgain
        id={id}
        row={row}
        canReadAgain={canReadAgain}
        canChooseReader={canChooseReader}
        reading={reading}
        choosing={choosing}
        onReadAgain={onReadAgain}
        onChooseReader={onChooseReader}
      />
    </section>
  );
}

/**
 * How a read ended, below its reason: the cause and its facts, how much of
 * the disc was read, and each of several readers tried. The worker's own
 * words stand in only where this client cannot name an end.
 */
export function OpticalReadOutcomeDetails({
  id,
  outcome,
}: {
  id: string;
  outcome: OpticalReadOutcome;
}) {
  const t = useTranslate();
  return (
    <>
      <OpticalReadCauseLine
        id={selectorId(id, "cause")}
        cause={outcome.cause}
      />
      {outcome.read ? (
        <p id={selectorId(id, "read")} className="text-xs">
          {outcome.read}
        </p>
      ) : null}
      {outcome.readers.length > 0 ? (
        <div className="space-y-1">
          <h4 className="text-xs font-medium text-muted-foreground">
            {t("optical.read.triedHeading")}
          </h4>
          <ul id={selectorId(id, "tried")} className="space-y-0.5 text-xs">
            {outcome.readers.map((tried, index) => (
              <li
                key={`${tried.reader}-${index}`}
                className="flex flex-wrap gap-x-2"
              >
                <span className="font-medium text-[var(--scry-ink2)]">
                  {t(READER_NAME_KEYS[tried.reader])}
                </span>
                <span className="text-muted-foreground">{tried.text}</span>
                <OpticalReadCauseLine
                  id={selectorId(id, "tried", String(index), "cause")}
                  cause={tried.cause}
                />
              </li>
            ))}
          </ul>
        </div>
      ) : null}
      {outcome.said ? (
        <OpticalWorkerSaid id={selectorId(id, "worker-said")}>
          {outcome.said}
        </OpticalWorkerSaid>
      ) : null}
    </>
  );
}

/** What ended a read or a reader and its facts; nothing when it is unknown. */
export function OpticalReadCauseLine({
  id,
  cause,
  factsOnly = false,
}: {
  id: string;
  cause: OpticalReadCause | null;
  /** What went wrong is said beside it: only the facts are shown. */
  factsOnly?: boolean;
}) {
  const t = useTranslate();
  const text = opticalReadCauseText(cause, t);
  if (!text || (factsOnly && text.facts.length === 0)) return null;
  return (
    <div id={id} className="w-full text-xs text-muted-foreground">
      {factsOnly ? null : <p>{text.sentences.join(" ")}</p>}
      {text.facts.length > 0 ? (
        <ul className="flex flex-wrap gap-x-3 break-all">
          {text.facts.map((fact) => (
            <li key={fact}>{fact}</li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}

/** The worker's own words on a read, as it said them: never translated. */
export function OpticalWorkerSaid({
  id,
  children,
}: {
  id: string;
  children: string;
}) {
  const t = useTranslate();
  return (
    <div id={id} className="space-y-1">
      <h4 className="text-xs font-medium text-muted-foreground">
        {t("optical.read.workerSaid")}
      </h4>
      <p
        dir="ltr"
        className="max-h-32 overflow-y-auto font-mono text-xs break-words whitespace-pre-line text-muted-foreground"
      >
        {children}
      </p>
    </div>
  );
}

/** The reader for the next read, and reading the disc again. */
export function OpticalReadAgain({
  id,
  row,
  canReadAgain,
  canChooseReader,
  reading,
  choosing,
  onReadAgain,
  onChooseReader,
}: {
  id: string;
  row: Pick<
    OpticalImport,
    "state" | "readPhase" | "readersTried" | "readerChoice"
  >;
  canReadAgain: boolean;
  canChooseReader: boolean;
  /** A read again is being asked for. */
  reading: boolean;
  /** A reader choice is being saved. */
  choosing: boolean;
  onReadAgain: () => void;
  onChooseReader: (reader: OpticalReaderKind | null) => void;
}) {
  const t = useTranslate();
  const options = opticalReaderOptions(row);
  return (
    <>
      {canChooseReader ? (
        <fieldset className="space-y-2">
          <legend className="mb-1 text-xs font-medium text-muted-foreground">
            {t("optical.read.readerLabel")}
          </legend>
          <RadioGroup
            id={selectorId(id, "reader")}
            className="gap-2"
            value={row.readerChoice ?? AUTOMATIC}
            disabled={choosing}
            onValueChange={(value) =>
              onChooseReader(
                value === AUTOMATIC ? null : (value as OpticalReaderKind),
              )
            }
          >
            {options.map((option) => {
              const value = option.reader ?? AUTOMATIC;
              const optionId = selectorId(id, "reader", value.toLowerCase());
              const disabledWhy = option.unavailable
                ? opticalReasonMessage(option.unavailable, t)
                : null;
              return (
                <div key={value} className="flex items-start gap-2">
                  <RadioGroupItem
                    id={optionId}
                    value={value}
                    disabled={option.unavailable !== null}
                    className="mt-0.5"
                  />
                  <label htmlFor={optionId} className="min-w-0 space-y-0.5">
                    <span className="block text-[var(--scry-ink2)]">
                      {option.reader
                        ? t(READER_NAME_KEYS[option.reader])
                        : t("optical.read.readerAutomatic")}
                    </span>
                    <span className="block text-xs text-muted-foreground">
                      {disabledWhy ??
                        (option.reader
                          ? t("optical.read.readerAlone")
                          : t("optical.read.readerAutomaticHelp"))}
                    </span>
                    {option.reader !== "FREE_MKV" ? (
                      <span className="block text-xs text-muted-foreground">
                        {t("optical.reader.makemkvNetwork")}
                      </span>
                    ) : null}
                  </label>
                </div>
              );
            })}
          </RadioGroup>
        </fieldset>
      ) : null}
      {canReadAgain ? (
        <div className="flex justify-end">
          <Button
            id={selectorId(id, "read-again")}
            type="button"
            variant="primary"
            size="sm"
            disabled={reading || choosing}
            onClick={onReadAgain}
          >
            {reading ? (
              <LoadingMark className="h-3.5 w-3.5" />
            ) : (
              <RotateCcw aria-hidden="true" />
            )}
            {t("optical.read.again")}
          </Button>
        </div>
      ) : null}
    </>
  );
}
