//! Synthetic Newznab / Torznab fixtures. Hosts are `example.invalid`; release
//! names are invented; no keys.
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fmt {
    Xml,
    Json,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expect {
    /// Valid document: options must accept it and agree with the reference.
    Accept,
    /// Truncated document: options must reject it as truncated.
    Truncated,
    /// Malformed or wrong-root document: options must reject it.
    Reject,
}

pub struct Fixture {
    pub name: String,
    pub fmt: Fmt,
    pub expect: Expect,
    pub body: Vec<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// The earlier experiment's single Newznab shape.
    Basic,
    /// Mixed markup: CDATA HTML, entities, comments, both attr forms, both
    /// quote styles, several prefixes plus a default namespace, long text.
    Rich,
    /// Torznab attributes (seeders, peers, infohash, magneturl).
    Torznab,
}

const NS_NEWZNAB: &str = "http://www.newznab.com/DTD/2010/feeds/attributes/";
const NS_TORZNAB: &str = "http://torznab.com/schemas/2015/feed";
const NS_DEFAULT: &str = "http://example.invalid/ns/default";

fn long_html(i: usize, len: usize) -> String {
    let mut s = String::new();
    let mut k = 0;
    while s.len() < len {
        write!(
            s,
            "<p>Episode {i} notes, part {k}: <b>bold</b> &amp; <i>italic</i> text with a <a href=\"https://example.invalid/x?a=1&b=2\">link</a>.</p>\n"
        )
        .unwrap();
        k += 1;
    }
    s
}

pub fn xml_feed(shape: Shape, offset: usize, n: usize, total: usize) -> String {
    let mut x = String::with_capacity(n * 3000);
    match shape {
        Shape::Basic => write!(
            x,
            r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0" xmlns:newznab="{NS_NEWZNAB}"><channel><title>Index</title><newznab:response offset="{offset}" total="{total}"/>"#
        ),
        Shape::Torznab => write!(
            x,
            r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0" xmlns:torznab="{NS_TORZNAB}"><channel><title>Index</title><torznab:response offset="{offset}" total="{total}"/>"#
        ),
        Shape::Rich => write!(
            x,
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- generated feed -->\n<rss version=\"2.0\" xmlns=\"{NS_DEFAULT}\" xmlns:atom=\"http://www.w3.org/2005/Atom\" xmlns:newznab='{NS_NEWZNAB}' xmlns:torznab=\"{NS_TORZNAB}\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n<channel>\n  <atom:link href=\"https://example.invalid/api\" rel=\"self\" type=\"application/rss+xml\" />\n  <title>Example &amp; Index</title>\n  <description><![CDATA[An <b>example</b> index]]></description>\n  <newznab:limits api_current='12' api_max=\"1000\" grab_current=\"3\" grab_max=\"100\"/>\n  <newznab:response offset=\"{offset}\" total=\"{total}\"/>\n"
        ),
    }
    .unwrap();
    for i in offset..offset + n {
        match shape {
            Shape::Basic | Shape::Torznab => basic_item(&mut x, shape == Shape::Torznab, i),
            Shape::Rich => rich_item(&mut x, i),
        }
    }
    x.push_str("</channel></rss>");
    x
}

fn basic_item(x: &mut String, torrent: bool, i: usize) {
    let p = if torrent { "torznab" } else { "newznab" };
    let mime = if torrent { "application/x-bittorrent" } else { "application/x-nzb" };
    writeln!(
        x,
        r#"<item>
<title>Sample.Series.S02E{i:02}.1080p.WEB-DL.DDP5.1.H.264-GROUP</title>
<guid isPermaLink="true">https://example.invalid/details/{i:032x}</guid>
<link>https://example.invalid/download/{i:032x}</link>
<comments>https://example.invalid/details/{i:032x}#comments</comments>
<pubDate>Mon, 12 Jan 2026 12:34:56 +0000</pubDate>
<category>TV HD</category>
<description>Sample.Series.S02E{i:02}.1080p.WEB-DL.DDP5.1.H.264-GROUP</description>
<enclosure url="https://example.invalid/get?id={i:032x}&amp;format=raw" length="2147483648" type="{mime}"/>"#
    )
    .unwrap();
    let mut attr = |k: &str, v: &str| writeln!(x, r#"<{p}:attr name="{k}" value="{v}" />"#).unwrap();
    let ep = i.to_string();
    for (k, v) in [
        ("category", "5000"),
        ("category", "5040"),
        ("size", "2147483648"),
        ("tvdbid", "123456"),
        ("season", "2"),
        ("episode", ep.as_str()),
        ("grabs", "114"),
    ] {
        attr(k, v)
    }
    if torrent {
        attr("seeders", "42");
        attr("peers", "50");
        attr("infohash", &format!("{i:040x}"));
        attr("downloadvolumefactor", "0");
        attr("uploadvolumefactor", "1");
        attr(
            "magneturl",
            &format!("magnet:?xt=urn:btih:{i:040x}&amp;dn=Sample.Series.{i}&amp;tr=https%3A%2F%2Fexample.invalid%2Fannounce"),
        )
    } else {
        attr("poster", "poster@example.invalid");
        attr("group", "alt.binaries.example");
        attr("files", "89");
        attr("password", "0")
    }
    x.push_str("</item>\n");
}

fn rich_item(x: &mut String, i: usize) {
    let html = long_html(i, if i % 10 == 0 { 4096 } else { 600 });
    // Two enclosures on some items: the NZB one must win.
    let extra_enclosure = if i % 7 == 0 {
        format!("    <enclosure url=\"https://example.invalid/t/{i}.torrent\" length=\"1,024\" type=\"application/x-bittorrent\"/>\n")
    } else {
        String::new()
    };
    let cat = if i % 3 == 0 { "TV &gt; HD" } else { "5040" };
    write!(
        x,
        "  <item>\n    <!-- item {i} -->\n    <title>\n      Sample Show &amp; Friends S03E{i:03} Caf&#233; &quot;Pilot&quot; &#x2019;Edit&#x2019; 1080p WEB-DL-GRP\n    </title>\n    <guid isPermaLink='false'>{i:032x}</guid>\n    <link>https://example.invalid/api?t=get&amp;id={i:032x}&amp;token=synthetic</link>\n    <comments>https://example.invalid/details/{i:032x}#comments</comments>\n    <pubDate>Tue, 13 Jan 2026 0{h}:15:00 +0000</pubDate>\n    <category>{cat}</category>\n    <dc:creator>poster{i}@example.invalid</dc:creator>\n    <description><![CDATA[{html}]]></description>\n{extra_enclosure}    <enclosure url=\"https://example.invalid/get?id={i:032x}&amp;format=nzb\" length=\"3221225472\" type=\"application/x-nzb\" />\n    <newznab:attr name=\"category\" value=\"5000\"/>\n    <newznab:attr name='size' value='3221225472'></newznab:attr>\n    <newznab:attr name = \"tvdbid\" value = \"654321\" />\n    <attr name=\"season\" value=\"3\"/>\n    <newznab:attr name=\"episode\" value=\"{i}\">\n    </newznab:attr>\n    <newznab:attr name=\"title\" value=\"Show &amp; Friends &lt;3&gt;\"/>\n    <newznab:attr name=\"tag\" value=\"a\tb\"/>\n    <torznab:attr name=\"seeders\" value=\"{s}\"/>\n    <media:content xmlns:media=\"http://search.yahoo.com/mrss/\" url=\"https://example.invalid/img/{i}.jpg\"><media:title>poster</media:title></media:content>\n    <newznab:attr name=\"grabs\" value=\"{g}\"/>\n  </item>\n",
        h = i % 10,
        s = i % 50,
        g = i * 3,
    )
    .unwrap();
}

/// A JSON page in the Newznab `o=json` shape.
pub fn json_feed(shape: Shape, offset: usize, n: usize, total: usize) -> String {
    let mut x = String::with_capacity(n * 3000);
    let slash = |s: &str| -> String {
        if shape == Shape::Rich { s.replace('/', "\\/") } else { s.to_owned() }
    };
    write!(
        x,
        r#"{{"@attributes":{{"version":"2.0"}},"channel":{{"title":"Index","response":{{"@attributes":{{"offset":"{offset}","total":"{total}"}}}},"item":["#
    )
    .unwrap();
    for i in offset..offset + n {
        if i > offset {
            x.push(',');
        }
        let (title, cat, desc) = match shape {
            Shape::Rich => (
                format!("Sample Show & Friends S03E{i:03} Caf\\u00e9 \\\"Pilot\\\" \\u2019Edit\\u2019 1080p WEB-DL-GRP"),
                if i % 3 == 0 { r#"["5000","5040"]"#.to_owned() } else { r#""5040""#.to_owned() },
                json_escape(&long_html(i, if i % 10 == 0 { 4096 } else { 600 })),
            ),
            _ => (
                format!("Sample.Series.S02E{i:02}.1080p.WEB-DL.DDP5.1.H.264-GROUP"),
                r#""TV HD""#.to_owned(),
                format!("Sample.Series.S02E{i:02}.1080p.WEB-DL.DDP5.1.H.264-GROUP"),
            ),
        };
        let mime = if shape == Shape::Torznab { "application\\/x-bittorrent" } else { "application\\/x-nzb" };
        write!(
            x,
            r#"{{"title":"{title}","guid":"{guid}","link":"{link}","comments":"{comments}","pubDate":"Mon, 12 Jan 2026 12:34:56 +0000","category":{cat},"description":"{desc}","enclosure":{{"@attributes":{{"url":"{url}","length":"2147483648","type":"{mime}"}}}},"#,
            guid = slash(&format!("https://example.invalid/details/{i:032x}")),
            link = slash(&format!("https://example.invalid/download/{i:032x}")),
            comments = slash(&format!("https://example.invalid/details/{i:032x}#comments")),
            url = slash(&format!("https://example.invalid/get?id={i:032x}&format=raw")),
        )
        .unwrap();
        let key = if shape == Shape::Torznab { "torznab:attr" } else { "attr" };
        let ep = i.to_string();
        let mut pairs: Vec<(&str, String)> = vec![
            ("category", "5000".into()),
            ("category", "5040".into()),
            ("size", "2147483648".into()),
            ("tvdbid", "123456".into()),
            ("season", "2".into()),
            ("episode", ep),
            ("grabs", "114".into()),
        ];
        match shape {
            Shape::Torznab => {
                pairs.push(("seeders", "42".into()));
                pairs.push(("peers", "50".into()));
                pairs.push(("infohash", format!("{i:040x}")));
                pairs.push(("magneturl", format!("magnet:?xt=urn:btih:{i:040x}&dn=Sample.Series.{i}&tr=https%3A%2F%2Fexample.invalid%2Fannounce")));
            }
            Shape::Rich => {
                pairs.push(("title", "Show & Friends \\u003c3\\u003e".into()));
                pairs.push(("poster", "poster@example.invalid".into()));
            }
            Shape::Basic => {
                pairs.push(("poster", "poster@example.invalid".into()));
                pairs.push(("group", "alt.binaries.example".into()));
                pairs.push(("files", "89".into()));
                pairs.push(("password", "0".into()));
            }
        }
        write!(x, r#""{key}":["#).unwrap();
        for (k, (name, value)) in pairs.iter().enumerate() {
            if k > 0 {
                x.push(',');
            }
            write!(x, r#"{{"@attributes":{{"name":"{name}","value":"{value}"}}}}"#).unwrap();
        }
        x.push_str("]");
        if shape == Shape::Rich {
            // A second attribute group with a namespace prefix.
            write!(x, r#","newznab:attr":{{"@attributes":{{"name":"grabs","value":"{}"}}}}"#, i * 3).unwrap();
        }
        x.push('}');
    }
    x.push_str("]}}");
    x
}

fn json_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 16);
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '/' => o.push_str("\\/"),
            c => o.push(c),
        }
    }
    o
}

fn fx(name: &str, fmt: Fmt, expect: Expect, body: String) -> Fixture {
    Fixture { name: name.to_owned(), fmt, expect, body: body.into_bytes() }
}

pub fn shape_name(s: Shape) -> &'static str {
    match s {
        Shape::Basic => "basic",
        Shape::Rich => "rich",
        Shape::Torznab => "torznab",
    }
}

/// Size-bearing fixtures used for the memory and time tables.
pub fn sized() -> Vec<Fixture> {
    let mut v = Vec::new();
    for shape in [Shape::Basic, Shape::Rich, Shape::Torznab] {
        for n in [100, 1000] {
            v.push(fx(&format!("x_{}_{n}", shape_name(shape)), Fmt::Xml, Expect::Accept, xml_feed(shape, 0, n, 5000)));
            v.push(fx(&format!("j_{}_{n}", shape_name(shape)), Fmt::Json, Expect::Accept, json_feed(shape, 0, n, 5000)));
        }
    }
    v
}

/// Ten pages of 100 for the paging case.
pub fn pages(fmt: Fmt, shape: Shape) -> Vec<Vec<u8>> {
    (0..10)
        .map(|p| match fmt {
            Fmt::Xml => xml_feed(shape, p * 100, 100, 1000).into_bytes(),
            Fmt::Json => json_feed(shape, p * 100, 100, 1000).into_bytes(),
        })
        .collect()
}

/// Edge-case fixtures for the compatibility matrix.
pub fn edge() -> Vec<Fixture> {
    use Expect::*;
    use Fmt::*;
    let rich100 = xml_feed(Shape::Rich, 0, 100, 100);
    let basic10 = xml_feed(Shape::Basic, 0, 10, 10);
    let v = vec![
        fx("x_single_item", Xml, Accept, xml_feed(Shape::Rich, 0, 1, 1)),
        fx("x_empty_channel", Xml, Accept, r#"<?xml version="1.0"?><rss version="2.0"><channel><title>Index</title></channel></rss>"#.into()),
        fx("x_error_doc", Xml, Accept, r#"<?xml version="1.0" encoding="UTF-8"?>
<error code="100" description="Incorrect user credentials"/>"#.into()),
        fx("x_late_status", Xml, Accept, {
            let mut s = xml_feed(Shape::Basic, 0, 20, 20);
            s.truncate(s.len() - "</channel></rss>".len());
            s.push_str(r#"<newznab:apilimits apicurrent="99" apimax="100" grabcurrent="7" grabmax="50"/><account status="API key disabled"/></channel></rss>"#);
            s
        }),
        fx("x_late_error", Xml, Accept, {
            let mut s = xml_feed(Shape::Basic, 0, 20, 20);
            s.truncate(s.len() - "</channel></rss>".len());
            s.push_str(r#"<error code="429" description="Request limit reached &amp; blocked"/></channel></rss>"#);
            s
        }),
        fx("x_crlf", Xml, Accept, basic10.replace('\n', "\r\n").replace("<title>", "<title>\r\n  ")),
        fx("x_unknown_entity", Xml, Accept, basic10.replace("Sample.Series.S02E01.", "Sample&nbsp;Series.S02E01.")),
        fx("x_untitled_item", Xml, Accept, basic10.replace("<title>Sample.Series.S02E03.1080p.WEB-DL.DDP5.1.H.264-GROUP</title>", "<title>  </title>")),
        fx("x_truncated_mid_item", Xml, Truncated, rich100[..rich100.len() * 6 / 10].to_owned()),
        fx("x_truncated_mid_tag", Xml, Truncated, {
            let cut = rich100.find("<newznab:attr name='size'").unwrap() + 15;
            rich100[..cut].to_owned()
        }),
        fx("x_mismatched_tag", Xml, Reject, basic10.replacen("</link>", "</guid>", 1)),
        fx("x_html", Xml, Reject, "<!DOCTYPE html>\n<html><head><title>Login</title></head><body>Sign in</body></html>".into()),
        fx("x_wrong_root", Xml, Reject, r#"<?xml version="1.0"?><feed><entry/></feed>"#.into()),
        fx("j_single_item", Json, Accept, r#"{"channel":{"item":{"title":"Single.Item.S01E01.720p-GRP","guid":"g1","link":"https:\/\/example.invalid\/d\/1","pubDate":"Mon, 12 Jan 2026 12:34:56 +0000","category":["5000","5030"],"enclosure":{"@attributes":{"url":"https:\/\/example.invalid\/get?id=1","length":"1,000","type":"application\/x-nzb"}},"attr":{"@attributes":{"name":"size","value":"1000"}}}}}"#.into()),
        fx("j_empty_channel", Json, Accept, r#"{"channel":{"title":"Index"}}"#.into()),
        fx("j_empty_array", Json, Accept, r#"{"channel":{"item":[]}}"#.into()),
        fx("j_error_doc", Json, Accept, r#"{"error":{"@attributes":{"code":"100","description":"Incorrect user credentials"}}}"#.into()),
        fx("j_late_status", Json, Accept, {
            let mut s = json_feed(Shape::Basic, 0, 20, 20);
            s.truncate(s.len() - 2);
            s.push_str(r#","account":{"@attributes":{"status":"API key disabled"}}},"apilimits":{"@attributes":{"apicurrent":"99","apimax":"100","grabcurrent":"7","grabmax":"50"}}}"#);
            s
        }),
        fx("j_untitled_item", Json, Accept, r#"{"channel":{"item":[{"guid":"g0"},{"title":"T","guid":"g1"}]}}"#.into()),
        fx("j_truncated", Json, Truncated, {
            let s = json_feed(Shape::Rich, 0, 100, 100);
            s[..s.len() * 6 / 10].to_owned()
        }),
        fx("j_malformed", Json, Reject, json_feed(Shape::Basic, 0, 5, 5).replacen("\"guid\":", "\"guid\" ", 1)),
        fx("j_no_channel", Json, Reject, r#"{"rss":{}}"#.into()),
    ];
    v
}
