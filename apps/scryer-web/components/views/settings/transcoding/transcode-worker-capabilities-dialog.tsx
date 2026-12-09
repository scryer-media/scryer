import { TriangleAlert } from "lucide-react";
import { useEffect, useState, type ReactNode } from "react";
import { useClient } from "urql";
import { LoadingMark } from "@/components/common/loading-mark";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useGlobalStatus } from "@/lib/context/global-status-context";
import { useTranslate } from "@/lib/context/translate-context";
import {
  transcodeSshHostCapabilitiesQuery,
  transcodeWorkerCapabilitiesQuery,
  type TranscodeSshHost,
  type TranscodeWorker,
  type TranscodeWorkerCapabilities,
  type TranscodeWorkerCodec,
  type TranscodeWorkerGpuVendor,
  type TranscodeWorkerHardwareFamily,
  type TranscodeWorkerLibVersion,
} from "@/lib/graphql/transcoding";
import { selectorId } from "@/lib/utils/dom-ids";
import { transcodeErrorMessage } from "@/lib/utils/transcode-error-message";

type WorkerCapabilitiesResult = {
  transcodeWorkerCapabilities?: TranscodeWorkerCapabilities | null;
};

type SshHostCapabilitiesResult = {
  transcodeSshHostProbe?: {
    capabilities: TranscodeWorkerCapabilities | null;
  } | null;
};

const pickWorkerCapabilities = (data: WorkerCapabilitiesResult | undefined) =>
  data?.transcodeWorkerCapabilities ?? null;

const pickSshHostCapabilities = (data: SshHostCapabilitiesResult | undefined) =>
  data?.transcodeSshHostProbe?.capabilities ?? null;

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

const SECTION_TITLE_CLASS =
  "text-[11px] font-semibold uppercase tracking-wide text-muted-foreground";
const TERM_CLASS = "text-xs text-muted-foreground";
const SUMMARY_CLASS = "cursor-pointer text-sm text-foreground";

function libVersion(version: TranscodeWorkerLibVersion | null): string | null {
  return version ? `${version.major}.${version.minor}.${version.micro}` : null;
}

function pciId(id: number | null): string | null {
  return id === null ? null : id.toString(16).padStart(4, "0");
}

function Section({
  id,
  title,
  children,
}: {
  id: string;
  title: string;
  children: ReactNode;
}) {
  return (
    <section id={id} className="space-y-2">
      <h3 className={SECTION_TITLE_CLASS}>{title}</h3>
      {children}
    </section>
  );
}

