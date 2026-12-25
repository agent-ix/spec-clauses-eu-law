---
id: "DOS-PKG"
title: "Submission package"
version: "1.0"
type: DossierDocument
document_kind: "submission-package"
generated_by: quoin dossier
producer_identity:
  name: dossier
  version: "0.2.0-199-g6819a1d4"
produced_by:
  name: dossier
  version: "0.2.0-199-g6819a1d4"
  commit: "6819a1d461d99e5ae43a1393e09f8781088107fc"
engine:
  name: quoin
  version: "0.54.0"
---

# UNECE vehicle cybersecurity and software updates

Manufacturer evidence package for selected vehicle cybersecurity and software-update requirements under UN Regulations No. 155 and 156. The package exposes declared applicability and evidence gaps without determining approval or conformity.

## Scope and period

This scope is the client's own statement in `.ix/package-scope.yaml`. Dossier compares it with the asset records and the inputs of the run, and does not confirm it.

Entity: not stated

Sites: not stated

Equipment: not stated

Products: not stated

Period: not stated

### Left out

Not stated.

### Equipment and sites on record and not covered

None.

## What healthy does not show

Healthy describes evidence present in this project's current store. Removed suites and their violations may be absent. Verify the expected suite list, source project, revision and collection history independently. Review deletions and check coverage end times before relying on this result.

## Sections

| Section | Title | Applicability | Clauses | Documents | Provided by the client |
|---|---|---|---|---|---|
| cybersecurity-management-system | Cybersecurity management system and vulnerability monitoring | applies | unece/vehicle-cybersecurity-r155@2025-01-10 7.2.2.2 | DOS-TM incomplete (1 gaps); DOS-SEC incomplete (8 gaps); DOS-VMP incomplete (1 gaps); DOS-ANOM complete; DOS-INC complete; DOS-VR incomplete (1 gaps) | unece-csms-governance: Manufacturer evidence for CSMS governance, lifecycle processes, supplier dependencies and continuous monitoring. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed; vehicle-vulnerability-findings: Manufacturer's vehicle-specific vulnerability and cyber-attack findings, response status and actions for review by the approval authority. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |
| annual-monitoring-report | Annual cybersecurity monitoring report | applies | unece/vehicle-cybersecurity-r155@2025-01-10 7.4.1 | DOS-ANOM complete; DOS-INC complete; DOS-VR incomplete (1 gaps) | vehicle-cybersecurity-monitoring-report: Manufacturer's report to the approval authority or technical service at least once a year, or more frequently when relevant, covering monitoring outcomes, relevant new cyber-attacks, mitigation effectiveness and additional actions. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |
| vehicle-type-risk-and-controls | Vehicle-type threat baseline and mitigation evidence | applies | unece/vehicle-cybersecurity-r155@2025-01-10 7.3.3-7.3.4 | DOS-TM incomplete (1 gaps); DOS-SEC incomplete (8 gaps); DOS-ANOM complete; DOS-VR incomplete (1 gaps) | vehicle-annex-5-threat-analysis: Manufacturer's vehicle-type assessment using the Annex 5 Part A threat, vulnerability and attack-method baseline and considering relevant Part B vehicle measures and Part C measures for areas outside vehicles. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed; vehicle-mitigation-substitutions: Manufacturer's record of the appropriate implemented alternative when an Annex 5 Part B or C mitigation is not relevant or not sufficient; for M, N and O approvals first issued before 1 July 2024, L approvals first issued before 1 July 2029, and each extension, this includes the technical-feasibility assessment for any infeasible measure submitted to the approval authority. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed; vehicle-risk-assessment-context: Manufacturer-confirmed vehicle-type critical elements, external-system interactions and residual-risk decisions. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |
| software-update-management | RXSWIN assignment and software-update records | applies | unece/vehicle-software-updates-r156@2026-06-04 7.1.1.3; unece/vehicle-software-updates-r156@2026-06-04 7.1.2.2; unece/vehicle-software-updates-r156@2026-06-04 7.1.2.3; unece/vehicle-software-updates-r156@2026-06-04 7.1.2.5 | DOS-REL incomplete (1 gaps); DOS-VR incomplete (1 gaps) | vehicle-software-update-change-report: Manufacturer's record for each update, including its purpose, affected systems and functions, type-approval effects, approval sought, execution conditions, verification and validation result, and confirmation of safe and secure execution. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed; vehicle-update-configuration-records: Manufacturer's before-and-after configurations of affected type-approved systems, unique hardware and software identifiers, software versions and relevant vehicle or system parameters. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed; vehicle-rx-swin-auditable-register: Manufacturer's auditable per-RXSWIN register of relevant software before and after updates, software versions and integrity-validation data. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |
| registered-01-series-update-restriction | Updates to already registered 01-series vehicles | applies | unece/vehicle-software-updates-r156@2026-06-04 7.1.4 | DOS-REL incomplete (1 gaps); DOS-VR incomplete (1 gaps) | vehicle-01-series-registration-coverage: Manufacturer's vehicle-specific evidence of 01-series approval and market registration status, and the assigned RXSWIN for every Regulation No. X type approval assessed under paragraph 7.1.1.9 before an update is executed. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |
| rxswin-use-and-protection | RXSWIN identity, readability and protection | applies | unece/vehicle-software-updates-r156@2026-06-04 7.2.1.2 | DOS-REL incomplete (1 gaps); DOS-SEC incomplete (8 gaps); DOS-VR incomplete (1 gaps) | vehicle-release-identity-linkage: Manufacturer's vehicle-specific linkage among the Engineering Assurance-verified repository release, vehicle type, RXSWIN or declared software versions, and the update artifacts; repository signature verification alone does not establish this linkage. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed; vehicle-rxswin-access-and-protection: Manufacturer's evidence that RXSWINs are uniquely identifiable, readable through the required interface, updated when approval changes require it, and protected against unauthorized modification; where identifiers are not held on the vehicle, the declared software-version mapping is maintained and updated. — unconfirmed (no client confirmation was recorded); accepted exception: none recorded; substantive verification: not assessed |

