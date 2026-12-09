//! Release-group word classes and credits (convention path only).
//!
//! * `от X` before the first `|` credits the release group in a Russian
//!   tracker name (`ot_credit`).
//! * `NoTag`, `NoGroup`, `NOGRP` in any case or separator say the release has
//!   no group (`is_no_group`).
//! * A tag, site, frame-rate, disc-format, network or content word, or a CJK
//!   banner or broadcast mark, is never a group (`not_group_class`).
//! * A leading `[Latin token]` that is none of those is the group when no other
//!   source names one (`lead_bracket_group`).

use crate::lattice_attrs::words::{
    CodeStrength, language_with_track_affix, language_word, source_word,
};
use crate::lex::{Token, normalize_token};

/// Why a group string is not a group.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum NotGroup {
    Site,
    Tag,
    CjkMark,
    CjkBanner,
}

/// `NoTag`, `NoGroup`, `NOGRP` (any case, any separator).
pub(crate) fn is_no_group(group: &str) -> bool {
    let folded: String = group
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_ascii_uppercase();
    matches!(folded.as_str(), "NOTAG" | "NOGROUP" | "NOGRP")
}

/// Language words of the naming conventions and fansub subtitle codes.
const CONVENTION_LANGUAGE_WORDS: &[&str] = &[
    "VF",
    "VFF",
    "VFQ",
    "VFI",
    "VF2",
    "VO",
    "VOST",
    "VOSTFR",
    "VOSTA",
    "VOSE",
    "VOSI",
    "SUBFRENCH",
    "TRUEFRENCH",
    "MULTI",
    "LATINO",
    "CASTELLANO",
    "ESPANOL",
    "DUBLADO",
    "LEGENDADO",
    "ITALIANO",
    "DEUTSCH",
    "FRANCAIS",
    "CHS",
    "CHT",
    "CN",
    "GB",
    "BIG5",
];
/// Track markers.
const MARKER_WORDS: &[&str] = &[
    "SUB",
    "SUBS",
    "SUBBED",
    "SUBTITLE",
    "SUBTITLES",
    "SUBTITLED",
    "SOFTSUB",
    "SOFTSUBS",
    "HARDSUB",
    "HARDSUBS",
    "HARDSUBBED",
    "FANSUB",
    "CC",
    "FORCED",
    "DUB",
    "DUBS",
    "DUBBED",
    "AUDIO",
    "DUAL",
    "DUALAUDIO",
    "MULTISUB",
    "MULTISUBS",
    "MULTIAUDIO",
];
/// Codec, audio and container words: tags at the end of a name; inside a
/// leading bracket they can be part of a group's name (`[Anime-FLAC]`).
const CODEC_WORDS: &[&str] = &[
    "X264", "X265", "H264", "H265", "HEVC", "AVC", "AV1", "XVID", "DIVX", "MPEG2", "VC1", "AAC",
    "AC3", "EAC3", "DD", "DDP", "DTS", "TRUEHD", "FLAC", "OPUS", "MP3", "ATMOS", "HDR", "HDR10",
    "DV", "DOVI", "HI10P", "MKV", "MP4", "AVI", "M4V",
];
/// Release-state, definition, disc and service tags.
const TAG_WORDS: &[&str] = &[
    "REMUX", "PROPER", "REPACK", "INTERNAL", "LIMITED", "COMPLETE", "WS", "DOKU", "READNFO", "HD",
    "SD", "FHD", "UHD", "ISO", "END", "FIN", "FINAL", "REPOST", "3D",
];
/// Words naming the content or its carrier.
const CONTENT_WORDS: &[&str] = &[
    "MOVIE", "FILM", "ANIME", "DRAMA", "OVA", "OAD", "ONA", "SP", "SPECIAL", "SPECIALS", "TV",
    "SERIES", "RAW", "RAWS", "CD", "SCANS",
];
/// Broadcast networks and streaming services.
const NETWORK_WORDS: &[&str] = &[
    "HBO",
    "SHOWTIME",
    "STARZ",
    "BBC",
    "ITV",
    "NETFLIX",
    "CRUNCHYROLL",
    "FUNIMATION",
    "HIDIVE",
    "NF",
    "AMZN",
    "DSNP",
    "HMAX",
    "ATVP",
    "HULU",
];
/// Top-level domains of release sites.
const SITE_DOMAINS: &[&str] = &[
    "to", "com", "org", "net", "io", "tv", "ru", "me", "cc", "info", "xyz", "club", "se", "nu",
    "biz", "co", "cx", "li", "eu", "in", "br", "uk", "ch", "fr", "de", "pt", "es", "it", "pl",
    "nl", "jp", "cn", "kr", "tw", "hk",
];
/// One-character Japanese broadcast marks (`[初]`, `[字]`, `[再]`) and script marks.
const CJK_MARKS: &[char] = &[
    '初', '字', '再', '終', '新', '解', '二', '多', 'デ', '手', '生', '映', '双', '吹', '简', '繁',
    '完',
];
/// CJK banner words: content, season-banner, dub and subtitle-format words.
const CJK_BANNER_WORDS: &[&str] = &[
    "映画",
    "アニメ",
    "ドラマ",
    "新番",
    "月番",
    "合集",
    "完结",
    "完結",
    "全集",
    "台配",
    "中配",
    "国语",
    "國語",
    "粤语",
    "粵語",
    "配音",
    "剧场版",
    "劇場版",
    "电影",
    "電影",
    "TV版",
    "简体",
    "繁体",
    "繁體",
    "简繁",
    "简日",
    "繁日",
    "内封",
    "內封",
    "内嵌",
    "內嵌",
    "外挂",
    "生肉",
    "无字",
    "無字",
    "中字",
    "双语",
    "雙語",
    "连载",
    "連載",
    "日剧",
    "日劇",
    "韩剧",
    "韓劇",
    "美剧",
    "美劇",
    "动画",
    "動畫",
    "纪录",
    "紀錄",
    "综艺",
    "綜藝",
    "新作",
    "年度",
    "季度",
    // Season banners (`2026春季日剧`) and drama kinds.
    "春季",
    "夏季",
    "秋季",
    "冬季",
    "晨间剧",
    "晨間劇",
    "日影",
    // Repost, self-encode and personal-post marks: who carried the file,
    // never who made it.
    "转载",
    "轉載",
    "搬运",
    "搬運",
    "代发",
    "代發",
    "自压",
    "自壓",
    "个人发布",
    "個人發布",
];
/// Endings that name a group whatever banner word comes before them.
const CJK_GROUP_ENDINGS: &[&str] = &[
    "字幕组",
    "字幕組",
    "字幕社",
    "组",
    "組",
    "社",
    "搬运",
    "搬運",
    "部",
    "家族",
];
const LATIN_GROUP_ENDINGS: &[&str] = &[
    "RAWS", "RAW", "STUDIO", "TEAM", "FANSUB", "FANSUBS", "SUB", "SUBS",
];

fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30ff | 0x3400..=0x9fff | 0xf900..=0xfaff | 0xff66..=0xff9d)
}

fn digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

/// A language word as a group part. Ambiguous codes (`IND`, `GEO`) never
/// count; a code counts only uppercase, a two-letter code only in a list.
fn language_part(raw: &str, norm: &str, listed: bool) -> bool {
    let Some(word) = language_word(norm) else {
        return false;
    };
    if word.ambiguous {
        return false;
    }
    match word.strength {
        CodeStrength::Name => true,
        CodeStrength::Code3 => !raw.chars().any(char::is_lowercase),
        CodeStrength::Code2 | CodeStrength::Convention => {
            listed && !raw.chars().any(char::is_lowercase)
        }
    }
}

/// One part of a group string is a tag word. `lead`: the part sits in the
/// leading bracket, where codec words can name a group.
fn tag_part(raw: &str, listed: bool, lead: bool) -> bool {
    let norm = normalize_token(raw);
    let n = norm.as_str();
    if n.is_empty() {
        return false;
    }
    if language_part(raw, n, listed)
        || CONVENTION_LANGUAGE_WORDS.contains(&n)
        || MARKER_WORDS.contains(&n)
        || TAG_WORDS.contains(&n)
        || CONTENT_WORDS.contains(&n)
        || NETWORK_WORDS.contains(&n)
        || (!lead && CODEC_WORDS.contains(&n))
    {
        return true;
    }
    // `BLU` alone is a group name (`-BLU`), never the Blu-ray source.
    if n != "BLU" && source_word(n).is_some() {
        return true;
    }
    if language_with_track_affix(n).is_some_and(|w| !w.ambiguous) {
        return true;
    }
    let number_then = |suffix: &str| n.strip_suffix(suffix).is_some_and(digits);
    // Resolution, frame rate, revision.
    if number_then("P") || number_then("I") || number_then("K") || number_then("FPS") {
        return true;
    }
    if n.split_once('X').is_some_and(|(w, h)| {
        (3..=4).contains(&w.len()) && (3..=4).contains(&h.len()) && digits(w) && digits(h)
    }) {
        return true;
    }
    if n.strip_prefix('V')
        .is_some_and(|v| digits(v) && v.len() <= 2)
    {
        return true;
    }
    if !lead {
        if number_then("BIT") || number_then("BITS") {
            return true;
        }
        if [
            "AAC", "DDP", "DD", "EAC3", "AC3", "DTS", "TRUEHD", "FLAC", "OPUS", "HDR",
        ]
        .iter()
        .any(|p| n.strip_prefix(p).is_some_and(digits))
        {
            return true;
        }
    }
    // An eight-digit hex checksum.
    if n.len() == 8
        && n.bytes().all(|b| b.is_ascii_hexdigit())
        && n.bytes().any(|b| b.is_ascii_digit())
    {
        return true;
    }
    // A source fused with a resolution (`BD1080P`).
    let head = n
        .strip_suffix('P')
        .or_else(|| n.strip_suffix('I'))
        .map(|h| h.trim_end_matches(|c: char| c.is_ascii_digit()));
    head.is_some_and(|h| h.len() >= 2 && h.len() + 4 <= n.len() && source_word(h).is_some())
}

