import type { MetadataTvdbSearchItem } from "@/lib/graphql/smg-queries";
import type {
  MetadataCatalogAddOptions,
  MetadataCatalogMonitorType,
} from "@/lib/hooks/use-global-search";
import type { Facet } from "@/lib/types";
import { animeAddTitleOptions } from "@/lib/utils/anime-add-options";
import { metadataResultExternalIds } from "@/lib/utils/metadata-result-external-ids";
import { metadataResultTvdbId } from "@/lib/utils/metadata-result-identity";
import { monitorSelectionInput } from "@/lib/utils/monitor-selection";

export function monitorTypeToMonitored(
  monitorType: MetadataCatalogMonitorType,
): boolean {
  // ADVANCED monitors the title and lets the selection decide the seasons.
  return monitorType !== "UNMONITORED" && monitorType !== "NONE";
}

/**
 * The `addTitle` input for a metadata search result. Every place that adds a
 * found title builds its request here, so they all send the same thing.
 * A library, root folder or quality profile left out is the server's default.
 */
export function addTitleInput(
  result: MetadataTvdbSearchItem,
  facet: Facet,
  options: MetadataCatalogAddOptions,
) {
  return {
    name: result.name.trim(),
    facet,
    libraryId: options.libraryId || undefined,
    monitored: monitorTypeToMonitored(options.monitorType),
    tags: [] as string[],
    options: {
      qualityProfileId: options.qualityProfileId?.trim() || undefined,
      rootFolderId: options.rootFolderId || undefined,
      monitorType: options.monitorType,
      ...(facet === "MOVIE" ? {} : { useSeasonFolders: options.seasonFolder }),
      ...animeAddTitleOptions(facet, options),
      ...(options.monitorType === "ADVANCED"
        ? {
            monitorSelection: monitorSelectionInput(options.monitorSelection),
          }
        : {}),
      ...(options.requiredAudioLanguages
        ? { requiredAudioLanguages: options.requiredAudioLanguages }
        : {}),
      ...(options.preferredAudioLanguages?.length
        ? { preferredAudioLanguages: options.preferredAudioLanguages }
        : {}),
    },
    externalIds: metadataResultExternalIds(result, facet),
    smgId: result.smgId ?? undefined,
    tvdbId: metadataResultTvdbId(result) || undefined,
    tmdbId: result.tmdbId ?? undefined,
    imdbId: result.imdbId?.trim() || undefined,
    ...(facet === "MOVIE" && options.minAvailability
      ? { minAvailability: options.minAvailability }
      : {}),
    year: result.year ?? undefined,
    overview: result.overview || undefined,
    sortTitle: result.sortTitle || undefined,
    slug: result.slug || undefined,
    runtimeMinutes: result.runtimeMinutes ?? undefined,
    language: result.language || undefined,
    contentStatus: result.status || undefined,
    ...(facet === "MOVIE" && options.linkSameFilm
      ? { linkSameFilm: options.linkSameFilm }
      : {}),
    ...(options.disabledQualityProfileKeys?.length
      ? { disabledQualityProfileKeys: options.disabledQualityProfileKeys }
      : {}),
  };
}
