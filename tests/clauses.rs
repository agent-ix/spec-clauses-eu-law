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
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::Value;
use support::{
    Query, clause_set_files, copy_tree, evaluate, files, fixtures, module_named, package,
    publish_check, quire, quoin, root, run, scratch,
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
    let work = scratch("electricity-submission");
    let ix_home = work.join("ix-home");
    let module_root = ix_home.join("filament/modules/spec-clauses-eu-law");
    let process_root = work.join("modules/spec-artifacts-process");
    copy_tree(&package(), &module_root);
    copy_tree(&module_named("spec-artifacts-process"), &process_root);
    copy_tree(
        &module_named("spec-artifacts-process"),
        &ix_home.join("filament/modules/spec_artifacts_process"),
    );
    for name in [
        "spec-artifacts-iso",
        "spec-objects-architecture",
        "spec-objects-business",
        "spec-objects-safety",
        "spec-objects-security",
    ] {
        copy_tree(
            &module_named(name),
            &ix_home
                .join("filament/modules")
                .join(name.replace('-', "_")),
        );
    }

    let scope = work.join("consumer");
    fs::create_dir_all(scope.join(".ix")).expect("consumer config directory");
    fs::create_dir_all(scope.join("spec")).expect("consumer spec root");
    fs::write(
        scope.join(".ix/source-profile.yaml"),
        "profile: eu-electricity-cybersecurity\ncontext:\n  entity_impact: critical\n  supplier_supports_perimeter: no\n  critical_impact_processes: no\n  provider_serves_critical_impact_process: no\n  procurement_scope: other\n",
    )
    .expect("consumer source-profile selection");

    let bindings = work.join("bindings");
    let evaluated = run(Command::new(quoin())
        .args(["profile", "evaluate", "--out-dir"])
        .arg(&bindings)
        .current_dir(&scope)
        .env("IX_HOME", &ix_home));
    assert!(
        evaluated.success,
        "quoin profile evaluate:\n{}",
        evaluated.text
    );
    let applicability = work.join("applicability.json");
    fs::write(&applicability, evaluated.stdout).expect("source-profile evaluation");
    let binding = bindings.join("01-electricity-cybersecurity-2024-1366.json");
    assert!(
        binding.is_file(),
        "{}: binding report missing",
        binding.display()
    );

    let dossier_dir = scope.join("dossier");
    let generated = run(Command::new(quoin())
        .args(["dossier", "generate", "--scope"])
        .arg(&scope)
        .args(["--module"])
        .arg(&module_root)
        .args(["--module"])
        .arg(&process_root)
        .args([
            "--submission",
            "eu-electricity-cybersecurity",
            "--version",
            "1.0",
            "--as-of",
            "2026-12-21T00:00:00Z",
            "--applicability",
        ])
        .arg(&applicability)
        .arg("--clause-binding")
        .arg(&binding)
        .arg("--out")
        .arg(&dossier_dir)
        .current_dir(&scope)
        .env("IX_HOME", &ix_home));
    assert!(
        generated.text.contains("wrote DOS-PKG "),
        "quoin dossier generate did not produce a package:\n{}",
        generated.text
    );
    assert!(
        !generated.success,
        "the intentionally incomplete demonstration package should exit 1"
    );
    let package_doc =
        fs::read_to_string(dossier_dir.join("DOS-PKG.md")).expect("generated DOS-PKG");
    for item in [
        "critical-process-service-providers",
        "supplier-security-evidence",
        "procurement-records",
    ] {
        assert!(
            !package_doc.lines().any(|line| {
                line.contains("`client_item_unconfirmed` ")
                    && line.contains(&format!(": {item} is provided by the client"))
            }),
            "nonbinding conditional item `{item}` appears as a package gap"
        );
    }
    assert!(
        package_doc.contains(
            "supplier-assessment-recommendations | Supplier assessment recommendations | does not apply"
        ),
        "Article 35 package section should not apply to other procurement scope\n{package_doc}"
    );
    assert!(
        !package_doc.contains("`section_document_incomplete` supplier-assessment-recommendations"),
        "nonbinding Article 35 section created a DOS-RMM gap\n{package_doc}"
    );
    assert!(
        package_doc
            .lines()
            .any(|line| line.starts_with("| common-framework |") && line.contains("DOS-SEC")),
        "applicable common framework section did not select DOS-SEC\n{package_doc}"
    );
    let rmm = fs::read_to_string(dossier_dir.join("DOS-RMM.md")).expect("generated DOS-RMM");
    assert!(
        !rmm.contains("no_clause_binding"),
        "DOS-RMM did not receive its clause-binding report\n{rmm}"
    );
    let security = fs::read_to_string(dossier_dir.join("DOS-SEC.md")).expect("generated DOS-SEC");
    assert!(
        security.matches("`no_security_control` DOS-SEC").count() == 1
            && security.matches("`no_audit_event` DOS-SEC").count() == 1,
        "empty scope should report the missing DOS-SEC control and audit inputs\n{security}"
    );

    let fixture_scope = root().join("tests/fixtures/electricity-export");
    let fixture_dossier = fixture_scope.join("dossier");
    for relative in files(&fixture_dossier) {
        let expected = fs::read_to_string(fixture_dossier.join(&relative))
            .unwrap_or_else(|error| panic!("{}: {error}", relative.display()));
        let actual = fs::read_to_string(dossier_dir.join(&relative))
            .unwrap_or_else(|error| panic!("{}: {error}", relative.display()));
        assert_eq!(
            actual,
            expected,
            "stale generated export fixture {}",
            relative.display()
        );
    }

    let docx = work.join("electricity-dossier.docx");
    let mut export = Command::new(quoin());
    export
        .args(["dossier", "export", "--scope"])
        .arg(&fixture_scope)
        .arg("--out")
        .arg(&fixture_dossier)
        .args(["--module"])
        .arg(&module_root)
        .args(["--module"])
        .arg(&process_root)
        .args([
            "--submission",
            "eu-electricity-cybersecurity",
            "--version",
            "1.0",
            "--as-of",
            "2026-12-21T00:00:00Z",
            "--applicability",
        ])
        .arg(fixture_scope.join("applicability.json"))
        .arg("--clause-binding")
        .arg(fixture_scope.join("bindings/01-electricity-cybersecurity-2024-1366.json"))
        .args(["--to", "docx", "--output"])
        .arg(&docx)
        .arg("--quire")
        .arg(quire())
        .current_dir(&scope)
        .env("IX_HOME", &ix_home);
    for name in [
        "spec-artifacts-iso",
        "spec-objects-architecture",
        "spec-objects-business",
        "spec-objects-safety",
        "spec-objects-security",
    ] {
        export.arg("--module").arg(module_named(name));
    }
    let exported = export
        .output()
        .unwrap_or_else(|error| panic!("{}: {error}", quoin().display()));
    let exported_text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&exported.stdout),
        String::from_utf8_lossy(&exported.stderr)
    );
    assert!(
        exported.status.code() == Some(1),
        "an incomplete package should exit 1\n{exported_text}"
    );
    assert!(
        docx.is_file(),
        "Quire did not write the DOCX:\n{exported_text}"
    );
    let document = run(Command::new("unzip")
        .args(["-p"])
        .arg(&docx)
        .arg("word/document.xml"));
    assert!(
        document.success,
        "could not read DOCX document.xml:\n{}",
        document.text
    );
    let article_35_row = document
        .stdout
        .split("<w:tr")
        .find(|row| row.contains("supplier-assessment-recommendations"))
        .expect("Article 35 recommendation row in DOCX");
    assert!(
        article_35_row.contains("does not apply"),
        "DOCX omitted Article 35 non-applicability:\n{article_35_row}"
    );
    let client_gap = document
        .stdout
        .split("<w:p")
        .find(|paragraph| paragraph.contains("client_item_unconfirmed"))
        .expect("DOS-PKG client gap paragraph in DOCX");
    assert!(
        client_gap.contains("approved-control-mapping")
            && client_gap.contains("provided by the client"),
        "DOCX omitted named DOS-PKG client gap:\n{client_gap}"
    );
    for gap in ["no_security_control", "no_audit_event"] {
        assert!(
            document
                .stdout
                .split("<w:p")
                .any(|paragraph| { paragraph.contains(gap) && paragraph.contains("DOS-SEC") }),
            "DOCX omitted DOS-SEC gap `{gap}`:\n{}",
            document.stdout
        );
    }
}

