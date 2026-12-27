//! Each clause set compared with the table filled from the official text
//! (FR-033). `tests/data/source/<set file>.tsv` holds one row for each clause,
//! in the order of the set.

mod support;

use std::collections::BTreeSet;
use std::fs;

use ix_trace_rs::trace;
use serde_json::{Value, json};
use support::times::times;
use support::{clause_set_files, package, root};

const COLUMNS: [&str; 9] = [
    "clause", "article", "heading", "title", "deadline", "times", "applies", "quote", "summary",
];
const HEADERS: [&str; 7] = [
    "url",
    "accessed",
    "set-url",
    "set-version",
    "identifier-dates",
    "application-dates",
    "exceptions",
];

struct Set {
    /// The file name without its extension, which names the table too.
    stem: String,
    value: Value,
    table: String,
}

fn sets() -> Vec<Set> {
    clause_set_files()
        .into_iter()
        .map(|(file, _)| {
            let path = package().join("clauses").join(&file);
            let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
            let text = fs::read_to_string(&path).expect("clause set");
            let table = root().join("tests/data/source").join(format!("{stem}.tsv"));
            Set {
                value: serde_json::from_str(&text).expect("clause set JSON"),
                table: fs::read_to_string(&table)
                    .unwrap_or_else(|e| panic!("{}: {e}", table.display())),
                stem,
            }
        })
        .collect()
}

fn set(stem: &str) -> Set {
    sets()
        .into_iter()
        .find(|set| set.stem.starts_with(stem))
        .expect("a set")
}

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

fn list(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn joined(values: impl IntoIterator<Item = String>) -> String {
    let values: Vec<String> = values.into_iter().collect();
    if values.is_empty() {
        "-".to_owned()
    } else {
        values.join("; ")
    }
}

/// The numbers and letters of a clause ID or of a citation, without the words
/// that only name the unit: `art-30(1)(a)` and `Article 30(1)(a)` give the same.
fn number(citation: &str) -> Vec<String> {
    const UNITS: [&str; 9] = [
        "art",
        "article",
        "annex",
        "section",
        "point",
        "points",
        "paragraph",
        "paragraphs",
        "and",
    ];
    citation
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| !token.is_empty() && !UNITS.contains(&token.to_lowercase().as_str()))
        .map(str::to_lowercase)
        .collect()
}

/// The clause whose report the stage `stage` is.
fn stage_clause<'a>(set: &'a Value, stage: &str) -> &'a str {
    list(&set["clauses"])
        .iter()
        .find(|clause| {
            list(&clause["reportingObligations"])
                .iter()
                .any(|report| report["stage"] == stage)
        })
        .map_or("?", |clause| text(clause, "id"))
}

/// Each deadline of the clause: its kind, its numbers and, for one that runs
/// from another report, the clause of that report and the occurrence.
fn deadlines(set: &Value, clause: &Value) -> String {
    joined(list(&clause["reportingObligations"]).iter().map(|report| {
        let deadline = report["deadline"].as_object().expect("a deadline");
        let mut words = vec![deadline["kind"].as_str().expect("a kind").to_owned()];
        for key in ["days", "hours", "awareHours", "months"] {
            words.extend(deadline.get(key).map(Value::to_string));
        }
        if let Some(stage) = deadline.get("stage").and_then(Value::as_str) {
            words.push(format!("after {}", stage_clause(set, stage)));
        }
        words.extend(
            deadline
                .get("occurrence")
                .and_then(Value::as_str)
                .map(str::to_owned),
        );
        let known = [
            "kind",
            "days",
            "hours",
            "awareHours",
            "months",
            "stage",
            "occurrence",
        ];
        for key in deadline.keys() {
            assert!(
                known.contains(&key.as_str()),
                "unknown deadline member {key}"
            );
        }
        words.join(" ")
    }))
}

/// The periods and dates that the title, the text and the report notes state.
fn stated_times(clause: &Value) -> String {
    let mut words = format!("{}. {}", text(clause, "title"), text(clause, "text"));
    for report in list(&clause["reportingObligations"]) {
        words.push(' ');
        words.push_str(text(report, "note"));
    }
    joined(times(&words))
}

