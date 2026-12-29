import type { TranscodeWorkerLink } from "@/lib/graphql/transcoding";

/** The key of what to say when workers cannot connect; null when they can, and while it is off. */
export function workerLinkProblem(link: TranscodeWorkerLink): string | null {
  switch (link.state) {
    case "OFF":
    case "OPEN":
      return null;
    case "FAILED":
      return "transcoding.link.failed";
  }
}
