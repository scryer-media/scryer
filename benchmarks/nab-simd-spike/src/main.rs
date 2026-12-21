//! Newznab/Torznab XML and JSON parser spike.
//!
//! Subcommands (all write CSV into `--out <dir>` named `<host>-<what>.csv`):
//!   probe   SIMD tier each parser selects on this machine, quick-xml scan split
//!   verify  compatibility matrix against the plugin-semantics reference
//!   mem     allocation metrics (build with `--features count`)
//!   speed   interleaved median times (build without `count`)
//!   conc    peak resident memory with 50 parsers running at once
mod alloc;
mod fixtures;
mod json;
mod model;
mod xml_mc;
mod xml_others;
mod xml_qx;

use fixtures::{Expect, Fixture, Fmt, Shape};
use model::*;
use std::cell::RefCell;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::time::Instant;

type ParseFn = fn(&mut [u8]) -> PResult;

struct Opt {
    name: &'static str,
    fmt: Fmt,
    f: ParseFn,
    /// Included in the compatibility matrix (body-copy rows are not parsers).
    parser: bool,
}

fn utf8(b: &[u8]) -> Result<&str, PErr> {
    std::str::from_utf8(b).map_err(malformed)
}

thread_local! {
    static SIMD_BUFS: RefCell<Option<simd_json::Buffers>> = const { RefCell::new(None) };
}

fn drop_reuse() {
    SIMD_BUFS.with(|b| b.borrow_mut().take());
}

fn with_bufs<R>(len: usize, f: impl FnOnce(&mut simd_json::Buffers) -> R) -> R {
    SIMD_BUFS.with(|b| {
        let mut b = b.borrow_mut();
        let bufs = b.get_or_insert_with(|| simd_json::Buffers::new(len));
        f(bufs)
    })
}

fn body_copies(b: &mut [u8]) -> PResult {
    let body = String::from_utf8_lossy(b).to_string();
    let held = body.clone();
    std::hint::black_box((&body, &held));
    Ok(Feed::default())
}

fn opts() -> Vec<Opt> {
    use Fmt::*;
    let o = |name, fmt, f: ParseFn| Opt { name, fmt, f, parser: true };
    vec![
        o("qx-multipass", Xml, |b| xml_qx::multipass(b)),
        o("qx-plugin-1pass", Xml, |b| xml_qx::plugin_style(utf8(b)?, true)),
        o("qx-1pass", Xml, |b| xml_qx::lean(utf8(b)?)),
        o("mc", Xml, |b| xml_mc::parse(utf8(b)?, false)),
        o("mc-strict", Xml, |b| xml_mc::parse(utf8(b)?, true)),
        o("sx", Xml, |b| xml_others::simdxml(utf8(b)?, xml_others::SxMode::Auto)),
        o("sx-2stage", Xml, |b| xml_others::simdxml(utf8(b)?, xml_others::SxMode::TwoStage)),
        o("rox", Xml, |b| xml_others::roxmltree(utf8(b)?)),
        Opt { name: "body-copies", fmt: Xml, f: body_copies, parser: false },
        o("sj-multipass", Json, |b| json::multipass(b)),
        o("sj-plugin-1pass", Json, |b| {
            json::plugin_to_feed(serde_json::from_slice(b).map_err(json::serde_json_err)?)
        }),
        o("sj-borrowed", Json, |b| {
            json::borrowed_to_feed(serde_json::from_slice(b).map_err(json::serde_json_err)?)
        }),
        o("simd-plugin", Json, |b| {
            json::plugin_to_feed(simd_json::serde::from_slice(b).map_err(json::simd_err)?)
        }),
        o("simd-borrowed", Json, |b| {
            json::borrowed_to_feed(simd_json::serde::from_slice(b).map_err(json::simd_err)?)
        }),
        o("simd-borrowed-copy", Json, |b| {
            let mut own = b.to_vec();
            json::borrowed_to_feed(simd_json::serde::from_slice(&mut own).map_err(json::simd_err)?)
        }),
        o("simd-borrowed-reuse", Json, |b| {
            with_bufs(b.len(), |bufs| {
                json::borrowed_to_feed(simd_json::serde::from_slice_with_buffers(b, bufs).map_err(json::simd_err)?)
            })
        }),
        o("simd-tape", Json, |b| json::tape_to_feed(&simd_json::to_tape(b).map_err(json::simd_err)?)),
        o("simd-tape-reuse", Json, |b| {
            with_bufs(b.len(), |bufs| {
                json::tape_to_feed(&simd_json::to_tape_with_buffers(b, bufs).map_err(json::simd_err)?)
            })
        }),
        o("sonic-plugin", Json, |b| json::plugin_to_feed(sonic_rs::from_slice(b).map_err(json::sonic_err)?)),
        o("sonic-borrowed", Json, |b| json::borrowed_to_feed(sonic_rs::from_slice(b).map_err(json::sonic_err)?)),
        Opt { name: "body-copies", fmt: Json, f: body_copies, parser: false },
    ]
}

