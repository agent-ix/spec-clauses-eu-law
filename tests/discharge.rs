//! The requirements mapping matrix of each clause set, produced by Dossier
//! over a copy of the synthetic corpus: one covered, one uncovered and,
//! where the set can have one, one not applicable clause. Also what the matrix
//! says of a duty that starts later.
//!
//! The runs are ignored in `cargo test`, because they need Dossier.
//! `make test` runs them: `DOSSIER_BIN` names its binary.
//! `QUIRE` and `QUOIN` may name a Quire CLI and a Quoin other than the pinned
//! ones. Quoin installs this module into a private home, as the README does, and
//! records the run of the recorded-run case.

mod support;

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{
    Outcome, copy_tree, dossier_bin, module_named, package, quire, quoin, root, run, scratch,
};

const AS_OF: &str = "2026-08-15T00:00:00Z";
const RUN_AT: &str = "2026-08-01T00:00:00Z";

/// (expected output, record kind, corpus file)
type Records = &'static [(&'static str, &'static str, &'static str)];

/// How the one covered clause of a case gets covered.
#[derive(Clone, Copy)]
enum Cover {
    /// One retained record for each expected output: the output, the record's
    /// kind and the corpus file it stands for.
    Evidence(Records),
    /// A delegated disposition of the customer. For a clause whose outputs are
    /// procedures the customer performs, or with an output that accepts no
    /// evidence.
    Delegated,
}

/// One clause set, the context it is evaluated in and the three clauses that
/// the specification makes covered, uncovered and not applicable there.
struct Case {
    set: &'static str,
    context: &'static [&'static str],
    covered: &'static str,
    cover: Cover,
    uncovered: &'static str,
    /// `None` when no context can leave one clause of the set not applicable
    /// while two others bind: no clause has a condition, or one condition
    /// decides them all.
    not_applicable: Option<&'static str>,
}

