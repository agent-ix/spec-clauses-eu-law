//! The commands of the README run as written and print what the page shows
//! (FR-038).
//!
//! The run is ignored in `cargo test`, because it needs the released Dossier.
//! `make test-readme` uses `DOSSIER_GUIDE_BIN` for its binary. `pandoc`,
//! `engineering-assurance`, `git` and `bash` must be on `PATH`. `QUIRE` and
//! `QUOIN` may name a Quire CLI and a Quoin other than the pinned ones.
//!
//! The test fetches nothing. It installs the pack from this checkout and the
//! other modules from `tools/`, where `make modules` puts them. The page and
//! `PROCESS_MODULE_REV` pin the same process-module revision. The test installs
//! the local copy in place of fetching it again.

mod support;

use std::env;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

use ix_trace_rs::trace;
use support::{module_named, package, process_module, quire, quoin, root, run, scratch};

/// The modules that the page's commands name, besides this pack and the
/// process module.
/// In install order: a module follows the modules that its schemas import.
const MODULES: [&str; 8] = [
    "spec-artifacts-iso",
    "spec-objects-architecture",
    "spec-objects-business",
    "spec-objects-safety",
    "spec-objects-security",
    "spec-objects-enterprise",
    "spec-objects-governance",
    "spec-objects-operational",
];

/// The heading whose commands start in a repository of their own, as its text
/// says.
const OWN_REPOSITORY: &str = "### Example";

/// The commands run in one shell, in one repository, and what the page says
/// they print.
#[derive(Default)]
struct Session {
    commands: Vec<String>,
    printed: Vec<String>,
}

fn readme() -> String {
    fs::read_to_string(root().join("README.md")).expect("README")
}

fn make_pin(name: &str) -> String {
    let makefile = fs::read_to_string(root().join("Makefile")).expect("Makefile");
    let prefix = format!("{name} := ");
    makefile
        .lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .unwrap_or_else(|| panic!("the Makefile must define {name}"))
        .to_owned()
}

/// The section `Use it`, up to the next section of its level.
fn use_it(readme: &str) -> &str {
    readme
        .split("\n## Use it\n")
        .nth(1)
        .and_then(|rest| rest.split("\n## ").next())
        .expect("README section Use it")
}

/// The `sh` blocks of the section in the order of the page, each `text` block
/// with the session whose commands precede it.
fn sessions(section: &str) -> Vec<Session> {
    let mut sessions = vec![Session::default()];
    let mut lines = section.lines();
    while let Some(line) = lines.next() {
        if line == OWN_REPOSITORY {
            sessions.push(Session::default());
        }
        let Some(language) = line.strip_prefix("```") else {
            continue;
        };
        let block: String = lines
            .by_ref()
            .take_while(|line| *line != "```")
            .map(|line| format!("{line}\n"))
            .collect();
        let session = sessions.last_mut().expect("a session");
        match language {
            "sh" => session.commands.push(block),
            "text" => session.printed.push(block),
            other => panic!("a `{other}` block in Use it: no test runs it"),
        }
    }
    sessions
}

/// The commands of a session that this system can run. Quire exports to DOCX on
/// Linux only.
fn runnable(commands: &[String]) -> Vec<String> {
    let (kept, left_out): (Vec<String>, Vec<String>) = commands
        .iter()
        .cloned()
        .partition(|block| cfg!(target_os = "linux") || !block.contains("dossier export "));
    for block in left_out {
        println!("NOT RUN, because dossier export needs Linux:\n{block}");
    }
    kept
}

/// The lines of `expected` that are not in `output` in this order.
fn missing<'a>(expected: &'a str, output: &str) -> Vec<&'a str> {
    let mut rest = output.lines();
    expected
        .lines()
        .filter(|line| !line.is_empty())
        .filter(|line| !rest.any(|printed| printed == *line))
        .collect()
}

