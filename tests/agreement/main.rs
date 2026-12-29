//! Whether the clause sets agree with what stands outside them (FR-033): the
//! applicability tables of the specification, the text of Regulation (EU)
//! 2024/1366, and the submission profiles that place the clauses.

mod rules;
mod source;
#[path = "../support/mod.rs"]
mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::sync::OnceLock;

use ix_trace_rs::trace;
use rules::{Context, Rule, table};
use serde_json::Value;
use source::{Provision, plain, resolve, times};
use support::{Query, clause_set_files, evaluate, package};

const ELECTRICITY: &str = "eu/electricity-cybersecurity-2024-1366";
const TABLES: &str = "functional/FR-033-sets-agree-with-tables-and-source.md";

/// The clause set `<authority>/<id>` in the version that the module holds, with
/// its key.
fn set(name: &str) -> (String, Value) {
    let (file, key) = clause_set_files()
        .into_iter()
        .find(|(_, key)| key.split_once('@').is_some_and(|(set, _)| set == name))
        .unwrap_or_else(|| panic!("no clause set {name}"));
    let text = fs::read_to_string(package().join("clauses").join(file)).expect("clause set");
    (key, serde_json::from_str(&text).expect("clause set JSON"))
}

fn text<'a>(value: &'a Value, member: &str) -> &'a str {
    value[member]
        .as_str()
        .unwrap_or_else(|| panic!("no text {member:?} in {value}"))
}

fn clauses(set: &Value) -> &[Value] {
    set["clauses"].as_array().expect("clauses")
}

/// The declared inputs of a set with their values.
fn declared(set: &Value) -> BTreeMap<String, Vec<String>> {
    set["classificationDimensions"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(input, values)| {
            let values = values["values"].as_array().expect("values");
            let values = values
                .iter()
                .map(|value| value.as_str().expect("value").to_owned())
                .collect();
            (input.clone(), values)
        })
        .collect()
}

/// Every combination of the values of `inputs`, each also left undeclared.
fn combinations(inputs: &BTreeMap<String, Vec<String>>) -> Vec<Context> {
    let mut contexts = vec![Context::new()];
    for (input, values) in inputs {
        contexts = contexts
            .into_iter()
            .flat_map(|context| {
                let declared = values.iter().map({
                    let context = context.clone();
                    move |value| {
                        let mut next = context.clone();
                        next.insert(input.clone(), value.clone());
                        next
                    }
                });
                declared.chain([context.clone()]).collect::<Vec<_>>()
            })
            .collect();
    }
    contexts
}

/// The inputs that the condition of each clause reads, at any depth.
fn read_by(condition: &Value, inputs: &mut BTreeSet<String>) {
    match condition {
        Value::Object(members) => {
            inputs.extend(
                members
                    .get("dimension")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            );
            members.values().for_each(|value| read_by(value, inputs));
        }
        Value::Array(terms) => terms.iter().for_each(|term| read_by(term, inputs)),
        _ => {}
    }
}

/// For each clause, every combination of the inputs that its condition or its
/// rule reads. Quire decides a clause from the inputs that the condition reads,
/// so these give each outcome that any combination of all inputs can give.
fn combinations_read(set: &Value, rules: &[(String, Rule)]) -> Vec<Context> {
    let declared = declared(set);
    let mut contexts = BTreeSet::new();
    for clause in clauses(set) {
        let mut read = BTreeSet::new();
        read_by(&clause["applicability"], &mut read);
        let id = text(clause, "id");
        for (_, rule) in rules.iter().filter(|(name, _)| name == id) {
            read.extend(rule.inputs().iter().map(|(input, _)| (*input).to_owned()));
        }
        let mut inputs = declared.clone();
        inputs.retain(|input, _| read.contains(input));
        contexts.extend(combinations(&inputs));
    }
    contexts.into_iter().collect()
}

