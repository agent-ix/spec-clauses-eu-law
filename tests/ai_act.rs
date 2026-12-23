//! From when the clauses of the AI Act sets apply (FR-022).

mod support;

use std::collections::BTreeSet;
use std::fs;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{clause_set_files, package, root};

const SETS: [&str; 2] = ["ai-act-2024-1689", "ai-act-2024-1689-annex-iv"];
const ANNEX_III: &str = "AI systems that are high-risk under Article 6(2) and Annex III";
const ANNEX_I: &str = "AI systems that are high-risk under Article 6(1) and Annex I";
const ALL_SYSTEMS: &str = "All high-risk AI systems";

/// The clauses that Article 113 gives no later date: they are outside
/// Chapter III, Sections 1 to 3.
const GENERAL_DATE: [&str; 4] = ["art-43", "art-47", "art-72", "art-73"];

/// The AI Act clause set with this id.
fn set(id: &str) -> Value {
    let (file, _) = clause_set_files()
        .into_iter()
        .find(|(_, key)| key == &format!("eu/{id}@2026-07-27"))
        .expect("AI Act clause set");
    let text = fs::read_to_string(package().join("clauses").join(file)).expect("clause set");
    serde_json::from_str(&text).expect("clause set JSON")
}

fn clause_ids(set: &Value) -> Vec<&str> {
    set["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .map(|clause| clause["id"].as_str().expect("clause id"))
        .collect()
}

/// Date, systems, citation and clauses as FR-022 gives them for a set.
fn required_dates(set: &Value) -> Vec<Value> {
    let (general, high_risk): (Vec<&str>, Vec<&str>) = clause_ids(set)
        .into_iter()
        .partition(|id| GENERAL_DATE.contains(id));
    let mut dates = vec![
        json!([
            "2027-12-02",
            ANNEX_III,
            "Article 113, third paragraph, point (c)(i)",
            high_risk
        ]),
        json!([
            "2028-08-02",
            ANNEX_I,
            "Article 113, third paragraph, point (c)(ii)",
            high_risk
        ]),
    ];
    if !general.is_empty() {
        dates.push(json!([
            "2026-08-02",
            ALL_SYSTEMS,
            "Article 113, second paragraph",
            general
        ]));
    }
    dates
}

fn held_dates(set: &Value) -> Vec<Value> {
    set["source"]["applicationDates"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|entry| {
            json!([
                entry["date"],
                entry["scope"],
                entry["source"],
                entry["clauses"]
            ])
        })
        .collect()
}

#[test]
#[trace("FR-022-AC-1")]
fn both_sets_hold_the_application_dates_by_scope() {
    for id in SETS {
        let set = set(id);
        assert_eq!(held_dates(&set), required_dates(&set), "{id}");
    }
}

#[test]
#[trace("FR-022-AC-1")]
fn every_clause_has_a_date_for_annex_iii_and_annex_i_systems() {
    for id in SETS {
        let set = set(id);
        for scope in [ANNEX_III, ANNEX_I] {
            let dated: BTreeSet<&str> = set["source"]["applicationDates"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|entry| entry["scope"] == scope || entry["scope"] == ALL_SYSTEMS)
                .flat_map(|entry| entry["clauses"].as_array().expect("clauses of a date"))
                .filter_map(Value::as_str)
                .collect();
            assert_eq!(
                dated,
                clause_ids(&set).into_iter().collect(),
                "{id}: {scope}"
            );
        }
    }
}

#[test]
#[trace("FR-022-AC-2")]
fn a_missing_changed_or_uncited_date_is_noticed() {
    for id in SETS {
        let set = set(id);
        let count = held_dates(&set).len();
        assert!(count >= 2, "{id}: {count} dates");
        for index in 0..count {
            let mut missing = set.clone();
            missing["source"]["applicationDates"]
                .as_array_mut()
                .expect("dates")
                .remove(index);
            let mut changed = set.clone();
            changed["source"]["applicationDates"][index]["date"] = json!("2027-08-02");
            let mut uncited = set.clone();
            uncited["source"]["applicationDates"][index]["source"] = json!("");
            for copy in [missing, changed, uncited] {
                assert_ne!(held_dates(&copy), required_dates(&copy), "{id}: {index}");
            }
        }
    }
}

#[test]
#[trace("FR-022-AC-2")]
fn no_date_decides_the_applicability_of_a_clause() {
    for id in SETS {
        let set = set(id);
        let dimensions = set["classificationDimensions"]
            .as_object()
            .expect("dimensions");
        assert!(!dimensions.keys().any(|name| name.contains("date")));
        for clause in set["clauses"].as_array().expect("clauses") {
            let expression = clause["applicability"].to_string();
            assert!(!expression.contains("202"), "{id}: {expression}");
        }
    }
}

/// The text with each run of white space as one space.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
#[trace("FR-022-AC-3")]
fn readme_and_submission_description_show_the_dates() {
    let readme = fs::read_to_string(root().join("README.md")).expect("README");
    let section = readme
        .split("### AI Act high-risk obligations\n")
        .nth(1)
        .and_then(|rest| rest.split("\n### ").next())
        .expect("README section on the AI Act");
    let profile = fs::read_to_string(package().join("submissions/eu-ai-act-annex-iv.yaml"))
        .expect("AI Act submission profile");
    let description = profile
        .split("\ndescription: ")
        .nth(1)
        .and_then(|rest| rest.split("\nsections:").next())
        .expect("description");
    for (place, text) in [("README", section), ("submission profile", description)] {
        let text = one_line(text);
        for phrase in [
            "from 2 December 2027 for systems that are high-risk under Article 6(2) and Annex III",
            "from 2 August 2028 for systems that are high-risk under Article 6(1) and Annex I",
        ] {
            assert!(text.contains(phrase), "{place}: no {phrase:?}");
        }
    }
    let general = section
        .lines()
        .find(|line| line.contains("2 August 2026"))
        .expect("README line with the general date");
    for id in GENERAL_DATE {
        assert!(general.contains(id), "no {id} in {general}");
    }
}

#[test]
#[trace("FR-022-AC-4")]
fn both_sets_state_the_exceptions_with_their_citations() {
    for id in SETS {
        let set = set(id);
        let exceptions = set["source"]["applicationExceptions"]
            .as_array()
            .unwrap_or_else(|| panic!("{id}: no exceptions"));
        let cited: Vec<&Value> = exceptions.iter().map(|entry| &entry["source"]).collect();
        assert_eq!(
            cited,
            ["Article 111(1)", "Article 111(2)", "Article 2(2)"],
            "{id}"
        );
        for (entry, words) in exceptions.iter().zip([
            &["Annex X", "2 August 2027", "31 December 2030"][..],
            &["significant changes", "public authorities", "2 August 2030"],
            &["Section B of Annex I", "do not apply"],
        ]) {
            let text = entry["text"].as_str().expect("text of an exception");
            for word in words {
                assert!(text.contains(word), "{id}: no {word:?} in {text:?}");
            }
        }
    }
}
