import type { Translate } from "@/components/root/types";
import type { MediaDeclaredExtent, MediaExtentStructure } from "@/lib/types";
import { formatByteCount } from "./byte-size.ts";

/** Conditions that require media review, independent of server wording. */
export const MEDIA_REFUSAL_KEYS: Readonly<Record<string, string>> = {
  MEDIA_UNVERIFIED_REPLACEMENT: "error.reason.MEDIA_UNVERIFIED_REPLACEMENT",
  MEDIA_REFERENCES_REQUIRE_REVIEW:
    "error.reason.MEDIA_REFERENCES_REQUIRE_REVIEW",
  MEDIA_PROBE_IO_FAILED: "error.reason.MEDIA_PROBE_IO_FAILED",
  MEDIA_PROBE_MALFORMED: "error.reason.MEDIA_PROBE_MALFORMED",
  MEDIA_PROBE_ENCRYPTED: "error.reason.MEDIA_PROBE_ENCRYPTED",
  MEDIA_PROBE_CONTAINER_TRUNCATED:
    "error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED",
};

const EXTENT_STRUCTURE_KEYS: Readonly<Record<MediaExtentStructure, string>> = {
  MATROSKA_SEGMENT: "media.extentStructure.matroskaSegment",
  MATROSKA_SEEK_ENTRY: "media.extentStructure.matroskaSeekEntry",
  MP4_TOP_LEVEL_BOX: "media.extentStructure.mp4TopLevelBox",
  MP4_SAMPLE_TABLE: "media.extentStructure.mp4SampleTable",
  RIFF_SIZE: "media.extentStructure.riffSize",
  AVI_MOVI: "media.extentStructure.aviMovi",
  AVI_INDEX: "media.extentStructure.aviIndex",
  UNKNOWN: "media.extentStructure.unknown",
};

/**
 * The sentence for a `MEDIA_PROBE_CONTAINER_TRUNCATED` hold with its
 * structure and sizes, or `null` when the hold carries no extent.
 */
export function containerTruncatedDetail(
  extent: MediaDeclaredExtent | null | undefined,
  t: Translate,
): string | null {
  if (!extent) return null;
  const structureKey = Object.hasOwn(EXTENT_STRUCTURE_KEYS, extent.structure)
    ? EXTENT_STRUCTURE_KEYS[extent.structure]
    : EXTENT_STRUCTURE_KEYS.UNKNOWN;
  return t("error.reason.MEDIA_PROBE_CONTAINER_TRUNCATED_DETAIL", {
    structure: t(structureKey),
    declaredEnd: formatByteCount(extent.declaredEnd),
    fileLength: formatByteCount(extent.fileLength),
    missingBytes: formatByteCount(extent.missingBytes),
  });
}
