//! Whole numbers written out as English words.
//!
//! English only. A number written out in another language is not read as one:
//! what asks here then goes by the rest of the text alone.

const UNITS: [&str; 19] = [
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];

const TENS: [&str; 8] = [
    "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
];

fn place(words: &[&str], word: &str) -> Option<u32> {
    let at = words
        .iter()
        .position(|each| each.eq_ignore_ascii_case(word))?;
    u32::try_from(at).ok()
}

/// The number one word is, in any case: `nine` is 9 and `Twenty` 20. `None`
/// for any other word.
pub fn cardinal_word(word: &str) -> Option<u32> {
    place(&UNITS, word)
        .map(|at| at + 1)
        .or_else(|| place(&TENS, word).map(|at| (at + 2) * 10))
}

/// The numbers up to 99 that `words`, parted by single spaces, may start
/// with, each with what follows it. `twenty one nights` is both 20 before
/// `one nights` and 21 before `nights`: without its punctuation the words do
/// not say which, so both are given, the shorter first.
pub fn leading_cardinals(words: &str) -> impl Iterator<Item = (u32, &str)> {
    let split = |words: &'_ str| -> (usize, Option<u32>) {
        let word = words.split(' ').next().unwrap_or_default();
        (word.len(), cardinal_word(word))
    };
    let after = |from: usize| words.get(from..).unwrap_or_default().trim_start();
    let (length, first) = split(words);
    let rest = after(length);
    let one = first.map(|number| (number, rest));
    let two = first.filter(|tens| *tens >= 20).and_then(|tens| {
        let (length, unit) = split(rest);
        let unit = unit.filter(|unit| *unit < 10)?;
        Some((
            tens + unit,
            rest.get(length..).unwrap_or_default().trim_start(),
        ))
    });
    one.into_iter().chain(two)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_written_number_is_read_with_what_follows_it() {
        let read = |words| leading_cardinals(words).collect::<Vec<_>>();
        assert_eq!(read("nine lanterns"), [(9, "lanterns")]);
        assert_eq!(read("nineteen"), [(19, "")]);
        assert_eq!(
            read("twenty one nights"),
            [(20, "one nights"), (21, "nights")]
        );
        assert_eq!(read("ninety nine"), [(90, "nine"), (99, "")]);
        assert_eq!(read("twenty eleven"), [(20, "eleven")]);
        assert_eq!(read("ninefold path"), []);
        assert_eq!(read(""), []);
    }

    #[test]
    fn each_word_is_its_own_number() {
        let numbers: Vec<u32> = UNITS
            .iter()
            .chain(&TENS)
            .filter_map(|word| cardinal_word(word))
            .collect();
        let expected: Vec<u32> = (1..=19).chain((20..=90).step_by(10)).collect();
        assert_eq!(numbers, expected);
        assert_eq!(cardinal_word("Nine"), Some(9));
        assert_eq!(cardinal_word("ninth"), None);
    }
}
