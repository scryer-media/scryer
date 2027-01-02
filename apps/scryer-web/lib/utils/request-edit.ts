import {
  approvalAudioLanguageOverrides,
  type CatalogAudioLanguageDraft,
} from "./catalog-audio-languages.ts";
import {
  requestLeaseDraftDays,
  type RequestLeaseDraft,
} from "./request-rule-sets.ts";

export type RequestEditChanges = {
  requestedLeaseDays?: number | null;
  requestedRequiredAudioLanguages?: string[] | null;
  requestedPreferredAudioLanguages?: string[] | null;
};

/**
 * What an edit of a request sends for how long it is kept and its audio
 * languages. A choice left as it was asked is omitted, which keeps it; `null`
 * keeps forever, or inherits the library's languages.
 */
export function requestEditChanges(
  request: RequestEditChanges,
  lease: RequestLeaseDraft,
  audio: CatalogAudioLanguageDraft,
): RequestEditChanges {
  const leaseDays = requestLeaseDraftDays(lease);
  const { requiredAudioLanguages, preferredAudioLanguages } =
    approvalAudioLanguageOverrides(
      {
        required: request.requestedRequiredAudioLanguages,
        preferred: request.requestedPreferredAudioLanguages,
      },
      audio,
    );
  return {
    ...(leaseDays === (request.requestedLeaseDays ?? null)
      ? {}
      : { requestedLeaseDays: leaseDays }),
    ...(requiredAudioLanguages === undefined
      ? {}
      : { requestedRequiredAudioLanguages: requiredAudioLanguages }),
    ...(preferredAudioLanguages === undefined
      ? {}
      : { requestedPreferredAudioLanguages: preferredAudioLanguages }),
  };
}