const CASES: &[Case] = &[
    Case {
        set: "mdr-2017-745",
        context: &["mobile_platform=no"],
        covered: "I-23.4(ab)",
        cover: Cover::Evidence(&[(
            "it-requirements-statement",
            "customer-artifact",
            "requirements/FR-001.md",
        )]),
        uncovered: "I-1",
        not_applicable: Some("I-17.3"),
    },
    // No clause of this set has a condition (FR-005).
    Case {
        set: "mdcg-2019-16",
        context: &[],
        covered: "3.6",
        cover: Cover::Evidence(&[(
            "it-requirements-statement",
            "customer-artifact",
            "requirements/NFR-001.md",
        )]),
        uncovered: "3.1",
        not_applicable: None,
    },
    Case {
        set: "gdpr-2016-679",
        context: &["gdpr_role=controller"],
        covered: "art-32(4)",
        cover: Cover::Evidence(&[
            (
                "processing-access-control",
                "customer-artifact",
                "gdpr/processing-access-control.json",
            ),
            (
                "written-procedure",
                "customer-artifact",
                "gdpr/processing-access-control.json",
            ),
            (
                "training-record",
                "customer-artifact",
                "gdpr/processing-access-control.json",
            ),
        ]),
        uncovered: "art-32(2)",
        not_applicable: Some("art-30(2)(a)"),
    },
    Case {
        set: "ai-act-2024-1689",
        context: &["ai_high_risk=yes", "ai_role=provider"],
        covered: "art-12",
        cover: Cover::Evidence(&[(
            "event-logging-design",
            "customer-artifact",
            "ai/logging-design.json",
        )]),
        uncovered: "art-19",
        not_applicable: Some("art-26"),
    },
    Case {
        set: "ai-act-2024-1689-annex-iv",
        context: &[
            "ai_high_risk=yes",
            "ai_role=provider",
            "ai_annex_iv_1_a_applicable=yes",
            "ai_annex_iv_1_c_applicable=yes",
            "ai_annex_iv_1_d_applicable=no",
        ],
        covered: "IV-1(a)",
        cover: Cover::Evidence(&[(
            "model-description",
            "customer-artifact",
            "ai/model-description.json",
        )]),
        uncovered: "IV-1(c)",
        not_applicable: Some("IV-1(d)"),
    },
    Case {
        set: "eu-gmp-annex-11",
        context: &[
            "gmp_regulated_use=yes",
            "custom_or_customised=yes",
            "third_party_supplier=no",
        ],
        covered: "12.1",
        cover: Cover::Evidence(&[
            (
                "system-access-control",
                "customer-artifact",
                "security/system-access-control.json",
            ),
            (
                "written-procedure",
                "customer-artifact",
                "architecture/evidence_store.md",
            ),
        ]),
        uncovered: "4.7",
        not_applicable: Some("3.3"),
    },
    Case {
        set: "electricity-cybersecurity-2024-1366",
        context: &[
            "entity_impact=high",
            "procurement_scope=critical-impact-asset",
        ],
        covered: "art-26(7)",
        cover: Cover::Evidence(&[(
            "asset-inventory",
            "customer-artifact",
            "architecture/evidence_store.md",
        )]),
        uncovered: "art-26(1)",
        not_applicable: Some("art-33(4)"),
    },
    Case {
        set: "machinery-2023-1230",
        context: &[
            "machinery_annex_iii_applies=yes",
            "safety_control_system=yes",
            "post_market_safety_software_uploads=no",
            "machinery_conformity_route=not_listed",
            "machinery_self_evolving_behaviour=no",
            "machinery_sensor_remote_or_autonomous=no",
            "machinery_mobility=not_mobile",
        ],
        covered: "annex-iii-1.1.9",
        cover: Cover::Delegated,
        uncovered: "annex-iii-1.2.1(a),(d)",
        not_applicable: Some("annex-iii-1.2.1(f)"),
    },
    // The run out of scope is in `OUT_OF_SCOPE`.
    Case {
        set: "vehicle-cybersecurity-r155",
        context: &[
            "r155_vehicle_in_scope=yes",
            "r155_aftermarket_environment_provided=no",
        ],
        covered: "7.2.2.2(a)",
        cover: Cover::Delegated,
        uncovered: "7.4.1",
        not_applicable: Some("7.3.5"),
    },
    Case {
        set: "vehicle-software-updates-r156",
        context: &[
            "r156_vehicle_in_scope=yes",
            "r156_vehicle_approved_to_01_series_and_registered=no",
            "r156_vehicle_type_has_rxswin=yes",
            "r156_over_the_air_updates=yes",
        ],
        covered: "7.1.1.3",
        cover: Cover::Delegated,
        uncovered: "7.1.2.2",
        not_applicable: Some("7.1.4"),
    },
    Case {
        set: "dora-2022-2554",
        context: &[
            "dora_ict_risk_framework=full",
            "dora_microenterprise=no",
            "dora_tlpt_identified=no",
            "dora_ict_third_party_services=critical_or_important",
        ],
        covered: "art-28(3)",
        cover: Cover::Evidence(&[(
            "ict-third-party-register",
            "customer-artifact",
            "architecture/evidence_store.md",
        )]),
        uncovered: "art-6(1)",
        not_applicable: Some("art-26(1)"),
    },
    // No clause of this set has a condition (FR-034).
    Case {
        set: "mdr-2017-745-vigilance",
        context: &[],
        covered: "art-87(3)",
        cover: Cover::Delegated,
        uncovered: "art-87(4)",
        not_applicable: None,
    },
    // One condition decides all three clauses of this set (FR-034).
    Case {
        set: "vehicle-cybersecurity-r155-notices",
        context: &["r155_vehicle_in_scope=yes"],
        covered: "6.9",
        cover: Cover::Delegated,
        uncovered: "6.10",
        not_applicable: None,
    },
];

/// The sets that one condition can put out of scope as a whole, and the context
/// that does it.
const OUT_OF_SCOPE: &[(&str, &str)] = &[
    ("vehicle-cybersecurity-r155", "r155_vehicle_in_scope=no"),
    (
        "vehicle-cybersecurity-r155-notices",
        "r155_vehicle_in_scope=no",
    ),
];

/// The application dates of the AI Act sets (FR-022), as the set records them
/// and as the README writes them.
const AI_ACT_DATES: &[(&str, &str)] = &[
    ("2027-12-02", "2 December 2027"),
    ("2028-08-02", "2 August 2028"),
];

