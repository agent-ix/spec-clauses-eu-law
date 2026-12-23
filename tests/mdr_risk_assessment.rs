//! The MDR software profile names the generated security risk assessment and
//! keeps a client item for each part that the assessment does not write.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use ix_trace_rs::trace;
use support::{dossier_bin, fixtures, module_args, package, root, run, scratch};

const PROFILE: &str = "eu-mdr-software";

/// Section and the client item it keeps for what the assessment does not write.
const KEPT: [(&str, &str); 3] = [
    ("risk-management", "software-environment-security-risks"),
    (
        "cybersecurity-risk-management",
        "security-risk-scoring-and-transfer",
    ),
    (
        "cybersecurity-verification-and-maintenance",
        "post-market-security-review-findings",
    ),
];

const SECTIONS: [&str; 4] = [
    "risk-management",
    "software-lifecycle-and-verification",
    "cybersecurity-risk-management",
    "cybersecurity-verification-and-maintenance",
];

const REPLACED: [&str; 4] = [
    "software-environment-security-risk-assessment",
    "software-security-risk-assessment",
    "cybersecurity-risk-assessment",
    "cybersecurity-lifecycle-risk-assessment",
];

#[trace("FR-036-AC-1")]
#[test]
fn the_sections_name_the_assessment_and_only_the_unwritten_parts() {
    let text = fs::read_to_string(package().join(format!("submissions/{PROFILE}.yaml")))
        .expect("submission profile");
    let sections: Vec<&str> = text.split("\n  - id: ").skip(1).collect();
    let section = |id: &str| {
        sections
            .iter()
            .find(|section| section.lines().next() == Some(id))
            .unwrap_or_else(|| panic!("no section {id}"))
    };
    for id in SECTIONS {
        let documents = section(id)
            .lines()
            .find_map(|line| line.strip_prefix("    documents: ["))
            .and_then(|line| line.strip_suffix(']'))
            .unwrap_or_else(|| panic!("{id} names no document"));
        let selected = documents
            .split(", ")
            .filter(|kind| *kind == "cybersecurity-risk-assessment")
            .count();
        assert_eq!(selected, 1, "{id}: {documents}");
    }
    for item in REPLACED {
        assert!(!text.contains(&format!("\n      - id: {item}\n")), "{item}");
    }
    for (id, item) in KEPT {
        assert!(
            section(id).contains(&format!("\n      - id: {item}\n")),
            "{id} has no {item}"
        );
    }
}

fn git(dir: &Path, args: &[&str]) {
    let outcome = run(Command::new("git")
        .args([
            "-c",
            "user.name=test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(dir));
    assert!(outcome.success, "git {args:?}: {}", outcome.text);
}

#[trace("FR-036-AC-2")]
#[test]
#[ignore = "needs a Dossier build after 0.2.0; set DOSSIER_BIN"]
fn the_package_writes_the_risk_and_asks_for_the_unwritten_parts() {
    let work = scratch("mdr-risk-assessment");
    let ix_home = work.join("ix-home");
    let scope = work.join("consumer");
    fs::create_dir_all(scope.join(".ix")).expect("consumer config directory");
    fs::create_dir_all(scope.join("spec")).expect("consumer specification directory");
    fs::write(
        scope.join(".ix/source-profile.yaml"),
        format!("profile: {PROFILE}\ncontext:\n  mobile_platform: no\n"),
    )
    .expect("source-profile selection");
    let risk = "RISK-002.md";
    fs::copy(
        root().join("tests/corpus/security").join(risk),
        scope.join("spec").join(risk),
    )
    .unwrap_or_else(|e| panic!("{}: {e}", fixtures().display()));
    git(&scope, &["init", "-q"]);
    git(&scope, &["add", "."]);
    git(&scope, &["commit", "-q", "-m", "records"]);

    let installed = run(Command::new(support::quoin())
        .args(["module", "install", "--no-project-config", "--config-root"])
        .arg(&ix_home)
        .arg(format!("path:{}", package().display()))
        .current_dir(&work));
    assert!(installed.success, "{}", installed.text);

    let bindings = work.join("bindings");
    let evaluated = run(Command::new(dossier_bin())
        .args(["profile", "evaluate", "--config-root"])
        .arg(&ix_home)
        .arg("--out-dir")
        .arg(&bindings)
        .current_dir(&scope));
    assert!(evaluated.success, "{}", evaluated.text);
    let applicability = work.join("applicability.json");
    fs::write(&applicability, evaluated.stdout).expect("source-profile evaluation");

    let out = work.join("dossier");
    let mut command = Command::new(dossier_bin());
    command
        .args(["generate", "--config-root"])
        .arg(&ix_home)
        .arg("--scope")
        .arg(&scope)
        .args(module_args())
        .args(["--submission", PROFILE, "--version", "1.0"])
        .args(["--as-of", "2026-12-21T00:00:00Z", "--applicability"])
        .arg(&applicability);
    for file in support::files(&bindings) {
        command.arg("--clause-binding").arg(bindings.join(file));
    }
    command.arg("--out").arg(&out).current_dir(&scope);
    let generated = run(&mut command);
    let package_doc = fs::read_to_string(out.join("DOS-PKG.md"))
        .unwrap_or_else(|e| panic!("DOS-PKG: {e}\n{}", generated.text));
    let assessment = fs::read_to_string(out.join("DOS-CRA.md"))
        .unwrap_or_else(|e| panic!("DOS-CRA: {e}\n{}", generated.text));
    assert!(assessment.contains("EvidenceIntegrityLoss"), "{assessment}");
    for (section, item) in KEPT {
        assert!(
            package_doc.lines().any(|line| {
                line.contains("client_item_unconfirmed")
                    && line.contains(section)
                    && line.contains(item)
            }),
            "{section} does not ask for {item}:\n{package_doc}"
        );
    }
}
