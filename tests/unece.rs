//! Evaluate the shipped UNECE vehicle cybersecurity and software-update profiles.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;
use support::{Query, evaluate, files, module_args, package, quire, quoin, root, run, scratch};

const PROFILE: &str = "unece-vehicle-cybersecurity-updates";
const R155: &str = "unece/vehicle-cybersecurity-r155@2025-01-10";
const R156: &str = "unece/vehicle-software-updates-r156@2026-06-04";
const AS_OF: &str = "2026-12-21T00:00:00Z";

fn clause_outcomes(key: &str, context: &[&str]) -> Vec<(String, String)> {
    let result = evaluate(
        &package(),
        &Query::parse(
            key,
            context.iter().map(|entry| (*entry).to_owned()).collect(),
        ),
    );
    assert!(result.success, "{}", result.text);
    result
        .stdout
        .lines()
        .skip(1)
        .map(|line| {
            let fields = line.split('\t').collect::<Vec<_>>();
            (fields[0].to_owned(), fields[2].to_owned())
        })
        .collect()
}

fn assert_status(command: &mut Command, expected: i32) -> String {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("{command:?}: {error}"));
    let stdout = String::from_utf8(output.stdout).expect("CLI writes UTF-8");
    assert_eq!(
        output.status.code(),
        Some(expected),
        "{command:?}\n{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

fn add_modules(command: &mut Command) {
    for arg in module_args() {
        command.arg(arg);
    }
}

fn dossier(action: &str, scope: &Path, home: &Path) -> Command {
    let mut command = Command::new(quoin());
    command
        .args(["dossier", action, "--scope"])
        .arg(scope)
        .arg("--out")
        .arg(scope.join("dossier"))
        .arg("--config-root")
        .arg(home);
    add_modules(&mut command);
    command
        .args([
            "--submission",
            PROFILE,
            "--version",
            "1.0",
            "--as-of",
            AS_OF,
            "--applicability",
        ])
        .arg(scope.join("applicability.json"));
    let bindings = scope.join("bindings");
    for binding in files(&bindings) {
        if binding
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            command.arg("--clause-binding").arg(bindings.join(binding));
        }
    }
    command.current_dir(scope);
    command
}

fn generate(scope: &Path, home: &Path, declaration: &str) -> String {
    fs::create_dir_all(scope.join(".ix")).expect("consumer configuration");
    fs::create_dir(scope.join("spec")).expect("empty consumer spec root");
    fs::write(scope.join(".ix/source-profile.yaml"), declaration).expect("declare vehicle scope");
    let bindings = scope.join("bindings");
    let report = assert_status(
        Command::new(quoin())
            .args(["profile", "evaluate", "--config-root"])
            .arg(home)
            .arg("--out-dir")
            .arg(&bindings)
            .current_dir(scope),
        0,
    );
    let parsed: Value = serde_json::from_str(&report).expect("source profile evaluation");
    assert_eq!(parsed["profile"], PROFILE);
    assert_eq!(parsed["sets"].as_array().expect("profile sets").len(), 2);
    fs::write(scope.join("applicability.json"), report).expect("write applicability");
    assert_status(&mut dossier("generate", scope, home), 1);
    fs::read_to_string(scope.join("dossier/DOS-PKG.md")).expect("generated submission")
}

/// Trace: FR-031-AC-1, FR-031-AC-2
#[test]
fn unece_sets_respect_person_declared_scope() {
    assert_eq!(
        clause_outcomes(R155, &["r155_vehicle_in_scope=yes"]),
        [
            ("7.2.2.2".to_owned(), "binding".to_owned()),
            ("7.3.3-7.3.4".to_owned(), "binding".to_owned()),
            ("7.4.1".to_owned(), "binding".to_owned()),
        ]
    );
    assert_eq!(
        clause_outcomes(R155, &[])
            .iter()
            .map(|(_, outcome)| outcome.as_str())
            .collect::<Vec<_>>(),
        ["unresolved", "unresolved", "unresolved"]
    );
    assert_eq!(
        clause_outcomes(R155, &["r155_vehicle_in_scope=no"])
            .iter()
            .map(|(_, outcome)| outcome.as_str())
            .collect::<Vec<_>>(),
        ["not_binding", "not_binding", "not_binding"]
    );
    assert_eq!(
        clause_outcomes(R156, &["r156_vehicle_in_scope=yes"]),
        [
            ("7.1.1.3-7.1.4".to_owned(), "binding".to_owned()),
            ("7.2.1.2".to_owned(), "binding".to_owned()),
        ]
    );
    assert_eq!(
        clause_outcomes(R156, &["r156_vehicle_in_scope=no"])
            .iter()
            .map(|(_, outcome)| outcome.as_str())
            .collect::<Vec<_>>(),
        ["not_binding", "not_binding"]
    );
    assert_eq!(
        clause_outcomes(R156, &[])
            .iter()
            .map(|(_, outcome)| outcome.as_str())
            .collect::<Vec<_>>(),
        ["unresolved", "unresolved"]
    );
}

