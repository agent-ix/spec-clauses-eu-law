//! The DORA set (FR-040): every provision of its articles is a clause or a
//! stated omission, and its four inputs decide what binds.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use ix_trace_rs::trace;
use serde_json::Value;
use support::{Query, clause_set_files, evaluate, package, root};

const SET: &str = "eu/dora-2022-2554";
const VERSION: &str = "2022-12-27-data2";

/// The numbered paragraphs of Articles 5 to 30 of Regulation (EU) 2022/2554.
/// Zero: the set treats the article as one provision.
const PARAGRAPHS: [(u8, u8); 26] = [
    (5, 4),
    (6, 10),
    (7, 0),
    (8, 7),
    (9, 4),
    (10, 4),
    (11, 11),
    (12, 7),
    (13, 7),
    (14, 3),
    (15, 0),
    (16, 3),
    (17, 3),
    (18, 4),
    (19, 8),
    (20, 0),
    (21, 0),
    (22, 0),
    (23, 0),
    (24, 6),
    (25, 3),
    (26, 11),
    (27, 3),
    (28, 10),
    (29, 2),
    (30, 5),
];

fn set() -> Value {
    let (file, _) = clause_set_files()
        .into_iter()
        .find(|(_, key)| *key == format!("{SET}@{VERSION}"))
        .expect("DORA clause set");
    let text = fs::read_to_string(package().join("clauses").join(file)).expect("clause set");
    serde_json::from_str(&text).expect("clause set JSON")
}

fn strings<'a>(value: &'a Value, member: &str) -> Vec<&'a str> {
    value[member]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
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

fn omitted(set: &Value) -> Vec<&str> {
    set["scope"]["omissions"]
        .as_array()
        .expect("omissions")
        .iter()
        .flat_map(|omission| {
            let reason = omission["reason"].as_str().unwrap_or_default();
            assert!(!reason.is_empty(), "{omission}");
            strings(omission, "ids")
        })
        .collect()
}

/// Every provision that is not accounted for exactly once. A point of a
/// paragraph, such as `art-9(4)(a)`, holds its paragraph.
fn unaccounted(set: &Value) -> Vec<String> {
    let held = ids(set);
    let left_out = omitted(set);
    let mut errors = Vec::new();
    for (article, paragraphs) in PARAGRAPHS {
        let provisions = if paragraphs == 0 {
            vec![format!("art-{article}")]
        } else {
            (1..=paragraphs)
                .map(|paragraph| format!("art-{article}({paragraph})"))
                .collect()
        };
        for provision in provisions {
            let point = format!("{provision}(");
            let clause = held
                .iter()
                .any(|id| *id == provision || id.starts_with(&point));
            match (clause, left_out.contains(&provision.as_str())) {
                (true, true) => errors.push(format!("{provision} is a clause and an omission")),
                (false, false) => errors.push(format!("{provision} is neither")),
                _ => {}
            }
        }
    }
    errors
}

/// The ids of the clauses that bind for the four inputs, in the order
/// framework, microenterprise, threat-led testing, ICT services.
fn binding(values: [&str; 4]) -> BTreeSet<String> {
    let names = [
        "dora_ict_risk_framework",
        "dora_microenterprise",
        "dora_tlpt_identified",
        "dora_ict_third_party_services",
    ];
    let context = names
        .iter()
        .zip(values)
        .map(|(name, value)| format!("{name}={value}"))
        .collect();
    let result = evaluate(
        &package(),
        &Query::parse(&format!("{SET}@{VERSION}"), context),
    );
    assert!(result.success, "{}", result.text);
    let outcomes: BTreeMap<String, String> = result
        .stdout
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            (cells[0].to_owned(), cells[2].to_owned())
        })
        .collect();
    assert_eq!(outcomes.len(), ids(&set()).len());
    outcomes
        .into_iter()
        .filter_map(|(id, outcome)| (outcome == "binding").then_some(id))
        .collect()
}

/// The article of a clause of the Regulation, or `None` for the Delegated
/// Regulation.
fn article(id: &str) -> Option<u8> {
    let rest = id.strip_prefix("art-")?;
    Some(
        rest.split('(')
            .next()
            .and_then(|number| number.parse().ok())
            .unwrap_or_else(|| panic!("{id}: no article number")),
    )
}

fn articles(ids: &BTreeSet<String>) -> BTreeSet<Option<u8>> {
    ids.iter().map(|id| article(id)).collect()
}

#[test]
#[trace("FR-040-AC-1")]
fn every_provision_is_a_clause_or_a_stated_omission() {
    let set = set();
    assert_eq!(unaccounted(&set), Vec::<String>::new());
    let all = ids(&set);
    let unique: BTreeSet<&str> = all.iter().copied().collect();
    assert_eq!(unique.len(), all.len(), "a clause id is used twice");
}

#[test]
#[trace("FR-040-AC-1")]
fn a_set_with_a_clause_removed_is_refused() {
    let mut set = set();
    set["clauses"]
        .as_array_mut()
        .expect("clauses")
        .retain(|clause| clause["id"] != "art-28(3)");
    assert_eq!(unaccounted(&set), ["art-28(3) is neither"]);
}

