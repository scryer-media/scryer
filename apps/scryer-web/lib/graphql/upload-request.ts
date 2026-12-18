import { scryerFetch } from "@/lib/graphql/urql-client";
import { getAuthToken } from "@/lib/hooks/use-auth";
import { getRuntimeGraphqlUrl } from "@/lib/runtime-config";

type GraphQlErrorEntry = {
  message: string;
  extensions?: Record<string, unknown>;
};

type UploadResponse<T> = {
  data?: T | null;
  errors?: GraphQlErrorEntry[];
};

/**
 * Send one GraphQL operation with a single file through the multipart request
 * format. A failure is thrown in the shape the shared error translation reads,
 * so its reason codes stay beside the server's sentence.
 */
export async function postGraphqlUpload<T>(
  query: string,
  variables: Record<string, unknown>,
  fileVariable: string,
  file: File,
  fallbackMessage: string,
): Promise<T> {
  const formData = new FormData();
  formData.append(
    "operations",
    JSON.stringify({
      query,
      variables: { ...variables, [fileVariable]: null },
    }),
  );
  formData.append(
    "map",
    JSON.stringify({ "0": [`variables.${fileVariable}`] }),
  );
  formData.append("0", file, file.name);

  const headers = new Headers();
  const token = getAuthToken();
  if (token) {
    headers.set("authorization", `Bearer ${token}`);
  }
  const response = await scryerFetch(
    new URL(getRuntimeGraphqlUrl(), window.location.origin).toString(),
    { method: "POST", headers, body: formData },
  );
  const text = await response.text().catch(() => "");
  const payload = text.trim()
    ? (JSON.parse(text) as UploadResponse<T>)
    : undefined;
  const errors = payload?.errors?.filter((entry) => entry.message.trim()) ?? [];
  if (!response.ok || errors.length > 0 || !payload?.data) {
    const error = new Error(
      errors[0]?.message.trim() ?? fallbackMessage,
    ) as Error & { graphQLErrors: GraphQlErrorEntry[] };
    error.graphQLErrors = errors;
    throw error;
  }
  return payload.data;
}
