# =============================================================================
# spec-clauses-eu-law
# =============================================================================
# The module is data: clause-set JSON under spec_clauses_eu_law/clauses/
# listed by spec_clauses_eu_law/manifest.yaml. The tests are Rust:
# `cargo test` runs the pinned Quire and Quoin CLIs over the clause sets, the
# specification and the synthetic corpus. Node is used only to install the
# pinned Quoin CLI and modules from npm and to stage the npm package. Cargo
# builds the pinned Quire CLI from source.
# =============================================================================

CARGO ?= cargo
QUIRE ?= tools/quire-cli/bin/quire

# The Quire CLI that the tests run: a commit of its main branch until the next
# release.
QUIRE_CLI_REV := d7eb315ecfd19ada14623551002f7b03dad276f2

.PHONY: help
help:
	@echo "make install        - npm ci: the root project (it has no dependencies)"
	@echo "make modules        - install or build the pinned Quire and Quoin CLIs and modules into tools/"
	@echo "make test           - cargo test: Quire checks clause sets; Quoin evaluates submission profiles"
	@echo "make test-discharge - matrix runs with the package consumer named by PACKAGE_CONSUMER"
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

.PHONY: test
test:
	$(CARGO) test --locked

.PHONY: test-discharge
test-discharge:
	$(if $(PACKAGE_CONSUMER),,$(error PACKAGE_CONSUMER is unset: set it to the package consumer's binary))
	PACKAGE_CONSUMER="$(PACKAGE_CONSUMER)" $(CARGO) test --locked --test discharge -- --include-ignored --skip plat_2549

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
	rm -rf node_modules tools/node_modules tools/quire-cli target