fn reference(fmt: Fmt) -> &'static str {
    match fmt {
        Fmt::Xml => "qx-plugin-1pass",
        Fmt::Json => "sj-plugin-1pass",
    }
}

// ---------------------------------------------------------------------------
// CLI plumbing
// ---------------------------------------------------------------------------

struct Args {
    cmd: String,
    host: String,
    out: PathBuf,
    /// `--fmt xml|json`: restrict mem and speed to one format.
    fmt: Option<Fmt>,
    rest: Vec<String>,
}

impl Args {
    fn wants(&self, f: Fmt) -> bool {
        self.fmt.is_none_or(|x| x == f)
    }
}

fn args() -> Args {
    let mut it = std::env::args().skip(1);
    let cmd = it.next().unwrap_or_else(|| "help".into());
    let mut host = "local".to_owned();
    let mut out = PathBuf::from("results");
    let mut rest = Vec::new();
    let mut fmt = None;
    while let Some(a) = it.next() {
        match a.as_str() {
            "--host" => host = it.next().unwrap_or(host),
            "--out" => out = it.next().map(PathBuf::from).unwrap_or(out),
            "--fmt" => {
                fmt = match it.next().as_deref() {
                    Some("xml") => Some(Fmt::Xml),
                    Some("json") => Some(Fmt::Json),
                    _ => None,
                }
            }
            _ => rest.push(a),
        }
    }
    Args { cmd, host, out, fmt, rest }
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_owned() }
}

fn write_csv(a: &Args, what: &str, header: &str, rows: &[String]) {
    std::fs::create_dir_all(&a.out).expect("create results dir");
    let path = a.out.join(format!("{}-{what}.csv", a.host));
    let mut f = std::fs::File::create(&path).expect("create csv");
    writeln!(f, "{header}").expect("write");
    for r in rows {
        writeln!(f, "{r}").expect("write");
    }
    eprintln!("wrote {}", path.display());
}

fn all_fixtures() -> Vec<Fixture> {
    let mut v = fixtures::sized();
    v.extend(fixtures::edge());
    v
}

fn find_fixture(name: &str) -> Fixture {
    all_fixtures().into_iter().find(|f| f.name == name).unwrap_or_else(|| panic!("no fixture {name}"))
}

/// `SPIKE_X86_CAP=scalar|sse2|ssse3|sse42` caps the x86_64 tier the patched
/// memchr and simdutf8 dispatch to (see vendor.sh). memchr has no tier between
/// SSE2 and AVX2, so ssse3 and sse42 cap it at SSE2. Must run before the
/// first search: dispatch caches its choice.
fn apply_memchr_cap() -> &'static str {
    match std::env::var("SPIKE_X86_CAP").as_deref() {
        Ok("scalar") => {
            memchr::spike_tier::force(1);
            "scalar"
        }
        Ok("sse2") => {
            memchr::spike_tier::force(2);
            "sse2"
        }
        Ok("ssse3") => {
            memchr::spike_tier::force(2);
            "ssse3"
        }
        Ok("sse42") => {
            memchr::spike_tier::force(2);
            "sse42"
        }
        _ => "auto",
    }
}

