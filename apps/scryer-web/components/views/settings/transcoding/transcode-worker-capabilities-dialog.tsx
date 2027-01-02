import { TriangleAlert } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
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
import {
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableRow,
} from "@/components/ui/table";
import {
  SECTION_FRAME_CLASS,
  SECTION_TABLE_ROW_CLASS,
  STATUS_TONE_CLASS,
  SectionTableHead,
  SectionTableHeadRow,
} from "@/components/views/settings/transcoding/transcode-section-card";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  transcodeWorkerCapabilitiesQuery,
  type TranscodeWorker,
  type TranscodeWorkerCapabilities,
  type TranscodeWorkerCodec,
  type TranscodeWorkerGpuVendor,
  type TranscodeWorkerHardwareFamily,
  type TranscodeWorkerLibVersion,
} from "@/lib/graphql/transcoding";
import { cn } from "@/lib/utils";
import { selectorId } from "@/lib/utils/dom-ids";
import {
  transcodeErrorMessage,
  transcodeWorkerHealthMessage,
} from "@/lib/utils/transcode-error-message";
import {
  TRANSCODE_WORKER_PROBING,
  workerCapabilitiesStanding,
  type WorkerCapabilitiesStanding,
} from "@/lib/utils/transcode-worker-state";

type WorkerCapabilitiesResult = {
  transcodeWorkerCapabilities?: TranscodeWorkerCapabilities | null;
};

const pickWorkerCapabilities = (data: WorkerCapabilitiesResult | undefined) =>
  data?.transcodeWorkerCapabilities ?? null;

/** Product names, shown as they are in every language. */
const VENDOR_NAMES: Partial<Record<TranscodeWorkerGpuVendor, string>> = {
  INTEL: "Intel",
  AMD: "AMD",
  NVIDIA: "NVIDIA",
  APPLE: "Apple",
  QUALCOMM: "Qualcomm",
  ARM: "Arm",
};

/** Product names, shown as they are in every language. */
const FAMILY_NAMES: Partial<Record<TranscodeWorkerHardwareFamily, string>> = {
  VAAPI: "VA-API",
  QSV: "Quick Sync",
  NVENC: "NVENC",
  VIDEOTOOLBOX: "VideoToolbox",
  VULKAN: "Vulkan",
  AMF: "AMF",
};

const TERM_CLASS = "text-xs text-muted-foreground";
const SUMMARY_CLASS = "cursor-pointer text-sm text-[var(--scry-ink2)]";
/** A cell holding a list of names, which wraps rather than widening. */
const LIST_CELL_CLASS =
  "whitespace-normal break-words font-mono text-xs text-[var(--scry-ink2)]";

function libVersion(version: TranscodeWorkerLibVersion | null): string | null {
  return version ? `${version.major}.${version.minor}.${version.micro}` : null;
}

function pciId(id: number | null): string | null {
  return id === null ? null : id.toString(16).padStart(4, "0");
}

/**
 * One part of the report, framed with its title in a header bar. A table
 * fills the frame; anything else sits in its padded body.
 */
function Section({
  id,
  title,
  table = false,
  children,
}: {
  id: string;
  title: string;
  table?: boolean;
  children: ReactNode;
}) {
  return (
    <section id={id} className={SECTION_FRAME_CLASS}>
      <h3 className="border-b border-[var(--scry-border3)] bg-[var(--scry-inset)] px-4 py-2 text-sm font-semibold text-[var(--scry-ink2)]">
        {title}
      </h3>
      {table ? children : <div className="space-y-2 p-4">{children}</div>}
    </section>
  );
}

/** A section's line when it has nothing to list. */
function EmptyRow({ columns, text }: { columns: number; text: string }) {
  return (
    <TableRow className={SECTION_TABLE_ROW_CLASS}>
      <TableCell colSpan={columns} className="text-muted-foreground">
        {text}
      </TableCell>
    </TableRow>
  );
}

/** A term and its value, or nothing when the value is empty. */
function Term({ label, value }: { label: string; value: string | null }) {
  if (!value) return null;
  return (
    <div className="min-w-0">
      <span className={TERM_CLASS}>{label}: </span>
      <span className="break-words text-sm text-[var(--scry-ink2)]">
        {value}
      </span>
    </div>
  );
}