#[test]
#[trace("FR-040-AC-2")]
fn the_framework_decides_between_articles_5_to_14_and_article_16() {
    let full = articles(&binding(["full", "no", "yes", "critical_or_important"]));
    let expected = (5..=14)
        .chain(17..=19)
        .chain(24..=31)
        .chain([42])
        .map(Some)
        .chain([None])
        .collect::<BTreeSet<_>>();
    assert_eq!(full, expected);

    let simplified = binding(["simplified", "no", "no", "critical_or_important"]);
    let expected = (16..=19)
        .chain([24, 25])
        .chain(28..=31)
        .chain([42])
        .map(Some)
        .collect::<BTreeSet<_>>();
    assert_eq!(articles(&simplified), expected);
    assert!(!simplified.contains("art-28(2)"));
}

#[test]
#[trace("FR-040-AC-2")]
fn a_microenterprise_has_its_own_testing_rule_and_fewer_duties() {
    let other = binding(["full", "no", "no", "critical_or_important"]);
    let micro = binding(["full", "yes", "no", "critical_or_important"]);
    let only_other: Vec<&String> = other.difference(&micro).collect();
    assert_eq!(
        only_other,
        [
            "art-11(10)",
            "art-11(7)",
            "art-13(7)",
            "art-24(1)",
            "art-24(2)",
            "art-24(3)",
            "art-24(4)",
            "art-24(5)",
            "art-24(6)",
            "art-25(1)",
            "art-28(2)",
            "art-5(3)",
            "art-6(6)",
            "art-8(3)",
            "art-8(7)",
        ]
    );
    let only_micro: Vec<&String> = micro.difference(&other).collect();
    assert_eq!(only_micro, ["art-25(3)"]);
}

#[test]
#[trace("FR-040-AC-3")]
fn the_ict_services_decide_the_third_party_clauses() {
    let third_party = |id: &&String| matches!(article(id), Some(28..=31 | 42));
    let none = binding(["full", "no", "no", "none"]);
    assert_eq!(
        none.iter().filter(third_party).collect::<Vec<_>>(),
        ["art-28(2)"]
    );
    let critical = binding(["full", "no", "no", "critical_or_important"]);
    let other = binding(["full", "no", "no", "other"]);
    let only_critical: Vec<&String> = critical.difference(&other).collect();
    assert_eq!(
        only_critical,
        [
            "art-28(8)",
            "art-29(1)",
            "art-29(2)",
            "art-30(3)(a)",
            "art-30(3)(b)",
            "art-30(3)(c)",
            "art-30(3)(d)",
            "art-30(3)(e)",
            "art-30(3)(f)",
        ]
    );
    assert!(other.contains("art-30(2)(a)"));
}

#[test]
#[trace("FR-040-AC-4")]
fn a_clause_on_something_done_does_not_rest_on_a_procedure_alone() {
    const DONE: [&str; 6] = [
        "testing",
        "audit",
        "review",
        "due-diligence",
        "records",
        "classification",
    ];
    let set = set();
    let mut checked = 0;
    for clause in clauses(&set) {
        if !strings(clause, "subjects")
            .iter()
            .any(|subject| DONE.contains(subject))
        {
            continue;
        }
        checked += 1;
        assert!(
            strings(clause, "expectedOutputs")
                .iter()
                .any(|output| set["outputCatalog"][output]["kind"] != "procedure"),
            "{}: only a procedure",
            clause["id"]
        );
    }
    assert!(checked > 30, "only {checked} clauses");
}

#[test]
#[trace("FR-040-AC-5")]
fn the_readme_states_the_coverage_the_inputs_and_the_change() {
    let readme = fs::read_to_string(root().join("README.md")).expect("README");
    let section = |heading: &str| {
        let (_, rest) = readme.split_once(heading).unwrap_or_else(|| {
            panic!("README: no {heading}");
        });
        rest.split("\n### ")
            .next()
            .expect("section")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let guide = section("### DORA digital operational resilience\n");
    let set = set();
    let dimensions = set["classificationDimensions"].as_object().expect("inputs");
    for (name, dimension) in dimensions {
        assert!(guide.contains(&format!("`{name}`")), "README: {name}");
        for value in strings(dimension, "values") {
            assert!(guide.contains(&format!("`{value}`")), "README: {value}");
        }
    }
    for said in [
        "Not covered:",
        "The set holds only Article 25 of Delegated Regulation (EU) 2024/1774 and the reporting time limits.",
        "central securities depositories, central counterparties or data reporting service providers",
        "`scope.omissions`",
    ] {
        assert!(guide.contains(said), "README: {said}");
    }
    let change = section(&format!(
        "### `{SET}@{VERSION}` replaces `{SET}@2022-12-27`\n"
    ));
    assert!(change.contains("Record your facts for the four clauses again"));
}

/// Trace: FR-040-AC-6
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
