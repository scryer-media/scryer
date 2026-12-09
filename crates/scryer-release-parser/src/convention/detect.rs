//! Convention detector: a compiled port of the corpus detector's decision.
//!
//! English is the default; a name leaves English only when one convention
//! scores at least `THRESH` from script and marker evidence. Marker words are
//! compiled `match` tables; whole-name markers are small hand-written
//! matchers. Title and group names are never consulted.

use super::{Convention, Detection};
use Convention as C;

const THRESH: f32 = 2.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Strong,
    Tag,
    Code,
    TitleWord,
}

// ---------------------------------------------------------------- scripts

fn in_ranges(c: char, ranges: &[(u32, u32)]) -> bool {
    let c = c as u32;
    ranges.iter().any(|(a, b)| (*a..=*b).contains(&c))
}
fn is_cyr(c: char) -> bool {
    in_ranges(c, &[(0x400, 0x4FF)])
}
pub(crate) fn is_kana(c: char) -> bool {
    in_ranges(c, &[(0x3040, 0x30FF), (0x31F0, 0x31FF), (0xFF66, 0xFF9F)])
}
pub(crate) fn is_han(c: char) -> bool {
    in_ranges(c, &[(0x4E00, 0x9FFF), (0x3400, 0x4DBF), (0xF900, 0xFAFF)])
}
fn is_hangul(c: char) -> bool {
    in_ranges(c, &[(0xAC00, 0xD7AF), (0x1100, 0x11FF), (0x3130, 0x318F)])
}
fn is_vi(c: char) -> bool {
    let l = c.to_lowercase().next().unwrap_or(c);
    "ắằẳẵặđơớờởỡợưứừửữựảẩẫậẻẽẹềểễệỉịỏỗộổọủụỳỷỹỵ".contains(l)
}

