---
id: FR-032
title: "UNECE vehicle cybersecurity and software-update clause sets and submission profile"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-006"
    type: "depends_on"
---

# FR-032: UNECE vehicle cybersecurity and software-update clause sets and submission profile

## Description

The module SHALL declare original summaries for the duties of a vehicle manufacturer in section 7 of UN Regulation No. 155, with the Official Journal text dated 10 January 2025, and in section 7 of UN Regulation No. 156 as amended by its 01 series, with the duty of each Regulation to keep the approval documentation. Each point of R155 7.2.2.2 and 7.3.7 is a clause of its own, so that a package shows which part has no evidence. Each set SHALL name in `scope` every other numbered paragraph with the reason why it is left out, and say so when an omitted paragraph binds the manufacturer. It links to the Official Journal or UNECE source text and the UN depositary notification confirming the R156 01 series entered into force on 4 June 2026. Clause summaries use original expression and do not reproduce source text.

The source profile SHALL record the manufacturer's or approval authority's declarations that each Regulation is in scope. It does not infer vehicle category, approval status or applicability. It also records whether the vehicle type provides environments for aftermarket software, whether it has an RXSWIN and whether it takes over-the-air updates; clauses that the Regulation limits to those cases apply only then. A missing declaration leaves the affected clauses unresolved.

The `unece-vehicle-cybersecurity-updates` submission profile SHALL map R155 vehicle risk and mitigation evidence to threat-model, security-controls, vulnerability/anomaly and verification documents. The R155 7.3.3–7.3.4 summaries include the Annex 5 Part A threat baseline and require an implemented mitigation that addresses each risk when relevant Part B or C measures are not relevant or insufficient. Separately, for M, N and O approvals first issued before 1 July 2024, L approvals first issued before 1 July 2029, and each extension, a technically infeasible Annex 5 Part B or C measure requires another implemented mitigation that addresses the risk and submission of the feasibility assessment to the approval authority. The R155 7.4.1 evidence identifies the minimum annual report cadence and the more-frequently-when-relevant condition. CSMS governance and actual monitoring reports remain manufacturer-supplied. R156 evidence separately maps 01-series RXSWIN assignment, update records including confirmation of safe and secure update execution, the restriction for already registered 01-series vehicles, and RXSWIN identity, readability and protection. DOS-REL accepts the Engineering Assurance `--release-verify` result; manufacturer-supplied evidence links that repository release identity to the vehicle type, RXSWIN or declared software versions, and update artifacts.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-032-AC-1 | Both R155 and R156 sets are declared in the installed module and use official versioned sources. Inspection/analysis compares each original summary with its cited edition; a test checks the exact source title, edition and URL metadata. The README records that independent source verification is not yet complete. | Test |
| FR-032-AC-2 | Person-declared scope selects applicable rows; absent declarations remain unresolved and an explicit out-of-scope declaration produces non-binding rows. R156 7.1.4 is separately conditional on the vehicle being approved to the 01 series and already registered, R155 7.3.5 on an environment for aftermarket software, R156 7.1.1.4 and 7.1.1.5 on an RXSWIN, and R156 7.1.5 and 7.2.2 on over-the-air updates. | Test |
| FR-032-AC-3 | The staged package contains both clause sets and the source and submission profiles; each set's output definitions match the EU catalog. | Test |
| FR-032-AC-4 | The submission profile selects registered threat-model, security-controls, vulnerability/anomaly, verification and release-record documents, and `incidents` in the sections on the cybersecurity management system and the annual monitoring report, whose clauses ask for cyber-attacks; it names manufacturer-supplied evidence for the R155 cadence, Annex 5 threat/mitigation assessment, R156 update records including safe and secure execution confirmation, and vehicle-specific release identity linkage. | Test |
| FR-032-AC-5 | An in-scope profile generates documents matching committed fixtures, then exports those committed documents with a supplied release-verification result; the DOCX contains an applicability row and every named evidence gap in its diagnostic paragraph. | Test |
| FR-032-AC-6 | Every numbered paragraph of sections 1 to 12 of each Regulation, as `tests/data/clause-source-ids/` lists them, is a clause or a stated omission, once. A removed clause is reported with its paragraph. | Test |
| FR-032-AC-7 | The README lists the clauses of the replaced set versions with the clauses that hold them now, and says which R156 clauses were not compared with the amending document and what their numbers were checked against. | Test |

## Dependencies

Quire evaluates the clause sets and applicability. Dossier generates and exports the submission package. Vehicle classification, approval scope, CSMS governance, update records and conformity decisions remain with the manufacturer and approval authority.
