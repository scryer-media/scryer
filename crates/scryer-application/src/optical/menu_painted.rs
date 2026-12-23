//! Where the words of a menu button are when its own pictures carry none:
//! painted into the frame its page is drawn over. The button is then only
//! a highlight, on its words or beside them.
//!
//! The rule knows a page's buttons and nothing else of it. A button's words
//! are looked for on the button itself; in the free stretch of its row on
//! either side, passing over neighbours no text fits between; in such a
//! stretch with the free band over or under it, for words of two lines; and,
//! for a button with no such stretch, over and under it, where a picture's
//! caption is. A button has several readings then, and what they name
//! decides between them, as [`super::menu_match`] says.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::menu::{OpticalMenuPage, OpticalMenuRect};

/// How many row heights wide a free stretch is for words to fit in it.
const TEXT_WIDTH: i32 = 3;

/// A band lower than a page height by this many holds no line that could
/// be read.
const LINES_PER_PAGE: i32 = 40;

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
    /// `None` when nothing was read, or not yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// A rectangle by its edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Edges {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

impl Edges {
    /// `rect` where it lies on the page; `None` when nothing of it does.
    fn on_page(rect: OpticalMenuRect, page: Self) -> Option<Self> {
        let (x, y) = (i32::from(rect.x), i32::from(rect.y));
        let edges = Self {
            left: x,
            top: y,
            right: (x + i32::from(rect.width)).min(page.right),
            bottom: (y + i32::from(rect.height)).min(page.bottom),
        };
        (edges.width() > 0 && edges.height() > 0).then_some(edges)
    }

    fn width(self) -> i32 {
        self.right - self.left
    }

    fn height(self) -> i32 {
        self.bottom - self.top
    }

    fn holds(self, other: Self) -> bool {
        self.left <= other.left
            && self.top <= other.top
            && self.right >= other.right
            && self.bottom >= other.bottom
    }

    fn meets(self, other: Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }

    /// Whether the two stand in one row: more than half of the lower one's
    /// height is beside the other.
    fn in_row_with(self, other: Self) -> bool {
        let shared = self.bottom.min(other.bottom) - self.top.max(other.top);
        shared * 2 > self.height().min(other.height())
    }

    fn rect(self) -> Option<OpticalMenuRect> {
        Some(OpticalMenuRect {
            x: u16::try_from(self.left).ok()?,
            y: u16::try_from(self.top).ok()?,
            width: u16::try_from(self.width()).ok().filter(|side| *side > 0)?,
            height: u16::try_from(self.height()).ok().filter(|side| *side > 0)?,
        })
    }
}

/// The free stretch beside `own`, towards the page's right edge or its left
/// one: up to the nearest button of the row words fit before, or the page's
/// edge. `None` when they fit nowhere.
fn free_beside(own: Edges, row: &[Edges], page: Edges, rightwards: bool) -> Option<Edges> {
    // Leftwards is rightwards on the mirrored page.
    let turned = |edges: Edges| {
        if rightwards {
            edges
        } else {
            Edges {
                left: page.right - edges.right,
                right: page.right - edges.left,
                ..edges
            }
        }
    };
    let own = turned(own);
    let mut ahead: Vec<Edges> = row
        .iter()
        .map(|edges| turned(*edges))
        .filter(|edges| edges.right > own.right)
        .collect();
    ahead.sort_unstable_by_key(|edges| edges.left);
    let mut from = own.right;
    for to in ahead
        .iter()
        .map(|edges| (edges.left, edges.right))
        .chain([(page.right, page.right)])
    {
        if to.0 - from >= own.height() * TEXT_WIDTH {
            return Some(turned(Edges {
                left: from,
                right: to.0,
                ..own
            }));
        }
        from = from.max(to.1);
    }
    None
}

/// `own` a little larger, on each side where that reaches no other button.
fn with_margin(own: Edges, others: &[Edges], page: Edges) -> Edges {
    let margin = own.height() / 8;
    let mut grown = own;
    for side in [
        |edges: &mut Edges, by: i32| edges.left -= by,
        |edges: &mut Edges, by: i32| edges.top -= by,
        |edges: &mut Edges, by: i32| edges.right += by,
        |edges: &mut Edges, by: i32| edges.bottom += by,
    ] {
        let mut wider = grown;
        side(&mut wider, margin);
        if page.holds(wider)
            && !others
                .iter()
                .any(|other| other.meets(wider) && !other.meets(own))
        {
            grown = wider;
        }
    }
    grown
}