/// The outcome that Quire gives each clause.
fn outcomes(key: &str, context: &Context) -> BTreeMap<String, String> {
    let entries = context
        .iter()
        .map(|(input, value)| format!("{input}={value}"))
        .collect();
    let result = evaluate(&package(), &Query::parse(key, entries));
    assert!(result.success, "{key} with {context:?}: {}", result.text);
    result
        .stdout
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            (cells[0].to_owned(), cells[2].to_owned())
        })
        .collect()
}

/// A context with the outcome of each clause.
type Evaluation = (Context, BTreeMap<String, String>);

/// The electricity set evaluated for every combination of its inputs.
fn electricity() -> &'static [Evaluation] {
    static EVALUATIONS: OnceLock<Vec<Evaluation>> = OnceLock::new();
    EVALUATIONS.get_or_init(|| {
        let (key, set) = set(ELECTRICITY);
        let contexts = combinations(&declared(&set));
        assert!(contexts.len() >= 432, "{} contexts", contexts.len());
        contexts
            .into_iter()
            .map(|context| {
                let outcomes = outcomes(&key, &context);
                (context, outcomes)
            })
            .collect()
    })
}

/// The clause ID and the rule of each row of a table.
fn rules(file: &str, heading: &str, column: &str) -> Vec<(String, Rule)> {
    table(file, heading)
        .into_iter()
        .map(|row| {
            let rule = row
                .get(column)
                .map_or(Rule::Always, |rule| Rule::parse(rule));
            let id = row.get("Clause ID").or_else(|| row.get("MDCG ID"));
            (id.expect("clause id column").clone(), rule)
        })
        .collect()
}

/// The rule of each provision that the electricity table names. The set holds
/// one clause for each.
fn electricity_rules() -> Vec<(String, Rule)> {
    rules(TABLES, "Electricity Applicability Table", "Applicability")
        .into_iter()
        .flat_map(|(id, rule)| {
            source::cited(&id)
                .unwrap_or_else(|| panic!("no provision: {id}"))
                .into_iter()
                .map(move |(provision, _)| (provision, rule.clone()))
        })
        .collect()
}

/// Every difference between a set and its rules: clauses, inputs, outcomes.
fn differences(set: &Value, rules: &[(String, Rule)], evaluations: &[Evaluation]) -> Vec<String> {
    let mut errors = Vec::new();
    let held: Vec<&str> = clauses(set)
        .iter()
        .map(|clause| text(clause, "id"))
        .collect();
    let required: Vec<&str> = rules.iter().map(|(id, _)| id.as_str()).collect();
    if sorted(&held) != sorted(&required) {
        errors.push(format!("the set holds {held:?}, the table {required:?}"));
    }
    let used: BTreeSet<&str> = rules
        .iter()
        .flat_map(|(_, rule)| rule.inputs())
        .map(|(input, _)| input)
        .collect();
    let inputs = declared(set);
    let named: BTreeSet<&str> = inputs.keys().map(String::as_str).collect();
    if used != named {
        errors.push(format!(
            "the set declares {named:?}, the table uses {used:?}"
        ));
    }
    for (input, value) in rules.iter().flat_map(|(_, rule)| rule.inputs()) {
        if !inputs
            .get(input)
            .is_some_and(|values| values.iter().any(|v| v == value))
        {
            errors.push(format!("the set has no value {value} for {input}"));
        }
    }
    for (id, rule) in rules {
        let wrong: Vec<String> = evaluations
            .iter()
            .filter_map(|(context, outcomes)| {
                let actual = outcomes.get(id).map_or("absent", String::as_str);
                let expected = rule.outcome(context);
                (actual != expected)
                    .then(|| format!("{actual} instead of {expected} with {context:?}"))
            })
            .collect();
        if let Some(first) = wrong.first() {
            errors.push(format!(
                "{id}: {} wrong outcomes, first {first}",
                wrong.len()
            ));
        }
    }
    errors
}

