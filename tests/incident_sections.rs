//! The submission profiles show the recorded incidents in the sections whose
//! clauses are about them.

mod support;

use std::fs;

use ix_trace_rs::trace;
use support::package;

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
