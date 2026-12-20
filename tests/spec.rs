//! The repository's specification validates with Quire against the published
//! ISO and process modules (and the module's own clause sets).

mod support;

use std::process::Command;

use support::{module_args, quire, root, run};

fn validate(pattern: &str) {
    let outcome = run(Command::new(quire())
        .arg("validate")
        .arg("--scope")
        .arg(root())
        .args(module_args())
        .arg(pattern));
    let errors: Vec<&str> = outcome
        .text
        .lines()
        .filter(|line| line.contains(&*root().to_string_lossy()) && !line.starts_with("warning:"))
        .collect();
    assert!(
        outcome.success && errors.is_empty(),
        "quire validate {pattern}:\n{}",
        outcome.text
    );
}

#[test]
fn the_specification_validates() {
    validate("spec/**/*.md");
}

/// Implements: FR-008-AC-1.
#[test]
fn the_synthetic_corpus_validates() {
    validate("tests/corpus/**/*.md");
}

#[test]
fn the_records_of_processing_fixture_validates() {
    validate("tests/fixtures/gdpr_records_of_processing/**/*.md");
}
