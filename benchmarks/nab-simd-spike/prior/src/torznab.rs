#![allow(unused)]
use std::collections::HashMap;

use newznab_common::{
    Capabilities, IndexerCategoryModel, IndexerCategoryValueKind, IndexerDescriptor,
    IndexerFeedMode, IndexerLimitCapabilities, IndexerProtocol, IndexerResponseFeatures,
    IndexerSearchInput, IndexerSourceKind, IndexerTorrentCapabilities, NewznabConfig,
    PasswordMetadataClassification, PluginActionRequest, PluginActionResponse, PluginDescriptor,
    ProviderDescriptor, SDK_VERSION, SearchRequest, SearchResponse, classify_password_metadata,
    current_sdk_constraint, execute_paged_search, standard_config_fields,
};
use scryer_plugin_pdk::*;

pub async fn search(req: SearchRequest) -> Result<SearchResponse, Error> {
    let config = NewznabConfig::from_host()?;
    let mut response = execute_paged_search(&config, &req, torznab_metadata_extractor).await?;
    apply_magnet_fallback(&mut response);
    Ok(response)
}

/// Provider-extra key the extractor uses for a magnet it *synthesized* from
/// `infohash`. Never leaves this plugin: `apply_magnet_fallback` either promotes
/// it to `magnet_uri` or drops it.
const MAGNET_URI_FALLBACK_KEY: &str = "magnet_uri_fallback";

/// A magnet the feed itself supplies (`magneturl`) is an indexer artifact and is
/// reported as such. A magnet synthesized from `infohash` is not: it names only
/// public trackers and carries no private flag, so next to a real torrent link
/// it would outrank the file the tracker actually serves — Sonarr never
/// synthesizes one — and on a private tracker it can never fetch metadata at
/// all. Keep it strictly as the last resort for an item that offers no other
/// way to download.
fn apply_magnet_fallback(response: &mut SearchResponse) {
    for result in &mut response.results {
        let fallback = result
            .provider_extra
            .remove(MAGNET_URI_FALLBACK_KEY)
            .and_then(|value| value.as_str().map(str::to_string));
        if result.magnet_url.is_some() || result.download_url.is_some() {
            continue;
        }
        if let Some(magnet_uri) = fallback {
            result.provider_extra.insert(
                "magnet_uri".to_string(),
                serde_json::Value::from(magnet_uri.clone()),
            );
            result.magnet_url = Some(magnet_uri);
        }
    }
}

async fn action(request: PluginActionRequest) -> Result<PluginActionResponse, Error> {
    newznab_common::execute_provider_action(request).await
}