fn is_split(c: char) -> bool {
    c.is_whitespace()
        || "._-[](){}/\\,+|【】「」『』〔〕（）〈〉《》&!~:;#=*'\"、，。＋～☆★♪・".contains(c)
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

// ---------------------------------------------------------------- token classes

fn all_digits(s: &str, min: usize, max: usize) -> bool {
    let n = s.chars().count();
    n >= min && n <= max && s.chars().all(|c| c.is_ascii_digit())
}

fn is_year(s: &str) -> bool {
    all_digits(s, 4, 4) && {
        let v: u32 = s.parse().unwrap_or(0);
        (1920..=2039).contains(&v)
    }
}

/// `S\d{1,2}`, then `E\d{1,4}` (lowercase input).
fn season_episode_prefix(l: &str) -> Option<(usize, bool)> {
    let b = l.as_bytes();
    if b.first() != Some(&b's') {
        return None;
    }
    let d = b[1..].iter().take_while(|c| c.is_ascii_digit()).count();
    if !(1..=2).contains(&d) {
        return None;
    }
    let mut p = 1 + d;
    let mut has_e = false;
    if b.get(p) == Some(&b'e') {
        // `E\d{1,4}` then anything (a longer number still matches its first four digits).
        let e = b[p + 1..]
            .iter()
            .take(4)
            .take_while(|c| c.is_ascii_digit())
            .count();
        if (1..=4).contains(&e) {
            has_e = true;
            p += 1 + e;
        }
    }
    Some((p, has_e))
}

fn is_anchor(t: &str) -> bool {
    let l = t.to_lowercase();
    if is_year(&l) {
        return true;
    }
    if let Some((p, has_e)) = season_episode_prefix(&l) {
        if has_e {
            return true; // S\d{1,2}E\d{1,4}.*
        }
        // S\d{1,2}(E\d{1,4})*: exact
        if p == l.len() {
            return true;
        }
    }
    if let Some((a, b)) = l.split_once('x')
        && all_digits(a, 1, 2)
        && all_digits(b, 1, 3)
    {
        return true;
    }
    if let Some(rest) = l.strip_prefix('e')
        && all_digits(rest, 2, 4)
    {
        return true;
    }
    if let Some(head) = l.strip_suffix('p').or_else(|| l.strip_suffix('i'))
        && all_digits(head, 3, 4)
    {
        return true;
    }
    matches!(
        l.as_str(),
        "2k" | "4k"
            | "8k"
            | "uhd"
            | "bluray"
            | "blu"
            | "bdrip"
            | "brrip"
            | "bd"
            | "bdremux"
            | "remux"
            | "web"
            | "webrip"
            | "webdl"
            | "hdtv"
            | "hdrip"
            | "dvdrip"
            | "dvd"
            | "dvdr"
            | "dvd5"
            | "dvd9"
            | "tvrip"
            | "satrip"
            | "x264"
            | "x265"
            | "h264"
            | "h265"
            | "hevc"
            | "avc"
            | "xvid"
            | "divx"
            | "dl"
            | "ac3"
            | "aac"
            | "dts"
            | "complete"
            | "internal"
            | "proper"
            | "repack"
            | "multi"
            | "dubbed"
            | "subbed"
            | "hdlight"
            | "ts"
            | "cam"
            | "tc"
            | "r5"
            | "vhsrip"
            | "webhd"
            | "hd"
            | "ld"
            | "ac3d"
            | "ml"
    )
}

fn is_tech_extra(l: &str) -> bool {
    if matches!(
        l,
        "sub"
            | "subs"
            | "subbed"
            | "dub"
            | "dubs"
            | "dubbed"
            | "dual"
            | "audio"
            | "doku"
            | "internal"
            | "real"
            | "retail"
            | "readnfo"
            | "dd"
            | "ddp"
            | "eac3"
            | "flac"
            | "opus"
            | "mp3"
            | "mp4"
            | "mkv"
            | "avi"
            | "hdr"
            | "dv"
            | "10bit"
            | "8bit"
            | "uncut"
            | "extended"
            | "ws"
            | "fs"
            | "limited"
            | "festival"
            | "multisub"
            | "multisubs"
            | "hardsub"
            | "forced"
            | "version"
            | "line"
            | "nf"
            | "amzn"
            | "dsnp"
            | "hmax"
            | "atvp"
            | "cr"
            | "repack"
            | "proper"
            | "rerip"
            | "dts"
            | "truehd"
            | "atmos"
            | "hevc"
            | "1080"
            | "720"
            | "480"
            | "2160"
            | "fin"
            | "end"
            | "batch"
            | "ova"
            | "movie"
            | "special"
            | "bd"
            | "bdrip"
            | "webdl"
    ) {
        return true;
    }
    // ddp?\d\.?\d?  (no dot survives the split)
    let dd = l.strip_prefix("ddp").or_else(|| l.strip_prefix("dd"));
    if let Some(rest) = dd
        && all_digits(rest, 1, 2)
    {
        return true;
    }
    // aac\d?\.?\d?
    if let Some(rest) = l.strip_prefix("aac")
        && all_digits(rest, 1, 2)
    {
        return true;
    }
    // v\d
    if let Some(rest) = l.strip_prefix('v')
        && all_digits(rest, 1, 1)
    {
        return true;
    }
    false
}

fn is_crc8(t: &str) -> bool {
    t.len() == 8 && t.chars().all(|c| c.is_ascii_hexdigit())
}

fn is_tech(t: &str) -> bool {
    is_anchor(t) || is_tech_extra(&t.to_lowercase()) || is_crc8(t)
}

fn is_lang(t: &str) -> bool {
    matches!(
        t.to_lowercase().as_str(),
        "english"
            | "eng"
            | "en"
            | "french"
            | "german"
            | "italian"
            | "spanish"
            | "latino"
            | "japanese"
            | "jpn"
            | "jap"
            | "korean"
            | "chinese"
            | "mandarin"
            | "cantonese"
            | "russian"
            | "rus"
            | "ukr"
            | "polish"
            | "dutch"
            | "flemish"
            | "swedish"
            | "danish"
            | "norwegian"
            | "finnish"
            | "nordic"
            | "czech"
            | "slovak"
            | "hungarian"
            | "greek"
            | "turkish"
            | "arabic"
            | "hebrew"
            | "hindi"
            | "tamil"
            | "telugu"
            | "malayalam"
            | "kannada"
            | "thai"
            | "vietnamese"
            | "indonesian"
            | "malay"
            | "portuguese"
            | "ptbr"
            | "castellano"
            | "ita"
            | "ger"
            | "fre"
            | "fra"
            | "spa"
            | "esp"
            | "por"
            | "kor"
            | "chi"
            | "ara"
            | "heb"
            | "hin"
            | "tur"
            | "pol"
            | "swe"
            | "dan"
            | "nor"
            | "fin"
            | "hun"
            | "cze"
            | "cz"
            | "sk"
            | "nl"
            | "pl"
            | "de"
            | "fr"
            | "es"
            | "it"
            | "ru"
            | "ua"
            | "vostfr"
            | "truefrench"
            | "vff"
            | "vfq"
            | "subfrench"
            | "multi"
            | "dl"
            | "ml"
            | "dublado"
            | "legendado"
    )
}

fn is_companion(l: &str) -> bool {
    matches!(
        l,
        "dl" | "ml"
            | "ws"
            | "fs"
            | "dub"
            | "dubs"
            | "dubbed"
            | "sub"
            | "subs"
            | "subbed"
            | "doku"
            | "audio"
            | "ac3"
            | "ac3d"
            | "dts"
            | "dd"
            | "forced"
            | "version"
    )
}

fn is_event_next(l: &str) -> bool {
    matches!(
        l,
        "grand"
            | "gp"
            | "open"
            | "league"
            | "masters"
            | "cup"
            | "championship"
            | "championships"
            | "rally"
            | "motogp"
            | "prix"
            | "superbike"
            | "riviera"
    )
}

fn istitle(t: &str) -> bool {
    let mut cased = false;
    let mut prev_cased = false;
    for c in t.chars() {
        if c.is_uppercase() {
            if prev_cased {
                return false;
            }
            prev_cased = true;
            cased = true;
        } else if c.is_lowercase() {
            if !prev_cased {
                return false;
            }
            prev_cased = true;
            cased = true;
        } else {
            prev_cased = false;
        }
    }
    cased
}

/// First matching marker rule for a token: (convention, weight, kind).
fn token_rule(t: &str) -> Option<(Convention, f32, Kind)> {
    use Kind::*;
    let l = t.to_lowercase();
    let r = |c, w, k| Some((c, w, k));
    match l.as_str() {
        "truefrench" | "vff" | "vfq" | "vfi" | "vf2" | "vostfr" | "subfrench" | "vost" | "vf"
        | "vfstfr" | "frenchsub" => return r(C::Fr, 3.0, Strong),
        "hdlight" | "4klight" | "mhd" | "qc" => return r(C::Fr, 1.5, Strong),
        "saison" | "épisode" | "épisodes" | "episode" | "episodes" | "intégrale" | "integrale" =>
        {
            return r(C::Fr, 1.0, TitleWord);
        }
        "french" | "français" | "francais" => return r(C::Fr, 3.0, Tag),
        _ => {}
    }
    if matches!(t, "FR" | "FRE" | "FRA") {
        return r(C::Fr, 2.0, Code);
    }
    match l.as_str() {
        "staffel" | "folge" | "folgen" | "deutsch" | "swissgerman" | "ac3d" | "ac3md" | "dtsd"
        | "germandubbed" | "germandl" | "germanac3" | "germandts" | "germanml" => {
            return r(C::De, 3.0, Strong);
        }
        "german" => return r(C::De, 3.0, Tag),
        _ => {}
    }
    if matches!(t, "GER" | "DE" | "DEU") {
        return r(C::De, 2.0, Code);
    }
    match l.as_str() {
        "der" | "die" | "das" | "und" | "nicht" | "mit" | "ein" | "eine" | "vom" | "zum"
        | "zur" | "auf" | "ist" | "im" | "fuer" | "für" | "fur" | "ueber" | "über" | "uber"
        | "wie" | "wenn" | "schön" | "schon" | "schöne" | "schone" | "noch" | "doch" | "kein" => {
            return r(C::De, 0.6, TitleWord);
        }
        "stagione" | "ita" | "italian" | "subita" => return r(C::It, 3.0, Tag),
        "episodio" => return r(C::It, 0.0, TitleWord),
        "il" | "della" | "delle" | "degli" | "gli" | "nel" | "dei" | "anche" | "questo"
        | "vita" | "amore" => {
            return r(C::It, 0.5, TitleWord);
        }
        "castellano" | "español" | "espanol" | "spanish" | "vose" | "cap" | "capitulo"
        | "capítulo" => {
            return r(C::Es, 3.0, Tag);
        }
        _ => {}
    }
    if matches!(t, "ESP" | "SPA" | "ES") {
        return r(C::Es, 2.0, Code);
    }
    match l.as_str() {
        "temporada" | "completa" | "subtitulado" | "latinoamericano" | "dual" => {
            return r(C::Es, 0.0, TitleWord);
        }
        "latino" | "lat" | "latam" | "es419" | "esplat" | "spala" | "espanollatino"
        | "españollatino" => {
            return r(C::EsLatam, 3.0, Tag);
        }
        "dublado" | "legendado" | "dualáudio" => return r(C::PtBr, 3.0, Strong),
        "nacional" | "ptbr" | "brazilian" | "português" | "portugues" | "áudio" | "episódio" => {
            return r(C::PtBr, 3.0, Tag);
        }
        _ => {}
    }
    if matches!(t, "PT" | "POR") {
        return r(C::PtBr, 1.5, Code);
    }
    match l.as_str() {
        "el" | "los" | "las" | "una" | "del" | "para" | "por" | "y" | "en" => {
            return r(C::Es, 0.4, TitleWord);
        }
        "do" | "da" | "dos" | "das" | "um" | "uma" | "não" | "nao" => {
            return r(C::PtBr, 0.4, TitleWord);
        }
        "türkçe" | "turkce" | "türkce" | "turkçe" | "bölüm" | "bolum" | "bölum" | "bolüm"
        | "blm" | "bol" | "dublaj" | "altyazı" | "altyazi" | "sezon" | "sezonu" | "turkish" => {
            return r(C::Tr, 3.0, Tag);
        }
        _ => {}
    }
    if matches!(t, "TR" | "TUR") {
        return r(C::Tr, 2.0, Code);
    }
    if matches!(
        l.as_str(),
        "lektor"
            | "pldub"
            | "dubpl"
            | "napisy"
            | "plsub"
            | "odcinek"
            | "polish"
            | "pllek"
            | "lekpl"
            | "polski"
    ) {
        return r(C::Pl, 3.0, Tag);
    }
    if matches!(t, "PL" | "POL") {
        return r(C::Pl, 2.0, Code);
    }
    if matches!(
        l.as_str(),
        "nlsub"
            | "nlsubs"
            | "seizoen"
            | "aflevering"
            | "afl"
            | "flemish"
            | "vlaams"
            | "dutch"
            | "nederlands"
    ) {
        return r(C::Nl, 3.0, Tag);
    }
    if matches!(t, "NL" | "NLD") {
        return r(C::Nl, 2.0, Code);
    }
    if matches!(
        l.as_str(),
        "nordic"
            | "swesub"
            | "swesubs"
            | "dksub"
            | "dksubs"
            | "nosub"
            | "nosubs"
            | "norsub"
            | "norsubs"
            | "finsub"
            | "finsubs"
            | "swedish"
            | "danish"
            | "norwegian"
            | "finnish"
            | "svensk"
            | "dansk"
            | "norsk"
            | "suomi"
            | "svenska"
            | "icelandic"
    ) {
        return r(C::Nordic, 3.0, Tag);
    }
    if matches!(
        t,
        "SWE" | "DAN" | "NOR" | "FIN" | "DK" | "SE" | "NO" | "FI" | "ISL"
    ) {
        return r(C::Nordic, 1.5, Code);
    }
    if matches!(
        l.as_str(),
        "czech"
            | "slovak"
            | "titulky"
            | "dabing"
            | "cesky"
            | "český"
            | "česky"
            | "ceský"
            | "slovenský"
            | "slovensky"
    ) {
        return r(C::CsSk, 3.0, Tag);
    }
    if matches!(t, "CZ" | "CZE" | "SK" | "SVK" | "CES") {
        return r(C::CsSk, 2.0, Code);
    }
    if matches!(
        l.as_str(),
        "hungarian" | "magyar" | "feliratos" | "szinkron"
    ) {
        return r(C::Hu, 3.0, Tag);
    }
    if matches!(t, "HUN" | "HU") {
        return r(C::Hu, 2.0, Code);
    }
    match l.as_str() {
        "greek" | "greeksub" | "greeksubs" => return r(C::El, 3.0, Tag),
        "mvo" | "dvo" | "avo" | "lostfilm" | "newstudio" | "hdrezka" | "anilibria" | "kubik"
        | "jaskier" | "baibako" | "coldfilm" | "alexfilm" | "ideafilm" | "novafilm" | "rudub"
        | "russub" => {
            return r(C::RuTracker, 3.0, Strong);
        }
        "russian" | "rus" => return r(C::RuTracker, 3.0, Tag),
        _ => {}
    }
    if t == "RU" {
        return r(C::RuTracker, 2.0, Code);
    }
    let digit_x_ukr = l
        .strip_suffix("xukr")
        .is_some_and(|d| d.chars().count() == 1 && d.chars().all(|c| c.is_ascii_digit()));
    if matches!(l.as_str(), "ukr" | "ukrainian" | "ua" | "ukrsub") || digit_x_ukr {
        return r(C::Uk, 3.0, Tag);
    }
    match l.as_str() {
        "hindi" | "tamil" | "telugu" | "malayalam" | "kannada" | "bengali" | "marathi"
        | "punjabi" | "gujarati" | "bangla" | "hqline" | "hindisub" => {
            return r(C::Indic, 2.0, Tag);
        }
        "esub" | "esubs" | "msub" | "msubs" => return r(C::Indic, 0.5, Tag),
        _ => {}
    }
    if matches!(t, "HIN" | "TAM" | "TEL" | "MAL" | "KAN") {
        return r(C::Indic, 1.5, Code);
    }
    match l.as_str() {
        "arabic" | "arabsub" | "arsub" => return r(C::Ar, 3.0, Tag),
        "hebsub" | "hebsubs" | "hebrew" => return r(C::He, 3.0, Tag),
        "thai" | "thaisub" => return r(C::Th, 3.0, Tag),
        "vietsub" | "vietsubs" | "thuyetminh" => return r(C::Vi, 3.0, Strong),
        "thuyet" | "vietnamese" => return r(C::Vi, 3.0, Tag),
        "indo" | "indonesia" | "indonesian" | "subindo" | "malay" | "bahasa" => {
            return r(C::Id, 3.0, Tag);
        }
        "korean" | "korsub" | "korsubs" => return r(C::Ko, 2.5, Tag),
        "japanese" | "jap" | "jpn" => return r(C::JaRaw, 0.0, Tag),
        _ => {}
    }
    if matches!(t, "RAW" | "RAWS" | "Raws" | "raws") {
        return r(C::JaRaw, 3.0, Strong);
    }
    if let Some(head) = l.strip_suffix("raws")
        && head.chars().count() >= 2
        && head.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return r(C::JaRaw, 2.5, Strong);
    }
    if matches!(
        l.as_str(),
        "chs" | "cht" | "big5" | "mandarin" | "cantonese" | "chinese"
    ) {
        return r(C::ZhFansub, 2.5, Tag);
    }
    None
}

