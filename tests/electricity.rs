//! The electricity cybersecurity set (FR-029): its clauses and deadlines, the
//! reports of Article 38 as data, and the scope that names what it leaves out.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{Query, clause_set_files, evaluate, files, fixtures, package, root};

const SET: &str = "eu/electricity-cybersecurity-2024-1366";
const SET_ID: &str = "electricity-cybersecurity-2024-1366";
const PROFILE: &str = "eu-electricity-cybersecurity.yaml";
const CHANGES: &str = "## Changes to clause sets";

const CYCLE: &str = "every three years";
const REPORT: &str = "within 12 months after the notification under Article 24(6)";
const NONE: &str = "Deadline: none";
/// The first cycle follows from the period of the report of Article 27.
/// Its phases are those whose results the report holds.
const FIRST_PHASES: &str = "in the first cycle, context, assessment and treatment are done in time for the report of Article 27";
const FIRST_CYCLE: &str = "the report of Article 27, which is due within 12 months after the notification under Article 24(6)";
const PROCUREMENT: [&str; 2] = [
    "six months or more after the minimum and advanced controls of Article 29 were adopted or updated",
    "Article 33(5)",
];

/// What the report of Article 38(3) holds, one entry for each paragraph named.
const ATTACK_CONTENTS: [&str; 4] = [
    // Article 38(3)
    "The relevant information on the reportable cyber-attack",
    // Article 38(7), points (a) and (b)(i)
    "A statement that the information is submitted under Regulation (EU) 2024/1366 and concerns a reportable cyber-attack",
    // Article 38(7), point (c)
    "The level of the attack on the classification scale and the information behind it, at least the criticality",
    // Article 38(9)
    "Where sharing it further could lead to a cyber-attack, which information only the competent authority or the CSIRT may receive",
];

/// What the report of Article 38(6) holds.
const THREAT_CONTENTS: [&str; 3] = [
    // Article 38(6)
    "Any information on the reportable cyber threat that may have a cross-border effect",
    // Article 38(7), points (a) and (b)(iii)
    "A statement that the information is submitted under Regulation (EU) 2024/1366 and concerns a reportable cyber threat",
    // Article 38(9)
    "Where sharing it further could lead to a cyber-attack, which information only the competent authority or the CSIRT may receive",
];

/// Each clause of the set with the words its `Deadline:` sentence must hold.
const DEADLINES: [(&str, &[&str]); 23] = [
    ("art-26(1)", &[CYCLE, FIRST_PHASES, FIRST_CYCLE]),
    ("art-26(2)", &[CYCLE, FIRST_PHASES, FIRST_CYCLE]),
    ("art-26(3)", &[CYCLE, FIRST_CYCLE]),
    ("art-26(4)", &[CYCLE, FIRST_CYCLE]),
    ("art-26(5)", &[CYCLE, FIRST_CYCLE]),
    (
        "art-26(6)",
        &[CYCLE, "the Regulation sets no date for the first decision"],
    ),
    ("art-26(7)", &[NONE, CYCLE, FIRST_CYCLE]),
    ("art-27", &[REPORT, CYCLE]),
    ("art-27(3)", &[REPORT, CYCLE]),
    (
        "art-28(2)",
        &[
            "12 months",
            "each update",
            "mitigation plan of Article 26(5)",
            "Article 29(6)",
        ],
    ),
    (
        "art-28(3)",
        &[
            "12 months",
            "each update",
            "mitigation plan of Article 26(5)",
            "Article 29(6)",
        ],
    ),
    ("art-32(1)", &["within 24 months", "Article 24(6)", CYCLE]),
    ("art-32(2)", &["within 24 months", "Article 24(6)", CYCLE]),
    ("art-33(2)", &PROCUREMENT),
    ("art-33(3)", &PROCUREMENT),
    ("art-33(4)", &PROCUREMENT),
    ("art-35(1)", &[NONE]),
    ("art-38(1)", &[NONE, CYCLE, FIRST_CYCLE]),
    ("art-38(3)", &["without undue delay", "four hours"]),
    ("art-38(4)", &[NONE, "four hours"]),
    ("art-38(6)", &["without undue delay", "no number of hours"]),
    ("art-38(7)", &["with each submission"]),
    ("art-38(9)", &["with each submission"]),
];

