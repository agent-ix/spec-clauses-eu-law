//! Evaluate the shipped machinery profile and export its dossier with Quoin and Quire.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::Value;
use support::{
    Query, commit_all, dossier_bin, dossier_module_args, evaluate, files, fixtures, package, quire,
    quoin, root, run, scratch,
};

const PROFILE: &str = "eu-machinery-cybersecurity";
const KEY: &str = "eu/machinery-2023-1230@2026-07-27-data2";
const CLAUSE_FILE: &str = "clauses/eu-machinery-2023-1230-2026-07-27-data2.json";
const BINDING: &str = "bindings/01-machinery-2023-1230.json";
const AS_OF: &str = "2027-01-20T00:00:00Z";
const UPLOAD_GAP: &str = "post-market-safety-software-log";

/// The outcome of each clause in the context.
fn outcomes(context: &[&str]) -> BTreeMap<String, String> {
    let query = Query::parse(
        KEY,
        context.iter().map(|entry| (*entry).to_owned()).collect(),
    );
    let result = evaluate(&package(), &query);
    assert!(result.success, "{}", result.text);
    result
        .stdout
        .lines()
        .skip(1)
        .map(|line| {
            let mut fields = line.split('\t');
            (
                fields.next().unwrap().to_owned(),
                fields.nth(1).unwrap().to_owned(),
            )
        })
        .collect()
}

fn assert_outcomes(context: &[&str], expected: [&str; 3]) {
    let outcomes = outcomes(context);
    for (id, expected) in [
        ("annex-iii-1.1.9", expected[0]),
        ("annex-iii-1.2.1(a),(d)", expected[1]),
        ("annex-iii-1.2.1(f)", expected[2]),
        // The rest of section 1.2.1 that has no condition of its own.
        ("annex-iii-1.2.1(b),(c),(e)", expected[1]),
        ("annex-iii-1.2.1-behaviour", expected[1]),
        ("annex-iii-1.2.1-wireless", expected[1]),
    ] {
        assert_eq!(outcomes[id], expected, "{id} in context {context:?}");
    }
}

fn set() -> Value {
    serde_json::from_str(&fs::read_to_string(package().join(CLAUSE_FILE)).expect("clause set"))
        .expect("clause set JSON")
}

fn clauses(set: &Value) -> &[Value] {
    set["clauses"].as_array().expect("clauses")
}

fn ids(set: &Value) -> Vec<&str> {
    clauses(set)
        .iter()
        .map(|clause| clause["id"].as_str().expect("id"))
        .collect()
}

/// Trace: FR-030-AC-1
#[test]
fn machinery_applicability_uses_declared_scope() {
    let scoped = [
        "machinery_annex_iii_applies=yes",
        "safety_control_system=yes",
    ];
    assert_outcomes(
        &[
            scoped[0],
            scoped[1],
            "post_market_safety_software_uploads=yes",
        ],
        ["binding", "binding", "binding"],
    );
    assert_outcomes(&scoped, ["binding", "binding", "unresolved"]);
    assert_outcomes(
        &[
            scoped[0],
            scoped[1],
            "post_market_safety_software_uploads=no",
        ],
        ["binding", "binding", "not_binding"],
    );
    assert_outcomes(
        &[scoped[0], "safety_control_system=no"],
        ["binding", "not_binding", "not_binding"],
    );
    assert_outcomes(
        &["machinery_annex_iii_applies=no"],
        ["not_binding", "not_binding", "not_binding"],
    );
    assert_outcomes(&[], ["unresolved", "unresolved", "unresolved"]);
    assert!(
        outcomes(&["machinery_annex_iii_applies=no"])
            .values()
            .all(|outcome| outcome == "not_binding")
    );
}