/// The application dates that the set records for the clause, when it records
/// application dates.
fn set_dates(set: &Value, id: &str) -> Option<BTreeSet<String>> {
    let records = set["source"]["applicationDates"].as_array()?;
    Some(
        records
            .iter()
            .filter(|record| list(&record["clauses"]).iter().any(|clause| clause == id))
            .map(|record| text(record, "date").to_owned())
            .collect(),
    )
}

fn is_date(value: &str) -> bool {
    let parts: Vec<&str> = value.split('-').collect();
    let digits =
        |part: &str, length| part.len() == length && part.bytes().all(|byte| byte.is_ascii_digit());
    matches!(parts[..], [year, month, day]
        if digits(year, 4) && digits(month, 2) && digits(day, 2))
}

/// The dates that a text states, in the order of the text and as often as it
/// states them. A date is three words: day, month and year.
fn dates_in_order(text: &str) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    words
        .windows(3)
        .flat_map(|window| times(&window.join(" ")))
        .filter(|time| is_date(time))
        .collect()
}

/// Each application exception of the set that states a date: its citation and
/// its header entry, such as `2026-05-26 Article 120(3f) states 2024-05-26`.
fn exception_dates(set: &Value) -> Vec<(&str, String)> {
    list(&set["source"]["applicationExceptions"])
        .iter()
        .filter_map(|exception| {
            let source = text(exception, "source");
            let date = exception.get("date").and_then(Value::as_str);
            let stated = dates_in_order(text(exception, "text"));
            if date.is_none() && stated.is_empty() {
                return None;
            }
            let mut entry = date.map_or_else(String::new, |date| format!("{date} "));
            entry.push_str(source);
            if !stated.is_empty() {
                entry.push_str(" states ");
                entry.push_str(&stated.join(", "));
            }
            Some((source, entry))
        })
        .collect()
}

/// The differences of the `exceptions` header, each naming the exception whose
/// entry the table lacks.
fn exception_differences(set: &Value, value: &str) -> Vec<String> {
    let entries = exception_dates(set);
    let expected = joined(entries.iter().map(|(_, entry)| entry.clone()));
    if value == expected {
        return Vec::new();
    }
    let mut found: Vec<String> = entries
        .iter()
        .filter(|(_, entry)| !value.split("; ").any(|written| written == entry))
        .map(|(source, entry)| format!("{source}: header exceptions: the table lacks {entry:?}"))
        .collect();
    // An extra, repeated or moved entry leaves no expected entry out.
    if found.is_empty() {
        found.push(format!(
            "header exceptions: the table has {value:?}, the set {expected:?}"
        ));
    }
    found
}