#[test]
fn eu_submission_profiles_generate_applicability_and_evidence_gaps() {
    let work = scratch("eu-report-profiles");
    let ix_home = work.join("ix-home");
    let module_root = ix_home.join("filament/modules/spec-clauses-eu-law");
    let process_root = work.join("modules/spec-artifacts-process");
    copy_tree(&package(), &module_root);
    copy_tree(&module_named("spec-artifacts-process"), &process_root);

    let profiles = [
        (
            "eu-mdr-software",
            "eu-mdr-software",
            "  mobile_platform: no\n",
            "risk-management",
            "applies",
            "mobile-platform-conditions",
            "does not apply",
            "software-environment-prerequisites",
        ),
        (
            "eu-ai-act-annex-iv",
            "eu-ai-act-annex-iv",
            "  ai_high_risk: yes\n  ai_role: provider\n  ai_annex_iv_8_applicable: yes\n  ai_annex_iv_9_applicable: no\n",
            "conformity-declaration",
            "applies",
            "post-market-monitoring",
            "does not apply",
            "eu-conformity-declaration",
        ),
        (
            "eu-gdpr-records-and-dpia",
            "eu-gdpr-records-and-dpia",
            "  gdpr_role: controller\n  high_risk_processing: yes\n  article_30_records_applicability: applies\n",
            "impact-assessment",
            "applies",
            "processor-records-of-processing",
            "does not apply",
            "necessity-and-proportionality-assessment",
        ),
    ];

    for (
        source_profile,
        submission,
        context,
        applicable_section,
        applicable_status,
        inapplicable_section,
        inapplicable_status,
        expected_gap,
    ) in profiles
    {
        let scope = work.join(format!("consumer-{source_profile}"));
        fs::create_dir_all(scope.join(".ix")).expect("consumer config directory");
        fs::create_dir_all(scope.join("spec")).expect("consumer specification directory");
        fs::write(
            scope.join(".ix/source-profile.yaml"),
            format!("profile: {source_profile}\ncontext:\n{context}"),
        )
        .expect("source-profile selection");

        let bindings = work.join(format!("bindings-{source_profile}"));
        let evaluated = run(Command::new(quoin())
            .args(["profile", "evaluate", "--out-dir"])
            .arg(&bindings)
            .current_dir(&scope)
            .env("IX_HOME", &ix_home));
        assert!(
            evaluated.success,
            "profile evaluate for {source_profile}:\n{}",
            evaluated.text
        );
        let applicability = work.join(format!("applicability-{source_profile}.json"));
        fs::write(&applicability, evaluated.stdout).expect("source-profile evaluation");
        let clause_bindings: Vec<_> = files(&bindings)
            .into_iter()
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension == "json")
            })
            .map(|path| bindings.join(path))
            .collect();
        assert!(
            !clause_bindings.is_empty(),
            "no clause bindings for {source_profile}"
        );

        let output = work.join(format!("dossier-{source_profile}"));
        let mut command = Command::new(quoin());
        command
            .args(["dossier", "generate", "--scope"])
            .arg(&scope)
            .args(["--module"])
            .arg(&module_root)
            .args(["--module"])
            .arg(&process_root)
            .args([
                "--submission",
                submission,
                "--version",
                "1.0",
                "--as-of",
                "2026-12-21T00:00:00Z",
                "--applicability",
            ])
            .arg(&applicability);
        for binding in &clause_bindings {
            command.arg("--clause-binding").arg(binding);
        }
        command
            .arg("--out")
            .arg(&output)
            .current_dir(&scope)
            .env("IX_HOME", &ix_home);
        let generated = run(&mut command);
        assert!(
            generated.text.contains("wrote DOS-PKG "),
            "Dossier did not produce {submission}:\n{}",
            generated.text
        );
        assert!(
            !generated.success,
            "the intentionally incomplete {submission} example should report evidence gaps"
        );
        let package_doc = fs::read_to_string(output.join("DOS-PKG.md"))
            .unwrap_or_else(|error| panic!("{}: {error}", output.join("DOS-PKG.md").display()));
        assert_submission_section_status(&package_doc, applicable_section, applicable_status);
        assert_submission_section_status(&package_doc, inapplicable_section, inapplicable_status);
        assert!(
            package_doc
                .contains("None: every binding clause of the named clause sets is in a section."),
            "profile omitted a binding clause:\n{package_doc}"
        );
        let expected_gap_line = package_doc.lines().find(|line| {
            line.contains("client_item_unconfirmed")
                && line.contains(applicable_section)
                && line.contains(expected_gap)
        });
        assert!(
            expected_gap_line.is_some(),
            "missing client_item_unconfirmed gap for {expected_gap} in {applicable_section}:\n{package_doc}"
        );
    }
}

