//! JSON options. `plugin` structs are the plugin's `NewznabJsonResponse`
//! family verbatim (owned `String`, `#[serde(untagged)]` one-or-many);
//! `borrowed` structs borrow from the input through a one-or-many visitor.
use crate::model::*;
use serde::de::{self, Deserializer, MapAccess, SeqAccess, Visitor};
use serde::Deserialize;
use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;

// ---------------------------------------------------------------------------
// Plugin structs (verbatim shapes)
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct NewznabJsonResponse {
    channel: Option<NewznabJsonChannel>,
    error: Option<NewznabJsonErrorNode>,
    #[serde(default, alias = "apilimits")]
    limits: Option<NewznabJsonLimitsNode>,
}
#[derive(Deserialize)]
struct NewznabJsonLimitsNode {
    #[serde(rename = "@attributes", default)]
    attributes: Option<NewznabJsonLimitsAttrs>,
}
#[derive(Deserialize, Default)]
struct NewznabJsonLimitsAttrs {
    #[serde(default, alias = "apicurrent")]
    api_current: Option<String>,
    #[serde(default, alias = "apimax")]
    api_max: Option<String>,
    #[serde(default, alias = "grabcurrent")]
    grab_current: Option<String>,
    #[serde(default, alias = "grabmax")]
    grab_max: Option<String>,
}
#[derive(Deserialize)]
struct NewznabJsonChannel {
    item: Option<NewznabJsonItems>,
    account: Option<NewznabJsonAccountNode>,
}
#[derive(Deserialize)]
struct NewznabJsonAccountNode {
    #[serde(rename = "@attributes")]
    attributes: Option<NewznabJsonAccountAttrs>,
}
#[derive(Deserialize)]
struct NewznabJsonAccountAttrs {
    status: Option<String>,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum NewznabJsonItems {
    Many(Vec<NewznabJsonItem>),
    One(Box<NewznabJsonItem>),
}
#[derive(Deserialize)]
struct NewznabJsonItem {
    title: Option<String>,
    guid: Option<String>,
    link: Option<String>,
    comments: Option<String>,
    #[serde(rename = "pubDate")]
    pub_date: Option<String>,
    enclosure: Option<NewznabJsonEnclosure>,
    attr: Option<NewznabJsonAttributes>,
    #[serde(rename = "newznab:attr")]
    newznab_attr: Option<NewznabJsonAttributes>,
    #[serde(rename = "torznab:attr")]
    torznab_attr: Option<NewznabJsonAttributes>,
    #[serde(default)]
    category: Option<NewznabJsonCategories>,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum NewznabJsonCategories {
    One(String),
    Many(Vec<String>),
}
#[derive(Deserialize)]
struct NewznabJsonEnclosure {
    #[serde(rename = "@attributes")]
    attributes: Option<NewznabJsonEnclosureAttrs>,
}
#[derive(Deserialize)]
struct NewznabJsonEnclosureAttrs {
    url: Option<String>,
    length: Option<String>,
    #[serde(rename = "type")]
    mime_type: Option<String>,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum NewznabJsonAttributes {
    Many(Vec<NewznabJsonAttributeNode>),
    One(Box<NewznabJsonAttributeNode>),
}
#[derive(Deserialize)]
struct NewznabJsonAttributeNode {
    #[serde(rename = "@attributes")]
    attributes: Option<NewznabJsonAttributeAttrs>,
}
#[derive(Deserialize)]
struct NewznabJsonAttributeAttrs {
    name: Option<String>,
    value: Option<String>,
}
#[derive(Deserialize)]
struct NewznabJsonErrorNode {
    #[serde(rename = "@attributes")]
    attributes: Option<NewznabJsonErrorAttrs>,
}
#[derive(Deserialize)]
struct NewznabJsonErrorAttrs {
    code: Option<String>,
    description: Option<String>,
}

pub fn plugin_to_feed(p: NewznabJsonResponse) -> PResult {
    let mut feed = Feed::default();
    if let Some(a) = p.error.and_then(|e| e.attributes) {
        feed.error = Some((a.code.unwrap_or_else(|| "unknown".into()), a.description.unwrap_or_else(|| "unknown".into())));
    }
    if let Some(l) = p.limits {
        let a = l.attributes.unwrap_or_default();
        feed.limits = Limits {
            api_current: a.api_current.and_then(|v| v.parse().ok()),
            api_max: a.api_max.and_then(|v| v.parse().ok()),
            grab_current: a.grab_current.and_then(|v| v.parse().ok()),
            grab_max: a.grab_max.and_then(|v| v.parse().ok()),
        };
    }
    let Some(channel) = p.channel else {
        return if feed.error.is_some() { Ok(feed) } else { Err(PErr::InvalidRoot) };
    };
    feed.account_status = channel.account.and_then(|a| a.attributes).and_then(|a| a.status);
    let items = match channel.item {
        Some(NewznabJsonItems::Many(v)) => v,
        Some(NewznabJsonItems::One(v)) => vec![*v],
        None => vec![],
    };
    feed.item_count = items.len();
    for item in items {
        let Some(title) = item.title else { continue };
        let mut attributes = Vec::new();
        for (ns, group) in [(None, item.attr), (Some("newznab"), item.newznab_attr), (Some("torznab"), item.torznab_attr)] {
            let nodes = match group {
                Some(NewznabJsonAttributes::Many(v)) => v,
                Some(NewznabJsonAttributes::One(v)) => vec![*v],
                None => vec![],
            };
            for node in nodes {
                if let Some(NewznabJsonAttributeAttrs { name: Some(name), value: Some(value) }) = node.attributes {
                    attributes.push(Attr { origin: Origin::Attribute, prefix: ns.map(str::to_owned), uri: None, name, value });
                }
            }
        }
        let cats = match item.category {
            Some(NewznabJsonCategories::One(v)) => vec![v],
            Some(NewznabJsonCategories::Many(v)) => v,
            None => vec![],
        };
        for c in cats {
            attributes.push(Attr { origin: Origin::Element, prefix: None, uri: None, name: "category".into(), value: c });
        }
        attributes.shrink_to_fit();
        let enclosure = item.enclosure.and_then(|e| e.attributes).and_then(|a| {
            Some(Enclosure { url: a.url?, length: a.length.as_deref().and_then(parse_len), mime: a.mime_type })
        });
        feed.items.push(Release { title, guid: item.guid, link: item.link, comments: item.comments, pub_date: item.pub_date, enclosure, attributes });
    }
    Ok(finish_feed(feed))
}

pub fn serde_json_err(e: serde_json::Error) -> PErr {
    if e.classify() == serde_json::error::Category::Eof { PErr::Truncated } else { malformed(e) }
}

pub fn simd_err(e: simd_json::Error) -> PErr {
    if e.is_eof() { PErr::Truncated } else { malformed(e) }
}

pub fn sonic_err(e: sonic_rs::Error) -> PErr {
    if e.is_eof() { PErr::Truncated } else { malformed(e) }
}

/// The plugin's current walk count for one successful (non-movie) JSON page.
pub fn multipass(bytes: &[u8]) -> PResult {
    let body = String::from_utf8_lossy(bytes).to_string();
    let held = body.clone();
    // search_response_needs_fallback: parse_error_xml (quick-xml over the JSON
    // text), parse_error_json (full typed parse), is_empty_response (Value
    // parse plus a clone of the channel).
    let x = crate::xml_qx::parse_error_xml(&body);
    let e1 = serde_json::from_str::<NewznabJsonResponse>(&body).ok().map(|p| p.error.is_some());
    let empty = serde_json::from_str::<serde_json::Value>(body.trim_start())
        .ok()
        .and_then(|v| v.get("channel").cloned())
        .is_some_and(|c| match c.get("item") {
            None | Some(serde_json::Value::Null) => true,
            Some(serde_json::Value::Array(items)) => items.is_empty(),
            _ => false,
        });
    std::hint::black_box((&x, e1, empty));
    drop(held);
    // search_with_paging: parse_error_json again, then parse_newznab_json.
    let e2 = serde_json::from_str::<NewznabJsonResponse>(&body).ok();
    if let Some(p) = e2 {
        if p.error.is_some() {
            return plugin_to_feed(p);
        }
    }
    plugin_to_feed(serde_json::from_str(&body).map_err(serde_json_err)?)
}

// ---------------------------------------------------------------------------
// Borrowed structs
// ---------------------------------------------------------------------------

/// A string that borrows from the input when the parser can hand out a
/// borrowed slice (no escapes for serde_json/sonic-rs; always for simd-json,
/// which unescapes in place).
pub struct BStr<'a>(pub Cow<'a, str>);

impl<'de: 'a, 'a> Deserialize<'de> for BStr<'a> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V<'a>(PhantomData<&'a ()>);
        impl<'de: 'a, 'a> Visitor<'de> for V<'a> {
            type Value = BStr<'a>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a string")
            }
            fn visit_borrowed_str<E: de::Error>(self, v: &'de str) -> Result<Self::Value, E> {
                Ok(BStr(Cow::Borrowed(v)))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(BStr(Cow::Owned(v.to_owned())))
            }
            fn visit_string<E: de::Error>(self, v: String) -> Result<Self::Value, E> {
                Ok(BStr(Cow::Owned(v)))
            }
        }
        d.deserialize_str(V(PhantomData))
    }
}