/// Every difference between a set and its table, each naming the clause, the
/// header or the exception that differs.
fn differences(set: &Value, table: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut headers = Vec::new();
    let mut rows = Vec::<[&str; COLUMNS.len()]>::new();
    let mut columns_seen = false;
    for line in table.lines() {
        if let Some(comment) = line.strip_prefix("# ") {
            if let Some((name, value)) = comment.split_once(": ")
                && HEADERS.contains(&name)
            {
                headers.push((name, value));
            }
        } else if !columns_seen {
            columns_seen = true;
            if line.split('\t').ne(COLUMNS) {
                found.push(format!("the first line is not the columns: {line:?}"));
            }
        } else {
            let cells: Vec<&str> = line.split('\t').collect();
            match <[&str; COLUMNS.len()]>::try_from(cells) {
                Ok(row) => rows.push(row),
                Err(cells) => found.push(format!(
                    "{}: the row has {} columns, not {}",
                    cells.first().copied().unwrap_or_default(),
                    cells.len(),
                    COLUMNS.len()
                )),
            }
        }
    }
    if !table.ends_with('\n') {
        let last = table.lines().next_back().unwrap_or_default();
        let id = last.split('\t').next().unwrap_or_default();
        found.push(format!(
            "{id}: the table is half written: no line break at the end"
        ));
    }

    for name in HEADERS {
        let values: Vec<&str> = headers
            .iter()
            .filter(|(header, _)| *header == name)
            .map(|(_, value)| *value)
            .collect();
        let [value] = values[..] else {
            found.push(format!("header {name}: {} lines, not one", values.len()));
            continue;
        };
        let expected = match name {
            "url" if value.starts_with("https://") || value.starts_with("http://") => continue,
            "accessed" if is_date(value) => continue,
            "url" => "an address".to_owned(),
            "accessed" => "a date".to_owned(),
            "set-url" => text(&set["source"], "officialUrl").to_owned(),
            "set-version" => text(set, "version").to_owned(),
            "application-dates" => match set["source"].get("applicationDates") {
                Some(Value::Array(_)) => "recorded".to_owned(),
                None if value == "none-stated" => "none-stated".to_owned(),
                None => "not-recorded".to_owned(),
                Some(_) => "an invalid applicationDates member".to_owned(),
            },
            "identifier-dates" => joined(
                // By part: `Annex 11 (January 2011)` states no day.
                text(&set["source"], "identifier")
                    .split(['(', ')', ',', ';'])
                    .flat_map(times)
                    .filter(|time| is_date(time))
                    .collect::<BTreeSet<String>>(),
            ),
            _ => {
                found.extend(exception_differences(set, value));
                continue;
            }
        };
        if value != expected {
            found.push(format!(
                "header {name}: the table has {value:?}, the set {expected:?}"
            ));
        }
    }

    let clauses = list(&set["clauses"]);
    let ids: Vec<&str> = clauses.iter().map(|clause| text(clause, "id")).collect();
    let row_ids: Vec<&str> = rows.iter().map(|row| row[0]).collect();
    for id in &ids {
        match row_ids.iter().filter(|row| *row == id).count() {
            0 => found.push(format!("{id}: clause of the set has no row")),
            1 => {}
            _ => found.push(format!("{id}: more than one row")),
        }
    }
    for id in &row_ids {
        if !ids.contains(id) {
            found.push(format!("{id}: row for no clause of the set"));
        }
    }
    if found.is_empty()
        && let Some((id, _)) = ids.iter().zip(&row_ids).find(|(id, row)| id != row)
    {
        found.push(format!("{id}: rows are not in the order of the set"));
    }

    let no_application_day = headers.contains(&("application-dates", "none-stated"));
    for row in &rows {
        let id = row[0];
        for (column, cell) in COLUMNS.iter().zip(row) {
            if cell.is_empty() || cell.trim() != *cell {
                found.push(format!(
                    "{id}: {column} is empty or has outer space: {cell:?}"
                ));
            }
        }
        let [
            _,
            article,
            _,
            title,
            deadline,
            stated,
            applies,
            quote,
            summary,
        ] = *row;
        if quote == "-" || title == "-" {
            found.push(format!("{id}: a row needs a title and quoted words"));
        }
        if applies != "-" && !applies.split("; ").all(is_date) {
            found.push(format!(
                "{id}: applies is neither a date list nor '-': {applies:?}"
            ));
        }
        if no_application_day && applies != "-" {
            found.push(format!(
                "{id}: applies names a day the source does not state"
            ));
        }
        let Some(clause) = clauses.iter().find(|clause| clause["id"] == id) else {
            continue;
        };
        let mut differ = |column: &str, table: &str, set: &str| {
            if table != set {
                found.push(format!(
                    "{id}: {column}: the table has {table:?}, the set {set:?}"
                ));
            }
        };
        if number(article) != number(id) {
            differ("number", article, id);
        }
        differ("title", title, text(clause, "title"));
        differ("summary", summary, &json!(text(clause, "text")).to_string());
        differ("deadline", deadline, &deadlines(set, clause));
        differ("times", stated, &stated_times(clause));
        if let Some(dates) = set_dates(set, id) {
            let table: BTreeSet<String> = applies
                .split("; ")
                .filter(|date| *date != "-")
                .map(str::to_owned)
                .collect();
            differ("applies", &joined(table), &joined(dates));
        }
    }
    found
}

