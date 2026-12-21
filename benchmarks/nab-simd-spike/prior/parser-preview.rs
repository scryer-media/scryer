// Benchmark-only path for flat RSS feeds. Unsupported markup goes to NsReader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Stock,
    Guard,
    Tuned,
    Scalar,
    Neon,
}
pub static MODE: std::sync::OnceLock<Mode> = std::sync::OnceLock::new();
pub static FALLBACKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn bench_mode() -> Mode {
    MODE.get().copied().unwrap_or(Mode::Stock)
}
fn tuned() -> bool {
    matches!(bench_mode(), Mode::Tuned | Mode::Scalar | Mode::Neon)
}
pub fn bench_key(k: &str) -> std::borrow::Cow<'_, str> {
    if tuned()
        && k.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        k.into()
    } else {
        normalize_attribute_name(k).into()
    }
}
#[inline(always)]
fn find_byte<const NEON: bool>(s: &str, needle: u8) -> Option<usize> {
    let mut b = s.as_bytes();
    let mut offset = 0;
    #[cfg(target_arch = "aarch64")]
    if NEON {
        use std::arch::aarch64::*;
        // SAFETY: NEON is available on Apple arm64. Loads stay within the checked slice.
        unsafe {
            let v = vdupq_n_u8(needle);
            while b.len() >= 16 {
                let hit = vceqq_u8(vld1q_u8(b.as_ptr()), v);
                let mask = vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<4>(
                    vreinterpretq_u16_u8(hit),
                )));
                if mask != 0 {
                    return Some(offset + mask.trailing_zeros() as usize / 4);
                }
                b = &b[16..];
                offset += 16;
            }
        }
    }
    b.iter().position(|x| *x == needle).map(|i| i + offset)
}
fn val(s: &str) -> Option<String> {
    if s.as_bytes().contains(&b'&') {
        Some(quick_xml::escape::unescape(s).ok()?.into_owned())
    } else {
        Some(s.to_owned())
    }
}
fn pair<'a, const N: bool>(mut rest: &'a str) -> Option<(&'a str, &'a str)> {
    let (mut name, mut value) = (None, None);
    for _ in 0..2 {
        let (key, r) = rest.trim_start().split_once('=')?;
        let v = r.trim_start();
        let quote = *v.as_bytes().first()?;
        if !matches!(quote, b'"' | b'\'') {
            return None;
        }
        let v = &v[1..];
        let i = find_byte::<N>(v, quote)?;
        let text = &v[..i];
        if text.contains(['\n', '\t', '\r']) {
            return None;
        }
        match key.trim_end() {
            "name" => name = Some(text),
            "value" => value = Some(text),
            _ => return None,
        }
        rest = &v[i + 1..];
    }
    if !rest.trim().is_empty() {
        return None;
    }
    Some((name?, value?))
}
#[derive(PartialEq, Eq, Clone, Copy)]
enum Location {
    Start,
    Root,
    Channel,
    Item,
    Closed,
}
fn fast<const N: bool>(
    body: &str,
    limit: usize,
    extract_fn: MetadataExtractor,
) -> Option<(Vec<SearchResult>, ApiLimits, usize)> {
    use Location::*;
    let mut loc = Start;
    let mut root_ns = (None, None);
    let mut results = Vec::new();
    let mut item_count = 0;
    let mut api_limits = ApiLimits::default();
    let mut attrs: Vec<(String, String)> = Vec::new();
    let mut attributes = Vec::new();
    let (mut title, mut link, mut comments, mut guid, mut pub_date): (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    ) = Default::default();
    let (mut download_url, mut size_bytes, mut enclosure_type) = (None, None, None);
    let mut remaining = body.trim_start();
    while !remaining.is_empty() {
        let input = remaining.strip_prefix('<')?;
        let end = find_byte::<N>(input, b'>')?;
        let raw = input[..end].trim_end();
        remaining = input[end + 1..].trim_start();
        let empty = raw.ends_with('/');
        let raw = raw.strip_suffix('/').unwrap_or(raw).trim_end();
        let (tag, tail) = raw.split_once(char::is_whitespace).unwrap_or((raw, ""));
        match (loc, tag) {
            (Start, "?xml") if raw.ends_with('?') => {}
            (Start, "rss") if !empty => {
                let start = quick_xml::events::BytesStart::from_content(raw, 3);
                for a in start.attributes() {
                    let a = a.ok()?;
                    if let Some(prefix) = a.key.as_ref().strip_prefix("xmlns:") {
                        if root_ns.0.is_some() {
                            return None;
                        }
                        root_ns = (Some(prefix.to_string()), Some(a.value.to_string()));
                    } else if a.key.as_ref() == "xmlns" {
                        return None;
                    }
                }
                loc = Root
            }
            (Root, "channel") if !empty && tail.is_empty() => loc = Channel,
            (Channel, "item") if !empty && tail.is_empty() => {
                loc = Item;
                attrs.clear();
                attributes.clear();
                title = None;
                link = None;
                comments = None;
                guid = None;
                pub_date = None;
                download_url = None;
                size_bytes = None;
                enclosure_type = None;
            }
            (Channel, k) if empty && is_api_limits_element(k) => {
                let start = quick_xml::events::BytesStart::from_content(raw, k.len());
                for a in start.attributes() {
                    let a = a.ok()?;
                    apply_api_limit_attribute(&mut api_limits, a.key.as_ref(), &a.value)
                }
            }
            (Channel, k) if empty && k.ends_with(":response") => {}
            (Item, "enclosure") if empty => {
                let start = quick_xml::events::BytesStart::from_content(raw, 9);
                parse_enclosure_attrs(
                    &start,
                    &mut download_url,
                    &mut size_bytes,
                    &mut enclosure_type,
                );
            }
            (Item, k) if k == "attr" || k.ends_with(":attr") => {
                let prefix = k.split_once(':').map(|x| x.0);
                if prefix.is_some() && root_ns.0.as_deref() != prefix {
                    return None;
                }
                let (key, v) = pair::<N>(tail)?;
                let (name, value) = (val(key)?, val(v)?);
                attrs.push((name.clone(), value.clone()));
                attributes.push(PluginReleaseAttribute {
                    origin: PluginReleaseAttributeOrigin::Attribute,
                    namespace: prefix.map(str::to_owned),
                    namespace_uri: if prefix.is_some() {
                        root_ns.1.clone()
                    } else {
                        None
                    },
                    name,
                    value,
                });
                if !empty {
                    remaining = remaining
                        .strip_prefix("</")?
                        .strip_prefix(k)?
                        .strip_prefix('>')?
                        .trim_start()
                }
            }
            (
                Item,
                "title" | "link" | "comments" | "pubDate" | "category" | "guid" | "description",
            )
            | (Channel, "title" | "link" | "description") => {
                if !tail.is_empty() && tag != "guid" {
                    return None;
                }
                let text = if empty {
                    ""
                } else {
                    let after = &input[end + 1..];
                    let stop = find_byte::<N>(after, b'<')?;
                    remaining = after[stop..]
                        .strip_prefix("</")?
                        .strip_prefix(tag)?
                        .strip_prefix('>')?
                        .trim_start();
                    &after[..stop]
                };
                if loc == Channel || tag == "description" {
                    continue;
                }
                if text.contains('\r') {
                    return None;
                }
                if tag == "category" {
                    let value = val(text)?;
                    push_category_element(&value, &mut attrs);
                    attributes.push(PluginReleaseAttribute {
                        origin: PluginReleaseAttributeOrigin::Element,
                        namespace: None,
                        namespace_uri: None,
                        name: "category".into(),
                        value,
                    });
                    continue;
                }
                let v = val(text.trim())?;
                if v.trim().is_empty() {
                    continue;
                }
                if v.trim().len() != v.len() {
                    return None;
                }
                match tag {
                    "title" => title = Some(v),
                    "link" => link = Some(v),
                    "guid" => guid = Some(v),
                    "comments" => comments = Some(v),
                    "pubDate" => pub_date = Some(v),
                    _ => return None,
                }
            }
            (Item, "/item") if tail.is_empty() && !empty => {
                loc = Channel;
                item_count += 1;
                if let Some(t) = title.take() {
                    if !t.is_empty() {
                        // Fallback: use size from newznab:attr if enclosure length was 0 or missing
                        if size_bytes.is_none() || size_bytes == Some(0) {
                            for (n, v) in &attrs {
                                if n == "size" {
                                    size_bytes = v.replace(',', "").parse::<i64>().ok();
                                    break;
                                }
                            }
                        }

                        // Run provider-specific extractor
                        let (languages, grabs, extra) = extract_fn(&attrs);

                        let info_url = comments
                            .as_ref()
                            .map(|c| c.split('#').next().unwrap_or(c).trim().to_string())
                            .filter(|s| !s.is_empty());

                        let mut result = SearchResult {
                            title: t,
                            attributes: {
                                attributes.shrink_to_fit();
                                std::mem::take(&mut attributes)
                            },
                            link: link.take(),
                            download_url: download_url.take(),
                            size_bytes,
                            published_at: pub_date.take(),
                            grabs,
                            languages,
                            thumbs_up: extra
                                .get("thumbs_up")
                                .and_then(|value| value.as_i64())
                                .map(|value| value as i32),
                            thumbs_down: extra
                                .get("thumbs_down")
                                .and_then(|value| value.as_i64())
                                .map(|value| value as i32),
                            subtitles: extra
                                .get("subtitles")
                                .and_then(|value| serde_json::from_value(value.clone()).ok())
                                .unwrap_or_default(),
                            password_hint: password_hint_from_extra(&extra),
                            protected: protected_from_extra(&extra),
                            provider_extra: extra,
                            guid: guid.take(),
                            info_url,
                            ..SearchResult::default()
                        };

                        // Apply standard attrs
                        let mut usenet_date = None;
                        apply_standard_attrs(&attrs, &mut result, &mut usenet_date);
                        apply_provider_extra_fields(&mut result);

                        if usenet_date.is_some() {
                            result.published_at = usenet_date;
                        }

                        // Store non-NZB enclosure type
                        if let Some(ref mime) = enclosure_type {
                            if mime != "application/x-nzb" {
                                result.provider_extra.insert(
                                    "enclosure_type".to_string(),
                                    serde_json::Value::from(mime.as_str()),
                                );
                            }
                        }

                        if results.len() < limit {
                            results.push(result);
                        }
                    }
                }
            }
            (Channel, "/channel") if tail.is_empty() && !empty => loc = Root,
            (Root, "/rss") if tail.is_empty() && !empty => loc = Closed,
            _ => return None,
        }
    }
    (loc == Closed && body.contains("<channel>")).then_some((results, api_limits, item_count))
}
