use super::*;
use std::future::Future;

pub(crate) const INHERIT_QUALITY_PROFILE_VALUE: &str = "__inherit__";
pub const NATIVE_DOWNLOAD_CLIENT_TYPES: [&str; 6] = [
    "nzbget",
    "sabnzbd",
    "weaver",
    "http",
    "torbox",
    "infinidysk",
];

pub(crate) fn parsed_episode_lookup_season(
    ep_meta: &ParsedEpisodeMetadata,
    default_season: &str,
) -> String {
    if ep_meta.season == Some(0) {
        "0".to_string()
    } else {
        default_season.to_string()
    }
}

/// Return the accepted input kinds for a download client type, checking
/// the plugin provider first (WASM plugins), then falling back to known
/// native client capabilities.
///
/// An empty vec means the client has not declared any capabilities and
/// will not receive any downloads.
pub fn accepted_inputs_for_client(
    client_type: &str,
    plugin_provider: Option<&Arc<dyn DownloadClientPluginProvider>>,
) -> Vec<DownloadSourceKind> {
    if let Some(provider) = plugin_provider {
        let inputs = provider.accepted_inputs_for_provider(client_type);
        if !inputs.is_empty() {
            return inputs
                .iter()
                .filter_map(|s| DownloadSourceKind::parse(s))
                .collect();
        }
    }
    native_accepted_inputs(client_type)
}

/// Whether anything running knows a download client type: a native client,
/// or a loaded plugin. A configured client whose type is unknown has its
/// plugin blocked or uninstalled, which differs from having no client at all.
/// The plugin provider matches types without regard to case, and saved
/// client types are lowercased, so the native match needs no folding.
pub(crate) fn download_client_type_is_known(
    client_type: &str,
    plugin_provider: Option<&Arc<dyn DownloadClientPluginProvider>>,
) -> bool {
    !native_accepted_inputs(client_type).is_empty()
        || plugin_provider.is_some_and(|provider| {
            provider.plugin_name_for_provider(client_type).is_some()
                || !provider
                    .accepted_inputs_for_provider(client_type)
                    .is_empty()
        })
}

/// Native client capabilities. Returns the accepted input kinds for
/// built-in download client types.
fn native_accepted_inputs(client_type: &str) -> Vec<DownloadSourceKind> {
    match client_type {
        "nzbget" | "sabnzbd" | "infinidysk" => vec![DownloadSourceKind::NzbFile],
        // Weaver downloads usenet and torrents. A Weaver without torrents
        // refuses a torrent at submit, so the router moves on to the next
        // client.
        "weaver" => vec![
            DownloadSourceKind::MagnetUri,
            DownloadSourceKind::TorrentFile,
            DownloadSourceKind::NzbFile,
        ],
        "http" => vec![DownloadSourceKind::HttpResource],
        // One client for both families: TorBox fetches the torrent or the
        // usenet download, and Scryer fetches the files from TorBox.
        "torbox" => vec![
            DownloadSourceKind::MagnetUri,
            DownloadSourceKind::TorrentFile,
            DownloadSourceKind::NzbFile,
        ],
        _ => vec![],
    }
}

/// The `http` capability block of a download client type: the plugin's
/// declaration first, then the native clients'. `None` means the client
/// cannot take any HTTP-family release.
pub fn http_capabilities_for_client(
    client_type: &str,
    plugin_provider: Option<&Arc<dyn DownloadClientPluginProvider>>,
) -> Option<scryer_domain::DownloadClientHttpCapabilities> {
    plugin_provider
        .and_then(|provider| provider.http_capabilities_for_provider(client_type))
        .or_else(|| native_http_capabilities(client_type))
}

/// The native HTTP downloader fetches direct files only. It writes subtitle
/// sidecars and reports exact output paths, and it does not mux separate
/// audio and video tracks.
fn native_http_capabilities(
    client_type: &str,
) -> Option<scryer_domain::DownloadClientHttpCapabilities> {
    match client_type {
        "http" => Some(scryer_domain::DownloadClientHttpCapabilities {
            transports: vec![scryer_domain::HttpTransportCapability::DirectFile],
            providers: Vec::new(),
            muxes_separate_tracks: false,
            writes_subtitle_sidecars: true,
            reports_final_paths: true,
        }),
        _ => None,
    }
}