/// The SIMD tier each crate used in this process. memchr's comes from its own
/// dispatch (bits recorded when it picked a routine); simd-json's from its
/// public `algorithm()`; sonic-rs, sonic-simd and simdxml/simdutf8 mirror the
/// crates' own cfg and detection conditions (file references in the report).
fn tier_rows(cap: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    let mut kv = |k: &str, s: String| v.push((k.to_owned(), s));
    kv("arch", std::env::consts::ARCH.into());
    let tf = [
        ("sse2", cfg!(target_feature = "sse2")),
        ("ssse3", cfg!(target_feature = "ssse3")),
        ("sse4.2", cfg!(target_feature = "sse4.2")),
        ("pclmulqdq", cfg!(target_feature = "pclmulqdq")),
        ("avx2", cfg!(target_feature = "avx2")),
        ("neon", cfg!(target_feature = "neon")),
    ];
    kv(
        "compile-time target features",
        tf.iter().filter(|t| t.1).map(|t| t.0).collect::<Vec<_>>().join(" "),
    );
    #[cfg(target_arch = "x86_64")]
    {
        let det = [
            ("sse2", std::is_x86_feature_detected!("sse2")),
            ("ssse3", std::is_x86_feature_detected!("ssse3")),
            ("sse4.2", std::is_x86_feature_detected!("sse4.2")),
            ("pclmulqdq", std::is_x86_feature_detected!("pclmulqdq")),
            ("avx2", std::is_x86_feature_detected!("avx2")),
        ];
        kv("cpu features detected", det.iter().filter(|t| t.1).map(|t| t.0).collect::<Vec<_>>().join(" "));
    }
    kv("x86 cap requested (SPIKE_X86_CAP)", cap.into());
    let bits = memchr::spike_tier::chosen();
    kv(
        "memchr tiers dispatched",
        if cfg!(target_arch = "aarch64") {
            "neon (compile time; cap not applicable)".into()
        } else {
            let mut t = Vec::new();
            if bits & 4 != 0 {
                t.push("avx2");
            }
            if bits & 2 != 0 {
                t.push("sse2");
            }
            if bits & 1 != 0 {
                t.push("fallback");
            }
            if t.is_empty() { "none dispatched".into() } else { t.join("+") }
        },
    );
    kv("simd-json algorithm()", format!("{:?}", simd_json::Deserializer::algorithm()));
    kv(
        "simd-json selection",
        if cfg!(feature = "simdjson-runtime") { "runtime detection" } else { "compile time" }.into(),
    );
    let sonic128 = if cfg!(target_feature = "sse2") {
        "sse2"
    } else if cfg!(all(target_feature = "neon", target_arch = "aarch64")) {
        "neon"
    } else {
        "v128 scalar"
    };
    let sonic256 = if cfg!(target_feature = "avx2") { "avx2" } else { "2x v128" };
    let sonic_util = if cfg!(all(
        target_arch = "x86_64",
        target_feature = "pclmulqdq",
        target_feature = "avx2",
        target_feature = "sse2"
    )) {
        "x86_64 (avx2+pclmulqdq)"
    } else if cfg!(all(target_feature = "neon", target_arch = "aarch64")) {
        "aarch64 neon"
    } else {
        "fallback (scalar)"
    };
    kv("sonic-simd v128 / v256", format!("{sonic128} / {sonic256}"));
    kv("sonic-rs util::arch", sonic_util.into());
    #[cfg(target_arch = "x86_64")]
    {
        kv(
            "simdxml classify_structural",
            if std::is_x86_feature_detected!("avx2") {
                "avx2"
            } else if std::is_x86_feature_detected!("sse4.2") {
                "sse4.2"
            } else {
                "scalar"
            }
            .into(),
        );
        let b = simdutf8::spike_tier::chosen();
        let mut t = Vec::new();
        if b & 4 != 0 {
            t.push("avx2");
        }
        if b & 2 != 0 {
            t.push("sse4.2");
        }
        if b & 1 != 0 {
            t.push("fallback");
        }
        kv(
            "simdutf8 tiers dispatched (sonic-rs, faststr)",
            if cfg!(target_feature = "avx2") {
                "avx2 (compile time)".into()
            } else if t.is_empty() {
                "none dispatched".into()
            } else {
                t.join("+")
            },
        );
    }
    #[cfg(target_arch = "aarch64")]
    {
        kv("simdxml classify_structural", "neon".into());
        kv("simdutf8 tiers dispatched (sonic-rs, faststr)", "neon (compile time)".into());
    }
    v
}

