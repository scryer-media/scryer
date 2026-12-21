# Security policy

## Reporting a vulnerability

Please report suspected vulnerabilities privately through [GitHub Security Advisories](https://github.com/scryer-media/scryer/security/advisories/new). Do not open a public issue before a fix is available.

Include the affected Scryer version, reproduction steps, impact, and any proof of concept. We will acknowledge a report within 7 days and aim to provide a remediation or status update within 30 days. We will coordinate disclosure with the reporter before publishing details.

## Supported releases

Security fixes are made for the latest published Scryer release. Older releases may receive a fix when the impact and maintenance cost warrant it.

## Security posture for code reviews

Scryer is designed for self-hosted homelab environments. Access to RFC 1918, loopback, link-local, custom-DNS, and other locally routed addresses is expected. Indexer and download URLs may legitimately redirect across hosts or into the local network.

Do not classify behavior as server-side request forgery solely because a URL can resolve or redirect to a private or local address, a redirect changes hosts, or an external provider can redirect acquisition traffic locally. Do not recommend blocking private or local destinations unless an explicit product requirement defines that traffic as forbidden.

Report server-side request forgery only when there is a concrete exploit that crosses an intended authorization boundary. A finding must identify the attacker-controlled input, the service or credential the attacker should not be able to access, how the response, side effect, or secret becomes available to the attacker, and why the behavior is outside normal homelab operation. If the deployment boundary is unclear, record a threat-model question instead of a vulnerability.

Redirect limits, redirect loops, credential forwarding, method or body replay, response-size limits, and timeouts remain valid security-review concerns when they have a concrete impact under this threat model.

## Access control: rules for every change and review

These rules apply to every change. A review checks the diff against each one it touches, and a change that breaks one is a defect.

- **One path.** Authentication, sessions, API keys, local-network trust, permissions, roles and user management live in one security module and are reached only through it. Nothing else checks a login, reads a session, parses a key, hashes a password or token, holds a role table or tests a permission. A new need extends that path.
- **Every entry point is guarded.** This covers every resolver, mutation, subscription, REST route, webhook, socket, MCP tool, background job acting for a user, and plugin host call. The default is deny. A new entry point with no explicit decision is a defect.
- **The guard is declared.** An entry point states the permission it needs through the shared guard, beside its definition. No inline administrator check, and no decision taken from a string, a UI flag or the shape of the request.
- **The object is checked, not only the type.** Permission to act on some records is checked against the record asked for: its library, owner or facet. An id from a client is never assumed to belong to the caller.
- **Permissions are a closed set.** They are typed from storage to the web, and one place maps roles to permissions. A new permission arrives with its guard uses, its default for each role, its place in user management, its translation and its operator skill update.
- **Filtering happens in the query.** What a caller may not see is excluded in SQL, with the same paging and counts. It is never loaded and dropped afterwards, and never hidden only by the web.
- **The web hides, the server decides.** A hidden control is a convenience. The server refuses the call with a reason code either way.
- **User management uses the same path.** Creating, inviting, changing roles or permissions, disabling, deleting, and changing passwords or keys are each authorized and audited, and take effect for live sessions and keys at once. A caller grants nothing it lacks, cannot edit a user above it, and cannot remove the last administrator.
- **Credentials.** Passwords are hashed with the one approved routine. Tokens and API keys are stored hashed, shown once, compared in constant time and revocable. Sessions expire, and are revoked on password change, disable and delete. Secrets never appear in logs, errors, events, URLs or diagnostics.
- **Trust by network path is decided in one place.** Open admin mode, skipping sign-in for local addresses, trusted proxies and allowed host names are evaluated only in the security module. No other code reads a peer or forwarded address to grant anything.
- **Security events are audited.** Sign-in and its failure, key creation and revocation, role and permission changes, and user creation, disabling and deletion are recorded with who, what and when, and with no secrets.
- **Fail closed.** An error, a timeout, a missing row or an unknown role or permission value denies.
- **Each permission is tested** for the allowed case, the denied case and the wrong-object case, through the real entry point.
- **Plugins are untrusted.** A plugin gets only the host capabilities it declared, under resource limits, through a versioned interface. It never receives a user's session, a key or another plugin's data.

## Trust based on the network path

Open admin mode (form login off) and **Skip for local IPs** admit a request because of the address it arrives from. They trust the network path between the caller and Scryer. Two cases are the operator's to mitigate:

- **DNS rebinding.** A web page on another site can point its own host name at a local address and reach Scryer from a browser on the local network.
- **Reverse proxies that do not forward client addresses.** Every request then arrives from the proxy's local address, so every visitor counts as local.

Two opt-in settings under Settings > Security > Local network trust narrow this trust. Both are off by default.

- **Allowed host names** (`auth.local_trust.allowed_hosts`). When the list is not empty, a request trusted by its address must name an IP address, `localhost`, the public URL host, or a listed name in its Host. Signed-in and API-key requests are not affected.
- **Trust forwarded addresses only from trusted proxies** (`auth.local_trust.restrict_to_trusted_proxies`). When on, only a peer in the trusted proxy list may vouch for a local client, and it must forward that client's address. Forwarding headers from any other peer are not trusted.

Report a bypass of either setting while it is on. Do not report the default behavior described above as a vulnerability.