// ---------------------------------------------------------------- whole-name markers

#[derive(Clone, Copy)]
enum E {
    /// One of these literals.
    Lit(&'static [&'static str]),
    /// One of these literals, or nothing.
    Opt(&'static [&'static str]),
    /// min..=max characters from a set (usize::MAX: unbounded).
    Set(&'static str, usize, usize),
    /// min..=max whitespace characters.
    Ws(usize, usize),
    /// min..=max ASCII digits.
    Dig(usize, usize),
    /// `(-\d+)?`
    OptDashDigits,
    /// Any characters but `]`, as many as needed.
    NotClose,
    /// `\b` after a word character.
    WordEnd,
    /// `(?![a-z])`
    NotAlphaNext,
    /// `(\s|$|\|)`
    WsEndPipe,
    /// `$`
    End,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Start {
    Any,
    Caret,
    WordB,
    NotAlpha,
    NotAlnum,
}

fn starts_with_at(s: &[char], pos: usize, lit: &str) -> Option<usize> {
    let mut p = pos;
    for c in lit.chars() {
        if s.get(p) != Some(&c) {
            return None;
        }
        p += 1;
    }
    Some(p)
}

fn m(s: &[char], pos: usize, pat: &[E]) -> bool {
    let Some((first, rest)) = pat.split_first() else {
        return true;
    };
    let count_from = |pos: usize, max: usize, ok: &dyn Fn(char) -> bool| {
        s[pos.min(s.len())..]
            .iter()
            .take(max)
            .take_while(|c| ok(**c))
            .count()
    };
    match *first {
        E::Lit(alts) => alts
            .iter()
            .any(|a| starts_with_at(s, pos, a).is_some_and(|p| m(s, p, rest))),
        E::Opt(alts) => {
            alts.iter()
                .any(|a| starts_with_at(s, pos, a).is_some_and(|p| m(s, p, rest)))
                || m(s, pos, rest)
        }
        E::Set(set, min, max) => {
            let n = count_from(pos, max, &|c| set.contains(c));
            (min..=n).rev().any(|k| m(s, pos + k, rest))
        }
        E::Ws(min, max) => {
            let n = count_from(pos, max, &char::is_whitespace);
            (min..=n).rev().any(|k| m(s, pos + k, rest))
        }
        E::Dig(min, max) => {
            let n = count_from(pos, max, &|c| c.is_ascii_digit());
            (min..=n).rev().any(|k| m(s, pos + k, rest))
        }
        E::OptDashDigits => {
            (s.get(pos) == Some(&'-') && {
                let n = count_from(pos + 1, usize::MAX, &|c| c.is_ascii_digit());
                (1..=n).rev().any(|k| m(s, pos + 1 + k, rest))
            }) || m(s, pos, rest)
        }
        E::NotClose => {
            let n = count_from(pos, usize::MAX, &|c| c != ']');
            (0..=n).rev().any(|k| m(s, pos + k, rest))
        }
        E::WordEnd => s.get(pos).is_none_or(|c| !is_word(*c)) && m(s, pos, rest),
        E::NotAlphaNext => s.get(pos).is_none_or(|c| !c.is_ascii_alphabetic()) && m(s, pos, rest),
        E::WsEndPipe => {
            s.get(pos).is_none_or(|c| c.is_whitespace() || *c == '|') && m(s, pos, rest)
        }
        E::End => pos == s.len() && m(s, pos, rest),
    }
}

fn search(s: &[char], start: Start, pat: &[E]) -> bool {
    (0..=s.len()).any(|pos| {
        let prev = pos.checked_sub(1).map(|p| s[p]);
        let ok = match start {
            Start::Any => true,
            Start::Caret => pos == 0,
            Start::WordB => prev.is_none_or(|c| !is_word(c)),
            Start::NotAlpha => prev.is_none_or(|c| !c.is_ascii_alphabetic()),
            Start::NotAlnum => prev.is_none_or(|c| !c.is_ascii_alphanumeric()),
        };
        ok && (start != Start::Caret || pos == 0) && m(s, pos, pat)
    })
}

const SEPS: &str = " ._-";
const INF: usize = usize::MAX;

struct NameRule {
    convention: Convention,
    weight: f32,
    case_sensitive: bool,
    patterns: &'static [(Start, &'static [E])],
}

