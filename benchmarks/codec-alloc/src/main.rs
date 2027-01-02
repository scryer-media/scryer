//! Allocation and time costs of `scryer-codec` decodes on synthetic payloads.
//!
//! ```text
//! cargo run --release -- [items] [runs]
//! ```
//!
//! Defaults: 20,000 items, 15 timed runs. Each case reports peak live heap
//! above the input, total bytes allocated, allocation count, bytes the result
//! retains and median time. Add a case by building an input and passing a
//! decode closure to `runner::measure`.

mod alloc;
mod runner;

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap};

use quick_xml::events::Event;
use scryer_codec::{json, xml};
use serde::{Deserialize, Serialize};

#[global_allocator]
static ALLOCATOR: alloc::Counting = alloc::Counting;

/// A download-client history entry shaped like the large replies Scryer
/// polls: a few ids, names, a path, numbers and fields the reader ignores.
#[derive(Serialize)]
struct HistoryOut {
    id: u64,
    name: String,
    category: &'static str,
    status: &'static str,
    size_bytes: u64,
    download_seconds: u32,
    storage_path: String,
    message: &'static str,
    parameters: Vec<(&'static str, &'static str)>,
}

#[derive(Serialize)]
struct PageOut {
    total: usize,
    items: Vec<HistoryOut>,
}

