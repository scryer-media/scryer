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
        runner::measure("xml feed, streaming scan", &feed, runs, scan_feed),
    ];
    for report in &reports {
        println!("{report}");
    }
}
