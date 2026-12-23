//! The requirements mapping matrix of each clause set, produced by the package
//! consumer over a copy of the synthetic corpus: one covered, one uncovered and
//! one not applicable clause.
//!
//! The runs are ignored in `cargo test`, because they need the package consumer.
//! `make test-discharge` runs them: `PACKAGE_CONSUMER` names its binary.
//! `QUIRE` and `QUOIN` may name a Quire CLI and a Quoin other than the pinned
//! ones; Quoin only installs this module into a private home, as the README does.

mod support;

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::{Outcome, copy_tree, package, quire, quoin, root, run, scratch};

const AS_OF: &str = "2026-08-15T00:00:00Z";
const RUN_AT: &str = "2026-08-01T00:00:00Z";

/// How the one covered clause of a case gets covered.
#[derive(Clone, Copy)]
enum Cover {
    /// One retained record for each expected output: the record's kind and the
    /// corpus file it stands for.
    Evidence(&'static [(&'static str, &'static str)]),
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
    /// while two others bind.
    not_applicable: Option<&'static str>,
}

const CASES: &[Case] = &[
    Case {
        set: "mdr-2017-745",
        context: &["mobile_platform=no"],
        covered: "I-23.4(ab)",
        cover: Cover::Evidence(&[("customer-artifact", "requirements/FR-001.md")]),
        uncovered: "I-1",
        not_applicable: Some("I-17.3"),
    },
    // No clause of this set has a condition (FR-005).
    Case {
        set: "mdcg-2019-16",
        context: &[],
        covered: "3.7",
        cover: Cover::Evidence(&[("run", "tests/TM-001.md")]),
        uncovered: "3.1",
        not_applicable: None,
    },
    Case {
        set: "gdpr-2016-679",
        context: &["gdpr_role=controller"],
        covered: "art-32(4)",
        cover: Cover::Evidence(&[
            ("customer-artifact", "gdpr/processing-access-control.json"),
            ("customer-artifact", "gdpr/processing-access-control.json"),
            ("customer-artifact", "gdpr/processing-access-control.json"),
        ]),
        uncovered: "art-32(2)",
        not_applicable: Some("art-30(2)(a)"),
    },
    Case {
        set: "ai-act-2024-1689",
        context: &["ai_high_risk=yes", "ai_role=provider"],
        covered: "art-12",
        cover: Cover::Evidence(&[("customer-artifact", "ai/logging-design.json")]),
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
        cover: Cover::Evidence(&[("customer-artifact", "ai/model-description.json")]),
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
        covered: "4.6",
        cover: Cover::Evidence(&[
            ("run", "tests/TM-001.md"),
            ("customer-artifact", "architecture/evidence_store.md"),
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
        covered: "art-35(1)",
        cover: Cover::Delegated,
        uncovered: "art-26(1)",
        not_applicable: Some("art-33(4)"),
    },
    Case {
        set: "machinery-2023-1230",
        context: &[
            "machinery_annex_iii_applies=yes",
            "safety_control_system=yes",
            "post_market_safety_software_uploads=no",
        ],
        covered: "annex-iii-1.1.9",
        cover: Cover::Delegated,
        uncovered: "annex-iii-1.2.1(a),(d)",
        not_applicable: Some("annex-iii-1.2.1(f)"),
    },
    // One condition decides all three clauses of this set (FR-032); the run out
    // of scope is in `OUT_OF_SCOPE`.
    Case {
        set: "vehicle-cybersecurity-r155",
        context: &["r155_vehicle_in_scope=yes"],
        covered: "7.2.2.2",
        cover: Cover::Delegated,
        uncovered: "7.4.1",
        not_applicable: None,
    },
    Case {
        set: "vehicle-software-updates-r156",
        context: &[
            "r156_vehicle_in_scope=yes",
            "r156_vehicle_approved_to_01_series_and_registered=no",
        ],
        covered: "7.1.1.3",
        cover: Cover::Delegated,
        uncovered: "7.1.2.2",
        not_applicable: Some("7.1.4"),
    },
];

/// The context that puts every clause of a set out of scope.
const OUT_OF_SCOPE: (&str, &str) = ("vehicle-cybersecurity-r155", "r155_vehicle_in_scope=no");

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

/// The package consumer, its private home with this module and a copy of the corpus as the
/// repository that holds the evidence store. Removed on drop.
struct World {
    dir: PathBuf,
    consumer: PathBuf,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

impl World {
    fn new(name: &str) -> World {
        let consumer = PathBuf::from(
            env::var_os("PACKAGE_CONSUMER")
                .expect("PACKAGE_CONSUMER is unset: set it to the package consumer's binary"),
        );
        let world = World {
            dir: scratch(name),
            consumer,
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
        println!("{}", world.consume(&["--version"]).trim());
        world
    }

    fn repo(&self) -> PathBuf {
        self.dir.join("repo")
    }

    fn call(&self, arguments: &[&str]) -> Outcome {
        run(Command::new(&self.consumer)
            .args(arguments)
            .current_dir(self.repo())
            .env("IX_HOME", self.dir.join("home")))
    }

    /// Run a command that has to succeed and return its standard output.
    fn consume(&self, arguments: &[&str]) -> String {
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

    /// Retain one record of `kind` and return its `evidence://` reference.
    fn retain(&self, number: usize, kind: &str, corpus: &str) -> String {
        assert!(
            self.repo().join(corpus).is_file(),
            "{corpus}: not in the corpus"
        );
        match kind {
            "run" => {
                let name = RUN_AT.replace(':', "~3A");
                self.write(
                    &format!("spec/evidence/runs/SUITE-{number}/{name}.json"),
                    &json!({
                        "schemaVersion": 1,
                        "suite": format!("SUITE-{number}"),
                        "tool": "example-invalid-runner 1.0.0",
                        "timestamp": RUN_AT,
                        "entries": [{"symbol": corpus, "outcome": "pass"}],
                    }),
                );
                format!("evidence://runs/SUITE-{number}/{name}")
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
                    .map(|(index, (kind, corpus))| self.retain(index + 1, kind, corpus))
                    .collect();
                let fact = json!({
                    "kind": "direct", "clauseId": clause,
                    "evidenceRefs": refs, "attestation": attestation,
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

    /// The matrix the consumer renders for `binding` from the stored facts.
    fn matrix(&self, binding: &Value) -> Vec<Value> {
        let binding = self.write("binding.json", binding);
        let repo = self.repo().display().to_string();
        let output = self.consume(&[
            "discharge",
            "--binding",
            &binding,
            "--repo",
            &repo,
            "--as-of",
            AS_OF,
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
    let binding_file = world.write("binding.json", &binding);
    let facts = world.write("facts.json", &json!([fact]));
    let repo = world.repo().display().to_string();
    world.consume(&[
        "evidence",
        "record-discharge",
        "--repo",
        &repo,
        "--binding",
        &binding_file,
        "--facts",
        &facts,
    ]);

    let rows = world.matrix(&binding);
    let shown: BTreeSet<&str> = rows.iter().map(|row| text(row, "clauseId")).collect();
    assert_eq!(shown, wanted.iter().copied().collect(), "{}", case.set);
    assert_eq!(rows.len(), wanted.len(), "{}: a clause twice", case.set);

    let covered = row(&rows, covered_id);
    let how = match case.cover {
        Cover::Evidence(_) => "compliant",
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
        .filter(|row| row["compliance"] == "compliant" || row["compliance"] == "tailored")
        .map(|row| text(row, "clauseId"))
        .collect();
    assert_eq!(held, [covered_id], "{}", case.set);
}

fn set_named<'a>(sets: &'a [Value], id: &str) -> &'a Value {
    sets.iter()
        .find(|set| set["id"] == id)
        .unwrap_or_else(|| panic!("{id}: not in the manifest"))
}

#[test]
#[trace("FR-008-AC-5")]
fn every_clause_set_of_the_manifest_has_a_discharge_case() {
    let listed: BTreeSet<String> = manifest_sets()
        .iter()
        .map(|set| text(set, "id").to_owned())
        .collect();
    let cased: BTreeSet<String> = CASES.iter().map(|case| case.set.to_owned()).collect();
    assert_eq!(cased, listed);
}

#[test]
#[ignore = "needs the package consumer: make test-discharge"]
#[trace("FR-008-AC-5", "FR-008-AC-2", "FR-007-AC-2")]
fn each_set_shows_one_covered_one_uncovered_and_one_not_applicable_clause() {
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
#[ignore = "needs the package consumer: make test-discharge"]
#[trace("FR-008-AC-5")]
fn a_set_out_of_scope_shows_no_covered_clause() {
    let (id, context) = OUT_OF_SCOPE;
    let sets = manifest_sets();
    let set = set_named(&sets, id);
    let world = World::new("out-of-scope");
    let rows = world.matrix(&evaluate(set, &[context]));
    assert_eq!(rows.len(), ids(&set["clauses"], "id").len());
    for row in &rows {
        assert_eq!(row["compliance"], "not_applicable", "{row}");
    }
}

/// The clause expects verification records and security risk records, and the
/// second accepts no evidence, so a run alone leaves it uncovered.
#[test]
#[ignore = "PLAT-2549: the package consumer counts one output's record for the whole clause"]
#[trace("FR-008-AC-5")]
fn plat_2549_a_run_alone_does_not_cover_a_clause_with_two_outputs() {
    let clause = "annex-iii-1.2.1(a),(d)";
    let sets = manifest_sets();
    let world = World::new("run-alone");
    let evaluation = evaluate(
        set_named(&sets, "machinery-2023-1230"),
        &[
            "machinery_annex_iii_applies=yes",
            "safety_control_system=yes",
        ],
    );
    let binding = only(&evaluation, &[clause]);
    let (fact, _) = world.fact(clause, Cover::Evidence(&[("run", "tests/TM-001.md")]));
    let binding_file = world.write("binding.json", &binding);
    let facts = world.write("facts.json", &json!([fact]));
    let repo = world.repo().display().to_string();
    // A consumer with the rule may refuse the fact here or keep the row open.
    world.call(&[
        "evidence",
        "record-discharge",
        "--repo",
        &repo,
        "--binding",
        &binding_file,
        "--facts",
        &facts,
    ]);
    let rows = world.matrix(&binding);
    assert_eq!(row(&rows, clause)["compliance"], "undischarged", "{rows:?}");
}
