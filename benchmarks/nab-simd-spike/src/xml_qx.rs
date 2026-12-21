//! quick-xml 0.42 options.
//!
//! - `multipass`: the plugin's current shape for one successful search page:
//!   lossy body copy, a clone held while the fallback check runs,
//!   `parse_error_xml` twice, then the plugin-style feed parse (owned tag names
//!   per event, every `attr` decoded twice, a pairs list beside the attributes).
//! - `plugin_style`: the same feed parse alone, with error/account folded in so
//!   it is one traversal; isolates the walks and copies from the decode style.
//! - `lean`: borrowed events, one decode per attribute, one traversal.
use crate::model::*;
use quick_xml::events::{BytesStart, Event};
use quick_xml::name::ResolveResult;
use quick_xml::{NsReader, Reader, XmlVersion};
use std::borrow::Cow;

fn map_err(e: quick_xml::Error) -> PErr {
    use quick_xml::errors::{IllFormedError, SyntaxError};
    match e {
        quick_xml::Error::Syntax(
            SyntaxError::UnclosedTag
            | SyntaxError::UnclosedComment
            | SyntaxError::UnclosedCData
            | SyntaxError::UnclosedPI
            | SyntaxError::UnclosedXmlDecl
            | SyntaxError::UnclosedDoctype
            | SyntaxError::UnclosedDoubleQuotedAttributeValue
            | SyntaxError::UnclosedSingleQuotedAttributeValue,
        ) => PErr::Truncated,
        quick_xml::Error::IllFormed(IllFormedError::MissingEndTag(_)) => PErr::Truncated,
        e => malformed(e),
    }
}

fn attr_raw_or_normalized(a: &quick_xml::events::attributes::Attribute<'_>) -> String {
    match a.normalized_value(XmlVersion::Implicit1_0) {
        Ok(v) => v.into_owned(),
        Err(_) => a.value.to_string(),
    }
}

fn attr_cow<'a>(a: &quick_xml::events::attributes::Attribute<'a>) -> Cow<'a, str> {
    match a.normalized_value(XmlVersion::Implicit1_0) {
        Ok(v) => v,
        Err(_) => a.value.clone(),
    }
}

fn push_general_ref(text: &mut String, r: &quick_xml::events::BytesRef<'_>) {
    if let Ok(Some(ch)) = r.resolve_char_ref() {
        text.push(ch);
        return;
    }
    let name = r.xml10_content();
    match quick_xml::escape::resolve_predefined_entity(&name) {
        Some(s) => text.push_str(s),
        None => {
            text.push('&');
            text.push_str(&name);
            text.push(';');
        }
    }
}

fn read_error(e: &BytesStart<'_>) -> Option<(String, String)> {
    let (mut code, mut desc) = (None, None);
    for a in e.attributes().flatten() {
        match a.key.as_ref() {
            "code" => code = Some(attr_raw_or_normalized(&a)),
            "description" => desc = Some(attr_raw_or_normalized(&a)),
            _ => {}
        }
    }
    if code.is_none() && desc.is_none() {
        return None;
    }
    Some((code.unwrap_or_else(|| "unknown".into()), desc.unwrap_or_else(|| "unknown".into())))
}

fn read_status(e: &BytesStart<'_>) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == "status")
        .map(|a| a.value.to_string())
}

fn enclosure(e: &BytesStart<'_>, acc: &mut ItemAcc) {
    let (mut url, mut len, mut ty) = (None, None, None);
    for a in e.attributes().flatten() {
        match a.key.as_ref() {
            "url" => url = a.normalized_value(XmlVersion::Implicit1_0).ok(),
            "length" => len = a.normalized_value(XmlVersion::Implicit1_0).ok(),
            "type" => ty = a.normalized_value(XmlVersion::Implicit1_0).ok(),
            _ => {}
        }
    }
    acc.offer_enclosure(url.as_deref(), len.as_deref(), ty.as_deref());
}

// ---------------------------------------------------------------------------
// Plugin shape
// ---------------------------------------------------------------------------