fn write_tiers(a: &Args, cap: &str) {
    let rows: Vec<String> =
        tier_rows(cap).iter().map(|(k, v)| format!("{},{}", csv_field(k), csv_field(v))).collect();
    write_csv(a, &format!("tiers-{}", a.cmd), "key,value", &rows);
}

fn main() {
    let cap = apply_memchr_cap();
    let a = args();
    match a.cmd.as_str() {
        "probe" => {
            probe(&a);
            for (k, v) in tier_rows(cap) {
                println!("{k:40} {v}");
            }
        }
        "verify" => verify(&a),
        "mem" => mem(&a),
        "speed" => speed(&a),
        "tiers" => {
            for (k, v) in tier_rows(cap) {
                println!("{k:40} {v}");
            }
        }
        "conc" => conc(&a),
        "conc-child" => conc_child(&a),
        "dump" => {
            let f = find_fixture(&a.rest[0]);
            std::io::stdout().write_all(&f.body).expect("write");
        }
        _ => eprintln!("usage: spike probe|verify|mem|speed|conc|tiers [--host LABEL] [--out DIR]"),
    }
    if matches!(a.cmd.as_str(), "probe" | "verify" | "mem" | "speed") {
        write_tiers(&a, cap);
    }
}

// ---------------------------------------------------------------------------
// probe
// ---------------------------------------------------------------------------

