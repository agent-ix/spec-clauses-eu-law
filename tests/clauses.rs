//! Evaluate this module's clause sets with Quire.
//!
//! - Each `tests/fixtures/evaluate/<file>/<case>.tsv` names one clause set
//!   (`# set:`) and its context (`# context:`, one per line), then holds the
//!   exact TSV `quire clauses evaluate` must print: every clause id, force,
//!   outcome, expected outputs and reason codes.
//! - Every clause-set file under `clauses/` loads from the module and has an
//!   `empty.tsv` case under its own file name.
//! - Each `tests/fixtures/invalid/<case>` overlays its files on a copy of the
//!   module and must make the command in `command.txt` (`evaluate <key>` or
//!   `publish-check`) fail with every diagnostic named in
//!   `expected-diagnostic.txt` (one per line).

mod support;

use std::fs;
use std::path::{Path, PathBuf};

use support::{
    Query, clause_set_files, copy_tree, evaluate, files, fixtures, package, publish_check, root,
    scratch,
};

struct Case {
    query: Query,
    expected: String,
}

fn read_case(path: &Path) -> Case {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut key = None;
    let mut context = Vec::new();
    let mut expected = String::new();
    for line in text.lines() {
        if let Some(set) = line.strip_prefix("# set: ") {
            key = Some(set.to_string());
        } else if let Some(entry) = line.strip_prefix("# context: ") {
            context.push(entry.to_string());
        } else {
            expected.push_str(line);
            expected.push('\n');
        }
    }
    let key = key.unwrap_or_else(|| panic!("{}: no `# set:` line", path.display()));
    Case {
        query: Query::parse(&key, context),
        expected,
    }
}

fn cases() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = files(&fixtures().join("evaluate"))
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "tsv"))
        .collect();
    out.sort();
    out
}

#[test]
fn each_evaluation_prints_its_expected_binding() {
    let dir = fixtures().join("evaluate");
    let mut failures = Vec::new();
    for path in cases() {
        let case = read_case(&dir.join(&path));
        let outcome = evaluate(&package(), &case.query);
        if !outcome.success || outcome.stdout != case.expected {
            failures.push(format!(
                "evaluate/{}: exit ok: {}\n--- expected\n{}--- got\n{}",
                path.display(),
                outcome.success,
                case.expected,
                outcome.text
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn electricity_output_catalog_entries_match_the_pack_catalog() {
    let path = package().join("clauses/eu-electricity-2024-1366-2025-09-14.json");
    let set: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display())),
    )
    .expect("electricity clause set JSON");
    let catalog = fs::read_to_string(root().join("spec/spec.md")).expect("pack specification");
    let outputs = set["outputCatalog"]
        .as_object()
        .expect("electricity output catalog");
    for (name, definition) in outputs {
        let kind = definition["kind"].as_str().expect("output kind");
        let description = definition["description"]
            .as_str()
            .expect("output description");
        let row = format!("| {name} | {kind} | {description} |");
        assert!(catalog.contains(&row), "pack catalog missing `{name}` row");
        if let Some(producers) = definition["producers"].as_array() {
            let producers = producers
                .iter()
                .map(|producer| producer.as_str().expect("producer kind"))
                .collect::<Vec<_>>()
                .join(", ");
            assert!(
                catalog.contains(&format!("| {name} | {producers} |")),
                "pack producer catalog missing `{name}` row"
            );
        }
    }
}

#[test]
fn electricity_submission_omits_nonbinding_conditional_client_gaps() {
    let profile =
        fs::read_to_string(package().join("submissions/eu-electricity-cybersecurity.yaml"))
            .expect("electricity submission profile");
    for (section, clause) in [
        ("critical-process-provider-report", "art-27(3)"),
        ("supplier-perimeter-controls", "art-33(2)(a),(b),(d)-(f)"),
        ("critical-impact-procurement", "art-33(4)"),
    ] {
        assert!(profile.contains(section), "profile missing `{section}`");
        assert!(profile.contains(clause), "profile missing `{clause}`");
    }
    let package_fixture = fs::read_to_string(
        root().join("tests/fixtures/submission/critical-no-supplier/DOS-PKG.md"),
    )
    .expect("critical-no-supplier DOS-PKG fixture");
    for item in [
        "critical-process-service-providers",
        "supplier-security-evidence",
        "procurement-records",
    ] {
        assert!(
            !package_fixture.lines().any(|line| {
                line.contains("`client_item_unconfirmed` ")
                    && line.contains(&format!(": {item} is provided by the client"))
            }),
            "nonbinding conditional item `{item}` appears as a package gap"
        );
    }
}

#[test]
fn electricity_source_profile_selects_its_clause_set() {
    let profile = fs::read_to_string(package().join("profiles/eu-electricity-cybersecurity.yaml"))
        .expect("electricity source profile");
    assert!(profile.contains("schemaVersion: source-profile-v1"));
    assert!(profile.contains("name: eu-electricity-cybersecurity"));
    assert!(profile.contains("id: electricity-cybersecurity-2024-1366"));
    assert!(profile.contains("version: \"2025-09-14\""));
}

#[test]
fn every_clause_set_file_loads_and_has_an_empty_context_case() {
    let sets = clause_set_files();
    assert!(!sets.is_empty(), "no clause sets");
    for (file, key) in sets {
        let stem = file.trim_end_matches(".json");
        let empty = fixtures().join("evaluate").join(stem).join("empty.tsv");
        let case = read_case(&empty);
        assert_eq!(case.query.key, key, "{}", empty.display());
        assert!(case.query.context.is_empty(), "{}", empty.display());
    }
}

#[test]
fn each_invalid_case_raises_its_diagnostic() {
    let Ok(entries) = fs::read_dir(fixtures().join("invalid")) else {
        return;
    };
    let mut cases: Vec<PathBuf> = entries.map(|e| e.expect("case").path()).collect();
    cases.sort();
    let mut failures = Vec::new();
    for case in cases {
        let name = case
            .file_name()
            .expect("case name")
            .to_string_lossy()
            .into_owned();
        let read = |file: &str| {
            fs::read_to_string(case.join(file))
                .unwrap_or_else(|e| panic!("invalid/{name}/{file}: {e}"))
        };
        let expected: Vec<String> = read("expected-diagnostic.txt")
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect();
        let command = read("command.txt");
        let command = command.trim();
        let module = scratch(&name);
        copy_tree(&package(), &module);
        for path in files(&case) {
            let file = path.to_string_lossy();
            if file != "expected-diagnostic.txt" && file != "command.txt" {
                let target = module.join(&path);
                fs::create_dir_all(target.parent().expect("parent")).expect("create dir");
                fs::copy(case.join(&path), target).expect("overlay");
            }
        }
        let outcome = if command == "publish-check" {
            publish_check(&module)
        } else {
            let key = command
                .strip_prefix("evaluate ")
                .unwrap_or_else(|| panic!("invalid/{name}/command.txt: {command}"));
            evaluate(&module, &Query::parse(key, Vec::new()))
        };
        let missing: Vec<&String> = expected
            .iter()
            .filter(|want| !outcome.text.contains(want.as_str()))
            .collect();
        if outcome.success || !missing.is_empty() {
            failures.push(format!(
                "invalid/{name}: expected {missing:?} (exit ok: {})\n  {}",
                outcome.success,
                outcome.text.trim()
            ));
        }
        let _ = fs::remove_dir_all(&module);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
