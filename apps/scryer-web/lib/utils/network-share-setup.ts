/**
 * Adding a network share in three steps: a server, an account, a share.
 * The settings page and the television draw the steps; this is what both
 * of them work from.
 */

/** A file server that answered a search of the local network. */
export type FoundServer = {
  /** The name it gave; null when it gave none. */
  name: string | null;
  address: string;
  port: number;
  workgroup: string | null;
  domain: string | null;
};

/** The server a share is being added from. */
export type ChosenServer = {
  host: string;
  /** Null for the usual port. */
  port: number | null;
};

/** What a typed or pasted address names. */
export type TypedAddress = ChosenServer & {
  /** The share, when the address names one. */
  share: string;
};

export type ShareAccount = {
  guest: boolean;
  username: string;
  password: string;
  domain: string;
  requireEncryption: boolean;
};

export const GUEST_ACCOUNT: ShareAccount = {
  guest: true,
  username: "",
  password: "",
  domain: "",
  requireEncryption: false,
};

export const SHARE_PORT = 445;

/**
 * Reads what was typed where a server is asked for. A plain name or address
 * is taken as it is; `smb://nas/Media`, `\\nas\Media` and `//nas/Media`
 * also give the share, and `nas:4445` the port. Null when nothing names a
 * server. The server itself decides whether the name is a valid one.
 */
export function parseServerAddress(typed: string): TypedAddress | null {
  let rest = typed.trim().replaceAll("\\", "/");
  rest = rest.replace(/^smb:/i, "").replace(/^\/+/, "");
  if (!rest) return null;
  const [authority = "", share = ""] = rest.split("/");
  // The account in `user@nas` is asked for on its own step.
  let host = authority.slice(authority.lastIndexOf("@") + 1);
  let port: number | null = null;
  const bracketed = /^\[([^\]]+)\](?::(\d{1,5}))?$/.exec(host);
  if (bracketed) {
    host = bracketed[1] ?? "";
    port = bracketed[2] ? Number(bracketed[2]) : null;
  } else if (host.indexOf(":") === host.lastIndexOf(":")) {
    // One colon is a port; more is a bare IPv6 address.
    const parts = /^([^:]*):(\d{1,5})$/.exec(host);
    if (parts) {
      host = parts[1] ?? "";
      port = Number(parts[2]);
    }
  }
  if (!host) return null;
  if (port != null && (port < 1 || port > 65535)) return null;
  return { host, port: port === SHARE_PORT ? null : port, share };
}

/** The server a found one is reached at. */
export function chosenServer(server: FoundServer): ChosenServer {
  return {
    host: server.address,
    port: server.port === SHARE_PORT ? null : server.port,
  };
}

/** A server as it is written: `nas`, or `nas:4445` off the usual port. */
export function serverLabel(server: ChosenServer): string {
  const host = server.host.includes(":") ? `[${server.host}]` : server.host;
  return server.port == null ? host : `${host}:${server.port}`;
}

/** The `NetworkShareInput` for a server, an account and a share. */
export function shareInput(
  server: ChosenServer,
  account: ShareAccount,
  share: string,
) {
  return {
    host: server.host,
    port: server.port,
    share: share.trim(),
    username: account.guest ? "" : account.username,
    password: account.guest ? "" : account.password,
    domain: account.guest ? "" : account.domain,
    requireEncryption: account.requireEncryption,
  };
}

/** Whether the account step has enough to try. */
export function accountIsReady(account: ShareAccount): boolean {
  return account.guest || account.username.trim().length > 0;
}
