//! The transition of Article 120 of the MDR (FR-037).

mod support;

use std::fs;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{package, root};

/// Source, date and words of each record, written by hand from Article 120 of
/// the consolidated text of 19 July 2026.
const ARTICLE_120: [(&str, Option<&str>, &[&str]); 8] = [
    (
        "Article 120(2)",
        None,
        &[
            "25 May 2017",
            "26 May 2021",
            "20 March 2023",
            "Article 59(1)",
            "Article 97(1)",
        ],
    ),
    (
        "Article 120(3a)(a)",
        Some("2027-12-31"),
        &[
            "Class III",
            "class IIb implantable",
            "sutures",
            "connectors",
        ],
    ),
    (
        "Article 120(3a)(b)",
        Some("2028-12-31"),
        &[
            "other class IIb",
            "class IIa",
            "class I devices",
            "sterile",
            "measuring",
        ],
    ),
    (
        "Article 120(3b)",
        Some("2028-12-31"),
        &["no notified body", "26 May 2021"],
    ),
    (
        "Article 120(3c)",
        None,
        &[
            "still complies with the Directive",
            "significant change",
            "unacceptable risk",
            "Article 10(9)",
            "26 May 2024",
            "26 September 2024",
        ],
    ),
    (
        "Article 120(3d)",
        None,
        &[
            "post-market surveillance",
            "market surveillance",
            "vigilance",
            "registration",
        ],
    ),
    (
        "Article 120(3f)",
        Some("2026-05-26"),
        &["custom-made implantable", "26 September 2024"],
    ),
    ("Article 120(13)", None, &["Article 10a"]),
];

/// The words that a reader of the README or of a generated package needs.
const SHOWN: [&str; 14] = [
    "31 December 2027",
    "31 December 2028",
    "class III",
    "class IIb implantable",
    "class IIa",
    "no notified body",
    "significant change",
    "unacceptable risk",
    "quality management system",
    "26 May 2024",
    "26 September 2024",
    "post-market surveillance",
    "vigilance",
    "registration",
];

/// The statement that keeps a reader from taking the clauses as due today.
const NOT_YET: &str = "does not yet have to meet the clauses";

fn records() -> Vec<Value> {
    let text = fs::read_to_string(package().join("clauses/eu-mdr-2017-745-2026-07-19.json"))
        .expect("MDR set");
    let set: Value = serde_json::from_str(&text).expect("MDR set JSON");
    set["source"]["applicationExceptions"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

fn dated(records: &[Value]) -> Vec<Value> {
    records
        .iter()
        .map(|record| json!([record["source"], record["date"]]))
        .collect()
}

fn required() -> Vec<Value> {
    ARTICLE_120
        .iter()
        .map(|(source, date, _)| json!([source, date]))
        .collect()
}

#[test]
#[trace("FR-037-AC-1")]
fn the_set_records_the_dates_of_article_120() {
    let records = records();
    assert_eq!(dated(&records), required());
    for (record, (source, _, words)) in records.iter().zip(ARTICLE_120) {
        let text = record["text"].as_str().expect("text of a record");
        for word in words {
            assert!(text.contains(word), "{source}: no {word:?} in {text:?}");
        }
    }
}

#[test]
#[trace("FR-037-AC-1")]
fn a_missing_or_changed_date_is_noticed() {
    let records = records();
    assert!(!records.is_empty());
    for index in 0..records.len() {
        let mut missing = records.clone();
        missing.remove(index);
        let mut changed = records.clone();
        changed[index]["date"] = json!("2030-01-01");
        for copy in [missing, changed] {
            assert_ne!(dated(&copy), required(), "{index}");
        }
    }
}

/// The text with each run of white space as one space.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn readme_section() -> String {
    let readme = fs::read_to_string(root().join("README.md")).expect("README");
    let section = readme
        .split("### MDR (Regulation 2017/745)\n")
        .nth(1)
        .and_then(|rest| rest.split("\n### ").next())
        .expect("README section on the MDR");
    one_line(section)
}

fn description(profile: &str) -> String {
    let text = fs::read_to_string(package().join("submissions").join(profile)).expect("profile");
    one_line(
        text.split("\ndescription: ")
            .nth(1)
            .and_then(|rest| rest.split("\nsections:").next())
            .expect("description"),
    )
}

#[test]
#[trace("FR-037-AC-2")]
fn readme_and_both_profile_descriptions_show_the_transition() {
    let section = readme_section();
    for (place, text) in [
        ("README", section.clone()),
        ("eu-mdr-software", description("eu-mdr-software.yaml")),
        (
            "eu-mdr-annex-ii-iii",
            description("eu-mdr-annex-ii-iii.yaml"),
        ),
    ] {
        for words in SHOWN.into_iter().chain([NOT_YET]) {
            assert!(text.contains(words), "{place}: no {words:?}");
        }
    }
    assert!(section.contains("An evaluation does not show the transition"));
}