/// The clause-set documents that the module manifest lists.
fn manifest_sets() -> Vec<Value> {
    let manifest = fs::read_to_string(package().join("manifest.yaml")).expect("manifest.yaml");
    manifest
        .lines()
        .skip_while(|line| *line != "clause_sets:")
        .skip(1)
        .map_while(|line| line.strip_prefix("  - "))
        .map(|path| {
            let text = fs::read_to_string(package().join(path)).expect("clause set");
            serde_json::from_str(&text).expect("clause set JSON")
        })
        .collect()
}

fn text<'a>(value: &'a Value, field: &str) -> &'a str {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field}: not a string in {value}"))
}

fn ids(list: &Value, field: &str) -> Vec<String> {
    list.as_array()
        .expect("a list")
        .iter()
        .map(|entry| text(entry, field).to_owned())
        .collect()
}

/// Dossier, its private home with this module and a copy of the corpus as the
/// repository that holds the evidence store. Removed on drop.
struct World {
    dir: PathBuf,
    dossier: PathBuf,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

impl World {
    fn new(name: &str) -> World {
        let dossier = dossier_bin();
        let world = World {
            dir: scratch(name),
            dossier,
        };
        copy_tree(&root().join("tests/corpus"), &world.repo());
        let installed = run(Command::new(quoin())
            .args([
                "module",
                "install",
                &format!("path:{}", package().display()),
            ])
            .env("IX_HOME", world.dir.join("home")));
        assert!(installed.success, "{}", installed.text);
        println!("{}", world.dossier_output(&["--version"]).trim());
        world
    }

    fn repo(&self) -> PathBuf {
        self.dir.join("repo")
    }

    fn call(&self, arguments: &[&str]) -> Outcome {
        run(Command::new(&self.dossier)
            .args(arguments)
            .current_dir(self.repo())
            .env("IX_HOME", self.dir.join("home")))
    }

    /// Run a command that has to succeed and return its standard output.
    fn dossier_output(&self, arguments: &[&str]) -> String {
        let outcome = self.call(arguments);
        assert!(outcome.success, "{arguments:?}\n{}", outcome.text);
        outcome.stdout
    }

    fn write(&self, name: &str, value: &Value) -> String {
        let path = self.repo().join(name);
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(&path, value.to_string()).expect("write");
        path.display().to_string()
    }

    /// Declare `suite` in the registry of the repository; Quoin records no run of
    /// an undeclared one.
    fn declare_suite(&self, suite: &str) {
        let path = self.repo().join("spec/evidence/suites.md");
        fs::create_dir_all(path.parent().expect("parent")).expect("directory");
        fs::write(
            path,
            format!(
                "---\nid: SUITES\ntitle: \"Suites\"\ntype: suite-registry\n---\n\n## Suites\n\n\
                 | ID | Kind | Runner | Entry point |\n| --- | --- | --- | --- |\n\
                 | {suite} | Unit | example-invalid-runner | tests/TM-001.md |\n"
            ),
        )
        .expect("suite registry");
    }

    /// Retain one record of `kind` and return its `evidence://` reference.
    fn retain(&self, number: usize, kind: &str, corpus: &str) -> String {
        assert!(
            self.repo().join(corpus).is_file(),
            "{corpus}: not in the corpus"
        );
        match kind {
            // The record that the Quoin in `QUOIN` writes for a run.
            "run" => {
                let results = self.write(
                    "results.json",
                    &json!({"entries": [{"symbol": corpus, "outcome": "pass"}]}),
                );
                fs::create_dir_all(self.repo().join("spec")).expect("spec root");
                let suite = format!("SUITE-{number:03}");
                self.declare_suite(&suite);
                let recorded = run(Command::new(quoin())
                    .args(["evidence", "record", "--suite", &suite])
                    .args(["--tool", "example-invalid-runner 1.0.0"])
                    .args(["--results", &results, "--timestamp", RUN_AT, "--repo"])
                    .arg(self.repo())
                    .arg("--module")
                    .arg(module_named("spec-artifacts-process"))
                    .env("IX_HOME", self.dir.join("home")));
                let name = RUN_AT.replace(':', "~3A");
                // Quoin exits 1 for a run that binds no requirement and still
                // writes its record.
                assert!(
                    self.repo()
                        .join(format!("spec/evidence/runs/{suite}/{name}.json"))
                        .is_file(),
                    "{}",
                    recorded.text
                );
                format!("evidence://runs/{suite}/{name}")
            }
            "customer-artifact" => {
                let id = format!("example-invalid-{number}");
                self.write(
                    &format!("spec/evidence/customer-artifacts/{id}.json"),
                    &json!({
                        "schemaVersion": 1,
                        "artifactId": id,
                        "title": corpus,
                        "location": format!("https://example.invalid/{corpus}"),
                        "suppliedBy": "example-invalid-engineer",
                        "suppliedAt": RUN_AT,
                    }),
                );
                format!("evidence://customer-artifacts/{id}")
            }
            other => panic!("{other}: no record of this kind"),
        }
    }

