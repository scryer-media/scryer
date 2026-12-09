//! German branch: the endonym `Deutsch` next to the English name, as in
//! `German/Deutsch`.

use crate::lattice_attrs::Item;
use crate::lattice_attrs::conventions::{audio, has};
use crate::lattice_attrs::words::LangWord;

const MARKERS: &[&str] = &["GERMAN", "DEUTSCH"];

pub(crate) fn gate(items: &[Item<'_>]) -> bool {
    has(items, MARKERS)
}

pub(crate) fn language_word(word: &str) -> Option<LangWord> {
    match word {
        "DEUTSCH" => audio("deu"),
        _ => None,
    }
}