fn assert_submission_section_status(document: &str, section_id: &str, expected: &str) {
    let row = document
        .lines()
        .filter(|line| line.starts_with('|'))
        .map(|line| line.split('|').skip(1).map(str::trim).collect::<Vec<_>>())
        .find(|cells| cells.first() == Some(&section_id))
        .unwrap_or_else(|| panic!("missing DOS-PKG section {section_id}:\n{document}"));
    assert_eq!(
        row.get(2).copied(),
        Some(expected),
        "wrong applicability for DOS-PKG section {section_id}:\n{document}"
    );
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

/// Every clause set of the pack with its file name.
fn clause_sets() -> Vec<(String, Value)> {
    clause_set_files()
        .into_iter()
        .map(|(file, _)| {
            let text = fs::read_to_string(package().join("clauses").join(&file))
                .unwrap_or_else(|error| panic!("{file}: {error}"));
            (file, serde_json::from_str(&text).expect("clause set JSON"))
        })
        .collect()
}

/// The marker that starts a catalog entry's reason for listing no producer.
const REASON: &str = "No accepted evidence: ";

/// `(set file, clause, output, catalog entry)` for every expected output.
fn expected_outputs() -> Vec<(String, String, String, Value)> {
    let mut out = Vec::new();
    for (file, set) in clause_sets() {
        for clause in set["clauses"].as_array().expect("clauses") {
            for output in clause["expectedOutputs"].as_array().expect("outputs") {
                let name = output.as_str().expect("output name");
                out.push((
                    file.clone(),
                    clause["id"].as_str().expect("clause id").to_owned(),
                    name.to_owned(),
                    set["outputCatalog"][name].clone(),
                ));
            }
        }
    }
    assert!(!out.is_empty(), "no expected outputs");
    out
}

fn description(entry: &Value) -> &str {
    entry["description"].as_str().expect("output description")
}

fn producers(entry: &Value) -> Vec<&str> {
    entry["producers"].as_array().map_or_else(Vec::new, |list| {
        list.iter()
            .map(|kind| kind.as_str().expect("producer kind"))
            .collect()
    })
}

#[test]
#[trace("FR-006-AC-6")]
fn every_expected_output_names_a_producer_or_a_stated_reason() {
    let failures: Vec<String> = expected_outputs()
        .iter()
        .filter(|(_, _, _, entry)| {
            let reason = description(entry)
                .split_once(REASON)
                .is_some_and(|(_, reason)| !reason.trim().is_empty());
            producers(entry).is_empty() != reason
        })
        .map(|(file, clause, output, _)| format!("{file} {clause}: {output}"))
        .collect();
    assert!(
        failures.is_empty(),
        "{} expected outputs need either producers or a stated reason:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
#[trace("FR-006-AC-5", "FR-006-AC-7")]
fn every_catalog_entry_matches_the_specification_tables() {
    let spec = fs::read_to_string(root().join("spec/spec.md")).expect("pack specification");
    let (before, table) = spec
        .split_once("### EU Output Producers")
        .expect("producer table");
    let table = table.split("\n##").next().expect("producer table body");
    let mut failures = Vec::new();
    for (file, set) in clause_sets() {
        for (name, entry) in set["outputCatalog"].as_object().expect("output catalog") {
            let kind = entry["kind"].as_str().expect("output kind");
            let row = format!("| {name} | {kind} | {} |", description(entry));
            if !before.contains(&row) {
                failures.push(format!("{file}: {name}: no catalog row {row}"));
            }
            let kinds: Vec<String> = producers(entry)
                .iter()
                .map(|kind| (*kind).to_owned())
                .collect();
            let want = format!("| {name} | {} |", kinds.join(", "));
            let given = table
                .lines()
                .find(|line| line.starts_with(&format!("| {name} |")));
            let matches = given.map_or(kinds.is_empty(), |line| {
                !kinds.is_empty() && line.starts_with(&want)
            });
            if !matches {
                failures.push(format!(
                    "{file}: {name}: producer row is {given:?}, not {want}"
                ));
            }
            if kinds.iter().any(|kind| kind.contains("customer-artifact"))
                && !given.is_some_and(|line| {
                    ["customer", "manufacturer", "supplier"]
                        .iter()
                        .any(|who| line.to_lowercase().contains(who))
                })
            {
                failures.push(format!(
                    "{file}: {name}: the row does not say who supplies it"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