/// Lower the calling thread's scheduling priority.
///
/// Call this at the top of CPU-heavy `spawn_blocking` closures (AVIF encoding,
/// alass alignment, audio decoding) so they don't starve the async runtime.
/// Safe to call on supported platforms; silently ignored on Windows.
#[cfg(target_os = "macos")]
pub fn nice_thread() {
    unsafe {
        libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_UTILITY, 0);
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
pub fn nice_thread() {
    unsafe {
        libc::nice(10);
    }
}

#[cfg(not(unix))]
pub fn nice_thread() {}

/// Set priority once on a dedicated background worker, never on a shared runtime thread.
pub fn background_worker_priority() -> std::io::Result<()> {
    #[cfg(target_os = "macos")]
    {
        let result = unsafe {
            libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_BACKGROUND, 0)
        };
        if result != 0 {
            return Err(std::io::Error::from_raw_os_error(result));
        }
        let mut class = libc::qos_class_t::QOS_CLASS_UNSPECIFIED;
        let mut relative_priority = 0;
        let result = unsafe {
            libc::pthread_get_qos_class_np(libc::pthread_self(), &mut class, &mut relative_priority)
        };
        if result != 0 {
            return Err(std::io::Error::from_raw_os_error(result));
        }
        if !matches!(class, libc::qos_class_t::QOS_CLASS_BACKGROUND) {
            return Err(std::io::Error::other("background QoS did not take effect"));
        }
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        // On Linux PRIO_PROCESS with id 0 addresses the calling thread.
        let current = unsafe { libc::getpriority(libc::PRIO_PROCESS, 0) };
        if unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, current.max(10)) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

pub(crate) fn normalize_release_attempt_hint(raw: Option<&str>) -> Option<String> {
    let raw = raw.map(str::trim).filter(|value| !value.is_empty())?;
    let Ok(mut url) = url::Url::parse(raw) else {
        // Never hand an unparsed value on raw: it may still carry a key.
        return Some(crate::url_redaction::redact_url_credentials(raw));
    };
    let _ = url.set_username("");
    let _ = url.set_password(None);
    url.set_fragment(None);
    let mut query = url
        .query_pairs()
        .filter(|(key, _)| !crate::url_redaction::is_credential_parameter_name(key))
        .map(|(key, value)| {
            // A magnet's announce URL carries the tracker's own credentials.
            let value = if key.eq_ignore_ascii_case("tr") {
                crate::url_redaction::redact_url_credentials(&value)
            } else {
                value.into_owned()
            };
            (key.into_owned(), value)
        })
        .collect::<Vec<_>>();
    query.sort();
    url.set_query(None);
    if !query.is_empty() {
        url.query_pairs_mut().extend_pairs(query);
    }
    Some(url.to_string())
}

/// The canonical form of a release name: trimmed and ASCII-lowercased.
///
/// This is the blocklist's matcher and its unique key, so the writer and every
/// reader must agree on it exactly. It is deliberately ASCII-only and
/// deliberately never expressed in SQL: SQLite's `LOWER` is ASCII-only while
/// Postgres' `lower()` is locale-aware, so a normalization computed in the
/// database would differ between the two engines on a non-ASCII name.
pub fn normalize_release_name(raw: Option<&str>) -> Option<String> {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
}

pub fn normalize_release_password(raw: Option<&str>) -> Option<String> {
    raw.filter(|value| !value.trim().is_empty())
        .map(str::to_string)
}

/// Whether an indexer-supplied password value is a protection flag rather
/// than a password. Indexers mix the two in one field: `1`, `true`, `yes`,
/// `protected` and `passworded` mean "an archive password exists", `0`,
/// `false` and `no` mean it does not, and some report `-1` for a protected
/// release. None of them is usable as a password, so sending one to a
/// download client only burns an extraction attempt. Applies to values that
/// came from an indexer (search attributes, grab headers, grab payloads);
/// passwords read from a release name stay literal.
pub fn is_password_protection_marker(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "protected" | "passworded" | "0" | "false" | "no" | "-1"
    )
}

pub(crate) fn is_obfuscated_release_name(parsed: &ParsedReleaseMetadata) -> bool {
    if parsed
        .release_group
        .as_ref()
        .is_some_and(|group| !group.trim().is_empty())
    {
        return false;
    }

    parsed
        .raw_title
        .split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|token| token.len() >= 8)
        .any(|token| {
            let has_alpha = token.chars().any(|ch| ch.is_ascii_alphabetic());
            let has_digit = token.chars().any(|ch| ch.is_ascii_digit());
            let hex_like = token.chars().all(|ch| ch.is_ascii_hexdigit());
            (has_alpha && has_digit) || hex_like
        })
}

pub(crate) fn has_usable_release_title_signal(parsed: &ParsedReleaseMetadata) -> bool {
    let normalized_title = parsed.normalized_title.trim();
    if normalized_title.is_empty() {
        return false;
    }

    if matches!(
        normalized_title.to_ascii_uppercase().as_str(),
        "MOVIE" | "VIDEO" | "FILE" | "DOWNLOAD" | "UNKNOWN"
    ) {
        return false;
    }

    !is_obfuscated_release_name(parsed)
}

pub(crate) fn normalize_release_title_signal(
    mut parsed: ParsedReleaseMetadata,
) -> ParsedReleaseMetadata {
    parsed.normalized_title = normalize_compact_part_token(&parsed.normalized_title);
    parsed.normalized_title_variants = parsed
        .normalized_title_variants
        .into_iter()
        .map(|variant| normalize_compact_part_token(&variant))
        .collect();
    parsed
}

pub(crate) fn parse_usable_release_title(raw: &str) -> Option<ParsedReleaseMetadata> {
    let parsed = normalize_release_title_signal(parse_release_metadata(raw));
    has_usable_release_title_signal(&parsed).then_some(parsed)
}

fn normalize_compact_part_token(title: &str) -> String {
    let mut tokens = Vec::new();
    let mut changed = false;

    for token in title.split_whitespace() {
        let upper = token.to_ascii_uppercase();
        if let Some(number) = upper.strip_prefix("PART")
            && !number.is_empty()
            && number.chars().all(|ch| ch.is_ascii_digit())
        {
            tokens.push("PART".to_string());
            tokens.push(number.to_string());
            changed = true;
        } else {
            tokens.push(token.to_string());
        }
    }

    if changed {
        tokens.join(" ")
    } else {
        title.to_string()
    }
}

