//! The typed output every option must produce from one traversal. Semantics
//! follow the Newznab plugin (`parse_newznab_xml`, `parse_newznab_json`,
//! `parse_error_xml`, `parse_error_json` in indexers/newznab-common), reduced
//! to the raw facts.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// `<attr>` / `<prefix:attr>` element, or a JSON `attr` node.
    Attribute,
    /// A plain `<category>` element or JSON `category` string.
    Element,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attr {
    pub origin: Origin,
    pub prefix: Option<String>,
    pub uri: Option<String>,
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enclosure {
    pub url: String,
    pub length: Option<i64>,
    pub mime: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Release {
    pub title: String,
    pub guid: Option<String>,
    pub link: Option<String>,
    pub comments: Option<String>,
    pub pub_date: Option<String>,
    pub enclosure: Option<Enclosure>,
    pub attributes: Vec<Attr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Limits {
    pub api_current: Option<u32>,
    pub api_max: Option<u32>,
    pub grab_current: Option<u32>,
    pub grab_max: Option<u32>,
}

impl Limits {
    pub fn apply(&mut self, key: &str, value: &str) {
        let field = match key {
            "api_current" | "apicurrent" => &mut self.api_current,
            "api_max" | "apimax" => &mut self.api_max,
            "grab_current" | "grabcurrent" => &mut self.grab_current,
            "grab_max" | "grabmax" => &mut self.grab_max,
            _ => return,
        };
        if let Ok(v) = value.trim().parse() {
            *field = Some(v);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Feed {
    pub items: Vec<Release>,
    /// Every item seen, titled or not (the plugin's `item_count`).
    pub item_count: usize,
    pub limits: Limits,
    /// `<error code description>` anywhere, or the JSON `error` node.
    pub error: Option<(String, String)>,
    /// `<account status>` anywhere, or JSON `channel.account`.
    pub account_status: Option<String>,
}

/// Typed parse failure. `Truncated` means the document ended before it was
/// structurally complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PErr {
    Truncated,
    InvalidRoot,
    Malformed(String),
}

pub type PResult = Result<Feed, PErr>;

pub fn malformed(e: impl std::fmt::Display) -> PErr {
    PErr::Malformed(e.to_string())
}

/// Per-item accumulator shared by all XML options so they finish items the
/// same way (same capacities, same enclosure choice).
#[derive(Default)]
pub struct ItemAcc {
    pub title: Option<String>,
    pub guid: Option<String>,
    pub link: Option<String>,
    pub comments: Option<String>,
    pub pub_date: Option<String>,
    pub enclosure: Option<Enclosure>,
    pub attributes: Vec<Attr>,
}

impl ItemAcc {
    pub fn reset(&mut self) {
        self.title = None;
        self.guid = None;
        self.link = None;
        self.comments = None;
        self.pub_date = None;
        self.enclosure = None;
        self.attributes.clear();
    }

    /// Element text at its close. `category` keeps the untrimmed text (as the
    /// plugin does); other fields are trimmed and stay unset when empty.
    pub fn set_field(&mut self, tag: &str, text: &str) {
        if tag == "category" {
            self.push_category(text);
            return;
        }
        let v = text.trim();
        if v.is_empty() {
            return;
        }
        let slot = match tag {
            "title" => &mut self.title,
            "guid" => &mut self.guid,
            "link" => &mut self.link,
            "comments" => &mut self.comments,
            "pubDate" => &mut self.pub_date,
            _ => return,
        };
        *slot = Some(v.to_owned());
    }

    pub fn push_category(&mut self, text: &str) {
        self.attributes.push(Attr {
            origin: Origin::Element,
            prefix: None,
            uri: None,
            name: "category".to_owned(),
            value: text.to_owned(),
        });
    }

    pub fn push_attr(&mut self, prefix: Option<&str>, uri: Option<&str>, name: String, value: String) {
        self.attributes.push(Attr {
            origin: Origin::Attribute,
            prefix: prefix.map(str::to_owned),
            uri: uri.map(str::to_owned),
            name,
            value,
        });
    }

    /// The plugin's `parse_enclosure_attrs` choice: keep the first enclosure
    /// with a URL, replaced only by an NZB one when the kept one is not NZB.
    pub fn offer_enclosure(&mut self, url: Option<&str>, length: Option<&str>, mime: Option<&str>) {
        let Some(url) = url else { return };
        let cand_nzb = mime.is_some_and(|m| m.eq_ignore_ascii_case("application/x-nzb"));
        let cur_nzb = self
            .enclosure
            .as_ref()
            .and_then(|e| e.mime.as_deref())
            .is_some_and(|m| m.eq_ignore_ascii_case("application/x-nzb"));
        if self.enclosure.is_none() || (cand_nzb && !cur_nzb) {
            self.enclosure = Some(Enclosure {
                url: url.to_owned(),
                length: length.and_then(parse_len),
                mime: mime.map(str::to_owned),
            });
        }
    }

    /// End of `<item>`: count it, emit it when titled.
    pub fn finish(&mut self, feed: &mut Feed) {
        feed.item_count += 1;
        let Some(title) = self.title.take() else {
            self.reset();
            return;
        };
        let mut attributes = std::mem::take(&mut self.attributes);
        attributes.shrink_to_fit();
        feed.items.push(Release {
            title,
            guid: self.guid.take(),
            link: self.link.take(),
            comments: self.comments.take(),
            pub_date: self.pub_date.take(),
            enclosure: self.enclosure.take(),
            attributes,
        });
        self.reset();
    }
}

pub fn parse_len(v: &str) -> Option<i64> {
    if v.contains(',') {
        v.replace(',', "").parse().ok()
    } else {
        v.parse().ok()
    }
}

pub fn is_captured(tag: &str) -> bool {
    matches!(tag, "title" | "guid" | "link" | "comments" | "pubDate" | "category")
}

pub fn is_attr_element(tag: &str) -> bool {
    tag == "attr" || tag.ends_with(":attr")
}

pub fn is_limits_element(tag: &str) -> bool {
    matches!(tag.rsplit(':').next().unwrap_or(tag), "limits" | "apilimits")
}

pub fn finish_feed(mut feed: Feed) -> Feed {
    feed.items.shrink_to_fit();
    feed
}