/** A collapsed list of names, opened on demand. */
function NameList({
  id,
  label,
  names,
}: {
  id: string;
  label: string;
  names: string[];
}) {
  return (
    <details id={id} className="text-sm">
      <summary className={SUMMARY_CLASS}>{label}</summary>
      {names.length > 0 ? (
        <p className="mt-1 max-h-48 overflow-auto break-words font-mono text-xs text-muted-foreground">
          {names.join(", ")}
        </p>
      ) : null}
    </details>
  );
}

/** A collapsed list of codecs with ffmpeg's description of each. */
function CodecList({
  id,
  label,
  codecs,
  hardwareLabel,
}: {
  id: string;
  label: string;
  codecs: TranscodeWorkerCodec[];
  hardwareLabel: string;
}) {
  return (
    <details id={id} className="text-sm">
      <summary className={SUMMARY_CLASS}>{label}</summary>
      {codecs.length > 0 ? (
        <ul className="mt-1 max-h-64 space-y-0.5 overflow-auto text-xs">
          {codecs.map((codec) => (
            <li key={codec.name} className="flex flex-wrap items-center gap-2">
              <span className="font-mono text-[var(--scry-ink2)]">
                {codec.name}
              </span>
              {codec.hardware ? (
                <span className="text-[var(--scry-accent-text)]">
                  {hardwareLabel}
                </span>
              ) : null}
              <span className="text-muted-foreground">{codec.description}</span>
            </li>
          ))}
        </ul>
      ) : null}
    </details>
  );
}

/**
 * What one worker's ffmpeg and hardware reported at its last check-in, read
 * only when the dialog opens, or once its first tests end while it is open.
 */
export function TranscodeWorkerCapabilitiesDialog({
  worker,
  onClose,
}: {
  worker: TranscodeWorker;
  onClose: () => void;
}) {
  const t = useTranslate();
  return (
    <TranscodeCapabilitiesDialog
      name={worker.name}
      help={t("transcoding.capabilities.help")}
      query={transcodeWorkerCapabilitiesQuery}
      variableName="workerId"
      id={worker.id}
      standing={workerCapabilitiesStanding(worker)}
      pick={pickWorkerCapabilities}
      onClose={onClose}
    />
  );
}

