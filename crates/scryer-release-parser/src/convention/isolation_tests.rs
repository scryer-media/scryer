//! Isolation of the convention rule sets: a name of the English convention
//! decodes identically whatever the other conventions' rule sets hold. Synthetic names only.

use super::{Branch, detect::detect};
use crate::{ContextFacetHint, ContextTitle, ReleaseParseContext, analyze_release_for_target};

fn blind() -> ReleaseParseContext {
    ReleaseParseContext {
        facet_hint: ContextFacetHint::Unknown,
        title: ContextTitle {
            name: String::new(),
        },
        aliases: Vec::new(),
        known_years: Vec::new(),
        imdb_ids: Vec::new(),
        episodes: Vec::new(),
    }
}

/// English-convention names, several carrying words that a foreign rule set
/// would read (a season word, a two-letter code, `x` between digits, a
/// bracketed number, a lone `GB`, `JP` or `RU`).
const ENGLISH: &[&str] = &[
    "Copper.Orchard.S01E02.1080p.WEB.h264-KETTLE",
    "Copper.Orchard.S01.1080p.BluRay.x264-KETTLE",
    "Copper.Orchard.2019.2160p.UHD.BluRay.REMUX.HDR.HEVC.Atmos-KETTLE",
    "Copper Orchard (2019) 1080p WEB-DL DD5.1 H.264",
    "Copper.Orchard.1x05.720p.HDTV.x264-KETTLE",
    "Copper.Orchard.2024.05.12.1080p.WEB.h264-KETTLE",
    "The.Saison.Hotel.S02E03.1080p.WEB.h264-KETTLE",
    "Copper.Orchard.S01E02.Sezon.Street.1080p.WEB.h264-KETTLE",
    "Copper Orchard S03E04 1080p WEB ENG SUBS",
    "Copper.Orchard.S01E02.MULTI.1080p.WEB.h264-KETTLE",
    "Copper.Orchard.S01E02.GB.1080p.WEB.h264-KETTLE",
    "Copper.Orchard.S01E02.JP.1080p.WEB.h264-KETTLE",
    "Copper.Orchard.RU.2019.1080p.WEB.h264-KETTLE",
    "[Kettle] Copper Orchard - 07 [1080p][ABCD1234]",
    "[Kettle] Copper Orchard - 01-12 [1080p] [Batch]",
    "[Kettle][Copper Orchard][07][1080p]",
    "[Kettle] Copper Orchard S2 - 13 (1080p) [Multiple Subtitle]",
    "Copper Orchard [2019] 1080p",
    "Copper Orchard Season 2 Complete 720p WEB x264",
];

#[test]
fn english_names_select_the_english_branch() {
    for name in ENGLISH {
        let d = detect(name);
        assert_eq!(d.primary.branch(), Branch::English, "{name}: {d:?}");
        assert!(d.secondary.is_none(), "{name}: {d:?}");
    }
}

/// Latin season, part and cour phrases stay with the general readers under the
/// CJK branch: numbering and title decode exactly as on the general path. The shared
/// part/cour and season-dash fixes apply to every branch alike, so they are off
/// here (`season_fix_tests` covers them).
#[test]
fn cjk_branch_keeps_latin_season_and_cour_readings() {
    let names = [
        "[Kettle] 铜色果园 2nd Season - 07 [1080p][简繁内封]",
        "[Kettle] 铜色果园 S2 - 07 [1080p][CHT]",
        "[Kettle] 铜色果园 Season 2 Part 2 - 03 [1080p][简体]",
        "[Kettle] 铜色果园 Copper Orchard Cour 2 - 14 [1080p][繁体]",
        "[Kettle] Copper Orchard Part 2 - 13 [1080p][CHS]",
        "[Kettle] 铜色果园 Final Season Part 2 - 03 [1080p][简体]",
        "[Kettle] 铜色果园 3rd Season [01-12][1080p][简繁内封]",
        "【Kettle】铜色果园 第二季 / Copper Orchard 2nd Season - 05 [1080p][繁体]",
        "[Kettle][铜色果园 第三季/Copper Orchard 3rd Season][01-13TV全集][1080P][简繁外挂]",
    ];
    for name in names {
        assert_eq!(detect(name).primary.branch(), Branch::CjkFansub, "{name}");
    }
    // A season marker glued after a closing CJK mark is read on the
    // convention path, where the general path leaves the name without numbering.
    let name = "[Kettle] Copper Orchard【铜色果园】3rd Season [BDRip 1080p][CHS]";
    let conv = analyze_release_for_target(name, &blind());
    let season = conv
        .best_candidate()
        .and_then(|c| c.projected.episode.as_ref())
        .and_then(|episode| episode.season);
    assert_eq!(season, Some(3), "{name}");
}

/// Under the Russian branch a Latin ordinal season right before the numbering
/// bracket stays out of the title, as the general ordinal-season reader keeps it.
#[test]
fn russian_branch_keeps_ordinal_season_out_of_the_title() {
    let name =
        "Медный сад / Copper Orchard 2nd Season [02x01-04 из 23] (2023) WEB-DLRip 1080p | L2";
    assert_eq!(detect(name).primary.branch(), Branch::RussianTracker);
    let conv = analyze_release_for_target(name, &blind());
    // The Latin title is the primary; the Cyrillic one a variant.
    let title = |a: &crate::ReleaseParseAnalysis| {
        a.best_candidate()
            .map(|c| c.projected.normalized_title.clone())
    };
    assert_eq!(title(&conv).as_deref(), Some("COPPER ORCHARD"));
    let ep = conv
        .best_candidate()
        .and_then(|c| c.projected.episode.clone())
        .expect("episode");
    assert_eq!(ep.season, Some(2));
    assert_eq!(ep.episode_numbers, vec![1, 2, 3, 4]);
}
