---
id: FR-029
title: "EU electricity cybersecurity clause set and submission profile"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-006"
    type: "depends_on"
---

# FR-029: EU electricity cybersecurity clause set and submission profile

## Description

The module SHALL declare the selected articles of Commission Delegated Regulation (EU) 2024/1366, consolidated to 14 September 2025, with original summaries and person-supplied applicability. The source profile SHALL distinguish high-impact and critical-impact entities, whether suppliers support the perimeter, whether critical-impact processes exist, whether a provider serves a critical-impact process, and whether a procurement concerns a critical-impact asset, a high-impact perimeter asset, or another asset. The module SHALL NOT infer these classifications or assert compliance.

Article 27(3) SHALL bind for a critical-impact entity with critical-impact processes or a high-impact entity that identifies a provider serving a critical-impact process. Article 33(4) SHALL bind only for procurement for critical-impact assets of a critical-impact entity. This rule SHALL remain distinct from high-impact perimeter procurement. The Article 28 row SHALL NOT name supplier-security-evidence as an expected output.

Article 35 recommendations SHALL apply only when procurement scope is a high-impact perimeter asset or a critical-impact asset of a high- or critical-impact entity. A procurement scope of `other` SHALL NOT create a supplier-assessment package gap.

The module SHALL ship an `eu-electricity-cybersecurity` `submission-profile-v1` with the electricity clause set. Its sections SHALL map the entity risk report, common control framework, and supply-chain/procurement evidence to registered dossier document kinds and name customer-provided report items. The npm package SHALL contain the profile. The profile and package SHALL expose unresolved applicability and missing client evidence as gaps without deciding legal applicability or control adequacy.

The set SHALL define only its used output-catalog subset. Definitions for outputs shared with other EU sets SHALL match the EU pack catalog in `spec.md`. The module SHALL declare new electricity outputs in that catalog. The module SHALL NOT redefine shared outputs.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-029-AC-1 | A critical entity with critical-impact processes binds Article 27(3), and the same entity without them does not; a high-impact entity binds only when it identifies a provider serving a critical-impact process. | Test |
| FR-029-AC-2 | Article 33(4) binds procurement for a critical-impact asset of a critical-impact entity and does not bind high-impact perimeter procurement; Article 35 is unresolved without procurement scope and does not bind for `other`. | Test |
| FR-029-AC-3 | Article 28 outputs omit supplier-security-evidence; Articles 33(2) and 33(4) name it. Article 33(2) binds only when `supplier_supports_perimeter=yes`, and Article 33(4) binds only for a critical-impact entity with `procurement_scope=critical-impact-asset`. | Test |
| FR-029-AC-4 | `submissions/eu-electricity-cybersecurity.yaml` conforms to `submission-profile-v1`, names every selected clause, and selects only registered dossier documents or explicit client-provided items. | Test |
| FR-029-AC-5 | The staged npm package contains the submission profile and electricity clause set. | Test |
| FR-029-AC-6 | Selecting the profile generates a DOS-PKG fixture with applicability and client-evidence gaps; conditional evidence gaps disappear when the corresponding clauses are not binding. | Test |
| FR-029-AC-7 | A committed, incomplete package generated from the electricity profile exports through `quoin dossier export --to docx`; the DOCX contains the package's applicability and gap content, and the export exits 1 to report the incomplete package. | Test |

## Dependencies

The module uses `clause-set-v1` and Quoin's generic `submission-profile-v1`. Quoin owns document generation and export; this module supplies the EU-specific clause identifiers, authored applicability and package layout. The pinned Quire and process-module versions must accept each document kind this profile exports.
