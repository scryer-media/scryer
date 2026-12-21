use std::borrow::Cow;

use quick_xml::events::Event;
use scryer_codec::xml::{self, Limits, Reference, XmlErrorKind};

/// Collects element text the way callers do in quick-xml 0.42: `Text`,
/// `CData` and `GeneralRef` events concatenated.
fn collect_text(bytes: &[u8]) -> Result<String, xml::XmlError> {
    let mut reader = xml::reader_bounded(bytes, Limits::DEFAULT)?;
    let mut out = String::new();
    loop {
        match reader.read_event()? {
            Event::Text(text) => out.push_str(&xml::text_content(&text)),
            Event::CData(cdata) => out.push_str(&xml::cdata_content(&cdata)),
            Event::GeneralRef(reference) => xml::resolve_ref(&reference)?.push_to(&mut out),
            Event::Eof => return Ok(out),
            _ => {}
        }
    }
}

fn first_error_kind(bytes: &[u8]) -> XmlErrorKind {
    let mut reader = xml::reader(bytes);
    loop {
        match reader.read_event() {
            Ok(Event::Eof) => panic!("document should fail"),
            Ok(_) => {}
            Err(error) => return xml::XmlError::from(error).kind(),
        }
    }
}

#[test]
fn reader_configuration() {
    let config = xml::reader(b"").config().clone();
    assert!(!config.trim_text_start);
    assert!(!config.trim_text_end);
    assert!(!config.expand_empty_elements);
    assert!(config.check_end_names);
    assert!(!config.allow_unmatched_ends);
    assert!(!config.allow_dangling_amp);
    assert!(!config.check_comments);
    assert!(config.trim_markup_names_in_closing_tags);
    let ns = xml::ns_reader(b"").config().clone();
    assert_eq!(ns.trim_text_start, config.trim_text_start);
    assert_eq!(ns.expand_empty_elements, config.expand_empty_elements);
    assert_eq!(ns.check_end_names, config.check_end_names);
}

#[test]
fn whitespace_is_kept_and_empty_elements_stay_empty() {
    let mut reader = xml::reader(b"<a>\n  <b/>\n</a>");
    let mut events = Vec::new();
    loop {
        match reader.read_event().unwrap() {
            Event::Eof => break,
            Event::Start(_) => events.push("start"),
            Event::End(_) => events.push("end"),
            Event::Empty(_) => events.push("empty"),
            Event::Text(text) => {
                assert!(
                    text.starts_with('\n'),
                    "whitespace text is kept: {:?}",
                    &*text
                );
                events.push("text");
            }
            _ => events.push("other"),
        }
    }
    assert_eq!(events, ["start", "text", "empty", "text", "end"]);
}

#[test]
fn entities_and_char_refs() {
    let text = collect_text(b"<t>a &amp; b &lt;c&gt; &quot;&apos; &#233;&#x00E9;</t>").unwrap();
    assert_eq!(text, "a & b <c> \"' \u{e9}\u{e9}");
}

#[test]
fn unknown_entity_is_escape_error() {
    let error = collect_text(b"<t>&nbsp;</t>").unwrap_err();
    assert_eq!(error.kind(), XmlErrorKind::Escape);
    assert_eq!(
        xml::resolve_ref(&quick_xml::events::BytesRef::new("bogus"))
            .unwrap_err()
            .kind(),
        XmlErrorKind::Escape
    );
    assert_eq!(
        xml::resolve_ref(&quick_xml::events::BytesRef::new("#xZZ"))
            .unwrap_err()
            .kind(),
        XmlErrorKind::Escape
    );
}

#[test]
fn reference_values() {
    assert_eq!(
        xml::resolve_ref(&quick_xml::events::BytesRef::new("amp")).unwrap(),
        Reference::Predefined("&")
    );
    assert_eq!(
        xml::resolve_ref(&quick_xml::events::BytesRef::new("#65")).unwrap(),
        Reference::Char('A')
    );
}

#[test]
fn cdata_is_verbatim() {
    let text = collect_text(b"<t><![CDATA[<b>&amp;</b>]]></t>").unwrap();
    assert_eq!(text, "<b>&amp;</b>");
}

