import { useInstanceFeatures } from "@/lib/context/instance-features-context";

/**
 * Whether transcoding is offered as a choice: its settings, its route
 * commands, a quality profile's transcoding choice, a lifecycle rule's
 * transcode action and a disc pick in manual import. It is offered unless the
 * server's host turned it off with `SCRYER_DISABLE_TRANSCODING`; this is the
 * one place that decides it.
 * Records of past transcoding stay visible either way.
 */
export function useTranscodingAvailable(): boolean {
  return !useInstanceFeatures().transcodingDisabledByEnvironment;
}

/** Whether the server turned transcoding off through its environment. */
export function useTranscodingDisabledByEnvironment(): boolean {
  return useInstanceFeatures().transcodingDisabledByEnvironment;
}
