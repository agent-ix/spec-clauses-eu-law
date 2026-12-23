//! The module passes Quire's publication rights check: no clause set carries
//! restricted text. A restricted set is refused (see `invalid/`).

use std::fs;

use ix_trace_rs::trace;

mod support;

use support::{package, publish_check};

fn section<'a>(profile: &'a str, id: &str) -> &'a str {
    let marker = format!("  - id: {id}\n");
    profile
        .split_once(&marker)
        .unwrap_or_else(|| panic!("missing section {id}"))
        .1
        .split("\n  - id:")
        .next()
        .expect("section body")
}

fn assert_section(
    profile: &str,
    id: &str,
    documents: &str,
    clauses: &[&str],
    client_items: &[&str],
) {
    let body = section(profile, id);
    assert!(
        body.contains(documents),
        "wrong document mapping for {id}: {body}"
    );
    for clause in clauses {
        assert!(
            body.contains(clause),
            "missing clause {clause} in {id}: {body}"
        );
    }
    for client_item in client_items {
        assert!(
            body.contains(&format!("id: {client_item}")),
            "missing client item {client_item} in {id}: {body}"
        );
    }
}

#[test]
fn the_module_passes_publish_check() {
    let outcome = publish_check(&package());
    assert!(outcome.success, "{}", outcome.text);
    assert!(
        outcome.stdout.contains("no restricted clause sets"),
        "{}",
        outcome.text
    );
}

#[test]
#[trace("FR-031-AC-1", "FR-031-AC-3")]
fn mdr_annex_ii_iii_profile_covers_sections_and_client_supplied_gaps() {
    let path = package().join("submissions/eu-mdr-annex-ii-iii.yaml");
    let profile = fs::read_to_string(path).expect("MDR Annex II and III profile");
    let section_ids = [
        "ii-1-device-description",
        "ii-2-information-supplied",
        "ii-3-design-manufacturing",
        "ii-4-gspr",
        "ii-4-mobile-platform",
        "ii-5-benefit-risk",
        "ii-6-verification-validation",
        "ii-6-clinical-evaluation",
        "iii-1-1-post-market-plan",
        "iii-1-2-post-market-report",
    ];
    let positions: Vec<_> = section_ids
        .iter()
        .map(|id| {
            profile
                .find(&format!("  - id: {id}\n"))
                .unwrap_or_else(|| panic!("missing section {id}"))
        })
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "Annex II/III sections are out of order: {section_ids:?}"
    );
    assert_section(
        &profile,
        "ii-1-device-description",
        "documents: [device-description, software-description, srs, architecture, risk-management, rmm]",
        &["I-1", "I-5", "II-1.1"],
        &["device-identification-and-variants"],
    );
    assert_section(
        &profile,
        "ii-2-information-supplied",
        "documents: [device-description, software-description, srs, verification-report, risk-management, security-controls]",
        &["I-17.4", "I-23.4(ab)", "3.6", "4.1", "4.2", "4.3"],
        &["labelling"],
    );
    assert_section(
        &profile,
        "ii-3-design-manufacturing",
        "documents: [software-design-specification, srs, architecture, lifecycle-practices, development-plan, configuration-management-plan, design-history-file, risk-management, rmm, security-controls, verification-report]",
        &["I-17.1", "I-17.2", "I-18.8", "3.1", "3.3"],
        &[
            "manufacturing-processes-and-sites",
            "design-and-manufacturing-suppliers",
        ],
    );
    assert_section(
        &profile,
        "ii-4-gspr",
        "documents: [srs, architecture, risk-management-plan, risk-management, rmm, threat-model, security-controls, verification-report]",
        &[
            "I-2",
            "I-3",
            "I-4",
            "I-8",
            "I-14.2(d)",
            "II-4",
            "2.1",
            "2.2",
            "2.3",
            "2.4",
            "2.5",
            "2.6",
            "3.4",
        ],
        &["software-environment-prerequisites"],
    );
    assert_section(
        &profile,
        "ii-4-mobile-platform",
        "documents: [srs, architecture, verification-report]",
        &["I-17.3"],
        &[],
    );
    assert_section(
        &profile,
        "ii-5-benefit-risk",
        "documents: [srs, risk-management-plan, risk-management, rmm, threat-model, security-controls, verification-report]",
        &["II-5", "3.2", "3.5"],
        &[],
    );
    assert_section(
        &profile,
        "ii-6-verification-validation",
        "documents: [architecture, verification-report, release-record, change-report]",
        &["II-6.1(b)", "3.7"],
        &[],
    );
    assert_section(
        &profile,
        "ii-6-clinical-evaluation",
        "documents: [verification-report]",
        &[],
        &["clinical-evaluation"],
    );
    assert_section(
        &profile,
        "iii-1-1-post-market-plan",
        "documents: [vulnerability-management-plan, anomalies, incidents, release-record, change-report, soup, risk-management, security-controls]",
        &["3.8", "5.1"],
        &["post-market-plan", "post-market-procedures"],
    );
    assert_section(
        &profile,
        "iii-1-2-post-market-report",
        "documents: [anomalies, incidents, release-record, change-report, vulnerability-management-plan, risk-management]",
        &["5.2"],
        &["post-market-report", "vigilance-procedure"],
    );
}