pub(crate) fn normalize_release_selection_signature(
    source_hint: Option<&str>,
    source_title: Option<&str>,
    source_kind: Option<DownloadSourceKind>,
) -> Option<String> {
    let source_hint = normalize_release_attempt_hint(source_hint);
    let source_title = source_title
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase);
    let source_kind = source_kind.map(|value| value.as_str().to_string());

    if source_hint.is_none() && source_title.is_none() && source_kind.is_none() {
        return None;
    }

    let identity = format!(
        "v1\0{}\0{}\0{}",
        source_kind.unwrap_or_default(),
        source_hint.unwrap_or_default(),
        source_title.unwrap_or_default()
    );
    // `blake3:v2:` supersedes the former `sha256:v1:`. The value is write-only
    // in production — the only reader, `find_by_title_and_request_signature`,
    // has no application-layer caller — so historical rows keep their old
    // prefix as inert data and need no backfill. The prefix stays so a future
    // reader can tell the two apart rather than silently mismatching.
    Some(format!(
        "blake3:v2:{}",
        blake3_identity_hex(HashDomain::ReleaseSelection, identity)
    ))
}

/// Namespace for a BLAKE3 identity digest.
///
/// Every identity hash in the application is domain-separated, so two digests
/// computed over identical input in different namespaces can never collide or
/// be substituted for one another. Variants are never renamed or reused: the
/// string is baked into persisted values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HashDomain {
    /// Convergence scope search-criteria fingerprint.
    ConvergenceScope,
    /// Per-indexer coverage fingerprint.
    IndexerCoverage,
    /// Quality-profile acceptance-criteria version.
    QualityProfileCriteria,
    /// Canonical episode-set convergence scope key.
    EpisodeSetScope,
    /// Canonical series-pack set convergence scope key.
    SeriesPackSetScope,
    /// Release-selection / release-attempt signature.
    ReleaseSelection,
    /// Library probe signature (directory and file schemes).
    LibraryProbe,
    /// Media-request dedup identity.
    MediaRequestIdentity,
    /// Library-scan unmatched item row id.
    LibraryScanUnmatchedItem,
    /// User-delete preview confirmation fingerprint.
    DeletePreview,
    /// Rename-plan content hash.
    RenamePlan,
    /// Location-operation plan fingerprint (FR-081).
    LocationPlan,
    /// The catalog and configuration facts a previewed location plan was
    /// built from, for reusing that plan at confirmation.
    LocationPlanFacts,
    /// Indexer credential fingerprint inside the search identity.
    IndexerSecret,
    /// Search-diagnostics query signature.
    IndexerQuerySignature,
    /// Search-diagnostics indexer identity fingerprint (reuse validity).
    IndexerSearchIdentity,
    /// Interactive-search candidate identity within one session.
    CandidateSessionIdentity,
    /// Serialized request-rule input document (spec 0003 FR-016).
    RequestRuleInput,
    /// Ordered result identities of one indexer listing page.
    IndexerListingPage,
    /// An indexer id lookup with its episode coordinates left out.
    IndexerListingFamily,
    /// Authorized raw-search request and source configuration for page reuse.
    RawSearchScope,
    /// Stable source-qualified identity exposed to external indexer clients.
    IndexerClientRelease,
    /// Per-instance phase offset for the metadata gateway compatibility poll.
    GatewayCompatibilityPollPhase,
    /// Lookup key for a pending MCP confirmation token.
    McpConfirmationToken,
    /// Operation and variables covered by an MCP confirmation.
    McpConfirmationBinding,
    /// Bytes of an image a poster overlay is drawn from: a title's original
    /// poster or a collection poster's uploaded logo.
    PosterOverlaySource,
    /// Body of a poster overlay template.
    PosterOverlayTemplate,
    /// Everything one overlaid title poster is drawn from: its original,
    /// its template version and the resolved field values.
    PosterOverlayInput,
    /// Bytes of a rendered overlay poster the web client is served.
    PosterOverlayOutput,
    /// Design of a mirrored list's collection poster.
    PosterOverlayCollectionPoster,
    /// Bytes of a poster copy pushed to a media server.
    PosterOverlayPushedBytes,
    /// What a lifecycle deletion badge on one poster or card shows.
    LifecyclePosterBadgeState,
    /// Upstream URL an episode master was fetched from.
    EpisodeMasterSource,
    /// Bytes of a stored episode master or its small copy.
    EpisodeMasterBytes,
    /// One artwork the metadata gateway lists for a title: the title, the
    /// kind and the image's address.
    TitleArtworkIdentity,
}

