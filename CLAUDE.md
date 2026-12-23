# spec-clauses-eu-law

## Commands

```bash
make modules        # npm ci in tools/: the pinned Quire CLI and modules
make test           # cargo test: Quire evaluates the clause sets, refuses each
                    # invalid case, runs publish-check, validates spec/ and tests/corpus/
make test-discharge # matrix runs; PACKAGE_CONSUMER names the package consumer
make publish-check  # quire publish-check on the module
make lint           # cargo fmt --check, clippy
make format         # cargo fmt
```

The clause sets are JSON under `spec_clauses_eu_law/clauses/`, listed by
`spec_clauses_eu_law/manifest.yaml`. Tests are Rust (`tests/*.rs`) over
`tests/fixtures/`. There is no Python in this repository. The release
workflow's publication gate is described in `CONTENT_RIGHTS.md`.

Public EU legislation and Commission guidance may be named and cited. Clause
summaries must use original wording. Never name, number, quote or paraphrase a
harmonised or other paywalled standard.