    /// The discharge fact that covers `clause`, and the references it cites.
    fn fact(&self, clause: &str, cover: Cover) -> (Value, Vec<String>) {
        let attestation = json!({
            "attestedBy": "example-invalid-reviewer",
            "authority": "example-invalid-quality-lead",
            "attestedAt": RUN_AT,
            "expiresAt": "2026-09-01T00:00:00Z",
        });
        match cover {
            Cover::Evidence(records) => {
                let refs: Vec<String> = records
                    .iter()
                    .enumerate()
                    .map(|(index, (_, kind, corpus))| self.retain(index + 1, kind, corpus))
                    .collect();
                let named: serde_json::Map<String, Value> = records
                    .iter()
                    .zip(&refs)
                    .map(|((output, ..), reference)| ((*output).to_owned(), json!([reference])))
                    .collect();
                let fact = json!({
                    "kind": "direct", "clauseId": clause, "evidenceRefs": refs,
                    "evidenceFor": named, "attestation": attestation,
                });
                (fact, refs)
            }
            Cover::Delegated => {
                let fact = json!({
                    "kind": "disposition", "clauseId": clause, "decision": "delegated",
                    "owner": "example-invalid-owner",
                    "rationale": "The customer performs this and keeps its records.",
                    "approvalRef": "approval://example.invalid/one",
                    "attestation": attestation,
                });
                (fact, Vec::new())
            }
        }
    }

    /// Record the fact that covers `clause` of `binding`.
    fn record(&self, binding: &Value, fact: &Value) -> Outcome {
        let binding = self.write("binding.json", binding);
        let facts = self.write("facts.json", &json!([fact]));
        let repo = self.repo().display().to_string();
        self.call(&[
            "evidence",
            "record-discharge",
            "--repo",
            &repo,
            "--binding",
            &binding,
            "--facts",
            &facts,
        ])
    }

    /// The matrix Dossier renders for `binding` from the stored facts.
    fn matrix(&self, binding: &Value) -> Vec<Value> {
        self.matrix_at(binding, AS_OF)
    }

    fn matrix_at(&self, binding: &Value, as_of: &str) -> Vec<Value> {
        let binding = self.write("binding.json", binding);
        let repo = self.repo().display().to_string();
        let output = self.dossier_output(&[
            "discharge",
            "--binding",
            &binding,
            "--repo",
            &repo,
            "--as-of",
            as_of,
            "--rmm",
            "--json",
        ]);
        let matrix: Value = serde_json::from_str(&output).expect("matrix JSON");
        matrix["rows"].as_array().expect("rows").clone()
    }
}

/// Quire's evaluation of one set of the pack in `context`.
fn evaluate(set: &Value, context: &[&str]) -> Value {
    let mut command = Command::new(quire());
    command
        .args(["clauses", "evaluate", "--format", "json", "--module"])
        .arg(package())
        .args(["--authority", text(set, "authority")])
        .args(["--set", text(set, "id"), "--version", text(set, "version")]);
    for entry in context {
        command.args(["--context", entry]);
    }
    let outcome = run(&mut command);
    assert!(outcome.success, "{}", outcome.text);
    serde_json::from_str(&outcome.stdout).expect("clause binding JSON")
}

/// `evaluation` with only the clauses of `wanted`.
fn only(evaluation: &Value, wanted: &[&str]) -> Value {
    let mut binding = evaluation.clone();
    binding["clauses"]
        .as_array_mut()
        .expect("clauses")
        .retain(|clause| wanted.contains(&text(clause, "clauseId")));
    binding
}

fn row<'a>(rows: &'a [Value], clause: &str) -> &'a Value {
    rows.iter()
        .find(|row| row["clauseId"] == clause)
        .unwrap_or_else(|| panic!("{clause}: no row"))
}