/// The omitted paragraphs, by article, that put a duty on an entity of
/// Article 2(1). Read from the source; a duty on request counts.
const BINDING_OMISSIONS: [(u8, &[u8]); 33] = [
    (2, &[6]),
    (6, &[1, 4, 5, 6]),
    (7, &[6]),
    (8, &[1, 2, 7, 9, 10, 11]),
    (9, &[1, 2, 3]),
    (11, &[3]),
    (12, &[1, 6]),
    (14, &[1, 2]),
    (15, &[1, 2, 3]),
    (16, &[1, 3]),
    (18, &[1, 2, 3, 4, 5]),
    (19, &[1, 2, 3, 4, 5]),
    (21, &[1, 2, 3, 4]),
    (22, &[1, 2, 3, 4]),
    (23, &[1, 2, 3, 4]),
    (24, &[1, 2, 5]),
    (29, &[1, 2, 3, 4, 5, 6]),
    (30, &[3]),
    (31, &[1, 2, 3, 4, 5]),
    (33, &[1, 6]),
    (34, &[1, 2, 3]),
    (35, &[2, 3, 4]),
    (36, &[2]),
    (37, &[1, 8, 9, 10, 11]),
    (39, &[1, 2, 3]),
    (40, &[4]),
    (41, &[5, 6, 8, 9, 10, 13, 14, 15, 16]),
    (43, &[1, 2, 4, 5]),
    (44, &[1, 3, 6]),
    (45, &[1, 2, 3, 4]),
    (46, &[1, 2, 3, 4, 5, 6, 7]),
    (47, &[1, 2, 4, 5, 6, 8]),
    (48, &[1, 2, 4, 6, 7, 8, 9, 10]),
];

/// The electricity set and its file name, found by its id.
fn set() -> (String, Value) {
    let (file, _) = clause_set_files()
        .into_iter()
        .find(|(_, key)| key.starts_with(&format!("{SET}@")))
        .expect("electricity clause set");
    let text = fs::read_to_string(package().join("clauses").join(&file)).expect("clause set");
    (file, serde_json::from_str(&text).expect("clause set JSON"))
}

fn clauses(set: &Value) -> &[Value] {
    set["clauses"].as_array().expect("clauses")
}

fn clause_ids(set: &Value) -> Vec<&str> {
    clauses(set)
        .iter()
        .map(|clause| clause["id"].as_str().expect("clause id"))
        .collect()
}

/// A text member, or nothing when the set does not have it.
fn text<'a>(value: &'a Value, member: &str) -> &'a str {
    value[member].as_str().unwrap_or_default()
}

fn strings<'a>(value: &'a Value, member: &str) -> Vec<&'a str> {
    value[member]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

