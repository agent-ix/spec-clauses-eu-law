//! Evaluate the shipped UNECE vehicle cybersecurity and software-update profiles.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;
use support::{
    Query, commit, commit_all, dossier_bin, dossier_module_args, evaluate, files, package, quire,
    quoin, root, run, scratch,
};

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

fn assert_docx_row(xml: &str, section: &str, expected: &str) {
    let row = xml
        .split("<w:tr>")
        .find(|row| row.contains(section))
        .unwrap_or_else(|| panic!("DOCX omitted applicability row {section}"));
    assert!(row.contains(expected), "DOCX row {section}: {row}");
}

fn assert_docx_gap(xml: &str, id: &str) {
    let paragraph = xml
        .split("<w:p")
        .find(|paragraph| paragraph.contains("client_item_unconfirmed") && paragraph.contains(id))
        .unwrap_or_else(|| panic!("DOCX omitted diagnostic paragraph for {id}"));
    assert!(
        paragraph.contains(id),
        "DOCX gap paragraph for {id}: {paragraph}"
    );
}

fn add_modules(command: &mut Command) {
    for arg in dossier_module_args() {
        command.arg(arg);
    }
}

fn dossier(action: &str, scope: &Path, home: &Path) -> Command {
    let mut command = Command::new(dossier_bin());
    command
        .args([action, "--scope"])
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
    let release_verify = scope.join("release-verify.json");
    if release_verify.is_file() {
        command.arg("--release-verify").arg(release_verify);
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
        Command::new(dossier_bin())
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
    // The release-verification input names this first commit as its baseline.
    commit(scope, &[".ix"]);
    commit_all(scope);
    assert_status(&mut dossier("generate", scope, home), 1);
    fs::read_to_string(scope.join("dossier/DOS-PKG.md")).expect("generated submission")
}

/// Trace: FR-032-AC-1, FR-032-AC-2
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
        clause_outcomes(
            R156,
            &[
                "r156_vehicle_in_scope=yes",
                "r156_vehicle_approved_to_01_series_and_registered=yes",
            ]
        ),
        [
            ("7.1.1.3".to_owned(), "binding".to_owned()),
            ("7.1.2.2".to_owned(), "binding".to_owned()),
            ("7.1.2.3".to_owned(), "binding".to_owned()),
            ("7.1.2.5".to_owned(), "binding".to_owned()),
            ("7.1.4".to_owned(), "binding".to_owned()),
            ("7.2.1.2".to_owned(), "binding".to_owned()),
        ]
    );
    assert_eq!(
        clause_outcomes(
            R156,
            &[
                "r156_vehicle_in_scope=yes",
                "r156_vehicle_approved_to_01_series_and_registered=no",
            ]
        )
        .iter()
        .map(|(_, outcome)| outcome.as_str())
        .collect::<Vec<_>>(),
        [
            "binding",
            "binding",
            "binding",
            "binding",
            "not_binding",
            "binding"
        ]
    );
    assert_eq!(
        clause_outcomes(R156, &["r156_vehicle_in_scope=yes"])
            .iter()
            .map(|(_, outcome)| outcome.as_str())
            .collect::<Vec<_>>(),
        [
            "binding",
            "binding",
            "binding",
            "binding",
            "unresolved",
            "binding"
        ]
    );
    assert_eq!(
        clause_outcomes(R156, &["r156_vehicle_in_scope=no"])
            .iter()
            .map(|(_, outcome)| outcome.as_str())
            .collect::<Vec<_>>(),
        [
            "not_binding",
            "not_binding",
            "not_binding",
            "not_binding",
            "not_binding",
            "not_binding"
        ]
    );
}

