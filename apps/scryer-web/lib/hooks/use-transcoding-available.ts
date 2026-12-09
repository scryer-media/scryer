import { useExperimentalFeaturesEnabled } from "@/lib/context/instance-features-context";

/**
 * Whether transcoding's settings are offered: its Automation page, its route
 * commands and a quality profile's transcoding choice. Nothing converts files
 * yet, so transcoding stays behind the experimental features switch; this is
 * the one place that decides it.
 */
export function useTranscodingAvailable(): boolean {
  return useExperimentalFeaturesEnabled();
}
