import { useState } from "react";
import {
  LIBRARY_DEFAULT_AVAILABILITY,
  type QueueAvailability,
} from "@/lib/utils/queue-availability";

export function useQueueFormState() {
  const [titleNameForQueue, setTitleNameForQueue] = useState("");
  const [monitoredForQueue, setMonitoredForQueue] = useState(true);
  const [seasonFoldersForQueue, setSeasonFoldersForQueue] = useState(true);
  const [minAvailabilityForQueue, setMinAvailabilityForQueue] =
    useState<QueueAvailability>(LIBRARY_DEFAULT_AVAILABILITY);

  return {
    titleNameForQueue,
    setTitleNameForQueue,
    monitoredForQueue,
    setMonitoredForQueue,
    seasonFoldersForQueue,
    setSeasonFoldersForQueue,
    minAvailabilityForQueue,
    setMinAvailabilityForQueue,
  };
}