impl HashDomain {
    const fn as_str(self) -> &'static str {
        match self {
            Self::ConvergenceScope => "scryer.convergence.scope.v1",
            Self::IndexerCoverage => "scryer.convergence.indexer.v1",
            Self::QualityProfileCriteria => "scryer.quality.profile-criteria.v1",
            Self::EpisodeSetScope => "scryer.convergence.episode-set.v1",
            Self::SeriesPackSetScope => "scryer.convergence.series-pack-set.v1",
            Self::ReleaseSelection => "scryer.release.selection.v1",
            Self::LibraryProbe => "scryer.library.probe.v1",
            Self::MediaRequestIdentity => "scryer.media-request.identity.v1",
            Self::LibraryScanUnmatchedItem => "scryer.library.scan-unmatched.v1",
            Self::DeletePreview => "scryer.library.delete-preview.v1",
            Self::RenamePlan => "scryer.library.rename-plan.v1",
            Self::LocationPlan => "scryer.location.plan.v1",
            Self::LocationPlanFacts => "scryer.location.plan-facts.v1",
            Self::IndexerSecret => "scryer.indexer.secret.v1",
            Self::IndexerQuerySignature => "scryer.indexer.query-signature.v1",
            Self::IndexerSearchIdentity => "scryer.indexer.search-identity.v1",
            Self::CandidateSessionIdentity => "scryer.indexer.candidate-session.v1",
            Self::RequestRuleInput => "scryer.request-rule.input.v1",
            Self::IndexerListingPage => "scryer.indexer.listing-page.v1",
            Self::IndexerListingFamily => "scryer.indexer.listing-family.v1",
            Self::RawSearchScope => "scryer.raw-search.scope.v1",
            Self::IndexerClientRelease => "scryer.indexer-client.release.v1",
            Self::GatewayCompatibilityPollPhase => "scryer.metadata-gateway.poll-phase.v1",
            Self::McpConfirmationToken => "scryer.mcp.confirmation-token.v1",
            Self::McpConfirmationBinding => "scryer.mcp.confirmation-binding.v1",
            Self::PosterOverlaySource => "scryer.poster-overlay.source.v1",
            Self::PosterOverlayTemplate => "scryer.poster-overlay.template.v1",
            Self::PosterOverlayInput => "scryer.poster-overlay.input.v1",
            Self::PosterOverlayOutput => "scryer.poster-overlay.output.v1",
            Self::PosterOverlayCollectionPoster => "scryer.poster-overlay.collection-poster.v1",
            Self::PosterOverlayPushedBytes => "scryer.poster-overlay.pushed-bytes.v1",
            Self::LifecyclePosterBadgeState => "scryer.lifecycle.poster-badge-state.v1",
            Self::EpisodeMasterSource => "scryer.poster-overlay.episode-master-source.v1",
            Self::EpisodeMasterBytes => "scryer.poster-overlay.episode-master.v1",
            Self::TitleArtworkIdentity => "scryer.title-artwork.identity.v1",
        }
    }
}

