//! The reporting deadlines of DORA, the AI Act, the MDR and UN Regulation
//! No. 155 are the rows of FR-034, and the README states what they cover.

mod support;

use std::collections::BTreeSet;
use std::fs;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{clause_set_files, package, root};

const NEW_SETS: [&str; 3] = [
    "eu/dora-2022-2554@2022-12-27-data2",
    "eu/mdr-2017-745-vigilance@2026-07-19",
    "unece/vehicle-cybersecurity-r155-notices@2025-01-10",
];
const EXTENDED_SETS: [&str; 2] = [
    "eu/ai-act-2024-1689@2026-07-27",
    "unece/vehicle-cybersecurity-r155@2025-01-10-data2",
];

/// One reporting record and the clause that carries it.
struct Record {
    set: String,
    clause: String,
    rule: Value,
}

impl Record {
    fn text(&self, member: &str) -> &str {
        self.rule[member]
            .as_str()
            .unwrap_or_else(|| panic!("{}#{}: no {member}", self.set, self.clause))
    }

    fn name(&self) -> String {
        format!("{} / {}", self.text("regime"), self.text("stage"))
    }
}

fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn sets() -> Vec<(String, Value)> {
    let wanted = [&NEW_SETS[..], &EXTENDED_SETS[..]].concat();
    let sets: Vec<(String, Value)> = clause_set_files()
        .into_iter()
        .filter(|(_, key)| wanted.contains(&key.as_str()))
        .map(|(file, key)| {
            let text = fs::read_to_string(package().join("clauses").join(&file)).expect("set");
            (key, serde_json::from_str(&text).expect("clause set JSON"))
        })
        .collect();
    assert_eq!(
        sets.len(),
        wanted.len(),
        "a clause set is not in the manifest"
    );
    sets
}

fn records() -> Vec<Record> {
    let mut records = Vec::new();
    for (key, set) in sets() {
        assert_eq!(
            set["reportingObligationSchema"], "reporting-packs/v1",
            "{key}"
        );
        for clause in set["clauses"].as_array().expect("clauses") {
            for rule in clause["reportingObligations"]
                .as_array()
                .into_iter()
                .flatten()
            {
                records.push(Record {
                    set: key.clone(),
                    clause: clause["id"].as_str().expect("clause id").to_owned(),
                    rule: rule.clone(),
                });
            }
        }
    }
    records
}

/// The cells of each row of the first table after `heading`, without backticks.
fn table(text: &str, heading: &str) -> Vec<Vec<String>> {
    text.lines()
        .skip_while(|line| *line != heading)
        .skip(1)
        .take_while(|line| !line.starts_with('#'))
        .filter(|line| line.starts_with('|'))
        .skip(2)
        .map(|line| {
            line.trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().trim_matches('`').to_owned())
                .collect()
        })
        .collect()
}

#[trace("FR-034-AC-1")]
#[test]
fn the_records_are_the_rows_of_the_rules_table() {
    let expected: BTreeSet<Vec<String>> = table(
        &read("spec/functional/FR-034-reporting-deadlines.md"),
        "## Rules",
    )
    .into_iter()
    .map(|mut row| {
        let deadline: Value = serde_json::from_str(&row[4]).expect("a deadline value");
        row[4] = deadline.to_string();
        // The first and last backticks of the cell are gone already.
        row[6] = row[6].replace('`', "");
        row
    })
    .collect();
    assert!(!expected.is_empty(), "no rules table");
    let records = records();
    let actual: BTreeSet<Vec<String>> = records
        .iter()
        .map(|record| {
            vec![
                record.set.clone(),
                record.clause.clone(),
                record.text("regime").to_owned(),
                record.text("stage").to_owned(),
                record.rule["deadline"].to_string(),
                record.text("recipient").to_owned(),
                record.rule["recipientKinds"]
                    .as_array()
                    .unwrap_or_else(|| panic!("{}: no kinds of notice", record.name()))
                    .iter()
                    .map(|kind| kind.as_str().expect("kind"))
                    .collect::<Vec<_>>()
                    .join(", "),
            ]
        })
        .collect();
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), records.len(), "a record appears twice");
}