/// Port of the plugin's `parse_error_xml`: a full walk unless an error is found.
pub fn parse_error_xml(body: &str) -> (Option<(String, String)>, Option<String>) {
    let mut reader = Reader::from_str(body);
    let mut buf = Vec::new();
    let mut status = None;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(ref e)) | Ok(Event::Start(ref e)) if e.name().as_ref() == "error" => {
                if let Some(err) = read_error(e) {
                    return (Some(err), status);
                }
            }
            Ok(Event::Empty(ref e)) | Ok(Event::Start(ref e)) if e.name().as_ref() == "account" => {
                if status.is_none() {
                    status = read_status(e);
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    (None, status)
}

fn plugin_push_attr_element(e: &BytesStart<'_>, pairs: &mut Vec<(String, String)>) {
    let (mut n, mut v) = (None, None);
    for a in e.attributes().flatten() {
        match a.key.as_ref() {
            "name" => n = Some(attr_raw_or_normalized(&a)),
            "value" => v = Some(attr_raw_or_normalized(&a)),
            _ => {}
        }
    }
    if let (Some(n), Some(v)) = (n, v) {
        pairs.push((n, v));
    }
}

fn plugin_push_original(e: &BytesStart<'_>, r: &quick_xml::name::NamespaceResolver, acc: &mut ItemAcc) {
    let mut pairs = Vec::new();
    plugin_push_attr_element(e, &mut pairs);
    let q = e.name();
    let ns = q.as_ref().split_once(':').map(|(p, _)| p.to_owned());
    let uri = match r.resolve_element(q).0 {
        ResolveResult::Bound(u) => Some(u.as_ref().to_owned()),
        _ => None,
    };
    for (name, value) in pairs {
        acc.push_attr(ns.as_deref(), uri.as_deref(), name, value);
    }
}

/// The plugin's `parse_newznab_xml` loop over our typed output. With
/// `inline_errors`, `<error>`/`<account>` are read in the same walk.
pub fn plugin_style(body: &str, inline_errors: bool) -> PResult {
    let mut reader = NsReader::from_str(body);
    let mut buf = Vec::new();
    let mut feed = Feed::default();
    let mut acc = ItemAcc::default();
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut text = String::new();
    let mut in_item = false;
    let mut current: Option<String> = None;
    let (mut root, mut chan, mut chan_end, mut rss_end) = (false, false, false, false);
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let tag = e.name().as_ref().to_string();
                if inline_errors && (tag == "error" || tag == "account") {
                    note_error(e, &tag, &mut feed);
                }
                if !root {
                    if inline_errors && tag == "error" {
                        return Ok(feed);
                    }
                    if tag != "rss" {
                        return Err(PErr::InvalidRoot);
                    }
                    root = true;
                } else if tag == "channel" {
                    chan = true;
                } else if tag == "item" {
                    in_item = true;
                    acc.reset();
                    pairs.clear();
                    current = None;
                } else if in_item {
                    text.clear();
                    match tag.as_str() {
                        t if is_captured(t) => current = Some(tag),
                        "enclosure" => enclosure(e, &mut acc),
                        t if is_attr_element(t) => {
                            plugin_push_attr_element(e, &mut pairs);
                            plugin_push_original(e, reader.resolver(), &mut acc);
                            current = None;
                        }
                        _ => current = None,
                    }
                }
            }
            Ok(Event::Empty(ref e)) => {
                let tag = e.name().as_ref().to_string();
                if inline_errors && (tag == "error" || tag == "account") {
                    note_error(e, &tag, &mut feed);
                    if !root && tag == "error" {
                        return Ok(feed);
                    }
                }
                if !in_item {
                    if is_limits_element(&tag) {
                        for a in e.attributes().flatten() {
                            feed.limits.apply(a.key.as_ref(), &a.value);
                        }
                    }
                } else if is_attr_element(&tag) {
                    plugin_push_attr_element(e, &mut pairs);
                    plugin_push_original(e, reader.resolver(), &mut acc);
                } else if tag == "category" {
                    acc.push_category("");
                } else if tag == "enclosure" {
                    enclosure(e, &mut acc);
                }
            }
            Ok(Event::Text(ref e)) if in_item && current.is_some() => text.push_str(&e.xml10_content()),
            Ok(Event::GeneralRef(ref e)) if in_item && current.is_some() => push_general_ref(&mut text, e),
            Ok(Event::CData(ref e)) if in_item && current.is_some() => text.push_str(&e.xml10_content()),
            Ok(Event::End(ref e)) => {
                let tag = e.name().as_ref().to_string();
                if in_item && current.as_deref() == Some(tag.as_str()) {
                    if tag == "category" {
                        acc.push_category(&text.clone());
                    }
                    let value = text.trim().to_string();
                    text.clear();
                    if !value.is_empty() {
                        if tag == "category" {
                            if value.chars().all(|c| c.is_ascii_digit()) {
                                pairs.push(("category".to_string(), value));
                            }
                        } else {
                            acc.set_field(&tag, &value);
                        }
                    }
                }
                match tag.as_str() {
                    "rss" => rss_end = true,
                    "channel" => chan_end = true,
                    "item" if in_item => {
                        in_item = false;
                        acc.finish(&mut feed);
                    }
                    _ => {}
                }
                current = None;
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(map_err(e)),
            _ => {}
        }
        buf.clear();
    }
    if !root {
        return Err(PErr::InvalidRoot);
    }
    if !chan || !chan_end || !rss_end {
        return Err(PErr::Truncated);
    }
    Ok(finish_feed(feed))
}

fn note_error(e: &BytesStart<'_>, tag: &str, feed: &mut Feed) {
    if tag == "error" {
        if feed.error.is_none() {
            feed.error = read_error(e);
        }
    } else if feed.account_status.is_none() {
        feed.account_status = read_status(e);
    }
}