/** A term and its value, or nothing when the value is empty. */
function Term({ label, value }: { label: string; value: string | null }) {
  if (!value) return null;
  return (
    <div className="min-w-0">
      <span className={TERM_CLASS}>{label}: </span>
      <span className="break-words text-sm text-foreground">{value}</span>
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
              <span className="font-mono text-foreground">{codec.name}</span>
              {codec.hardware ? (
                <Badge tone="info">{hardwareLabel}</Badge>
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
 * only when the dialog opens.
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
      pick={pickWorkerCapabilities}
      onClose={onClose}
    />
  );
}

/**
 * What an SSH host's ffmpeg reported when it was last tested, read only when
 * the dialog opens.
 */
export function TranscodeSshHostCapabilitiesDialog({
  host,
  onClose,
}: {
  host: TranscodeSshHost;
  onClose: () => void;
}) {
  const t = useTranslate();
  return (
    <TranscodeCapabilitiesDialog
      name={host.name}
      help={t("transcoding.sshHosts.capabilitiesHelp")}
      query={transcodeSshHostCapabilitiesQuery}
      variableName="sshHostId"
      id={host.id}
      pick={pickSshHostCapabilities}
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
  pick,
  onClose,
}: {
  name: string;
  help: string;
  query: string;
  variableName: string;
  id: string;
  pick: (data: Result | undefined) => TranscodeWorkerCapabilities | null;
  onClose: () => void;
}) {
  const t = useTranslate();
  const client = useClient();
  const setGlobalStatus = useGlobalStatus();
  const [loading, setLoading] = useState(true);
  const [capabilities, setCapabilities] =
    useState<TranscodeWorkerCapabilities | null>(null);

  useEffect(() => {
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
  }, [client, id, pick, query, setGlobalStatus, t, variableName]);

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
    if (loading) {
      return (
        <div className="flex items-center gap-2 text-sm text-muted-foreground">
          <LoadingMark className="h-4 w-4" />
          {t("label.loading")}
        </div>
      );
    }
    if (!capabilities) {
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
      <div className="space-y-5">
        {ffmpeg.unavailable.length > 0 ? (
          <p
            id="settings-transcoding-capabilities-unavailable"
            className="flex items-start gap-2 text-sm text-[var(--scry-warning-text,inherit)]"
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
              <ul className="grid gap-x-4 text-xs sm:grid-cols-2">
                {build.libraries.map((library) => {
                  const built = libVersion(library.built);
                  const linked = libVersion(library.linked);
                  return (
                    <li key={library.name} className="font-mono">
                      <span className="text-foreground">{library.name}</span>{" "}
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
              <pre className="mt-1 max-h-48 overflow-auto whitespace-pre-wrap break-words rounded bg-muted p-2 font-mono text-xs text-foreground">
                {build.configuration.join("\n")}
              </pre>
            </details>
          ) : null}
        </Section>

        <Section
          id="settings-transcoding-capabilities-video-encoders"
          title={t("transcoding.capabilities.videoEncoders")}
        >
          {ffmpeg.videoEncoders.length === 0 ? (
            <p className="text-sm text-muted-foreground">
              {t("transcoding.capabilities.videoEncodersEmpty")}
            </p>
          ) : (
            <ul className="space-y-2">
              {ffmpeg.videoEncoders.map((encoder) => (
                <li
                  key={encoder.name}
                  className="space-y-0.5 rounded-md border border-border p-2"
                >
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="font-mono text-sm text-foreground">
                      {encoder.name}
                    </span>
                    <Badge tone={encoder.hardware ? "info" : "neutral"}>
                      {encoder.hardware
                        ? hardwareLabel
                        : t("transcoding.capabilities.software")}
                    </Badge>
                  </div>
                  <Term
                    label={t("transcoding.capabilities.bitDepths")}
                    value={list(encoder.bitDepths.map(String))}
                  />
                  <Term
                    label={t("transcoding.capabilities.pixelFormats")}
                    value={list(encoder.pixelFormats)}
                  />
                  <Term
                    label={t("transcoding.capabilities.profiles")}
                    value={list(encoder.profiles)}
                  />
                  <Term
                    label={t("transcoding.capabilities.hardwareDevices")}
                    value={list(encoder.hardwareDevices)}
                  />
                </li>
              ))}
            </ul>
          )}
        </Section>

        <Section
          id="settings-transcoding-capabilities-gpus"
          title={t("transcoding.capabilities.gpus")}
        >
          {devices.length === 0 ? (
            <p className="text-sm text-muted-foreground">
              {t("transcoding.capabilities.gpusEmpty")}
            </p>
          ) : (
            <ul className="space-y-2">
              {devices.map((device) => {
                const ids =
                  device.vendorId !== null && device.deviceId !== null
                    ? `${pciId(device.vendorId)}:${pciId(device.deviceId)}`
                    : null;
                return (
                  <li
                    key={device.id}
                    className="space-y-0.5 rounded-md border border-border p-2"
                  >
                    <p className="text-sm text-foreground">
                      <span className="font-mono">{device.id}</span>
                      {" · "}
                      {vendor(device.vendor)}
                      {ids ? (
                        <span className="font-mono text-muted-foreground">
                          {` · ${ids}`}
                        </span>
                      ) : null}
                    </p>
                    <Term
                      label={t("transcoding.capabilities.driver")}
                      value={device.driver}
                    />
                    <Term
                      label={t("transcoding.capabilities.families")}
                      value={list(device.families.map(family))}
                    />
                    <Term
                      label={t("transcoding.capabilities.encodersPassed")}
                      value={list(device.encoders)}
                    />
                    <Term
                      label={t("transcoding.capabilities.decodersPassed")}
                      value={list(device.decoders)}
                    />
                  </li>
                );
              })}
            </ul>
          )}
        </Section>

        <Section
          id="settings-transcoding-capabilities-probes"
          title={t("transcoding.capabilities.probes")}
        >
          {probes.length === 0 ? (
            <p className="text-sm text-muted-foreground">
              {t("transcoding.capabilities.probesEmpty")}
            </p>
          ) : (
            <ul className="space-y-1 text-sm">
              {probes.map((probe, index) => (
                <li
                  key={`${probe.kind}-${probe.name}-${probe.family}-${probe.device ?? ""}-${index}`}
                  data-failure={probe.failure ?? undefined}
                  className="flex flex-wrap items-center gap-2"
                >
                  <Badge tone={probe.failure ? "warning" : "positive"}>
                    {probe.failure
                      ? t("transcoding.capabilities.probeFailed")
                      : t("transcoding.capabilities.probePassed")}
                  </Badge>
                  <span className="text-muted-foreground">
                    {probe.kind === "UNKNOWN"
                      ? t("label.unknown")
                      : t(`transcoding.capabilities.probeKind.${probe.kind}`)}
                  </span>
                  <span className="font-mono text-foreground">
                    {probe.name}
                  </span>
                  <span className="text-muted-foreground">
                    {[family(probe.family), probe.device]
                      .filter(Boolean)
                      .join(" · ")}
                  </span>
                  {probe.failure ? (
                    <span className="text-[var(--scry-warning-text,inherit)]">
                      {t(
                        `transcoding.capabilities.probeFailure.${probe.failure}`,
                      )}
                    </span>
                  ) : null}
                </li>
              ))}
            </ul>
          )}
        </Section>

        <Section
          id="settings-transcoding-capabilities-hwaccels"
          title={t("transcoding.capabilities.hwaccels")}
        >
          <p className="break-words font-mono text-xs text-foreground">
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
        className="max-h-[85vh] overflow-y-auto sm:max-w-3xl"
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