#[trace("FR-034-AC-2")]
#[test]
fn a_record_names_its_contents_and_source_and_says_when_no_period_is_set() {
    for record in records() {
        let name = record.name();
        for member in ["contents", "citations"] {
            let items = record.rule[member].as_array().expect(member);
            assert!(!items.is_empty(), "{name}: {member}");
            for item in items {
                let text = item.as_str().expect("text");
                assert!(!text.trim().is_empty(), "{name}: {member}");
            }
        }
        let statement = "The text sets no number of hours, days or months.";
        assert_eq!(
            record.rule["deadline"] == json!({"kind": "no_deadline"}),
            record.text("note").contains(statement),
            "{name}"
        );
        if record.clause == "7.4.1" {
            let note = record.text("note");
            assert!(
                note.contains("does not say from which day the year is counted"),
                "{note}"
            );
        }
    }
}

#[trace("FR-034-AC-3")]
#[test]
fn each_rule_has_its_own_name_and_follows_a_report_of_its_regime() {
    let records = records();
    let names: BTreeSet<String> = records.iter().map(Record::name).collect();
    assert_eq!(names.len(), records.len(), "a regime repeats a stage");
    let mut chained = 0;
    for record in &records {
        if let Some(stage) = record.rule["deadline"]["stage"].as_str() {
            chained += 1;
            let start = format!("{} / {stage}", record.text("regime"));
            assert!(
                names.contains(&start),
                "{} starts at {start}",
                record.name()
            );
        }
    }
    assert_eq!(chained, 3, "rules that start at a report");
}

#[trace("FR-034-AC-4")]
#[test]
fn the_clauses_of_the_new_sets_are_customer_owned() {
    let inventory: BTreeSet<(String, String)> =
        table(&read("spec/spec.md"), "## Customer-Owned Obligations")
            .into_iter()
            .map(|row| (row[0].clone(), row[1].clone()))
            .collect();
    for (key, set) in sets() {
        if !NEW_SETS.contains(&key.as_str()) {
            continue;
        }
        let id = set["id"].as_str().expect("set id");
        for clause in set["clauses"].as_array().expect("clauses") {
            if clause["reportingObligations"]
                .as_array()
                .is_none_or(Vec::is_empty)
            {
                continue;
            }
            let clause_id = clause["id"].as_str().expect("clause id");
            assert_eq!(clause["expectedOutputs"], json!(["written-procedure"]));
            assert_eq!(clause["force"], "mandatory", "{id} {clause_id}");
            assert!(
                inventory.contains(&(id.to_owned(), clause_id.to_owned())),
                "spec.md does not list {id} {clause_id}"
            );
        }
    }
}

#[trace("FR-034-AC-5")]
#[test]
fn the_readme_lists_the_coverage_and_its_limits() {
    let readme = read("README.md");
    let start = readme
        .find("### Reporting deadlines")
        .expect("a README section on reporting deadlines");
    let end = readme[start + 4..]
        .find("\n### ")
        .map_or(readme.len(), |next| start + 4 + next);
    let section = &readme[start..end];
    let regimes: BTreeSet<String> = records()
        .iter()
        .map(|record| record.text("regime").to_owned())
        .collect();
    for regime in regimes {
        assert!(section.contains(&format!("| `{regime}` |")), "{regime}");
    }
    let kinds: BTreeSet<String> = records()
        .iter()
        .map(|record| {
            record.rule["deadline"]["kind"]
                .as_str()
                .expect("kind")
                .to_owned()
        })
        .filter(|kind| kind != "no_deadline")
        .collect();
    for kind in kinds {
        assert!(section.contains(&format!("`{kind}`")), "{kind}");
    }
    for left_out in [
        "Article 88(1)",
        "Article 73(9) and (10)",
        "Article 123(3), point (d)",
        "delays Articles 87, 88 and 89(5)",
        "Article 5(3)",
        "Article 5(4)",
        "presenting a risk",
        "significant cyber threat",
        "`recipientKinds`",
    ] {
        assert!(section.contains(left_out), "{left_out}");
    }
    assert!(
        section.contains("not independently verified; authored and reviewed by AI agents"),
        "no verification status"
    );
}

#[trace("FR-034-AC-6")]
#[test]
fn the_dora_notes_say_who_may_report_on_the_next_working_day() {
    for record in records() {
        if record.text("regime") != "dora-major-incident" || record.clause == "art-19(3)" {
            continue;
        }
        let note = record.text("note");
        if record.text("stage") == "DORA final report" {
            assert!(note.contains("every financial entity"), "{note}");
            assert!(!note.contains("as for the initial notification"), "{note}");
        } else {
            assert!(!note.contains("every financial entity"), "{note}");
        }
    }
}
