//! Fetching the reference bundle.
//!
//! Two requests. The first is signed and never cached: it names the bundle this
//! instance already holds and is answered `304` when that is still the current
//! one, or with a redirect to the current bundle's own URL. That URL carries the
//! BLAKE3 hash of the unpacked document and is served without instance auth so a
//! CDN can keep it; the second request fetches it with no auth headers, unpacks
//! it and checks the unpacked document against the hash in the URL.

use std::io::Read as _;

use scryer_application::reference_bundle::ReferenceBundleFetch;

use super::*;

pub(super) const REFERENCE_BUNDLE_PATH: &str = "/api/v1/metadata/reference-bundle";
const REFERENCE_BUNDLE_FILE_SUFFIX: &str = ".json.zst";
// Far above any real bundle (about 125 KiB packed, under 1 MiB unpacked when
// this was written); they only bound a corrupt or hostile response.
const REFERENCE_BUNDLE_MAX_PACKED_BYTES: usize = 64 * 1024 * 1024;
const REFERENCE_BUNDLE_MAX_UNPACKED_BYTES: u64 = 512 * 1024 * 1024;

/// The hash a bundle URL names, when the URL is a bundle file under `pointer`
/// on the same origin.
fn bundle_hash_from_location(
    pointer: &reqwest::Url,
    location: &str,
) -> Option<(reqwest::Url, String)> {
    let target = pointer.join(location).ok()?;
    if target.origin() != pointer.origin() || target.query().is_some() {
        return None;
    }
    let name = target
        .path()
        .strip_prefix(pointer.path())?
        .strip_prefix('/')?
        .strip_suffix(REFERENCE_BUNDLE_FILE_SUFFIX)?;
    let is_hash = name.len() == 64
        && name
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    is_hash.then(|| (target.clone(), name.to_string()))
}

/// Unpacks the file and checks the unpacked document against the hash its URL
/// named. Nothing reads the document before this passes.
fn unpack_and_verify(packed: &[u8], blake3_hex: &str) -> AppResult<Vec<u8>> {
    let unpack_error = |error: std::io::Error| {
        AppError::Repository(format!("reference bundle unpack failed: {error}"))
    };
    let decoder = zstd::stream::read::Decoder::new(packed).map_err(unpack_error)?;
    let mut json = Vec::new();
    decoder
        .take(REFERENCE_BUNDLE_MAX_UNPACKED_BYTES + 1)
        .read_to_end(&mut json)
        .map_err(unpack_error)?;
    if json.len() as u64 > REFERENCE_BUNDLE_MAX_UNPACKED_BYTES {
        return Err(AppError::Repository(
            "reference bundle exceeds the unpacked size limit".into(),
        ));
    }
    if blake3::hash(&json).to_hex().as_str() != blake3_hex {
        return Err(AppError::Repository(
            "reference bundle does not match the hash in its URL".into(),
        ));
    }
    Ok(json)
}

impl MetadataGatewayClient {
    /// One request that is never retried on a redirect: the caller reads the
    /// redirect itself.
    async fn send_reference_bundle_request<F, Fut>(
        &self,
        build_req: F,
        request_label: &'static str,
    ) -> AppResult<reqwest::Response>
    where
        F: Fn() -> Fut,
        Fut: Future<Output = AppResult<reqwest::RequestBuilder>>,
    {
        match self
            .outbound_http
            .send_async(
                self.request_policy(request_label).without_redirects(),
                &build_req,
            )
            .await
        {
            Ok(response) => Ok(response),
            Err(OutboundRequestError::Build(error)) => Err(error),
            Err(OutboundRequestError::Http(error)) => {
                Err(map_metadata_gateway_outbound_error(request_label, error))
            }
        }
    }