#[test]
fn text_borrows_from_the_input() {
    let input = b"<t>plain text</t>".to_vec();
    let mut reader = xml::reader(&input);
    let range = input.as_ptr_range();
    loop {
        match reader.read_event().unwrap() {
            Event::Text(text) => {
                let content = xml::text_content(&text);
                match content {
                    Cow::Borrowed(value) => {
                        assert_eq!(value, "plain text");
                        assert!(range.contains(&value.as_ptr()));
                    }
                    Cow::Owned(_) => panic!("plain text should borrow"),
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
}

#[test]
fn line_ends_are_normalized() {
    assert_eq!(collect_text(b"<t>a\r\nb\rc</t>").unwrap(), "a\nb\nc");
}

#[test]
fn attribute_values() {
    let input = br#"<t plain="x y" escaped="a &amp; b" spaced="a&#10;b	c"/>"#;
    let mut reader = xml::reader(input);
    let Event::Empty(start) = reader.read_event().unwrap() else {
        panic!("expected an empty element");
    };
    let mut values = Vec::new();
    for attribute in start.attributes() {
        let attribute = attribute.map_err(xml::XmlError::from).unwrap();
        let value = xml::attr_value(&attribute).unwrap();
        values.push((attribute.key.as_ref().to_owned(), value.into_owned()));
    }
    assert_eq!(
        values,
        [
            ("plain".to_owned(), "x y".to_owned()),
            ("escaped".to_owned(), "a & b".to_owned()),
            ("spaced".to_owned(), "a\nb c".to_owned()),
        ]
    );
}

#[test]
fn unescape_borrows_when_clean() {
    assert!(matches!(
        xml::unescape("plain").unwrap(),
        Cow::Borrowed("plain")
    ));
    assert_eq!(xml::unescape("a &lt; b").unwrap(), "a < b");
    assert_eq!(
        xml::unescape("&bogus;").unwrap_err().kind(),
        XmlErrorKind::Escape
    );
}

#[test]
fn error_kinds() {
    assert_eq!(first_error_kind(b"<a></b>"), XmlErrorKind::IllFormed);
    assert_eq!(first_error_kind(b"</a>"), XmlErrorKind::IllFormed);
    assert_eq!(first_error_kind(b"<a>&</a>"), XmlErrorKind::IllFormed);
    assert_eq!(first_error_kind(b"<a"), XmlErrorKind::Syntax);
    assert_eq!(first_error_kind(b"<!-- open"), XmlErrorKind::Syntax);
    assert_eq!(
        first_error_kind(b"<a>\xff\xfe</a>"),
        XmlErrorKind::InvalidUtf8
    );
}

#[test]
fn bounded_reader_reports_position() {
    let mut reader = xml::reader_bounded(b"<a><b></c></a>", Limits::DEFAULT).unwrap();
    let error = loop {
        match reader.read_event() {
            Ok(Event::Eof) => panic!("document should fail"),
            Ok(_) => {}
            Err(error) => break error,
        }
    };
    assert_eq!(error.kind(), XmlErrorKind::IllFormed);
    assert!(error.offset().is_some());
}

#[test]
fn size_bound() {
    let limits = Limits {
        max_bytes: 4,
        max_depth: 8,
    };
    let error = xml::reader_bounded(b"<a></a>", limits).err().unwrap();
    assert_eq!(error.kind(), XmlErrorKind::TooLarge);
    assert_eq!(error.limit(), Some(4));
    assert_eq!(error.actual(), Some(7));
    assert!(xml::reader_bounded(b"<a/>", limits).is_ok());
}

#[test]
fn depth_bound() {
    let limits = Limits {
        max_bytes: 1 << 20,
        max_depth: 3,
    };
    let read_all = |bytes: &[u8]| -> Result<usize, xml::XmlError> {
        let mut reader = xml::reader_bounded(bytes, limits)?;
        let mut max = 0;
        loop {
            match reader.read_event()? {
                Event::Eof => return Ok(max),
                _ => max = max.max(reader.depth()),
            }
        }
    };
    assert_eq!(read_all(b"<a><b><c><d/></c></b></a>").unwrap(), 3);
    let error = read_all(b"<a><b><c><d></d></c></b></a>").unwrap_err();
    assert_eq!(error.kind(), XmlErrorKind::TooDeep);
    assert_eq!(error.limit(), Some(3));
    // Siblings do not accumulate depth.
    assert_eq!(
        read_all(b"<a><b><c/></b><b><c/></b><b><c/></b></a>").unwrap(),
        2
    );
}

#[test]
fn read_to_end_closes_the_level() {
    let mut reader =
        xml::reader_bounded(b"<a><skip><x><y/></x></skip><b/></a>", Limits::DEFAULT).unwrap();
    assert!(matches!(reader.read_event().unwrap(), Event::Start(_)));
    let Event::Start(skip) = reader.read_event().unwrap() else {
        panic!("expected <skip>");
    };
    assert_eq!(reader.depth(), 2);
    reader.read_to_end(skip.name()).unwrap();
    assert_eq!(reader.depth(), 1);
    assert!(matches!(reader.read_event().unwrap(), Event::Empty(_)));
    assert!(matches!(reader.read_event().unwrap(), Event::End(_)));
    assert_eq!(reader.depth(), 0);
}

#[test]
fn utf8_bom_is_skipped() {
    assert_eq!(collect_text(b"\xEF\xBB\xBF<t>x</t>").unwrap(), "x");
}
