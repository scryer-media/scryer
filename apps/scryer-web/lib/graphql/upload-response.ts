/** Reading the response of a multipart GraphQL upload. */

export type GraphQlErrorEntry = {
  message: string;
  extensions?: Record<string, unknown>;
};

type UploadResponse<T> = {
  data?: T | null;
  errors?: GraphQlErrorEntry[];
};

/** What an upload refused by a proxy for its size reads as. */
export type UploadTooLarge = { reason: string };

/** The response body as GraphQL, or nothing when it is not JSON. */
function parseUploadResponse<T>(text: string): UploadResponse<T> | undefined {
  if (!text.trim()) return undefined;
  try {
    const parsed: unknown = JSON.parse(text);
    return typeof parsed === "object" && parsed !== null
      ? (parsed as UploadResponse<T>)
      : undefined;
  } catch {
    // A proxy's own page, such as an HTML 413, is not a GraphQL answer.
    return undefined;
  }
}

/** The data of an upload's response, or the error it throws. */
export function uploadResult<T>(
  status: number,
  ok: boolean,
  text: string,
  fallbackMessage: string,
  tooLarge?: UploadTooLarge,
): T {
  const payload = parseUploadResponse<T>(text);
  let errors = payload?.errors?.filter((entry) => entry.message?.trim()) ?? [];
  if (errors.length === 0 && status === 413 && tooLarge) {
    errors = [
      {
        message: fallbackMessage,
        extensions: { code: "VALIDATION_ERROR", reason: tooLarge.reason },
      },
    ];
  }
  if (!ok || errors.length > 0 || !payload?.data) {
    const error = new Error(
      errors[0]?.message.trim() || fallbackMessage,
    ) as Error & { graphQLErrors: GraphQlErrorEntry[] };
    error.graphQLErrors = errors;
    throw error;
  }
  return payload.data;
}