## Source-profile evaluation

- Evaluation file: sha256:0e2eb5ef5f8fc2beba93d49b2f689a2997003e68d9337cfffec1d7e72287f932
- Source profile: unece-vehicle-cybersecurity-updates
- Compared with `.ix/source-profile.yaml`: every value of this file is in the evaluation
- The values that this file does not state were compared with the source profile.

## Clauses not in this package

This page compares the sections with the clause packs below, not with the published sources. A clause that a pack leaves out is not checked here.

### Clause pack unece/vehicle-cybersecurity-r155@2025-01-10

- Compared: 3 clauses of the evaluation; 3 binding, 0 not binding, 0 unresolved
- Result: 3 of the 3 binding clauses of this pack are in a section
- Installed pack: 3 clauses
- Scope: This pack does not say whether it holds every clause of its source.
- Verification status: the pack states none.

### Clause pack unece/vehicle-software-updates-r156@2026-06-04

- Compared: 6 clauses of the evaluation; 6 binding, 0 not binding, 0 unresolved
- Result: 6 of the 6 binding clauses of this pack are in a section
- Installed pack: 6 clauses
- Scope: This pack does not say whether it holds every clause of its source.
- Verification status: the pack states none.

## Release inputs

The source files below `spec` and `dossier/sources` are those of the baseline commit 61d2c9f6af77310df292109396f11ebdf1d41eac. Outside `spec`, `dossier` and `release`, 3 committed file(s) differ from this commit, code and tests included. The first is applicability.json. Release inputs, generated documents and changes that are not committed are not counted.

The release tag v1.0.0 is confirmed by a released result of Engineering Assurance.

## Gaps