/// What a caller reads, owning its strings.
#[derive(Deserialize)]
#[allow(dead_code)]
struct HistoryOwned {
    id: u64,
    name: String,
    status: String,
    size_bytes: u64,
    storage_path: String,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct PageOwned {
    total: usize,
    items: Vec<HistoryOwned>,
}

/// What a caller reads, borrowing from the body.
#[derive(Deserialize)]
#[allow(dead_code)]
struct HistoryBorrowed<'a> {
    id: u64,
    #[serde(borrow)]
    name: Cow<'a, str>,
    #[serde(borrow)]
    status: Cow<'a, str>,
    size_bytes: u64,
    #[serde(borrow)]
    storage_path: Cow<'a, str>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct PageBorrowed<'a> {
    total: usize,
    #[serde(borrow)]
    items: Vec<HistoryBorrowed<'a>>,
}

fn history_json(items: usize) -> Vec<u8> {
    let page = PageOut {
        total: items,
        items: (0..items as u64)
            .map(|id| HistoryOut {
                id,
                name: format!(
                    "Synthetic.Title.S01E{:02}.1080p.WEB-DL-GRP{id}",
                    id % 24 + 1
                ),
                category: "tv",
                status: if id % 7 == 0 { "FAILURE" } else { "SUCCESS" },
                size_bytes: 1_000_000_000 + id * 12_345,
                download_seconds: (id % 900) as u32,
                storage_path: format!("/downloads/complete/tv/Synthetic.Title.{id}"),
                message: "Unpack complete. Par check ok.",
                parameters: vec![("*unpack:", "yes"), ("drone", "abcdef0123456789")],
            })
            .collect(),
    };
    json::to_vec(&page).expect("synthetic page serializes")
}

/// An indexer plugin's reply to a search: the envelope around `items`
/// releases, each with the fields a torrent indexer fills and one the reader
/// ignores.
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum ReplyOut {
    Ok(SearchOut),
}

#[derive(Serialize)]
struct SearchOut {
    results: Vec<ReleaseOut>,
    api_current: u32,
    api_max: u32,
}

#[derive(Serialize)]
struct ReleaseOut {
    title: String,
    download_url: String,
    size_bytes: u64,
    published_at: &'static str,
    grabs: i64,
    languages: Vec<&'static str>,
    guid: String,
    info_url: String,
    external_ids: BTreeMap<&'static str, String>,
    categories: Vec<&'static str>,
    seeders: i64,
    peers: i64,
    download_volume_factor: f64,
    upload_volume_factor: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    unread: Option<&'static str>,
}

/// What the host reads from a search reply.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum Reply {
    Ok(SearchRead),
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct SearchRead {
    results: Vec<ReleaseRead>,
    api_current: Option<u32>,
    api_max: Option<u32>,
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct ReleaseRead {
    title: String,
    download_url: Option<String>,
    size_bytes: Option<i64>,
    published_at: Option<String>,
    grabs: Option<i64>,
    #[serde(default)]
    languages: Vec<String>,
    guid: Option<String>,
    info_url: Option<String>,
    #[serde(default)]
    external_ids: HashMap<String, String>,
    #[serde(default)]
    categories: Vec<String>,
    seeders: Option<i64>,
    peers: Option<i64>,
    download_volume_factor: Option<f64>,
    upload_volume_factor: Option<f64>,
}

const UNREAD: &str = "UNREAD";

fn search_reply_json(items: usize) -> Vec<u8> {
    let reply = ReplyOut::Ok(SearchOut {
        results: (0..items as u64)
            .map(|id| ReleaseOut {
                title: format!(
                    "Synthetic.Title.S01E{:02}.1080p.WEB-DL-GRP{id}",
                    id % 24 + 1
                ),
                download_url: format!("https://indexer.example/download/{id}?format=torrent"),
                size_bytes: 1_000_000_000 + id * 12_345,
                published_at: "2026-01-02T03:04:05Z",
                grabs: (id % 500) as i64,
                languages: vec!["en"],
                guid: format!("https://indexer.example/details/{id}"),
                info_url: format!("https://indexer.example/details/{id}"),
                external_ids: BTreeMap::from([("tvdb_id", (id % 9_000).to_string())]),
                categories: vec!["5000", "5040"],
                seeders: (id % 90) as i64,
                peers: (id % 120) as i64,
                download_volume_factor: 0.5,
                upload_volume_factor: 1.0,
                unread: (id == 0).then_some(UNREAD),
            })
            .collect(),
        api_current: 12,
        api_max: 1_000,
    });
    json::to_vec(&reply).expect("synthetic reply serializes")
}

/// `reply` with a byte that is not UTF-8 in the field the reader ignores.
fn with_invalid_utf8(reply: &[u8]) -> Vec<u8> {
    let mut reply = reply.to_vec();
    let at = reply
        .windows(UNREAD.len())
        .position(|window| window == UNREAD.as_bytes())
        .expect("the reply holds the ignored field");
    reply[at] = 0xff;
    reply
}

/// An indexer feed: `items` entries, each with a title, a GUID and
/// attribute elements, some carrying entity references.
fn feed_xml(items: usize) -> Vec<u8> {
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\"><channel><title>Synthetic</title>\n",
    );
    for id in 0..items {
        out.push_str(&format!(
            "<item><title>Synthetic.Title.S01E{:02} &amp; Extras-GRP{id}</title>\
             <guid isPermaLink=\"false\">guid-{id}</guid>\
             <attr name=\"size\" value=\"{}\"/><attr name=\"grabs\" value=\"{}\"/>\
             <description><![CDATA[Some <b>markup</b> {id}]]></description></item>\n",
            id % 24 + 1,
            1_000_000 + id,
            id % 50,
        ));
    }
    out.push_str("</channel></rss>\n");
    out.into_bytes()
}

/// Counts items and sums sizes in one streaming pass, keeping nothing.
fn scan_feed(bytes: &[u8]) -> (usize, u64) {
    let mut reader = xml::reader_bounded(bytes, xml::Limits::DEFAULT).expect("within limits");
    let mut items = 0;
    let mut total_size = 0u64;
    loop {
        match reader.read_event().expect("synthetic feed parses") {
            Event::Start(start) if start.name().as_ref() == "item" => items += 1,
            Event::Empty(element) if element.name().as_ref() == "attr" => {
                let mut is_size = false;
                let mut value = 0u64;
                for attribute in element.attributes().flatten() {
                    match attribute.key.as_ref() {
                        "name" => is_size = xml::attr_value(&attribute).is_ok_and(|v| v == "size"),
                        "value" => {
                            value = xml::attr_value(&attribute)
                                .ok()
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(0)
                        }
                        _ => {}
                    }
                }
                if is_size {
                    total_size += value;
                }
            }
            Event::Eof => return (items, total_size),
            _ => {}
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let items: usize = args.next().and_then(|v| v.parse().ok()).unwrap_or(20_000);
    let runs: usize = args.next().and_then(|v| v.parse().ok()).unwrap_or(15);

    let history = history_json(items);
    let feed = feed_xml(items);
    let reply = search_reply_json(items);
    let reply_invalid = with_invalid_utf8(&reply);

    println!("{}", runner::Report::header());
    let reports = [
        runner::measure("json history, owned", &history, runs, |bytes| {
            json::from_slice::<PageOwned>(bytes).expect("decodes")
        }),
        runner::measure("json history, borrowed", &history, runs, |bytes| {
            json::from_slice::<PageBorrowed<'_>>(bytes).expect("decodes")
        }),
        // Baseline: the same decode straight through sonic-rs, without the
        // codec's UTF-8 check and depth guard.
        runner::measure("sonic-rs direct, borrowed", &history, runs, |bytes| {
            sonic_rs::from_slice::<PageBorrowed<'_>>(bytes).expect("decodes")
        }),
        runner::measure("plugin reply, tolerant", &reply, runs, |bytes| {
            json::legacy::from_slice::<Reply>(bytes).expect("decodes")
        }),
        runner::measure("plugin reply, bad UTF-8", &reply_invalid, runs, |bytes| {
            json::legacy::from_slice::<Reply>(bytes).expect("decodes")
        }),
        runner::measure("xml feed, streaming scan", &feed, runs, scan_feed),
    ];
    for report in &reports {
        println!("{report}");
    }
}
