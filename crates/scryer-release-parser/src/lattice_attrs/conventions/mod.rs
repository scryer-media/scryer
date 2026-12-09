//! Naming conventions with their own attribute words.
//!
//! Each convention's tables live in its branch module under `crate::convention`
//! and expose:
//! - `gate(items) -> bool`: whether the name follows that convention, judged
//!   only from the convention's own markers in the attribute zone;
//! - `language_word(word) -> Option<LangWord>`: its words, consulted only
//!   while its gate is open.
//!
//! A convention's words therefore never fire on a name of another convention.
//! Gates are simple marker checks; a richer gate can replace one without
//! touching the others.

use super::Item;
use super::words::LangWord;
use crate::convention::{Branch, french, german, hispanic, lusophone};

pub(crate) struct Conventions {
    french: bool,
    german: bool,
    hispanic: bool,
    lusophone: bool,
    lusophone_subtitled: bool,
}

impl Conventions {
    pub(crate) fn detect(items: &[Item<'_>]) -> Self {
        let lusophone = lusophone::gate(items);
        Self {
            french: french::gate(items),
            german: german::gate(items),
            hispanic: hispanic::gate(items),
            lusophone,
            lusophone_subtitled: lusophone && lusophone::subtitled(items),
        }
    }

    /// The gate a branch opens: its own convention only. `Generic` keeps the
    /// marker-detected gates (v2 behaviour); English, Russian and CJK open none.
    pub(crate) fn for_branch(branch: Branch, items: &[Item<'_>]) -> Self {
        let none = Self {
            french: false,
            german: false,
            hispanic: false,
            lusophone: false,
            lusophone_subtitled: false,
        };
        match branch {
            Branch::Generic => Self::detect(items),
            Branch::French => Self {
                french: true,
                ..none
            },
            Branch::Hispanic => Self {
                hispanic: true,
                ..none
            },
            Branch::Lusophone => Self {
                lusophone: true,
                lusophone_subtitled: lusophone::subtitled(items),
                ..none
            },
            Branch::English | Branch::RussianTracker | Branch::CjkFansub => none,
        }
    }

    /// Open gates: french, german, hispanic, lusophone.
    pub(crate) fn gates(&self) -> [bool; 4] {
        [self.french, self.german, self.hispanic, self.lusophone]
    }

    /// A word of an open convention.
    pub(crate) fn language_word(&self, word: &str) -> Option<LangWord> {
        (self.french.then(|| french::language_word(word)).flatten())
            .or_else(|| self.german.then(|| german::language_word(word)).flatten())
            .or_else(|| {
                self.hispanic
                    .then(|| hispanic::language_word(word))
                    .flatten()
            })
            .or_else(|| {
                self.lusophone
                    .then(|| lusophone::language_word(word))
                    .flatten()
            })
    }

    /// The convention says the release is subtitled in this language, not dubbed.
    pub(crate) fn subtitled_release(&self, code: &str) -> bool {
        self.lusophone_subtitled && code == "por"
    }
}

pub(crate) const fn audio(code: &'static str) -> Option<LangWord> {
    Some(LangWord {
        code,
        strength: super::words::CodeStrength::Convention,
        ambiguous: false,
        subtitle: false,
    })
}

pub(crate) const fn subtitle(code: &'static str) -> Option<LangWord> {
    Some(LangWord {
        code,
        strength: super::words::CodeStrength::Convention,
        ambiguous: false,
        subtitle: true,
    })
}

pub(crate) fn has(items: &[Item<'_>], words: &[&str]) -> bool {
    items.iter().any(|it| words.contains(&it.norm))
}