/// The id of the set's clause `id`, or of the one row that begins with that
/// paragraph and holds further ones, such as `art-35(1),(3)` for `art-35(1)`.
fn clause_id<'a>(set: &'a Value, id: &str) -> &'a str {
    let all = set["clauses"].as_array().expect("clauses");
    let grouped = [format!("{id},"), format!("{id}-")];
    all.iter()
        .map(|clause| text(clause, "id"))
        .find(|found| *found == id)
        .or_else(|| {
            all.iter()
                .map(|clause| text(clause, "id"))
                .find(|found| grouped.iter().any(|start| found.starts_with(start)))
        })
        .unwrap_or_else(|| panic!("{id}: no such clause"))
}

fn check(case: &Case, set: &Value) {
    let world = World::new(case.set);
    let covered_id = clause_id(set, case.covered);
    let uncovered_id = clause_id(set, case.uncovered);
    let not_applicable_id = case.not_applicable.map(|id| clause_id(set, id));
    let evaluation = evaluate(set, case.context);
    let wanted: Vec<&str> = [
        Some(case.covered),
        Some(case.uncovered),
        case.not_applicable,
    ]
    .into_iter()
    .flatten()
    .collect();
    let binding = only(&evaluation, &wanted);

    let before = world.matrix(&binding);
    for clause in &wanted {
        let expected = if Some(*clause) == not_applicable_id {
            "not_applicable"
        } else {
            "undischarged"
        };
        assert_eq!(
            row(&before, clause)["compliance"],
            expected,
            "{}: {clause} before any fact",
            case.set
        );
    }

    let (fact, refs) = world.fact(covered_id, case.cover);
    let recorded = world.record(&binding, &fact);
    assert!(recorded.success, "{}", recorded.text);

    let rows = world.matrix(&binding);
    let shown: BTreeSet<&str> = rows.iter().map(|row| text(row, "clauseId")).collect();
    assert_eq!(shown, wanted.iter().copied().collect(), "{}", case.set);
    assert_eq!(rows.len(), wanted.len(), "{}: a clause twice", case.set);

    let covered = row(&rows, covered_id);
    // A customer document is attested by a person; nothing judges its content.
    let how = match case.cover {
        Cover::Evidence(_) => "attested",
        Cover::Delegated => "tailored",
    };
    assert_eq!(covered["applicability"], "applicable", "{covered}");
    assert_eq!(covered["compliance"], how, "{covered}");
    assert_eq!(covered["evidenceRefs"], json!(refs), "{covered}");

    let uncovered = row(&rows, uncovered_id);
    assert_eq!(uncovered["applicability"], "applicable", "{uncovered}");
    assert_eq!(uncovered["compliance"], "undischarged", "{uncovered}");
    assert_eq!(uncovered["evidenceRefs"], json!([]), "{uncovered}");

    if let Some(clause) = not_applicable_id {
        let out = row(&rows, clause);
        assert_eq!(out["applicability"], "not_applicable", "{out}");
        assert_eq!(out["compliance"], "not_applicable", "{out}");
        assert_eq!(out["evidenceRefs"], json!([]), "{out}");
    }

    // The whole set: every clause has its row and no other clause is covered.
    let all = world.matrix(&evaluation);
    assert_eq!(
        all.iter()
            .map(|row| text(row, "clauseId"))
            .collect::<Vec<_>>(),
        ids(&set["clauses"], "id"),
        "{}",
        case.set
    );
    let held: Vec<&str> = all
        .iter()
        .filter(|row| {
            ["compliant", "attested", "tailored"]
                .iter()
                .any(|state| row["compliance"] == *state)
        })
        .map(|row| text(row, "clauseId"))
        .collect();
    assert_eq!(held, [covered_id], "{}", case.set);

    // The store that held the facts goes with the run; the corpus keeps none.
    let store = world.dir.clone();
    assert!(world.repo().join("spec/evidence").is_dir(), "{}", case.set);
    drop(world);
    assert!(!store.exists(), "{}: the store is left", case.set);
    assert!(
        !root().join("tests/corpus/spec/evidence").exists(),
        "{}: facts in the corpus",
        case.set
    );
}