/// The plugin's current walk count for one successful (non-movie) search page.
/// `bytes` is the HTTP body as the host hands it over.
pub fn multipass(bytes: &[u8]) -> PResult {
    // polite_http_get: String::from_utf8_lossy(&resp.body).to_string()
    let body = String::from_utf8_lossy(bytes).to_string();
    // execute_tiered_search: last_response = Some((status, body.clone()))
    let held = body.clone();
    // search_response_needs_fallback: parse_error_xml, parse_error_json, is_empty_response
    let (err, status) = parse_error_xml(&body);
    let json_err = serde_json::from_str::<serde_json::Value>(&body).is_ok();
    let looks_empty = !body.trim_start().contains("<item");
    std::hint::black_box((&err, json_err, looks_empty));
    drop(held);
    // search_with_paging: parse_error_xml again, then parse_newznab_feed.
    let (err, status2) = parse_error_xml(&body);
    std::hint::black_box(&status);
    if let Some(err) = err {
        return Ok(Feed { error: Some(err), account_status: status2, ..Feed::default() });
    }
    let mut feed = plugin_style(&body, false)?;
    feed.account_status = status2;
    Ok(feed)
}

// ---------------------------------------------------------------------------
// Lean single pass
// ---------------------------------------------------------------------------

pub fn lean(body: &str) -> PResult {
    let mut reader = NsReader::from_str(body);
    let mut feed = Feed::default();
    let mut acc = ItemAcc::default();
    let mut text = String::new();
    let mut in_item = false;
    let mut current: Option<&str> = None;
    let (mut root, mut chan, mut chan_end, mut rss_end) = (false, false, false, false);
    loop {
        let ev = reader.read_event();
        match ev {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let empty = matches!(ev, Ok(Event::Empty(_)));
                // Borrow the name from the input, not from the event.
                let tag: &str = qname_in(body, e);
                if tag == "error" || tag == "account" {
                    note_error(e, tag, &mut feed);
                    if !root && tag == "error" {
                        return Ok(feed);
                    }
                }
                if !root {
                    if tag != "rss" || empty {
                        return Err(PErr::InvalidRoot);
                    }
                    root = true;
                    continue;
                }
                if !in_item {
                    if empty {
                        if is_limits_element(tag) {
                            for a in e.attributes().flatten() {
                                feed.limits.apply(a.key.as_ref(), &a.value);
                            }
                        }
                    } else if tag == "channel" {
                        chan = true;
                    } else if tag == "item" {
                        in_item = true;
                        acc.reset();
                        current = None;
                    }
                    continue;
                }
                if !empty {
                    text.clear();
                    current = None;
                }
                if is_captured(tag) {
                    if empty {
                        if tag == "category" {
                            acc.push_category("");
                        }
                    } else {
                        current = Some(tag);
                    }
                } else if tag == "enclosure" {
                    enclosure(e, &mut acc);
                } else if is_attr_element(tag) {
                    let (mut n, mut v) = (None, None);
                    for a in e.attributes().flatten() {
                        match a.key.as_ref() {
                            "name" => n = Some(attr_cow(&a)),
                            "value" => v = Some(attr_cow(&a)),
                            _ => {}
                        }
                    }
                    if let (Some(n), Some(v)) = (n, v) {
                        let prefix = tag.split_once(':').map(|(p, _)| p);
                        let uri = match reader.resolver().resolve_element(e.name()).0 {
                            ResolveResult::Bound(u) => Some(u.into_inner()),
                            _ => None,
                        };
                        acc.push_attr(prefix, uri, n.into_owned(), v.into_owned());
                    }
                }
            }
            Ok(Event::Text(ref e)) if current.is_some() => text.push_str(&e.xml10_content()),
            Ok(Event::GeneralRef(ref e)) if current.is_some() => push_general_ref(&mut text, e),
            Ok(Event::CData(ref e)) if current.is_some() => text.push_str(&e.xml10_content()),
            Ok(Event::End(ref e)) => {
                let tag = e.name();
                let tag = tag.as_ref();
                if let Some(cur) = current.take() {
                    if cur == tag {
                        acc.set_field(cur, &text);
                    }
                }
                match tag {
                    "rss" => rss_end = true,
                    "channel" => chan_end = true,
                    "item" if in_item => {
                        in_item = false;
                        acc.finish(&mut feed);
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(map_err(e)),
            _ => {}
        }
    }
    if !chan || !chan_end || !rss_end {
        return Err(if root { PErr::Truncated } else { PErr::InvalidRoot });
    }
    Ok(finish_feed(feed))
}

/// The element name as a slice of the input (events from `from_str` borrow it).
fn qname_in<'a>(body: &'a str, e: &BytesStart<'_>) -> &'a str {
    let n = e.name();
    let s: &str = n.as_ref();
    let base = body.as_ptr() as usize;
    let p = s.as_ptr() as usize;
    if p >= base && p + s.len() <= base + body.len() {
        &body[p - base..p - base + s.len()]
    } else {
        // Not borrowed from the input: fall back to an interned known name.
        intern(s)
    }
}

fn intern(s: &str) -> &'static str {
    for k in ["rss", "channel", "item", "title", "guid", "link", "comments", "pubDate", "category", "enclosure", "attr", "error", "account"] {
        if k == s {
            return k;
        }
    }
    if s.ends_with(":attr") {
        return "x:attr";
    }
    if is_limits_element(s) {
        return "limits";
    }
    "?"
}