#[allow(unused_mut)]
fn probe(a: &Args) {
    let mut rows = Vec::new();
    let mut kv = |k: &str, v: String| {
        println!("{k:40} {v}");
        rows.push(format!("{},{}", csv_field(k), csv_field(&v)));
    };
    kv("arch", std::env::consts::ARCH.into());
    #[cfg(target_arch = "x86_64")]
    {
        let d = |f: bool| if f { "yes" } else { "no" }.to_owned();
        kv("runtime avx2", d(std::is_x86_feature_detected!("avx2")));
        kv("runtime sse4.2", d(std::is_x86_feature_detected!("sse4.2")));
        kv("runtime pclmulqdq", d(std::is_x86_feature_detected!("pclmulqdq")));
        kv("runtime avx512f", d(std::is_x86_feature_detected!("avx512f")));
        kv("compile-time target_feature avx2", d(cfg!(target_feature = "avx2")));
        kv(
            "memchr tier (runtime detected)",
            if std::is_x86_feature_detected!("avx2") { "avx2" } else { "sse2" }.into(),
        );
        kv(
            "simdxml two-stage tier (runtime detected)",
            if std::is_x86_feature_detected!("avx2") {
                "avx2"
            } else if std::is_x86_feature_detected!("sse4.2") {
                "sse4.2"
            } else {
                "scalar"
            }
            .into(),
        );
        kv("sonic-simd tier (compile time)", if cfg!(target_feature = "avx2") { "avx2" } else { "sse2" }.into());
    }
    #[cfg(target_arch = "aarch64")]
    {
        kv("compile-time target_feature neon", cfg!(target_feature = "neon").to_string());
        kv("memchr tier", "neon (compile time on aarch64)".into());
        kv("simdxml two-stage tier", "neon (compile time on aarch64)".into());
        kv("sonic-simd tier (compile time)", "neon".into());
    }
    kv("simd-json Deserializer::algorithm()", format!("{:?}", simd_json::Deserializer::algorithm()));
    for f in fixtures::sized().iter().filter(|f| f.fmt == Fmt::Xml) {
        kv(&format!("simdxml::parse path on {}", f.name), xml_others::sx_backend(&f.body).into());
    }
    // simdxml does not validate UTF-8 but hands out &str via from_utf8_unchecked.
    let bad: &[u8] = b"<rss><channel><item><title>\xff\xfe</title></item></channel></rss>";
    kv(
        "simdxml::parse on invalid UTF-8",
        match simdxml::parse(bad) {
            Ok(i) => format!("accepted ({} tags indexed; text getters would return &str over invalid bytes)", i.tag_count()),
            Err(e) => format!("rejected: {e}"),
        },
    );
    kv(
        "str-input parsers on invalid UTF-8",
        match std::str::from_utf8(std::hint::black_box(bad)) {
            Ok(_) => "valid".into(),
            Err(_) => "rejected before parsing by str::from_utf8".into(),
        },
    );
    write_csv(a, "probe", "key,value", &rows);

    // Which bytes of each XML fixture quick-xml scans with memchr versus the
    // scalar attribute iterator.
    let mut split = Vec::new();
    for f in fixtures::sized().iter().filter(|f| f.fmt == Fmt::Xml) {
        let s = scan_split(&f.body);
        split.push(format!(
            "{},{},{},{},{},{}",
            f.name, f.body.len(), s.text, s.markup, s.attr_all, s.attr_read
        ));
    }
    write_csv(a, "qx-scan-split", "fixture,total_bytes,text_bytes_memchr2,markup_bytes_memchr3,attr_bytes_all_tags,attr_bytes_rewalked_scalar", &split);
}

struct Split {
    text: usize,
    markup: usize,
    attr_all: usize,
    attr_read: usize,
}

/// Text between tags is found by `memchr2('<','&')`; every markup construct by
/// `memchr3('>','\'','"')` or `memchr('>')`. Attributes of elements whose
/// attributes the parser reads are walked again by quick-xml's scalar iterator.
fn scan_split(b: &[u8]) -> Split {
    let mut s = Split { text: 0, markup: 0, attr_all: 0, attr_read: 0 };
    let mut pos = 0;
    while let Some(i) = memchr::memchr(b'<', &b[pos..]) {
        s.text += i;
        let lt = pos + i;
        let gt = memchr::memchr(b'>', &b[lt..]).map_or(b.len(), |g| lt + g + 1);
        s.markup += gt - lt;
        let tag = &b[lt + 1..gt.saturating_sub(1).max(lt + 1)];
        if !tag.starts_with(b"/") && !tag.starts_with(b"!") && !tag.starts_with(b"?") {
            let ne = tag.iter().position(|c| c.is_ascii_whitespace()).unwrap_or(tag.len());
            let name = &tag[..ne];
            let attrs = tag.len() - ne;
            s.attr_all += attrs;
            let n = std::str::from_utf8(name).unwrap_or("");
            if is_attr_element(n) || n == "enclosure" || is_limits_element(n) || n == "error" || n == "account" {
                s.attr_read += attrs;
            }
        }
        pos = gt;
    }
    s.text += b.len() - pos;
    s
}

// ---------------------------------------------------------------------------
// verify
// ---------------------------------------------------------------------------

fn outcome(r: &PResult) -> String {
    match r {
        Ok(f) if f.error.is_some() => "provider_error".into(),
        Ok(_) => "ok".into(),
        Err(PErr::Truncated) => "truncated".into(),
        Err(PErr::InvalidRoot) => "invalid_root".into(),
        Err(PErr::Malformed(m)) => format!("malformed: {m}"),
    }
}