#[test]
#[trace("FR-033-AC-6")]
fn fr_033_ac_6_every_set_agrees_with_its_source_table() {
    let mut found = Vec::new();
    let sets = sets();
    for set in &sets {
        for difference in differences(&set.value, &set.table) {
            found.push(format!("{}: {difference}", set.stem));
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

#[test]
#[trace("FR-033-AC-6")]
fn fr_033_ac_6_each_set_has_one_table_and_no_table_is_left_over() {
    let mut expected: BTreeSet<String> = sets()
        .iter()
        .map(|set| format!("{}.tsv", set.stem))
        .collect();
    // The provisions of the electricity regulation, which FR-033-AC-3 reads.
    expected.insert("eu-2024-1366.tsv".to_owned());
    let found: BTreeSet<String> = fs::read_dir(root().join("tests/data/source"))
        .expect("source tables")
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(found, expected);
}

#[test]
#[trace("FR-033-AC-6")]
fn fr_033_ac_6_the_electricity_headings_equal_those_of_its_provision_table() {
    let provisions = fs::read_to_string(root().join("tests/data/source/eu-2024-1366.tsv"))
        .expect("provision table");
    let table = set("eu-electricity").table;
    for row in rows(&table) {
        let cells: Vec<&str> = row.split('\t').collect();
        let heading = provisions
            .lines()
            .map(|line| line.split('\t').collect::<Vec<_>>())
            .find(|line| line[0] == cells[0])
            .unwrap_or_else(|| panic!("{}: no provision", cells[0]))[2];
        assert_eq!(cells[2], heading, "{}: heading", cells[0]);
    }
}

/// The rows of a table, without the comments and the column line.
fn rows(table: &str) -> Vec<&str> {
    table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .skip(1)
        .collect()
}

/// `table` with the cell of one column of the row of `id` changed.
fn with_cell(table: &str, id: &str, column: &str, change: impl Fn(&str) -> String) -> String {
    let at = COLUMNS.iter().position(|name| *name == column).unwrap();
    let mut done = false;
    let lines: Vec<String> = table
        .lines()
        .map(|line| {
            let mut cells: Vec<String> = line.split('\t').map(str::to_owned).collect();
            if !line.starts_with('#') && cells[0] == id && !done {
                done = true;
                cells[at] = change(&cells[at]);
            }
            cells.join("\t")
        })
        .collect();
    assert!(done, "no row {id}");
    lines.join("\n") + "\n"
}

/// Assert that some difference names `clause` and holds `what`.
#[track_caller]
fn fails(set: &Value, table: &str, clause: &str, what: &str) {
    let found = differences(set, table);
    let named = format!("{clause}: ");
    assert!(
        found
            .iter()
            .any(|line| line.starts_with(&named) && line.contains(what)),
        "no difference {what:?} names {clause}: {found:?}"
    );
}

/// The position of the clause `id` in the set.
fn at(set: &Value, id: &str) -> usize {
    list(&set["clauses"])
        .iter()
        .position(|clause| clause["id"] == id)
        .expect("a clause")
}

#[test]
#[trace("FR-033-AC-7")]
fn fr_033_ac_7_changed_prose_with_the_same_times_names_the_clause() {
    let mut set = set("eu-ai-act-2024-1689-2026");
    let index = at(&set.value, "art-19");
    let clause = &mut set.value["clauses"][index];
    let before = clause.clone();
    clause["text"] = json!(text(&before, "text").replacen("retains", "deletes", 1));
    assert_ne!(before["text"], clause["text"]);
    assert_eq!(stated_times(&before), stated_times(clause));
    fails(&set.value, &set.table, "art-19", "summary");
}

#[test]
#[trace("FR-033-AC-7")]
fn fr_033_ac_7_a_removed_application_schedule_names_the_header() {
    let mut set = set("eu-ai-act-2024-1689-2026");
    assert!(
        set.value["source"]
            .as_object_mut()
            .unwrap()
            .remove("applicationDates")
            .is_some()
    );
    let found = differences(&set.value, &set.table);
    assert!(
        found
            .iter()
            .any(|difference| difference.starts_with("header application-dates:")),
        "{found:?}"
    );
}

#[test]
#[trace("FR-033-AC-7")]
fn fr_033_ac_7_a_changed_dora_reporting_date_names_the_affected_clauses() {
    let mut dora = set("eu-dora");
    dora.value["source"]["applicationDates"][1]["date"] = json!("2025-03-11");
    for id in ["art-19(4)(a)", "art-19(4)(b)", "art-19(4)(c)"] {
        fails(&dora.value, &dora.table, id, "applies");
    }
    assert!(
        !differences(&dora.value, &dora.table)
            .iter()
            .any(|line| line.starts_with("art-19(3):"))
    );
}

#[test]
#[trace("FR-033-AC-7")]
fn fr_033_ac_7_a_fabricated_day_for_month_only_guidance_names_the_clause() {
    let mdcg = set("eu-mdcg");
    let changed = with_cell(&mdcg.table, "2.1", "applies", |_| "2020-07-01".to_owned());
    fails(&mdcg.value, &changed, "2.1", "source does not state");
}

#[test]
#[trace("FR-033-AC-7")]
fn fr_033_ac_7_a_missing_extra_repeated_or_moved_row_names_the_clause() {
    for Set { value, table, .. } in sets() {
        let rows = rows(&table);
        for row in &rows {
            let id = row.split('\t').next().unwrap();
            let line = format!("{row}\n");
            fails(&value, &table.replacen(&line, "", 1), id, "has no row");
            fails(&value, &format!("{table}{line}"), id, "more than one row");
            let extra = line.replacen(id, &format!("{id}x"), 1);
            fails(
                &value,
                &format!("{table}{extra}"),
                &format!("{id}x"),
                "no clause",
            );

            // The set without the clause, and the set with one more.
            let mut fewer = value.clone();
            let clause = fewer["clauses"]
                .as_array_mut()
                .unwrap()
                .remove(at(&value, id));
            fails(&fewer, &table, id, "no clause");
            let mut more = value.clone();
            let mut added = clause;
            added["id"] = json!(format!("{id}x"));
            more["clauses"].as_array_mut().unwrap().push(added);
            fails(&more, &table, &format!("{id}x"), "has no row");
        }
        let [first, second, ..] = rows[..] else {
            panic!("fewer than two rows");
        };
        let moved = table.replacen(
            &format!("{first}\n{second}\n"),
            &format!("{second}\n{first}\n"),
            1,
        );
        let id = first.split('\t').next().unwrap();
        fails(&value, &moved, id, "order");
    }
}

#[test]
#[trace("FR-033-AC-7")]
fn fr_033_ac_7_an_empty_or_half_written_table_or_field_fails() {
    for Set { value, table, .. } in sets() {
        let first = list(&value["clauses"])[0]["id"].as_str().unwrap();
        let columns = format!("{}\n", COLUMNS.join("\t"));
        let header_only = &table[..table.find(&columns).unwrap() + columns.len()];
        for broken in ["", header_only] {
            for clause in list(&value["clauses"]) {
                fails(&value, broken, text(clause, "id"), "has no row");
            }
        }
        let last = rows(&table).pop().unwrap();
        let id = last.split('\t').next().unwrap();
        // Cut inside the last row, and at its end without the line break.
        for cut in [last.len() / 2, 1] {
            fails(&value, &table[..table.len() - cut], id, "half written");
        }
        for column in &COLUMNS[1..] {
            let empty = with_cell(&table, first, column, |_| String::new());
            fails(&value, &empty, first, "empty");
        }
        for header in HEADERS {
            let line = format!("# {header}: ");
            let without: String = table
                .lines()
                .filter(|row| !row.starts_with(&line))
                .map(|row| format!("{row}\n"))
                .collect();
            let found = differences(&value, &without);
            assert!(
                found
                    .iter()
                    .any(|row| row.starts_with(&format!("header {header}"))),
                "{header}: {found:?}"
            );
        }
    }
}

#[test]
#[trace("FR-033-AC-7")]
fn fr_033_ac_7_a_near_miss_title_names_the_clause() {
    let near: [fn(&str) -> String; 9] = [
        |title| format!("{title}."),
        |title| format!("{title} "),
        |title| format!(" {title}"),
        |title| title.replacen(' ', "  ", 1) + if title.contains(' ') { "" } else { " " },
        |title| title.replacen(' ', "\u{a0}", 1) + if title.contains(' ') { "" } else { "\u{a0}" },
        |title| format!("{title}\u{200b}"),
        |title| title.to_uppercase(),
        |title| title.replacen('e', "\u{435}", 1) + if title.contains('e') { "" } else { "s" },
        |title| title.chars().skip(1).collect(),
    ];
    for Set { value, table, .. } in sets() {
        for (at, clause) in list(&value["clauses"]).iter().enumerate() {
            let id = text(clause, "id");
            let title = text(clause, "title");
            for change in near {
                let mut changed = value.clone();
                changed["clauses"][at]["title"] = json!(change(title));
                fails(&changed, &table, id, "title");
            }
            let changed = with_cell(&table, id, "title", |title| format!("{title}."));
            fails(&value, &changed, id, "title");
        }
    }
}

#[test]
#[trace("FR-033-AC-7")]
fn fr_033_ac_7_a_number_off_by_one_names_the_clause() {
    for Set { value, table, .. } in sets() {
        for clause in list(&value["clauses"]) {
            let id = text(clause, "id");
            let changed = with_cell(&table, id, "article", |article| {
                let end = article.rfind(|c: char| c.is_ascii_alphanumeric()).unwrap();
                let next = char::from(article.as_bytes()[end] + 1);
                format!("{}{next}{}", &article[..end], &article[end + 1..])
            });
            fails(&value, &changed, id, "number");
        }
    }
}

#[test]
#[trace("FR-033-AC-7")]
fn fr_033_ac_7_a_changed_deadline_or_date_names_the_clause() {
    let dora = set("eu-dora");
    for (id, key, value) in [
        ("art-19(4)(a)", "hours", json!(5)),
        ("art-19(4)(a)", "awareHours", json!(23)),
        ("art-19(4)(b)", "hours", json!(73)),
        ("art-19(4)(b)", "occurrence", json!("latest")),
        ("art-19(4)(c)", "months", json!(2)),
    ] {
        let mut changed = dora.value.clone();
        changed["clauses"][at(&dora.value, id)]["reportingObligations"][0]["deadline"][key] = value;
        fails(&changed, &dora.table, id, "deadline");
    }
    let mut changed = dora.value.clone();
    let initial = at(&dora.value, "art-19(4)(a)");
    let words = text(&changed["clauses"][initial], "text").replace("24 hours", "25 hours");
    changed["clauses"][initial]["text"] = json!(words);
    fails(&changed, &dora.table, "art-19(4)(a)", "times");

    let act = set("eu-ai-act-2024-1689-2026");
    for (id, period, shorter) in [
        ("art-26", "six months", "five months"),
        ("art-47", "ten years", "nine years"),
    ] {
        let mut changed = act.value.clone();
        let clause = &mut changed["clauses"][at(&act.value, id)];
        clause["text"] = json!(text(clause, "text").replace(period, shorter));
        fails(&changed, &act.table, id, "times");
    }
    for date in ["2027-12-01", "2027-12-03", "2026-12-02"] {
        let mut changed = act.value.clone();
        changed["source"]["applicationDates"][0]["date"] = json!(date);
        fails(&changed, &act.table, "art-9", "applies");
    }
    let changed = with_cell(&act.table, "art-9", "applies", |dates| {
        dates.replacen("2027-12-02", "2027-12-03", 1)
    });
    fails(&act.value, &changed, "art-9", "applies");

    // A date or a version of the source record.
    for Set { value, table, .. } in sets() {
        let mut changed = value.clone();
        changed["version"] = json!(format!("{}1", text(&value, "version")));
        let found = differences(&changed, &table);
        assert!(
            found
                .iter()
                .any(|line| line.starts_with("header set-version"))
        );
    }
}

#[test]
#[trace("FR-033-AC-7")]
fn fr_033_ac_7_a_changed_date_of_an_exception_names_the_exception() {
    let changed_text = |stem: &str, source: &str, from: &str, to: &str| {
        let Set { value, table, .. } = set(stem);
        let mut changed = value.clone();
        let exception = changed["source"]["applicationExceptions"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|exception| exception["source"] == source)
            .expect("an exception");
        let words = text(exception, "text");
        assert!(words.contains(from), "{source} does not state {from}");
        exception["text"] = json!(words.replacen(from, to, 1));
        fails(&changed, &table, source, "exceptions");
    };
    for stem in ["eu-ai-act-2024-1689-2026", "eu-ai-act-2024-1689-annex-iv"] {
        for (source, from, to) in [
            ("Article 111(1)", "2 August 2027", "3 August 2027"),
            ("Article 111(1)", "31 December 2030", "30 December 2030"),
            ("Article 111(2)", "2 August 2030", "2 August 2031"),
        ] {
            changed_text(stem, source, from, to);
        }
    }
    for (source, from, to) in [
        ("Article 120(2)", "20 March 2023", "21 March 2023"),
        ("Article 120(3b)", "26 May 2021", "27 May 2021"),
        // The first of two equal dates, changed to another date of the text.
        ("Article 120(3c)", "26 May 2024", "26 September 2024"),
        ("Article 120(3f)", "26 September 2024", "26 October 2024"),
    ] {
        changed_text("eu-mdr-2017-745-2026", source, from, to);
    }
}
