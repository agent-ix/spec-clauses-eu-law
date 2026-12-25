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
# release, built with the engine commit that reads `needs` on a clause
# (quire-rs FR-106), which no Quire CLI commit pins yet.
QUIRE_CLI_REV := 95af40576a3233f95c4f56dfe9889ecb8ca9c1ff
QUIRE_RS_REV := dab1c83347a76fd9d09c95ad637f8cde9949d5da
QUIRE_PATCH := patch."https://github.com/agent-ix/quire-rs".quire-rs

# The Quoin CLI that the tests run: a commit of its main branch until the next
# release.
QUOIN_REV := b6394de9353d62367ee355369d345e9452ebd8a9

# The spec-artifacts-process commit that the README test installs, in place of
# the README's install from the default branch: no release accepts the producer
# name that Dossier writes.
PROCESS_MODULE_REV := e44319eed04bd4c29072b78a498c4e08fa09c603

# The Dossier commit whose output is committed under tests/fixtures/*-export/.
# The export tests compare that output byte for byte, so another build can fail
# them. Regenerate the fixtures when this changes.
DOSSIER_REV := 6819a1d461d99e5ae43a1393e09f8781088107fc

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
	$(CARGO) install --git https://github.com/agent-ix/quire-cli --rev $(QUIRE_CLI_REV) --root tools/quire-cli \
		--config '$(QUIRE_PATCH).git="ssh://git@github.com/agent-ix/quire-rs.git"' \
		--config '$(QUIRE_PATCH).rev="$(QUIRE_RS_REV)"' quire-cli
	$(CARGO) install --locked --git https://github.com/agent-ix/quoin --rev $(QUOIN_REV) --root $(QUOIN_ROOT) quoin-cli
	$(QUOIN_ROOT)/bin/quoin module install --no-project-config --config-root tools/process-module github:agent-ix/spec-artifacts-process//spec_artifacts_process@$(PROCESS_MODULE_REV)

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
	rm -rf node_modules tools/node_modules tools/process-module tools/quire-cli tools/quoin target