fn sorted<'a>(ids: &[&'a str]) -> Vec<&'a str> {
    let mut ids = ids.to_vec();
    ids.sort_unstable();
    ids
}

fn assert_none(errors: &[String]) {
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

#[test]
#[trace("FR-033-AC-1", "FR-029-AC-1", "FR-029-AC-2")]
fn electricity_clauses_apply_as_the_table_says_for_every_combination() {
    let (_, set) = set(ELECTRICITY);
    assert_none(&differences(&set, &electricity_rules(), electricity()));
}

/// The clauses whose duty depends on what is procured (FR-033-AC-2).
const PROCUREMENT: [&str; 3] = ["art-33(3)", "art-33(4)", "art-35(1)"];

#[test]
#[trace("FR-033-AC-2")]
fn the_value_other_binds_no_electricity_clause() {
    let mut errors = Vec::new();
    let mut seen = 0;
    for (context, outcomes) in electricity() {
        let other = |input: &str| context.get(input).is_some_and(|value| value == "other");
        for (id, outcome) in outcomes {
            let procured = other("procurement_scope") && PROCUREMENT.contains(&id.as_str());
            if other("entity_impact") || procured {
                seen += 1;
                if outcome == "binding" {
                    errors.push(format!("{id} binds with {context:?}"));
                }
            }
        }
    }
    assert!(seen > 2000, "only {seen} outcomes looked at");
    assert_none(&errors);
}

#[test]
#[trace(
    "FR-033-AC-1",
    "FR-004-AC-1",
    "FR-004-AC-2",
    "FR-004-AC-3",
    "FR-005-AC-1",
    "FR-019-AC-1",
    "FR-019-AC-3",
    "FR-019-AC-4",
    "FR-032-AC-2"
)]
fn clauses_of_the_small_sets_apply_as_their_tables_say_for_every_combination() {
    let mut errors = Vec::new();
    for (name, file, heading) in [
        ("eu/mdr-2017-745", "spec.md", "MDR Clause Table"),
        ("eu-mdcg/mdcg-2019-16", "spec.md", "MDCG Companion Table"),
        ("eu/gdpr-2016-679", "spec.md", "GDPR Clause Table"),
        (
            "eu/ai-act-2024-1689",
            "spec.md",
            "AI Act High-Risk Obligations Table",
        ),
        (
            "unece/vehicle-cybersecurity-r155",
            TABLES,
            "UNECE R155 Applicability Table",
        ),
        (
            "unece/vehicle-software-updates-r156",
            TABLES,
            "UNECE R156 Applicability Table",
        ),
        (
            "unece/vehicle-cybersecurity-r155-notices",
            TABLES,
            "UNECE R155 Notices Applicability Table",
        ),
        ("eu/dora-2022-2554", TABLES, "DORA Applicability Table"),
        (
            "eu/mdr-2017-745-vigilance",
            TABLES,
            "MDR Vigilance Applicability Table",
        ),
    ] {
        let (key, set) = set(name);
        let rules = rules(file, heading, "Applicability");
        let evaluations: Vec<Evaluation> = combinations(&declared(&set))
            .into_iter()
            .map(|context| {
                let outcomes = outcomes(&key, &context);
                (context, outcomes)
            })
            .collect();
        errors.extend(
            differences(&set, &rules, &evaluations)
                .into_iter()
                .map(|error| format!("{key}: {error}")),
        );
    }
    assert_none(&errors);
}