/// A value could not be encoded into the bytes an identity is taken over: a
/// hash input, a fingerprint, or a key. The caller refuses or skips the work;
/// it never hashes or keys something else in its place, so a failed encode can
/// never make two different values share an identity.
#[derive(Debug, thiserror::Error)]
#[error("a value could not be encoded for its identity: {0}")]
pub struct IdentityEncodeError(#[from] serde_json::Error);

/// Domain-separated BLAKE3 identity digest, lowercase hex.
///
/// The domain label is absorbed first, followed by a NUL byte that cannot
/// appear in a label, so no input can impersonate a different domain.
///
/// # This is the only hash first-party code may use
///
/// Every identity, fingerprint, signature, dedup key, cache key, and content
/// digest Scryer computes for its own purposes goes through here. Add a
/// [`HashDomain`] variant rather than reaching for another algorithm.
///
/// There is deliberately no `sha256_hex` beside it. SHA-256 survives in this
/// codebase **only** where an external contract fixes the algorithm and we have
/// no choice:
///
/// - WebAuthn `rpIdHash` and ECDSA-P256-SHA256 verification
///   (`scryer-media-auth`)
/// - TOTP, where the algorithm is user-selectable per RFC 6238 and stored
///   (`scryer-media-auth`, driven by `security/totp.rs`)
/// - HMAC-SHA256 signing for JWTs, sessions, API keys, and OAuth
/// - OAuth PKCE `S256` challenges, fixed by RFC 7636 (`oauth.rs`)
/// - GraphQL Automatic Persisted Queries, where the server keys on SHA-256 of
///   the query text (`scryer-infrastructure-metadata`)
/// - Sigstore/Rekor `hashedrekord` verification, which recomputes a digest the
///   transparency log already recorded (`plugins/catalog.rs`)
/// - SHA-384 migration-asset integrity (`scryer-infrastructure-datastore`)
/// - The trusted-certificate `fingerprint_sha256` a human compares against what
///   a browser or `openssl` prints (`settings/runtime/general.rs`)
///
/// Those are compatibility surfaces, not a precedent. If a new hash is *ours* —
/// nobody outside Scryer computes or verifies it — it belongs here. If you think
/// you need SHA-256 for something first-party, the answer is that you do not.
pub fn blake3_identity_hex(domain: HashDomain, input: impl AsRef<str>) -> String {
    blake3_identity_hex_of_bytes(domain, input.as_ref().as_bytes())
}

/// [`blake3_identity_hex`] over raw bytes, such as an image. A string input
/// gives the same digest as its UTF-8 bytes.
pub fn blake3_identity_hex_of_bytes(domain: HashDomain, input: impl AsRef<[u8]>) -> String {
    blake3_identity_hash(domain, input.as_ref())
        .to_hex()
        .to_string()
}

/// The domain-separated identity digest as fixed-size bytes.
pub fn blake3_identity_bytes(domain: HashDomain, input: impl AsRef<str>) -> [u8; 32] {
    *blake3_identity_hash(domain, input.as_ref().as_bytes()).as_bytes()
}

fn blake3_identity_hash(domain: HashDomain, input: &[u8]) -> blake3::Hash {
    blake3_identity_hash_of_parts(domain, &[input])
}

/// [`blake3_identity_hex_of_bytes`] of `parts` laid end to end, without
/// first copying them into one buffer.
pub fn blake3_identity_hex_of_parts(domain: HashDomain, parts: &[&[u8]]) -> String {
    blake3_identity_hash_of_parts(domain, parts)
        .to_hex()
        .to_string()
}

/// Through `blake3_scryer_media`: the same digest as the blake3 crate, with a
/// wide NEON kernel on ARM64 for parts of 16 KiB or more.
fn blake3_identity_hash_of_parts(domain: HashDomain, parts: &[&[u8]]) -> blake3::Hash {
    let mut hasher = blake3_scryer_media::Hasher::new();
    hasher.update(domain.as_str().as_bytes());
    hasher.update(&[0u8]);
    for part in parts {
        hasher.update(part);
    }
    hasher.finalize()
}

/// Fingerprint of one indexer listing page: its results' identities, in the
/// order the provider listed them. Each identity is the result's guid, else
/// its link, else its download URL, else its title, whichever is first
/// non-empty. Two pages with the same fingerprint list the same releases in
/// the same order. An empty page has no fingerprint.
pub fn indexer_listing_page_fingerprint<'a>(
    identities: impl IntoIterator<Item = [Option<&'a str>; 4]>,
) -> Option<String> {
    let mut input = String::new();
    let mut count = 0usize;
    for candidates in identities {
        let identity = candidates
            .into_iter()
            .flatten()
            .map(str::trim)
            .find(|value| !value.is_empty())
            .unwrap_or_default();
        input.push_str(identity);
        input.push('\0');
        count += 1;
    }
    (count > 0)
        .then(|| blake3_identity_hex(HashDomain::IndexerListingPage, format!("{count}\0{input}")))
}

pub(crate) fn to_hex(value: &[u8]) -> String {
    let mut output = String::with_capacity(value.len() * 2);
    for byte in value {
        output.push_str(&format!("{byte:02x}"));
    }
    output
}

pub(crate) use scryer_disk::capacity::FilesystemSpace;

/// Labels may never enter the reserved `scryer:` namespace, which the
/// deprecated `tags` field uses for the settings it synthesises.
pub use scryer_domain::is_reserved_title_tag;
pub use scryer_domain::title_options::RESERVED_TITLE_TAG_PREFIX;

/// Longest normalized user label. Long enough for a real phrase, short enough
/// that a chip renders and a Rego comparison stays readable.
pub const MAX_USER_TITLE_TAG_LEN: usize = 64;

/// Ceiling on labels carried by one title or series movie. It limits growth
/// only; see [`title_tag_count_allowed`].
pub const MAX_USER_TAGS_PER_TITLE: usize = 50;

/// Whether a save may leave `next` labels on an owner that holds `stored`.
/// One that already carries more than [`MAX_USER_TAGS_PER_TITLE`] can be saved
/// with as many or fewer, never with more.
#[must_use]
pub const fn title_tag_count_allowed(next: usize, stored: usize) -> bool {
    next <= MAX_USER_TAGS_PER_TITLE || next <= stored
}

/// Refuse, with `CATALOG_TITLE_CARRY_MOST_TAGS`, a save that
/// [`title_tag_count_allowed`] does not allow.
pub fn require_title_tag_count(next: usize, stored: usize) -> AppResult<()> {
    if title_tag_count_allowed(next, stored) {
        return Ok(());
    }
    Err(AppError::validation_refused(
        crate::CatalogReason::TitleCarryMostTags,
        format!(
            "a title can carry at most {MAX_USER_TAGS_PER_TITLE} tags; this change would leave it with {next}"
        ),
    ))
}

/// Canonical form of a user-supplied tag label.
///
/// Trims, lowercases, and collapses every run of internal whitespace to one
/// space, so `"  Needs   Review "` and `"needs review"` are the same tag. Rego
/// compares exactly, so lowercasing here is what makes
/// `"keep" in input.facts.tags` reliable for rule authors.
///
/// Rejects, with a plain-English message naming the problem: an empty label,
/// control characters, anything longer than [`MAX_USER_TITLE_TAG_LEN`], and the
/// reserved `scryer:` namespace.
pub fn normalize_user_title_tag(raw: &str) -> Result<String, String> {
    if raw.chars().any(|character| {
        character.is_control() && character != '\t' && character != '\n' && character != '\r'
    }) {
        return Err("a tag cannot contain control characters".to_string());
    }

    let normalized = raw
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();

    if normalized.is_empty() {
        return Err("a tag cannot be empty".to_string());
    }
    if is_reserved_title_tag(&normalized) {
        return Err(format!(
            "'{normalized}' uses the reserved '{RESERVED_TITLE_TAG_PREFIX}' prefix, which is kept for built-in title settings"
        ));
    }
    if normalized.chars().count() > MAX_USER_TITLE_TAG_LEN {
        return Err(format!(
            "'{normalized}' is longer than the {MAX_USER_TITLE_TAG_LEN} character limit for a tag"
        ));
    }

    Ok(normalized)
}

/// Normalize a whole list, dropping duplicates and preserving first-seen order.
/// The first rejection wins, so the caller reports one clear problem.
pub fn normalize_user_title_tags(raw: &[String]) -> Result<Vec<String>, String> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(raw.len());
    for value in raw {
        let normalized = normalize_user_title_tag(value)?;
        if seen.insert(normalized.clone()) {
            out.push(normalized);
        }
    }
    Ok(out)
}