impl BStr<'_> {
    fn s(&self) -> &str {
        &self.0
    }
}

/// One value or an array of them, without serde's untagged-enum buffering.
pub struct OneOrMany<T>(pub Vec<T>);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for OneOrMany<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for V<T> {
            type Value = OneOrMany<T>;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("one value or an array")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut s: A) -> Result<Self::Value, A::Error> {
                let mut v = Vec::with_capacity(s.size_hint().unwrap_or(0).min(64));
                while let Some(x) = s.next_element()? {
                    v.push(x);
                }
                Ok(OneOrMany(v))
            }
            fn visit_map<A: MapAccess<'de>>(self, m: A) -> Result<Self::Value, A::Error> {
                Ok(OneOrMany(vec![T::deserialize(de::value::MapAccessDeserializer::new(m))?]))
            }
            fn visit_borrowed_str<E: de::Error>(self, v: &'de str) -> Result<Self::Value, E> {
                Ok(OneOrMany(vec![T::deserialize(de::value::BorrowedStrDeserializer::new(v))?]))
            }
            fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(OneOrMany(vec![T::deserialize(de::value::StringDeserializer::new(v.to_owned()))?]))
            }
            fn visit_string<E: de::Error>(self, v: String) -> Result<Self::Value, E> {
                Ok(OneOrMany(vec![T::deserialize(de::value::StringDeserializer::new(v))?]))
            }
        }
        d.deserialize_any(V(PhantomData))
    }
}

