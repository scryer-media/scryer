//! The prototype's approach (parser-preview.rs): a hand tokenizer, with the
//! hand-written NEON search replaced by `memchr` / `memchr3` / `memmem`. No
//! `unsafe` of our own.
//!
//! `strict = true` keeps the prototype's grammar (it rejected CDATA, comments,
//! unknown elements, default namespaces, more than one prefix and `\r` in text
//! and fell back to quick-xml); `strict = false` handles them.
use crate::model::*;
use memchr::{memchr, memchr2, memchr3, memmem};
use std::borrow::Cow;

struct Ns<'a> {
    depth: usize,
    prefix: &'a str,
    uri: &'a str,
}

fn strict_reject(what: &str) -> PErr {
    PErr::Malformed(format!("strict grammar: {what}"))
}

/// Text content: EOL normalisation plus entity and character references.
fn push_text(s: &str, out: &mut String) -> Result<(), PErr> {
    let b = s.as_bytes();
    let mut pos = 0;
    while let Some(i) = memchr2(b'&', b'\r', &b[pos..]) {
        let at = pos + i;
        out.push_str(&s[pos..at]);
        if b[at] == b'\r' {
            out.push('\n');
            pos = at + 1;
            if b.get(pos) == Some(&b'\n') {
                pos += 1;
            }
            continue;
        }
        let semi = memchr(b';', &b[at + 1..]).ok_or_else(|| malformed("unterminated reference"))? + at + 1;
        let name = &s[at + 1..semi];
        match resolve_ref(name) {
            Some(Ok(c)) => out.push(c),
            Some(Err(s)) => out.push_str(s),
            None => {
                out.push('&');
                out.push_str(name);
                out.push(';');
            }
        }
        pos = semi + 1;
    }
    out.push_str(&s[pos..]);
    Ok(())
}

fn resolve_ref(name: &str) -> Option<Result<char, &'static str>> {
    if let Some(num) = name.strip_prefix('#') {
        let code = match num.strip_prefix('x') {
            Some(h) => u32::from_str_radix(h, 16).ok(),
            None => num.parse().ok(),
        };
        return code.filter(|&c| c != 0).and_then(char::from_u32).map(Ok);
    }
    Some(Err(match name {
        "lt" => "<",
        "gt" => ">",
        "amp" => "&",
        "apos" => "'",
        "quot" => "\"",
        _ => return None,
    }))
}

/// Attribute-value normalisation (XML 1.0 §3.3.3); `Err` on an unknown entity.
fn attr_value(raw: &str) -> Result<Cow<'_, str>, ()> {
    let b = raw.as_bytes();
    if memchr3(b'&', b'\r', b'\n', b).is_none() && memchr(b'\t', b).is_none() {
        return Ok(Cow::Borrowed(raw));
    }
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        match c {
            '\r' => {
                if matches!(chars.peek(), Some((_, '\n'))) {
                    chars.next();
                }
                out.push(' ');
            }
            '\n' | '\t' => out.push(' '),
            '&' => {
                let semi = raw[i + 1..].find(';').ok_or(())? + i + 1;
                match resolve_ref(&raw[i + 1..semi]) {
                    Some(Ok(c)) => out.push(c),
                    Some(Err(s)) => out.push_str(s),
                    None => return Err(()),
                }
                while let Some(&(j, _)) = chars.peek() {
                    if j > semi {
                        break;
                    }
                    chars.next();
                }
            }
            c => out.push(c),
        }
    }
    Ok(Cow::Owned(out))
}

pub fn attr_value_pub(raw: &str) -> Result<Cow<'_, str>, ()> {
    attr_value(raw)
}

/// Element content that may hold CDATA sections and comments (used by the
/// simdxml walker, which only gives tag positions).
pub fn push_mixed(s: &str, out: &mut String) -> Result<(), PErr> {
    let b = s.as_bytes();
    let mut pos = 0;
    while let Some(i) = memchr(b'<', &b[pos..]) {
        let lt = pos + i;
        push_text(&s[pos..lt], out)?;
        if b[lt..].starts_with(b"<![CDATA[") {
            let end = memmem::find(&b[lt + 9..], b"]]>").ok_or(PErr::Truncated)?;
            out.push_str(&s[lt + 9..lt + 9 + end]);
            pos = lt + 9 + end + 3;
        } else if b[lt..].starts_with(b"<!--") {
            let end = memmem::find(&b[lt + 4..], b"-->").ok_or(PErr::Truncated)?;
            pos = lt + 4 + end + 3;
        } else {
            let gt = memchr(b'>', &b[lt..]).ok_or(PErr::Truncated)?;
            pos = lt + gt + 1;
        }
    }
    push_text(&s[pos..], out)
}

/// Iterate `key="value"` pairs of a start tag's attribute text.
struct Attrs<'a> {
    s: &'a str,
    pos: usize,
    strict: bool,
}

