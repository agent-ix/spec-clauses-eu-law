//! The helpers of clause-pack tests, bound to this repository. They come from
//! `agent-ix-clause-pack-test-support` (spec-objects-security FR-083).
//! `QUIRE`, `QUOIN` and `MODULES_DIR` override what `make modules` installs
//! under `tools/`.

#![allow(dead_code)]

pub mod times;

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

agent_ix_clause_pack_test_support::bind_pack!(
    agent_ix_clause_pack_test_support::Pack::new(env!("CARGO_MANIFEST_DIR"))
        .with_tool_paths("tools/quire-cli/bin/quire", "tools/quoin/bin/quoin")
);

/// The program that generates and exports submission documents. It is built
/// from a private repository, so `make modules` does not install it.
pub fn dossier_bin() -> PathBuf {
    PathBuf::from(env::var_os("DOSSIER_BIN").expect("set DOSSIER_BIN to a dossier program"))
}

/// Commit `paths` of `dir`, making it a git repository first. The author, the
/// dates and the configuration are fixed, so equal files give an equal hash.
pub fn commit(dir: &Path, paths: &[&str]) {
    let git = |args: &[&str]| {
        let outcome = run(Command::new("git")
            .args([
                "-c",
                "user.name=test",
                "-c",
                "user.email=test@example.invalid",
            ])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_DATE", "2026-12-01T00:00:00Z")
            .env("GIT_COMMITTER_DATE", "2026-12-01T00:00:00Z")
            .current_dir(dir));
        assert!(outcome.success, "git {args:?}: {}", outcome.text);
    };
    git(&["init", "-q"]);
    git(&[&["add"], paths].concat());
    git(&["commit", "-q", "--allow-empty", "-m", "records"]);
}

/// Commit everything in `dir`. Generated documents report an unconfirmed client
/// item differently outside a git repository.
pub fn commit_all(dir: &Path) {
    commit(dir, &["."]);
}

/// The `spec-artifacts-process` module that Dossier's documents are exported
/// with: the commit that the Makefile pins as `PROCESS_MODULE_REV`, installed
/// by `make modules`. The npm release refuses the producer name that Dossier
/// writes.
pub fn process_module() -> PathBuf {
    let module = root().join("tools/process-module/filament/modules/spec-artifacts-process");
    assert!(
        module.join("manifest.yaml").is_file(),
        "{}: missing module; run `make modules`",
        module.display()
    );
    module
}

/// `module_args` with the process module that Dossier's documents need.
pub fn dossier_module_args() -> Vec<String> {
    let pinned = process_module().display().to_string();
    module_args()
        .into_iter()
        .map(|arg| {
            if Path::new(&arg).ends_with("spec-artifacts-process") {
                pinned.clone()
            } else {
                arg
            }
        })
        .collect()
}
