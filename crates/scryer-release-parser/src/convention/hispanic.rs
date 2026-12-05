//! Spanish branch (Spain and Latin America): Español / Castellano / Latino
//! audio tags and the `Temporada N` season word.

use crate::lattice_attrs::Item;
use crate::lattice_attrs::conventions::{audio, has};
use crate::lattice_attrs::words::LangWord;

pub(crate) const SEASON_WORDS: &[&str] = &["TEMPORADA"];

const MARKERS: &[&str] = &["ESPANOL", "CASTELLANO", "LATINO"];

pub(crate) fn gate(items: &[Item<'_>]) -> bool {
    has(items, MARKERS)
}

pub(crate) fn language_word(word: &str) -> Option<LangWord> {
    match word {
        "ESPANOL" | "CASTELLANO" | "LATINO" => audio("spa"),
        _ => None,
    }
}
