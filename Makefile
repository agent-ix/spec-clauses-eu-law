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

# The Quire CLI that the tests run: a commit of its main branch until the next
# release.
QUIRE_CLI_REV := d290c34ac30664d1e92421d3b9d102319a774011

# The Quoin CLI that the tests run: a commit of its main branch until the next
# release.
QUOIN_REV := 7d91ef32049dae54eb26dfa7d1aeb3bfbe73e082

# The Dossier commit whose output is committed under tests/fixtures/*-export/.
# The export tests compare that output byte for byte, so another build can fail
# them. Regenerate the fixtures when this changes.
DOSSIER_REV := 1c74d175dc77816601ed30cccb7207624c23aaad

.PHONY: help
help:
	@echo "make install        - npm ci: the root project (it has no dependencies)"
	@echo "make modules        - build the pinned Quire and Quoin CLIs and install the modules into tools/"
	@echo "make test           - every test; needs DOSSIER_BIN"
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

.PHONY: test
test:
	@test -n "$(DOSSIER_BIN)" || { echo "make test needs DOSSIER_BIN: a dossier program built from $(DOSSIER_REV)." >&2; echo "Without that private program, run make test-public." >&2; exit 1; }
	$(CARGO) test --locked -- --include-ignored

.PHONY: test-public
test-public:
	$(CARGO) test --locked
	@echo "NOT RUN, because they need the private dossier program (DOSSIER_BIN):"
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
	rm -rf node_modules tools/node_modules tools/quire-cli tools/quoin target
