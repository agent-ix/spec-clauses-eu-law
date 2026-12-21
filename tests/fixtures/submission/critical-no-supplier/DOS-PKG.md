---
id: "DOS-PKG"
title: "Submission package"
version: "1.0"
type: DossierDocument
document_kind: "submission-package"
generated_by: quoin dossier
producer_identity:
  name: quoin
  version: "0.44.0"
---

# EU electricity cybersecurity submission

Entity-prepared submission package for the electricity cybersecurity network code. The package reports applicability and evidence gaps; the entity remains responsible for legal decisions and submission content.

## Sections

| Section | Title | Applicability | Clauses | Documents | Provided by the client |
|---|---|---|---|---|---|
| entity-risk-report | Entity-level risk assessment report | applies | eu/electricity-cybersecurity-2024-1366@2025-09-14 art-26(1)-(6); eu/electricity-cybersecurity-2024-1366@2025-09-14 art-27 | DOS-RISK incomplete (1 gaps); DOS-TM incomplete (1 gaps); DOS-VR incomplete (1 gaps) | selected-control-status: Selected mitigation controls and their current implementation status.; process-risk-estimates: Confidentiality, integrity, and availability risk estimates for the covered high-impact and critical-impact processes. |
| critical-process-provider-report | Critical-impact process service-provider report | does not apply | eu/electricity-cybersecurity-2024-1366@2025-09-14 art-27(3) | none | critical-process-service-providers: Critical ICT service providers serving critical-impact processes where the entity or process relationship makes this reporting applicable. |
| common-framework | Common cybersecurity framework | applies | eu/electricity-cybersecurity-2024-1366@2025-09-14 art-28(2)-(4); eu/electricity-cybersecurity-2024-1366@2025-09-14 art-32 | DOS-RISK incomplete (1 gaps); DOS-VR incomplete (1 gaps) | approved-control-mapping: Applicable minimum and advanced controls and the entity's control-to-standard mapping matrix.; asset-inventory: The high-impact and critical-impact asset inventory maintained separately from the risk assessment report. |
| supplier-perimeter-controls | Supplier perimeter cybersecurity controls | does not apply | eu/electricity-cybersecurity-2024-1366@2025-09-14 art-33(2)(a),(b),(d)-(f) | DOS-TM incomplete (1 gaps); DOS-VR incomplete (1 gaps) | supplier-assessments: Entity-owned supplier competence, risk, access, lifecycle, and assurance assessments.; supplier-security-evidence: Supplier evidence supporting the entity's review of cybersecurity specifications and procurement verification.; security-controls: Entity and supplier security-control evidence for the relevant perimeter.; component-inventory-sbom: Supplier component inventory or software bill of materials supporting supply-chain assessment.; vulnerability-evidence: Supplier vulnerability disclosure, remediation, and status evidence. |
| critical-impact-procurement | Procurement for critical-impact assets | does not apply | eu/electricity-cybersecurity-2024-1366@2025-09-14 art-33(4) | DOS-VR incomplete (1 gaps) | supplier-security-evidence: Supplier evidence supporting procurement verification for critical-impact assets.; procurement-records: Procurement specifications and verification records for ICT products, services, and processes used as critical-impact assets. |
| supplier-assessment-recommendations | Supplier assessment recommendations | applies | eu/electricity-cybersecurity-2024-1366@2025-09-14 art-35(1),(3) | none | supplier-assessments: Entity-owned supplier competence, quality-system, and audit-information assessment. |

## Clauses not in this package

None: every binding clause of the named clause sets is in a section.

## Gaps

- `section_document_incomplete` common-framework: DOS-RISK carries 1 gap(s)
- `section_document_incomplete` common-framework: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` common-framework: approved-control-mapping is provided by the client and is not checked here
- `client_item_unconfirmed` common-framework: asset-inventory is provided by the client and is not checked here
- `section_document_incomplete` entity-risk-report: DOS-RISK carries 1 gap(s)
- `section_document_incomplete` entity-risk-report: DOS-TM carries 1 gap(s)
- `section_document_incomplete` entity-risk-report: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` entity-risk-report: process-risk-estimates is provided by the client and is not checked here
- `client_item_unconfirmed` entity-risk-report: selected-control-status is provided by the client and is not checked here
- `client_item_unconfirmed` supplier-assessment-recommendations: supplier-assessments is provided by the client and is not checked here