#[test]
#[trace(
    "FR-033-AC-1",
    "FR-019-AC-1",
    "FR-019-AC-3",
    "FR-019-AC-4",
    "FR-019-AC-5",
    "FR-024-AC-3"
)]
fn clauses_of_the_large_sets_apply_as_their_tables_say_for_every_combination_they_read() {
    let mut errors = Vec::new();
    for (name, file, heading, column) in [
        (
            "eu/ai-act-2024-1689-annex-iv",
            "spec.md",
            "AI Act Annex IV Table",
            "Applicability expression",
        ),
        (
            "eu/eu-gmp-annex-11",
            "spec.md",
            "Annex 11 Clause Table",
            "Applicability",
        ),
        (
            "eu/machinery-2023-1230",
            TABLES,
            "Machinery Applicability Table",
            "Applicability",
        ),
    ] {
        let (key, set) = set(name);
        let rules = rules(file, heading, column);
        let evaluations: Vec<Evaluation> = combinations_read(&set, &rules)
            .into_iter()
            .map(|context| {
                let outcomes = outcomes(&key, &context);
                (context, outcomes)
            })
            .collect();
        errors.extend(
            differences(&set, &rules, &evaluations)
                .into_iter()
                .map(|error| format!("{key}: {error}")),
        );
    }
    assert_none(&errors);
}

#[test]
#[trace("FR-033-AC-1")]
fn every_clause_set_has_a_comparison() {
    let compared = [
        "eu-mdcg/mdcg-2019-16",
        "eu/ai-act-2024-1689",
        "eu/ai-act-2024-1689-annex-iv",
        "eu/dora-2022-2554",
        "eu/electricity-cybersecurity-2024-1366",
        "eu/eu-gmp-annex-11",
        "eu/gdpr-2016-679",
        "eu/machinery-2023-1230",
        "eu/mdr-2017-745",
        "eu/mdr-2017-745-vigilance",
        "unece/vehicle-cybersecurity-r155",
        "unece/vehicle-cybersecurity-r155-notices",
        "unece/vehicle-software-updates-r156",
    ];
    let keys: Vec<String> = clause_set_files().into_iter().map(|(_, key)| key).collect();
    let held: Vec<&str> = keys
        .iter()
        .map(|key| key.split_once('@').expect("version").0)
        .collect();
    assert_eq!(sorted(&held), compared);
}

/// The provisions that a clause cites, or a message that names the clause.
fn provisions<'a>(id: &str, known: &'a [Provision]) -> Result<Vec<&'a Provision>, String> {
    let cited = resolve(id, known, |provision| &provision.id)
        .ok_or_else(|| format!("{id}: the source table has no such provision"))?;
    for (provision, points) in &cited {
        if points.iter().next_back().copied() > provision.last_point {
            return Err(format!("{id}: {} has no such point", provision.id));
        }
    }
    Ok(cited.into_iter().map(|(provision, _)| provision).collect())
}

#[test]
#[trace("FR-033-AC-3")]
fn electricity_clauses_agree_with_the_source_table() {
    let source = source::read();
    let (_, set) = set(ELECTRICITY);
    let mut errors = Vec::new();
    let mut uncited: BTreeSet<&str> = source.provisions.iter().map(|p| p.id.as_str()).collect();
    for clause in clauses(&set) {
        let id = text(clause, "id");
        let cited = match provisions(id, &source.provisions) {
            Ok(cited) => cited,
            Err(error) => {
                errors.push(error);
                continue;
            }
        };
        let title = plain(text(clause, "title"));
        let stated = times(text(clause, "text"));
        let mut allowed = BTreeSet::new();
        let mut derived = Vec::new();
        for provision in cited {
            uncited.remove(provision.id.as_str());
            for subject in &provision.subject {
                if !title.contains(subject.as_str()) {
                    errors.push(format!("{id}: the title does not name {subject:?}"));
                }
            }
            if text(clause, "force") != provision.force {
                errors.push(format!("{id}: the source is {}", provision.force));
            }
            allowed.insert(&provision.applies_from);
            allowed.extend(&provision.deadline);
            allowed.extend(provision.other_times.iter().map(|(time, _)| time));
            derived.extend(&provision.follows_from);
        }
        for time in stated.iter().filter(|time| !allowed.contains(time)) {
            match derived.iter().find(|derived| derived.period == **time) {
                Some(derived) => errors.extend(
                    derived
                        .lacks(text(clause, "text"))
                        .map(|lack| format!("{id}: {lack}")),
                ),
                None => errors.push(format!("{id}: the source does not give {time}")),
            }
        }
    }
    errors.extend(uncited.iter().map(|id| format!("no clause cites {id}")));
    assert_none(&errors);
}

