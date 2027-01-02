import { useInstanceFeatures } from "@/lib/context/instance-features-context";
import { useSubsystemOffered } from "@/lib/subsystems/use-subsystems";

/**
 * Whether transcoding is offered as a choice: its settings, its route
 * commands, a quality profile's transcoding choice, a lifecycle rule's
 * transcode action and a disc pick in manual import. It is offered unless the
 * server's host turned it off with `SCRYER_DISABLE_TRANSCODING` or an
 * administrator hid it for the instance; this is the one place that decides
 * it.
 * Records of past transcoding stay visible either way.
 */
export function useTranscodingAvailable(): boolean {
  const offered = useSubsystemOffered("TRANSCODING");
  const { transcodingDisabledByEnvironment } = useInstanceFeatures();
  return offered && !transcodingDisabledByEnvironment;
}

/** Whether the server turned transcoding off through its environment. */
export function useTranscodingDisabledByEnvironment(): boolean {
  return useInstanceFeatures().transcodingDisabledByEnvironment;
}
