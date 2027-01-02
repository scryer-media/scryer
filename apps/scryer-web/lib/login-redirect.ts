import { clearClientAuthSession } from "@/lib/hooks/use-auth";
import { getRuntimeBasePath } from "@/lib/runtime-config";

function getLoginRedirectTarget() {
  if (typeof window === "undefined") {
    return null;
  }

  const basePath = getRuntimeBasePath();
  const pathname = window.location.pathname;

  if (basePath !== "/" && pathname.startsWith(basePath)) {
    return `${pathname.slice(basePath.length) || "/"}${window.location.search}${window.location.hash}`;
  }

  return `${pathname}${window.location.search}${window.location.hash}`;
}

/** Ends this browser's session and opens the sign-in page, which comes back. */
export function redirectToLogin() {
  if (typeof window === "undefined") {
    return;
  }

  const basePath = getRuntimeBasePath();
  const redirectTarget = getLoginRedirectTarget();
  const currentAppPath = redirectTarget ?? "/";
  clearClientAuthSession();

  // Already on the sign-in page, whatever its query or fragment: a single
  // sign-on code arrives in the fragment and must stay where the page reads
  // it.
  if (/^\/login(?:[?#]|$)/.test(currentAppPath)) {
    return;
  }

  const loginPath = basePath === "/" ? "/login" : `${basePath}/login`;
  const params = new URLSearchParams();
  if (
    redirectTarget &&
    redirectTarget.startsWith("/") &&
    !redirectTarget.startsWith("//")
  ) {
    params.set("redirect", redirectTarget);
  }

  const destination =
    params.size > 0 ? `${loginPath}?${params.toString()}` : loginPath;
  window.location.replace(destination);
}
