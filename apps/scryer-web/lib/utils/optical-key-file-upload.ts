// Upload one disc key file as the raw request body. A key file can be larger
// than a GraphQL request may carry, so it has its own route, which writes it
// into the key folder as it arrives.
import { getAuthToken } from "@/lib/hooks/use-auth";
import { buildAppUrl } from "@/lib/runtime-config";
import {
  OpticalKeyFileUploadError,
  opticalKeyFileUploadRefusal,
} from "@/lib/utils/optical-key-files";

export const OPTICAL_KEY_FILES_PATH = "/api/optical/key-files";

/** The route's address for a file with this name. */
export function opticalKeyFileUploadUrl(name: string): string {
  return buildAppUrl(
    `${OPTICAL_KEY_FILES_PATH}?name=${encodeURIComponent(name)}`,
  );
}

/**
 * Send `file` to the key file route, reporting how much of it has gone as a
 * fraction from 0 to 1. Resolves once Scryer keeps it; rejects with an
 * {@link OpticalKeyFileUploadError}.
 */
export function uploadOpticalKeyFile({
  file,
  fallback,
  onProgress,
}: {
  file: File;
  /** Said when the server sends no sentence of its own. */
  fallback: string;
  onProgress?: (fraction: number) => void;
}): Promise<void> {
  return new Promise((resolve, reject) => {
    // `fetch` cannot report how much of a request body has been sent.
    const request = new XMLHttpRequest();
    request.open("POST", opticalKeyFileUploadUrl(file.name));
    request.setRequestHeader("Content-Type", "application/octet-stream");
    const token = getAuthToken();
    if (token) {
      request.setRequestHeader("Authorization", `Bearer ${token}`);
    }
    request.upload.onprogress = (event) => {
      if (event.lengthComputable && event.total > 0) {
        onProgress?.(event.loaded / event.total);
      }
    };
    request.onload = () => {
      if (request.status >= 200 && request.status < 300) {
        resolve();
      } else {
        reject(opticalKeyFileUploadRefusal(request.responseText, fallback));
      }
    };
    request.onerror = () =>
      reject(new OpticalKeyFileUploadError(fallback, null));
    request.onabort = request.onerror;
    request.send(file);
  });
}
