//! Convention-neutral word tables for the lattice attribute pass.
//!
//! Only words whose meaning does not depend on a regional naming convention
//! live here: English language names, ISO 639 codes, scene source words and
//! English edition words. Words that belong to one convention (French VFF,
//! Brazilian Dublado, Spanish Castellano, ...) live in `conventions::*`.

use crate::model::ReleaseSource;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum CodeStrength {
    /// Full language name (`FRENCH`, `Hindi`): accepted in any case but all-lowercase.
    Name,
    /// ISO 639-2/3 code (`ENG`, `GER`): accepted uppercase, or inside a language list.
    Code3,
    /// ISO 639-1 code (`EN`, `FR`): accepted only uppercase and inside a language list.
    Code2,
    /// A word of a naming convention whose gate is open.
    Convention,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct LangWord {
    pub code: &'static str,
    pub strength: CodeStrength,
    /// A three-letter code that is also a common word (`CAT`, `DAN`, `FIN`):
    /// accepted only inside a language list.
    pub ambiguous: bool,
    /// The word itself names a subtitle track.
    pub subtitle: bool,
}

const fn name(code: &'static str) -> Option<LangWord> {
    Some(LangWord {
        code,
        strength: CodeStrength::Name,
        ambiguous: false,
        subtitle: false,
    })
}
/// A language name that fansub tags write for their subtitle track
/// (`[Malay]`, `(Filipino)`): a subtitle language unless an audio marker
/// sits next to it.
const fn sub_name(code: &'static str) -> Option<LangWord> {
    Some(LangWord {
        code,
        strength: CodeStrength::Name,
        ambiguous: false,
        subtitle: true,
    })
}
const fn c3(code: &'static str) -> Option<LangWord> {
    Some(LangWord {
        code,
        strength: CodeStrength::Code3,
        ambiguous: false,
        subtitle: false,
    })
}
const fn c3_ambiguous(code: &'static str) -> Option<LangWord> {
    Some(LangWord {
        code,
        strength: CodeStrength::Code3,
        ambiguous: true,
        subtitle: false,
    })
}
const fn c2(code: &'static str) -> Option<LangWord> {
    Some(LangWord {
        code,
        strength: CodeStrength::Code2,
        ambiguous: false,
        subtitle: false,
    })
}
/// A two-letter code that is also an English word or common abbreviation (`IT`, `NO`):
/// only inside a language list.
const fn c2_ambiguous(code: &'static str) -> Option<LangWord> {
    Some(LangWord {
        code,
        strength: CodeStrength::Code2,
        ambiguous: true,
        subtitle: false,
    })
}

/// Normalized (uppercase, accent-folded) word -> language.
pub(crate) fn language_word(word: &str) -> Option<LangWord> {
    match word {
        // English names
        "ENGLISH" => name("eng"),
        "FRENCH" => name("fra"),
        "GERMAN" => name("deu"),
        "SPANISH" => name("spa"),
        "ITALIAN" => name("ita"),
        "JAPANESE" => name("jpn"),
        "CHINESE" | "MANDARIN" | "CANTONESE" => name("zho"),
        "RUSSIAN" => name("rus"),
        "UKRAINIAN" => name("ukr"),
        "PORTUGUESE" => name("por"),
        "POLISH" => name("pol"),
        "FINNISH" => name("fin"),
        "HUNGARIAN" => name("hun"),
        "HEBREW" => name("heb"),
        "KOREAN" => name("kor"),
        "ROMANIAN" => name("ron"),
        "SWEDISH" => name("swe"),
        "NORWEGIAN" => name("nor"),
        "DANISH" => name("dan"),
        "DUTCH" | "FLEMISH" => name("nld"),
        "CZECH" => name("ces"),
        "SLOVAK" => name("slk"),
        "TURKISH" => name("tur"),
        "BULGARIAN" => name("bul"),
        "HINDI" => name("hin"),
        "TAMIL" => name("tam"),
        "TELUGU" => name("tel"),
        "MALAYALAM" => name("mal"),
        "KANNADA" => name("kan"),
        "BENGALI" => name("ben"),
        "MARATHI" => name("mar"),
        "PUNJABI" => name("pan"),
        "THAI" => name("tha"),
        "ARABIC" => name("ara"),
        "ICELANDIC" => name("isl"),
        "LATVIAN" => name("lav"),
        "LITHUANIAN" => name("lit"),
        "ESTONIAN" => name("est"),
        "VIETNAMESE" => name("vie"),
        "CATALAN" => name("cat"),
        "GEORGIAN" => name("kat"),
        "GREEK" => name("ell"),
        "SERBIAN" => name("srp"),
        "CROATIAN" => name("hrv"),
        "SLOVENIAN" => name("slv"),
        "INDONESIAN" => name("ind"),
        "MALAY" => sub_name("msa"),
        "PERSIAN" => name("fas"),
        "TAGALOG" | "FILIPINO" => sub_name("tgl"),
        // ISO 639-2/3 codes that are not common words
        "ENG" => c3("eng"),
        "JPN" | "JAP" => c3("jpn"),
        "FRA" | "FRE" => c3("fra"),
        "GER" | "DEU" => c3("deu"),
        "SPA" | "ESP" => c3("spa"),
        "ITA" => c3("ita"),
        "RUS" => c3("rus"),
        "UKR" => c3("ukr"),
        "POR" => c3("por"),
        "POL" => c3("pol"),
        "HUN" => c3("hun"),
        "HEB" => c3("heb"),
        "KOR" => c3("kor"),
        "ZHO" | "CHI" => c3("zho"),
        "RUM" | "RON" => c3("ron"),
        "SWE" => c3("swe"),
        "NOR" => c3("nor"),
        "NLD" | "DUT" => c3("nld"),
        "CZE" | "CES" => c3("ces"),
        "SLK" => c3("slk"),
        "TUR" => c3("tur"),
        "BUL" => c3("bul"),
        "HIN" => c3("hin"),
        "THA" => c3("tha"),
        "ARA" => c3("ara"),
        "LAV" => c3("lav"),
        "LIT" => c3("lit"),
        "VIE" => c3("vie"),
        "GRE" | "ELL" => c3("ell"),
        "HRV" => c3("hrv"),
        "SRP" => c3("srp"),
        // ISO 639-2/3 codes that are also everyday words or abbreviations
        "CAT" => c3_ambiguous("cat"),
        "DAN" => c3_ambiguous("dan"),
        "FIN" => c3_ambiguous("fin"),
        "TAM" => c3_ambiguous("tam"),
        "TEL" => c3_ambiguous("tel"),
        "MAL" => c3_ambiguous("mal"),
        "KAN" => c3_ambiguous("kan"),
        "BEN" => c3_ambiguous("ben"),
        "MAR" => c3_ambiguous("mar"),
        "PAN" => c3_ambiguous("pan"),
        "EST" => c3_ambiguous("est"),
        "ISL" | "ICE" => c3_ambiguous("isl"),
        "IND" => c3_ambiguous("ind"),
        "SLO" | "SLV" => c3_ambiguous("slv"),
        "KAT" | "GEO" => c3_ambiguous("kat"),
        // ISO 639-1 codes (only inside a language list)
        "EN" => c2("eng"),
        "FR" => c2("fra"),
        "DE" => c2("deu"),
        "ES" => c2("spa"),
        "IT" => c2_ambiguous("ita"),
        "JA" | "JP" => c2("jpn"),
        "ZH" => c2("zho"),
        "RU" => c2("rus"),
        // bare `UK` is the United Kingdom
        "UK" => c2_ambiguous("ukr"),
        "UA" => c2("ukr"),
        "PT" => c2("por"),
        "PL" => c2("pol"),
        "NL" => c2("nld"),
        "SV" => c2("swe"),
        "NO" | "NB" => c2_ambiguous("nor"),
        "DA" => c2_ambiguous("dan"),
        "FI" => c2("fin"),
        "HU" => c2("hun"),
        "HE" => c2_ambiguous("heb"),
        "KO" => c2("kor"),
        "RO" => c2("ron"),
        "CS" | "CZ" => c2("ces"),
        "SK" => c2_ambiguous("slk"),
        "TR" => c2("tur"),
        "BG" => c2("bul"),
        "HI" => c2_ambiguous("hin"),
        "TH" => c2_ambiguous("tha"),
        "AR" => c2_ambiguous("ara"),
        "EL" => c2_ambiguous("ell"),
        "VI" => c2("vie"),
        "LT" => c2("lit"),
        "LV" => c2("lav"),
        "ET" => c2_ambiguous("est"),
        // `HR.HDTV`: scene "high resolution"; Croatian only inside a list.
        "HR" => c2_ambiguous("hrv"),
        "SR" => c2("srp"),
        "TA" => c2_ambiguous("tam"),
        "TE" => c2_ambiguous("tel"),
        "ML" => c2("mal"),
        _ => None,
    }
}

/// `RoDubbed`, `HebDub`, `KORSUB`: a language code fused with a track marker.
pub(crate) fn language_with_track_affix(word: &str) -> Option<LangWord> {
    const SUFFIXES: &[(&str, bool)] = &[
        ("DUBBED", false),
        ("DUBS", false),
        ("DUB", false),
        ("SUBS", true),
        ("SUBBED", true),
        ("SUB", true),
    ];
    for (suffix, subtitle) in SUFFIXES {
        if let Some(head) = word.strip_suffix(suffix)
            && head.len() >= 2
            && let Some(mut lang) = language_word(head)
        {
            lang.strength = CodeStrength::Convention;
            lang.subtitle = *subtitle;
            return Some(lang);
        }
    }
    // `DubUkr`: the dub marker written first, before a three-letter code.
    if let Some(tail) = word.strip_prefix("DUB")
        && tail.len() >= 3
        && let Some(mut lang) = language_word(tail)
    {
        lang.strength = CodeStrength::Convention;
        lang.subtitle = false;
        return Some(lang);
    }
    None
}

/// An ordinary word: alphabetic, three letters or more, not all uppercase, and not
/// a word any attribute table knows.
pub(crate) fn is_plain_word(norm: &str, raw: &str) -> bool {
    norm.len() >= 3
        && norm.chars().all(char::is_alphabetic)
        && super::case_of(raw) != super::Case::Upper
        && language_word(norm).is_none()
        && marker(norm).is_none()
        && !is_technical_word(norm)
        // `GERMAN.ANiME`: the anime tag does not make the language a phrase.
        && !(norm == "ANIME")
}

/// A regional qualifier written after a language (`Esp LA`, `Español Neutro`,
/// `Spa Latam`): it narrows the language, it is not a phrase word.
pub(crate) fn region_qualifier(norm: &str) -> bool {
    matches!(norm, "LA" | "LAT" | "LATAM" | "NEUTRO" | "NEUTRAL")
}

/// Words of the technical tail: sources, resolutions, codecs, audio, scene tags.
pub(crate) fn is_technical_word(norm: &str) -> bool {
    if source_word(norm).is_some() {
        return true;
    }
    let digits_then = |suffix: &str| {
        norm.strip_suffix(suffix)
            .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
    };
    if digits_then("P") || digits_then("I") || digits_then("K") {
        return true;
    }
    const EXACT: &[&str] = &[
        "X264", "X265", "H264", "H265", "HEVC", "AVC", "AV1", "XVID", "DIVX", "MPEG2", "VC1",
        "AAC", "AC3", "EAC3", "DD", "DDP", "DTS", "TRUEHD", "FLAC", "OPUS", "MP3", "ATMOS", "HDR",
        "HDR10", "DV", "DOVI", "10BIT", "REMUX", "PROPER", "REPACK", "INTERNAL", "LIMITED",
        "COMPLETE", "MULTI", "MKV", "MP4", "AVI", "WS", "DOKU", "READNFO", "NF", "AMZN", "DSNP",
        "HMAX", "ATVP", "HULU",
    ];
    const WITH_DIGITS: &[&str] = &[
        "AAC", "DDP", "DD", "EAC3", "AC3", "DTS", "TRUEHD", "FLAC", "OPUS", "HDR",
    ];
    EXACT.contains(&norm)
        || (matches!(norm, "DTV" | "DL"))
        || (matches!(norm, "VHS" | "VHSRIP"))
        || WITH_DIGITS.iter().any(|p| {
            norm.strip_prefix(p)
                .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
        })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Marker {
    Subtitle,
    Audio,
}

/// Convention-neutral track markers next to a language.
pub(crate) fn marker(word: &str) -> Option<Marker> {
    match word {
        "SUB" | "SUBS" | "SUBBED" | "SUBTITLE" | "SUBTITLES" | "SUBTITLED" | "SOFTSUB"
        | "SOFTSUBS" | "HARDSUB" | "HARDSUBS" | "HARDSUBBED" | "FANSUB" | "CC" | "FORCED" => {
            Some(Marker::Subtitle)
        }
        "DUB" | "DUBS" | "DUBBED" | "AUDIO" | "DUAL" | "DUALAUDIO" => Some(Marker::Audio),
        _ => None,
    }
}

/// A source word written as a running-text word (`Cam`, `cam`) is also an
/// ordinary word (`Show.S22E04.The.Cam.720p.HDTV`): it names the
/// source only when the name writes no other source word. `CAM`, `HDCAM` and
/// `CAMRip` stay full source words.
pub(crate) fn weak_source_word(raw: &str) -> bool {
    matches!(raw, "Cam" | "cam")
}

/// Container extensions that collide with source words (`.ts`).
pub(crate) fn is_container_word(word: &str) -> bool {
    matches!(word, "TS" | "M2TS" | "MTS")
}

/// Scene / P2P source words. Broadcast captures of any definition fold into HDTV.
pub(crate) fn source_word(word: &str) -> Option<ReleaseSource> {
    match word {
        "BLURAY" | "BLU" | "BDRIP" | "BRRIP" | "BD" | "BDREMUX" | "BDMV" | "BDISO" | "BD25"
        | "BD50" | "UHDBD" | "JPBD" | "USBD" => Some(ReleaseSource::BluRay),
        "WEBDL" | "WEB" | "AMZNWEB" | "WEBHD" | "WEBREMUX" => Some(ReleaseSource::WebDl),
        "WEBRIP" | "WEBCAP" => Some(ReleaseSource::WebRip),
        "HDTV" | "PDTV" | "SDTV" | "DSR" | "DSRIP" | "DTHRIP" | "TVRIP" | "HDTVRIP" | "SATRIP"
        | "DVBRIP" | "UHDTV" | "SATREMUX" => Some(ReleaseSource::Hdtv),
        "DVD" | "DVDRIP" | "DVD5" | "DVD9" | "DVDR" | "DVDISO" | "DVDREMUX" | "R2J" | "R2JP" => {
            Some(ReleaseSource::Dvd)
        }
        "CAM" | "CAMRIP" | "HDCAM" | "HQCAM" => Some(ReleaseSource::Cam),
        "TS" | "TELESYNC" | "HDTS" | "TSRIP" => Some(ReleaseSource::Telesync),
        "TC" | "TELECINE" | "HDTC" => Some(ReleaseSource::Telecine),
        "DVDSCR" | "SCR" | "SCREENER" | "BDSCR" => Some(ReleaseSource::DvdScr),
        "WORKPRINT" => Some(ReleaseSource::Workprint),
        "AHDTV" => Some(ReleaseSource::Hdtv),
        _ => None,
    }
}

/// Remux words, alone or fused with their source (`BDRemux`, `WEBRemux`,
/// `DVDRemux`, `SATRemux`, `Remuxed`). The source half is read by `source_word`.
pub(crate) fn remux_word(word: &str) -> bool {
    matches!(
        word,
        "REMUX" | "REMUXED" | "BDREMUX" | "WEBREMUX" | "DVDREMUX" | "SATREMUX"
    )
}

/// A source fused with a resolution (`BD1080P`, `WEBDL720P`).
pub(crate) fn source_with_resolution(word: &str) -> Option<ReleaseSource> {
    let head = word.strip_suffix('P').or_else(|| word.strip_suffix('I'))?;
    let head = head.trim_end_matches(|c: char| c.is_ascii_digit());
    (head.len() >= 2 && head.len() + 4 <= word.len())
        .then(|| source_word(head))
        .flatten()
}

/// English edition words starting at `k`: (edition label, words used).
pub(crate) fn edition_at(norms: &[&str], k: usize) -> Option<(&'static str, usize)> {
    let next = norms.get(k + 1).copied();
    let cut_or_edition = |w: Option<&str>| matches!(w, Some("CUT" | "EDITION" | "VERSION"));
    match norms[k] {
        // `Theatrical Feature`: the theatrical release of a series' film.
        "THEATRICAL" if next == Some("FEATURE") => Some(("Theatrical", 2)),
        "DIRECTORS" | "DIRECTOR" | "DIRECTORSCUT"
            if norms[k] == "DIRECTORSCUT" || cut_or_edition(next) =>
        {
            Some((
                "Director's Cut",
                if norms[k] == "DIRECTORSCUT" { 1 } else { 2 },
            ))
        }
        "EXTENDED" => Some(("Extended", 1 + usize::from(cut_or_edition(next)))),
        "UNRATED" => Some(("Unrated", 1)),
        "UNCENSORED" => Some(("Uncensored", 1)),
        "UNCUT" => Some(("Uncut", 1)),
        "THEATRICAL"
            if cut_or_edition(next) || next.is_none_or(|w| !w.chars().all(char::is_alphabetic)) =>
        {
            Some(("Theatrical", 1 + usize::from(cut_or_edition(next))))
        }
        "IMAX" => Some(("IMAX", 1)),
        "REMASTERED" | "REMASTER" => Some(("Remastered", 1)),
        "RESTORED" => Some(("Restored", 1)),
        "CRITERION" => Some(("Criterion", 1 + usize::from(cut_or_edition(next)))),
        "COLLECTORS" if cut_or_edition(next) => Some(("Collector's Edition", 2)),
        "SPECIAL" if cut_or_edition(next) => Some(("Special Edition", 2)),
        "DELUXE" if cut_or_edition(next) => Some(("Deluxe Edition", 2)),
        "ULTIMATE" if cut_or_edition(next) => Some(("Ultimate Cut", 2)),
        "ALTERNATE" | "ALTERNATIVE" if matches!(next, Some("CUT" | "ENDING" | "VERSION")) => {
            Some(("Alternate Cut", 2))
        }
        "ANNIVERSARY" if cut_or_edition(next) => Some(("Anniversary Edition", 2)),
        "OPEN" if next == Some("MATTE") => Some(("Open Matte", 2)),
        "OPENMATTE" => Some(("Open Matte", 1)),
        "FINAL" if next == Some("CUT") => Some(("Final Cut", 2)),
        "FAN" if next == Some("EDIT") => Some(("Fan Edit", 2)),
        "REDUX" => Some(("Redux", 1)),
        "DESPECIALIZED" => Some(("Despecialized", 1)),
        _ => None,
    }
}

/// Two edition labels that fold to the same edition keyword.
pub(crate) fn same_edition(a: &str, b: &str) -> bool {
    let key = |s: &str| {
        let l = s.to_ascii_lowercase();
        [
            "director",
            "extended",
            "unrated",
            "uncensored",
            "uncut",
            "theatrical",
            "imax",
            "remaster",
            "restor",
            "criterion",
            "collector",
            "special",
            "deluxe",
            "ultimate",
            "alternat",
            "anniversary",
            "matte",
            "final",
            "fan",
            "redux",
            "despeciali",
        ]
        .iter()
        .find(|k| l.contains(*k))
        .copied()
    };
    key(a).is_some() && key(a) == key(b)
}

/// A standalone version token `V2`..`V20`.
pub(crate) fn standalone_version(word: &str) -> Option<i32> {
    let digits = word.strip_prefix('V')?;
    if digits.is_empty() || digits.len() > 2 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let v: i32 = digits.parse().ok()?;
    (2..=20).contains(&v).then_some(v)
}