fn set_named<'a>(sets: &'a [Value], id: &str) -> &'a Value {
    sets.iter()
        .find(|set| set["id"] == id)
        .unwrap_or_else(|| panic!("{id}: not in the manifest"))
}

#[test]
fn every_clause_set_of_the_manifest_has_a_discharge_case() {
    let listed: BTreeSet<String> = manifest_sets()
        .iter()
        .map(|set| text(set, "id").to_owned())
        .collect();
    let cased: BTreeSet<String> = CASES.iter().map(|case| case.set.to_owned()).collect();
    assert_eq!(cased, listed);
}

#[test]
#[ignore = "needs Dossier at DOSSIER_REV in the Makefile; set DOSSIER_BIN"]
#[trace("FR-008-AC-5", "FR-008-AC-2")]
fn each_set_shows_its_covered_uncovered_and_not_applicable_clauses() {
    let sets = manifest_sets();
    let failures: Vec<&str> = CASES
        .iter()
        .filter(|case| {
            println!("{}", case.set);
            std::panic::catch_unwind(|| check(case, set_named(&sets, case.set))).is_err()
        })
        .map(|case| case.set)
        .collect();
    assert!(failures.is_empty(), "failed sets: {failures:?}");
}

#[test]
#[ignore = "needs Dossier at DOSSIER_REV in the Makefile; set DOSSIER_BIN"]
#[trace("FR-008-AC-5")]
fn a_set_out_of_scope_shows_no_covered_clause() {
    let sets = manifest_sets();
    for (id, context) in OUT_OF_SCOPE {
        let set = set_named(&sets, id);
        let world = World::new(&format!("out-of-scope-{id}"));
        let rows = world.matrix(&evaluate(set, &[context]));
        assert_eq!(rows.len(), ids(&set["clauses"], "id").len(), "{id}");
        for row in &rows {
            assert_eq!(row["compliance"], "not_applicable", "{row}");
        }
    }
}

/// The clause expects three outputs and each takes a customer document; the
/// main case covers it with one for each. One record alone is refused, and the
/// refusal names the two outputs that are left.
#[test]
#[ignore = "needs Dossier at DOSSIER_REV in the Makefile; set DOSSIER_BIN"]
#[trace("FR-008-AC-5")]
fn a_record_for_one_output_does_not_cover_a_clause_with_three() {
    let clause = "art-32(4)";
    let sets = manifest_sets();
    let world = World::new("one-output");
    let evaluation = evaluate(set_named(&sets, "gdpr-2016-679"), &["gdpr_role=controller"]);
    let binding = only(&evaluation, &[clause]);
    let (fact, _) = world.fact(
        clause,
        Cover::Evidence(&[(
            "processing-access-control",
            "customer-artifact",
            "gdpr/processing-access-control.json",
        )]),
    );
    let recorded = world.record(&binding, &fact);
    assert!(!recorded.success, "{}", recorded.text);
    for said in [
        "output-without-evidence: written-procedure (",
        "training-record (",
    ] {
        assert!(recorded.text.contains(said), "{said}: {}", recorded.text);
    }
    let rows = world.matrix(&binding);
    assert_eq!(row(&rows, clause)["compliance"], "undischarged", "{rows:?}");
}

#[test]
#[ignore = "needs Dossier at DOSSIER_REV in the Makefile; set DOSSIER_BIN"]
#[trace("FR-008-AC-6")]
fn a_recorded_run_covers_its_output() {
    let sets = manifest_sets();
    for (set, context, clause, records, state) in [
        (
            "mdcg-2019-16",
            &[] as &[&str],
            "3.7",
            &[("verification-records", "run", "tests/TM-001.md")] as Records,
            "compliant",
        ),
        (
            "eu-gmp-annex-11",
            &["gmp_regulated_use=yes", "custom_or_customised=yes"],
            "4.6",
            &[
                ("verification-records", "run", "tests/TM-001.md"),
                (
                    "system-validation",
                    "customer-artifact",
                    "architecture/evidence_store.md",
                ),
            ],
            "attested",
        ),
    ] {
        let world = World::new(&format!("recorded-run-{set}"));
        let binding = only(&evaluate(set_named(&sets, set), context), &[clause]);
        let (fact, refs) = world.fact(clause, Cover::Evidence(records));
        let recorded = world.record(&binding, &fact);
        assert!(recorded.success, "{}", recorded.text);
        let rows = world.matrix(&binding);
        let covered = row(&rows, clause);
        assert_eq!(covered["compliance"], state, "{covered}");
        assert_eq!(covered["evidenceRefs"], json!(refs), "{covered}");
    }
}

