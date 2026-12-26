import * as React from "react";

import { useInstanceFeatures } from "@/lib/context/instance-features-context";
import {
  hiddenSubsystemsFrom,
  type HiddenSubsystems,
  type Subsystem,
} from "@/lib/subsystems/subsystems";

/**
 * The one way UI code learns which subsystems an administrator hid for the
 * instance. Navigation, route commands and anything else that offers a
 * subsystem as a destination reads it here.
 */
export function useHiddenSubsystems(): HiddenSubsystems {
  const { hiddenSubsystems } = useInstanceFeatures();
  const key = hiddenSubsystems.join(",");
  return React.useMemo(
    () => hiddenSubsystemsFrom(key ? key.split(",") : []),
    [key],
  );
}

/** Whether `subsystem` is offered on this instance (not hidden). */
export function useSubsystemOffered(subsystem: Subsystem): boolean {
  return !useHiddenSubsystems().has(subsystem);
}
