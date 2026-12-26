//! OAuth 2 and OpenID Connect protocol code for Scryer.
//!
//! Three layers, each built on the one before:
//!
//! - [`pkce`]: PKCE S256 (RFC 7636), the one implementation in Scryer.
//! - [`client`]: the OAuth 2 authorization code client, with client
//!   authentication and the `iss` response parameter (RFC 9207).
//! - [`oidc`]: the OpenID Connect relying party: discovery, keys, ID token,
//!   UserInfo, claims and logout.
//!
//! The crate speaks the protocol and returns verified facts. It decides
//! nothing about Scryer accounts, groups, permissions or sessions, and keeps
//! no sign-in state: what must be stored between the start of a sign-in and
//! its callback is returned to the caller. Every refusal is an [`OAuthError`]
//! with a stable reason code; secrets and tokens never appear in errors,
//! `Debug` output or logs.
// disk-guard: test code may call the filesystem directly; the codec guard
// exempts test code too.
#![cfg_attr(test, allow(clippy::disallowed_methods))]

pub mod client;
pub mod error;
pub mod http;
pub mod oidc;
pub mod pkce;
pub mod secret;

pub use error::{Endpoint, OAuthError, ProviderErrorCode, reason};
pub use http::HttpClient;
pub use secret::Secret;
