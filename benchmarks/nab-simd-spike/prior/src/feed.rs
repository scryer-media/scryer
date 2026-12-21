fn feed(p: &str, n: usize, offset: usize,total:usize) -> String {
    let mut x = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><rss version="2.0" xmlns:{p}="http://www.{p}.com/DTD/2010/feeds/attributes/"><channel><title>Index</title><{p}:response offset="{offset}" total="{total}"/>"#
    );
    for i in offset..offset+n {
        let torrent = p == "torznab";
        let mime = if torrent {
            "application/x-bittorrent"
        } else {
            "application/x-nzb"
        };
        writeln!(x,r#"<item>
<title>Sample.Series.S02E{i:02}.1080p.WEB-DL.DDP5.1.H.264-GROUP</title>
<guid isPermaLink="true">https://example.invalid/details/{i:032x}</guid>
<link>https://example.invalid/download/{i:032x}</link>
<comments>https://example.invalid/details/{i:032x}#comments</comments>
<pubDate>Mon, 12 Jan 2026 12:34:56 +0000</pubDate>
<category>TV HD</category>
<description>Sample.Series.S02E{i:02}.1080p.WEB-DL.DDP5.1.H.264-GROUP</description>
<enclosure url="https://example.invalid/get?id={i:032x}&amp;format=raw" length="2147483648" type="{mime}"/>"#).unwrap();
        let mut attr =
            |k: &str, v: &str| writeln!(x, r#"<{p}:attr name="{k}" value="{v}" />"#).unwrap();
        for (k, v) in [
            ("category", "5000"),
            ("category", "5040"),
            ("size", "2147483648"),
            ("tvdbid", "123456"),
            ("season", "2"),
            ("episode", &i.to_string()),
            ("grabs", "114"),
        ] {
            attr(k, v)
        }
        if torrent {
            attr("seeders", "42");
            attr("peers", "50");
            attr("infohash", &format!("{i:040x}"));
            attr(
                "magneturl",
                &format!(
                    "magnet:?xt=urn:btih:{i:040x}&amp;dn=Sample.Series.{i}&amp;tr=https%3A%2F%2Fexample.invalid"
                ),
            )
        } else {
            attr("poster", "poster@example.invalid");
            attr("group", "alt.binaries.example");
            attr("files", "89");
            attr("password", "0")
        }
        x.push_str("</item>\n");
    }
    x + "</channel></rss>"
}
