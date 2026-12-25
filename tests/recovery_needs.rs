//! FR-039: the parts of a recovery drill that each clause needs.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use ix_trace_rs::trace;
use serde_json::Value;

/// Clause set, clause and output, with the facts.
type Needs = BTreeMap<[String; 3], BTreeSet<String>>;

fn text(value: &Value) -> String {
    value.as_str().expect("text").to_owned()
}

fn names(cell: &str) -> Vec<String> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// Every declared need of a drill, and whether its output is expected.
fn declared() -> (Needs, bool) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("spec_clauses_eu_law/clauses");
    let mut found = Needs::new();
    let mut expected = true;
    for file in fs::read_dir(folder).expect("the clause sets") {
        let path = file.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        let set: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).expect("JSON");
        for clause in set["clauses"].as_array().unwrap() {
            for (output, kinds) in clause["needs"].as_object().into_iter().flatten() {
                let Some(facts) = kinds.get("recovery-drill") else {
                    continue;
                };
                expected &= clause["expectedOutputs"]
                    .as_array()
                    .is_some_and(|all| all.iter().any(|name| name == output));
                found.insert(
                    [text(&set["id"]), text(&clause["id"]), output.clone()],
                    facts.as_array().unwrap().iter().map(text).collect(),
                );
            }
        }
    }
    (found, expected)
}

#[trace("FR-039-AC-1")]
#[test]
fn the_recovery_clauses_need_what_the_requirement_lists() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("spec/functional/FR-039-recovery-clauses-need-a-drill.md");
    let mut listed = Needs::new();
    for row in fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("| `"))
    {
        let cells: Vec<Vec<String>> = row.split('|').skip(1).map(names).collect();
        for clause in &cells[3] {
            let key = [&cells[0][0], clause, &cells[1][0]].map(String::clone);
            assert!(listed
                .insert(key, cells[2].iter().cloned().collect())
                .is_none());
        }
    }
    assert_eq!(listed.len(), 3);
    assert_eq!(declared().0, listed);
}

#[trace("FR-039-AC-2")]
#[test]
fn every_need_is_of_an_expected_output_and_asks_for_a_passed_restore() {
    let (needs, expected) = declared();
    assert!(expected);
    assert!(needs.values().all(|facts| facts.contains("timed_restore")));
}
