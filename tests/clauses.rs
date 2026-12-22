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

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use support::{
    Query, clause_set_files, copy_tree, evaluate, files, fixtures, module_named, package,
    publish_check, quoin, root, run, scratch,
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

    let dossier_dir = work.join("dossier");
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
}

#[test]
fn eu_submission_profiles_generate_applicability_and_evidence_gaps() {
    let work = scratch("eu-report-profiles");
    let ix_home = work.join("ix-home");
    let module_root = ix_home.join("filament/modules/spec-clauses-eu-law");
    let process_root = work.join("modules/spec-artifacts-process");
    let security_root = work.join("modules/spec-objects-security");
    copy_tree(&package(), &module_root);
    copy_tree(&module_named("spec-artifacts-process"), &process_root);
    copy_tree(&module_named("spec-objects-security"), &security_root);

    let profiles = [
        (
            "eu-mdr-software",
            "eu-mdr-software",
            "  mobile_platform: yes\n",
            "risk-management",
            "software-environment-prerequisites",
        ),
        (
            "eu-ai-act-annex-iv",
            "eu-ai-act-annex-iv",
            "  ai_high_risk: yes\n  ai_role: provider\n  ai_annex_iv_8_applicable: yes\n  ai_annex_iv_9_applicable: yes\n",
            "conformity-declaration",
            "eu-conformity-declaration",
        ),
        (
            "eu-gdpr-records-and-dpia",
            "eu-gdpr-records-and-dpia",
            "  gdpr_role: controller\n  high_risk_processing: yes\n  article_30_records_applicability: applies\n",
            "impact-assessment",
            "necessity-and-proportionality-assessment",
        ),
    ];

    for (source_profile, submission, context, section_id, expected_gap) in profiles {
        let scope = work.join(format!("consumer-{source_profile}"));
        fs::create_dir_all(scope.join(".ix")).expect("consumer config directory");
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
            .args(["--module"])
            .arg(&security_root)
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
        assert!(
            package_doc.contains(section_id),
            "missing section {section_id}:\n{package_doc}"
        );
        assert!(
            package_doc.contains("client_item_unconfirmed") && package_doc.contains(expected_gap),
            "missing expected client evidence gap {expected_gap}:\n{package_doc}"
        );
        assert!(
            package_doc.contains("applies") || package_doc.contains("unresolved"),
            "package does not report clause applicability:\n{package_doc}"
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

#[test]
fn eu_report_profiles_cover_mdr_ai_act_and_gdpr_evidence() {
    let submissions = package().join("submissions");
    for (file, expected_name) in [
        ("eu-mdr-software.yaml", "eu-mdr-software"),
        ("eu-ai-act-annex-iv.yaml", "eu-ai-act-annex-iv"),
        ("eu-gdpr-records-and-dpia.yaml", "eu-gdpr-records-and-dpia"),
    ] {
        let path = submissions.join(file);
        let text =
            fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert!(
            text.lines()
                .any(|line| line == "schemaVersion: submission-profile-v1")
        );
        let profile = parse_submission_profile(&text, &path);
        assert_eq!(profile.name, expected_name, "{}", path.display());
        validate_submission_profile(&profile, &path);
    }
}

struct ClauseReference {
    authority: String,
    set_id: String,
    version: String,
    ids: Vec<String>,
}

#[derive(Default)]
struct SubmissionSection {
    id: String,
    references: Vec<ClauseReference>,
    documents: Vec<String>,
    client_items: Vec<String>,
}

struct SubmissionProfile {
    name: String,
    sections: Vec<SubmissionSection>,
}

fn parse_inline_values(value: &str) -> Vec<String> {
    value
        .trim()
        .strip_prefix('[')
        .and_then(|value| value.strip_suffix(']'))
        .expect("inline list")
        .split(',')
        .map(|entry| entry.trim().trim_matches('"').to_owned())
        .filter(|entry| !entry.is_empty())
        .collect()
}

fn parse_set_identity(value: &str) -> (String, String, String) {
    let values: BTreeMap<_, _> = value
        .trim()
        .strip_prefix("- set: {")
        .and_then(|value| value.strip_suffix('}'))
        .expect("inline clause set identity")
        .split(',')
        .map(|entry| {
            let (key, value) = entry.trim().split_once(':').expect("set identity pair");
            (key.trim(), value.trim().trim_matches('"'))
        })
        .collect();
    (
        values.get("authority").expect("authority").to_string(),
        values.get("id").expect("set id").to_string(),
        values.get("version").expect("version").to_string(),
    )
}

fn parse_submission_profile(text: &str, path: &Path) -> SubmissionProfile {
    let mut name = None;
    let mut sections = Vec::new();
    let mut in_client_items = false;
    let mut pending_reference: Option<(String, String, String)> = None;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("name: ") {
            name = Some(value.to_owned());
        } else if let Some(value) = line.strip_prefix("  - id: ") {
            in_client_items = false;
            sections.push(SubmissionSection {
                id: value.trim().to_owned(),
                ..SubmissionSection::default()
            });
        } else if let Some(value) = line.strip_prefix("      - set: ") {
            pending_reference = Some(parse_set_identity(&format!("- set: {value}")));
        } else if let Some(value) = line.strip_prefix("        ids: ") {
            let (authority, set_id, version) =
                pending_reference.take().expect("ids follow a clause set");
            sections
                .last_mut()
                .expect("clause belongs to a section")
                .references
                .push(ClauseReference {
                    authority,
                    set_id,
                    version,
                    ids: parse_inline_values(value),
                });
        } else if let Some(value) = line.strip_prefix("    documents: ") {
            in_client_items = false;
            sections
                .last_mut()
                .expect("documents belong to a section")
                .documents
                .extend(parse_inline_values(value));
        } else if line == "    clientProvided:" {
            in_client_items = true;
        } else if in_client_items {
            if let Some(value) = line.strip_prefix("      - id: ") {
                sections
                    .last_mut()
                    .expect("client item belongs to a section")
                    .client_items
                    .push(value.trim().to_owned());
            }
        }
    }
    SubmissionProfile {
        name: name.unwrap_or_else(|| panic!("{}: missing profile name", path.display())),
        sections,
    }
}

fn validate_submission_profile(profile: &SubmissionProfile, path: &Path) {
    let registered_documents = [
        "anomalies",
        "architecture",
        "device-description",
        "records-of-processing",
        "release-record",
        "risk-management",
        "risk-management-plan",
        "security-controls",
        "software-description",
        "soup",
        "srs",
        "threat-model",
        "verification-report",
        "vulnerability-management-plan",
    ];
    let clause_files = clause_set_files();
    let mut selected: BTreeMap<(String, String, String), BTreeSet<String>> = BTreeMap::new();
    assert!(
        !profile.sections.is_empty(),
        "{}: no sections",
        path.display()
    );
    for section in &profile.sections {
        assert!(
            !section.id.is_empty(),
            "{}: empty section id",
            path.display()
        );
        assert!(
            !section.references.is_empty(),
            "{}: section {} has no clause mapping",
            path.display(),
            section.id
        );
        assert!(
            !section.documents.is_empty() || !section.client_items.is_empty(),
            "{}: section {} has no evidence mapping",
            path.display(),
            section.id
        );
        for document in &section.documents {
            assert!(
                registered_documents.contains(&document.as_str()),
                "{}: section {} names unregistered Dossier kind {document}",
                path.display(),
                section.id
            );
        }
        for reference in &section.references {
            let key = (
                reference.authority.clone(),
                reference.set_id.clone(),
                reference.version.clone(),
            );
            let file = clause_file_for(&clause_files, &key);
            let set: serde_json::Value = serde_json::from_str(
                &fs::read_to_string(package().join("clauses").join(&file))
                    .expect("clause set file"),
            )
            .expect("clause set JSON");
            for id in &reference.ids {
                let clause = set["clauses"]
                    .as_array()
                    .expect("clauses array")
                    .iter()
                    .find(|clause| clause["id"] == *id)
                    .unwrap_or_else(|| {
                        panic!(
                            "{}: undeclared clause {}/{}/{} {id}",
                            path.display(),
                            reference.authority,
                            reference.set_id,
                            reference.version
                        )
                    });
                assert!(
                    selected.entry(key.clone()).or_default().insert(id.clone()),
                    "{}: duplicate clause {}/{}/{} {id}",
                    path.display(),
                    reference.authority,
                    reference.set_id,
                    reference.version
                );
                for output in clause["expectedOutputs"]
                    .as_array()
                    .expect("expected outputs")
                    .iter()
                    .map(|value| value.as_str().expect("output kind"))
                {
                    assert!(
                        has_evidence_mapping(output, section),
                        "{}: section {} leaves expected output {output} unmapped",
                        path.display(),
                        section.id
                    );
                }
            }
        }
    }
    for (key, ids) in selected {
        let file = clause_file_for(&clause_files, &key);
        let set: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(package().join("clauses").join(file)).expect("clause set file"),
        )
        .expect("clause set JSON");
        let declared: BTreeSet<_> = set["clauses"]
            .as_array()
            .expect("clauses array")
            .iter()
            .map(|clause| clause["id"].as_str().expect("clause id").to_owned())
            .collect();
        assert_eq!(ids, declared, "{}: incomplete clause set", path.display());
    }
}

fn clause_file_for(files: &[(String, String)], key: &(String, String, String)) -> String {
    let expected = format!("{}/{}@{}", key.0, key.1, key.2);
    files
        .iter()
        .find(|(_, identity)| identity == &expected)
        .map(|(file, _)| file.clone())
        .unwrap_or_else(|| panic!("unresolved clause-set identity {expected}"))
}

fn has_evidence_mapping(output: &str, section: &SubmissionSection) -> bool {
    let has_document = |document: &str| section.documents.iter().any(|value| value == document);
    let has_client_item = |fragment: &str| {
        section
            .client_items
            .iter()
            .any(|value| value.contains(fragment))
    };
    match output {
        "risk-management-records" => {
            has_document("risk-management") || has_document("risk-management-plan")
        }
        "security-risk-records" => {
            has_document("security-controls") || has_client_item("risk-assessment")
        }
        "it-requirements-statement" => {
            has_client_item("requirements")
                || has_client_item("operating-environment")
                || has_client_item("prerequisites")
        }
        "software-architecture" => has_document("architecture"),
        "software-requirements" => has_document("srs"),
        "verification-records" => has_document("verification-report"),
        "anomaly-list" => has_document("anomalies"),
        "release-record" => has_document("release-record"),
        "soup-list" => has_document("soup"),
        "records-of-processing" => has_document("records-of-processing"),
        "written-procedure" => has_client_item("procedure") || has_client_item("instructions"),
        "conformity-declaration" => has_client_item("conformity-declaration"),
        "post-market-monitoring-plan" => has_client_item("monitoring-plan"),
        "data-lineage" => has_client_item("data-provenance"),
        "human-oversight-design" => has_client_item("oversight"),
        "model-description" => {
            has_document("software-description") || has_document("device-description")
        }
        "privacy-by-default-settings" => has_client_item("privacy"),
        "data-flow-model" => has_client_item("data-flow"),
        "backup-restore-record" => has_client_item("backup-and-restore"),
        "processing-access-control" => has_client_item("access-control"),
        "training-record" => has_client_item("training-records"),
        "dpia" => has_document("records-of-processing"),
        other => panic!("unhandled expected output `{other}`"),
    }
}
