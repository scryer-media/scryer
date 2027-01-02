import {
  graphQlErrorExtension,
  hasGraphQlErrorReason,
  userFacingGraphQlErrorMessage,
  type ErrorTranslate,
} from "../graphql/error-message.ts";

/** Why a subtitle language profile was not deleted, naming what uses it. */
export function subtitleProfileDeleteErrorMessage(
  error: unknown,
  fallback: string,
  t: ErrorTranslate,
): string {
  if (
    hasGraphQlErrorReason(error, "SUBTITLES_PROFILE_IN_USE", "VALIDATION_ERROR")
  ) {
    const library = graphQlErrorExtension(
      error,
      "VALIDATION_ERROR",
      "libraryName",
    );
    if (library) {
      return t("settings.sub.profileInUseByLibrary", { library });
    }
    const title = graphQlErrorExtension(error, "VALIDATION_ERROR", "titleName");
    if (title) {
      return t("settings.sub.profileInUseByTitle", { title });
    }
  }
  return userFacingGraphQlErrorMessage(error, fallback, t);
}
