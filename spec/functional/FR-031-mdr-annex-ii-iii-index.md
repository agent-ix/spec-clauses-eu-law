---
id: FR-031
title: "EU MDR Annex II and III technical documentation index"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-003"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-005"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-006"
    type: "depends_on"
---

# FR-031: EU MDR Annex II and III technical documentation index

## Description

The `eu-mdr-annex-ii-iii` submission profile SHALL organize selected EU MDR
clauses and MDCG 2019-16 cybersecurity guidance into the Annex II technical
documentation and Annex III post-market surveillance sections. It SHALL map
available dossier documents to the expected outputs of each clause, and name
manufacturer-supplied evidence where the module has no document producer.
The profile SHALL preserve the mobile-platform applicability condition and
identify class-dependent post-market report content. The sections on the
post-market surveillance plan and report SHALL select `incidents`, because
the MDCG 2019-16 clauses placed there name incidents. It reports applicability
and evidence gaps; it does not determine conformity.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-031-AC-1 | The profile lists the Annex II and III sections in order and maps every selected MDR and MDCG clause to its applicable section. | Test |
| FR-031-AC-2 | Each selected clause's expected output is represented by a dossier document in the section or by an explicit manufacturer-supplied item. The MDR mobile-platform clause retains its `mobile_platform=yes` condition. | Test |
| FR-031-AC-3 | Device identity and variants, labelling and user instructions, clinical evaluation, manufacturing information, post-market plans and procedures, and class-dependent post-market reports are named as manufacturer-supplied items. | Test |
| FR-031-AC-5 | The sections `iii-1-1-post-market-plan` and `iii-1-2-post-market-report` select `incidents`. | Test |
| FR-031-AC-4 | An example repository exports the Annex II and III index with section applicability, named evidence gaps, no unresolved clause references or missing output mappings, and undecided mobile applicability when mobile context is absent. | Test |

## Dependencies

- **Upstream**: [FR-003](./FR-003-mdr-software-clause-set.md) and [FR-005](./FR-005-mdcg-companion.md) define clause output bindings and selected clause-set contracts; [FR-006](./FR-006-pack-wide-output-catalog.md) defines the shared expected-output catalog.
- **Downstream**: Dossier's submission export consumes this profile through the `eu-mdr-annex-ii-iii` name.
