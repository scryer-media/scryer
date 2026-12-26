import { scryerFetch } from "@/lib/graphql/urql-client";
import { UPLOAD_PREFLIGHT_HEADERS } from "@/lib/graphql/upload-preflight";
import { getAuthToken } from "@/lib/hooks/use-auth";
import { getRuntimeGraphqlUrl } from "@/lib/runtime-config";
import {
  type UploadTooLarge,
  uploadResult,
} from "@/lib/graphql/upload-response";

/**
 * Send one GraphQL operation with a single file through the multipart request
 * format. A failure is thrown in the shape the shared error translation reads,
 * so its reason codes stay beside the server's sentence. A response that is
 * not JSON throws `fallbackMessage`; a 413 with no GraphQL errors of its own
 * throws `tooLarge.reason`, so it is translated like the server's refusal.
 */
export async function postGraphqlUpload<T>(
  query: string,
  variables: Record<string, unknown>,
  fileVariable: string,
  file: File,
  fallbackMessage: string,
  tooLarge?: UploadTooLarge,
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

  const headers = new Headers(UPLOAD_PREFLIGHT_HEADERS);
  const token = getAuthToken();
  if (token) {
    headers.set("authorization", `Bearer ${token}`);
  }
  const response = await scryerFetch(
    new URL(getRuntimeGraphqlUrl(), window.location.origin).toString(),
    { method: "POST", headers, body: formData },
  );
  const text = await response.text().catch(() => "");
  return uploadResult<T>(
    response.status,
    response.ok,
    text,
    fallbackMessage,
    tooLarge,
  );
}