/// Trace: FR-031-AC-3, FR-031-AC-4, FR-031-AC-5
#[test]
fn unece_submission_exports_declared_applicability_and_evidence_gaps() {
    let work = scratch("unece-export");
    let home = work.join("ix-home");
    assert_status(
        Command::new(quoin())
            .args(["module", "install", "--no-project-config", "--config-root"])
            .arg(&home)
            .arg(format!("path:{}", package().display()))
            .current_dir(&work),
        0,
    );
    let scope = work.join("consumer");
    let declaration = "profile: unece-vehicle-cybersecurity-updates\ncontext:\n  r155_vehicle_in_scope: yes\n  r156_vehicle_in_scope: yes\n";
    let package_doc = generate(&scope, &home, declaration);
    for (section, expected) in [
        ("cybersecurity-management-system", "applies"),
        ("vehicle-type-risk-and-controls", "applies"),
        ("software-update-and-rx-swin", "applies"),
    ] {
        let row = package_doc
            .lines()
            .find(|line| line.starts_with(&format!("| {section} |")))
            .unwrap_or_else(|| panic!("missing {section} package section:\n{package_doc}"));
        assert!(row.contains(&format!("| {expected} |")), "{row}");
    }
    for item in [
        "unece-csms-governance",
        "vehicle-vulnerability-findings",
        "verified-signed-release",
        "vehicle-software-update-change-report",
        "vehicle-software-version-register",
    ] {
        assert!(
            package_doc
                .lines()
                .any(|line| line.contains("client_item_unconfirmed") && line.contains(item)),
            "missing client evidence gap for {item}:\n{package_doc}"
        );
    }

    let docx = work.join("unece-vehicle-cybersecurity.docx");
    assert_status(
        dossier("export", &scope, &home)
            .args(["--to", "docx", "--output"])
            .arg(&docx)
            .arg("--quire")
            .arg(quire()),
        1,
    );
    assert!(docx.metadata().is_ok_and(|metadata| metadata.len() > 0));
    let document = run(Command::new("unzip")
        .args(["-p"])
        .arg(&docx)
        .arg("word/document.xml"));
    assert!(document.success, "{}", document.text);
    for item in [
        "unece-csms-governance",
        "vehicle-software-update-change-report",
    ] {
        assert!(
            document.stdout.contains(item),
            "DOCX omitted client evidence gap {item}:\n{}",
            document.stdout
        );
    }
}

/// Trace: FR-031-AC-1, FR-031-AC-3
#[test]
fn unece_source_profile_and_package_metadata_match_the_sets() {
    let manifest = fs::read_to_string(root().join("spec_clauses_eu_law/manifest.yaml"))
        .expect("module manifest");
    assert!(manifest.contains("clauses/unece-r155-2025-01-10.json"));
    assert!(manifest.contains("clauses/unece-r156-2026-06-04.json"));

    let profile =
        fs::read_to_string(package().join("profiles/unece-vehicle-cybersecurity-updates.yaml"))
            .expect("UNECE source profile");
    assert!(profile.contains("name: unece-vehicle-cybersecurity-updates"));
    assert!(profile.contains("id: vehicle-cybersecurity-r155"));
    assert!(profile.contains("version: \"2025-01-10\""));
    assert!(profile.contains("id: vehicle-software-updates-r156"));
    assert!(profile.contains("version: \"2026-06-04\""));

    let submission =
        fs::read_to_string(package().join("submissions/unece-vehicle-cybersecurity-updates.yaml"))
            .expect("UNECE submission profile");
    assert!(submission.contains("security-controls"));
    assert!(submission.contains("vulnerability-management-plan"));
    assert!(submission.contains("anomalies"));
    assert!(submission.contains("release-record"));
    assert!(submission.contains("verified-signed-release"));
    assert!(submission.contains("vehicle-software-update-change-report"));
    for path in [
        "clauses/unece-r155-2025-01-10.json",
        "clauses/unece-r156-2026-06-04.json",
        "profiles/unece-vehicle-cybersecurity-updates.yaml",
        "submissions/unece-vehicle-cybersecurity-updates.yaml",
    ] {
        assert!(package().join(path).is_file(), "package missing {path}");
    }
    let work = scratch("unece-archive");
    let packed = run(Command::new("npm")
        .args(["pack", "--json", "--pack-destination"])
        .arg(&work)
        .current_dir(root()));
    assert!(packed.success, "{}", packed.text);
    let archives: Value = serde_json::from_str(&packed.stdout).expect("npm pack JSON");
    let archive = work.join(
        archives[0]["filename"]
            .as_str()
            .expect("package archive filename"),
    );
    for path in [
        "clauses/unece-r155-2025-01-10.json",
        "clauses/unece-r156-2026-06-04.json",
        "profiles/unece-vehicle-cybersecurity-updates.yaml",
        "submissions/unece-vehicle-cybersecurity-updates.yaml",
    ] {
        let entry = run(Command::new("tar")
            .arg("-xOf")
            .arg(&archive)
            .arg(format!("package/{path}")));
        assert!(
            entry.success,
            "staged package is missing {path}: {}",
            entry.text
        );
        assert_eq!(
            entry.stdout,
            fs::read_to_string(package().join(path)).expect("source package file"),
            "staged version of {path} differs from source"
        );
    }

    let catalog = fs::read_to_string(root().join("spec/spec.md")).expect("EU output catalog");
    for path in [
        "clauses/unece-r155-2025-01-10.json",
        "clauses/unece-r156-2026-06-04.json",
    ] {
        let set: Value = serde_json::from_str(
            &fs::read_to_string(package().join(path)).expect("clause-set file"),
        )
        .expect("clause-set JSON");
        let official_url = set["source"]["officialUrl"]
            .as_str()
            .expect("official source URL");
        assert!(official_url.starts_with("https://"), "{official_url}");
        assert_eq!(set["rights"]["text"], "original");
        for (name, definition) in set["outputCatalog"]
            .as_object()
            .expect("set output catalog")
        {
            let kind = definition["kind"].as_str().expect("output kind");
            let description = definition["description"]
                .as_str()
                .expect("output description");
            assert!(
                catalog.contains(&format!("| {name} | {kind} | {description} |")),
                "EU output catalog missing or mismatched `{name}`"
            );
        }
    }
}
