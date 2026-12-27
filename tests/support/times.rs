//! The periods and dates that a text states.

use std::collections::BTreeSet;

/// Lower case, spaces for hyphens, digits for number words. A day is a calendar
/// day.
pub fn plain(text: &str) -> String {
    let text = text.to_lowercase().replace(['-', '\u{2011}'], " ");
    digits(&text).replace(" calendar day", " day")
}

/// The words of `text`, each run of number words up to the hundreds as one
/// number in digits.
fn digits(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let bare = |at: usize| {
        words
            .get(at)
            .map_or("", |word| word.trim_matches(|c: char| !c.is_alphanumeric()))
    };
    let mut out = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let Some((mut number, mut end)) = below_hundred(&bare, at) else {
            out.push(words[at].to_owned());
            at += 1;
            continue;
        };
        // Punctuation after a word ends the number.
        if bare(end) == "hundred" && words[end - 1].ends_with(char::is_alphanumeric) {
            number *= 100;
            end += 1;
            let and = usize::from(bare(end) == "and");
            if words[end - 1].ends_with(char::is_alphanumeric)
                && let Some((rest, after)) = below_hundred(&bare, end + and)
            {
                number += rest;
                end = after;
            }
        }
        let first = words[at];
        let last = words[end - 1];
        let before = &first[..first.len()
            - first
                .trim_start_matches(|c: char| !c.is_alphanumeric())
                .len()];
        let after = &last[last.trim_end_matches(|c: char| !c.is_alphanumeric()).len()..];
        out.push(format!("{before}{number}{after}"));
        at = end;
    }
    out.join(" ")
}

/// The number below a hundred that starts at word `at`, and the word after it.
fn below_hundred<'a>(bare: &impl Fn(usize) -> &'a str, at: usize) -> Option<(usize, usize)> {
    const ONES: [&str; 20] = [
        "zero",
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
    let one = |word: &str| ONES.iter().position(|number| *number == word);
    if let Some(tens) = TENS.iter().position(|number| *number == bare(at)) {
        let tens = (tens + 2) * 10;
        return Some(
            match one(bare(at + 1)).filter(|unit| (1..10).contains(unit)) {
                Some(unit) => (tens + unit, at + 2),
                None => (tens, at + 1),
            },
        );
    }
    one(bare(at)).map(|number| (number, at + 1))
}

/// The periods (`12 months`) and dates (`2028-06-13`) that a text states.
pub fn times(text: &str) -> BTreeSet<String> {
    const UNITS: [&str; 6] = ["minute", "hour", "day", "week", "month", "year"];
    const MONTHS: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    let text = plain(text);
    let words: Vec<&str> = text
        .split(' ')
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
        .collect();
    let mut found = BTreeSet::new();
    for (at, word) in words.iter().enumerate() {
        let Ok(number) = word.parse::<u16>() else {
            continue;
        };
        let next = words.get(at + 1).copied().unwrap_or_default();
        let after = words.get(at + 2).copied().unwrap_or_default();
        if let Some(unit) = UNITS
            .iter()
            .find(|unit| next == **unit || next.strip_suffix('s') == Some(**unit))
        {
            found.insert(format!("{number} {unit}s"));
        } else if let Some(month) = MONTHS.iter().position(|month| *month == next) {
            found.insert(format!("{after}-{:02}-{number:02}", month + 1));
        } else if word.len() == 4 && next.len() == 2 && after.len() == 2 {
            found.insert(format!("{word}-{next}-{after}"));
        }
    }
    found
}
