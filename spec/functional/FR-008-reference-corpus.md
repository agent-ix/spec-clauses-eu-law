---
id: FR-008
title: "Reference corpus"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-004"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-005"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-007"
    type: "depends_on"
---
# FR-008: Reference corpus

## Description

Pack discharge tests SHALL use a minimal synthetic project at `tests/corpus/`. Artifact-local identifiers with fixed archetype grammars SHALL follow those grammars, including `FR-NNN`, `NFR-NNN`, and `TM-NNN` identifiers. Free-form artifact-local identifiers SHALL use the synthetic namespace marker `example-invalid-` and remain unique within the corpus. URI-valued identifiers and references SHALL use the exact authority `example.invalid`. Test facts SHALL use a temporary evidence store. The corpus SHALL contain no secret material.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-008-AC-1 | Corpus validates; fixed-grammar artifact-local identifiers follow their Quire archetype schema; free-form artifact-local identifiers use the `example-invalid-` prefix and are unique within the corpus; every URI-valued identifier or reference uses the exact authority `example.invalid`. | Test |
| FR-008-AC-2 | Discharge tests write facts to a temporary store and remove it after execution. | Test |
| FR-008-AC-3 | The matrix runs need `quire` with clause-set validation, `quoin` to install the module, and the package consumer named by `PACKAGE_CONSUMER` with `evidence record-discharge` and `discharge --rmm`. `make test-discharge` fails, naming the variable, when `PACKAGE_CONSUMER` is unset; a missing executable or capability fails the run and no criterion is reported as passed. | Test |
| FR-008-AC-4 | No secret material is committed under `tests/corpus/`. | Inspection |
| FR-008-AC-5 | For each clause set of the manifest, the package consumer's discharge over a copy of the corpus gives a requirements mapping matrix with one covered, one uncovered and one not applicable clause and no other; where the conditions of a set cannot give all three in one context, the matrix has the two that they can. A clause is covered by a record for each of its expected outputs, named in `evidenceFor`, or by a delegated disposition. A clause covered by customer documents reads `attested`, never `compliant`, and one covered by a delegated disposition reads `tailored`. A record for one of several outputs leaves the clause `undischarged`. | Test |
| FR-008-AC-6 | In the package consumer's matrix, a run that the current Quoin records covers the output that accepts a run: MDCG 2019-16 `3.7` reads `compliant`, and Annex 11 `4.6`, with a customer document for its other output, reads `attested`. | Test |

## Dependencies

The pack owns its synthetic corpus and cleanup checks. Quire supplies module and clause validation, Quoin installs the module and records test runs, and the package consumer supplies record-discharge and the requirements mapping matrix. A missing tool is an explicit failure of the matrix runs, never a skipped pass. Discharge facts are stored only in a temporary store and cleaned up on success or failure.
