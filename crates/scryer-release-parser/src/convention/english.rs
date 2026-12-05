//! English branch (scene, P2P and English-subtitled anime fansub).
//!
//! It has no foreign word tables. It keeps the v2 localized season words,
//! which belong to the general season-naming path.

/// The English branch's own language words: language names that English-
/// convention lists use (`ENG.LATINO.HINDI`, `ENG.CASTELLANO`, `PT-BR`).
pub(crate) fn language_word(
    items: &[crate::lattice_attrs::Item<'_>],
    k: usize,
) -> Option<crate::lattice_attrs::words::LangWord> {
    use crate::lattice_attrs::conventions::audio;
    if super::active_branch() != Some(super::Branch::English) {
        return None;
    }
    match items[k].norm {
        "LATINO" | "CASTELLANO" | "ESPANOL" => audio("spa"),
        "BR" if k > 0 && items[k].joined_to_prev && items[k - 1].norm == "PT" => audio("por"),
        _ => None,
    }
}