/// The areas of a page of `size` where the words of the button at
/// `rects[index]` may be, the likeliest of each kind first. Empty for a
/// button with no place on the page.
fn areas(
    size: (u16, u16),
    rects: &[OpticalMenuRect],
    index: usize,
) -> Vec<(OpticalMenuWordsPlace, OpticalMenuRect)> {
    use OpticalMenuWordsPlace as Place;
    let page = Edges {
        left: 0,
        top: 0,
        right: size.0.into(),
        bottom: size.1.into(),
    };
    let Some(own) = rects
        .get(index)
        .and_then(|rect| Edges::on_page(*rect, page))
    else {
        return Vec::new();
    };
    // One that holds the button, or lies in it, is not beside it.
    let others: Vec<Edges> = rects
        .iter()
        .enumerate()
        .filter(|(at, _)| *at != index)
        .filter_map(|(_, rect)| Edges::on_page(*rect, page))
        .filter(|other| !other.holds(own) && !own.holds(*other))
        .collect();
    let (row, off_row): (Vec<Edges>, Vec<Edges>) =
        others.iter().partition(|other| other.in_row_with(own));
    // The free bands over and under the button between `left` and `right`,
    // each at most as high as the button; `None` where a line has no room.
    let bands = |left: i32, right: i32| {
        let nearby = || {
            off_row
                .iter()
                .filter(move |other| other.left < right && left < other.right)
        };
        let over = nearby()
            .filter(|other| other.top < own.top)
            .map(|other| other.bottom)
            .max()
            .unwrap_or(page.top);
        let under = nearby()
            .filter(|other| other.top >= own.top)
            .map(|other| other.top)
            .min()
            .unwrap_or(page.bottom);
        let line = (page.height() / LINES_PER_PAGE).max(1);
        let high = |free: i32| Some(free.min(own.height())).filter(|high| *high >= line);
        (
            high(own.top - over).map(|high| own.top - high),
            high(under - own.bottom).map(|high| own.bottom + high),
        )
    };
    let mut found = vec![(Place::OnButton, with_margin(own, &others, page))];
    let mut beside: Vec<(Edges, [Place; 3])> = [
        (
            false,
            [Place::Left, Place::LeftAndAbove, Place::LeftAndBelow],
        ),
        (
            true,
            [Place::Right, Place::RightAndAbove, Place::RightAndBelow],
        ),
    ]
    .into_iter()
    .filter_map(|(rightwards, places)| Some((free_beside(own, &row, page, rightwards)?, places)))
    .collect();
    beside.sort_by_key(|(stretch, _)| std::cmp::Reverse(stretch.width()));
    if beside.is_empty() {
        let (above, below) = bands(own.left, own.right);
        let strip = |top, bottom| Edges { top, bottom, ..own };
        found.extend(below.map(|to| (Place::Below, strip(own.bottom, to))));
        found.extend(above.map(|from| (Place::Above, strip(from, own.top))));
    }
    // Every button closes a band here: the next row's words stand beside it.
    let (above, below) = bands(page.left, page.right);
    // A band too low for a second line is the space between two rows.
    let second = |high: &i32| *high * 2 >= own.height();
    let above = above.filter(|from| second(&(own.top - from)));
    let below = below.filter(|to| second(&(to - own.bottom)));
    for (stretch, [alone, and_above, and_below]) in beside {
        found.push((alone, stretch));
        found.extend(above.map(|top| (and_above, Edges { top, ..stretch })));
        found.extend(below.map(|bottom| (and_below, Edges { bottom, ..stretch })));
    }
    found
        .into_iter()
        .filter_map(|(place, edges)| Some((place, edges.rect()?)))
        .collect()
}

/// Whether an RGBA picture `width` pixels wide shows nothing that could be
/// words: nothing at all, or a plain box of one colour.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(super) fn shows_no_words(width: u16, rgba: &[u8]) -> bool {
    let width = usize::from(width).max(1);
    let (mut left, mut right, mut top, mut bottom) = (usize::MAX, 0, usize::MAX, 0);
    let mut seen = 0_usize;
    let mut colour: Option<&[u8; 4]> = None;
    for (at, pixel) in rgba.as_chunks::<4>().0.iter().enumerate() {
        // Hardly there: the edge of a shape, or a highlight left clear.
        if pixel[3] < 32 {
            continue;
        }
        if colour.get_or_insert(pixel) != &pixel {
            return false;
        }
        let (x, y) = (at % width, at / width);
        (left, right) = (left.min(x), right.max(x));
        (top, bottom) = (top.min(y), bottom.max(y));
        seen += 1;
    }
    seen == 0 || seen == (right - left + 1) * (bottom - top + 1)
}

impl OpticalMenuPage {
    /// Note, with each button of the page `wordless` names by its number,
    /// where in the page's frame its words may be. Nothing without a frame.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(super) fn look_behind(&mut self, wordless: &[bool]) {
        if self.background.is_none() {
            return;
        }
        let rects: Vec<OpticalMenuRect> = self.buttons.iter().map(|button| button.rect).collect();
        let size = (self.width, self.height);
        for (index, button) in self.buttons.iter_mut().enumerate() {
            if wordless.get(index) == Some(&true) {
                button.painted = areas(size, &rects, index)
                    .into_iter()
                    .map(|(place, at)| OpticalPaintedWords {
                        place,
                        at,
                        text: None,
                    })
                    .collect();
            }
        }
    }

    /// For each button, the area of the page's frame that shows it: where
    /// its words were read, the button itself when they are on it or were
    /// not found. Words other buttons of the page have too, such as
    /// "Part A", do not tell it from them, so the row they stand in shows it
    /// then. `None` for a button with pictures of its own.
    pub fn painted_areas(&self) -> Vec<Option<OpticalMenuRect>> {
        let words = |painted: &OpticalPaintedWords| {
            painted
                .text
                .as_deref()
                .map(|text| {
                    let letters = text.chars().filter(|letter| letter.is_alphanumeric());
                    letters.flat_map(char::to_lowercase).collect::<String>()
                })
                .filter(|text| !text.is_empty())
        };
        let own = |painted: &&OpticalPaintedWords| painted.place == OpticalMenuWordsPlace::OnButton;
        let mut times: HashMap<String, usize> = HashMap::new();
        for button in &self.buttons {
            if let Some(text) = button.painted.iter().find(own).and_then(words) {
                *times.entry(text).or_default() += 1;
            }
        }
        self.buttons
            .iter()
            .map(|button| {
                let on_button = button.painted.iter().find(own)?;
                let tells = words(on_button).is_some_and(|text| times.get(&text) == Some(&1));
                let beside = button
                    .painted
                    .iter()
                    .find(|painted| painted.place.is_beside() && words(painted).is_some())
                    .filter(|_| !tells);
                Some(beside.unwrap_or(on_button).at)
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "menu_painted_tests.rs"]
mod tests;