/// Trace: FR-030-AC-6
#[test]
fn the_conformity_route_and_the_kind_of_product_decide_their_clauses() {
    const APPLIES: &str = "machinery_annex_iii_applies=yes";
    /// A declaration, the clauses that depend on it and the ids that bind.
    const CASES: [(&str, &[&str], &[&str]); 11] = [
        (
            "machinery_conformity_route=annex_i_part_a",
            ROUTES,
            &["art-25(2)"],
        ),
        (
            "machinery_conformity_route=annex_i_part_b",
            ROUTES,
            &["art-25(3)"],
        ),
        (
            "machinery_conformity_route=not_listed",
            ROUTES,
            &["art-25(4)", "annex-vi"],
        ),
        ("machinery_self_evolving_behaviour=yes", EVOLVING, EVOLVING),
        ("machinery_self_evolving_behaviour=no", EVOLVING, &[]),
        ("machinery_sensor_remote_or_autonomous=yes", SENSOR, SENSOR),
        ("machinery_sensor_remote_or_autonomous=no", SENSOR, &[]),
        ("machinery_mobility=autonomous", MOBILE, MOBILE),
        (
            "machinery_mobility=other_mobile",
            MOBILE,
            &["annex-iii-3.3"],
        ),
        ("machinery_mobility=not_mobile", MOBILE, &[]),
        ("safety_control_system=yes", ROUTES, &[]),
    ];
    const ROUTES: &[&str] = &["art-25(2)", "art-25(3)", "art-25(4)", "annex-vi"];
    const EVOLVING: &[&str] = &[
        "annex-iii-1.2.1-self-evolving(a),(c)",
        "annex-iii-1.2.1-self-evolving(b)",
    ];
    const SENSOR: &[&str] = &["annex-iv-part-a(n)"];
    const MOBILE: &[&str] = &["annex-iii-3.2.4", "annex-iii-3.3"];
    for (declaration, clauses, bound) in CASES {
        let outcomes = outcomes(&[APPLIES, declaration]);
        for id in clauses {
            let expected = match (bound.contains(id), declaration) {
                (true, _) => "binding",
                (false, "safety_control_system=yes") => "unresolved",
                (false, _) => "not_binding",
            };
            assert_eq!(outcomes[*id], expected, "{id} with {declaration}");
        }
    }
}

/// Trace: FR-030-AC-7
#[test]
fn the_set_holds_each_stated_part_and_names_the_rest() {
    let set = set();
    let held = ids(&set);
    let unique: BTreeSet<&str> = held.iter().copied().collect();
    assert_eq!(unique.len(), held.len(), "a clause id is used twice");
    for paragraph in 1..=10 {
        let id = format!("art-10({paragraph})");
        assert!(held.contains(&id.as_str()), "no {id}");
    }
    let mut points: Vec<char> = held
        .iter()
        .filter_map(|id| id.strip_prefix("annex-iv-part-a"))
        .flat_map(|points| points.chars().filter(char::is_ascii_lowercase))
        .collect();
    points.sort_unstable();
    assert_eq!(points, ('a'..='o').collect::<Vec<_>>());
    for section in 1..=6 {
        let id = format!("annex-iii-1.2.{section}");
        assert!(held.iter().any(|held| held.starts_with(&id)), "no {id}");
    }

    let mut omitted = Vec::new();
    for omission in set["scope"]["omissions"].as_array().expect("omissions") {
        let reason = omission["reason"].as_str().unwrap_or_default();
        assert!(!reason.is_empty(), "{omission}");
        let ids = omission["ids"].as_array().expect("ids");
        omitted.extend(ids.iter().map(|id| id.as_str().expect("id")));
    }
    for id in [
        "annex-iii-1.3-to-1.7",
        "annex-iii-4-to-6",
        "art-11",
        "art-13",
        "art-15",
        "annex-vii",
        "annex-x",
    ] {
        assert!(omitted.contains(&id), "{id} is not a stated omission");
    }
    assert!(!omitted.iter().any(|id| held.contains(id)));
}

/// The ids of one `ids: [...]` line. A quoted id holds commas.
fn listed(line: &str) -> Option<Vec<&str>> {
    let list = line.trim().strip_prefix("ids: [")?.strip_suffix(']')?;
    let mut ids = Vec::new();
    for (at, part) in list.split('"').enumerate() {
        if at % 2 == 1 {
            ids.push(part);
        } else {
            ids.extend(part.split(',').map(str::trim).filter(|id| !id.is_empty()));
        }
    }
    Some(ids)
}

/// Trace: FR-030-AC-8
#[test]
fn every_clause_stands_in_one_section_of_the_profile() {
    let set = set();
    let profile = fs::read_to_string(package().join(format!("submissions/{PROFILE}.yaml")))
        .expect("submission profile");
    let mut placed = Vec::new();
    for section in profile.lines().filter_map(listed) {
        let conditions: BTreeSet<String> = clauses(&set)
            .iter()
            .filter(|clause| section.contains(&clause["id"].as_str().expect("id")))
            .map(|clause| clause["applicability"].to_string())
            .collect();
        assert_eq!(conditions.len(), 1, "{section:?} has several conditions");
        placed.extend(section);
    }
    placed.sort_unstable();
    let mut held = ids(&set);
    held.sort_unstable();
    assert_eq!(placed, held);
}