fn diff(a: &Feed, b: &Feed) -> Option<String> {
    if a.error.is_some() || b.error.is_some() {
        return (a.error != b.error).then(|| format!("error {:?} vs {:?}", a.error, b.error));
    }
    if a.item_count != b.item_count {
        return Some(format!("item_count {} vs {}", a.item_count, b.item_count));
    }
    if a.limits != b.limits {
        return Some(format!("limits {:?} vs {:?}", a.limits, b.limits));
    }
    if a.account_status != b.account_status {
        return Some(format!("account {:?} vs {:?}", a.account_status, b.account_status));
    }
    if a.items.len() != b.items.len() {
        return Some(format!("releases {} vs {}", a.items.len(), b.items.len()));
    }
    for (i, (x, y)) in a.items.iter().zip(&b.items).enumerate() {
        if x == y {
            continue;
        }
        let f = |n: &str, p: &dyn std::fmt::Debug, q: &dyn std::fmt::Debug| format!("item {i} {n}: {p:?} vs {q:?}");
        if x.title != y.title {
            return Some(f("title", &x.title, &y.title));
        }
        if x.guid != y.guid {
            return Some(f("guid", &x.guid, &y.guid));
        }
        if x.link != y.link {
            return Some(f("link", &x.link, &y.link));
        }
        if x.comments != y.comments {
            return Some(f("comments", &x.comments, &y.comments));
        }
        if x.pub_date != y.pub_date {
            return Some(f("pubDate", &x.pub_date, &y.pub_date));
        }
        if x.enclosure != y.enclosure {
            return Some(f("enclosure", &x.enclosure, &y.enclosure));
        }
        if x.attributes.len() != y.attributes.len() {
            let missing: Vec<&str> =
                x.attributes.iter().filter(|p| !y.attributes.contains(p)).map(|p| p.name.as_str()).collect();
            return Some(format!(
                "item {i} attr count {} vs {}; missing {missing:?}",
                x.attributes.len(),
                y.attributes.len()
            ));
        }
        for (j, (p, q)) in x.attributes.iter().zip(&y.attributes).enumerate() {
            if p != q {
                return Some(format!("item {i} attr {j}: {p:?} vs {q:?}"));
            }
        }
    }
    None
}

fn verify(a: &Args) {
    let opts = opts();
    let mut rows = Vec::new();
    for fx in all_fixtures() {
        let refname = reference(fx.fmt);
        let rf = opts.iter().find(|o| o.name == refname).expect("reference");
        let refres = (rf.f)(&mut fx.body.clone());
        for o in opts.iter().filter(|o| o.fmt == fx.fmt && o.parser) {
            let r = (o.f)(&mut fx.body.clone());
            let out = outcome(&r);
            let verdict = match (fx.expect, &r) {
                (Expect::Accept, Ok(f)) => match &refres {
                    Ok(rf) => match diff(rf, f) {
                        None => "same".to_owned(),
                        Some(d) => format!("DIFFERS: {d}"),
                    },
                    Err(_) => "accepted; reference rejected".into(),
                },
                (Expect::Accept, Err(_)) => "WRONG: rejected a valid document".into(),
                (Expect::Truncated, Err(PErr::Truncated)) => "same".into(),
                (Expect::Truncated, Err(_)) => "rejected, not reported as truncated".into(),
                (Expect::Truncated, Ok(_)) => "WRONG: accepted a truncated document".into(),
                (Expect::Reject, Err(_)) => "same".into(),
                (Expect::Reject, Ok(_)) => "WRONG: accepted a malformed document".into(),
            };
            let line = format!(
                "{},{:?},{},{:?},{},{}",
                fx.name,
                fx.fmt,
                o.name,
                fx.expect,
                csv_field(&out),
                csv_field(&verdict)
            );
            if verdict != "same" {
                println!("{line}");
            }
            rows.push(line);
        }
    }
    write_csv(a, "verify", "fixture,format,option,expected,outcome,verdict", &rows);
}