const NAME_RULES: &[NameRule] = &[
    NameRule {
        convention: C::Es,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[(
            Start::WordB,
            &[
                E::Lit(&["sub"]),
                E::Opt(&["s", "titulado", "títulos", "titulos"]),
                E::Set(SEPS, 0, INF),
                E::Lit(&["español", "espanol", "esp"]),
                E::WordEnd,
            ],
        )],
    },
    NameRule {
        convention: C::EsLatam,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[(
            Start::WordB,
            &[
                E::Lit(&["español", "espanol", "spanish"]),
                E::Set(SEPS, 0, INF),
                E::Lit(&["latino"]),
                E::WordEnd,
            ],
        )],
    },
    NameRule {
        convention: C::It,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[(
            Start::NotAlpha,
            &[
                E::Opt(&["hard", "soft"]),
                E::Lit(&["sub"]),
                E::Opt(&["s"]),
                E::Opt(&["bed"]),
                E::Set(SEPS, 0, INF),
                E::Opt(&["("]),
                E::Lit(&["ita"]),
                E::Opt(&[")"]),
                E::NotAlphaNext,
            ],
        )],
    },
    NameRule {
        convention: C::Fr,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[(
            Start::NotAlpha,
            &[
                E::Opt(&["hard", "soft"]),
                E::Lit(&["sub"]),
                E::Opt(&["s"]),
                E::Opt(&["bed"]),
                E::Set(SEPS, 0, INF),
                E::Opt(&["("]),
                E::Lit(&["french", "fre", "fra", "fr"]),
                E::Opt(&[")"]),
                E::NotAlphaNext,
            ],
        )],
    },
    NameRule {
        convention: C::Tr,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[(
            Start::NotAlnum,
            &[
                E::Dig(1, 4),
                E::Set(SEPS, 0, INF),
                E::Lit(&["blm", "bölüm", "bolum", "bölum", "bolüm"]),
                E::NotAlphaNext,
            ],
        )],
    },
    NameRule {
        convention: C::EsLatam,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[(
            Start::WordB,
            &[
                E::Lit(&["sub"]),
                E::Opt(&["s"]),
                E::Set(SEPS, 0, INF),
                E::Lit(&["latino"]),
                E::WordEnd,
            ],
        )],
    },
    NameRule {
        convention: C::Id,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[(
            Start::WordB,
            &[
                E::Lit(&["sub"]),
                E::Set(SEPS, 0, INF),
                E::Lit(&["indo"]),
                E::WordEnd,
            ],
        )],
    },
    NameRule {
        convention: C::De,
        weight: 2.0,
        case_sensitive: false,
        patterns: &[(
            Start::WordB,
            &[
                E::Lit(&["german"]),
                E::Set(SEPS, 1, 1),
                E::Lit(&[
                    "dl", "ml", "dubbed", "ac3", "dts", "720p", "1080p", "2160p", "web", "bluray",
                ]),
                E::WordEnd,
            ],
        )],
    },
    NameRule {
        convention: C::Fr,
        weight: 2.0,
        case_sensitive: false,
        patterns: &[(
            Start::WordB,
            &[
                E::Lit(&["multi", "dual"]),
                E::Set(SEPS, 1, 1),
                E::Lit(&["vff", "vf2", "vfq", "truefrench", "french"]),
                E::WordEnd,
            ],
        )],
    },
    NameRule {
        convention: C::RuTracker,
        weight: 3.0,
        case_sensitive: true,
        patterns: &[(
            Start::Any,
            &[
                E::Lit(&["|"]),
                E::Ws(0, INF),
                E::Lit(&[
                    "Pro", "P1", "P2", "P", "D", "L1", "L2", "L", "A", "ПМ", "П", "Д", "Л", "А",
                ]),
                E::WsEndPipe,
            ],
        )],
    },
    NameRule {
        convention: C::RuTracker,
        weight: 0.5,
        case_sensitive: false,
        patterns: &[(
            Start::WordB,
            &[
                E::Dig(1, INF),
                E::OptDashDigits,
                E::Ws(0, INF),
                E::Lit(&["из", "of"]),
                E::Ws(0, INF),
                E::Dig(1, INF),
                E::Lit(&["]"]),
            ],
        )],
    },
    NameRule {
        convention: C::RuTracker,
        weight: 2.0,
        case_sensitive: true,
        patterns: &[(Start::WordB, &[E::Lit(&["от"]), E::Ws(1, 1)])],
    },
    NameRule {
        convention: C::RuTracker,
        weight: 2.0,
        case_sensitive: true,
        patterns: &[(
            Start::Any,
            &[E::Lit(&["[TV-", "[ТВ-"]), E::Dig(1, 1), E::Lit(&["]"])],
        )],
    },
    NameRule {
        convention: C::Ko,
        weight: 2.5,
        case_sensitive: false,
        patterns: &[(
            Start::WordB,
            &[
                E::Lit(&["e"]),
                E::Dig(2, 4),
                E::Lit(&["."]),
                E::Lit(&["1", "2"]),
                E::Dig(1, 1),
                E::Lit(&[
                    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12",
                ]),
                E::Lit(&["0", "1", "2", "3"]),
                E::Dig(1, 1),
                E::WordEnd,
            ],
        )],
    },
    NameRule {
        convention: C::Ko,
        weight: 1.0,
        case_sensitive: false,
        patterns: &[(
            Start::Any,
            &[
                E::Lit(&["-"]),
                E::Lit(&["next", "f1rst", "sodihd", "with", "rumble"]),
                E::End,
            ],
        )],
    },
    NameRule {
        convention: C::ZhFansub,
        weight: 3.0,
        case_sensitive: true,
        patterns: &[(
            Start::Any,
            &[
                E::Lit(&["[GB", "[BIG5", "[CHS", "[CHT"]),
                E::Opt(&["_JP"]),
                E::Lit(&["]"]),
            ],
        )],
    },
    NameRule {
        convention: C::PtBr,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[(
            Start::Any,
            &[
                E::Lit(&["["]),
                E::Lit(&["pt-br", "ptbr", "dublado", "legendado"]),
                E::Lit(&["]"]),
            ],
        )],
    },
    NameRule {
        convention: C::PtBr,
        weight: 2.0,
        case_sensitive: false,
        patterns: &[(
            Start::WordB,
            &[
                E::Dig(1, 2),
                E::Lit(&[".a"]),
                E::Ws(0, INF),
                E::Lit(&["temporada"]),
                E::WordEnd,
            ],
        )],
    },
    NameRule {
        convention: C::Id,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[(
            Start::Any,
            &[
                E::Lit(&["["]),
                E::Lit(&["indonesian", "indo"]),
                E::Opt(&[
                    "subs", "sub", " subs", " sub", ".subs", ".sub", "_subs", "_sub", "-subs",
                    "-sub",
                ]),
                E::Lit(&["]"]),
            ],
        )],
    },
    NameRule {
        convention: C::Indic,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[
            (
                Start::Any,
                &[
                    E::Lit(&["[hindi"]),
                    E::Opt(&[
                        " dubbed", " dub", ".dubbed", ".dub", "_dubbed", "_dub", "-dubbed", "-dub",
                    ]),
                    E::Lit(&["]"]),
                ],
            ),
            (
                Start::WordB,
                &[
                    E::Lit(&["hindi", "tamil", "telugu"]),
                    E::Set(SEPS, 1, 1),
                    E::Lit(&["dub"]),
                    E::Opt(&["bed"]),
                    E::WordEnd,
                ],
            ),
        ],
    },
    NameRule {
        convention: C::EsLatam,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[(
            Start::WordB,
            &[
                E::Lit(&["doblaje"]),
                E::Set(SEPS, 0, INF),
                E::Lit(&["latino"]),
                E::WordEnd,
            ],
        )],
    },
    NameRule {
        convention: C::EsLatam,
        weight: 4.0,
        case_sensitive: false,
        patterns: &[(
            Start::WordB,
            &[
                E::Lit(&["latin"]),
                E::Set(SEPS, 0, INF),
                E::Lit(&["spanish"]),
                E::WordEnd,
            ],
        )],
    },
    NameRule {
        convention: C::JaRaw,
        weight: 3.0,
        case_sensitive: false,
        patterns: &[(
            Start::Any,
            &[
                E::Lit(&["[", "("]),
                E::Lit(&["raw"]),
                E::Opt(&["s"]),
                E::Lit(&["]", ")"]),
            ],
        )],
    },
    NameRule {
        convention: C::JaRaw,
        weight: 2.5,
        case_sensitive: false,
        patterns: &[(
            Start::Caret,
            &[E::Lit(&["["]), E::NotClose, E::Lit(&["caps]"])],
        )],
    },
];