/// Trace: FR-030-AC-2
#[test]
fn machinery_package_ships_the_clause_set_and_both_profiles() {
    let work = scratch("machinery-archive");
    let packed = run(Command::new("npm")
        .args(["pack", "--json", "--pack-destination"])
        .arg(&work)
        .current_dir(root()));
    assert!(packed.success, "{}", packed.text);
    let packs: Value = serde_json::from_str(&packed.stdout).expect("npm pack JSON");
    let archive = work.join(packs[0]["filename"].as_str().expect("archive filename"));
    for path in [
        CLAUSE_FILE.to_owned(),
        format!("profiles/{PROFILE}.yaml"),
        format!("submissions/{PROFILE}.yaml"),
    ] {
        let entry = run(Command::new("tar")
            .arg("-xOf")
            .arg(&archive)
            .arg(format!("package/{path}")));
        assert!(entry.success, "missing {path}: {}", entry.text);
        assert_eq!(
            entry.stdout,
            fs::read_to_string(package().join(&path)).expect("module file"),
            "staged version of {path} differs from source"
        );
    }

    let set = set();
    let catalog = fs::read_to_string(root().join("spec/spec.md")).expect("pack specification");
    for (name, definition) in set["outputCatalog"]
        .as_object()
        .expect("machinery output catalog")
    {
        let kind = definition["kind"].as_str().unwrap();
        let description = definition["description"].as_str().unwrap();
        assert!(
            catalog.contains(&format!("| {name} | {kind} | {description} |")),
            "missing catalog definition for {name}"
        );
        if let Some(producers) = definition["producers"].as_array() {
            let producers = producers
                .iter()
                .map(|kind| kind.as_str().unwrap())
                .collect::<Vec<_>>()
                .join(", ");
            assert!(
                catalog.contains(&format!("| {name} | {producers} |")),
                "wrong catalog producer for {name}"
            );
        }
    }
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

fn dossier(action: &str, scope: &Path, home: &Path) -> Command {
    let mut command = Command::new(dossier_bin());
    command
        .args([action, "--scope"])
        .arg(scope)
        .arg("--out")
        .arg(scope.join("dossier"))
        .arg("--config-root")
        .arg(home)
        .args(dossier_module_args())
        .args([
            "--submission",
            PROFILE,
            "--version",
            "1.0",
            "--as-of",
            AS_OF,
            "--applicability",
        ])
        .arg(scope.join("applicability.json"))
        .arg("--clause-binding")
        .arg(scope.join(BINDING))
        .current_dir(scope);
    command
}

fn generate(scope: &Path, home: &Path, declaration: &str) -> String {
    fs::create_dir_all(scope.join(".ix")).expect("consumer configuration");
    fs::create_dir(scope.join("spec")).expect("empty consumer spec root");
    fs::write(scope.join(".ix/source-profile.yaml"), declaration).expect("declare machinery scope");
    let report = assert_status(
        Command::new(dossier_bin())
            .args(["profile", "evaluate", "--config-root"])
            .arg(home)
            .arg("--out-dir")
            .arg(scope.join("bindings"))
            .current_dir(scope),
        0,
    );
    let parsed: Value = serde_json::from_str(&report).expect("source profile evaluation");
    assert_eq!(parsed["profile"], PROFILE);
    assert_eq!(parsed["sets"][0]["key"]["id"], "machinery-2023-1230");
    assert!(
        scope.join(BINDING).is_file(),
        "missing per-set clause binding"
    );
    fs::write(scope.join("applicability.json"), report).expect("write applicability");
    commit_all(scope);
    assert_status(&mut dossier("generate", scope, home), 1);
    fs::read_to_string(scope.join("dossier/DOS-PKG.md")).expect("generated machinery submission")
}

fn row<'a>(text: &'a str, delimiter: &str, id: &str) -> &'a str {
    text.split(delimiter)
        .find(|row| row.contains(id))
        .unwrap_or_else(|| panic!("missing {id} row"))
}

fn assert_gap(text: &str, delimiter: &str, code: &str, subject: &str) {
    assert!(
        text.split(delimiter)
            .any(|entry| entry.contains(code) && entry.contains(subject)),
        "missing {code} gap for {subject}:\n{text}"
    );
}

