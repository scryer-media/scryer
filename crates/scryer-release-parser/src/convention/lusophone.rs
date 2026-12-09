//! Brazilian-Portuguese branch: PT-BR tags with Dublado (dubbed) or Legendado
//! (subtitled), and the `Temporada N` season word.

use crate::lattice_attrs::Item;
use crate::lattice_attrs::conventions::{audio, has};
use crate::lattice_attrs::words::LangWord;

pub(crate) const SEASON_WORDS: &[&str] = &["TEMPORADA"];

const MARKERS: &[&str] = &["PTBR", "DUBLADO", "LEGENDADO", "DUBLAGEM", "NACIONAL"];

fn pt_br_pair(items: &[Item<'_>]) -> bool {
    items
        .windows(2)
        .any(|w| w[0].norm == "PT" && w[1].norm == "BR" && w[1].joined_to_prev)
}

pub(crate) fn gate(items: &[Item<'_>]) -> bool {
    has(items, MARKERS) || pt_br_pair(items)
}

/// Legendado without a dub marker: Portuguese is the subtitle track.
pub(crate) fn subtitled(items: &[Item<'_>]) -> bool {
    has(items, &["LEGENDADO", "LEGENDA", "LEGENDAS"])
        && !has(items, &["DUBLADO", "DUBLAGEM", "DUAL", "DUALAUDIO"])
}

pub(crate) fn language_word(word: &str) -> Option<LangWord> {
    match word {
        "PTBR" | "BR" | "DUBLADO" | "DUBLAGEM" | "NACIONAL" => audio("por"),
        _ => None,
    }
}
