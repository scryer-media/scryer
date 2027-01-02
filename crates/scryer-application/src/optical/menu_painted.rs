//! Where a menu button's words were read when its own picture carries none:
//! painted into the frame its page is drawn over. The button is then only
//! a highlight, on its words or beside them.
//!
//! The worker that draws the menu looks for them at several places around
//! the button and sends each reading, and what they name decides between
//! them, as [`super::menu_match`] says.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::menu::{OpticalMenuPage, OpticalMenuRect};

/// Where a button's words were looked for, going by the button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuWordsPlace {
    OnButton,
    /// In its row, to its left, with the band over or under that.
    Left,
    LeftAndAbove,
    LeftAndBelow,
    /// In its row, to its right, with the band over or under that.
    Right,
    RightAndAbove,
    RightAndBelow,
    /// Over it and under it.
    Above,
    Below,
}

impl OpticalMenuWordsPlace {
    /// Whether it is the button's row alone, beside it.
    fn is_beside(self) -> bool {
        match self {
            Self::Left | Self::Right => true,
            Self::OnButton
            | Self::LeftAndAbove
            | Self::LeftAndBelow
            | Self::RightAndAbove
            | Self::RightAndBelow
            | Self::Above
            | Self::Below => false,
        }
    }
}

/// An area of a page's frame where a button's words may be, and what was
/// read there.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalPaintedWords {
    pub place: OpticalMenuWordsPlace,
    pub at: OpticalMenuRect,
    /// `None` when nothing was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl OpticalMenuPage {
    /// For each button, the area of the page that shows its words where they
    /// stand beside it and not on it: its own place then shows a highlight
    /// alone. Words other buttons of the page have on them too, such as
    /// "Part A", do not tell it from them, so the words beside it do then.
    /// `None` for a button its own place shows.
    pub fn words_beside(&self) -> Vec<Option<OpticalMenuRect>> {
        let letters = |text: Option<&str>| {
            text.map(|text| {
                let letters = text.chars().filter(|letter| letter.is_alphanumeric());
                letters.flat_map(char::to_lowercase).collect::<String>()
            })
            .filter(|text| !text.is_empty())
        };
        // What was read on each button: its picture's words, else the frame's.
        let own: Vec<Option<String>> = self
            .buttons
            .iter()
            .map(|button| {
                letters(button.text.as_deref()).or_else(|| {
                    let on_button = button
                        .painted
                        .iter()
                        .find(|painted| painted.place == OpticalMenuWordsPlace::OnButton)?;
                    letters(on_button.text.as_deref())
                })
            })
            .collect();
        let mut times: HashMap<&str, usize> = HashMap::new();
        for text in own.iter().flatten() {
            *times.entry(text).or_default() += 1;
        }
        self.buttons
            .iter()
            .zip(&own)
            .map(|(button, own)| {
                let tells = own
                    .as_deref()
                    .is_some_and(|text| times.get(text) == Some(&1));
                if tells {
                    return None;
                }
                button
                    .painted
                    .iter()
                    .find(|painted| {
                        painted.place.is_beside() && letters(painted.text.as_deref()).is_some()
                    })
                    .map(|painted| painted.at)
            })
            .collect()
    }
}

#[cfg(all(test, feature = "runtime-media-analysis", unit_test_group = "8"))]
#[path = "menu_painted_tests.rs"]
mod tests;