/// Trace: FR-032-AC-3, FR-032-AC-4, FR-032-AC-5
#[test]
#[ignore = "needs Dossier at DOSSIER_REV in the Makefile; set DOSSIER_BIN"]
fn unece_submission_exports_committed_applicability_and_evidence_gaps() {
    let fixture = root().join("tests/fixtures/unece-export");
    let declaration = fs::read_to_string(fixture.join(".ix/source-profile.yaml"))
        .expect("committed fixture declaration");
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
    let scope = work.join("generated-consumer");
    fs::create_dir_all(&scope).expect("generated comparison scope");
    fs::copy(
        fixture.join("release-verify.json"),
        scope.join("release-verify.json"),
    )
    .expect("copy release-verification input");
    let package_doc = generate(&scope, &home, &declaration);
    let release_record = fs::read_to_string(scope.join("dossier/DOS-REL.md"))
        .expect("generated DOS-REL from --release-verify");
    assert!(release_record.contains("UNECE-REL-1"), "{release_record}");
    assert!(
        release_record.contains("Status: released"),
        "{release_record}"
    );
    assert!(
        !release_record.contains("no_release_verify_input"),
        "the supplied --release-verify result was not consumed:\n{release_record}"
    );
    for (section, expected) in [
        ("cybersecurity-management-system", "applies"),
        ("annual-monitoring-report", "applies"),
        ("vehicle-type-risk-and-controls", "applies"),
        ("software-update-management", "applies"),
        ("registered-01-series-update-restriction", "applies"),
        ("rxswin-use-and-protection", "applies"),
    ] {
        let row = package_doc
            .lines()
            .find(|line| line.starts_with(&format!("| {section} |")))
            .unwrap_or_else(|| panic!("missing {section} package section:\n{package_doc}"));
        assert!(row.contains(&format!("| {expected} |")), "{row}");
    }
    for item in [
        "unece-csms-governance",
        "vehicle-cybersecurity-monitoring-report",
        "vehicle-annex-5-threat-analysis",
        "vehicle-mitigation-substitutions",
        "vehicle-risk-assessment-context",
        "vehicle-vulnerability-findings",
        "vehicle-software-update-change-report",
        "vehicle-update-configuration-records",
        "vehicle-rx-swin-auditable-register",
        "vehicle-01-series-registration-coverage",
        "vehicle-release-identity-linkage",
        "vehicle-rxswin-access-and-protection",
    ] {
        assert!(
            package_doc
                .lines()
                .any(|line| line.contains("client_item_unconfirmed") && line.contains(item)),
            "missing client evidence gap for {item}:\n{package_doc}"
        );
    }

    for path in ["applicability.json", "release-verify.json"] {
        assert_eq!(
            fs::read(scope.join(path)).expect("generated fixture input"),
            fs::read(fixture.join(path)).expect("committed fixture input"),
            "generated fixture input differs: {path}"
        );
    }
    for directory in ["bindings", "dossier"] {
        let generated_files = files(&scope.join(directory));
        assert_eq!(
            generated_files,
            files(&fixture.join(directory)),
            "generated and committed {directory} file sets differ"
        );
        for path in generated_files {
            assert_eq!(
                fs::read(scope.join(directory).join(&path)).expect("generated fixture file"),
                fs::read(fixture.join(directory).join(&path)).expect("committed fixture file"),
                "generated fixture differs: {directory}/{}",
                path.display()
            );
        }
    }

    let docx = work.join("unece-vehicle-cybersecurity.docx");
    commit_all(&scope);
    let mut export = dossier("export", &scope, &home);
    export
        .args(["--to", "docx", "--output"])
        .arg(&docx)
        .arg("--quire")
        .arg(quire());
    if let Some(tool_dir) = std::env::var_os("REG_TOOLS_BIN") {
        let mut paths = vec![Path::new(&tool_dir).to_path_buf()];
        paths.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        export.env(
            "PATH",
            std::env::join_paths(paths).expect("export tool PATH"),
        );
    }
    let output = export.output().expect("run UNECE DOCX export");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "incomplete package should export with status 1\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        docx.metadata().is_ok_and(|metadata| metadata.len() > 0),
        "exit 1 should still produce the incomplete DOCX\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    let document = run(Command::new("unzip")
        .args(["-p"])
        .arg(&docx)
        .arg("word/document.xml"));
    assert!(document.success, "{}", document.text);
    assert_docx_row(
        &document.stdout,
        "registered-01-series-update-restriction",
        "applies",
    );
    assert_docx_row(&document.stdout, "software-update-management", "applies");
    for item in [
        "unece-csms-governance",
        "vehicle-cybersecurity-monitoring-report",
        "vehicle-annex-5-threat-analysis",
        "vehicle-mitigation-substitutions",
        "vehicle-risk-assessment-context",
        "vehicle-vulnerability-findings",
        "vehicle-software-update-change-report",
        "vehicle-update-configuration-records",
        "vehicle-rx-swin-auditable-register",
        "vehicle-01-series-registration-coverage",
        "vehicle-release-identity-linkage",
        "vehicle-rxswin-access-and-protection",
    ] {
        assert_docx_gap(&document.stdout, item);
    }
}