fn normalize_show_text(raw: String) -> Option<String> {
    let value = raw.trim().to_string();
    if value.is_empty() { None } else { Some(value) }
}

pub(crate) fn normalize_show_text_opt(raw: Option<String>) -> Option<String> {
    raw.and_then(normalize_show_text)
}

pub(crate) fn normalize_tags(raw: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for value in raw {
        let normalized = value.trim().to_lowercase();
        if normalized.is_empty() {
            continue;
        }
        if seen.insert(normalized.clone()) {
            out.push(normalized);
        }
    }
    out
}

pub(crate) fn sanitize_ids(ids: Vec<ExternalId>) -> Vec<ExternalId> {
    ids.into_iter()
        .filter_map(|id| {
            let source = id.source.trim().to_lowercase();
            let value = id.value.trim().to_string();
            if source.is_empty() || value.is_empty() {
                None
            } else {
                // The kind names the entity the id points at and is part of the
                // id's identity: rebuilding without it turns every stored id
                // into a wildcard, so a movie id would resolve onto a series
                // sharing the source/value and the id would read back kindless.
                Some(match id.kind {
                    Some(kind) => ExternalId::with_kind(source, kind, value),
                    None => ExternalId::new(source, value),
                })
            }
        })
        .collect()
}

/// Run `work` to its end while `other` keeps being polled, its output kept in
/// `finished`.
///
/// On sqlite a write holds the process-wide writer gate for its whole
/// transaction. A future left unpolled while it holds the gate keeps it held,
/// so a write awaited beside it waits forever, and every other write in the
/// process with it. Any write awaited while a long-lived future is parked
/// goes through here.
pub(crate) async fn while_polling<W, O>(
    work: W,
    mut other: std::pin::Pin<&mut O>,
    finished: &mut Option<O::Output>,
) -> W::Output
where
    W: Future,
    O: Future + ?Sized,
{
    tokio::pin!(work);
    loop {
        tokio::select! {
            biased;
            output = &mut work => return output,
            output = other.as_mut(), if finished.is_none() => *finished = Some(output),
        }
    }
}

/// [`while_polling`] for a set of futures in flight: each that ends meanwhile
/// is queued on `finished`.
pub(crate) async fn while_polling_all<W, S>(
    work: W,
    in_flight: &mut S,
    finished: &mut std::collections::VecDeque<S::Item>,
) -> W::Output
where
    W: Future,
    S: futures_util::Stream + Unpin,
{
    use futures_util::StreamExt;
    tokio::pin!(work);
    let mut open = true;
    loop {
        tokio::select! {
            biased;
            output = &mut work => return output,
            item = in_flight.next(), if open => match item {
                Some(item) => finished.push_back(item),
                None => open = false,
            },
        }
    }
}

pub(crate) async fn await_cancellable<T, F>(
    cancel_token: Option<&tokio_util::sync::CancellationToken>,
    future: F,
) -> Option<T>
where
    F: Future<Output = T>,
{
    let Some(token) = cancel_token else {
        return Some(future.await);
    };

    tokio::pin!(future);
    tokio::select! {
        _ = token.cancelled() => None,
        value = &mut future => Some(value),
    }
}

pub(crate) async fn await_cancellable_app_result<T, F>(
    cancel_token: Option<&tokio_util::sync::CancellationToken>,
    future: F,
) -> AppResult<Option<T>>
where
    F: Future<Output = AppResult<T>>,
{
    match await_cancellable(cancel_token, future).await {
        Some(result) => result.map(Some),
        None => Ok(None),
    }
}

#[cfg(all(test, unit_test_group = "7"))]
mod tests {
    use super::*;

