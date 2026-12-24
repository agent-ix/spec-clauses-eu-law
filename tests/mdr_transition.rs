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

const PROFILES: [&str; 2] = ["eu-mdr-software.yaml", "eu-mdr-annex-ii-iii.yaml"];

/// What the README says, each date with its devices and each condition.
const README: [&str; 12] = [
    "until 31 December 2027: class III devices, and class IIb implantable devices except sutures, staples, dental fillings, dental braces, tooth crowns, screws, wedges, plates, wires, pins, clips and connectors;",
    "until 31 December 2028: the other class IIb devices, class IIa devices, and class I devices placed on the market sterile or with a measuring function.",
    "Until 31 December 2028 this also holds for a device that needed no notified body under Directive 93/42/EEC, needs one under the MDR, and had its declaration of conformity drawn up before 26 May 2021.",
    "Such a device does not yet have to meet the clauses",
    "it still complies with the Directive;",
    "it has no significant change in design or intended purpose;",
    "it presents no unacceptable risk",
    "a quality management system under Article 10(9) was in place by 26 May 2024;",
    "a formal application to a notified body was lodged by 26 May 2024, and a written agreement with it was signed by 26 September 2024",
    "post-market surveillance, market surveillance, vigilance, and registration of economic operators and of devices (Article 120(3d))",
    "These MDR duties apply to such a device anyway",
    "An evaluation does not show the transition",
];

/// What each submission profile description says.
const DESCRIPTION: [&str; 10] = [
    "until 31 December 2027 (class III, and class IIb implantable devices with the exceptions of Article 120(3a))",
    "or 31 December 2028 (other class IIb, class IIa, and class I devices that are sterile or have a measuring function)",
    "until 31 December 2028, a device that needed no notified body under Directive 93/42/EEC and needs one now",
    "does not yet have to meet the clauses",
    "it still complies with the Directive,",
    "has no significant change in design or intended purpose and presents no unacceptable risk;",
    "a quality management system was in place by 26 May 2024;",
    "an application to a notified body was lodged by 26 May 2024",
    "with a written agreement signed by 26 September 2024",
    "The MDR duties on post-market surveillance, market surveillance, vigilance and registration apply to it anyway.",
];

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

/// The text with each run of white space as one space, without bold marks.
fn one_line(text: &str) -> String {
    text.replace("**", "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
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

/// The statements of `required` that `text` does not make.
fn missing<'a>(text: &str, required: &[&'a str]) -> Vec<&'a str> {
    required
        .iter()
        .copied()
        .filter(|statement| !text.contains(statement))
        .collect()
}

#[test]
#[trace("FR-037-AC-2")]
fn readme_and_both_profile_descriptions_show_the_transition() {
    assert_eq!(missing(&readme_section(), &README), Vec::<&str>::new());
    for profile in PROFILES {
        assert_eq!(
            missing(&description(profile), &DESCRIPTION),
            Vec::<&str>::new(),
            "{profile}"
        );
    }
}

#[test]
#[trace("FR-037-AC-2")]
fn swapped_dates_or_a_dropped_condition_or_limit_is_noticed() {
    let places = [
        (readme_section(), &README[..]),
        (description(PROFILES[0]), &DESCRIPTION[..]),
        (description(PROFILES[1]), &DESCRIPTION[..]),
    ];
    for (text, required) in places {
        let swapped = text
            .replace("31 December 2027", "31 December 2029")
            .replace("31 December 2028", "31 December 2027")
            .replace("31 December 2029", "31 December 2028");
        assert!(!missing(&swapped, required).is_empty(), "swapped dates");
        for dropped in ["complies with the Directive", "sterile", "measuring"] {
            let changed = text.replace(dropped, "");
            assert_ne!(changed, text, "no {dropped:?} to drop");
            assert!(!missing(&changed, required).is_empty(), "{dropped}");
        }
    }
}
