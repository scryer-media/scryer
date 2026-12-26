import type { WeaverLinkScope } from "../types/index.ts";

/** Why linking to a Weaver, or its link, did not work. */
export const WEAVER_LINK_REFUSAL_KEYS: Readonly<Record<string, string>> = {
  WEAVER_LINK_NOT_AVAILABLE: "error.reason.WEAVER_LINK_NOT_AVAILABLE",
  WEAVER_LINK_UNREACHABLE: "error.reason.WEAVER_LINK_UNREACHABLE",
  WEAVER_LINK_CLIENT_NOT_WEAVER: "error.reason.WEAVER_LINK_CLIENT_NOT_WEAVER",
  WEAVER_LINK_CLIENT_ADDRESS_INVALID:
    "error.reason.WEAVER_LINK_CLIENT_ADDRESS_INVALID",
  WEAVER_LINK_BROWSER_ADDRESS_INVALID:
    "error.reason.WEAVER_LINK_BROWSER_ADDRESS_INVALID",
  WEAVER_LINK_PUBLIC_ADDRESS_REQUIRED:
    "error.reason.WEAVER_LINK_PUBLIC_ADDRESS_REQUIRED",
  WEAVER_LINK_FLOW_EXPIRED: "error.reason.WEAVER_LINK_FLOW_EXPIRED",
  WEAVER_LINK_BUSY: "error.reason.WEAVER_LINK_BUSY",
  WEAVER_LINK_DENIED: "error.reason.WEAVER_LINK_DENIED",
  WEAVER_LINK_AUTHORIZATION_REFUSED:
    "error.reason.WEAVER_LINK_AUTHORIZATION_REFUSED",
  WEAVER_LINK_PERMISSION_LOST: "error.reason.WEAVER_LINK_PERMISSION_LOST",
  WEAVER_LINK_REGISTRATION_REFUSED:
    "error.reason.WEAVER_LINK_REGISTRATION_REFUSED",
  WEAVER_LINK_ANSWER_INVALID: "error.reason.WEAVER_LINK_ANSWER_INVALID",
  WEAVER_LINK_ENDED: "error.reason.WEAVER_LINK_ENDED",
  WEAVER_LINK_CLIENT_REJECTED: "error.reason.WEAVER_LINK_CLIENT_REJECTED",
  WEAVER_LINK_ADDRESS_CHANGED: "error.reason.WEAVER_LINK_ADDRESS_CHANGED",
  WEAVER_LINK_ACCESS_INSUFFICIENT:
    "error.reason.WEAVER_LINK_ACCESS_INSUFFICIENT",
  WEAVER_LINK_FAILED: "error.reason.WEAVER_LINK_FAILED",
};

export const WEAVER_LINK_SCOPE_KEYS: Readonly<Record<WeaverLinkScope, string>> =
  {
    READ: "settings.weaverLinkScopeRead",
    CONTROL: "settings.weaverLinkScopeControl",
    ADMIN: "settings.weaverLinkScopeAdmin",
  };

/** The message for a reason without a server sentence beside it. */
export function weaverLinkRefusalKey(reason: string): string {
  return Object.hasOwn(WEAVER_LINK_REFUSAL_KEYS, reason)
    ? WEAVER_LINK_REFUSAL_KEYS[reason]
    : "error.reason.WEAVER_LINK_FAILED";
}

export type WeaverLinkReturn = {
  clientId: string | null;
  /** The reason the connection failed, or null when it was made. */
  refusal: string | null;
  /** The address's query without what Weaver's answer added. */
  search: string;
};

/** The outcome in the address Scryer's callback sends the browser back to,
 *  or null when the address carries none. */
export function readWeaverLinkReturn(search: string): WeaverLinkReturn | null {
  const query = new URLSearchParams(search);
  const refusal = query.get("weaver_link_error");
  if (!refusal && query.get("weaver_link") !== "connected") {
    return null;
  }
  const clientId = query.get("weaver_link_client");
  for (const name of [
    "weaver_link",
    "weaver_link_error",
    "weaver_link_client",
  ]) {
    query.delete(name);
  }
  const rest = query.toString();
  return { clientId, refusal, search: rest ? `?${rest}` : "" };
}