/// A site name: `www.x`, `name.tld`, or a bare `org` / `com` / `net` / `www`.
pub(crate) fn is_site(text: &str) -> bool {
    let s = text.trim().trim_end_matches('/');
    let lower = s.to_ascii_lowercase();
    if lower.starts_with("www.") {
        return true;
    }
    if matches!(lower.as_str(), "org" | "com" | "net" | "www") {
        return true;
    }
    lower.rsplit_once('.').is_some_and(|(head, tld)| {
        head.chars()
            .last()
            .is_some_and(|c| c.is_ascii_alphanumeric())
            && SITE_DOMAINS.contains(&tld)
    })
}

/// `H.264`, `x265`, `HEVC`: the text is one codec word, whatever splits it.
pub(crate) fn codec_word_text(text: &str) -> bool {
    CODEC_WORDS.contains(&normalize_token(text.trim()).as_str())
}

/// The class that makes `group` not a group, or None. `lead`: the group came
/// from the leading bracket.
pub(crate) fn not_group_class(group: &str, lead: bool) -> Option<NotGroup> {
    let s = group.trim();
    if s.is_empty() {
        return None;
    }
    if is_site(s) {
        return Some(NotGroup::Site);
    }
    if s.chars().any(is_cjk) {
        let mut chars = s.chars();
        if let (Some(c), None) = (chars.next(), chars.next())
            && CJK_MARKS.contains(&c)
        {
            return Some(NotGroup::CjkMark);
        }
        let upper = s.to_uppercase();
        // A bare ending (`[搬運]`, `[组]`) names no one.
        let group_ending = CJK_GROUP_ENDINGS.iter().any(|e| s.ends_with(e) && s != *e)
            || LATIN_GROUP_ENDINGS.iter().any(|e| upper.ends_with(e));
        if !group_ending && CJK_BANNER_WORDS.iter().any(|w| s.contains(w)) {
            return Some(NotGroup::CjkBanner);
        }
        return None;
    }
    // `PT-BR`, `es-MX`: a language code with its region is a subtitle or
    // audio tag.
    if let Some((lang, region)) = s.split_once('-')
        && lang.len() == 2
        && region.len() == 2
        && lang
            .chars()
            .chain(region.chars())
            .all(|c| c.is_ascii_alphabetic())
        && region.chars().all(|c| c.is_ascii_uppercase())
        && language_word(&normalize_token(lang)).is_some()
    {
        return Some(NotGroup::Tag);
    }
    // `T#S`: a `#` inside a word is spelling no tag, source or language
    // word carries.
    let chars: Vec<char> = s.chars().collect();
    if chars
        .windows(3)
        .any(|w| w[1] == '#' && w[0].is_alphanumeric() && w[2].is_alphanumeric())
    {
        return None;
    }
    // `[H.264]`, `[x265]`: a string that is one codec word written in parts
    // names the codec, wherever it stands.
    if codec_word_text(s) {
        return Some(NotGroup::Tag);
    }
    let parts: Vec<&str> = s
        .split(|c: char| {
            c.is_whitespace() || matches!(c, '.' | '_' | '-' | '+' | '/' | ',' | '&' | '~' | ':')
        })
        .filter(|p| !p.is_empty())
        .collect();
    let listed = parts.len() > 1;
    (!parts.is_empty() && parts.iter().all(|p| tag_part(p, listed, lead))).then_some(NotGroup::Tag)
}

/// `… [PL].mkv`: an upper-case language code alone in a bracket is a
/// language tag, not a group.
pub(crate) fn bracketed_language_code(raw: &str, group: &str) -> bool {
    let s = group.trim();
    (2..=3).contains(&s.len())
        && s.chars().all(|c| c.is_ascii_uppercase())
        && language_word(&normalize_token(s)).is_some_and(|w| {
            !w.ambiguous && matches!(w.strength, CodeStrength::Code2 | CodeStrength::Code3)
        })
        && (raw.contains(&format!("[{s}]")) || raw.contains(&format!("({s})")))
}

/// A single broadcast network or streaming service word (`HBO`, `SHOWTiME`).
pub(crate) fn network_word(group: &str) -> bool {
    let s = group.trim();
    !s.is_empty()
        && s.chars().all(char::is_alphanumeric)
        && NETWORK_WORDS.contains(&normalize_token(s).as_str())
}