    pub(super) async fn fetch_reference_bundle(
        &self,
        known_blake3: Option<&str>,
    ) -> AppResult<ReferenceBundleFetch> {
        // Only an enrolled instance may ask; development builds without a
        // registration secret have no bundle to fetch.
        if self.enrollment_config.registration_secret.is_none() {
            return Ok(ReferenceBundleFetch::NotAvailable);
        }
        let pointer = smg_enrollment::derive_registration_endpoint(
            &self.registration_url,
            REFERENCE_BUNDLE_PATH,
        )
        .map_err(|error| AppError::Repository(error.to_string()))?;
        let pointer_url = reqwest::Url::parse(&pointer).map_err(|error| {
            AppError::Repository(format!("invalid reference bundle URL: {error}"))
        })?;
        let if_none_match = known_blake3.map(|hash| format!("\"{hash}\""));

        let mut retried_after_reenrollment = false;
        let (client, location) = loop {
            let (client, auth) = self.get_http_client().await?;
            let build_req = || {
                let client = client.clone();
                let auth = auth.clone();
                let pointer_url = pointer_url.clone();
                let if_none_match = if_none_match.clone();
                async move {
                    let mut req = client.get(pointer_url.clone());
                    if let Some(value) = if_none_match {
                        req = req.header(reqwest::header::IF_NONE_MATCH, value);
                    }
                    if let Some(ref auth) = auth {
                        req = apply_instance_auth_headers(
                            req,
                            auth,
                            reqwest::Method::GET.as_str(),
                            &pointer_url,
                            &[],
                        )
                        .await?;
                    }
                    Ok(req)
                }
            };
            let response = self
                .send_reference_bundle_request(build_req, "SMG reference bundle check")
                .await?;
            self.observe_gateway_clock(&response).await?;
            self.reconcile_pq_enrollment_generation(auth.as_ref(), response.headers())
                .await;

            let status = response.status();
            if status == reqwest::StatusCode::NOT_MODIFIED {
                return Ok(ReferenceBundleFetch::Unchanged);
            }
            if status == reqwest::StatusCode::NOT_FOUND {
                return Ok(ReferenceBundleFetch::NotAvailable);
            }
            if status == reqwest::StatusCode::UNAUTHORIZED
                && !retried_after_reenrollment
                && self.invalidate_enrollment().await
            {
                retried_after_reenrollment = true;
                info!("retrying SMG reference bundle check after re-enrollment");
                continue;
            }
            if !status.is_redirection() {
                return Err(AppError::Repository(format!(
                    "SMG reference bundle check failed (HTTP {status})"
                )));
            }
            let location = response
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|value| value.to_str().ok())
                .map(str::to_string)
                .ok_or_else(|| {
                    AppError::Repository("SMG reference bundle redirect has no location".into())
                })?;
            break (client, location);
        };

        let (file_url, blake3_hex) = bundle_hash_from_location(&pointer_url, &location)
            .ok_or_else(|| {
                AppError::Repository("SMG reference bundle redirect is not a bundle URL".into())
            })?;
        if known_blake3 == Some(blake3_hex.as_str()) {
            return Ok(ReferenceBundleFetch::Unchanged);
        }

        // No auth headers: the file is public and cached by its URL.
        let build_req = || {
            let client = client.clone();
            let file_url = file_url.clone();
            async move { Ok(client.get(file_url)) }
        };
        let mut response = self
            .send_reference_bundle_request(build_req, "SMG reference bundle download")
            .await?;
        if !response.status().is_success() {
            return Err(AppError::Repository(format!(
                "SMG reference bundle download failed (HTTP {})",
                response.status()
            )));
        }
        let oversized =
            || AppError::Repository("reference bundle exceeds the packed size limit".into());
        if response
            .content_length()
            .is_some_and(|length| length > REFERENCE_BUNDLE_MAX_PACKED_BYTES as u64)
        {
            return Err(oversized());
        }
        let mut packed = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|error| {
            AppError::Repository(format!("reference bundle read failed: {error}"))
        })? {
            if chunk.len() > REFERENCE_BUNDLE_MAX_PACKED_BYTES.saturating_sub(packed.len()) {
                return Err(oversized());
            }
            packed.extend_from_slice(&chunk);
        }

        let hash = blake3_hex.clone();
        let json = tokio::task::spawn_blocking(move || unpack_and_verify(&packed, &hash))
            .await
            .map_err(|error| {
                AppError::Repository(format!("reference bundle unpack failed: {error}"))
            })??;
        Ok(ReferenceBundleFetch::Bundle {
            blake3: blake3_hex,
            json,
        })
    }
}

#[cfg(test)]
#[path = "client_reference_bundle_tests.rs"]
mod tests;
