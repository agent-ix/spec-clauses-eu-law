//! The provisions of Regulation (EU) 2024/1366 as the source table records them,
//! and how a clause ID cites them.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use crate::support::root;

pub struct Provision {
    pub id: String,
    /// The last lettered point, or nothing.
    pub last_point: Option<char>,
    pub heading: String,
    pub subject: Vec<String>,
    pub force: String,
    pub deadline: Vec<String>,
    pub reference: Vec<String>,
    /// Each with the place that gives it.
    pub other_times: Vec<(String, String)>,
    pub follows_from: Vec<Derived>,
    pub applies_from: String,
    pub quote: String,
}

/// A period of another duty that a clause may repeat.
pub struct Derived {
    pub period: String,
    /// The provision that sets it, such as `Article 27`.
    pub place: String,
    /// The provision whose event starts it, when it runs once.
    pub start: Option<String>,
}

impl Derived {
    fn read(entry: &str) -> Derived {
        let (period, rest) = entry.split_once(" = ").expect("a provision");
        let (place, start) = match rest.split_once(", from ") {
            Some((place, start)) => (place, Some(start.to_owned())),
            None => (rest, None),
        };
        Derived {
            period: period.to_owned(),
            place: place.to_owned(),
            start,
        }
    }

    /// What a text lacks that states the period: each sentence with it names the
    /// provision, and the next article after the period is that of its start.
    pub fn lacks(&self, text: &str) -> Option<String> {
        let place = plain(&self.place);
        for sentence in text.split(". ").map(plain) {
            for (at, _) in sentence.match_indices(self.period.as_str()) {
                if !names(&sentence, &place) {
                    return Some(format!("{} without {}", self.period, self.place));
                }
                let Some(start) = &self.start else { continue };
                let next = sentence[at..]
                    .find("article ")
                    .map(|to| &sentence[at + to..]);
                if !next.is_some_and(|next| begins(next, &plain(start))) {
                    return Some(format!("{} does not count from {start}", self.period));
                }
            }
        }
        None
    }
}

/// Whether `text` begins with the article, and not with one of a longer number.
fn begins(text: &str, article: &str) -> bool {
    text.strip_prefix(article)
        .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()))
}

fn names(text: &str, article: &str) -> bool {
    text.match_indices(article)
        .any(|(at, _)| begins(&text[at..], article))
}

pub struct Source {
    pub about: BTreeMap<String, String>,
    pub provisions: Vec<Provision>,
}

pub fn read() -> Source {
    let text = fs::read_to_string(root().join("tests/data/source/eu-2024-1366.tsv"))
        .expect("source table");
    let about = text
        .lines()
        .filter_map(|line| line.strip_prefix("# ")?.split_once(": "))
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    let list = |cell: &str| -> Vec<String> {
        cell.split("; ")
            .filter(|value| *value != "-")
            .map(str::to_owned)
            .collect()
    };
    let provisions = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            let [
                id,
                points,
                heading,
                subject,
                force,
                deadline,
                reference,
                other,
                follows,
                from,
                quote,
            ] = cells[..]
            else {
                panic!("not eleven columns: {line}");
            };
            Provision {
                id: id.to_owned(),
                last_point: points.strip_prefix("a-").and_then(|end| end.chars().next()),
                heading: heading.to_owned(),
                subject: list(subject),
                force: force.to_owned(),
                deadline: list(deadline),
                reference: list(reference),
                other_times: list(other)
                    .iter()
                    .map(|entry| {
                        let (time, place) = entry.split_once(" (").expect("a place");
                        let place = place.strip_suffix(')').expect("a closed place");
                        (time.to_owned(), place.to_owned())
                    })
                    .collect(),
                follows_from: list(follows)
                    .iter()
                    .map(|entry| Derived::read(entry))
                    .collect(),
                applies_from: from.to_owned(),
                quote: quote.to_owned(),
            }
        })
        .collect();
    Source { about, provisions }
}

/// The paragraphs that an ID such as `art-26(1)-(6)` or `art-33(2)(a),(d)-(f)`
/// cites, each with the lettered points it names. An ID without a paragraph
/// cites the article.
pub fn cited(id: &str) -> Option<Vec<(String, BTreeSet<char>)>> {
    let (article, rest) = match id.find('(') {
        Some(at) => id.split_at(at),
        None => (id, ""),
    };
    article.strip_prefix("art-")?.parse::<u8>().ok()?;
    if rest.is_empty() {
        return Some(vec![(article.to_owned(), BTreeSet::new())]);
    }
    let mut paragraphs: Vec<(u8, BTreeSet<char>)> = Vec::new();
    let mut last_point = None;
    let mut range = false;
    for group in rest.split_terminator('(').skip(1) {
        let (name, separator) = group.split_once(')')?;
        if let Ok(number) = name.parse::<u8>() {
            let from = match paragraphs.last() {
                Some((last, _)) if range => last + 1,
                _ => number,
            };
            paragraphs.extend((from..=number).map(|paragraph| (paragraph, BTreeSet::new())));
            last_point = None;
        } else {
            let mut letters = name.chars();
            let (Some(point), None) = (letters.next(), letters.next()) else {
                return None;
            };
            let from = last_point.filter(|_| range).unwrap_or(point);
            paragraphs.last_mut()?.1.extend(from..=point);
            last_point = Some(point);
        }
        range = match separator {
            "-" => true,
            "" | "," => false,
            _ => return None,
        };
    }
    Some(
        paragraphs
            .into_iter()
            .map(|(paragraph, points)| (format!("{article}({paragraph})"), points))
            .collect(),
    )
}

/// The entries of `known` that a clause ID cites: each named provision, or for
/// an article that `known` has only by paragraph, all of them. `None` when one
/// is not known.
pub fn resolve<'a, T>(
    id: &str,
    known: &'a [T],
    name: impl Fn(&T) -> &str,
) -> Option<Vec<(&'a T, BTreeSet<char>)>> {
    let mut found = Vec::new();
    for (provision, points) in cited(id)? {
        let exact = known.iter().find(|entry| name(entry) == provision);
        let before = found.len();
        match exact {
            Some(entry) => found.push((entry, points)),
            None if !provision.contains('(') => found.extend(
                known
                    .iter()
                    .filter(|entry| name(entry).starts_with(&format!("{provision}(")))
                    .map(|entry| (entry, BTreeSet::new())),
            ),
            None => {}
        }
        if found.len() == before {
            return None;
        }
    }
    Some(found)
}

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