function TranscodeCapabilitiesDialog<Result>({
  name,
  help,
  query,
  variableName,
  id,
  standing,
  pick,
  onClose,
}: {
  name: string;
  help: string;
  query: string;
  variableName: string;
  id: string;
  standing: WorkerCapabilitiesStanding;
  pick: (data: Result | undefined) => TranscodeWorkerCapabilities | null;
  onClose: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [loading, setLoading] = useState(true);
  const [capabilities, setCapabilities] =
    useState<TranscodeWorkerCapabilities | null>(null);

  const reported = standing === "REPORTED";
  useEffect(() => {
    if (!reported) return;
    let cancelled = false;
    void (async () => {
      try {
        const { data, error } = await client
          .query<Result>(
            query,
            { [variableName]: id },
            { requestPolicy: "network-only" },
          )
          .toPromise();
        if (error) throw error;
        if (cancelled) return;
        setCapabilities(pick(data));
      } catch (error) {
        if (cancelled) return;
        setGlobalStatus(
          transcodeErrorMessage(error, t, t("status.failedToLoad")),
          { level: "ERROR" },
        );
      } finally {
        if (!cancelled) setLoading(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [client, id, pick, query, reported, setGlobalStatus, t, variableName]);

  const family = (value: TranscodeWorkerHardwareFamily) =>
    FAMILY_NAMES[value] ?? t("label.unknown");
  const vendor = (value: TranscodeWorkerGpuVendor) =>
    VENDOR_NAMES[value] ??
    (value === "VIRTIO"
      ? t("transcoding.capabilities.vendor.virtio")
      : t("label.unknown"));
  const hardwareLabel = t("transcoding.capabilities.hardware");
  const list = (values: string[]) =>
    values.length > 0 ? values.join(", ") : null;

  const body = (() => {
    if (standing === "CHECKING") {
      return (
        <div
          id="settings-transcoding-capabilities-checking"
          data-code={TRANSCODE_WORKER_PROBING}
          role="status"
          className="flex items-start gap-2 text-sm text-muted-foreground"
        >
          <LoadingMark className="mt-0.5 h-4 w-4 shrink-0" />
          {transcodeWorkerHealthMessage(TRANSCODE_WORKER_PROBING, t)}
        </div>
      );
    }
    if (reported && loading) {
      return (
        <div className="flex items-center gap-2 text-sm text-muted-foreground">
          <LoadingMark className="h-4 w-4" />
          {t("label.loading")}
        </div>
      );
    }
    if (!reported || !capabilities) {
      return (
        <p
          id="settings-transcoding-capabilities-none"
          className="text-sm text-muted-foreground"
        >
          {t("transcoding.capabilities.none")}
        </p>
      );
    }
    const { ffmpeg, hwaccels, devices, probes } = capabilities;
    const build = ffmpeg.build;
    return (
      <div className="space-y-4">
        {ffmpeg.unavailable.length > 0 ? (
          <p
            id="settings-transcoding-capabilities-unavailable"
            className={cn(
              "flex items-start gap-2 text-sm",
              STATUS_TONE_CLASS.warn,
            )}
          >
            <TriangleAlert
              className="mt-0.5 h-4 w-4 shrink-0"
              aria-hidden="true"
            />
            {t("transcoding.capabilities.unavailable", {
              listings: ffmpeg.unavailable
                .map((listing) =>
                  t(`transcoding.capabilities.listing.${listing}`),
                )
                .join(", "),
            })}
          </p>
        ) : null}

        <Section
          id="settings-transcoding-capabilities-build"
          title={t("transcoding.capabilities.build")}
        >
          <Term
            label={t("transcoding.capabilities.licence")}
            value={
              build.licence === "UNKNOWN"
                ? t("label.unknown")
                : t(`transcoding.capabilities.licence.${build.licence}`)
            }
          />
          <Term
            label={t("transcoding.capabilities.compiler")}
            value={build.compiler}
          />
          {build.libraries.length > 0 ? (
            <div className="space-y-0.5">
              <span className={TERM_CLASS}>
                {t("transcoding.capabilities.libraries")}
              </span>
              <ul className="grid grid-cols-1 gap-x-4 text-xs sm:grid-cols-2">
                {build.libraries.map((library) => {
                  const built = libVersion(library.built);
                  const linked = libVersion(library.linked);
                  return (
                    <li key={library.name} className="font-mono">
                      <span className="text-[var(--scry-ink2)]">
                        {library.name}
                      </span>{" "}
                      <span className="text-muted-foreground">
                        {built && linked && built !== linked
                          ? t("transcoding.capabilities.libraryBuiltLinked", {
                              built,
                              linked,
                            })
                          : (linked ?? built ?? t("label.unknown"))}
                      </span>
                    </li>
                  );
                })}
              </ul>
            </div>
          ) : null}
          {build.configuration.length > 0 ? (
            <details
              id="settings-transcoding-capabilities-configuration"
              className="text-sm"
            >
              <summary className={SUMMARY_CLASS}>
                {t("transcoding.capabilities.configuration", {
                  count: build.configuration.length,
                })}
              </summary>
              <pre className="mt-1 max-h-48 overflow-auto whitespace-pre-wrap break-words rounded-[8px] bg-[var(--scry-inset)] p-3 font-mono text-xs text-[var(--scry-ink2)]">
                {build.configuration.join("\n")}
              </pre>
            </details>
          ) : null}
        </Section>

        <Section
          id="settings-transcoding-capabilities-video-encoders"
          title={t("transcoding.capabilities.videoEncoders")}
          table
        >
          <Table stacked>
            <TableHeader>
              <SectionTableHeadRow>
                <SectionTableHead>{t("label.name")}</SectionTableHead>
                <SectionTableHead>{t("label.type")}</SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.capabilities.bitDepths")}
                </SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.capabilities.pixelFormats")}
                </SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.capabilities.profiles")}
                </SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.capabilities.hardwareDevices")}
                </SectionTableHead>
              </SectionTableHeadRow>
            </TableHeader>
            <TableBody>
              {ffmpeg.videoEncoders.length === 0 ? (
                <EmptyRow
                  columns={6}
                  text={t("transcoding.capabilities.videoEncodersEmpty")}
                />
              ) : (
                ffmpeg.videoEncoders.map((encoder) => (
                  <TableRow
                    key={encoder.name}
                    className={SECTION_TABLE_ROW_CLASS}
                  >
                    <TableCell className="align-top font-mono text-sm text-[var(--scry-ink2)]">
                      {encoder.name}
                    </TableCell>
                    <TableCell
                      data-label={t("label.type")}
                      className={cn(
                        "align-top",
                        encoder.hardware
                          ? "text-[var(--scry-accent-text)]"
                          : STATUS_TONE_CLASS.muted,
                      )}
                    >
                      {encoder.hardware
                        ? hardwareLabel
                        : t("transcoding.capabilities.software")}
                    </TableCell>
                    <TableCell
                      data-label={t("transcoding.capabilities.bitDepths")}
                      className={cn("align-top", LIST_CELL_CLASS)}
                    >
                      {list(encoder.bitDepths.map(String))}
                    </TableCell>
                    <TableCell
                      data-label={t("transcoding.capabilities.pixelFormats")}
                      className={cn("align-top", LIST_CELL_CLASS)}
                    >
                      {list(encoder.pixelFormats)}
                    </TableCell>
                    <TableCell
                      data-label={t("transcoding.capabilities.profiles")}
                      className={cn("align-top", LIST_CELL_CLASS)}
                    >
                      {list(encoder.profiles)}
                    </TableCell>
                    <TableCell
                      data-label={t("transcoding.capabilities.hardwareDevices")}
                      className={cn("align-top", LIST_CELL_CLASS)}
                    >
                      {list(encoder.hardwareDevices)}
                    </TableCell>
                  </TableRow>
                ))
              )}
            </TableBody>
          </Table>
        </Section>

        <Section
          id="settings-transcoding-capabilities-gpus"
          title={t("transcoding.capabilities.gpus")}
          table
        >
          <Table stacked>
            <TableHeader>
              <SectionTableHeadRow>
                <SectionTableHead>{t("label.name")}</SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.capabilities.driver")}
                </SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.capabilities.families")}
                </SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.capabilities.encodersPassed")}
                </SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.capabilities.decodersPassed")}
                </SectionTableHead>
              </SectionTableHeadRow>
            </TableHeader>
            <TableBody>
              {devices.length === 0 ? (
                <EmptyRow
                  columns={5}
                  text={t("transcoding.capabilities.gpusEmpty")}
                />
              ) : (
                devices.map((device) => {
                  const ids =
                    device.vendorId !== null && device.deviceId !== null
                      ? `${pciId(device.vendorId)}:${pciId(device.deviceId)}`
                      : null;
                  return (
                    <TableRow
                      key={device.id}
                      className={SECTION_TABLE_ROW_CLASS}
                    >
                      <TableCell className="whitespace-normal align-top text-sm text-[var(--scry-ink2)]">
                        <span className="font-mono">{device.id}</span>
                        <span className="block text-xs text-muted-foreground">
                          {vendor(device.vendor)}
                          {ids ? (
                            <span className="font-mono">{` · ${ids}`}</span>
                          ) : null}
                        </span>
                      </TableCell>
                      <TableCell
                        data-label={t("transcoding.capabilities.driver")}
                        className={cn("align-top", LIST_CELL_CLASS)}
                      >
                        {device.driver}
                      </TableCell>
                      <TableCell
                        data-label={t("transcoding.capabilities.families")}
                        className="whitespace-normal align-top text-sm text-[var(--scry-ink2)]"
                      >
                        {list(device.families.map(family))}
                      </TableCell>
                      <TableCell
                        data-label={t(
                          "transcoding.capabilities.encodersPassed",
                        )}
                        className={cn("align-top", LIST_CELL_CLASS)}
                      >
                        {list(device.encoders)}
                      </TableCell>
                      <TableCell
                        data-label={t(
                          "transcoding.capabilities.decodersPassed",
                        )}
                        className={cn("align-top", LIST_CELL_CLASS)}
                      >
                        {list(device.decoders)}
                      </TableCell>
                    </TableRow>
                  );
                })
              )}
            </TableBody>
          </Table>
        </Section>

        <Section
          id="settings-transcoding-capabilities-probes"
          title={t("transcoding.capabilities.probes")}
          table
        >
          <Table stacked>
            <TableHeader>
              <SectionTableHeadRow>
                <SectionTableHead>{t("label.status")}</SectionTableHead>
                <SectionTableHead>{t("label.type")}</SectionTableHead>
                <SectionTableHead>{t("label.name")}</SectionTableHead>
                <SectionTableHead>
                  {t("transcoding.capabilities.families")}
                </SectionTableHead>
              </SectionTableHeadRow>
            </TableHeader>
            <TableBody>
              {probes.length === 0 ? (
                <EmptyRow
                  columns={4}
                  text={t("transcoding.capabilities.probesEmpty")}
                />
              ) : (
                probes.map((probe, index) => (
                  <TableRow
                    key={`${probe.kind}-${probe.name}-${probe.family}-${probe.device ?? ""}-${index}`}
                    data-failure={probe.failure ?? undefined}
                    className={SECTION_TABLE_ROW_CLASS}
                  >
                    <TableCell className="whitespace-normal align-top">
                      <span
                        className={
                          probe.failure
                            ? STATUS_TONE_CLASS.warn
                            : STATUS_TONE_CLASS.ok
                        }
                      >
                        {probe.failure
                          ? t("transcoding.capabilities.probeFailed")
                          : t("transcoding.capabilities.probePassed")}
                      </span>
                      {probe.failure ? (
                        <span className="block text-xs text-muted-foreground">
                          {t(
                            `transcoding.capabilities.probeFailure.${probe.failure}`,
                          )}
                        </span>
                      ) : null}
                    </TableCell>
                    <TableCell
                      data-label={t("label.type")}
                      className="align-top text-muted-foreground"
                    >
                      {probe.kind === "UNKNOWN"
                        ? t("label.unknown")
                        : t(`transcoding.capabilities.probeKind.${probe.kind}`)}
                    </TableCell>
                    <TableCell
                      data-label={t("label.name")}
                      className="align-top font-mono text-[var(--scry-ink2)]"
                    >
                      {probe.name}
                    </TableCell>
                    <TableCell
                      data-label={t("transcoding.capabilities.families")}
                      className="whitespace-normal align-top text-muted-foreground"
                    >
                      {[family(probe.family), probe.device]
                        .filter(Boolean)
                        .join(" · ")}
                    </TableCell>
                  </TableRow>
                ))
              )}
            </TableBody>
          </Table>
        </Section>

        <Section
          id="settings-transcoding-capabilities-hwaccels"
          title={t("transcoding.capabilities.hwaccels")}
        >
          <p className="break-words font-mono text-xs text-[var(--scry-ink2)]">
            {list(hwaccels) ?? t("label.none")}
          </p>
        </Section>

        <Section
          id="settings-transcoding-capabilities-listings"
          title={t("transcoding.capabilities.listings")}
        >
          <CodecList
            id="settings-transcoding-capabilities-decoders"
            label={t("transcoding.capabilities.decoders", {
              count: ffmpeg.decoders.length,
            })}
            codecs={ffmpeg.decoders}
            hardwareLabel={hardwareLabel}
          />
          <CodecList
            id="settings-transcoding-capabilities-encoders"
            label={t("transcoding.capabilities.encoders", {
              count: ffmpeg.encoders.length,
            })}
            codecs={ffmpeg.encoders}
            hardwareLabel={hardwareLabel}
          />
          {(
            [
              ["muxers", ffmpeg.muxers],
              ["demuxers", ffmpeg.demuxers],
              ["filters", ffmpeg.filters],
              ["bitstreamFilters", ffmpeg.bitstreamFilters],
              ["inputProtocols", ffmpeg.inputProtocols],
              ["outputProtocols", ffmpeg.outputProtocols],
            ] as const
          ).map(([listing, names]) => (
            <NameList
              key={listing}
              id={selectorId("settings-transcoding-capabilities", listing)}
              label={t(`transcoding.capabilities.${listing}`, {
                count: names.length,
              })}
              names={names}
            />
          ))}
        </Section>
      </div>
    );
  })();

  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
    >
      <DialogContent
        id="settings-transcoding-capabilities-dialog"
        className="sm:max-h-[85dvh] sm:max-w-4xl"
      >
        <DialogHeader>
          <DialogTitle>
            {t("transcoding.capabilities.title", { name })}
          </DialogTitle>
          <DialogDescription>{help}</DialogDescription>
        </DialogHeader>
        {body}
        <DialogFooter>
          <Button
            id="settings-transcoding-capabilities-done"
            type="button"
            onClick={onClose}
          >
            {t("label.close")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