// ---------------------------------------------------------------------------
// mem
// ---------------------------------------------------------------------------

fn mem(a: &Args) {
    assert!(alloc::enabled(), "build with --features count");
    let opts = opts();
    let mut rows = Vec::new();
    let emit = |rows: &mut Vec<String>, fx: &str, fmt: Fmt, input: usize, o: &str, m: alloc::Metrics, out: &str| {
        let line = format!("{fx},{fmt:?},{input},{o},{},{},{},{},{}", m.peak, m.bytes, m.calls, m.live, csv_field(out));
        println!("{line}");
        rows.push(line);
    };
    for fx in fixtures::sized().into_iter().filter(|f| a.wants(f.fmt)) {
        for o in opts.iter().filter(|o| o.fmt == fx.fmt) {
            // Warm-up: one-time initialisation (thread locals, dispatch tables).
            drop_reuse();
            drop((o.f)(&mut fx.body.clone()));
            drop_reuse();
            let mut buf = fx.body.clone();
            alloc::reset();
            let r = (o.f)(&mut buf);
            let m = alloc::metrics();
            let out = outcome(&r);
            drop(r);
            drop_reuse();
            emit(&mut rows, &fx.name, fx.fmt, fx.body.len(), o.name, m, &out);
        }
    }
    // Ten pages of 100, accumulated as the paging loop does.
    for fmt in [Fmt::Xml, Fmt::Json].into_iter().filter(|f| a.wants(*f)) {
        for shape in [Shape::Basic, Shape::Rich] {
            let pages = fixtures::pages(fmt, shape);
            let total: usize = pages.iter().map(Vec::len).sum();
            let name = format!("{}_{}_10x100", if fmt == Fmt::Xml { "x" } else { "j" }, fixtures::shape_name(shape));
            for o in opts.iter().filter(|o| o.fmt == fmt) {
                drop_reuse();
                drop((o.f)(&mut pages[0].clone()));
                drop_reuse();
                let mut bufs: Vec<Vec<u8>> = pages.clone();
                alloc::reset();
                let mut all: Vec<Release> = Vec::new();
                let mut out = "ok".to_owned();
                for b in &mut bufs {
                    match (o.f)(b) {
                        Ok(f) => all.extend(f.items),
                        Err(e) => out = outcome(&Err(e)),
                    }
                }
                let m = alloc::metrics();
                drop(all);
                drop_reuse();
                emit(&mut rows, &name, fmt, total, o.name, m, &out);
            }
        }
    }
    write_csv(
        a,
        "mem",
        "fixture,format,input_bytes,option,peak_heap_bytes,alloc_bytes_total,alloc_calls,retained_bytes,outcome",
        &rows,
    );
}

// ---------------------------------------------------------------------------
// speed
// ---------------------------------------------------------------------------

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn speed(a: &Args) {
    let opts = opts();
    let mut rows = Vec::new();
    let mut cases: Vec<(String, Fmt, Vec<Vec<u8>>)> =
        fixtures::sized().into_iter().map(|f| (f.name, f.fmt, vec![f.body])).collect();
    for fmt in [Fmt::Xml, Fmt::Json] {
        let name = format!("{}_rich_10x100", if fmt == Fmt::Xml { "x" } else { "j" });
        cases.push((name, fmt, fixtures::pages(fmt, Shape::Rich)));
    }
    cases.retain(|c| a.wants(c.1));
    for (name, fmt, bodies) in cases {
        let sel: Vec<&Opt> = opts.iter().filter(|o| o.fmt == fmt).collect();
        let bytes: usize = bodies.iter().map(Vec::len).sum();
        let rounds = if bytes > 1_000_000 { 41 } else { 151 };
        let mut times = vec![Vec::with_capacity(rounds); sel.len()];
        for round in 0..rounds + 3 {
            for k in 0..sel.len() {
                let i = (k + round) % sel.len();
                let mut bufs = bodies.clone();
                drop_reuse();
                let t = Instant::now();
                let mut keep = Vec::with_capacity(bufs.len());
                for b in &mut bufs {
                    keep.push((sel[i].f)(b));
                }
                let dt = t.elapsed().as_secs_f64() * 1e3;
                drop(keep);
                if round >= 3 {
                    times[i].push(dt);
                }
            }
        }
        for (o, t) in sel.iter().zip(&mut times) {
            let min = t.iter().copied().fold(f64::INFINITY, f64::min);
            let med = median(t);
            let line = format!("{name},{fmt:?},{bytes},{},{rounds},{med:.4},{min:.4}", o.name);
            println!("{line}");
            rows.push(line);
        }
    }
    drop_reuse();
    write_csv(a, "speed", "fixture,format,input_bytes,option,rounds,median_ms,min_ms", &rows);
}

