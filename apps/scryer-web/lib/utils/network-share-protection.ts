import { knownCode } from "./known-code.ts";

/** What keeps others on the network from a share's traffic. */
export type NetworkShareProtection = "ENCRYPTED" | "SIGNED" | "UNPROTECTED";

const PROTECTION_KEYS = {
  ENCRYPTED: "networkShares.protectionEncrypted",
  SIGNED: "networkShares.protectionSigned",
  UNPROTECTED: "networkShares.protectionUnprotected",
} satisfies Record<NetworkShareProtection, string>;

/** The label key for a protection, or null for a code this client does not know. */
export function networkShareProtectionLabelKey(
  protection: string,
): string | null {
  const known = knownCode(PROTECTION_KEYS, protection);
  return known && PROTECTION_KEYS[known];
}
