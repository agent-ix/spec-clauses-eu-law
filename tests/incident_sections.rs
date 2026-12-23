//! The submission profiles show the recorded incidents in the sections whose
//! clauses are about them.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use ix_trace_rs::trace;
use serde_json::Value;
use support::{clause_set_files, files, package};

/// The text of one section of a submission profile.
fn section(profile: &str, id: &str) -> String {
    let path = package().join("submissions").join(profile);
    let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{profile}: {error}"));
    let start = text
        .find(&format!("\n  - id: {id}\n"))
        .unwrap_or_else(|| panic!("{profile} has no section {id}"));
    let rest = &text[start + 1..];
    let end = rest.find("\n  - id: ").unwrap_or(rest.len());
    rest[..end].to_owned()
}

fn selects_incidents(profile: &str, id: &str) {
    let section = section(profile, id);
    let documents = section
        .lines()
        .find_map(|line| line.strip_prefix("    documents: ["))
        .and_then(|line| line.strip_suffix(']'))
        .unwrap_or_else(|| panic!("{profile} {id} names no document"));
    assert_eq!(
        documents
            .split(", ")
            .filter(|kind| *kind == "incidents")
            .count(),
        1,
        "{profile} {id}: {documents}"
    );
    assert!(section.contains("\n    clientProvided:"), "{profile} {id}");
}

#[trace("FR-029-AC-14")]
#[test]
fn the_electricity_package_shows_the_incidents_with_the_reports_on_cyber_attacks() {
    let profile = "eu-electricity-cybersecurity.yaml";
    let id = "cyber-attack-information-sharing";
    assert!(section(profile, id).contains("\"art-38(3)\""));
    selects_incidents(profile, id);
}

#[trace("FR-031-AC-5")]
#[test]
fn the_post_market_sections_show_the_incidents() {
    for id in ["iii-1-1-post-market-plan", "iii-1-2-post-market-report"] {
        selects_incidents("eu-mdr-annex-ii-iii.yaml", id);
    }
}

#[trace("FR-032-AC-4")]
#[test]
fn the_vehicle_monitoring_sections_show_the_incidents() {
    for id in [
        "cybersecurity-management-system",
        "annual-monitoring-report",
    ] {
        selects_incidents("unece-vehicle-cybersecurity-updates.yaml", id);
    }
}

/// Sections that cite a clause naming an incident and are not about the
/// recorded incidents: profile, section, clause id (FR-035).
const EXCEPTIONS: [(&str, &str, &str); 3] = [
    // An ability to restore data, not a record of incidents.
    (
        "eu-gdpr-records-and-dpia",
        "security-of-processing",
        "art-32(1)(c)",
    ),
    // The information given to healthcare providers.
    ("eu-mdr-annex-ii-iii", "ii-2-information-supplied", "4.3"),
    // The justification of security measures; the sections on post-market
    // surveillance show the incidents.
    ("eu-mdr-annex-ii-iii", "ii-2-information-supplied", "4.1"),
];

fn names_incident(text: &str) -> bool {
    text.to_lowercase().contains("incident")
}

fn unquoted(text: &str) -> &str {
    text.trim_matches('"')
}

/// Whether each clause of each shipped set names an incident in its title or
/// text, by set id, version and clause id.
fn clauses() -> BTreeMap<(String, String, String), bool> {
    let mut clauses = BTreeMap::new();
    for (file, _) in clause_set_files() {
        let text = fs::read_to_string(package().join("clauses").join(&file))
            .unwrap_or_else(|e| panic!("{file}: {e}"));
        let set: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{file}: {e}"));
        let member = |value: &Value, name: &str| {
            value[name]
                .as_str()
                .unwrap_or_else(|| panic!("{file}: no {name}"))
                .to_owned()
        };
        for clause in set["clauses"].as_array().expect("clauses") {
            let names = ["title", "text"]
                .iter()
                .any(|name| names_incident(&member(clause, name)));
            clauses.insert(
                (
                    member(&set, "id"),
                    member(&set, "version"),
                    member(clause, "id"),
                ),
                names,
            );
        }
    }
    clauses
}

#[trace("FR-035-AC-1")]
#[test]
fn every_shipped_profile_shows_the_incidents_in_its_incident_sections() {
    let clauses = clauses();
    let mut missing = Vec::new();
    let mut excepted = BTreeSet::new();
    let submissions = package().join("submissions");
    for path in files(&submissions) {
        let profile = path.file_stem().expect("name").to_string_lossy();
        let text = fs::read_to_string(submissions.join(&path))
            .unwrap_or_else(|e| panic!("{profile}: {e}"));
        let (_, body) = text.split_once("\nsections:\n").expect("sections");
        assert!(body.starts_with("  - id: "), "{profile}: no first section");
        for section in body["  - id: ".len()..].split("\n  - id: ") {
            let mut lines = section.lines();
            let id = lines.next().expect("section id");
            let mut about_incidents = false;
            let mut documents = Vec::new();
            while let Some(line) = lines.next() {
                if let Some(title) = line.strip_prefix("    title: ") {
                    about_incidents |= names_incident(title);
                } else if let Some(list) = line.strip_prefix("    documents: [") {
                    documents = list.trim_end_matches(']').split(", ").collect();
                } else if let Some(set) = line.strip_prefix("      - set: {") {
                    let field = |name: &str| {
                        set.trim_end_matches('}')
                            .split(", ")
                            .find_map(|part| part.strip_prefix(name))
                            .map(unquoted)
                            .unwrap_or_else(|| panic!("{profile} {id}: no {name}{set}"))
                    };
                    let ids = lines
                        .next()
                        .and_then(|line| line.strip_prefix("        ids: ["))
                        .and_then(|line| line.strip_suffix(']'))
                        .unwrap_or_else(|| panic!("{profile} {id}: no clause ids"));
                    for clause in ids.split(", ").map(unquoted) {
                        let key = (
                            field("id: ").to_owned(),
                            field("version: ").to_owned(),
                            clause.to_owned(),
                        );
                        let names = *clauses
                            .get(&key)
                            .unwrap_or_else(|| panic!("{profile} {id}: unknown clause {key:?}"));
                        if !names {
                            continue;
                        }
                        match EXCEPTIONS
                            .iter()
                            .find(|entry| **entry == (&*profile, id, clause))
                        {
                            Some(entry) => {
                                excepted.insert(*entry);
                            }
                            None => about_incidents = true,
                        }
                    }
                }
            }
            let selected = documents
                .iter()
                .filter(|kind| **kind == "incidents")
                .count();
            if about_incidents && selected != 1 {
                missing.push(format!("{profile} {id}"));
            }
        }
    }
    assert!(missing.is_empty(), "without incidents: {missing:?}");
    assert_eq!(excepted.len(), EXCEPTIONS.len(), "stale: {excepted:?}");
}
