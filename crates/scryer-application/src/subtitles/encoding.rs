//! Text encoding of downloaded subtitles.
//!
//! Providers still serve many subtitles in legacy code pages (windows-1251 for
//! Russian, windows-1250 for Czech, GBK for Chinese, and so on). Players that
//! assume UTF-8 show those as garbage. A downloaded subtitle is converted to
//! UTF-8 before it is first written, using its language as a hint, but only
//! when the detection agrees with what that language is written in. When the
//! guess is unsure the provider's bytes are kept as they are.

use encoding_rs::Encoding;

/// Text subtitle formats whose bytes are converted. Image formats (`idx`, and
/// a VobSub `.sub`) are never decoded: a binary `.sub` fails the control
/// character check below and keeps its bytes.
const TEXT_FORMATS: &[&str] = &["srt", "ass", "ssa", "vtt", "sub"];

/// How a language is usually written when it is not UTF-8: the top-level
/// domain that steers the detector toward that script, and the encodings a
/// guess must land on before it is trusted.
struct LegacyScript {
    tld: &'static [u8],
    encodings: &'static [&'static str],
}

const WESTERN: LegacyScript = LegacyScript {
    tld: b"fr",
    encodings: &["windows-1252"],
};
const ICELANDIC: LegacyScript = LegacyScript {
    tld: b"is",
    encodings: &["windows-1252"],
};
const CENTRAL_WINDOWS: LegacyScript = LegacyScript {
    tld: b"cz",
    encodings: &["windows-1250", "ISO-8859-2"],
};
const CENTRAL_ISO: LegacyScript = LegacyScript {
    tld: b"pl",
    encodings: &["windows-1250", "ISO-8859-2"],
};
const CYRILLIC: LegacyScript = LegacyScript {
    tld: b"ru",
    encodings: &["windows-1251", "KOI8-U", "IBM866", "ISO-8859-5"],
};
const GREEK: LegacyScript = LegacyScript {
    tld: b"gr",
    encodings: &["windows-1253", "ISO-8859-7"],
};
const TURKISH: LegacyScript = LegacyScript {
    tld: b"tr",
    encodings: &["windows-1254"],
};
const HEBREW: LegacyScript = LegacyScript {
    tld: b"il",
    encodings: &["windows-1255", "ISO-8859-8"],
};
const ARABIC: LegacyScript = LegacyScript {
    tld: b"sa",
    encodings: &["windows-1256", "ISO-8859-6"],
};
const BALTIC: LegacyScript = LegacyScript {
    tld: b"lt",
    encodings: &["windows-1257", "ISO-8859-4", "ISO-8859-13"],
};
const VIETNAMESE: LegacyScript = LegacyScript {
    tld: b"vn",
    encodings: &["windows-1258"],
};
const THAI: LegacyScript = LegacyScript {
    tld: b"th",
    encodings: &["windows-874"],
};
const JAPANESE: LegacyScript = LegacyScript {
    tld: b"jp",
    encodings: &["Shift_JIS", "EUC-JP"],
};
const SIMPLIFIED_CHINESE: LegacyScript = LegacyScript {
    tld: b"cn",
    encodings: &["GBK", "gb18030"],
};
const TRADITIONAL_CHINESE: LegacyScript = LegacyScript {
    tld: b"tw",
    encodings: &["Big5"],
};
const KOREAN: LegacyScript = LegacyScript {
    tld: b"kr",
    encodings: &["EUC-KR"],
};

/// The legacy script of a normalized subtitle language code. A language that
/// is not listed, or that is written in more than one script (Serbian, for
/// one), gets no conversion.
fn legacy_script(language: &str) -> Option<&'static LegacyScript> {
    Some(match language {
        "eng" | "deu" | "fra" | "spa" | "ea" | "ita" | "nld" | "por" | "pob" | "swe" | "dan"
        | "nor" | "fin" | "cat" | "eus" | "glg" | "ind" | "msa" | "afr" | "sqi" => &WESTERN,
        "isl" => &ICELANDIC,
        "ces" | "slk" | "hrv" | "slv" | "bos" | "ron" => &CENTRAL_WINDOWS,
        "pol" | "hun" => &CENTRAL_ISO,
        "rus" | "ukr" | "bul" | "mkd" | "bel" => &CYRILLIC,
        "ell" => &GREEK,
        "tur" => &TURKISH,
        "heb" => &HEBREW,
        "ara" | "fas" | "urd" => &ARABIC,
        "lav" | "lit" | "est" => &BALTIC,
        "vie" => &VIETNAMESE,
        "tha" => &THAI,
        "jpn" => &JAPANESE,
        "zho" => &SIMPLIFIED_CHINESE,
        "zht" => &TRADITIONAL_CHINESE,
        "kor" => &KOREAN,
        _ => return None,
    })
}