/// Count of non-overlapping Chinese fansub markers, leftmost first (capped at 3).
fn zh_marker_count(s: &[char]) -> usize {
    const WORDS: &[&str] = &[
        "字幕组",
        "字幕組",
        "字幕社",
        "字幕",
        "简",
        "繁",
        "簡",
        "中字",
        "国语",
        "國語",
        "粤语",
        "粵語",
        "国漫",
        "內封",
        "内封",
        "内嵌",
        "內嵌",
        "外挂",
        "外掛",
        "生肉",
        "熟肉",
        "合集",
        "全集",
    ];
    const HAN_NUM: &str = "一二三四五六七八九十";
    let mut count = 0;
    let mut p = 0;
    while p < s.len() && count < 3 {
        let mut matched = None;
        for w in WORDS {
            if let Some(end) = starts_with_at(s, p, w) {
                matched = Some(end);
                break;
            }
        }
        if matched.is_none() && s[p] == '第' {
            // 第\s*\d+\s*[集话話季期]
            let mut q = p + 1;
            while q < s.len() && s[q].is_whitespace() {
                q += 1;
            }
            // Python's `\d` also takes full-width digits.
            let d = s[q..]
                .iter()
                .take_while(|c| c.is_ascii_digit() || ('０'..='９').contains(*c))
                .count();
            if d > 0 {
                let mut r = q + d;
                while r < s.len() && s[r].is_whitespace() {
                    r += 1;
                }
                if s.get(r).is_some_and(|c| "集话話季期".contains(*c)) {
                    matched = Some(r + 1);
                }
            }
            // 第[一二三四五六七八九十]+[季期集话話]
            if matched.is_none() {
                let h = s[p + 1..]
                    .iter()
                    .take_while(|c| HAN_NUM.contains(**c))
                    .count();
                if h > 0 && s.get(p + 1 + h).is_some_and(|c| "季期集话話".contains(*c)) {
                    matched = Some(p + 2 + h);
                }
            }
        }
        if matched.is_none() {
            for w in ["招募", "新番", "港台", "台版", "BIG5", "GB_JP", "巴哈"] {
                if let Some(end) = starts_with_at(s, p, w) {
                    matched = Some(end);
                    break;
                }
            }
        }
        if matched.is_none() {
            for w in ["Baha", "CHT"] {
                if let Some(end) = starts_with_at(s, p, w)
                    && s.get(end).is_none_or(|c| !is_word(*c))
                {
                    matched = Some(end);
                    break;
                }
            }
        }
        match matched {
            Some(end) => {
                count += 1;
                p = end;
            }
            None => p += 1,
        }
    }
    count
}

