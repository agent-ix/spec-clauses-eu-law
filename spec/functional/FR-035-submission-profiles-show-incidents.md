---
id: FR-035
title: "Submission profiles show the recorded incidents"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-005"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-006"
    type: "depends_on"
---

# FR-035: Submission profiles show the recorded incidents

## Description

A repository can hold incident records with their notices. The reader of a
package on incident handling or reporting asks for them. A section that only
asks the manufacturer or the entity for evidence hides an incident that is on
record.

## Behavior

- In every shipped submission profile, a section SHALL select the document kind
  `incidents` once when its title names an incident, or when it cites a clause
  whose title or text names an incident. That document lists every incident in
  the scope, or says that there is none.
- Selecting `incidents` SHALL NOT remove or narrow a client item of such a
  section. The document does not show the receipt of an authority, and it does
  not decide whether an incident is serious or whether a report is sufficient.
  A client item of the section MAY be removed or narrowed only for the part that
  another selected document writes ([FR-036](./FR-036-mdr-profile-names-the-security-risk-assessment.md)).
- A section is excepted only for a clause in this table:

| Profile | Section | Clause | Reason |
|---------|---------|--------|--------|
| `eu-gdpr-records-and-dpia` | `security-of-processing` | `art-32(1)(c)` | The clause asks for an ability to restore data, not for a record of incidents. |
| `eu-mdr-annex-ii-iii` | `ii-2-information-supplied` | `4.3` | The clause is about the information given to healthcare providers. |
| `eu-mdr-annex-ii-iii` | `ii-2-information-supplied` | `4.1` | The clause is about the justification and verification of security measures in the technical documentation; the sections on post-market surveillance show the incidents. |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-035-AC-1 | Every section of every shipped submission profile that the rule covers, apart from the listed exceptions, selects `incidents` once, and every listed exception still applies to a cited clause. | Test |

## Dependencies

The generator of the `incidents` document owns its content.
