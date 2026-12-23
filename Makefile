# =============================================================================
# spec-clauses-eu-law
# =============================================================================
# The module is data: clause-set JSON under spec_clauses_eu_law/clauses/
# listed by spec_clauses_eu_law/manifest.yaml. The tests are Rust:
# `cargo test` runs the pinned Quire and Quoin CLIs over the clause sets, the
# specification and the synthetic corpus. Node is used only to install the
# pinned modules from npm and to stage the npm package. Cargo builds the
# pinned Quire and Quoin CLIs from source. The tests of generated submissions
# also need a Dossier build: they run when DOSSIER_BIN names one.
# =============================================================================

CARGO ?= cargo
QUIRE ?= tools/quire-cli/bin/quire
QUOIN_ROOT := tools/quoin

# The Quire CLI that the tests run: a commit of its main branch until the next
# release.
QUIRE_CLI_REV := d7eb315ecfd19ada14623551002f7b03dad276f2

# The Quoin CLI that the tests run: a commit of its main branch until the next
# release.
QUOIN_REV := 86b1001be188fc8b119edb618d9c0bcf2dddfdf3

.PHONY: help
help:
	@echo "make install        - npm ci: the root project (it has no dependencies)"
	@echo "make modules        - build the pinned Quire and Quoin CLIs and install the modules into tools/"
	@echo "make test           - cargo test; set DOSSIER_BIN to run the generated-submission tests too"
	@echo "make publish-check  - quire publish-check: refuse restricted clause text"
	@echo "make lint           - cargo fmt --check and clippy"
	@echo "make format         - cargo fmt"
	@echo "make ci             - everything CI runs"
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
	$(CARGO) test --locked $(if $(DOSSIER_BIN),-- --include-ignored)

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
ci: install modules lint test publish-check

.PHONY: pack
pack:
	npm pack --dry-run

.PHONY: clean
clean:
	rm -rf node_modules tools/node_modules tools/quire-cli tools/quoin target