/// `… WEB-DL 1080p от Group | D | …`: the credit after the last `от` before
/// the first `|`, as written (`New-Team`, `DoMiNo & селезень`). A credit with a
/// bracket, parenthesis or slash (`[эфир от 26.11] (2022)`) or more than four
/// words is not one.
pub(crate) fn ot_credit(raw: &str) -> Option<String> {
    let head = raw.split('|').next()?;
    let mut at = None;
    let mut search = 0;
    while let Some(found) = head[search..].find("от") {
        let start = search + found;
        let end = start + "от".len();
        let before_space = head[..start]
            .chars()
            .last()
            .is_some_and(char::is_whitespace);
        let after_space = head[end..].chars().next().is_some_and(char::is_whitespace);
        if before_space && after_space {
            at = Some(end);
        }
        search = end;
    }
    let mut credit = head[at?..].trim();
    while let Some(rest) = credit
        .strip_prefix("от")
        .filter(|r| r.starts_with(char::is_whitespace))
    {
        credit = rest.trim_start();
    }
    let credit = credit.trim();
    if credit.is_empty()
        || credit.contains(['[', ']', '(', ')', '/'])
        || credit.split_whitespace().count() > 4
    {
        return None;
    }
    Some(credit.to_string())
}

/// `[Kakumei Subs] Title - 26 [1080p]`: a leading bracket of Latin text that
/// is not a tag, site, language or content word, and that the reading did not
/// take as the title, names the group as written. In `[Group x site.io]` the
/// group part stays.
///
/// `wide` (Stack H): a `【…】` bracket and CJK text count too; `Group x Group`
/// stays whole; a bracket the title reading swallowed still names the group
/// when it reads as a group credit (`group_like`).
pub(crate) fn lead_bracket_group(
    tokens: &[Token],
    raw: &str,
    title_tokens: &[usize],
    wide: bool,
) -> Option<String> {
    let trimmed = raw.trim_start();
    if title_bracket_then_episode(trimmed) {
        return None;
    }
    let (rest, close, full_width) = match trimmed.strip_prefix('[') {
        Some(rest) => (rest, ']', false),
        None if wide => (trimmed.strip_prefix('【')?, '】', true),
        None => return None,
    };
    let (inner, after) = rest.split_once(close)?;
    if after.trim().is_empty() {
        return None;
    }
    let inner = inner.trim();
    if inner.is_empty() || inner.chars().count() > 40 || inner.split_whitespace().count() > 4 {
        return None;
    }
    if !wide
        && (!inner
            .chars()
            .all(|c| c.is_ascii() || (c.is_alphabetic() && (c as u32) < 0x250))
            || !inner.chars().any(char::is_alphabetic))
    {
        return None;
    }
    if wide
        && (inner.contains(['[', ']', '【', '】'])
            || !inner.chars().any(|c| {
                c.is_alphabetic() || !(c.is_ascii() || c.is_numeric() || c.is_whitespace())
            }))
    {
        // A bracket of digits and punctuation (`[2022.01.31]`, `[251114]`) is a date.
        return None;
    }
    let mut group = inner;
    let joined: Vec<&str> = inner
        .split(" x ")
        .flat_map(|p| p.split(" X "))
        .map(str::trim)
        .collect();
    if joined.len() == 2 {
        let kept: Vec<&str> = joined.into_iter().filter(|p| !is_site(p)).collect();
        match kept.len() {
            1 => group = kept[0],
            2 if wide => {}
            _ => return None,
        }
    }
    // `[Group代发]`: posted for the group, which the bracket names.
    let posted_for = ["代发", "代發"]
        .iter()
        .find_map(|m| group.strip_suffix(m))
        .map(str::trim)
        .filter(|g| !g.is_empty() && !g.chars().any(is_cjk));
    if let Some(credited) = posted_for {
        group = credited;
    }
    if is_no_group(group) || not_group_class(group, true).is_some() {
        // `【2026春季日剧】[Group] …`, `[1080P][Group][…]`: a banner, mark or tag
        // bracket is skipped and the bracket right after it is asked.
        return next_lead_bracket_group(tokens, after, title_tokens, wide);
    }
    // The bracket that is the whole title (`【Title】第01话`) is not the group.
    let title_text: String = title_tokens
        .iter()
        .filter_map(|&i| tokens.get(i))
        .flat_map(|t| t.normalized.chars().filter(|c| c.is_alphanumeric()))
        .collect();
    let is_title = wide && !title_text.is_empty() && title_text == fold_group(inner);
    let first = tokens.first()?;
    let bracketed = first.group_id.is_some() && first.bracket_depth > 0;
    if !bracketed {
        // `【Group】★…`: the reading glued the full-width bracket to the text
        // after it, so only a bracket that reads as a credit names the group.
        return (wide && full_width && !is_title && group_like(inner, true))
            .then(|| group.to_string());
    }
    let id = first.group_id?;
    let lead_len = tokens.iter().take_while(|t| t.group_id == Some(id)).count();
    if title_tokens.iter().any(|&i| i < lead_len)
        && !(wide && !is_title && group_like(inner, full_width))
    {
        return None;
    }
    Some(group.to_string())
}

