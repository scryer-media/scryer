static PLUGIN_HTTP_RATE_LIMITS: LazyLock<RateLimitRegistry> = LazyLock::new(RateLimitRegistry::new);
static DEFAULT_PLUGIN_HTTP_CLIENT: LazyLock<Result<OutboundHttpClient, String>> =
    LazyLock::new(build_plugin_http_client);
#[cfg(test)]
static RULE_PACK_PLUGIN_HTTP_CLIENT: LazyLock<Result<OutboundHttpClient, String>> =
    LazyLock::new(build_plugin_http_client);
const PLUGIN_HTTP_MAX_VALIDATED_REDIRECTS: usize = 3;

#[derive(Debug)]
struct FetchedPluginBytes {
    bytes: Vec<u8>,
    /// The URL that was asked for: the download's lasting address. The one
    /// that answered can be a storage address that soon expires.
    requested_url: String,
    /// The URL that answered, after any redirects.
    actual_url: String,
}

impl FetchedPluginBytes {
    /// The URL whose name tells how the payload is encoded. A file host may
    /// answer from a storage address that no longer carries the file's name,
    /// so the name asked for comes first.
    fn encoding_url(&self) -> &str {
        if artifact_encoding_from_url(&self.requested_url).is_some() {
            &self.requested_url
        } else {
            &self.actual_url
        }
    }
}

#[derive(Clone, Copy)]
enum PluginHttpClientProfile {
    DefaultFetch,
    #[cfg(test)]
    RulePackFetch,
}
fn build_plugin_http_client() -> Result<OutboundHttpClient, String> {
    Ok(OutboundHttpClient::new(
        no_redirect_reqwest_client(),
        PLUGIN_HTTP_RATE_LIMITS.clone(),
    ))
}
fn plugin_http_client(profile: PluginHttpClientProfile) -> AppResult<&'static OutboundHttpClient> {
    let cached = match profile {
        PluginHttpClientProfile::DefaultFetch => &*DEFAULT_PLUGIN_HTTP_CLIENT,
        #[cfg(test)]
        PluginHttpClientProfile::RulePackFetch => &*RULE_PACK_PLUGIN_HTTP_CLIENT,
    };

    cached
        .as_ref()
        .map_err(|error| AppError::Repository(error.clone()))
}
fn map_plugin_outbound_error(label: &str, error: OutboundHttpError) -> AppError {
    match error {
        OutboundHttpError::DispatchRejected => {
            AppError::canceled(format!("failed to download {label}: dispatch rejected"))
        }
        OutboundHttpError::RateLimited(rate_limited) => {
            let retry_after = rate_limited.retry_after.filter(|delay| !delay.is_zero());
            AppError::rate_limited_temporary_unavailable(
                match retry_after {
                    Some(delay) => format!(
                        "failed to download {label}: rate limited, retry after {}s",
                        delay.as_secs()
                    ),
                    None => format!("failed to download {label}: rate limited"),
                },
                retry_after,
                RateLimitCooldownAction::AlreadyRecorded,
            )
        }
        OutboundHttpError::Transport { source, .. } => {
            AppError::Repository(format!("failed to download {label}: {source}"))
        }
    }
}
/// Where to send the request for `url`: only ever an address on the public
/// internet, looked up once and then held to. The client does not follow a
/// redirect by itself, so every hop is checked here.
async fn plugin_download_address(
    url: &reqwest::Url,
) -> AppResult<(reqwest::Client, reqwest::Url)> {
    #[cfg(all(test, feature = "runtime-plugin-trust", unit_test_group = "5"))]
    if let Some(local) = local_plugin_host::address_of(url) {
        return Ok(local);
    }
    let target = scryer_outbound_http::prepare_untrusted_public_http_target_from_url(
        url.clone(),
        "plugin artifact",
    )
    .await
    .map_err(map_artifact_destination_error)?;
    Ok((target.client().clone(), target.url().clone()))
}

