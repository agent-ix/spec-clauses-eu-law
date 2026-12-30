# =============================================================================
# spec-clauses-eu-law
# =============================================================================
# The module is data: clause-set JSON under spec_clauses_eu_law/clauses/
# listed by spec_clauses_eu_law/manifest.yaml. The tests are Rust:
# `cargo test` runs the pinned Quire and Quoin CLIs over the clause sets, the
# specification and the synthetic corpus. Node is used only to install the
# pinned modules from npm and to stage the npm package. Cargo builds the
# pinned Quire and Quoin CLIs from source. The tests of generated submissions
# also need a Dossier build, named by DOSSIER_BIN. Dossier is private, so
# `make test-public` runs the rest and names the tests it leaves out.
# =============================================================================

CARGO ?= cargo
QUIRE ?= tools/quire-cli/bin/quire
QUOIN_ROOT := tools/quoin

# The Quire CLI that the tests run: the v0.62.1 release.
QUIRE_CLI_REV := 708f99d39a44e4b5cfc51d03ba7a5df7c243addd

# The Quoin CLI that the tests run: the v0.54.1 release.
QUOIN_REV := d15b217189a97956ee034cec04f0476d535cc9c7

# The spec-artifacts-process revision used in the guide and the tests: v0.46.0,
# the first release that declares the evidence kinds that clauses name.
PROCESS_MODULE_REV := 14625b5ef02e74c12af17a6f28e6c718feaae700

# The Dossier commit whose output is committed under tests/fixtures/*-export/.
# The export tests compare that output byte for byte, so another build can fail
# them. Regenerate the fixtures when this changes.
DOSSIER_REV := 47de0ce89465c9d37568292187b6318c0e715ff3
DOSSIER_GUIDE_VERSION := 0.5.0

.PHONY: help
help:
	@echo "make install        - npm ci: the root project (it has no dependencies)"
	@echo "make modules        - build the pinned Quire and Quoin CLIs and install the modules into tools/"
	@echo "make test           - every test; needs DOSSIER_BIN and DOSSIER_GUIDE_BIN"
	@echo "make test-readme    - run the published-tool guide; needs DOSSIER_GUIDE_BIN"
	@echo "make test-public    - the tests that need no private program; names the ones not run"
	@echo "make publish-check  - quire publish-check: refuse restricted clause text"
	@echo "make lint           - cargo fmt --check and clippy"
	@echo "make format         - cargo fmt"
	@echo "make ci             - everything CI runs (test-public, not test)"
	@echo "make pack           - npm pack --dry-run"
	@echo "make clean          - remove installed tools and build output"

.PHONY: install
install:
	npm ci --no-audit --no-fund

.PHONY: modules
modules:
	npm ci --prefix tools --no-audit --no-fund
	$(CARGO) install --locked --git https://github.com/agent-ix/quire-cli --rev $(QUIRE_CLI_REV) --root tools/quire-cli quire-cli
	$(CARGO) install --locked --git https://github.com/agent-ix/quoin --rev $(QUOIN_REV) --root $(QUOIN_ROOT) quoin-cli
	$(QUOIN_ROOT)/bin/quoin module install --no-project-config --config-root tools/process-module github:agent-ix/spec-artifacts-process//spec_artifacts_process@$(PROCESS_MODULE_REV)

.PHONY: test
test:
	@test -n "$(DOSSIER_BIN)" || { echo "make test needs DOSSIER_BIN: a dossier program built from $(DOSSIER_REV)." >&2; echo "Without that private program, run make test-public." >&2; exit 1; }
	@test -n "$(DOSSIER_GUIDE_BIN)" || { echo "make test needs DOSSIER_GUIDE_BIN: Dossier $(DOSSIER_GUIDE_VERSION)." >&2; exit 2; }
	DOSSIER_BIN="$(DOSSIER_BIN)" DOSSIER_GUIDE_BIN="$(DOSSIER_GUIDE_BIN)" $(CARGO) test --locked -- --include-ignored

.PHONY: test-readme
test-readme:
	@test -n "$(DOSSIER_GUIDE_BIN)" || { echo "make test-readme needs DOSSIER_GUIDE_BIN: Dossier $(DOSSIER_GUIDE_VERSION)." >&2; exit 2; }
	DOSSIER_GUIDE_BIN="$(DOSSIER_GUIDE_BIN)" $(CARGO) test --locked --test readme_commands -- --include-ignored

.PHONY: test-public
test-public:
	$(CARGO) test --locked
	@echo "NOT RUN, because they need private Dossier programs (DOSSIER_BIN or DOSSIER_GUIDE_BIN):"
	@$(CARGO) test --locked -q -- --list --ignored | grep ': test$$'

.PHONY: publish-check
publish-check:
	$(QUIRE) publish-check --module spec_clauses_eu_law

.PHONY: lint
lint:
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --all-targets -- -D warnings

.PHONY: format
format:
	$(CARGO) fmt --all

.PHONY: ci
ci: install modules lint test-public publish-check

.PHONY: pack
pack:
	npm pack --dry-run

.PHONY: clean
clean:
	rm -rf node_modules tools/node_modules tools/process-module tools/quire-cli tools/quoin target
