//! The module passes Quire's publication rights check: no clause set carries
//! restricted text. A restricted set is refused (see `invalid/`).

use std::fs;

mod support;

use support::{package, publish_check};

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
fn mdr_annex_ii_iii_profile_covers_sections_and_client_supplied_gaps() {
    let path = package().join("submissions/eu-mdr-annex-ii-iii.yaml");
    let profile = fs::read_to_string(path).expect("MDR Annex II and III profile");
    for required in [
        "id: ii-1-device-description",
        "id: ii-2-information-supplied",
        "id: ii-3-design-manufacturing",
        "id: ii-4-gspr",
        "id: ii-4-mobile-platform",
        "id: ii-5-benefit-risk",
        "id: ii-6-verification-validation",
        "id: ii-6-clinical-evaluation",
        "id: iii-1-1-post-market-plan",
        "id: iii-1-2-post-market-report",
        "id: labelling",
        "id: clinical-evaluation",
        "id: post-market-plan",
        "id: post-market-report",
        "documents: [rmm, risk-management-plan, risk-management, threat-model, security-controls, verification-report]",
    ] {
        assert!(profile.contains(required), "missing {required}");
    }
}