impl<'a> Iterator for Attrs<'a> {
    type Item = Result<(&'a str, &'a str), PErr>;
    fn next(&mut self) -> Option<Self::Item> {
        let b = self.s.as_bytes();
        while self.pos < b.len() && b[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if self.pos >= b.len() {
            return None;
        }
        let start = self.pos;
        while self.pos < b.len() && b[self.pos] != b'=' && !b[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        let key = &self.s[start..self.pos];
        let before = self.pos;
        while self.pos < b.len() && b[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if b.get(self.pos) != Some(&b'=') {
            return Some(Err(malformed("attribute without value")));
        }
        self.pos += 1;
        while self.pos < b.len() && b[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if self.strict && (before != self.pos - 1) {
            return Some(Err(strict_reject("space around =")));
        }
        let q = match b.get(self.pos) {
            Some(&q @ (b'"' | b'\'')) => q,
            _ => return Some(Err(malformed("unquoted attribute"))),
        };
        let vs = self.pos + 1;
        let Some(len) = memchr(q, &b[vs..]) else {
            return Some(Err(malformed("unterminated attribute")));
        };
        self.pos = vs + len + 1;
        let v = &self.s[vs..vs + len];
        if memchr(b'<', v.as_bytes()).is_some() {
            return Some(Err(malformed("< in attribute value")));
        }
        Some(Ok((key, v)))
    }
}

fn attrs(s: &str, strict: bool) -> Attrs<'_> {
    Attrs { s, pos: 0, strict }
}

pub fn parse(body: &str, strict: bool) -> PResult {
    let b = body.as_bytes();
    let mut pos = 0;
    let mut stack: Vec<&str> = Vec::new();
    let mut nss: Vec<Ns<'_>> = Vec::new();
    let mut feed = Feed::default();
    let mut acc = ItemAcc::default();
    let mut text = String::new();
    let mut current: Option<&str> = None;
    let mut in_item = false;
    let (mut root, mut chan, mut chan_end, mut rss_end) = (false, false, false, false);
    let mut prefixes = 0usize;

    loop {
        let Some(off) = memchr(b'<', &b[pos..]) else {
            if current.is_some() {
                return Err(PErr::Truncated);
            }
            break;
        };
        let lt = pos + off;
        if current.is_some() && lt > pos {
            let seg = &body[pos..lt];
            if strict && memchr(b'\r', seg.as_bytes()).is_some() {
                return Err(strict_reject("CR in text"));
            }
            push_text(seg, &mut text)?;
        }
        let rest = &b[lt..];
        if rest.starts_with(b"<!--") {
            if strict {
                return Err(strict_reject("comment"));
            }
            let end = memmem::find(&b[lt + 4..], b"-->").ok_or(PErr::Truncated)?;
            pos = lt + 4 + end + 3;
            continue;
        }
        if rest.starts_with(b"<![CDATA[") {
            if strict {
                return Err(strict_reject("CDATA"));
            }
            let end = memmem::find(&b[lt + 9..], b"]]>").ok_or(PErr::Truncated)?;
            if current.is_some() {
                let raw = &body[lt + 9..lt + 9 + end];
                if memchr(b'\r', raw.as_bytes()).is_some() {
                    text.push_str(&raw.replace("\r\n", "\n").replace('\r', "\n"));
                } else {
                    text.push_str(raw);
                }
            }
            pos = lt + 9 + end + 3;
            continue;
        }
        if rest.starts_with(b"<?") {
            let end = memmem::find(&b[lt + 2..], b"?>").ok_or(PErr::Truncated)?;
            if strict && (root || !body[lt + 2..].starts_with("xml")) {
                return Err(strict_reject("processing instruction"));
            }
            pos = lt + 2 + end + 2;
            continue;
        }
        if rest.starts_with(b"<!") {
            // DOCTYPE and other declarations are not accepted.
            return Err(if !root { PErr::InvalidRoot } else { malformed("declaration") });
        }
        if rest.starts_with(b"</") {
            let gt = memchr(b'>', &b[lt + 2..]).ok_or(PErr::Truncated)? + lt + 2;
            let name = body[lt + 2..gt].trim_end();
            let top = stack.pop().ok_or_else(|| malformed("end tag without start"))?;
            if top != name {
                return Err(malformed(format!("mismatched end tag {name} for {top}")));
            }
            while nss.last().is_some_and(|n| n.depth > stack.len()) {
                nss.pop();
            }
            if let Some(cur) = current.take() {
                if cur == name {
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
            pos = gt + 1;
            continue;
        }
        // Start or empty tag: find the closing '>' outside quoted values.
        let mut i = lt + 1;
        let gt = loop {
            let k = memchr3(b'>', b'"', b'\'', &b[i..]).ok_or(PErr::Truncated)? + i;
            if b[k] == b'>' {
                break k;
            }
            let q = memchr(b[k], &b[k + 1..]).ok_or(PErr::Truncated)?;
            i = k + 1 + q + 1;
        };
        pos = gt + 1;
        let inner = &body[lt + 1..gt];
        let (inner, empty) = match inner.strip_suffix('/') {
            Some(s) => (s, true),
            None => (inner, false),
        };
        let name_end = inner
            .as_bytes()
            .iter()
            .position(|c| c.is_ascii_whitespace())
            .unwrap_or(inner.len());
        let tag = &inner[..name_end];
        let raw_attrs = &inner[name_end..];
        if tag.is_empty() {
            return Err(malformed("empty tag name"));
        }
        if !empty {
            stack.push(tag);
        }
        let depth = if empty { stack.len() + 1 } else { stack.len() };
        if memmem::find(raw_attrs.as_bytes(), b"xmlns").is_some() {
            for a in attrs(raw_attrs, strict) {
                let (k, v) = a?;
                if k == "xmlns" {
                    if strict {
                        return Err(strict_reject("default namespace"));
                    }
                    nss.push(Ns { depth, prefix: "", uri: v });
                } else if let Some(p) = k.strip_prefix("xmlns:") {
                    prefixes += 1;
                    if strict && prefixes > 1 {
                        return Err(strict_reject("more than one namespace prefix"));
                    }
                    nss.push(Ns { depth, prefix: p, uri: v });
                }
            }
        }
        if tag == "error" || tag == "account" {
            note_error(tag, raw_attrs, &mut feed)?;
            if !root && tag == "error" {
                return Ok(feed);
            }
        }
        if !root {
            if tag != "rss" || empty {
                return Err(PErr::InvalidRoot);
            }
            root = true;
        } else if !in_item {
            if empty {
                if is_limits_element(tag) {
                    for a in attrs(raw_attrs, false) {
                        let (k, v) = a?;
                        feed.limits.apply(k, v);
                    }
                } else if strict && !tag.ends_with(":response") {
                    return Err(strict_reject("unknown channel element"));
                }
            } else if tag == "channel" {
                chan = true;
            } else if tag == "item" {
                in_item = true;
                acc.reset();
                current = None;
            } else if strict && !matches!(tag, "title" | "link" | "description") {
                return Err(strict_reject("unknown channel element"));
            }
        } else {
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
                let (mut url, mut len, mut ty) = (None, None, None);
                for a in attrs(raw_attrs, strict) {
                    let (k, v) = a?;
                    match k {
                        "url" => url = attr_value(v).ok(),
                        "length" => len = attr_value(v).ok(),
                        "type" => ty = attr_value(v).ok(),
                        _ => {}
                    }
                }
                acc.offer_enclosure(url.as_deref(), len.as_deref(), ty.as_deref());
            } else if is_attr_element(tag) {
                let (mut n, mut v) = (None, None);
                for a in attrs(raw_attrs, strict) {
                    let (k, val) = a?;
                    match k {
                        "name" => n = Some(val),
                        "value" => v = Some(val),
                        _ => {}
                    }
                }
                if let (Some(n), Some(v)) = (n, v) {
                    let prefix = tag.split_once(':').map(|(p, _)| p);
                    let want = prefix.unwrap_or("");
                    let uri = nss.iter().rev().find(|ns| ns.prefix == want).map(|ns| ns.uri);
                    let n = attr_value(n).map_or_else(|_| n.to_owned(), Cow::into_owned);
                    let v = attr_value(v).map_or_else(|_| v.to_owned(), Cow::into_owned);
                    acc.push_attr(prefix, uri, n, v);
                }
            } else if strict && tag != "description" {
                return Err(strict_reject("unknown item element"));
            }
        }
        if empty {
            while nss.last().is_some_and(|n| n.depth > stack.len()) {
                nss.pop();
            }
        }
    }
    if !root {
        return Err(PErr::InvalidRoot);
    }
    if !stack.is_empty() || !chan || !chan_end || !rss_end {
        return Err(PErr::Truncated);
    }
    Ok(finish_feed(feed))
}

fn note_error(tag: &str, raw: &str, feed: &mut Feed) -> Result<(), PErr> {
    if tag == "error" {
        if feed.error.is_some() {
            return Ok(());
        }
        let (mut code, mut desc) = (None, None);
        for a in attrs(raw, false) {
            let (k, v) = a?;
            let val = || attr_value(v).map_or_else(|_| v.to_owned(), Cow::into_owned);
            match k {
                "code" => code = Some(val()),
                "description" => desc = Some(val()),
                _ => {}
            }
        }
        if code.is_some() || desc.is_some() {
            feed.error = Some((code.unwrap_or_else(|| "unknown".into()), desc.unwrap_or_else(|| "unknown".into())));
        }
    } else if feed.account_status.is_none() {
        for a in attrs(raw, false) {
            let (k, v) = a?;
            if k == "status" {
                feed.account_status = Some(v.to_owned());
                break;
            }
        }
    }
    Ok(())
}
