/** Refusals about pairing a device with a code, independent of server wording. */
export const DEVICE_PAIRING_REFUSAL_KEYS: Readonly<Record<string, string>> = {
  DEVICE_PAIRING_NOT_OFFERED: "error.reason.DEVICE_PAIRING_NOT_OFFERED",
  DEVICE_PAIRING_CODE_WRONG: "error.reason.DEVICE_PAIRING_CODE_WRONG",
  DEVICE_PAIRING_PAUSED: "error.reason.DEVICE_PAIRING_PAUSED",
  DEVICE_PAIRING_DEVICE_LIMIT: "error.reason.DEVICE_PAIRING_DEVICE_LIMIT",
  DEVICE_PAIRING_REMOVED: "error.reason.DEVICE_PAIRING_REMOVED",
  DEVICE_PAIRING_OWN_SCREEN_ONLY: "error.reason.DEVICE_PAIRING_OWN_SCREEN_ONLY",
  DEVICE_PAIRING_SESSION_FIXED: "error.reason.DEVICE_PAIRING_SESSION_FIXED",
};

/** The coarse code each pairing refusal arrives with. */
export const DEVICE_PAIRING_REFUSAL_CODES: Readonly<Record<string, string>> = {
  DEVICE_PAIRING_NOT_OFFERED: "VALIDATION_ERROR",
  DEVICE_PAIRING_CODE_WRONG: "VALIDATION_ERROR",
  DEVICE_PAIRING_PAUSED: "VALIDATION_ERROR",
  DEVICE_PAIRING_DEVICE_LIMIT: "VALIDATION_ERROR",
  DEVICE_PAIRING_REMOVED: "UNAUTHORIZED",
  DEVICE_PAIRING_OWN_SCREEN_ONLY: "UNAUTHORIZED",
  DEVICE_PAIRING_SESSION_FIXED: "UNAUTHORIZED",
};

/** The fragment a pairing link carries its code in: never sent to a server on its own. */
export const PAIRING_FRAGMENT_KEY = "pair";

/** A code as the screen shows it: two groups of three. */
export function groupPairingCode(code: string): string {
  const symbols = code.replace(/[^0-9a-z]/gi, "").toUpperCase();
  return symbols.length > 3
    ? `${symbols.slice(0, 3)}-${symbols.slice(3, 6)}`
    : symbols;
}

/** The link a phone opens from the QR code. */
export function pairingLink(address: string, code: string): string {
  return `${address.replace(/\/+$/, "")}/login#${PAIRING_FRAGMENT_KEY}=${code.replace(/[^0-9a-z]/gi, "")}`;
}

/** The code a pairing link brought, if the page was opened from one. */
export function pairingCodeFromFragment(hash: string): string | null {
  const value = new URLSearchParams(hash.replace(/^#/, "")).get(
    PAIRING_FRAGMENT_KEY,
  );
  return value && /^[0-9a-z]{6}$/i.test(value) ? value.toUpperCase() : null;
}

/** Seconds as m:ss. */
export function countdownText(seconds: number): string {
  const whole = Math.max(0, Math.ceil(seconds));
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}