fn omissions(set: &Value) -> &[Value] {
    set["scope"]["omissions"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
}

fn source_ids() -> BTreeSet<String> {
    let path = root().join("tests/data/clause-source-ids/eu-electricity-2024-1366.txt");
    let list = fs::read_to_string(&path).expect("ids of the source");
    assert!(list.contains("# Origin: ") && list.contains("# Read: "));
    let mut ids = BTreeSet::new();
    for line in list.lines().filter(|line| !line.starts_with('#')) {
        assert!(ids.insert(line.to_owned()), "{line} is listed twice");
    }
    ids
}

/// Every difference between the ids of the source and the set with its stated
/// omissions. Empty when each id is accounted for once.
fn unaccounted(set: &Value) -> Vec<String> {
    let source = source_ids();
    let held = clause_ids(set);
    let mut seen = BTreeMap::new();
    for id in &held {
        *seen.entry((*id).to_owned()).or_insert(0) += 1;
    }
    let mut errors = Vec::new();
    for omission in omissions(set) {
        for id in strings(omission, "ids") {
            *seen.entry(id.to_owned()).or_insert(0) += 1;
        }
        for id in strings(omission, "heldBy") {
            if !held.contains(&id) {
                errors.push(format!("heldBy names {id}, which is no clause"));
            }
        }
    }
    for (id, count) in &seen {
        if *count != 1 {
            errors.push(format!("{id} is stated {count} times"));
        }
        if !source.contains(id) {
            errors.push(format!("{id} is no id of the source"));
        }
    }
    for id in source.iter().filter(|id| !seen.contains_key(*id)) {
        errors.push(format!("{id} is neither a clause nor a stated omission"));
    }
    if set["scope"]["comparison"]["sourceIds"].as_u64() != u64::try_from(source.len()).ok() {
        errors.push(format!("sourceIds is not {}", source.len()));
    }
    errors
}

/// The outcome of each clause for one context.
fn outcomes(version: &str, context: &[&str]) -> BTreeMap<String, String> {
    let context = context.iter().map(|entry| (*entry).to_owned()).collect();
    let result = evaluate(
        &package(),
        &Query::parse(&format!("{SET}@{version}"), context),
    );
    assert!(result.success, "{}", result.text);
    result
        .stdout
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            (cells[0].to_owned(), cells[2].to_owned())
        })
        .collect()
}

