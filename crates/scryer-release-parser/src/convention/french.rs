//! French branch (scene and P2P): VFF / VFQ / VFI / TRUEFRENCH audio tags,
//! VOSTFR subtitles and the `Saison N` season word.

use crate::lattice_attrs::Item;
use crate::lattice_attrs::conventions::{audio, has, subtitle};
use crate::lattice_attrs::words::LangWord;

pub(crate) const SEASON_WORDS: &[&str] = &["SAISON"];

const MARKERS: &[&str] = &[
    "FRENCH",
    "TRUEFRENCH",
    "VFF",
    "VFI",
    "VFQ",
    "VF2",
    "VOF",
    "VOSTFR",
    "SUBFRENCH",
];

pub(crate) fn gate(items: &[Item<'_>]) -> bool {
    has(items, MARKERS)
}

pub(crate) fn language_word(word: &str) -> Option<LangWord> {
    match word {
        // version française (France / internationale / Québec), true French audio
        "TRUEFRENCH" | "VFF" | "VFI" | "VFQ" | "VF" | "VF2" | "VOF" => audio("fra"),
        // version originale sous-titrée
        "VOSTFR" | "SUBFRENCH" => subtitle("fra"),
        _ => None,
    }
}
