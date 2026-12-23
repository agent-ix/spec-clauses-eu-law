//! From when the clauses of the AI Act sets apply (FR-022).

mod support;

use std::collections::BTreeSet;
use std::fs;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{clause_set_files, package, root};

const SETS: [&str; 2] = ["ai-act-2024-1689", "ai-act-2024-1689-annex-iv"];
const ANNEX_III: &str = "AI systems that are high-risk under Article 6(2) and Annex III";
const ANNEX_I: &str = "AI systems that are high-risk under Article 6(1) and Annex I, Section A";
const ALL_SYSTEMS: &str = "All high-risk AI systems; the duties take effect only from 2 December 2027 (Annex III) or 2 August 2028 (Annex I, Section A), because no system is high-risk before";
/// The limit of the general date: Article 6 applies only from then.
const LIMIT: &str =
    "take effect only from 2 December 2027 (Annex III) or 2 August 2028 (Annex I, Section A)";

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

/// The README section on the AI Act sets.
fn readme_section() -> String {
    fs::read_to_string(root().join("README.md"))
        .expect("README")
        .split("### AI Act high-risk obligations\n")
        .nth(1)
        .and_then(|rest| rest.split("\n### ").next())
        .expect("README section on the AI Act")
        .to_owned()
}

/// The description of the submission profile, on one line.
fn description() -> String {
    let profile = fs::read_to_string(package().join("submissions/eu-ai-act-annex-iv.yaml"))
        .expect("AI Act submission profile");
    let description = profile
        .split("\ndescription: ")
        .nth(1)
        .and_then(|rest| rest.split("\nsections:").next())
        .expect("description");
    one_line(description)
}

/// The text with each run of white space as one space.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
#[trace("FR-022-AC-3")]
fn readme_and_submission_description_show_the_dates() {
    for (place, text) in [
        ("README", one_line(&readme_section())),
        ("submission profile", description()),
    ] {
        for phrase in [
            "from 2 December 2027 for systems that are high-risk under Article 6(2) and Annex III",
            "from 2 August 2028 for systems that are high-risk under Article 6(1) and Annex I, Section A",
            "do not apply to a system that is high-risk through a product in Section B of Annex I",
        ] {
            assert!(text.contains(phrase), "{place}: no {phrase:?}");
        }
    }
    let section = one_line(&readme_section());
    for phrase in [
        "`art-43`, `art-47`, `art-72` and `art-73` no later date than the general one, 2 August 2026",
        "Regulation (EU) 2026/1744 moved machinery (Regulation (EU) 2023/1230) into Section B",
        "in the supply of electricity, is in Annex III, point 2. Its date is 2 December 2027",
        "only if its design changes significantly",
        "for use by public authorities must comply by 2 August 2030 in any case",
        "2 August 2027 must comply by 31 December 2030",
    ] {
        assert!(section.contains(phrase), "no {phrase:?}");
    }
}

/// Whether a record of the general date says from when its duties take effect.
fn states_the_limit(record: &Value) -> bool {
    let text = |member: &str| record[member].as_str().unwrap_or_default().to_owned();
    text("scope").contains(LIMIT)
        && text("provisions").contains(
            "The classification rules of Article 6, which make a system high-risk, apply from the two dates of point (c)",
        )
}

#[test]
#[trace("FR-022-AC-5")]
fn the_general_date_is_shown_with_its_limit() {
    let set = set(SETS[0]);
    let record = set["source"]["applicationDates"]
        .as_array()
        .expect("dates")
        .iter()
        .find(|entry| entry["date"] == "2026-08-02")
        .expect("record of the general date");
    assert!(states_the_limit(record), "{record}");
    for (member, unlimited) in [
        ("scope", "All high-risk AI systems"),
        (
            "provisions",
            "Chapter III, Section 5, and Chapter IX, for which Article 113 gives no later date.",
        ),
    ] {
        let mut copy = record.clone();
        copy[member] = json!(unlimited);
        assert!(!states_the_limit(&copy), "{member}");
    }
    let spec = fs::read_to_string(root().join("spec/spec.md")).expect("spec.md");
    for (place, text) in [("README", readme_section()), ("spec.md", spec)] {
        assert!(one_line(&text).contains(LIMIT), "{place}");
    }
}

/// The duties that the sets leave out, as the README names them, with the
/// words of their date.
const LEFT_OUT: [(&str, &str); 14] = [
    ("Article 4", "2 February 2025"),
    ("Article 5", "2 February 2025"),
    ("Article 52(1)", "2 August 2025"),
    ("Articles 53 to 55", "2 August 2025"),
    ("Article 4a", "27 July 2026"),
    ("Article 50", "2 August 2026"),
    ("Articles 6(4) and 49(2)", "2 December 2027"),
    ("Article 8", "as `art-9`"),
    ("Article 21", "as `art-9`"),
    ("Article 22", "as `art-9`"),
    ("Articles 23 to 25", "as `art-9`"),
    ("Article 27", "2 December 2027"),
    ("Article 48", "as `art-47`"),
    ("Articles 49(1), 49(3), 71 and 86", "2 December 2027"),
];

#[test]
#[trace("FR-022-AC-6")]
fn the_duties_that_the_sets_leave_out_are_named_with_their_dates() {
    let section = readme_section();
    assert!(section.contains("The two sets are a selection"));
    for (articles, date) in LEFT_OUT {
        let row = section
            .lines()
            .find(|line| line.starts_with(&format!("| {articles} |")))
            .unwrap_or_else(|| panic!("no row for {articles}"));
        assert!(row.contains(date), "no {date:?} in {row}");
    }
    let section = one_line(&section);
    for articles in [
        "Article 41(5)",
        "Article 44(3)",
        "Article 46(2)",
        "Articles 57 to 61",
        "Articles 74 to 77",
        "Article 78(3)",
        "79 to 83",
        "Articles 91 to 93",
    ] {
        assert!(section.contains(articles), "no {articles}");
    }
    for rule in [
        "report serious incidents to the AI Office (Article 75(1a))",
        "These rules apply from 2 August 2026, Article 78 from 2 August 2025.",
        "Where they concern only high-risk systems, they take effect with the dates above.",
        "Articles 41(5), 79 and 91 to 93 also bind without a high-risk system",
    ] {
        assert!(section.contains(rule), "no {rule:?}");
    }
    let description = description();
    for words in ["selection", "Article 4 ", "Article 5 ", "Article 50 "] {
        assert!(description.contains(words), "no {words:?}");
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