/// The subtitle as UTF-8 when its encoding is known with confidence, or
/// `None` when the bytes should be written as the provider sent them: they are
/// UTF-8 already, the format is not text, or the guess is unsure.
pub(crate) fn utf8_subtitle_content(format: &str, language: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    if !TEXT_FORMATS.contains(&format) || bytes.is_empty() {
        return None;
    }
    if std::str::from_utf8(bytes).is_ok() {
        return None;
    }
    // A byte order mark names the encoding outright.
    if let Some((encoding, bom_len)) = Encoding::for_bom(bytes)
        && encoding != encoding_rs::UTF_8
    {
        let (text, had_errors) = encoding.decode_without_bom_handling(&bytes[bom_len..]);
        return (!had_errors && is_clean_text(&text)).then(|| text.into_owned().into_bytes());
    }

    let script = legacy_script(language)?;
    let mut detector = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Deny);
    detector.feed(bytes, true);
    // The guess steered by the language and the guess from the bytes alone
    // must both land on an encoding the language is written in. Bytes in
    // another script, labelled with the wrong language, fail the second.
    let expected = |encoding: &'static Encoding| {
        script
            .encodings
            .iter()
            .any(|name| encoding.name().eq_ignore_ascii_case(name))
    };
    let encoding = detector.guess(Some(script.tld), chardetng::Utf8Detection::Deny);
    if !expected(encoding) || !expected(detector.guess(None, chardetng::Utf8Detection::Deny)) {
        return None;
    }
    let (text, had_errors) = encoding.decode_without_bom_handling(bytes);
    (!had_errors && is_clean_text(&text)).then(|| text.into_owned().into_bytes())
}

/// Subtitle text never holds control characters other than tab and line
/// breaks. Their presence means the bytes were binary or the decode was wrong.
fn is_clean_text(text: &str) -> bool {
    !text.chars().any(|ch| {
        (ch.is_control() && !matches!(ch, '\t' | '\n' | '\r')) || ch == char::REPLACEMENT_CHARACTER
    })
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    fn encode(encoding: &'static Encoding, text: &str) -> Vec<u8> {
        let (bytes, _, had_errors) = encoding.encode(text);
        assert!(!had_errors);
        bytes.into_owned()
    }

    const RUSSIAN: &str = "1\n00:00:01,000 --> 00:00:02,000\nПривет, как у тебя дела сегодня? Всё хорошо, спасибо.\n\n2\n00:00:03,000 --> 00:00:04,000\nМы встретимся завтра вечером у старого моста.\n";
    const CZECH: &str = "1\n00:00:01,000 --> 00:00:02,000\nDobrý den, jak se máte? Děkuji, mám se velmi dobře.\n\n2\n00:00:03,000 --> 00:00:04,000\nUvidíme se zítra večer u starého mostu, příteli.\n";
    const FRENCH: &str = "1\n00:00:01,000 --> 00:00:02,000\nC'était une très belle journée à la plage, n'est-ce pas ?\n\n2\n00:00:03,000 --> 00:00:04,000\nOui, et le dîner était délicieux. À demain !\n";

    #[test]
    fn utf8_input_is_left_alone() {
        assert_eq!(
            utf8_subtitle_content("srt", "rus", RUSSIAN.as_bytes()),
            None
        );
    }

    #[test]
    fn cyrillic_code_page_converts_for_russian() {
        let bytes = encode(encoding_rs::WINDOWS_1251, RUSSIAN);
        let converted = utf8_subtitle_content("srt", "rus", &bytes).expect("converted");
        assert_eq!(String::from_utf8(converted).unwrap(), RUSSIAN);
    }

    #[test]
    fn central_european_code_page_converts_for_czech() {
        let bytes = encode(encoding_rs::WINDOWS_1250, CZECH);
        let converted = utf8_subtitle_content("srt", "ces", &bytes).expect("converted");
        assert_eq!(String::from_utf8(converted).unwrap(), CZECH);
    }

    #[test]
    fn western_code_page_converts_for_french() {
        let bytes = encode(encoding_rs::WINDOWS_1252, FRENCH);
        let converted = utf8_subtitle_content("ass", "fra", &bytes).expect("converted");
        assert_eq!(String::from_utf8(converted).unwrap(), FRENCH);
    }

    #[test]
    fn utf16_with_bom_converts() {
        let mut bytes = vec![0xFF, 0xFE];
        for unit in RUSSIAN.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        let converted = utf8_subtitle_content("srt", "eng", &bytes).expect("converted");
        assert_eq!(String::from_utf8(converted).unwrap(), RUSSIAN);
    }

    #[test]
    fn guess_outside_the_language_script_keeps_original_bytes() {
        // Cyrillic bytes labelled French: the detector lands on a Cyrillic
        // code page, which French is not written in.
        let bytes = encode(encoding_rs::WINDOWS_1251, RUSSIAN);
        assert_eq!(utf8_subtitle_content("srt", "fra", &bytes), None);
    }

    #[test]
    fn unknown_language_keeps_original_bytes() {
        let bytes = encode(encoding_rs::WINDOWS_1251, RUSSIAN);
        assert_eq!(utf8_subtitle_content("srt", "srp", &bytes), None);
        assert_eq!(utf8_subtitle_content("srt", "und", &bytes), None);
    }

    #[test]
    fn binary_and_image_formats_keep_original_bytes() {
        let vobsub = [
            0x00, 0x00, 0x01, 0xBA, 0x44, 0x00, 0x04, 0x00, 0xFF, 0xFE, 0x80,
        ];
        assert_eq!(utf8_subtitle_content("sub", "eng", &vobsub), None);
        let bytes = encode(encoding_rs::WINDOWS_1251, RUSSIAN);
        assert_eq!(utf8_subtitle_content("idx", "rus", &bytes), None);
    }
}