/// The matrix of the case of `id` on a date before the duty starts and on the
/// date from which it applies: the same rows, the binding clauses of the context
/// applicable, and no application date.
fn reads_the_same_on_both_dates(id: &str, before: &str, from: &str, dates: &[(&str, &str)]) {
    let sets = manifest_sets();
    let set = set_named(&sets, id);
    let case = CASES.iter().find(|case| case.set == id).expect("case");
    let world = World::new(&format!("dates-{id}"));
    let evaluation = evaluate(set, case.context);
    let early = world.matrix_at(&evaluation, before);
    let late = world.matrix_at(&evaluation, from);
    assert_eq!(early, late, "{id}");
    let binding: BTreeSet<&str> = evaluation["clauses"]
        .as_array()
        .expect("clauses")
        .iter()
        .filter(|clause| clause["outcome"] == "binding")
        .map(|clause| text(clause, "clauseId"))
        .collect();
    assert!(binding.contains(clause_id(set, case.covered)), "{id}");
    let applicable: BTreeSet<&str> = early
        .iter()
        .filter(|row| row["applicability"] == "applicable")
        .map(|row| text(row, "clauseId"))
        .collect();
    assert_eq!(applicable, binding, "{id}");
    let answer = json!(early).to_string();
    for (recorded, written) in dates {
        assert!(!answer.contains(recorded), "{id}: {recorded}");
        assert!(!answer.contains(written), "{id}: {written}");
    }
}

/// The README section under `heading`, as one line.
fn readme_section(heading: &str) -> String {
    let readme = fs::read_to_string(root().join("README.md")).expect("README");
    let section = readme
        .split_once(&format!("\n### {heading}\n"))
        .unwrap_or_else(|| panic!("README: no section {heading}"))
        .1;
    let end = section.find("\n##").unwrap_or(section.len());
    section[..end]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
#[ignore = "needs Dossier at DOSSIER_REV in the Makefile; set DOSSIER_BIN"]
#[trace("FR-022-AC-7")]
fn an_ai_act_duty_reads_the_same_before_and_after_its_date() {
    let sets = manifest_sets();
    for id in ["ai-act-2024-1689", "ai-act-2024-1689-annex-iv"] {
        let recorded = set_named(&sets, id)["source"]["applicationDates"].to_string();
        for (date, _) in AI_ACT_DATES {
            assert!(recorded.contains(date), "{id}: {date} is not recorded");
        }
        reads_the_same_on_both_dates(
            id,
            "2027-12-01T00:00:00Z",
            "2028-08-02T00:00:00Z",
            AI_ACT_DATES,
        );
    }
    let guide = readme_section("AI Act high-risk obligations");
    for said in [
        "An evaluation gives the dates but does not apply them.",
        "under `applicationDates`",
        "The matrix of `dossier discharge` does not.",
    ] {
        assert!(guide.contains(said), "README: {said}");
    }
    for (_, date) in AI_ACT_DATES {
        assert!(guide.contains(date), "README: {date}");
    }
}

#[test]
#[ignore = "needs Dossier at DOSSIER_REV in the Makefile; set DOSSIER_BIN"]
#[trace("FR-030-AC-5")]
fn a_machinery_duty_reads_the_same_before_and_after_its_date() {
    let id = "machinery-2023-1230";
    let date = ("2027-01-20", "20 January 2027");
    let sets = manifest_sets();
    let identifier = set_named(&sets, id)["source"]["identifier"].to_string();
    assert!(identifier.contains(date.1), "{identifier}");
    reads_the_same_on_both_dates(id, "2027-01-19T00:00:00Z", "2027-01-20T00:00:00Z", &[date]);
    let guide = readme_section("Machinery cybersecurity submission");
    for said in [
        "An evaluation and the matrix do not show this date.",
        "apply from 20 January 2027",
    ] {
        assert!(guide.contains(said), "README: {said}");
    }
}