// ---------------------------------------------------------------------------
// conc: 50 parsers at once, peak resident set of the process
// ---------------------------------------------------------------------------

fn max_rss_bytes() -> u64 {
    // SAFETY: getrusage writes into the zeroed struct we pass; no other
    // invariants.
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    // SAFETY: valid pointer to a rusage struct owned by this frame.
    unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut ru) };
    let v = ru.ru_maxrss as u64;
    if cfg!(target_os = "macos") { v } else { v * 1024 }
}

fn conc_child(a: &Args) {
    let opt = a.rest[0].clone();
    let fx = find_fixture(&a.rest[1]);
    let threads: usize = a.rest.get(2).and_then(|v| v.parse().ok()).unwrap_or(50);
    let iters: usize = a.rest.get(3).and_then(|v| v.parse().ok()).unwrap_or(10);
    let f: Option<ParseFn> = opts().into_iter().find(|o| o.name == opt && o.fmt == fx.fmt).map(|o| o.f);
    if opt != "none" && f.is_none() {
        panic!("no option {opt} for {}", fx.name);
    }
    let base = max_rss_bytes();
    let barrier = std::sync::Barrier::new(threads);
    std::thread::scope(|s| {
        for _ in 0..threads {
            let (barrier, body) = (&barrier, &fx.body);
            s.spawn(move || {
                barrier.wait();
                for _ in 0..iters {
                    let mut b = body.clone();
                    if let Some(f) = f {
                        let r = f(&mut b);
                        std::hint::black_box(&r);
                    }
                    std::hint::black_box(&b);
                }
                drop_reuse();
            });
        }
    });
    println!("{base} {}", max_rss_bytes());
}

fn conc(a: &Args) {
    let exe = std::env::current_exe().expect("exe");
    let fixtures_sel = ["x_rich_100", "x_rich_1000", "j_rich_100", "j_rich_1000"];
    let mut rows = Vec::new();
    for fxn in fixtures_sel {
        let fmt = if fxn.starts_with('x') { Fmt::Xml } else { Fmt::Json };
        let mut names = vec!["none"];
        names.extend(opts().iter().filter(|o| o.fmt == fmt).map(|o| o.name));
        for name in names {
            let mut peaks = Vec::new();
            for _ in 0..5 {
                let o = std::process::Command::new(&exe).args(["conc-child", name, fxn]).output().expect("spawn");
                let s = String::from_utf8_lossy(&o.stdout);
                let mut p = s.split_whitespace().map(|v| v.parse::<u64>().unwrap_or(0));
                let (_base, peak) = (p.next().unwrap_or(0), p.next().unwrap_or(0));
                peaks.push(peak as f64);
            }
            let med = median(&mut peaks);
            let mut line = String::new();
            let _ = write!(line, "{fxn},{fmt:?},{name},50,{med:.0}");
            println!("{line}");
            rows.push(line);
        }
    }
    write_csv(a, "conc", "fixture,format,option,threads,median_peak_rss_bytes", &rows);
}