/// The leading bracket of `after` (the text after a skipped lead bracket),
/// read as `lead_bracket_group` reads the first one. Only a bracket that
/// follows the skipped one with nothing but spaces between counts.
fn next_lead_bracket_group(
    tokens: &[Token],
    after: &str,
    title_tokens: &[usize],
    wide: bool,
) -> Option<String> {
    let rest = after.trim_start();
    let inner = rest
        .strip_prefix('[')
        .or_else(|| rest.strip_prefix('【'))?
        .split([']', '】'])
        .next()?;
    let first_word = inner
        .split(|c: char| !c.is_alphanumeric())
        .find(|p| !p.is_empty())?;
    let first_word = normalize_token(first_word);
    let skipped = tokens
        .first()
        .and_then(|t| t.group_id.filter(|_| t.bracket_depth > 0));
    let start = tokens.iter().position(|t| {
        t.bracket_depth > 0
            && t.group_id.is_some()
            && t.group_id != skipped
            && t.normalized.starts_with(first_word.as_str())
    })?;
    // Nothing of the skipped bracket's text may sit between it and the next.
    if skipped.is_some() && tokens[..start].iter().any(|t| t.group_id != skipped) {
        return None;
    }
    let shifted: Vec<usize> = title_tokens
        .iter()
        .filter_map(|&i| i.checked_sub(start))
        .collect();
    lead_bracket_group(&tokens[start..], rest, &shifted, wide)
}

/// A leading bracket that reads as a group credit even where the title reading
/// took it: a `【CJK】` bracket, a CJK or Latin group ending (`字幕组`, `-RAW`,
/// `-subs`), a joined credit (` x `, ` + `, `,`, `&`), dotted initials
/// (`G.U.I.S.`) or a symbol no title word carries (`#`, `~`, `●`).
fn group_like(inner: &str, full_width: bool) -> bool {
    if full_width && inner.chars().any(is_cjk) {
        return true;
    }
    // Only the subtitle-group endings: `部` and `组` also end titles (`第三部`).
    if ["字幕组", "字幕組", "字幕社"]
        .iter()
        .any(|e| inner.ends_with(e))
    {
        return true;
    }
    let last = inner
        .rsplit(|c: char| c.is_whitespace() || matches!(c, '-' | '_' | '.'))
        .find(|p| !p.is_empty())
        .unwrap_or("")
        .to_uppercase();
    if LATIN_GROUP_ENDINGS.contains(&last.as_str()) {
        return true;
    }
    if [" x ", " X ", " + ", ","].iter().any(|j| inner.contains(j)) || inner.contains('&') {
        return true;
    }
    let dotted: Vec<&str> = inner
        .split(|c: char| c == '.' || c.is_whitespace())
        .filter(|p| !p.is_empty())
        .collect();
    if inner.contains('.')
        && dotted.len() >= 3
        && dotted.iter().filter(|p| p.chars().count() == 1).count() >= 3
    {
        return true;
    }
    inner.chars().any(|c| {
        !(c.is_alphanumeric()
            || c.is_whitespace()
            || matches!(c, '-' | '_' | '.' | '\'' | '!' | '?' | ':' | '(' | ')'))
    })
}

/// `【Title】 第01話.mp4`, `【Title (2019)】 第02回`: a lead bracket of CJK text
/// followed by nothing but a CJK episode marker, numbers and a file extension
/// holds the title; there is no other text to be one.
pub(crate) fn title_bracket_then_episode(raw: &str) -> bool {
    // The reading's input writes the full-width bracket as `[`.
    let trimmed = raw.trim_start();
    let Some((inner, after)) = trimmed
        .strip_prefix('【')
        .and_then(|r| r.split_once('】'))
        .or_else(|| trimmed.strip_prefix('[').and_then(|r| r.split_once(']')))
    else {
        return false;
    };
    // A CJK title, never a group credit (`Kettle字幕组`, `Kettle-Raws`).
    let upper = inner.to_uppercase();
    if !inner.chars().any(is_cjk)
        || CJK_GROUP_ENDINGS.iter().any(|e| inner.ends_with(e))
        || LATIN_GROUP_ENDINGS.iter().any(|e| upper.ends_with(e))
    {
        return false;
    }
    let after = strip_media_extension(after.trim());
    let mut marker = false;
    let mut chars = after.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '第' {
            let mut digits_seen = false;
            while chars.peek().is_some_and(|d| d.is_ascii_digit()) {
                chars.next();
                digits_seen = true;
            }
            if digits_seen
                && chars
                    .next_if(|u| matches!(u, '話' | '话' | '回' | '集'))
                    .is_some()
            {
                marker = true;
                continue;
            }
            return false;
        }
        if c.is_alphabetic() {
            return false;
        }
    }
    marker
}