- `package_scope_not_stated` DOS-PKG entity: .ix/package-scope.yaml states no legal entity
- `package_scope_not_stated` DOS-PKG sites: .ix/package-scope.yaml states no site
- `package_scope_not_stated` DOS-PKG equipment or product: .ix/package-scope.yaml states no equipment and no product
- `package_scope_not_stated` DOS-PKG period: .ix/package-scope.yaml states no period of the evidence
- `package_scope_not_stated` DOS-PKG exclusions: .ix/package-scope.yaml states no list of what is left out
- `clause_without_control` unece/vehicle-cybersecurity-r155@2025-01-10 7.4.1: the clause is binding and no control of the repository maps it
- `clause_without_control` unece/vehicle-software-updates-r156@2026-06-04 7.1.1.3: the clause is binding and no control of the repository maps it
- `clause_without_control` unece/vehicle-software-updates-r156@2026-06-04 7.1.2.2: the clause is binding and no control of the repository maps it
- `clause_without_control` unece/vehicle-software-updates-r156@2026-06-04 7.1.2.3: the clause is binding and no control of the repository maps it
- `clause_without_control` unece/vehicle-software-updates-r156@2026-06-04 7.1.2.5: the clause is binding and no control of the repository maps it
- `clause_without_control` unece/vehicle-software-updates-r156@2026-06-04 7.1.4: the clause is binding and no control of the repository maps it
- `section_document_incomplete` annual-monitoring-report: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` annual-monitoring-report: vehicle-cybersecurity-monitoring-report is not confirmed: no client confirmation was recorded
- `section_document_incomplete` cybersecurity-management-system: DOS-SEC carries 8 gap(s)
- `section_document_incomplete` cybersecurity-management-system: DOS-TM carries 1 gap(s)
- `section_document_incomplete` cybersecurity-management-system: DOS-VMP carries 1 gap(s)
- `section_document_incomplete` cybersecurity-management-system: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` cybersecurity-management-system: unece-csms-governance is not confirmed: no client confirmation was recorded
- `client_item_unconfirmed` cybersecurity-management-system: vehicle-vulnerability-findings is not confirmed: no client confirmation was recorded
- `section_document_incomplete` registered-01-series-update-restriction: DOS-REL carries 1 gap(s)
- `section_document_incomplete` registered-01-series-update-restriction: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` registered-01-series-update-restriction: vehicle-01-series-registration-coverage is not confirmed: no client confirmation was recorded
- `section_document_incomplete` rxswin-use-and-protection: DOS-REL carries 1 gap(s)
- `section_document_incomplete` rxswin-use-and-protection: DOS-SEC carries 8 gap(s)
- `section_document_incomplete` rxswin-use-and-protection: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` rxswin-use-and-protection: vehicle-release-identity-linkage is not confirmed: no client confirmation was recorded
- `client_item_unconfirmed` rxswin-use-and-protection: vehicle-rxswin-access-and-protection is not confirmed: no client confirmation was recorded
- `section_document_incomplete` software-update-management: DOS-REL carries 1 gap(s)
- `section_document_incomplete` software-update-management: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` software-update-management: vehicle-rx-swin-auditable-register is not confirmed: no client confirmation was recorded
- `client_item_unconfirmed` software-update-management: vehicle-software-update-change-report is not confirmed: no client confirmation was recorded
- `client_item_unconfirmed` software-update-management: vehicle-update-configuration-records is not confirmed: no client confirmation was recorded
- `section_document_incomplete` vehicle-type-risk-and-controls: DOS-SEC carries 8 gap(s)
- `section_document_incomplete` vehicle-type-risk-and-controls: DOS-TM carries 1 gap(s)
- `section_document_incomplete` vehicle-type-risk-and-controls: DOS-VR carries 1 gap(s)
- `client_item_unconfirmed` vehicle-type-risk-and-controls: vehicle-annex-5-threat-analysis is not confirmed: no client confirmation was recorded
- `client_item_unconfirmed` vehicle-type-risk-and-controls: vehicle-mitigation-substitutions is not confirmed: no client confirmation was recorded
- `client_item_unconfirmed` vehicle-type-risk-and-controls: vehicle-risk-assessment-context is not confirmed: no client confirmation was recorded
