---
id: FR-039
title: "Clauses name the kind of evidence and the facts that they need"
type: FR
relationships:
  - target: "ix://agent-ix/quire-rs/FR-106"
    type: references
  - target: "ix://agent-ix/spec-artifacts-process/FR-029"
    type: references
---
# FR-039: Clauses name the kind of evidence and the facts that they need

## Description

Some outputs are documents that the customer keeps, such as a written procedure. Any
module can declare a record for one, and this pack does not know which modules are
installed. A clause that such a record can answer SHALL therefore name with `needs` the
kind of evidence and the facts that the record must show, and no record type.

## Behavior

- Exactly these clauses SHALL name `needs`, with the kinds and facts of
  spec-artifacts-process [FR-029](ix://agent-ix/spec-artifacts-process/FR-029):

| Clause set | Output | Kind | Facts | Clauses |
|---|---|---|---|---|
| `ai-act-2024-1689` | `written-procedure` | `approved-procedure` | `original`, `approval`, `in_effect` | `art-13`, `art-16`, `art-17`, `art-26` |
| `ai-act-2024-1689-annex-iv` | `written-procedure` | `approved-procedure` | `original`, `approval`, `in_effect` | `IV-1(h)` |
| `electricity-cybersecurity-2024-1366` | `written-procedure` | `approved-procedure` | `original`, `approval`, `in_effect` | `art-26(1)`, `art-26(2)`, `art-26(3)`, `art-32(1)`, `art-32(2)`, `art-38(1)`, `art-38(3)`, `art-38(4)`, `art-38(6)`, `art-38(7)`, `art-38(9)` |
| `electricity-cybersecurity-2024-1366` | `supplier-assessment` | `supplier-assessment` | `supplier`, `scope`, `method`, `decision` | `art-33(2)`, `art-33(4)` |
| `eu-gmp-annex-11` | `written-procedure` | `approved-procedure` | `original`, `approval`, `in_effect` | `1`, `6`, `7.1`, `9`, `10`, `12.1`, `13`, `14(a)` |
| `eu-gmp-annex-11` | `supplier-assessment` | `supplier-assessment` | `supplier`, `scope`, `method`, `decision` | `3.3` |
| `gdpr-2016-679` | `written-procedure` | `approved-procedure` | `original`, `approval`, `in_effect` | `art-30(4)`, `art-32(4)` |
| `gdpr-2016-679` | `training-record` | `completed-training` | `person`, `subject`, `completed`, `date` | `art-32(4)` |
| `mdcg-2019-16` | `written-procedure` | `approved-procedure` | `original`, `approval`, `in_effect` | `5.1` |
| `gdpr-2016-679` | `dpia` | `impact-assessment` | `processing`, `risks` | `art-35(1)`, `art-35(7)(c)` |
| `gdpr-2016-679` | `dpia` | `impact-assessment` | `officer_advice` | `art-35(2)` |
| `gdpr-2016-679` | `dpia` | `impact-assessment` | `processing` | `art-35(7)(a)` |
| `gdpr-2016-679` | `dpia` | `impact-assessment` | `risks`, `measures` | `art-35(7)(d)` |
| `gdpr-2016-679` | `backup-restore-record` | `recovery-drill` | `timed_restore` | `art-32(1)(c)` |
| `eu-gmp-annex-11` | `backup-restore-record` | `recovery-drill` | `backup_check`, `timed_restore` | `7.2` |
| `eu-gmp-annex-11` | `business-continuity-plan` | `recovery-drill` | `plan`, `timed_restore` | `16` |
| `vehicle-cybersecurity-r155` | `written-procedure` | `approved-procedure` | `original`, `approval`, `in_effect` | `7.2.2.2(b)`, `7.2.2.2(c)`, `7.2.2.2(d)`, `7.2.2.2(e)`, `7.2.2.2(f)` |
| `vehicle-cybersecurity-r155` | `supplier-assessment` | `supplier-assessment` | `supplier`, `scope`, `method`, `decision` | `7.3.2` |
| `vehicle-software-updates-r156` | `written-procedure` | `approved-procedure` | `original`, `approval`, `in_effect` | `7.1.1.2`, `7.1.1.5`, `7.1.1.8`, `7.1.3.3`, `7.1.5.1` |

- `written-procedure`: A written procedure answers the clause when its record gives the place of the original, the approval and the date from which it applies. A person reads whether the approval is one, and whether the procedure covers the clause.
- `supplier-assessment`: An assessment answers the clause when it says which supplier, what for, how and with which decision.
- `training-record`: A training counts when it says who finished what and when. A failed training does not show `completed`.
- `dpia`: Each clause asks for one part of the assessment, so it needs the facts of that part only.
- `recovery-drill`: the kind is declared by spec-objects-operational
  [FR-012](ix://agent-ix/spec-objects-operational/FR-012). Each such clause also needs
  `timed_restore`, so that a failed drill never counts. Whether the drill is signed by a
  trusted key is checked by `quoin recovery-evidence`.
- `art-35(7)(b)`, `art-35(9)` and `art-35(11)` SHALL NOT name a kind for the assessment. No fact shows that processing is proportionate, that people were asked, or that the assessment was reviewed again.
- `needs` SHALL NOT change what the output accepted before. The producers of its catalog entry stay as they are.
- A record that shows the facts is evidence that was supplied. Whether what it says is true and enough stays a person's judgment.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-039-AC-1 | The clauses that name `needs`, and what each names, are those of the table. | Test |
| FR-039-AC-2 | Each output under `needs` is an expected output of its clause. | Test |

## Dependencies

- **Upstream**: quire-rs FR-106, which reads `needs`, and spec-artifacts-process FR-029,
  which declares the kinds. An engine without FR-106 ignores `needs`,
  or refuses the clause set when it checks the members of one (quire-rs FR-073-AC-15).
- **Downstream**: `agent-ix/dossier`, which accepts a record by the facts that it shows.