#[test]
#[trace("FR-033-AC-3")]
fn periods_in_number_words_are_read() {
    for (words, period) in [
        ("within thirty days", "30 days"),
        ("every fifteen months", "15 months"),
        ("seventy-two hours", "72 hours"),
        ("twenty-one calendar days", "21 days"),
        ("one hundred and eighty days", "180 days"),
        ("two years", "2 years"),
    ] {
        assert_eq!(times(words), BTreeSet::from([period.to_owned()]), "{words}");
    }
}

#[test]
#[trace("FR-033-AC-3")]
fn the_electricity_set_names_the_edition_of_the_source_table() {
    let about = source::read().about;
    let (_, set) = set(ELECTRICITY);
    let named = &set["source"];
    assert_eq!(text(named, "officialUrl"), about["Address"]);
    for member in ["title", "identifier"] {
        assert!(
            text(named, member).contains(&format!("(EU) {}", about["Regulation"])),
            "{member}"
        );
    }
    assert!(text(named, "title").contains(&about["Subject"]));
    assert!(times(text(named, "identifier")).contains(&about["Consolidated"]));
    let version = text(&set, "version");
    assert!(
        [&about["Consolidated"], &about["Corrigendum"]].contains(&&version.to_owned()),
        "{version} is no edition of the source table"
    );
}

#[test]
#[trace("FR-033-AC-3")]
fn the_source_table_shows_each_subject_and_deadline_in_words_of_the_source() {
    let source = source::read();
    let mut errors = Vec::new();
    let mut ids = BTreeSet::new();
    for provision in &source.provisions {
        if !ids.insert(&provision.id) {
            errors.push(format!("{} is there twice", provision.id));
        }
        let quote = plain(&provision.quote);
        let heading = plain(&provision.heading);
        if provision.subject.is_empty() {
            errors.push(format!("{}: no subject", provision.id));
        }
        for subject in &provision.subject {
            if !quote.contains(subject.as_str()) && !heading.contains(subject.as_str()) {
                errors.push(format!(
                    "{}: {subject:?} is no word of the source",
                    provision.id
                ));
            }
        }
        for (time, place) in &provision.other_times {
            if !place.starts_with("Article ") {
                errors.push(format!("{}: {time} without its article", provision.id));
            }
        }
        for derived in &provision.follows_from {
            let id = derived.place.replace("Article ", "art-");
            let given = source.provisions.iter().any(|other| {
                other.id == id
                    && other.deadline.contains(&derived.period)
                    && derived
                        .start
                        .as_ref()
                        .is_none_or(|start| other.reference.contains(start))
            });
            if !given {
                errors.push(format!(
                    "{}: {} does not give {}",
                    provision.id, derived.place, derived.period
                ));
            }
        }
        for deadline in &provision.deadline {
            let shown = quote.contains(deadline.as_str());
            if !shown {
                errors.push(format!("{}: no {deadline:?} in the quote", provision.id));
            }
        }
    }
    assert_none(&errors);
}

#[test]
#[trace("FR-033-AC-4")]
fn every_deadline_of_the_source_is_in_the_text_of_its_clause() {
    let source = source::read();
    let (_, set) = set(ELECTRICITY);
    let mut open: BTreeSet<&str> = source
        .provisions
        .iter()
        .filter(|provision| !provision.deadline.is_empty())
        .map(|provision| provision.id.as_str())
        .collect();
    let mut errors = Vec::new();
    for clause in clauses(&set) {
        let id = text(clause, "id");
        let words = text(clause, "text");
        for provision in provisions(id, &source.provisions).unwrap_or_default() {
            open.remove(provision.id.as_str());
            for deadline in &provision.deadline {
                if !plain(words).contains(deadline.as_str()) {
                    errors.push(format!("{id}: the text does not state {deadline:?}"));
                }
            }
            for reference in &provision.reference {
                if !words.contains(reference.as_str()) {
                    errors.push(format!("{id}: the text does not name {reference}"));
                }
            }
        }
    }
    errors.extend(open.iter().map(|id| format!("no clause for {id}")));
    assert_none(&errors);
}