/// Trace: FR-030-AC-1, FR-030-AC-3, FR-030-AC-4
#[test]
#[ignore = "needs Dossier at DOSSIER_REV in the Makefile; set DOSSIER_BIN"]
fn machinery_submission_exports_applicability_and_evidence_gaps() {
    let fixture = fixtures().join("machinery-export");
    let declaration =
        fs::read_to_string(fixture.join(".ix/source-profile.yaml")).expect("fixture declaration");
    let work = scratch("machinery-export");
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
    let incomplete = generate(&scope, &home, &declaration);
    let protection = row(&incomplete, "\n| ", "corruption-protection");
    assert!(protection.contains("| applies |"), "{protection}");
    for id in ["DOS-TM", "DOS-SEC", "DOS-VR", "DOS-REL"] {
        assert!(
            protection.contains(id),
            "Annex III 1.1.9 section missing {id}: {protection}"
        );
    }
    assert!(row(&incomplete, "\n| ", "post-market-upload-trace").contains("| does not apply |"));
    assert!(
        !incomplete
            .lines()
            .any(|line| line.contains("client_item_unconfirmed") && line.contains(UPLOAD_GAP))
    );

    let uploads = generate(
        &work.join("consumer-with-uploads"),
        &home,
        &declaration.replace(
            "post_market_safety_software_uploads: no",
            "post_market_safety_software_uploads: yes",
        ),
    );
    let upload = row(&uploads, "\n| ", "post-market-upload-trace");
    assert!(upload.contains("| applies |"), "{upload}");
    for evidence in [
        "tracing is enabled before the first upload",
        "intervention data and uploaded safety software versions",
        "Once uploads occur, include field logs",
        "five-year retention from each upload",
    ] {
        assert!(upload.contains(evidence), "missing {evidence}: {upload}");
    }
    assert_gap(&uploads, "\n", "client_item_unconfirmed", UPLOAD_GAP);
    let release_record =
        fs::read_to_string(scope.join("dossier/DOS-REL.md")).expect("generated release record");
    for gap in ["no_snapshot", "no_release_verify_input"] {
        assert_gap(&release_record, "\n", gap, "DOS-REL");
    }

    // Export reads committed documents. Regenerate the entire tree before
    // exporting the fixtures so an old export cannot mask a profile change.
    for path in files(&fixture.join("dossier")) {
        assert_eq!(
            fs::read(scope.join("dossier").join(&path)).expect("generated dossier document"),
            fs::read(fixture.join("dossier").join(&path)).expect("committed dossier fixture"),
            "stale export fixture {}",
            path.display()
        );
    }

    let docx = work.join("machinery-cybersecurity.docx");
    assert_status(
        dossier("export", &fixture, &home)
            .args(["--to", "docx", "--output"])
            .arg(&docx)
            .arg("--quire")
            .arg(quire()),
        1,
    );
    assert!(
        docx.metadata().is_ok_and(|meta| meta.len() > 0),
        "Quire did not write a DOCX"
    );
    let document = run(Command::new("unzip")
        .arg("-p")
        .arg(&docx)
        .arg("word/document.xml"));
    assert!(document.success, "{}", document.text);
    let protection = row(&document.stdout, "<w:tr>", "corruption-protection");
    assert!(protection.contains(">applies<"), "{protection}");
    let upload = row(&document.stdout, "<w:tr>", "post-market-upload-trace");
    assert!(upload.contains(">does not apply<"), "{upload}");
    assert_gap(
        &document.stdout,
        "<w:p",
        "client_item_unconfirmed",
        "installed-safety-software-identification",
    );
    for gap in ["no_snapshot", "no_release_verify_input"] {
        assert_gap(&document.stdout, "<w:p", gap, "DOS-REL");
    }
}

/// Trace: FR-030-AC-9
#[test]
fn the_scope_has_every_part_that_dossier_reads() {
    let set = set();
    let scope = set["scope"].as_object().expect("scope");
    let parts: Vec<&str> = scope.keys().map(String::as_str).collect();
    assert_eq!(parts.len(), 4, "{parts:?}");
    assert_eq!(scope["schema"], "clause-pack-scope/v1");
    for part in ["selection", "omissions"] {
        assert!(!scope[part].is_null(), "no {part}");
    }
    let comparison = &scope["comparison"];
    assert_eq!(comparison["status"], "compared_by_maintainer");
    for part in ["edition", "method", "date", "comparedBy"] {
        let said = comparison[part].as_str().unwrap_or_default();
        assert!(!said.trim().is_empty(), "no {part}");
    }
    // Dossier refuses a count that differs from the clauses and omitted ids.
    let omitted: usize = scope["omissions"]
        .as_array()
        .expect("omissions")
        .iter()
        .map(|omission| omission["ids"].as_array().expect("ids").len())
        .sum();
    let clauses = set["clauses"].as_array().expect("clauses").len();
    assert_eq!(comparison["sourceIds"], clauses + omitted);
}