#[test]
#[trace("FR-029-AC-8")]
fn the_set_holds_the_required_clauses_and_each_states_its_deadline() {
    let (_, set) = set();
    let required: Vec<&str> = DEADLINES.iter().map(|(id, _)| *id).collect();
    assert_eq!(clause_ids(&set), required);
    let mut errors = Vec::new();
    for (clause, (id, words)) in clauses(&set).iter().zip(DEADLINES) {
        let sentences: Vec<&str> = text(clause, "text")
            .split_inclusive(". ")
            .filter(|sentence| sentence.starts_with("Deadline: "))
            .collect();
        if sentences.len() != 1 {
            errors.push(format!("{id}: {} deadline sentences", sentences.len()));
        }
        for word in words {
            if !sentences.concat().contains(word) {
                errors.push(format!("{id}: no {word:?} in {sentences:?}"));
            }
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[trace("FR-029-AC-9")]
fn article_38_binds_every_identified_entity() {
    let (_, set) = set();
    let version = text(&set, "version");
    for (context, expected) in [
        (vec!["entity_impact=high"], "binding"),
        (vec!["entity_impact=critical"], "binding"),
        (vec!["entity_impact=other"], "not_binding"),
        (vec![], "unresolved"),
    ] {
        let outcomes = outcomes(version, &context);
        for id in [
            "art-38(1)",
            "art-38(3)",
            "art-38(4)",
            "art-38(6)",
            "art-38(7)",
            "art-38(9)",
        ] {
            assert_eq!(
                outcomes.get(id).map(String::as_str),
                Some(expected),
                "{id} with {context:?}"
            );
        }
    }
}

#[test]
#[trace("FR-029-AC-9")]
fn the_four_hour_clause_names_trigger_recipients_and_later_reports() {
    let (_, set) = set();
    let report = clauses(&set)
        .iter()
        .find(|clause| clause["id"] == "art-38(3)")
        .expect("a clause for Article 38(3)");
    for words in [
        "its CSIRTs and its competent authority",
        "`high` or `critical`",
        "Article 37(8)",
        "without undue delay",
        "four hours",
        "no interim or final report",
        "Article 23 of Directive (EU) 2022/2555",
        "Article 38(8)",
    ] {
        assert!(text(report, "text").contains(words), "no {words:?}");
    }
}

#[test]
#[trace("FR-029-AC-3")]
fn advanced_controls_bind_only_a_critical_impact_entity() {
    let (_, set) = set();
    let version = text(&set, "version");
    for (impact, minimum, advanced) in [
        ("entity_impact=high", "binding", "not_binding"),
        ("entity_impact=critical", "binding", "binding"),
    ] {
        let outcomes = outcomes(version, &[impact]);
        assert_eq!(outcomes.get("art-28(2)").map(String::as_str), Some(minimum));
        assert_eq!(
            outcomes.get("art-28(3)").map(String::as_str),
            Some(advanced)
        );
    }
}

#[test]
#[trace("FR-029-AC-10")]
fn the_reports_of_article_38_are_data_for_a_reporting_clock() {
    let (_, set) = set();
    assert_eq!(
        text(&set, "reportingObligationSchema"),
        "reporting-packs/v1"
    );
    let records: Vec<(&str, &Value)> = clauses(&set)
        .iter()
        .flat_map(|clause| {
            clause["reportingObligations"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|record| (text(clause, "id"), record))
        })
        .collect();
    let summary: Vec<Value> = records
        .iter()
        .map(|(id, record)| {
            json!([
                id,
                record["regime"],
                record["stage"],
                record["deadline"],
                record["recipient"],
                record["recipientKinds"],
                record["citations"]
            ])
        })
        .collect();
    assert_eq!(
        summary,
        [
            json!([
                "art-38(3)",
                "eu-electricity-cyber-attack",
                "EU electricity cyber-attack report to the CSIRTs",
                {"kind": "determination_hours", "hours": 4},
                "The entity's CSIRTs",
                ["authority", "regulator"],
                ["Article 38(3)", "Article 38(4)", "Article 38(7)", "Article 38(8)", "Article 38(9)"]
            ]),
            json!([
                "art-38(3)",
                "eu-electricity-cyber-attack",
                "EU electricity cyber-attack report to the competent authority",
                {"kind": "determination_hours", "hours": 4},
                "The entity's competent authority for Regulation (EU) 2024/1366",
                ["authority", "regulator"],
                ["Article 38(3)", "Article 38(4)", "Article 38(7)", "Article 38(8)", "Article 38(9)"]
            ]),
            json!([
                "art-38(6)",
                "eu-electricity-cyber-threat",
                "EU electricity cyber-threat information",
                {"kind": "no_deadline"},
                "The entity's CSIRTs",
                ["authority", "regulator"],
                ["Article 38(6)", "Article 38(7)", "Article 38(9)"]
            ]),
        ]
    );
    // The members that FR-051 of spec-objects-security allows and these need.
    for (id, record) in records {
        let members: BTreeSet<&str> = record
            .as_object()
            .expect("reporting obligation")
            .keys()
            .map(String::as_str)
            .collect();
        let expected = [
            "citations",
            "contents",
            "deadline",
            "note",
            "recipient",
            "recipientKinds",
            "regime",
            "stage",
        ];
        assert_eq!(members, BTreeSet::from(expected), "{id}");
        let contents: &[&str] = if id == "art-38(3)" {
            &ATTACK_CONTENTS
        } else {
            &THREAT_CONTENTS
        };
        assert_eq!(strings(record, "contents"), contents, "{id}: contents");
        assert!(
            text(record, "note").contains("without undue delay"),
            "{id}: note"
        );
    }
}

#[test]
#[trace("FR-029-AC-11")]
fn every_paragraph_is_a_clause_or_a_stated_omission() {
    let errors = unaccounted(&set().1);
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[trace("FR-029-AC-11")]
fn a_set_with_a_clause_removed_is_refused() {
    let (_, set) = set();
    for (index, id) in clause_ids(&set).into_iter().enumerate() {
        let mut copy = set.clone();
        copy["clauses"]
            .as_array_mut()
            .expect("clauses")
            .remove(index);
        let missing = format!("{id} is neither a clause nor a stated omission");
        assert!(unaccounted(&copy).contains(&missing), "{id} can go unseen");
    }
}

#[test]
#[trace("FR-029-AC-11")]
fn the_scope_has_the_members_of_the_shared_format() {
    let (_, set) = set();
    let members = |value: &Value| -> Vec<String> {
        value
            .as_object()
            .map(|object| object.keys().cloned().collect())
            .unwrap_or_default()
    };
    let scope = &set["scope"];
    assert_eq!(
        members(scope).into_iter().collect::<BTreeSet<_>>(),
        ["schema", "selection", "omissions", "comparison"]
            .map(str::to_owned)
            .into()
    );
    assert_eq!(text(scope, "schema"), "clause-pack-scope/v1");
    assert!(text(scope, "selection").contains("Article 24(6)"));
    let comparison = &scope["comparison"];
    assert_eq!(
        members(comparison).into_iter().collect::<BTreeSet<_>>(),
        [
            "status",
            "edition",
            "method",
            "date",
            "comparedBy",
            "sourceIds"
        ]
        .map(str::to_owned)
        .into()
    );
    assert_eq!(text(comparison, "status"), "compared_by_maintainer");
    for omission in omissions(&set) {
        for member in members(omission) {
            assert!(
                ["what", "ids", "reason", "heldBy"].contains(&member.as_str()),
                "{member} in {omission}"
            );
        }
        assert!(!text(omission, "what").is_empty() && !text(omission, "reason").is_empty());
    }
}

#[test]
#[trace("FR-029-AC-12")]
fn a_reason_says_when_an_omitted_paragraph_binds_an_entity() {
    let (_, set) = set();
    let stated: BTreeSet<String> = omissions(&set)
        .iter()
        .filter(|omission| text(omission, "reason").starts_with("Binds "))
        .flat_map(|omission| strings(omission, "ids"))
        .map(str::to_owned)
        .collect();
    let binding: BTreeSet<String> = BINDING_OMISSIONS
        .iter()
        .flat_map(|(article, paragraphs)| {
            paragraphs
                .iter()
                .map(move |paragraph| format!("art-{article}({paragraph})"))
        })
        .collect();
    assert_eq!(stated, binding);
}

#[test]
#[trace("FR-029-AC-4")]
fn the_submission_places_every_clause_once() {
    let (_, set) = set();
    let submission = fs::read_to_string(package().join("submissions").join(PROFILE))
        .expect("electricity submission profile");
    let mut placed: Vec<&str> = submission
        .lines()
        .filter_map(|line| line.trim().strip_prefix("ids: ["))
        .filter_map(|line| line.strip_suffix(']'))
        .flat_map(|ids| ids.split(", "))
        .map(|id| id.trim_matches('"'))
        .collect();
    placed.sort_unstable();
    let mut held = clause_ids(&set);
    held.sort_unstable();
    assert_eq!(placed, held);
}

/// The text with each run of white space as one space.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The omissions that put a duty on an entity and that no clause holds, as
/// `what` names them.
fn omitted_duties(set: &Value) -> Vec<&str> {
    omissions(set)
        .iter()
        .filter(|omission| text(omission, "reason").starts_with("Binds "))
        .filter(|omission| strings(omission, "heldBy").is_empty())
        .map(|omission| text(omission, "what"))
        .collect()
}

/// What follows each mention of exactly this reference in `place`. A longer
/// reference is no mention: `Article 4(1)` does not name `Article 4`.
fn mentions<'a>(place: &'a str, reference: &str) -> Vec<&'a str> {
    place
        .match_indices(reference)
        .map(|(at, _)| &place[at + reference.len()..])
        .filter(|rest| {
            !rest.starts_with(|c: char| c.is_ascii_digit() || c == '(')
                && !rest.starts_with(" to (")
                && !rest.starts_with(" and (")
                && !rest.starts_with(", (")
        })
        .collect()
}

/// The words that describe a mention: in brackets after it or in the next cell
/// of its table row. Empty when it has none.
fn label(rest: &str) -> &str {
    let (words, ends) = match (rest.strip_prefix(" ("), rest.strip_prefix(" | ")) {
        (Some(words), _) => (words, [");", ")."]),
        (_, Some(words)) => (words, [" |", " |"]),
        _ => return "",
    };
    let end = ends.iter().filter_map(|end| words.find(end)).min();
    &words[..end.unwrap_or(words.len())]
}

/// The start of a reason that limits a duty, and the words of that limit.
const LIMITS: [(&str, &str); 7] = [
    (
        "Binds every critical-impact entity",
        "only critical-impact entities",
    ),
    (
        "Binds a high-impact or critical-impact entity without an establishment in the Union",
        "only an entity without an establishment in the Union",
    ),
    ("Binds an entity on request", "on request"),
    (
        "Binds a reporting entity on request",
        "only an entity that reported an attack, on request",
    ),
    (
        "Binds critical service providers on request",
        "only critical service providers, on request",
    ),
    (
        "Binds the organiser of an exercise",
        "only the organiser of an exercise",
    ),
    (
        "Binds transmission system operators of a region next to a third country",
        "only operators of a region next to a third country",
    ),
];

/// The two texts that list the omitted duties, each on one line.
fn duty_lists() -> [(&'static str, String); 2] {
    let submission = fs::read_to_string(package().join("submissions").join(PROFILE))
        .expect("electricity submission profile");
    let description = submission
        .split("\ndescription: ")
        .nth(1)
        .and_then(|rest| rest.split("\nsections:").next())
        .expect("description");
    let readme = fs::read_to_string(root().join("README.md")).expect("README");
    let section = readme
        .split("### EU electricity cybersecurity\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("README section on the set");
    [
        ("description", one_line(description)),
        ("README", one_line(section)),
    ]
}

#[test]
#[trace("FR-029-AC-4")]
fn the_package_and_the_readme_name_every_omitted_duty() {
    let (_, set) = set();
    let duties = omitted_duties(&set);
    assert!(duties.contains(&"Article 15(1) to (3)"), "{duties:?}");
    let mut missing = Vec::new();
    for (place, words) in duty_lists() {
        for duty in duties
            .iter()
            .filter(|duty| mentions(&words, duty).is_empty())
        {
            missing.push(format!("{place}: no {duty}"));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
#[trace("FR-029-AC-4")]
fn the_words_for_an_omitted_duty_give_the_limit_of_its_reason() {
    let (_, set) = set();
    let mut wrong = Vec::new();
    for (place, words) in duty_lists() {
        for omission in omissions(&set) {
            let (what, reason) = (text(omission, "what"), text(omission, "reason"));
            let labels: Vec<&str> = mentions(&words, what).into_iter().map(label).collect();
            for (start, limit) in LIMITS {
                if reason.starts_with(start) && !labels.iter().any(|label| label.contains(limit)) {
                    wrong.push(format!("{place}: {what} without {limit:?}: {labels:?}"));
                }
            }
            let on_request = labels.iter().any(|label| label.contains("on request"));
            if on_request && !reason.contains("on request") {
                wrong.push(format!("{place}: {what} speaks of a request: {labels:?}"));
            }
        }
    }
    for (start, _) in LIMITS {
        assert!(
            omissions(&set)
                .iter()
                .any(|omission| text(omission, "reason").starts_with(start)),
            "no reason starts with {start:?}"
        );
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
#[trace("FR-029-AC-8")]
fn the_management_system_clause_names_what_happens_at_planned_intervals() {
    let (_, set) = set();
    let system = clauses(&set)
        .iter()
        .find(|clause| clause["id"] == "art-32(1)")
        .expect("a clause for Article 32(1)");
    for words in [
        "internal audits at planned intervals",
        "a review of its implementation at planned intervals",
    ] {
        assert!(text(system, "text").contains(words), "no {words:?}");
    }
}

#[test]
#[trace("FR-029-AC-8")]
fn the_supply_chain_clause_keeps_recommendations_as_recommendations() {
    let (_, set) = set();
    let supply = clauses(&set)
        .iter()
        .find(|clause| clause["id"] == "art-33(2)")
        .expect("a clause for Article 33(2)");
    for words in [
        "A high-impact or critical-impact entity applies",
        "recommendations for procurement",
        "The entity takes these recommendations into account when it concludes contracts",
        "they are not mandatory contract terms",
    ] {
        assert!(text(supply, "text").contains(words), "no {words:?}");
    }
}

#[test]
#[trace("FR-029-AC-13")]
fn the_readme_names_the_clauses_that_stay_open_without_shared_information() {
    let readme = fs::read_to_string(root().join("README.md")).expect("README");
    let (_, section) = readme
        .split_once("### EU electricity cybersecurity")
        .expect("a section on the set");
    let section = one_line(section.split("\n## ").next().expect("section text"));
    let (_, set) = set();
    let open: Vec<String> = clauses(&set)
        .iter()
        .filter(|clause| {
            strings(clause, "expectedOutputs").contains(&"cyber-attack-information-record")
        })
        .map(|clause| format!("`{}`", text(clause, "id")))
        .collect();
    assert_eq!(open.len(), 5, "{open:?}");
    let (last, first) = open.split_last().expect("clauses");
    let words = format!(
        "{} and {last} \"Not compliant\" until you record a disposition",
        first.join(", ")
    );
    assert!(section.contains(&words), "no {words:?}");
}

/// The versions with which `text` names the set, as `<id>@<version>` or in the
/// members `id` and `version` of a set key.
fn named_versions(text: &str) -> Vec<&str> {
    text.match_indices(SET_ID)
        .filter_map(|(at, _)| {
            let rest = &text[at + SET_ID.len()..];
            let rest = rest.strip_prefix('@').or_else(|| {
                rest.trim_start_matches(['"', ',', ' ', '\n'])
                    .strip_prefix("version")
            })?;
            let rest = rest.trim_start_matches(['"', ':', ' ']);
            let end = rest
                .find(|c: char| !(c.is_ascii_digit() || c == '-'))
                .unwrap_or(rest.len());
            Some(&rest[..end])
        })
        .collect()
}

#[test]
#[trace("FR-029-AC-13")]
fn nothing_names_the_set_with_another_version() {
    let (file, set) = set();
    let version = text(&set, "version");
    assert_eq!(version, "2026-05-19");
    let mut places: Vec<PathBuf> = vec![PathBuf::from("README.md")];
    for directory in [package(), root().join("spec"), fixtures()] {
        places.extend(
            files(&directory)
                .into_iter()
                .map(|path| directory.join(path)),
        );
    }
    let mut named = 0;
    let mut errors = Vec::new();
    for path in places {
        let Ok(content) = fs::read_to_string(root().join(&path)) else {
            continue;
        };
        let current = match content.split_once(CHANGES) {
            Some((before, _)) if path.ends_with("README.md") => before,
            _ => content.as_str(),
        };
        let versions = named_versions(current);
        named += versions.len();
        errors.extend(
            versions
                .iter()
                .filter(|named| **named != version)
                .map(|named| format!("{}: {named}", path.display())),
        );
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    assert!(named > 20, "only {named} places name the set");
    assert!(file.contains(version), "{file}");
}

#[test]
#[trace("FR-029-AC-13")]
fn the_readme_tells_users_of_the_replaced_version_what_was_missing() {
    let readme = fs::read_to_string(root().join("README.md")).expect("README");
    let (_, changes) = readme.split_once(CHANGES).expect("a section on changes");
    let changes = one_line(changes.split("\n## ").next().expect("section text"));
    for words in [
        "electricity-cybersecurity-2024-1366@2025-09-14",
        "2026-05-19",
        "Article 38",
        "at most four hours after you know that it is reportable",
        "a reportable cyber threat that may have a cross-border effect (`art-38(6)`)",
        "your CSIRTs without undue delay",
        "every three years (`art-26(1)`",
        "in the first cycle, context, assessment and treatment in time for the first report of Article 27",
        "12 months after the notification under Article 24(6) (`art-27`",
        "24 months after the same notification (`art-32(1)`",
        "12 months after their approval and after each update (`art-28(2)`",
        "six months or more after the minimum and advanced controls of Article 29 were adopted or updated (`art-33(2)`, `art-33(3)`, `art-33(4)`)",
    ] {
        assert!(changes.contains(words), "no {words:?}");
    }
}
