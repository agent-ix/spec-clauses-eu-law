---
id: FR-039
title: "Recovery clauses name the parts of a drill that they need"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: traces_to
  - target: "ix://agent-ix/quire-rs/FR-106"
    type: references
---
# FR-039: Recovery clauses name the parts of a drill that they need

## Description

A recovery drill can be evidence for a clause on backup or recovery. Such a
clause SHALL name with `needs` the evidence kind `recovery-drill` and the parts
of the record that it needs, and no record type. The kind is declared by
spec-objects-operational [FR-012](ix://agent-ix/spec-objects-operational/FR-012).

## Behavior

- Exactly these clauses SHALL name the kind, with these facts:

| Clause set | Output | Facts | Clauses |
|---|---|---|---|
| `gdpr-2016-679` | `backup-restore-record` | `timed_restore` | `art-32(1)(c)` |
| `eu-gmp-annex-11` | `backup-restore-record` | `backup_check`, `timed_restore` | `7.2` |
| `eu-gmp-annex-11` | `business-continuity-plan` | `plan`, `timed_restore` | `16` |

- `plan` is the runbook followed, `backup_check` the good copy restored from,
  `timed_restore` the passed restore with its measured time and data loss, and
  `lessons` what the drill found.
- Every clause also needs `timed_restore`, so that a failed drill never counts.
- A record that shows the facts is evidence that was supplied. Whether the drill
  is signed by a trusted key is checked by `quoin recovery-evidence`, and
  whether the clause is met stays a person's judgment.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-039-AC-1 | The clauses that need a `recovery-drill`, and the output and facts of each, are those of the table. | Test |
| FR-039-AC-2 | Each such output is an expected output of its clause, and each such need includes `timed_restore`. | Test |

## Dependencies

- **Upstream**: quire-rs FR-106, which reads `needs`. An engine without it ignores
  `needs`, or refuses the clause set when it checks the members of one.
