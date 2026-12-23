---
id: "DOS-PKG"
title: "Submission package"
version: "1.0"
type: DossierDocument
document_kind: "submission-package"
generated_by: quoin dossier
producer_identity:
  name: quoin
  version: "0.45.1"
---

# EU electricity cybersecurity submission

Entity-prepared submission package for the electricity cybersecurity network code. The package reports applicability and evidence gaps; the entity remains responsible for legal decisions and submission content. The clause set is a selection. It does not hold the further duties of an entity on verification (Article 31), handling of cyber-attacks (Article 39), crisis management and continuity (Articles 40 and 41), exercises (Articles 43 to 45) and protection of information (Articles 46 and 47); its scope lists every omitted paragraph with the reason.

## Sections

| Section | Title | Applicability | Clauses | Documents | Provided by the client |
|---|---|---|---|---|---|
| entity-risk-report | Entity-level risk assessment report | applies | eu/electricity-cybersecurity-2024-1366@2026-05-19 art-26(1); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-26(2); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-26(3); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-26(4); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-26(5); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-26(6); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-27 | DOS-RISK incomplete (1 gaps); DOS-TM incomplete (1 gaps); DOS-VR incomplete (1 gaps) | selected-control-status: Selected mitigation controls and their current implementation status.; process-risk-estimates: Confidentiality, integrity, and availability risk estimates for the covered high-impact and critical-impact processes. |
| critical-process-provider-report | Critical-impact process service-provider report | does not apply | eu/electricity-cybersecurity-2024-1366@2026-05-19 art-27(3) | none | critical-process-service-providers: Critical ICT service providers serving critical-impact processes where the entity or process relationship makes this reporting applicable. |
| common-framework | Common cybersecurity framework | applies | eu/electricity-cybersecurity-2024-1366@2026-05-19 art-26(7); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-28(2); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-28(3); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-32(1); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-32(2) | DOS-RISK incomplete (1 gaps); DOS-SEC incomplete (10 gaps); DOS-VR incomplete (1 gaps) | approved-control-mapping: Applicable minimum and advanced controls and the entity's control-to-standard mapping matrix.; asset-inventory: The high-impact and critical-impact asset inventory maintained separately from the risk assessment report. |
| cyber-attack-information-sharing | Reports and sharing of information on cyber-attacks | applies | eu/electricity-cybersecurity-2024-1366@2026-05-19 art-38(1); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-38(3); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-38(4); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-38(6); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-38(7); eu/electricity-cybersecurity-2024-1366@2026-05-19 art-38(9) | none | security-monitoring-capabilities: Log coverage, monitoring and analysis for the assets in the perimeters, with the managed security service providers used and how the entity supervises them.; single-point-of-contact: The single point of contact at entity level for information sharing.; cyber-attack-reporting-procedure: Procedure to classify a cyber-attack and to report it to the CSIRTs and the competent authority at most four hours after the entity knows that it is reportable.; cyber-attack-reports: For each reported cyber-attack and cyber threat, the classification, the time when it was known to be reportable, the time of submission, the recipients and the marking. |
| supplier-perimeter-controls | Supplier perimeter cybersecurity controls | does not apply | eu/electricity-cybersecurity-2024-1366@2026-05-19 art-33(2) | DOS-RMM incomplete (18 gaps); DOS-SEC incomplete (10 gaps); DOS-TM incomplete (1 gaps); DOS-VR incomplete (1 gaps) | supplier-assessments: Entity-owned supplier competence, risk, access, lifecycle, and assurance assessments.; supplier-security-evidence: Supplier evidence supporting the entity's review of cybersecurity specifications and procurement verification.; component-inventory-sbom: Supplier component inventory or software bill of materials supporting supply-chain assessment.; vulnerability-evidence: Supplier vulnerability disclosure, remediation, and status evidence. |
| procurement-specifications | Basis of the procurement specifications | does not apply | eu/electricity-cybersecurity-2024-1366@2026-05-19 art-33(3) | none | cybersecurity-procurement-specifications: Cybersecurity specifications for the procurement and whether they follow Directive 2014/24/EU or the entity-level risk assessment. |
| critical-impact-procurement | Procurement for critical-impact assets | does not apply | eu/electricity-cybersecurity-2024-1366@2026-05-19 art-33(4) | DOS-RMM incomplete (18 gaps); DOS-SEC incomplete (10 gaps); DOS-VR incomplete (1 gaps) | supplier-security-evidence: Supplier evidence supporting procurement verification for critical-impact assets.; procurement-records: Procurement specifications and verification records for ICT products, services, and processes used as critical-impact assets. |
| supplier-assessment-recommendations | Supplier assessment recommendations | does not apply | eu/electricity-cybersecurity-2024-1366@2026-05-19 art-35(1) | DOS-RMM incomplete (18 gaps) | none |

## Clauses not in this package

None: every binding clause of the named clause sets is in a section.

## Gaps

- `section_document_incomplete` common-framework: DOS-RISK carries 1 gap(s)
- `section_document_incomplete` common-framework: DOS-SEC carries 10 gap(s)
- `section_document_incomplete` common-framework: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` common-framework: approved-control-mapping is provided by the client and is not checked here
- `client_item_unconfirmed` common-framework: asset-inventory is provided by the client and is not checked here
- `client_item_unconfirmed` cyber-attack-information-sharing: cyber-attack-reporting-procedure is provided by the client and is not checked here
- `client_item_unconfirmed` cyber-attack-information-sharing: cyber-attack-reports is provided by the client and is not checked here
- `client_item_unconfirmed` cyber-attack-information-sharing: security-monitoring-capabilities is provided by the client and is not checked here
- `client_item_unconfirmed` cyber-attack-information-sharing: single-point-of-contact is provided by the client and is not checked here
- `section_document_incomplete` entity-risk-report: DOS-RISK carries 1 gap(s)
- `section_document_incomplete` entity-risk-report: DOS-TM carries 1 gap(s)
- `section_document_incomplete` entity-risk-report: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` entity-risk-report: process-risk-estimates is provided by the client and is not checked here
- `client_item_unconfirmed` entity-risk-report: selected-control-status is provided by the client and is not checked here