/// Run one session in a new git repository with an empty home, and return what
/// it prints.
fn shell(name: &str, commands: &[String], dossier: &Path) -> String {
    let dir = scratch(name);
    let (bin, home, repo) = (dir.join("bin"), dir.join("home"), dir.join("repo"));
    for path in [&bin, &home, &repo] {
        fs::create_dir_all(path).expect("directory");
    }
    for (program, path) in [
        ("dossier", dossier.to_path_buf()),
        ("quire", quire()),
        ("quoin", quoin()),
    ] {
        let path = fs::canonicalize(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        symlink(path, bin.join(program)).expect("link");
    }
    let path = env::join_paths(
        std::iter::once(bin.clone()).chain(env::split_paths(&env::var_os("PATH").expect("PATH"))),
    )
    .expect("PATH");

    let mut modules = vec![package(), process_module()];
    modules.extend(MODULES.map(module_named));
    for module in &modules {
        let installed = run(Command::new(quoin())
            .args(["module", "install", &format!("path:{}", module.display())])
            .env("IX_HOME", home.join(".ix")));
        assert!(installed.success, "{}", installed.text);
    }

    let script = format!("exec 2>&1\n{}", commands.join("\n"));
    let mut shell = Command::new("bash");
    shell
        .args(["-e", "-c", &script])
        .current_dir(&repo)
        .env("PATH", &path)
        .env("HOME", &home)
        .env_remove("IX_HOME")
        .env_remove("IX_CONFIG_ROOT")
        .env_remove("QUOIN_MODULE_PATHS")
        .env_remove("IX_FILAMENT_MODULES_PATH")
        .env_remove("IX_SCHEMA_PATH");
    for (name, value) in [
        ("GIT_AUTHOR_NAME", "test"),
        ("GIT_AUTHOR_EMAIL", "test@example.invalid"),
        ("GIT_COMMITTER_NAME", "test"),
        ("GIT_COMMITTER_EMAIL", "test@example.invalid"),
    ] {
        shell.env(name, value);
    }
    let outcome = run(Command::new("git").args(["init", "-q"]).current_dir(&repo));
    assert!(outcome.success, "{}", outcome.text);
    let outcome = run(&mut shell);
    assert!(outcome.success, "{script}\n{}", outcome.text);
    let _ = fs::remove_dir_all(Path::new(&dir));
    outcome.stdout
}

#[test]
#[ignore = "needs the released Dossier in DOSSIER_GUIDE_BIN"]
#[trace("FR-038-AC-1", "FR-038-AC-2")]
fn the_commands_of_use_it_run_and_print_what_the_page_shows() {
    let dossier = PathBuf::from(
        env::var_os("DOSSIER_GUIDE_BIN").expect("set DOSSIER_GUIDE_BIN to the guide release"),
    );
    let version = run(Command::new(&dossier).arg("--version"));
    assert!(version.success, "{}", version.text);
    assert_eq!(version.stdout.trim(), make_pin("DOSSIER_GUIDE_VERSION"));
    let process_install = format!(
        "quoin module install github:agent-ix/spec-artifacts-process//spec_artifacts_process@{}\n",
        make_pin("PROCESS_MODULE_REV")
    );
    let readme = readme();
    let mut sessions = sessions(use_it(&readme));
    let mut replaced = 0;
    for session in &mut sessions {
        let count = session.commands.len();
        session.commands.retain(|block| block != &process_install);
        replaced += count - session.commands.len();
    }
    assert_eq!(replaced, 1, "the block that installs the process module");
    assert!(sessions.len() >= 2, "no {OWN_REPOSITORY} in Use it");
    let mut compared = 0;
    for (index, session) in sessions.iter().enumerate() {
        assert!(!session.commands.is_empty(), "session {index}: no commands");
        let output = shell(
            &format!("readme-{index}"),
            &runnable(&session.commands),
            &dossier,
        );
        for printed in &session.printed {
            assert_eq!(
                missing(printed, &output),
                Vec::<&str>::new(),
                "session {index} printed:\n{output}"
            );
            compared += 1;
        }
    }
    assert!(compared >= 1, "no output block was compared");
}

#[test]
#[trace("FR-038-AC-1")]
fn a_changed_or_reordered_output_line_is_noticed() {
    let output = "a\nb\nc\n";
    assert!(missing("a\n\nc\n", output).is_empty());
    assert_eq!(missing("c\na\n", output), ["a"]);
    assert_eq!(missing("a\nB\n", output), ["B"]);
}

#[test]
#[trace("FR-038-AC-2")]
fn use_it_names_the_dossier_release() {
    let readme = readme();
    let section = use_it(&readme)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let version = make_pin("DOSSIER_GUIDE_VERSION");
    assert!(
        section.contains(&format!("Dossier `{version}`")),
        "the page must name Dossier `{version}`"
    );
}
