import {
  userFacingGraphQlErrorMessage,
  type ErrorTranslate,
} from "../graphql/error-message.ts";
import {
  qualityProfileDisplayName,
  type TitleQualityProfile,
} from "../types/title-quality-profiles.ts";

/** Refusals that name the title's quality profile they are about. */
const NAMED_QUALITY_PROFILE_REFUSAL_KEYS: Readonly<Record<string, string>> = {
  MEDIA_FILE_PROFILE_MOVE_PROFILE_NOT_ON_TITLE:
    "qualityProfiles.refusal.moveNotOnTitleNamed",
  IMPORT_QUALITY_PROFILE_NOT_ON_TITLE:
    "qualityProfiles.refusal.importNotOnTitleNamed",
};

/** The fact a quality profile refusal names its profile's key in. */
const QUALITY_PROFILE_KEY_FACT = "profileSlot";

/**
 * The copy for an error from a quality profile action. A refusal that names
 * one of the title's quality profiles says which one by name; every other
 * error reads as anywhere else.
 */
export function qualityProfileRefusalMessage(
  error: unknown,
  profiles: readonly TitleQualityProfile[] | null | undefined,
  fallback: string,
  translate: ErrorTranslate,
): string {
  const graphQLErrors =
    typeof error === "object" && error !== null && "graphQLErrors" in error
      ? (error as { graphQLErrors?: unknown }).graphQLErrors
      : null;
  if (Array.isArray(graphQLErrors)) {
    for (const entry of graphQLErrors) {
      const extensions =
        typeof entry === "object" && entry !== null
          ? (entry as { extensions?: Record<string, unknown> }).extensions
          : undefined;
      if (extensions?.code !== "VALIDATION_ERROR") continue;
      const reason = extensions.reason;
      const key =
        typeof reason === "string"
          ? NAMED_QUALITY_PROFILE_REFUSAL_KEYS[reason]
          : undefined;
      const profileKey = extensions[QUALITY_PROFILE_KEY_FACT];
      if (!key || typeof profileKey !== "string") continue;
      const profile = profiles?.find(
        (candidate) => candidate.key === profileKey,
      );
      if (profile?.qualityProfileName) {
        return translate(key, {
          name: qualityProfileDisplayName(profile, translate),
        });
      }
    }
  }
  return userFacingGraphQlErrorMessage(error, fallback, translate);
}