/// The clause IDs in the one-line lists of a submission profile, by clause set.
/// An ID with a comma stands in quotes.
fn placed(profile: &str) -> BTreeMap<String, Vec<String>> {
    let mut placed: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in profile.lines().map(str::trim) {
        if let Some(key) = line.strip_prefix("- set: {") {
            let members: BTreeMap<&str, &str> = key
                .trim_end_matches('}')
                .split(", ")
                .filter_map(|member| member.split_once(": "))
                .map(|(name, value)| (name, value.trim_matches('"')))
                .collect();
            current = Some(format!(
                "{}/{}@{}",
                members["authority"], members["id"], members["version"]
            ));
        } else if line.starts_with("ids:") {
            let list = line
                .strip_prefix("ids: [")
                .and_then(|ids| ids.strip_suffix(']'))
                .unwrap_or_else(|| panic!("not a list on one line: {line}"));
            let ids = placed
                .entry(current.take().expect("a set before the ids"))
                .or_default();
            let mut quoted = false;
            ids.extend(
                list.split(|c: char| {
                    quoted ^= c == '"';
                    c == ',' && !quoted
                })
                .map(|id| id.trim().trim_matches('"').to_owned()),
            );
        }
        assert!(
            line.starts_with("- set: {") || !line.contains("set:"),
            "another form of a clause set: {line}"
        );
    }
    assert!(current.is_none(), "a clause set without ids: {current:?}");
    placed
}

#[test]
#[trace("FR-033-AC-5")]
fn every_profile_places_each_clause_of_its_sets_in_one_section() {
    let required: BTreeMap<String, String> = table(TABLES, "Submission profiles")
        .into_iter()
        .map(|row| (row["Profile"].clone(), row["Clause sets"].replace('`', "")))
        .collect();
    let mut errors = Vec::new();
    let mut shipped = BTreeSet::new();
    for entry in fs::read_dir(package().join("submissions")).expect("submissions/") {
        let path = entry.expect("entry").path();
        let profile = path
            .file_stem()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        let placed = placed(&fs::read_to_string(&path).expect("submission profile"));
        let mut expected: BTreeMap<String, Vec<String>> = required
            .get(&profile)
            .map(String::as_str)
            .into_iter()
            .flat_map(|sets| sets.split(", "))
            .map(|name| {
                let (key, set) = set(name);
                let ids = clauses(&set)
                    .iter()
                    .map(|clause| text(clause, "id").to_owned())
                    .collect();
                (key, ids)
            })
            .collect();
        for (key, ids) in &placed {
            let held = expected.remove(key).unwrap_or_default();
            let mut counts: BTreeMap<&str, usize> =
                held.iter().map(|id| (id.as_str(), 0)).collect();
            for id in ids {
                match counts.get_mut(id.as_str()) {
                    Some(count) => *count += 1,
                    None => errors.push(format!("{profile}: {key} has no {id:?} to place")),
                }
            }
            errors.extend(
                counts
                    .iter()
                    .filter(|(_, count)| **count != 1)
                    .map(|(id, count)| format!("{profile}: {key} {id} is in {count} sections")),
            );
        }
        errors.extend(
            expected
                .keys()
                .map(|key| format!("{profile}: does not select {key}")),
        );
        shipped.insert(profile);
    }
    assert_none(&errors);
    assert_eq!(shipped, required.into_keys().collect::<BTreeSet<_>>());
}
