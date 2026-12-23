//! The applicability rules that the requirements state, read from the tables of
//! the specification, and what they give for a context.

use std::collections::BTreeMap;
use std::fs;

use crate::support::root;

/// Declared inputs: dimension and value. An absent dimension is undeclared.
pub type Context = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq)]
pub enum Rule {
    Always,
    In(String, Vec<String>),
    All(Vec<Rule>),
    Any(Vec<Rule>),
}

impl Rule {
    /// Read the notation of `spec.md`: `always`, `eq <input> <value>`,
    /// `in <input> <values>`, `all[...]`, `any[...]`, and for Annex 11 a bare
    /// input or `D <input>`.
    pub fn parse(text: &str) -> Rule {
        let text = text.trim().trim_matches('`').trim();
        for (name, build) in [
            ("all[", Rule::All as fn(Vec<Rule>) -> Rule),
            ("any[", Rule::Any as fn(Vec<Rule>) -> Rule),
        ] {
            if let Some(terms) = text.strip_prefix(name) {
                let terms = terms.strip_suffix(']').expect("a closed list of terms");
                return build(split_terms(terms).into_iter().map(Rule::parse).collect());
            }
        }
        let gmp = || Rule::In("gmp_regulated_use".to_owned(), vec!["yes".to_owned()]);
        let words: Vec<&str> = text.split_whitespace().collect();
        match words.as_slice() {
            ["always"] => Rule::Always,
            ["gmp_regulated_use"] => gmp(),
            ["D", input] => Rule::All(vec![
                gmp(),
                Rule::In((*input).to_owned(), vec!["yes".to_owned()]),
            ]),
            ["eq", input, value] => Rule::In((*input).to_owned(), vec![(*value).to_owned()]),
            ["in", input, values @ ..] if !values.is_empty() => Rule::In(
                (*input).to_owned(),
                values.iter().map(|value| (*value).to_owned()).collect(),
            ),
            _ => panic!("no applicability rule: {text:?}"),
        }
    }

    /// Whether the clause applies, or `None` when an undeclared input leaves it
    /// open.
    pub fn holds(&self, context: &Context) -> Option<bool> {
        match self {
            Rule::Always => Some(true),
            Rule::In(input, values) => context.get(input).map(|value| values.contains(value)),
            Rule::All(terms) => decide(terms, context, false),
            Rule::Any(terms) => decide(terms, context, true),
        }
    }

    pub fn outcome(&self, context: &Context) -> &'static str {
        match self.holds(context) {
            Some(true) => "binding",
            Some(false) => "not_binding",
            None => "unresolved",
        }
    }

    /// Each input that the rule uses with the values it names.
    pub fn inputs(&self) -> Vec<(&str, &str)> {
        match self {
            Rule::Always => Vec::new(),
            Rule::In(input, values) => values
                .iter()
                .map(|value| (input.as_str(), value.as_str()))
                .collect(),
            Rule::All(terms) | Rule::Any(terms) => terms.iter().flat_map(Rule::inputs).collect(),
        }
    }
}

/// One term with the value `deciding` decides the list; otherwise an open term
/// leaves it open.
fn decide(terms: &[Rule], context: &Context, deciding: bool) -> Option<bool> {
    let terms: Vec<Option<bool>> = terms.iter().map(|term| term.holds(context)).collect();
    if terms.contains(&Some(deciding)) {
        Some(deciding)
    } else if terms.contains(&None) {
        None
    } else {
        Some(!deciding)
    }
}

/// Split at the commas that stand outside brackets.
fn split_terms(text: &str) -> Vec<&str> {
    let mut depth = 0;
    let mut start = 0;
    let mut terms = Vec::new();
    for (at, character) in text.char_indices() {
        match character {
            '[' => depth += 1,
            ']' => depth -= 1,
            ',' if depth == 0 => {
                terms.push(&text[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    terms.push(&text[start..]);
    terms
}

/// The rows below `heading` of the first table in `file`, each as column name
/// and cell without backticks around it.
pub fn table(file: &str, heading: &str) -> Vec<BTreeMap<String, String>> {
    let text = fs::read_to_string(root().join("spec").join(file)).expect("specification");
    let mut lines = text
        .lines()
        .skip_while(|line| line.trim_start_matches('#').trim() != heading || !line.starts_with('#'))
        .skip(1)
        .skip_while(|line| !line.starts_with('|') && !line.starts_with('#'))
        .take_while(|line| line.starts_with('|'));
    let cells = |line: &str| -> Vec<String> {
        line.trim()
            .trim_matches('|')
            .split('|')
            .map(|cell| cell.trim().trim_matches('`').to_owned())
            .collect()
    };
    let columns = cells(
        lines
            .next()
            .unwrap_or_else(|| panic!("no table: {heading}")),
    );
    let rows: Vec<_> = lines
        .skip(1)
        .map(|line| {
            let row = cells(line);
            assert_eq!(row.len(), columns.len(), "{heading}: {line}");
            columns.iter().cloned().zip(row).collect()
        })
        .collect();
    assert!(!rows.is_empty(), "an empty table: {heading}");
    rows
}