/// Stands a mock server in for named public hosts. Every other address is
/// checked as in the product.
#[cfg(all(test, feature = "runtime-plugin-trust", unit_test_group = "5"))]
mod local_plugin_host {
    tokio::task_local! {
        static SERVER: (Vec<&'static str>, reqwest::Url);
    }

    pub(super) async fn serve<F: std::future::Future>(
        hosts: &[&'static str],
        server: &str,
        run: F,
    ) -> F::Output {
        let server = reqwest::Url::parse(server).expect("the mock server's address");
        SERVER.scope((hosts.to_vec(), server), run).await
    }

    pub(super) fn address_of(url: &reqwest::Url) -> Option<(reqwest::Client, reqwest::Url)> {
        SERVER
            .try_with(|(hosts, server)| {
                let host = url.host_str()?;
                hosts.contains(&host).then(|| {
                    let mut local = server.clone();
                    local.set_path(url.path());
                    local.set_query(url.query());
                    (scryer_outbound_http::no_redirect_reqwest_client(), local)
                })
            })
            .ok()
            .flatten()
    }
}

/// Downloads `url`, following at most
/// [`PLUGIN_HTTP_MAX_VALIDATED_REDIRECTS`] redirects, each to a public HTTPS
/// address. What comes back is trusted by its signature and digests, never by
/// where it came from.
async fn fetch_plugin_bytes(
    url: &str,
    label: &str,
    scope: impl Into<String>,
    max_bytes: u64,
) -> AppResult<FetchedPluginBytes> {
    let outbound_http = plugin_http_client(PluginHttpClientProfile::DefaultFetch)?;
    let scope = scope.into();
    let mut redirects_followed = 0;
    let requested_url = url;
    let mut url =
        scryer_outbound_http::validate_untrusted_public_http_url(requested_url, "plugin artifact")
            .map_err(map_artifact_destination_error)?;
    loop {
        let (client, address) = plugin_download_address(&url).await?;
        let request_scope = if redirects_followed == 0 {
            scope.clone()
        } else {
            format!("{scope}:redirect:{redirects_followed}")
        };
        let response = outbound_http
            .send(plugin_request_policy(request_scope, label), || {
                client.get(address.clone())
            })
            .await
            .map_err(|error| map_plugin_outbound_error(label, error))?;
        if response.status().is_redirection() {
            if redirects_followed >= PLUGIN_HTTP_MAX_VALIDATED_REDIRECTS {
                return Err(AppError::validation_refused(crate::PluginReason::ArtifactRedirectLimitExceeded, format!(
                    "plugin artifact redirect limit exceeded for {label}"
                )));
            }
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .ok_or_else(|| {
                    AppError::validation_refused(crate::PluginReason::ArtifactRedirectDidNotIncludeLocationHeader, format!(
                        "plugin artifact redirect for {label} did not include a Location header"
                    ))
                })?;
            url = plugin_redirect_location_url(&url, location, label)?;
            redirects_followed += 1;
            continue;
        }
        let response = response.error_for_status().map_err(|error| {
            AppError::Repository(format!("failed to download {label}: {error}"))
        })?;
        let bytes = read_plugin_body_bounded(response, max_bytes, label).await?;
        return Ok(FetchedPluginBytes {
            bytes,
            requested_url: requested_url.to_string(),
            actual_url: url.to_string(),
        });
    }
}

/// The most bytes a fetch may transfer for a payload whose decoded size is
/// held to `output_limit`.
///
/// The payload's encoding is known only once the fetch has settled on a URL,
/// so the bound has to admit a compressed form of any payload the decoded
/// limit admits. Zstandard and Brotli grow incompressible input by well under
/// one part in a hundred plus a few framing bytes, so this leaves room for
/// every encoder's output; an uncompressed payload is still held to
/// `output_limit` exactly once it is read.
fn plugin_transfer_limit(output_limit: u64) -> u64 {
    output_limit
        .saturating_add(output_limit / 64)
        .saturating_add(64 * 1024)
}

/// Reads a plugin download within `max_bytes`, refusing it while it is read
/// rather than after it is held whole.
async fn read_plugin_body_bounded(
    response: reqwest::Response,
    max_bytes: u64,
    label: &str,
) -> AppResult<Vec<u8>> {
    let limit = usize::try_from(max_bytes).unwrap_or(usize::MAX);
    scryer_outbound_http::read_body_bounded(response, limit)
        .await
        .map_err(|error| match error {
            scryer_outbound_http::BoundedBodyError::TooLarge { .. } => {
                AppError::validation_refused(
                    crate::PluginReason::PayloadExceedsMaximumSizeBytes,
                    format!("{label} payload exceeds maximum size of {max_bytes} bytes"),
                )
            }
            scryer_outbound_http::BoundedBodyError::Read(error) => {
                AppError::Repository(format!("failed to read {label}: {error}"))
            }
        })
}

fn plugin_redirect_location_url(
    current_url: &reqwest::Url,
    location: &reqwest::header::HeaderValue,
    label: &str,
) -> AppResult<reqwest::Url> {
    let location = location.to_str().map_err(|error| {
        AppError::validation_refused(crate::PluginReason::ArtifactRedirectIncludedInvalidLocationHeader, format!(
            "plugin artifact redirect for {label} included an invalid Location header: {error}"
        ))
    })?;
    let refused = |detail: &str| {
        AppError::validation_refused(crate::PluginReason::ArtifactRedirectIncludedInvalidLocationUrl, format!(
            "plugin artifact redirect for {label} included an invalid Location URL: {detail}"
        ))
    };
    let next = current_url
        .join(location)
        .map_err(|error| refused(&error.to_string()))?;
    if next.scheme() != "https" {
        return Err(refused("it is not an HTTPS address"));
    }
    if !next.username().is_empty() || next.password().is_some() {
        return Err(refused("it carries credentials"));
    }
    Ok(next)
}

fn map_artifact_destination_error(error: scryer_outbound_http::OutboundDestinationError) -> AppError {
    use scryer_outbound_http::OutboundDestinationError as Error;
    let reason = match &error {
        Error::InvalidUrl { .. } | Error::UnsupportedScheme { .. } | Error::MissingHost { .. } | Error::EmbeddedCredentials { .. } => crate::PluginReason::UrlInvalid,
        Error::ForbiddenAddress { .. } | Error::BlockedLinkLocalOrMetadata { .. } => crate::PluginReason::ArtifactDestinationForbidden,
        Error::ResolveFailed { .. } | Error::NoResolvedAddresses { .. } => crate::PluginReason::ArtifactHostUnavailable,
        Error::TrustBundle { .. } => crate::PluginReason::ArtifactUntrusted,
        // A reqwest builder failure is an internal transport invariant. Keep its
        // diagnostic without inventing a client-actionable cause.
        Error::ClientBuild { .. } => return AppError::Validation(error.to_string()),
    };
    AppError::validation_refused(reason, error.to_string())
}