/// File extensions a group pick can carry (`2B1C.m4v`).
const MEDIA_EXTENSIONS: &[&str] = &[
    "mkv", "mp4", "m4v", "avi", "wmv", "mov", "flv", "webm", "mpg", "mpeg", "srt", "ass", "nzb",
    "torrent", "rmvb",
];

pub(crate) fn strip_media_extension(s: &str) -> &str {
    match s.rsplit_once('.') {
        Some((head, ext))
            if !head.is_empty()
                && MEDIA_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()) =>
        {
            head
        }
        _ => s,
    }
}

/// A leading group's raw spelling where the reading changed a compatibility
/// form (`³`). The bracket text is used only when its letters and digits are
/// the reading's; a joint group's `&` stays read as `and` (`X and Y`).
pub(crate) fn lead_raw_spelling(raw: &str, rendered: &str) -> Option<String> {
    let trimmed = raw.trim_start();
    let (rest, close) = match trimmed.strip_prefix('[') {
        Some(rest) => (rest, ']'),
        None => (trimmed.strip_prefix('【')?, '】'),
    };
    let inner = rest.split_once(close)?.0.trim();
    if inner.is_empty() || inner == rendered {
        return None;
    }
    // `[7³ACG]`: a compatibility form (a superscript or full-width digit) the
    // reading folded is written as the bracket spells it, like `&`.
    let compatibility = |c: char| {
        use unicode_normalization::UnicodeNormalization;
        c.is_alphanumeric() && std::iter::once(c).nfkc().ne(std::iter::once(c))
    };
    if !inner.chars().any(compatibility) {
        return None;
    }
    (fold_group(inner) == fold_group(rendered)).then(|| {
        inner
            .replace('&', " and ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    })
}

/// Letters and digits of a group, `&` read as `and`, compatibility forms folded.
fn fold_group(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    s.replace('&', " and ")
        .nfkc()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_uppercase)
        .collect()
}

/// `by Synth|D`: a credit glued to the pipe ends at the pipe.
pub(crate) fn cut_at_pipe(group: &str) -> Option<String> {
    let head = group.split('|').next()?.trim();
    (!head.is_empty()).then(|| head.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_group_words_any_case_or_separator() {
        for g in [
            "NoTag", "NOTAG", "notag", "No-Tag", "NoGroup", "NOGRP", "No_Grp", "nogrp",
        ] {
            assert!(is_no_group(g), "{g}");
        }
        for g in ["NoTagz", "Tag", "GRP", "NoName"] {
            assert!(!is_no_group(g), "{g}");
        }
    }

    #[test]
    fn word_classes() {
        for g in [
            "1080p",
            "720p",
            "60FPS",
            "BDMV",
            "DVDISO",
            "DVD_ISO",
            "DVD-ISO",
            "CN Hardsubs",
            "NLsubs",
            "VF_1080p",
            "CHS",
            "CHS/CHT",
            "V2",
            "End",
            "Movie",
            "HBO",
            "DivX",
            "JPN-ENG",
            "Indonesian Sub",
            "BD+CD+Scans",
        ] {
            assert_eq!(not_group_class(g, false), Some(NotGroup::Tag), "{g}");
        }
        for g in ["EZTVx.to", "Vanime.tv", "www.example.net", "org"] {
            assert_eq!(not_group_class(g, false), Some(NotGroup::Site), "{g}");
        }
        assert_eq!(not_group_class("初", true), Some(NotGroup::CjkMark));
        assert_eq!(not_group_class("映画", true), Some(NotGroup::CjkBanner));
        assert_eq!(not_group_class("アニメ", true), Some(NotGroup::CjkBanner));
        for g in [
            "FS",
            "Ñ",
            "iND",
            "JA",
            "GeoSubs",
            "BLU",
            "Anime-FLAC",
            "Some字幕组",
            "Kakumei Subs",
            "Synth-Raws",
            "Q",
        ] {
            let lead = g == "Anime-FLAC";
            assert_eq!(not_group_class(g, lead), None, "{g}");
        }
        assert_eq!(not_group_class("Anime-FLAC", false), Some(NotGroup::Tag));
    }

    #[test]
    fn russian_credit() {
        assert_eq!(
            ot_credit("Пример (2021) WEB-DL 1080p от New-Team | Synth").as_deref(),
            Some("New-Team")
        );
        assert_eq!(
            ot_credit("Пример (2021) BDRip от Alpha & бета | D").as_deref(),
            Some("Alpha & бета")
        );
        assert_eq!(
            ot_credit("Пример (2021) WEBRip от от Files-х").as_deref(),
            Some("Files-х")
        );
        assert_eq!(ot_credit("Пример [эфир от 26.11] (2022) SATRip"), None);
        assert_eq!(ot_credit("От и до (1976) TVRip"), None);
        assert_eq!(ot_credit("Пример (2021) WEBRip | от Synth"), None);
    }
}

/// `Un.petit.pas.vers`, `Wren.Halloway.Tobin.Marsh`: three or more dot-joined
/// words, at least two of them two letters or longer. Initialisms
/// (`E.N.D`, `G.U.I.S.`) are names.
pub(crate) fn dotted_phrase(group: &str) -> bool {
    let parts: Vec<&str> = group.split('.').filter(|part| !part.is_empty()).collect();
    parts.len() >= 3
        && parts
            .iter()
            .filter(|part| part.chars().filter(|c| c.is_alphabetic()).count() >= 2)
            .count()
            >= 2
}

/// Where a known group usually sits in a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GroupPlace {
    Lead,
    AfterLastDash,
    Tail,
    /// A bracket after the trailing run (`... [x264][TAG]`): only a list
    /// entry that sits in such a bracket counts here.
    TailBracket,
    Inside,
}

/// One entry of the known-group list: how often its text is an ordinary word
/// rather than the group (`word_risk`, 0 = always the group) and where it
/// usually sits.
#[derive(Clone, Copy, Debug)]
pub(crate) struct KnownGroup {
    pub(crate) word_risk: f32,
    pub(crate) place: GroupPlace,
}

/// Risk given to an entry whose list does not measure it.
pub(crate) const UNMEASURED_WORD_RISK: f32 = 0.4;

pub(crate) type KnownGroups = std::collections::HashMap<String, KnownGroup>;

/// Fold a group text for comparison with the list: lower case, full-width
/// ASCII narrowed, surrounding space dropped.
pub(crate) fn fold_known_key(text: &str) -> String {
    text.trim()
        .chars()
        .map(|c| match c as u32 {
            0xFF01..=0xFF5E => char::from_u32(c as u32 - 0xFEE0).unwrap_or(c),
            0x3000 => ' ',
            _ => c,
        })
        .collect::<String>()
        .to_lowercase()
}

/// Known release groups: external data handed to the parser by its caller
/// (`set_known_release_groups`). None set means an empty list, and every pick
/// stays with the general rules.
pub(crate) fn known_groups() -> std::sync::Arc<KnownGroups> {
    crate::known_groups::current_known_groups()
}

/// Where a group can sit in a name, in the order a known group is looked for:
/// each hyphen-joined tail of the last word (`x264-A-B-C` gives `A-B-C`, `B-C`,
/// `C`), each bracket or parenthesis, then the last dotted word.
pub(crate) fn group_slots(raw: &str) -> Vec<(String, GroupPlace)> {
    let mut slots: Vec<(String, GroupPlace)> = Vec::new();
    let raw = raw.trim();
    let mut body = strip_media_extension(raw).trim_end();
    // Trailing bracket and parenthesis runs are slots of their own.
    loop {
        let Some(close) = body.chars().last() else {
            break;
        };
        let open = match close {
            ']' => '[',
            ')' => '(',
            '】' => '【',
            _ => break,
        };
        let Some(start) = body.rfind(open) else { break };
        body = body[..start].trim_end();
    }
    let tail_from = body.len();
    // `… H.264 | Alt! Alt-senpai`: after a ` | ` the words are an alternate
    // title, so a hyphen in its last word does not set off a group.
    let alt_title_tail = body.contains(" | ");
    if let Some(last) = body
        .rsplit(char::is_whitespace)
        .next()
        .filter(|_| !alt_title_tail)
    {
        for (i, c) in last.char_indices() {
            if c == '-' && i + 1 < last.len() {
                slots.push((last[i + 1..].to_string(), GroupPlace::AfterLastDash));
            }
        }
    }
    let mut depth_open: Option<(usize, char)> = None;
    for (i, c) in raw.char_indices() {
        match (c, depth_open) {
            ('[' | '(' | '【', None) => depth_open = Some((i + c.len_utf8(), c)),
            (']' | ')' | '】', Some((start, open)))
                if matches!((open, c), ('[', ']') | ('(', ')') | ('【', '】')) =>
            {
                let place = if start == open.len_utf8() {
                    GroupPlace::Lead
                } else if start > tail_from {
                    GroupPlace::TailBracket
                } else {
                    GroupPlace::Inside
                };
                slots.push((raw[start..i].trim().to_string(), place));
                depth_open = None;
            }
            _ => {}
        }
    }
    if !body.contains(char::is_whitespace)
        && let Some((_, last)) = body.rsplit_once('.')
    {
        slots.push((last.to_string(), GroupPlace::Tail));
    }
    slots.retain(|(s, _)| !s.is_empty());
    slots
}

/// How strongly a list entry says a slot is the group: its text is rarely an
/// ordinary word, and it sits where that group usually sits.
fn known_group_evidence(entry: &KnownGroup, at: GroupPlace) -> f32 {
    let place_fits = entry.place == GroupPlace::Inside
        || entry.place == at
        || (entry.place == GroupPlace::Tail && at == GroupPlace::TailBracket)
        || (entry.place == GroupPlace::Tail && at == GroupPlace::AfterLastDash)
        || (entry.place == GroupPlace::AfterLastDash && at == GroupPlace::Tail);
    (1.0 - entry.word_risk) * if place_fits { 1.0 } else { 0.6 }
}

/// Evidence the general rules' own pick carries when the list does not know it.
const GENERAL_PICK_EVIDENCE: f32 = 0.5;

/// A known group as scored evidence beside the general rules' pick. Each slot
/// whose text is on the list scores `1 - word_risk`, less when it is not where
/// that group usually sits; text inside the title never counts. The general
/// pick keeps its own list score when it is listed, else a fixed middle score,
/// and the best slot replaces it only when it scores higher. A listed text
/// that is usually an ordinary word therefore loses to the general reading.
pub(crate) fn pick_known_group(
    raw: &str,
    current: Option<&str>,
    title: &str,
    known: &KnownGroups,
) -> Option<String> {
    if known.is_empty() {
        return None;
    }
    let slots = group_slots(raw);
    let current_score = current
        .map(fold_known_key)
        .and_then(|g| {
            known.get(&g).map(|e| {
                slots
                    .iter()
                    .filter(|(s, _)| fold_known_key(s) == g)
                    .map(|(_, at)| known_group_evidence(e, *at))
                    .fold(known_group_evidence(e, GroupPlace::Inside) * 0.6, f32::max)
                    .max(GENERAL_PICK_EVIDENCE)
            })
        })
        .unwrap_or(GENERAL_PICK_EVIDENCE);
    let title = fold_group(title);
    let mut best: Option<(f32, String)> = None;
    for (slot, at) in slots {
        let Some(entry) = known.get(&fold_known_key(&slot)) else {
            continue;
        };
        // `[RiP] Title - 01`: a whole opening bracket holding a group the
        // list places there is that group. The list's word risk counts the
        // text anywhere in a name, so it does not apply in the group's own
        // opening bracket, and neither does a source or network reading
        // (nor a title that took the bracket in for want of a group, unless
        // the bracket is the whole title).
        let own_lead = at == GroupPlace::Lead && entry.place == GroupPlace::Lead;
        let folded = fold_group(&slot);
        if !folded.is_empty() && title.contains(&folded) && (!own_lead || title == folded) {
            continue;
        }
        // A slot the name reads as something else (a number, a tag, a
        // source, a site or a network) has a better reading than a group.
        if slot.chars().all(|c| c.is_ascii_digit())
            || (!own_lead
                && (not_group_class(&slot, at == GroupPlace::Lead).is_some()
                    || (network_word(&slot) && at != GroupPlace::AfterLastDash)))
        {
            continue;
        }
        let score = if own_lead {
            1.0
        } else {
            known_group_evidence(entry, at)
        };
        if best.as_ref().is_none_or(|(b, _)| score > *b) {
            best = Some((score, slot));
        }
    }
    best.filter(|(score, slot)| {
        *score > current_score && current.is_none_or(|c| fold_known_key(c) != fold_known_key(slot))
    })
    .map(|(_, slot)| slot)
}

/// `理性か情熱か～銅ＶＳ壺～`, `銅野プラザ (Douno Plaza)`,
/// `#5「最終話」WOWOW`: Japanese notes around a title, not a group. The text
/// of a wave-dash pair is a subtitle, a Latin parenthesis right after CJK text
/// is its reading, and corner quotes mark an episode title.
pub(crate) fn cjk_note_group(raw: &str, group: &str) -> bool {
    if group.contains(['「', '」']) {
        return true;
    }
    use unicode_normalization::UnicodeNormalization;
    let fold = |t: &str| t.trim().nfkc().collect::<String>().to_lowercase();
    let key = fold(group);
    if key.is_empty() {
        return false;
    }
    let wave = |c: char| matches!(c, '～' | '〜');
    let pieces: Vec<&str> = raw.split(wave).collect();
    if pieces.len() >= 3
        && pieces[1..pieces.len() - 1]
            .iter()
            .step_by(2)
            .any(|p| fold(p) == key)
    {
        return true;
    }
    raw.match_indices('(').any(|(at, _)| {
        let after = &raw[at + 1..];
        let Some(close) = after.find(')') else {
            return false;
        };
        let inner = &after[..close];
        inner
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic())
            && fold(inner) == key
            && raw[..at].trim_end().chars().last().is_some_and(is_cjk)
    })
}

/// A bracket's text that credits a CJK subtitle group (`Kettle字幕社`,
/// `铜&壶字幕组`): a group ending with a name before it.
pub(crate) fn cjk_group_credit(text: &str) -> bool {
    let t = text.trim();
    ["字幕组", "字幕組", "字幕社"]
        .iter()
        .any(|e| t.ends_with(e) && t.len() > e.len())
}