#[derive(Deserialize)]
pub struct BResp<'a> {
    #[serde(borrow)]
    channel: Option<BChannel<'a>>,
    #[serde(borrow)]
    error: Option<BNode<BError<'a>>>,
    #[serde(default, alias = "apilimits", borrow)]
    limits: Option<BNode<BLimits<'a>>>,
}
#[derive(Deserialize)]
struct BNode<T> {
    #[serde(rename = "@attributes")]
    attributes: Option<T>,
}
#[derive(Deserialize)]
struct BLimits<'a> {
    #[serde(default, alias = "apicurrent", borrow)]
    api_current: Option<BStr<'a>>,
    #[serde(default, alias = "apimax", borrow)]
    api_max: Option<BStr<'a>>,
    #[serde(default, alias = "grabcurrent", borrow)]
    grab_current: Option<BStr<'a>>,
    #[serde(default, alias = "grabmax", borrow)]
    grab_max: Option<BStr<'a>>,
}
#[derive(Deserialize)]
struct BChannel<'a> {
    #[serde(borrow)]
    item: Option<OneOrMany<BItem<'a>>>,
    #[serde(borrow)]
    account: Option<BNode<BAccount<'a>>>,
}
#[derive(Deserialize)]
struct BAccount<'a> {
    #[serde(borrow)]
    status: Option<BStr<'a>>,
}
#[derive(Deserialize)]
struct BItem<'a> {
    #[serde(borrow)]
    title: Option<BStr<'a>>,
    #[serde(borrow)]
    guid: Option<BStr<'a>>,
    #[serde(borrow)]
    link: Option<BStr<'a>>,
    #[serde(borrow)]
    comments: Option<BStr<'a>>,
    #[serde(rename = "pubDate", borrow)]
    pub_date: Option<BStr<'a>>,
    #[serde(borrow)]
    enclosure: Option<BNode<BEnc<'a>>>,
    #[serde(borrow)]
    attr: Option<OneOrMany<BNode<BAttr<'a>>>>,
    #[serde(rename = "newznab:attr", borrow)]
    newznab_attr: Option<OneOrMany<BNode<BAttr<'a>>>>,
    #[serde(rename = "torznab:attr", borrow)]
    torznab_attr: Option<OneOrMany<BNode<BAttr<'a>>>>,
    #[serde(default, borrow)]
    category: Option<OneOrMany<BStr<'a>>>,
}
#[derive(Deserialize)]
struct BEnc<'a> {
    #[serde(borrow)]
    url: Option<BStr<'a>>,
    #[serde(borrow)]
    length: Option<BStr<'a>>,
    #[serde(rename = "type", borrow)]
    mime_type: Option<BStr<'a>>,
}
#[derive(Deserialize)]
struct BAttr<'a> {
    #[serde(borrow)]
    name: Option<BStr<'a>>,
    #[serde(borrow)]
    value: Option<BStr<'a>>,
}
#[derive(Deserialize)]
struct BError<'a> {
    #[serde(borrow)]
    code: Option<BStr<'a>>,
    #[serde(borrow)]
    description: Option<BStr<'a>>,
}

