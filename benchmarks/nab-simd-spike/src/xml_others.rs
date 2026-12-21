//! simdxml 0.2.1 (structural index) and roxmltree 0.21 (DOM) walkers. Both
//! build a whole-document structure first, then one walk over it produces the
//! typed output.
use crate::model::*;
use crate::xml_mc::{attr_value_pub as attr_value, push_mixed};
use std::borrow::Cow;

// ---------------------------------------------------------------------------
// simdxml
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub enum SxMode {
    /// `simdxml::parse`: picks NEON two-stage only when quotes/tags > 5 in
    /// the first 4 KiB, otherwise its memchr scanner.
    Auto,
    /// Force the SIMD two-stage classifier.
    TwoStage,
}

pub fn sx_backend(body: &[u8]) -> &'static str {
    let sample = &body[..body.len().min(4096)];
    let lt = memchr::memchr_iter(b'<', sample).count();
    let qt = memchr::memchr_iter(b'"', sample).count();
    if qt as f64 / lt.max(1) as f64 > 5.0 { "two-stage(simd)" } else { "scalar(memchr)" }
}

pub fn simdxml(body: &str, mode: SxMode) -> PResult {
    use simdxml::index::TagType;
    let input = body.as_bytes();
    let idx = match mode {
        SxMode::Auto => simdxml::parse(input),
        SxMode::TwoStage => simdxml::index::structural::parse_two_stage(input),
    }
    .map_err(|e| match e {
        simdxml::error::SimdXmlError::UnclosedTag(_) => PErr::Truncated,
        e => malformed(e),
    })?;

    let mut feed = Feed::default();
    let mut acc = ItemAcc::default();
    let mut text = String::new();
    let mut stack: Vec<&str> = Vec::new();
    let mut nss: Vec<(usize, &str, &str)> = Vec::new();
    let mut current: Option<(&str, usize)> = None;
    let mut in_item = false;
    let (mut root, mut chan, mut chan_end, mut rss_end) = (false, false, false, false);

    for t in 0..idx.tag_count() {
        let ty = idx.tag_type(t);
        match ty {
            TagType::Open | TagType::SelfClose => {
                let empty = ty == TagType::SelfClose;
                let tag = idx.tag_name(t);
                if !empty {
                    stack.push(tag);
                }
                let depth = if empty { stack.len() + 1 } else { stack.len() };
                let all = idx.attributes(t);
                for (k, v) in &all {
                    if *k == "xmlns" {
                        nss.push((depth, "", v));
                    } else if let Some(p) = k.strip_prefix("xmlns:") {
                        nss.push((depth, p, v));
                    }
                }
                let get = |name: &str| all.iter().find(|(k, _)| *k == name).map(|(_, v)| *v);
                if tag == "error" {
                    if feed.error.is_none() && (get("code").is_some() || get("description").is_some()) {
                        let f = |v: Option<&str>| v.map_or_else(|| "unknown".to_owned(), |v| attr_value(v).map_or_else(|_| v.to_owned(), Cow::into_owned));
                        feed.error = Some((f(get("code")), f(get("description"))));
                    }
                    if !root {
                        return Ok(feed);
                    }
                } else if tag == "account" && feed.account_status.is_none() {
                    feed.account_status = get("status").map(str::to_owned);
                }
                if !root {
                    if tag != "rss" || empty {
                        return Err(PErr::InvalidRoot);
                    }
                    root = true;
                } else if !in_item {
                    if empty && is_limits_element(tag) {
                        for (k, v) in &all {
                            feed.limits.apply(k, v);
                        }
                    } else if !empty && tag == "channel" {
                        chan = true;
                    } else if !empty && tag == "item" {
                        in_item = true;
                        acc.reset();
                    }
                } else {
                    current = None;
                    if is_captured(tag) {
                        if empty {
                            if tag == "category" {
                                acc.push_category("");
                            }
                        } else {
                            current = Some((tag, t));
                        }
                    } else if tag == "enclosure" {
                        let a = |n: &str| get(n).and_then(|v| attr_value(v).ok());
                        acc.offer_enclosure(a("url").as_deref(), a("length").as_deref(), a("type").as_deref());
                    } else if is_attr_element(tag) {
                        if let (Some(n), Some(v)) = (get("name"), get("value")) {
                            let prefix = tag.split_once(':').map(|(p, _)| p);
                            let want = prefix.unwrap_or("");
                            let uri = nss.iter().rev().find(|ns| ns.1 == want).map(|ns| ns.2);
                            let n = attr_value(n).map_or_else(|_| n.to_owned(), Cow::into_owned);
                            let v = attr_value(v).map_or_else(|_| v.to_owned(), Cow::into_owned);
                            acc.push_attr(prefix, uri, n, v);
                        }
                    }
                }
                if empty {
                    while nss.last().is_some_and(|n| n.0 > stack.len()) {
                        nss.pop();
                    }
                }
            }
            TagType::Close => {
                let name = idx.tag_name(t);
                // simdxml does not check that end tags match; neither do we here.
                stack.pop();
                while nss.last().is_some_and(|n| n.0 > stack.len()) {
                    nss.pop();
                }
                if let Some((cur, open)) = current.take() {
                    if cur == name {
                        let s = idx.tag_ends[open] as usize + 1;
                        let e = idx.tag_starts[t] as usize;
                        text.clear();
                        push_mixed(&body[s..e], &mut text)?;
                        acc.set_field(cur, &text);
                    }
                }
                match name {
                    "rss" => rss_end = true,
                    "channel" => chan_end = true,
                    "item" if in_item => {
                        in_item = false;
                        acc.finish(&mut feed);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    if !root {
        return Err(PErr::InvalidRoot);
    }
    if !chan || !chan_end || !rss_end {
        return Err(PErr::Truncated);
    }
    Ok(finish_feed(feed))
}

// ---------------------------------------------------------------------------
// roxmltree (DOM baseline, not SIMD)
// ---------------------------------------------------------------------------

pub fn roxmltree(body: &str) -> PResult {
    let doc = roxmltree::Document::parse(body).map_err(|e| match e {
        roxmltree::Error::UnexpectedEndOfStream => PErr::Truncated,
        e => malformed(e),
    })?;
    let mut feed = Feed::default();
    let root = doc.root_element();
    let mut acc = ItemAcc::default();
    let mut text = String::new();
    match root.tag_name().name() {
        "rss" => {}
        "error" => {
            note(root, &mut feed);
            return Ok(feed);
        }
        _ => return Err(PErr::InvalidRoot),
    }
    if !root.children().any(|c| c.is_element() && c.tag_name().name() == "channel") {
        return Err(PErr::InvalidRoot);
    }
    for n in root.descendants().filter(|n| n.is_element()) {
        let local = n.tag_name().name();
        let prefix = n.tag_name().namespace().and_then(|u| n.lookup_prefix(u)).filter(|p| !p.is_empty());
        if local == "error" || local == "account" {
            note(n, &mut feed);
        }
        let parent = n.parent_element().map(|p| p.tag_name().name());
        if parent == Some("channel") && is_limits_element(local) {
            for a in n.attributes() {
                feed.limits.apply(a.name(), a.value());
            }
        }
        if local == "item" && parent == Some("channel") {
            acc.reset();
            for c in n.children().filter(|c| c.is_element()) {
                let cl = c.tag_name().name();
                let cp = c.tag_name().namespace().and_then(|u| c.lookup_prefix(u)).filter(|p| !p.is_empty());
                let qualified: Cow<str> = match cp {
                    Some(p) => Cow::Owned(format!("{p}:{cl}")),
                    None => Cow::Borrowed(cl),
                };
                if cp.is_none() && is_captured(cl) {
                    text.clear();
                    for t in c.children().filter(|t| t.is_text()) {
                        text.push_str(t.text().unwrap_or(""));
                    }
                    acc.set_field(cl, &text);
                } else if cp.is_none() && cl == "enclosure" {
                    acc.offer_enclosure(c.attribute("url"), c.attribute("length"), c.attribute("type"));
                } else if is_attr_element(&qualified) {
                    if let (Some(nm), Some(v)) = (c.attribute("name"), c.attribute("value")) {
                        acc.push_attr(cp, c.tag_name().namespace(), nm.to_owned(), v.to_owned());
                    }
                }
            }
            acc.finish(&mut feed);
        }
        let _ = prefix;
    }
    Ok(finish_feed(feed))
}

fn note(n: roxmltree::Node<'_, '_>, feed: &mut Feed) {
    if n.tag_name().name() == "error" {
        if feed.error.is_none() && (n.attribute("code").is_some() || n.attribute("description").is_some()) {
            feed.error = Some((
                n.attribute("code").unwrap_or("unknown").to_owned(),
                n.attribute("description").unwrap_or("unknown").to_owned(),
            ));
        }
    } else if feed.account_status.is_none() {
        feed.account_status = n.attribute("status").map(str::to_owned);
    }
}