fn layout_of(name: &str) -> &'static str {
    let has_cyr = name.chars().any(is_cyr);
    if has_cyr && name.contains(" / ") {
        return "tracker_slash";
    }
    if name.chars().any(|c| is_han(c) || is_kana(c)) && (name.contains('[') || name.contains('【'))
    {
        return "cjk_bracket";
    }
    if bracket_fansub_shape(name) {
        return "bracket_fansub";
    }
    if !name.contains(' ') && !name.contains('[') && !name.contains(']') && name.contains('.') {
        return "scene_dot";
    }
    "p2p_space"
}

fn bracket_fansub_shape(name: &str) -> bool {
    // ^\s*\[[^\]]{1,40}\]\s*.+
    let t = name.trim_start();
    let Some(rest) = t.strip_prefix('[') else {
        return false;
    };
    let Some(close) = rest.find(']') else {
        return false;
    };
    let inner = rest[..close].chars().count();
    if !(1..=40).contains(&inner) || rest[close + 1..].trim_start().is_empty() {
        return false;
    }
    let s: Vec<char> = name.chars().collect();
    // \s-\s\d{1,4}(?:v\d)?(?:\s|$|\[|\()
    let abs_ep = (0..s.len()).any(|p| {
        p + 3 < s.len() + 1
            && s[p].is_whitespace()
            && s.get(p + 1) == Some(&'-')
            && s.get(p + 2).is_some_and(|c| c.is_whitespace())
            && {
                let d = s[(p + 3).min(s.len())..]
                    .iter()
                    .take(4)
                    .take_while(|c| c.is_ascii_digit())
                    .count();
                (1..=d).any(|k| {
                    let mut q = p + 3 + k;
                    let tail_ok = |q: usize| {
                        s.get(q)
                            .is_none_or(|c| c.is_whitespace() || *c == '[' || *c == '(')
                    };
                    if tail_ok(q) {
                        return true;
                    }
                    if s.get(q) == Some(&'v') && s.get(q + 1).is_some_and(|c| c.is_ascii_digit()) {
                        q += 2;
                        return tail_ok(q);
                    }
                    false
                })
            }
    });
    // \[[0-9A-Fa-f]{8}\]
    let crc = (0..s.len()).any(|p| {
        s[p] == '['
            && s.get(p + 9) == Some(&']')
            && s[p + 1..p + 9].iter().all(|c| c.is_ascii_hexdigit())
    });
    // [\[(](?:\d{3,4}p|\d{3,4}x\d{3,4}|BD|WEB|BDRip)  (case-insensitive)
    let lower: Vec<char> = name.to_lowercase().chars().collect();
    let tech = (0..lower.len()).any(|p| {
        (lower[p] == '[' || lower[p] == '(') && {
            let q = p + 1;
            let d = lower[q..].iter().take_while(|c| c.is_ascii_digit()).count();
            let digits = (3..=4).contains(&d)
                && (lower.get(q + d) == Some(&'p')
                    || (lower.get(q + d) == Some(&'x') && {
                        let d2 = lower[q + d + 1..]
                            .iter()
                            .take_while(|c| c.is_ascii_digit())
                            .count();
                        d2 >= 3
                    }));
            let digits = digits
                || (d > 4 && {
                    // \d{3,4}p can also match the tail of a longer run only from the bracket, so no
                    false
                });
            digits
                || ["bd", "web"]
                    .iter()
                    .any(|w| starts_with_at(&lower, q, w).is_some())
        }
    });
    abs_ep || crc || tech
}