fn torznab_metadata_extractor(
    pairs: &[(String, String)],
) -> (Vec<String>, Option<i64>, HashMap<String, serde_json::Value>) {
    let mut grabs: Option<i64> = None;
    let mut seeders: Option<i64> = None;
    let mut leechers: Option<i64> = None;
    let mut peers: Option<i64> = None;
    let mut downloads: Option<i64> = None;
    let mut downloadvolumefactor: Option<f64> = None;
    let mut uploadvolumefactor: Option<f64> = None;
    let mut minimumratio: Option<f64> = None;
    let mut minimumseedtime: Option<i64> = None;
    let mut info_hash: Option<String> = None;
    let mut magnet_uri: Option<String> = None;
    let mut genres: Vec<String> = Vec::new();
    let mut tags: Vec<String> = Vec::new();
    let mut languages: Vec<String> = Vec::new();
    let mut password = PasswordMetadataClassification::Empty;

    for (name, value) in pairs {
        let normalized = name
            .chars()
            .filter(|ch| ch.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        let trimmed = value.trim();

        match normalized.as_str() {
            "language" => {
                languages.extend(split_multi_value(trimmed));
            }
            "grabs" => {
                grabs = parse_i64(trimmed);
            }
            "seeders" => {
                seeders = parse_i64(trimmed);
            }
            "peers" => {
                peers = parse_i64(trimmed);
            }
            "leechers" => {
                leechers = parse_i64(trimmed);
            }
            "downloads" => {
                downloads = parse_i64(trimmed);
            }
            "downloadvolumefactor" => {
                downloadvolumefactor = parse_f64(trimmed);
            }
            "uploadvolumefactor" => {
                uploadvolumefactor = parse_f64(trimmed);
            }
            "minimumratio" => {
                minimumratio = parse_f64(trimmed);
            }
            "minimumseedtime" => {
                minimumseedtime = parse_i64(trimmed);
            }
            "infohash" => {
                let normalized_hash = normalize_info_hash(trimmed);
                if !normalized_hash.is_empty() {
                    info_hash = Some(normalized_hash);
                }
            }
            "magneturl" if !trimmed.is_empty() => {
                magnet_uri = Some(trimmed.to_string());
            }
            "genre" => {
                genres.extend(split_multi_value(trimmed));
            }
            "tag" => {
                tags.extend(split_multi_value(trimmed));
            }
            "password" => {
                password = classify_password_metadata(Some(trimmed));
            }
            _ => {}
        }
    }

    let mut extra = HashMap::new();
    if let Some(value) = seeders {
        extra.insert("seeders".to_string(), serde_json::Value::from(value));
    }
    if let Some(value) = leechers {
        extra.insert("leechers".to_string(), serde_json::Value::from(value));
    }
    let derived_peers = peers.or_else(|| {
        seeders
            .zip(leechers)
            .map(|(seeders, leechers)| seeders + leechers)
    });
    if let Some(value) = derived_peers {
        extra.insert("peers".to_string(), serde_json::Value::from(value));
    }
    if let Some(value) = downloads {
        extra.insert("downloads".to_string(), serde_json::Value::from(value));
    }
    if let Some(value) = downloadvolumefactor {
        extra.insert(
            "downloadvolumefactor".to_string(),
            serde_json::Value::from(value),
        );
        if (value - 0.0).abs() < f64::EPSILON {
            extra.insert("freeleech".to_string(), serde_json::Value::from(true));
        }
    }
    if let Some(value) = uploadvolumefactor {
        extra.insert(
            "uploadvolumefactor".to_string(),
            serde_json::Value::from(value),
        );
    }
    if let Some(value) = minimumratio {
        extra.insert("minimumratio".to_string(), serde_json::Value::from(value));
    }
    if let Some(value) = minimumseedtime {
        extra.insert(
            "minimumseedtime".to_string(),
            serde_json::Value::from(value),
        );
    }
    if let Some(ref value) = info_hash {
        extra.insert(
            "info_hash".to_string(),
            serde_json::Value::from(value.as_str()),
        );
        // A magnet synthesized from the info hash is only a fallback for an item
        // with no other download path; `apply_magnet_fallback` decides that once
        // the item's enclosure is known. It must not masquerade as `magnet_uri`.
        if magnet_uri.is_none() {
            extra.insert(
                MAGNET_URI_FALLBACK_KEY.to_string(),
                serde_json::Value::from(build_magnet_uri(value)),
            );
        }
    }
    if let Some(value) = magnet_uri {
        extra.insert("magnet_uri".to_string(), serde_json::Value::from(value));
    }
    if !genres.is_empty() {
        extra.insert(
            "genres".to_string(),
            serde_json::to_value(dedupe(genres)).unwrap_or_default(),
        );
    }
    if !tags.is_empty() {
        extra.insert(
            "tags".to_string(),
            serde_json::to_value(dedupe(tags)).unwrap_or_default(),
        );
    }

    match password {
        PasswordMetadataClassification::Real(password) => {
            extra.insert("password".to_string(), serde_json::Value::from(password));
            extra.insert(
                "password_protected".to_string(),
                serde_json::Value::from(true),
            );
        }
        PasswordMetadataClassification::ProtectedFlag => {
            extra.insert(
                "password_protected".to_string(),
                serde_json::Value::from(true),
            );
        }
        PasswordMetadataClassification::UnprotectedFlag => {
            extra.insert(
                "password_protected".to_string(),
                serde_json::Value::from(false),
            );
        }
        PasswordMetadataClassification::Empty => {}
    }

    (dedupe(languages), grabs, extra)
}

fn split_multi_value(value: &str) -> Vec<String> {
    value
        .split(['/', '|'])
        .flat_map(|part| part.split(" - "))
        .flat_map(|part| part.split(','))
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(ToString::to_string)
        .collect()
}

fn parse_i64(value: &str) -> Option<i64> {
    value.replace(',', "").parse::<i64>().ok()
}

fn parse_f64(value: &str) -> Option<f64> {
    value.replace(',', "").parse::<f64>().ok()
}

fn normalize_info_hash(value: &str) -> String {
    value
        .trim()
        .chars()
        .filter(|ch| ch.is_ascii_hexdigit())
        .collect::<String>()
        .to_ascii_lowercase()
}

fn build_magnet_uri(info_hash: &str) -> String {
    const TRACKERS: &[&str] = &[
        "udp://tracker.opentrackr.org:1337/announce",
        "udp://open.stealth.si:80/announce",
        "udp://tracker.torrent.eu.org:451/announce",
        "udp://tracker.bittor.pw:1337/announce",
        "udp://public.popcorn-tracker.org:6969/announce",
        "udp://tracker.dler.org:6969/announce",
        "udp://exodus.desync.com:6969",
        "udp://open.demonii.com:1337/announce",
    ];

    let mut uri = format!("magnet:?xt=urn:btih:{info_hash}");
    for tracker in TRACKERS {
        uri.push_str("&tr=");
        uri.push_str(tracker);
    }
    uri
}

fn dedupe(values: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for value in values {
        if out
            .iter()
            .all(|existing: &String| !existing.eq_ignore_ascii_case(&value))
        {
            out.push(value);
        }
    }
    out
}