fn own(s: Option<BStr<'_>>) -> Option<String> {
    s.map(|s| s.0.into_owned())
}

pub fn borrowed_to_feed(p: BResp<'_>) -> PResult {
    let mut feed = Feed::default();
    if let Some(a) = p.error.and_then(|e| e.attributes) {
        feed.error = Some((own(a.code).unwrap_or_else(|| "unknown".into()), own(a.description).unwrap_or_else(|| "unknown".into())));
    }
    if let Some(a) = p.limits.and_then(|l| l.attributes) {
        let n = |v: Option<BStr<'_>>| v.and_then(|v| v.s().parse().ok());
        feed.limits = Limits { api_current: n(a.api_current), api_max: n(a.api_max), grab_current: n(a.grab_current), grab_max: n(a.grab_max) };
    }
    let Some(channel) = p.channel else {
        return if feed.error.is_some() { Ok(feed) } else { Err(PErr::InvalidRoot) };
    };
    feed.account_status = channel.account.and_then(|a| a.attributes).and_then(|a| own(a.status));
    let items = channel.item.map(|i| i.0).unwrap_or_default();
    feed.item_count = items.len();
    feed.items.reserve_exact(items.len());
    for item in items {
        let Some(title) = item.title else { continue };
        let mut attributes = Vec::new();
        for (ns, group) in [(None, item.attr), (Some("newznab"), item.newznab_attr), (Some("torznab"), item.torznab_attr)] {
            for node in group.map(|g| g.0).unwrap_or_default() {
                if let Some(BAttr { name: Some(name), value: Some(value) }) = node.attributes {
                    attributes.push(Attr { origin: Origin::Attribute, prefix: ns.map(str::to_owned), uri: None, name: name.0.into_owned(), value: value.0.into_owned() });
                }
            }
        }
        for c in item.category.map(|c| c.0).unwrap_or_default() {
            attributes.push(Attr { origin: Origin::Element, prefix: None, uri: None, name: "category".into(), value: c.0.into_owned() });
        }
        attributes.shrink_to_fit();
        let enclosure = item.enclosure.and_then(|e| e.attributes).and_then(|a| {
            Some(Enclosure { url: own(a.url)?, length: a.length.as_ref().and_then(|l| parse_len(l.s())), mime: own(a.mime_type) })
        });
        feed.items.push(Release {
            title: title.0.into_owned(),
            guid: own(item.guid),
            link: own(item.link),
            comments: own(item.comments),
            pub_date: own(item.pub_date),
            enclosure,
            attributes,
        });
    }
    Ok(finish_feed(feed))
}

// ---------------------------------------------------------------------------
// simd-json tape walk (no serde)
// ---------------------------------------------------------------------------