/// Detect the naming convention of a raw release name.
pub fn detect(name: &str) -> Detection {
    let mut scores: Vec<(Convention, f32)> = Vec::new();
    let add = |scores: &mut Vec<(Convention, f32)>, c: Convention, w: f32| {
        if w <= 0.0 {
            return;
        }
        match scores.iter_mut().find(|(k, _)| *k == c) {
            Some(entry) => entry.1 += w,
            None => scores.push((c, w)),
        }
    };
    let chars: Vec<char> = name.chars().collect();

    // ---- scripts
    let n_cyr = chars.iter().filter(|c| is_cyr(**c)).count();
    let mut n_kana = chars.iter().filter(|c| is_kana(**c)).count();
    // A leading [Group] / 【Group】 with kana only inside it does not make the name Japanese.
    let trimmed = name.trim_start();
    let lead_end = if trimmed.starts_with('[') || trimmed.starts_with('【') {
        trimmed
            .char_indices()
            .skip(1)
            .find(|(_, c)| *c == ']' || *c == '】')
            .map(|(i, c)| name.len() - trimmed.len() + i + c.len_utf8())
    } else {
        None
    };
    if n_kana > 0
        && let Some(end) = lead_end
        && !name[end..].chars().any(is_kana)
        && name[end..].chars().any(is_han)
    {
        n_kana = 0;
    }
    let n_han = chars.iter().filter(|c| is_han(**c)).count();
    if n_cyr >= 2 {
        let uk_only = chars.iter().any(|c| "іїєґІЇЄҐ".contains(*c));
        let ru_only = chars.iter().any(|c| "ыэъёЫЭЪЁ".contains(*c));
        if uk_only && !ru_only {
            add(&mut scores, C::Uk, 4.0);
        } else {
            add(&mut scores, C::RuTracker, 5.0);
        }
    }
    if chars.iter().any(|c| is_hangul(*c)) {
        add(&mut scores, C::Ko, 5.0);
    }
    if chars
        .iter()
        .filter(|c| in_ranges(**c, &[(0x370, 0x3FF)]))
        .count()
        >= 2
    {
        add(&mut scores, C::El, 5.0);
    }
    if chars
        .iter()
        .any(|c| in_ranges(*c, &[(0x600, 0x6FF), (0x750, 0x77F)]))
    {
        add(&mut scores, C::Ar, 5.0);
    }
    if chars.iter().any(|c| in_ranges(*c, &[(0x590, 0x5FF)])) {
        add(&mut scores, C::He, 5.0);
    }
    if chars.iter().any(|c| in_ranges(*c, &[(0xE00, 0xE7F)])) {
        add(&mut scores, C::Th, 5.0);
    }
    if chars.iter().any(|c| in_ranges(*c, &[(0x900, 0xDFF)])) {
        add(&mut scores, C::Indic, 5.0);
    }
    if chars.iter().filter(|c| is_vi(**c)).count() >= 2 {
        add(&mut scores, C::Vi, 3.0);
    }
    let zh = zh_marker_count(&chars);
    if zh > 0 {
        add(&mut scores, C::ZhFansub, 3.0 + zh.min(2) as f32);
    }
    if n_kana >= 1 && name.contains('【') && zh == 0 {
        add(&mut scores, C::JaRaw, 1.0);
    }
    if n_kana >= 1 {
        add(&mut scores, C::JaRaw, if zh == 0 { 4.0 } else { 1.5 });
    }
    if n_han >= 1 && n_kana == 0 && zh == 0 {
        add(&mut scores, C::ZhFansub, 3.0);
    } else if n_han >= 1 && n_kana == 0 {
        add(&mut scores, C::ZhFansub, 1.0);
    }

    // ---- tokens
    let toks: Vec<&str> = name.split(is_split).filter(|t| !t.is_empty()).collect();
    let anchor = (1..toks.len())
        .find(|&i| is_anchor(toks[i]))
        .unwrap_or(toks.len());
    let layout = layout_of(name);
    let ep_anchor = anchor < toks.len() && {
        let l = toks[anchor].to_lowercase();
        season_episode_prefix(&l).is_some_and(|(_, e)| e)
            || l.strip_prefix('e').is_some_and(|r| {
                let d = r.chars().take_while(|c| c.is_ascii_digit()).count();
                (2..=4).contains(&d)
            })
            || l.split_once('x').is_some_and(|(a, b)| {
                all_digits(a, 1, 2) && {
                    let d = b.chars().take_while(|c| c.is_ascii_digit()).count();
                    d >= 1
                }
            })
    };
    // (convention, token index, weight, token, kind)
    let mut hits: Vec<(Convention, f32, String, Kind)> = Vec::new();
    // A raw has no subtitles: a `raws` word in a name that also carries a
    // subtitle marker (`[Group-raws] ... [MultiSub]`) does not mark the raw convention.
    let subtitled = toks.iter().any(|t| {
        matches!(
            t.to_lowercase().as_str(),
            "multisub"
                | "multisubs"
                | "multi-sub"
                | "sub"
                | "subs"
                | "subbed"
                | "esub"
                | "esubs"
                | "engsub"
                | "softsub"
                | "softsubs"
                | "hardsub"
                | "hardsubs"
                | "subtitle"
                | "subtitles"
        )
    });
    for (i, t) in toks.iter().enumerate() {
        let lower = t.to_lowercase();
        let Some((d, w, kind)) = token_rule(t) else {
            continue;
        };
        if subtitled && d == C::JaRaw && (lower == "raws" || lower.ends_with("raws")) {
            continue;
        }
        let next = toks.get(i + 1);
        let prev = i.checked_sub(1).map(|p| toks[p]);
        if matches!(kind, Kind::Tag | Kind::Code)
            && next.is_some_and(|n| is_event_next(&n.to_lowercase()))
        {
            continue;
        }
        let nxt_ok = next.is_none_or(|n| is_tech(n) || is_lang(n));
        let prv_ok = prev.is_some_and(|p| is_tech(p) || is_lang(p));
        match kind {
            Kind::Strong => hits.push((d, w, lower, kind)),
            Kind::TitleWord => {
                if w > 0.0 && (i < anchor || d == C::Fr) {
                    hits.push((d, w, lower, kind));
                }
            }
            Kind::Tag => {
                let styled = t.chars().filter(|c| c.is_uppercase()).count() >= 2 && !istitle(t);
                let year_next = next.is_some_and(|n| is_year(n));
                if i == 0 {
                } else if ep_anchor
                    && i >= anchor + 2
                    && istitle(t)
                    && t.chars().count() > 3
                    && lower != "german"
                    && prev.is_some_and(|p| {
                        !p.is_empty()
                            && p.chars().all(char::is_alphabetic)
                            && !is_tech(p)
                            && !is_lang(p)
                    })
                    && layout == "scene_dot"
                    && !next.is_some_and(|n| is_companion(&n.to_lowercase()) || is_lang(n))
                {
                    hits.push((d, w.min(0.5), lower, kind));
                } else if year_next
                    && layout == "scene_dot"
                    && i < anchor + 1
                    && t.chars().count() > 3
                {
                    hits.push((d, w, lower, kind));
                } else if nxt_ok && (i >= anchor || prv_ok || styled) {
                    hits.push((d, w, lower, kind));
                } else if nxt_ok {
                    hits.push((d, w.min(1.5), lower, kind));
                } else if prv_ok && i >= anchor {
                    hits.push((d, w.min(1.0), lower, kind));
                } else if styled {
                    hits.push((d, w.min(0.5), lower, kind));
                }
            }
            Kind::Code => {
                if prev.is_some_and(|p| matches!(p.to_lowercase().as_str(), "vs" | "v")) {
                    continue;
                }
                if i >= anchor && i > 0 && (nxt_ok || prv_ok) {
                    hits.push((d, w, lower, kind));
                }
            }
        }
    }
    // Three or more languages named by tags or codes are a track list, not the name's convention.
    let mut tag_langs: Vec<Convention> = Vec::new();
    for (d, _, _, k) in &hits {
        if matches!(k, Kind::Tag | Kind::Code) && !tag_langs.contains(d) {
            tag_langs.push(*d);
        }
    }
    let multilist = tag_langs.len() >= 3;
    // Per convention, each distinct token counts once (first occurrence), in convention order of first hit.
    let mut order: Vec<Convention> = Vec::new();
    for (d, ..) in &hits {
        if !order.contains(d) {
            order.push(*d);
        }
    }
    for d in order {
        let mut seen: Vec<&str> = Vec::new();
        for (hd, w, t, k) in &hits {
            if *hd != d || seen.contains(&t.as_str()) {
                continue;
            }
            seen.push(t);
            let w = if multilist && matches!(k, Kind::Tag | Kind::Code) {
                w * 0.3
            } else {
                *w
            };
            add(&mut scores, d, w);
        }
    }
    let lower: Vec<char> = name
        .chars()
        .map(|c| c.to_lowercase().next().unwrap_or(c))
        .collect();
    for rule in NAME_RULES {
        let s = if rule.case_sensitive { &chars } else { &lower };
        if rule
            .patterns
            .iter()
            .any(|(start, pat)| search(s, *start, pat))
        {
            add(&mut scores, rule.convention, rule.weight);
        }
    }
    // Temporada: Spanish or Portuguese, resolved by the other Iberian evidence.
    if search(&lower, Start::WordB, &[E::Lit(&["temporada"]), E::WordEnd]) {
        let get = |c: Convention| {
            scores
                .iter()
                .find(|(k, _)| *k == c)
                .map_or(0.0, |(_, s)| *s)
        };
        let (pt, es, latam) = (get(C::PtBr), get(C::Es), get(C::EsLatam));
        if pt > es && pt > 0.0 {
            add(&mut scores, C::PtBr, 2.0);
        } else if latam > 0.0 {
            add(&mut scores, C::EsLatam, 2.0);
        } else {
            add(&mut scores, C::Es, 2.0);
        }
    }
    // `MULTi` with that casing on a scene name is the French scene's multi-audio tag.
    let max = scores.iter().map(|(_, s)| *s).fold(0.0f32, f32::max);
    if layout == "scene_dot" && max < 2.0 && multi_scene_casing(name) {
        add(&mut scores, C::Fr, 2.0);
    }

    scores.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.name().cmp(b.0.name())));
    let (top, top_s) = scores
        .first()
        .copied()
        .map_or((None, 0.0), |(c, s)| (Some(c), s));
    let second = scores.get(1).copied();
    match top {
        Some(top) if top_s >= THRESH => Detection {
            primary: top,
            secondary: second.filter(|(_, s)| *s >= THRESH),
        },
        _ => Detection {
            primary: match layout {
                "bracket_fansub" => C::AnimeFansub,
                "scene_dot" => C::EnScene,
                _ => C::EnP2p,
            },
            secondary: None,
        },
    }
}

fn multi_scene_casing(name: &str) -> bool {
    let b = name.as_bytes();
    name.match_indices("MULTi").any(|(i, _)| {
        let before = i == 0 || matches!(b[i - 1], b'.' | b'_' | b'-');
        let after = b.get(i + 5).is_none_or(|c| matches!(c, b'.' | b'_' | b'-'));
        before && after
    })
}
