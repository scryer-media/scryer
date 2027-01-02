const MEDIA_SERVER_AVATAR_PREFIX = "/api/media-server-avatars/";

/** The types the server passes on: pictures only, never a document. */
const AVATAR_IMAGE_TYPES: ReadonlySet<string> = new Set([
  "image/png",
  "image/jpeg",
  "image/webp",
  "image/gif",
]);

function isAvatarImageType(contentType: string): boolean {
  const [essence = ""] = contentType.split(";");
  return AVATAR_IMAGE_TYPES.has(essence.trim().toLowerCase());
}

/**
 * The same-origin URL to fetch a protected media-server avatar from, or null
 * when `value` is not one. The server stores these avatar paths from the root,
 * so under a base path (`/scryer`) the prefix is added here; a path that
 * already carries it is kept.
 */
export function resolveProtectedMediaServerAvatarUrl(
  value: string,
  origin: string,
  basePath = "/",
): string | null {
  const prefix = basePath === "/" ? "" : basePath.replace(/\/+$/, "");
  try {
    const base = new URL(origin);
    const url = new URL(value, base);
    if (url.origin !== base.origin) return null;
    if (
      prefix &&
      url.pathname.startsWith(`${prefix}${MEDIA_SERVER_AVATAR_PREFIX}`)
    ) {
      return `${url.pathname}${url.search}`;
    }
    if (!url.pathname.startsWith(MEDIA_SERVER_AVATAR_PREFIX)) return null;
    url.pathname = `${prefix}${url.pathname}`;
    return `${url.pathname}${url.search}`;
  } catch {
    return null;
  }
}

export function isProtectedMediaServerAvatarUrl(
  value: string,
  origin: string,
  basePath = "/",
): boolean {
  return resolveProtectedMediaServerAvatarUrl(value, origin, basePath) !== null;
}

export async function fetchProtectedMediaServerAvatar(
  value: string,
  origin: string,
  token: string,
  signal: AbortSignal,
  fetchImage: typeof fetch,
  basePath = "/",
): Promise<Blob> {
  const url = resolveProtectedMediaServerAvatarUrl(value, origin, basePath);
  if (!url) {
    throw new TypeError(
      "Refusing to send credentials to an untrusted avatar URL",
    );
  }

  const response = await fetchImage(url, {
    headers: { Authorization: `Bearer ${token}` },
    signal,
  });
  if (!response.ok) {
    throw new TypeError("Failed to load authenticated avatar");
  }
  const blob = await response.blob();
  if (!isAvatarImageType(blob.type)) {
    throw new TypeError("Authenticated avatar response was not an image");
  }
  return blob;
}