pub fn tape_to_feed(tape: &simd_json::tape::Tape<'_>) -> PResult {
    use simd_json::prelude::*;
    let root = tape.as_value();
    let root = root.as_object().ok_or(PErr::InvalidRoot)?;
    let mut feed = Feed::default();
    let mut channel = None;
    
    for (k, v) in root.iter() {
        match k {
            "channel" => channel = Some(v),
            "error" => {
                if let Some(a) = attrs_of(v) {
                    let f = |n: &str| a.get(n).and_then(|x| x.into_string()).unwrap_or("unknown").to_owned();
                    feed.error = Some((f("code"), f("description")));
                }
            }
            "limits" | "apilimits" => {
                if let Some(a) = attrs_of(v) {
                    for (lk, lv) in a.iter() {
                        if let Some(s) = lv.into_string() {
                            feed.limits.apply(lk, s);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let Some(channel) = channel.and_then(|c| c.as_object()) else {
        return if feed.error.is_some() { Ok(feed) } else { Err(PErr::InvalidRoot) };
    };
    let mut one = Vec::new();
    for (k, v) in channel.iter() {
        match k {
            "account" => {
                feed.account_status = attrs_of(v).and_then(|a| a.get("status")).and_then(|s| s.into_string()).map(str::to_owned);
            }
            "item" => {
                one.clear();
                if let Some(arr) = v.as_array() {
                    one.extend(arr.iter());
                } else if v.is_object() {
                    one.push(v);
                }
                feed.item_count = one.len();
                feed.items.reserve_exact(one.len());
                for it in &one {
                    let Some(o) = it.as_object() else { continue };
                    let mut r = Release::default();
                    let mut titled = false;
                    let (mut a0, mut a1, mut a2, mut cats) = (None, None, None, None);
                    for (fk, fv) in o.iter() {
                        let s = || fv.into_string().map(str::to_owned);
                        match fk {
                            "title" => {
                                if let Some(t) = fv.into_string() {
                                    r.title = t.to_owned();
                                    titled = true;
                                }
                            }
                            "guid" => r.guid = s(),
                            "link" => r.link = s(),
                            "comments" => r.comments = s(),
                            "pubDate" => r.pub_date = s(),
                            "enclosure" => {
                                if let Some(a) = attrs_of(fv) {
                                    if let Some(url) = a.get("url").and_then(|u| u.into_string()) {
                                        r.enclosure = Some(Enclosure {
                                            url: url.to_owned(),
                                            length: a.get("length").and_then(|l| l.into_string()).and_then(parse_len),
                                            mime: a.get("type").and_then(|t| t.into_string()).map(str::to_owned),
                                        });
                                    }
                                }
                            }
                            "attr" => a0 = Some(fv),
                            "newznab:attr" => a1 = Some(fv),
                            "torznab:attr" => a2 = Some(fv),
                            "category" => cats = Some(fv),
                            _ => {}
                        }
                    }
                    if !titled {
                        continue;
                    }
                    let mut push = |ns: Option<&str>, node: simd_json::tape::Value<'_, '_>| {
                        if let Some(a) = attrs_of(node) {
                            if let (Some(n), Some(v)) = (a.get("name").and_then(|x| x.into_string()), a.get("value").and_then(|x| x.into_string())) {
                                r.attributes.push(Attr { origin: Origin::Attribute, prefix: ns.map(str::to_owned), uri: None, name: n.to_owned(), value: v.to_owned() });
                            }
                        }
                    };
                    for (ns, g) in [(None, a0), (Some("newznab"), a1), (Some("torznab"), a2)] {
                        let Some(g) = g else { continue };
                        if let Some(arr) = g.as_array() {
                            for n in arr.iter() {
                                push(ns, n);
                            }
                        } else {
                            push(ns, g);
                        }
                    }
                    if let Some(c) = cats {
                        let mut pc = |s: &str| r.attributes.push(Attr { origin: Origin::Element, prefix: None, uri: None, name: "category".into(), value: s.to_owned() });
                        if let Some(s) = c.into_string() {
                            pc(s);
                        } else if let Some(arr) = c.as_array() {
                            for x in arr.iter() {
                                if let Some(s) = x.into_string() {
                                    pc(s);
                                }
                            }
                        }
                    }
                    r.attributes.shrink_to_fit();
                    feed.items.push(r);
                }
            }
            _ => {}
        }
    }
    Ok(finish_feed(feed))
}

fn attrs_of<'t, 'i>(v: simd_json::tape::Value<'t, 'i>) -> Option<simd_json::tape::Object<'t, 'i>> {
    v.as_object()?.get("@attributes")?.as_object()
}
