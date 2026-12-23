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

# UNECE vehicle cybersecurity and software updates

Manufacturer evidence package for selected vehicle cybersecurity and software-update requirements under UN Regulations No. 155 and 156. The package exposes declared applicability and evidence gaps without determining approval or conformity.

## Sections

| Section | Title | Applicability | Clauses | Documents | Provided by the client |
|---|---|---|---|---|---|
| cybersecurity-management-system | Cybersecurity management system and vulnerability monitoring | applies | unece/vehicle-cybersecurity-r155@2025-01-10 7.2.2.2 | DOS-TM incomplete (1 gaps); DOS-SEC incomplete (8 gaps); DOS-VMP incomplete (1 gaps); DOS-ANOM complete; DOS-INC complete; DOS-VR incomplete (1 gaps) | unece-csms-governance: Manufacturer evidence for CSMS governance, lifecycle processes, supplier dependencies and continuous monitoring.; vehicle-vulnerability-findings: Manufacturer's vehicle-specific vulnerability and cyber-attack findings, response status and actions for review by the approval authority. |
| annual-monitoring-report | Annual cybersecurity monitoring report | applies | unece/vehicle-cybersecurity-r155@2025-01-10 7.4.1 | DOS-ANOM complete; DOS-INC complete; DOS-VR incomplete (1 gaps) | vehicle-cybersecurity-monitoring-report: Manufacturer's report to the approval authority or technical service at least once a year, or more frequently when relevant, covering monitoring outcomes, relevant new cyber-attacks, mitigation effectiveness and additional actions. |
| vehicle-type-risk-and-controls | Vehicle-type threat baseline and mitigation evidence | applies | unece/vehicle-cybersecurity-r155@2025-01-10 7.3.3-7.3.4 | DOS-TM incomplete (1 gaps); DOS-SEC incomplete (8 gaps); DOS-ANOM complete; DOS-VR incomplete (1 gaps) | vehicle-annex-5-threat-analysis: Manufacturer's vehicle-type assessment using the Annex 5 Part A threat, vulnerability and attack-method baseline and considering relevant Part B vehicle measures and Part C measures for areas outside vehicles.; vehicle-mitigation-substitutions: Manufacturer's record of the appropriate implemented alternative when an Annex 5 Part B or C mitigation is not relevant or not sufficient; for M, N and O approvals first issued before 1 July 2024, L approvals first issued before 1 July 2029, and each extension, this includes the technical-feasibility assessment for any infeasible measure submitted to the approval authority.; vehicle-risk-assessment-context: Manufacturer-confirmed vehicle-type critical elements, external-system interactions and residual-risk decisions. |
| software-update-management | RXSWIN assignment and software-update records | applies | unece/vehicle-software-updates-r156@2026-06-04 7.1.1.3; unece/vehicle-software-updates-r156@2026-06-04 7.1.2.2; unece/vehicle-software-updates-r156@2026-06-04 7.1.2.3; unece/vehicle-software-updates-r156@2026-06-04 7.1.2.5 | DOS-REL incomplete (1 gaps); DOS-VR incomplete (1 gaps) | vehicle-software-update-change-report: Manufacturer's record for each update, including its purpose, affected systems and functions, type-approval effects, approval sought, execution conditions, verification and validation result, and confirmation of safe and secure execution.; vehicle-update-configuration-records: Manufacturer's before-and-after configurations of affected type-approved systems, unique hardware and software identifiers, software versions and relevant vehicle or system parameters.; vehicle-rx-swin-auditable-register: Manufacturer's auditable per-RXSWIN register of relevant software before and after updates, software versions and integrity-validation data. |
| registered-01-series-update-restriction | Updates to already registered 01-series vehicles | applies | unece/vehicle-software-updates-r156@2026-06-04 7.1.4 | DOS-REL incomplete (1 gaps); DOS-VR incomplete (1 gaps) | vehicle-01-series-registration-coverage: Manufacturer's vehicle-specific evidence of 01-series approval and market registration status, and the assigned RXSWIN for every Regulation No. X type approval assessed under paragraph 7.1.1.9 before an update is executed. |
| rxswin-use-and-protection | RXSWIN identity, readability and protection | applies | unece/vehicle-software-updates-r156@2026-06-04 7.2.1.2 | DOS-REL incomplete (1 gaps); DOS-SEC incomplete (8 gaps); DOS-VR incomplete (1 gaps) | vehicle-release-identity-linkage: Manufacturer's vehicle-specific linkage among the Engineering Assurance-verified repository release, vehicle type, RXSWIN or declared software versions, and the update artifacts; repository signature verification alone does not establish this linkage.; vehicle-rxswin-access-and-protection: Manufacturer's evidence that RXSWINs are uniquely identifiable, readable through the required interface, updated when approval changes require it, and protected against unauthorized modification; where identifiers are not held on the vehicle, the declared software-version mapping is maintained and updated. |

## Clauses not in this package

None: every binding clause of the named clause sets is in a section.

## Gaps

- `section_document_incomplete` annual-monitoring-report: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` annual-monitoring-report: vehicle-cybersecurity-monitoring-report is provided by the client and is not checked here
- `section_document_incomplete` cybersecurity-management-system: DOS-SEC carries 8 gap(s)
- `section_document_incomplete` cybersecurity-management-system: DOS-TM carries 1 gap(s)
- `section_document_incomplete` cybersecurity-management-system: DOS-VMP carries 1 gap(s)
- `section_document_incomplete` cybersecurity-management-system: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` cybersecurity-management-system: unece-csms-governance is provided by the client and is not checked here
- `client_item_unconfirmed` cybersecurity-management-system: vehicle-vulnerability-findings is provided by the client and is not checked here
- `section_document_incomplete` registered-01-series-update-restriction: DOS-REL carries 1 gap(s)
- `section_document_incomplete` registered-01-series-update-restriction: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` registered-01-series-update-restriction: vehicle-01-series-registration-coverage is provided by the client and is not checked here
- `section_document_incomplete` rxswin-use-and-protection: DOS-REL carries 1 gap(s)
- `section_document_incomplete` rxswin-use-and-protection: DOS-SEC carries 8 gap(s)
- `section_document_incomplete` rxswin-use-and-protection: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` rxswin-use-and-protection: vehicle-release-identity-linkage is provided by the client and is not checked here
- `client_item_unconfirmed` rxswin-use-and-protection: vehicle-rxswin-access-and-protection is provided by the client and is not checked here
- `section_document_incomplete` software-update-management: DOS-REL carries 1 gap(s)
- `section_document_incomplete` software-update-management: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` software-update-management: vehicle-rx-swin-auditable-register is provided by the client and is not checked here
- `client_item_unconfirmed` software-update-management: vehicle-software-update-change-report is provided by the client and is not checked here
- `client_item_unconfirmed` software-update-management: vehicle-update-configuration-records is provided by the client and is not checked here
- `section_document_incomplete` vehicle-type-risk-and-controls: DOS-SEC carries 8 gap(s)
- `section_document_incomplete` vehicle-type-risk-and-controls: DOS-TM carries 1 gap(s)
- `section_document_incomplete` vehicle-type-risk-and-controls: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` vehicle-type-risk-and-controls: vehicle-annex-5-threat-analysis is provided by the client and is not checked here
- `client_item_unconfirmed` vehicle-type-risk-and-controls: vehicle-mitigation-substitutions is provided by the client and is not checked here
- `client_item_unconfirmed` vehicle-type-risk-and-controls: vehicle-risk-assessment-context is provided by the client and is not checked here
