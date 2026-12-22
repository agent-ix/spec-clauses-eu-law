---
id: FR-031
title: "UNECE vehicle cybersecurity and software-update clause sets and submission profile"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-006"
    type: "depends_on"
---

# FR-031: UNECE vehicle cybersecurity and software-update clause sets and submission profile

## Description

The module SHALL declare original summaries for selected vehicle cybersecurity duties in UN Regulation No. 155, with the Official Journal text dated 10 January 2025, and selected software-update duties in UN Regulation No. 156 as amended by its 01 series. It links to the Official Journal or UNECE source text and the UN depositary notification confirming the R156 01 series entered into force on 4 June 2026. Clause summaries use original expression and do not reproduce source text.

The source profile SHALL record the manufacturer's or approval authority's declarations that each Regulation is in scope. It does not infer vehicle category, approval status or applicability. A missing declaration leaves the affected clauses unresolved.

The `unece-vehicle-cybersecurity-updates` submission profile SHALL map R155 vehicle risk and mitigation evidence to threat-model, security-controls, vulnerability/anomaly and verification documents. CSMS governance, supplier processes, monitoring and authority-report items remain customer-supplied. R156 evidence maps to release records and verified signed releases, with a manufacturer-owned update change report that includes affected software identifiers, update results and safety/approval impact. The package exposes applicability and missing evidence without deciding approval, conformity or evidence adequacy.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-031-AC-1 | Both R155 and R156 sets are declared in the installed module, use official versioned sources, and contain only original summaries of selected clauses. | Test |
| FR-031-AC-2 | Person-declared scope selects applicable rows; absent declarations remain unresolved and an explicit out-of-scope declaration produces non-binding rows. | Test |
| FR-031-AC-3 | The staged package contains both clause sets and the source and submission profiles; each set's output definitions match the EU catalog. | Test |
| FR-031-AC-4 | The submission profile selects registered threat-model, security-controls, vulnerability/anomaly, verification and release-record documents; it names customer-owned CSMS, signed-release and update-change report items. | Test |
| FR-031-AC-5 | An in-scope incomplete profile generates and exports a dossier package containing applicability and named evidence gaps; DOCX export writes the document and exits 1 for the incomplete package. | Test |

## Dependencies

Quire evaluates the clause sets and applicability. Quoin generates and exports the dossier. Vehicle classification, approval scope, CSMS governance, update records and conformity decisions remain with the manufacturer and approval authority.
