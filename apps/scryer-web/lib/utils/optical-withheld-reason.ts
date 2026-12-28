import type { Translate } from "@/components/root/types";
import type { OpticalTitleNotOffered } from "@/lib/graphql/optical";
import { opticalRefusalMessage } from "@/lib/utils/optical-error-message";
import { dvdNavigationWarningKey } from "@/lib/utils/probe-warning";

/**
 * Why a title is not offered: what of its navigation could not be followed
 * where the server names it, else what its reason says.
 */
export function withheldTitleReason(
  title: Pick<OpticalTitleNotOffered, "reason" | "navigation">,
  t: Translate,
): string {
  const causes = title.navigation.flatMap((warning) => {
    const key = dvdNavigationWarningKey(warning);
    return key ? [t(key)] : [];
  });
  return causes.length > 0
    ? causes.join(" ")
    : opticalRefusalMessage(title.reason, t);
}