/// Trace: FR-032-AC-1, FR-032-AC-3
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
    assert!(submission.contains("vehicle-software-update-change-report"));
    assert!(submission.contains("confirmation of safe and secure execution"));
    assert!(submission.contains("technical-feasibility assessment for any infeasible measure"));
    for item in [
        "vehicle-cybersecurity-monitoring-report",
        "vehicle-annex-5-threat-analysis",
        "vehicle-mitigation-substitutions",
        "vehicle-update-configuration-records",
        "vehicle-rx-swin-auditable-register",
        "vehicle-01-series-registration-coverage",
        "vehicle-release-identity-linkage",
        "vehicle-rxswin-access-and-protection",
    ] {
        assert!(
            submission.contains(item),
            "submission profile missing {item}"
        );
    }
    assert!(
        !submission.contains("verified-signed-release"),
        "a repository release signature alone is not vehicle-specific evidence"
    );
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
    for (path, version, title, identifier, official_url, attribution) in [
        (
            "clauses/unece-r155-2025-01-10.json",
            "2025-01-10",
            "UN Regulation No. 155 — Cyber security and cyber security management system",
            "UN Regulation No. 155 [2025/5], Supplement 3 to the original version, in force 10 January 2025",
            "https://eur-lex.europa.eu/eli/reg/2025/5/oj/eng",
            "Source: https://eur-lex.europa.eu/eli/reg/2025/5/oj/eng | UN/ECE Regulation No. 155, OJ L 2025/5, incorporating valid text to 10 January 2025. This set contains original summaries and changes made.",
        ),
        (
            "clauses/unece-r156-2026-06-04.json",
            "2026-06-04",
            "UN Regulation No. 156 — Software update and software update management system",
            "UN Regulation No. 156, base text ECE/TRANS/WP.29/2020/80 (OJ L 82, 9 March 2021, pp. 60–74 [2021/388]), as amended by the 01 series effective 4 June 2026; ECE/TRANS/WP.29/2025/142 as amended by paragraph 78(c) of ECE/TRANS/WP.29/1188",
            "https://documents.un.org/api/symbol/access?s=ECE/TRANS/WP.29/2025/142&l=en&t=pdf",
            "Source: https://unece.org/sites/default/files/2025-09/ECE-TRANS-WP29-2025-142e.pdf | 01 series effective 4 June 2026, confirmed by <https://treaties.un.org/doc/Publication/CN/2026/CN.237.2026-Eng.pdf>. This set contains original summaries and changes made.",
        ),
    ] {
        let set: Value = serde_json::from_str(
            &fs::read_to_string(package().join(path)).expect("clause-set file"),
        )
        .expect("clause-set JSON");
        assert_eq!(set["version"], version, "wrong source edition for {path}");
        assert_eq!(
            set["source"]["title"], title,
            "wrong source title for {path}"
        );
        assert_eq!(
            set["source"]["identifier"], identifier,
            "wrong source edition for {path}"
        );
        assert_eq!(
            set["source"]["officialUrl"], official_url,
            "wrong official source for {path}"
        );
        assert_eq!(
            set["rights"]["attribution"], attribution,
            "wrong source attribution for {path}"
        );
        assert_eq!(set["rights"]["text"], "original");
        let clauses = set["clauses"].as_array().expect("clause list");
        if path.contains("r155") {
            let risk = clauses
                .iter()
                .find(|clause| clause["id"] == "7.3.3-7.3.4")
                .expect("R155 risk clause");
            for term in [
                "Annex 5 Part A",
                "Parts B and C",
                "not relevant or not sufficient",
                "another appropriate mitigation",
                "before 1 July 2024",
                "before 1 July 2029",
                "feasibility assessment",
                "approval authority",
            ] {
                assert!(risk["text"].as_str().expect("risk text").contains(term));
            }
            let reporting = clauses
                .iter()
                .find(|clause| clause["id"] == "7.4.1")
                .expect("R155 reporting clause");
            for term in ["at least once a year", "more frequently when relevant"] {
                assert!(
                    reporting["text"]
                        .as_str()
                        .expect("reporting text")
                        .contains(term)
                );
            }
        } else {
            let ids: Vec<_> = clauses
                .iter()
                .map(|clause| clause["id"].as_str().expect("clause id"))
                .collect();
            assert_eq!(
                ids,
                [
                    "7.1.1.3", "7.1.2.2", "7.1.2.3", "7.1.2.5", "7.1.4", "7.2.1.2"
                ]
            );
            assert_eq!(
                clauses[4]["applicability"]["terms"][1]["dimension"],
                "r156_vehicle_approved_to_01_series_and_registered"
            );
            assert_eq!(
                clauses[5]["applicability"]["dimension"],
                "r156_vehicle_in_scope"
            );
            assert!(
                clauses[3]["text"]
                    .as_str()
                    .expect("update text")
                    .contains("safely and securely")
            );
        }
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