    /// A long-lived future that takes the modeled writer gate and is in the
    /// middle of its "transaction" when first parked: it holds the gate
    /// until polled again.
    async fn gate_holder(
        gate: std::sync::Arc<tokio::sync::Mutex<()>>,
        held: tokio::sync::oneshot::Sender<()>,
    ) -> &'static str {
        let hold = gate.lock().await;
        let _ = held.send(());
        tokio::task::yield_now().await;
        drop(hold);
        "held work done"
    }

    #[tokio::test]
    async fn a_write_beside_a_parked_gate_holder_keeps_it_polled() {
        let gate = std::sync::Arc::new(tokio::sync::Mutex::new(()));
        let (held_tx, held_rx) = tokio::sync::oneshot::channel();
        let holder = gate_holder(gate.clone(), held_tx);
        tokio::pin!(holder);
        // Park the holder with the gate taken, as a select! arm leaves it.
        tokio::select! {
            biased;
            _ = &mut holder => panic!("the holder must still hold the gate"),
            held = held_rx => held.unwrap(),
        }
        let mut finished = None;
        let write = async {
            let _gate = gate.lock().await;
            "write done"
        };
        let written = crate::test_wait::within_deadline(
            "a write while the gate holder is parked",
            while_polling(write, holder.as_mut(), &mut finished),
        )
        .await;
        assert_eq!(written, "write done");
        assert_eq!(finished, Some("held work done"));
    }

    #[tokio::test]
    async fn a_write_beside_parked_work_in_flight_keeps_it_polled() {
        use futures_util::StreamExt;
        let gate = std::sync::Arc::new(tokio::sync::Mutex::new(()));
        let (held_tx, held_rx) = tokio::sync::oneshot::channel();
        let mut in_flight = futures_util::stream::FuturesUnordered::new();
        in_flight.push(futures_util::future::Either::Left(gate_holder(
            gate.clone(),
            held_tx,
        )));
        in_flight.push(futures_util::future::Either::Right(std::future::ready(
            "ready work done",
        )));
        // Drive the set until the holder has the gate, then leave it parked.
        let mut held_rx = held_rx;
        let mut ended = Vec::new();
        loop {
            tokio::select! {
                biased;
                held = &mut held_rx => {
                    held.unwrap();
                    break;
                }
                item = in_flight.next() => ended.push(item.unwrap()),
            }
        }
        assert!(!ended.contains(&"held work done"));
        let mut finished = std::collections::VecDeque::new();
        let write = async {
            let _gate = gate.lock().await;
            "write done"
        };
        let written = crate::test_wait::within_deadline(
            "a write while work in flight holds the gate",
            while_polling_all(write, &mut in_flight, &mut finished),
        )
        .await;
        assert_eq!(written, "write done");
        assert!(finished.contains(&"held work done"));
    }

    #[test]
    fn identity_digests_are_unchanged_and_bytes_match_strings() {
        // Reference values from an independent BLAKE3 tool over
        // `label NUL input`.
        for (domain, input, expected) in [
            (
                HashDomain::ReleaseSelection,
                "movie:42",
                "51694ee85e70ae9eb8314d511e1b520c88b146d8f862e5ac3df24624c9799ff1",
            ),
            (
                HashDomain::RenamePlan,
                "plan",
                "04be81e2264dad25f0d93fb5bb5f6128cf70d51e5d3a5e4e805fc345b52079f6",
            ),
            (
                HashDomain::McpConfirmationToken,
                "token-abc",
                "7b4760370a0bc3e5b29113bf0c67a53fcaf27de9840736e24b9e44376f5d4f1d",
            ),
        ] {
            assert_eq!(blake3_identity_hex(domain, input), expected);
            assert_eq!(
                blake3_identity_hex_of_bytes(domain, input.as_bytes()),
                expected
            );
            assert_eq!(
                blake3::Hash::from(blake3_identity_bytes(domain, input))
                    .to_hex()
                    .as_str(),
                expected
            );
        }
        assert_ne!(
            blake3_identity_hex_of_bytes(HashDomain::PosterOverlaySource, b"same"),
            blake3_identity_hex_of_bytes(HashDomain::PosterOverlayOutput, b"same"),
        );
    }

    #[test]
    fn release_attempt_hint_drops_indexer_and_tracker_credentials() {
        for name in [
            "apikey",
            "ApiKey",
            "api_key",
            "passkey",
            "token",
            "auth",
            "jackett_apikey",
            "Jackett_ApiKey",
            "rss_key",
            "RSSKEY",
            "authkey",
            "AuthKey",
            "torrent_pass",
            "Torrent-Pass",
            "apiaccess",
            "password",
        ] {
            let raw = format!("https://tracker.invalid/dl?id=42&{name}=s3cret&file=lantern");
            assert_eq!(
                normalize_release_attempt_hint(Some(&raw)).as_deref(),
                Some("https://tracker.invalid/dl?file=lantern&id=42"),
                "parameter {name}"
            );
        }
    }

    #[test]
    fn release_attempt_hint_redacts_a_value_that_does_not_parse() {
        assert_eq!(
            normalize_release_attempt_hint(Some("indexer.invalid/api?t=get&apikey=s3cret&id=4"))
                .as_deref(),
            Some("indexer.invalid/api?t=get&apikey=[redacted]&id=4")
        );
    }

    #[test]
    fn release_attempt_hint_redacts_a_magnet_announce_credential() {
        let hint = normalize_release_attempt_hint(Some(
            "magnet:?xt=urn:btih:abcdef&tr=https%3A%2F%2Ftracker.invalid%2Fannounce%3Fpasskey%3Ds3cret",
        ))
        .expect("magnet hint should normalize");
        assert!(!hint.contains("s3cret"), "{hint}");
        assert!(hint.contains("tracker.invalid"), "{hint}");
    }

    #[test]
    fn release_attempt_hint_keeps_parameters_that_only_resemble_credentials() {
        assert_eq!(
            normalize_release_attempt_hint(Some(
                "https://tracker.invalid/dl?torrent_passes=keep&x_authkey=keep&id=7"
            ))
            .as_deref(),
            Some("https://tracker.invalid/dl?id=7&torrent_passes=keep&x_authkey=keep")
        );
    }

    #[test]
    fn user_title_tag_normalization_folds_case_and_whitespace() {
        assert_eq!(
            normalize_user_title_tag("  Needs   Review \t").expect("label should normalize"),
            "needs review"
        );
        assert_eq!(
            normalize_user_title_tag("KEEP").expect("label should normalize"),
            "keep"
        );
        // Two spellings of the same intent collapse onto one registry row.
        assert_eq!(
            normalize_user_title_tag("Needs\nReview").expect("label should normalize"),
            normalize_user_title_tag("needs review").expect("label should normalize")
        );
    }

    #[test]
    fn user_title_tag_normalization_rejects_the_reserved_namespace() {
        let error = normalize_user_title_tag("scryer:quality-profile:1080p")
            .expect_err("the reserved namespace must be refused");
        assert!(error.contains("scryer:"), "{error}");

        // Case folding happens before the check, so a shouted prefix cannot
        // sneak a structured settings entry in through the user-tag door.
        assert!(normalize_user_title_tag("SCRYER:monitor-type:all").is_err());
        assert!(is_reserved_title_tag("scryer:monitor-type:all"));
        assert!(!is_reserved_title_tag("needs review"));
    }

    #[test]
    fn user_title_tag_normalization_rejects_empty_control_and_overlong_labels() {
        assert!(normalize_user_title_tag("   ").is_err());
        assert!(normalize_user_title_tag("bad\u{0007}tag").is_err());

        let longest = "a".repeat(MAX_USER_TITLE_TAG_LEN);
        assert_eq!(
            normalize_user_title_tag(&longest).expect("the boundary length is allowed"),
            longest
        );
        let error = normalize_user_title_tag(&"a".repeat(MAX_USER_TITLE_TAG_LEN + 1))
            .expect_err("one character past the limit must be refused");
        assert!(
            error.contains(&MAX_USER_TITLE_TAG_LEN.to_string()),
            "{error}"
        );
    }

    #[test]
    fn user_title_tag_list_normalization_dedupes_and_reports_the_first_problem() {
        assert_eq!(
            normalize_user_title_tags(&[
                "Keep".to_string(),
                "keep".to_string(),
                " Needs  Review ".to_string(),
            ])
            .expect("labels should normalize"),
            vec!["keep".to_string(), "needs review".to_string()]
        );
        assert!(
            normalize_user_title_tags(&["keep".to_string(), "scryer:monitor-type:all".to_string()])
                .is_err()
        );
    }

    #[test]
    fn release_selection_signature_is_credential_free_and_versioned() {
        let signature = |key: &str, id: u8| {
            normalize_release_selection_signature(
                Some(&format!(
                    "https://indexer.invalid/api?t=get&id={id}&apikey={key}"
                )),
                Some("Synthetic.Release.1080p"),
                Some(DownloadSourceKind::NzbUrl),
            )
            .expect("signature")
        };

        assert_eq!(signature("first-secret", 1), signature("rotated-secret", 1));
        assert_ne!(signature("first-secret", 1), signature("first-secret", 2));
        assert!(signature("first-secret", 1).starts_with("blake3:v2:"));
        assert!(!signature("first-secret", 1).contains("first-secret"));
    }

    struct StubDownloadClientPluginProvider {
        available_types: Vec<String>,
        accepted_inputs: Vec<String>,
    }

    impl DownloadClientPluginProvider for StubDownloadClientPluginProvider {
        fn client_for_config(
            &self,
            _config: &DownloadClientConfig,
        ) -> Option<Arc<dyn DownloadClient>> {
            None
        }

        fn available_provider_types(&self) -> Vec<String> {
            self.available_types.clone()
        }

        fn accepted_inputs_for_provider(&self, provider_type: &str) -> Vec<String> {
            if self
                .available_types
                .iter()
                .any(|value| value.eq_ignore_ascii_case(provider_type))
            {
                return self.accepted_inputs.clone();
            }
            Vec::new()
        }
    }

    #[test]
    fn native_http_client_accepts_http_resources_and_declares_direct_files_only() {
        assert_eq!(
            accepted_inputs_for_client("http", None),
            vec![DownloadSourceKind::HttpResource]
        );
        let capabilities = http_capabilities_for_client("http", None)
            .expect("the native http client declares an http block");
        assert_eq!(
            capabilities.transports,
            vec![scryer_domain::HttpTransportCapability::DirectFile]
        );
        assert!(capabilities.providers.is_empty());
        assert!(capabilities.reports_final_paths);
        assert!(capabilities.writes_subtitle_sidecars);
        assert!(!capabilities.muxes_separate_tracks);
        assert!(http_capabilities_for_client("nzbget", None).is_none());

        let page_only_indexer = scryer_domain::IndexerHttpCapabilities::default();
        assert!(!capabilities.accepts_indexer(&page_only_indexer));
        let direct_file_indexer = scryer_domain::IndexerHttpCapabilities {
            transports: vec![scryer_domain::HttpTransportCapability::DirectFile],
            providers: vec!["example".to_string()],
        };
        assert!(capabilities.accepts_indexer(&direct_file_indexer));
    }

    #[test]
    fn accepted_inputs_for_client_does_not_advertise_qbittorrent_without_plugin() {
        let inputs = accepted_inputs_for_client("qbittorrent", None);
        assert!(inputs.is_empty());
    }

    #[test]
    fn accepted_inputs_for_client_uses_qbittorrent_plugin_capabilities_when_available() {
        let provider: Arc<dyn DownloadClientPluginProvider> =
            Arc::new(StubDownloadClientPluginProvider {
                available_types: vec!["qbittorrent".to_string()],
                accepted_inputs: vec!["magnet_uri".to_string(), "torrent_file".to_string()],
            });

        let inputs = accepted_inputs_for_client("qbittorrent", Some(&provider));
        assert_eq!(
            inputs,
            vec![
                DownloadSourceKind::MagnetUri,
                DownloadSourceKind::TorrentFile
            ]
        );
    }
}
