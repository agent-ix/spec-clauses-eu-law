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

The module SHALL declare selected provisions of Commission Delegated Regulation (EU) 2024/1366 with original summaries and person-supplied applicability. The edition is the EUR-Lex consolidation to 14 September 2025 with the corrigendum of 19 May 2026, and the set version is `2026-05-19`. The source profile SHALL distinguish high-impact and critical-impact entities, whether suppliers support the perimeter, whether critical-impact processes exist, whether a provider serves a critical-impact process, and whether a procurement concerns a critical-impact asset, a high-impact perimeter asset, or another asset. The module SHALL NOT infer these classifications or assert compliance.

### Clauses

A clause SHALL be one numbered paragraph of the Regulation, an article that has no paragraphs, or Article 27 point (3), whose condition differs from the rest of the article. The set SHALL hold:

| Clauses | Duty | Deadline that the clause text states |
|---|---|---|
| `art-26(1)` to `art-26(6)` | Risk management of the entity | All phases every three years; in the first cycle, context, assessment and treatment in time for the report of Article 27, which is due 12 months after the notification under Article 24(6); `art-26(6)`: no date for the first decision |
| `art-26(7)` | Asset inventory | None of its own; the perimeters are drawn in the first cycle, in time for the same report, and again in each cycle of three years |
| `art-27`, `art-27(3)` | Risk assessment report to the competent authority | 12 months after the notification under Article 24(6), then every three years |
| `art-28(2)`, `art-28(3)` | Minimum and advanced controls | 12 months after the approval of the controls, and after each update, during the establishment of the mitigation plan of Article 26(5) (Article 29(6)) |
| `art-32(1)`, `art-32(2)` | Cybersecurity management system | 24 months after the authority notified the entity, then a review every three years |
| `art-33(2)`, `art-33(3)`, `art-33(4)` | Supply-chain controls, basis of the procurement specifications, and verification during procurement | Procurement that starts six months after the adoption or update of the minimum and advanced controls of Article 29 (Article 33(5)) |
| `art-35(1)` | Use of procurement recommendations (recommended) | None |
| `art-38(1)` | Security monitoring capabilities and single point of contact | None of its own; the monitored perimeters are drawn as for `art-26(7)`; the single point of contact does not depend on them |
| `art-38(3)` | Report of a reportable cyber-attack | Without undue delay and at most four hours after the entity knows that the incident is reportable |
| `art-38(4)` | Classification that makes an attack reportable | None of its own; the four hours run from its result |
| `art-38(6)` | Report of a reportable cyber threat | Without undue delay, no number of hours |
| `art-38(7)`, `art-38(9)` | Marking of shared and of restricted information | With each submission |

The text of each clause SHALL have one sentence that starts with `Deadline:` and gives the deadline of the table, or says that the paragraph sets none. When another paragraph of the Regulation sets the deadline, the sentence SHALL give it and name that paragraph. The clauses of Article 26 SHALL give the 12 months as the period of the report of Article 27, and not as a period that Article 26 sets. From that report follows the date of the first context, assessment and treatment, whose results it holds, and of the first perimeters. No date follows for the first acceptance of risk, which the report does not ask for. The text of a clause SHALL name who is bound, and SHALL NOT state as a duty what the source only recommends. A clause of Article 38 SHALL bind every high-impact and critical-impact entity.

`art-32(1)` SHALL name the internal audits and the review of the implementation, both at planned intervals (points (k) and (l)), besides the review of the system every three years.

`art-33(2)` SHALL say that high-impact and critical-impact entities are bound, that point (a) holds recommendations for procurement, and that an entity takes these into account when it concludes contracts (point (b)). It SHALL say that they are not mandatory contract terms.

`art-38(3)` SHALL state the trigger (an assessment of `high` or `critical` on the scale of Article 37(8)), both recipients (the CSIRTs and the competent authority of the entity), the deadline, that Article 38 sets no later report, and when a notification under Article 23 of Directive (EU) 2022/2555 counts as this report.

Article 27(3) SHALL bind for a critical-impact entity with critical-impact processes or a high-impact entity that identifies a provider serving a critical-impact process. Article 28(3) SHALL bind only a critical-impact entity. Article 33(4) SHALL bind only for procurement for critical-impact assets of a critical-impact entity. This rule SHALL remain distinct from high-impact perimeter procurement. The Article 28 rows SHALL NOT name supplier-security-evidence as an expected output.

Articles 33(3) and 35(1) SHALL apply only when procurement scope is a high-impact perimeter asset or a critical-impact asset of a high- or critical-impact entity. A procurement scope of `other` SHALL NOT create a supplier-assessment package gap.

### Reporting obligations

The set SHALL declare `reportingObligationSchema: "reporting-packs/v1"` and carry the reports of Article 38(3) and 38(6) as `reportingObligations` of their clauses, in the format that FR-051 of `spec-objects-security` defines. A reporting clock reads them from the installed file; Quire ignores them. All name `authority` and `regulator` as the kinds of notice that answer them.

- Article 38(3) asks for the report to the CSIRTs and to the competent authority. Each recipient SHALL have a record with a stage of its own, so that one notice cannot answer both.
- Each report of Article 38(3) SHALL have the deadline `determination_hours` with 4 hours. The period starts when the entity knows that the incident is reportable, not when it first notices the incident.
- The report of Article 38(6) SHALL have the deadline `no_deadline`, because the source gives no number of hours. Its note SHALL keep `without undue delay`.
- The contents of the report of Article 38(3) SHALL be: the relevant information on the attack (38(3)); the statement that it is submitted under the Regulation and concerns a reportable cyber-attack (38(7), points (a) and (b)); the level of the attack and the information behind it, at least the criticality (38(7), point (c)); and what only the competent authority or the CSIRT may receive (38(9)).
- The contents of the report of Article 38(6) SHALL be: any information on the threat that may have a cross-border effect (38(6)); the statement that it is submitted under the Regulation and concerns a reportable cyber threat (38(7), points (a) and (b)); and what only the competent authority or the CSIRT may receive (38(9)).
- Neither record SHALL state a later report that Article 38 does not set.

### Scope of the set

The set SHALL carry one `scope` member in the format `clause-pack-scope/v1` that FR-065 of `spec-objects-security` defines:

- `selection` says what was selected and in which unit the ids are counted. It names the conditions of the Regulation that the set does not apply.
- Each id of the source is a clause of the set or stands once in `omissions` with a reason.
- The `reason` for a paragraph that puts a duty on an entity in Article 2(1), a transmission system operator among them, SHALL start with `Binds` and name whom it binds. A duty on request counts as a duty. A paragraph that binds and one that does not SHALL NOT share a reason.
- `comparison` has the status `compared_by_maintainer`. The set SHALL NOT state `compared_independently` while the README gives its status as not independently verified.

### Submission profile

The module SHALL ship an `eu-electricity-cybersecurity` `submission-profile-v1` with the electricity clause set. Its sections SHALL map the entity risk report, common control framework, information sharing under Article 38, and supply-chain/procurement evidence to registered dossier document kinds and name customer-provided report items. Its `description`, which the generated package prints, SHALL say that the set is a selection and name every omission whose reason starts with `Binds`, with the paragraphs as `what` gives them, unless a clause holds the duty (`heldBy`). The README section on the set SHALL name the same omissions. Where the reason limits a duty to some entities, or to a request, the words next to the paragraphs SHALL give the same limit; they SHALL NOT speak of a request that the reason does not have. The section on reports and sharing of information on cyber-attacks SHALL select the document `incidents`, so that the package shows each recorded incident. The npm package SHALL contain the profile. The profile and package SHALL expose unresolved applicability and missing client evidence as gaps without deciding legal applicability or control adequacy.

### Version

The version of the set SHALL change when its clause ids change, because evidence facts are recorded under the version and the clause id. Every place in the repository that names the set with a version SHALL name the current one, except the section `Changes to clause sets` of the README, which SHALL tell a user of a replaced version what was missing and what to do. For the version `2026-05-19` that section SHALL name both reports of Article 38 and give each deadline that the replaced texts did not give, with the event from which it runs.

The README section on the set SHALL say which clauses of Article 38 stay open for an entity that has shared no information on a cyber-attack or cyber threat, and what it can record.

The set SHALL define only its used output-catalog subset. Definitions for outputs shared with other EU sets SHALL match the EU pack catalog in `spec.md`. The module SHALL declare new electricity outputs in that catalog. The module SHALL NOT redefine shared outputs.

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-029-AC-1 | A critical entity with critical-impact processes binds Article 27(3), and the same entity without them does not; a high-impact entity binds only when it identifies a provider serving a critical-impact process. | Test |
| FR-029-AC-2 | Article 33(4) binds procurement for a critical-impact asset of a critical-impact entity and does not bind high-impact perimeter procurement; Articles 33(3) and 35(1) are unresolved without procurement scope and do not bind for `other`. | Test |
| FR-029-AC-3 | Article 28 outputs omit supplier-security-evidence; Articles 33(2) and 33(4) name it. Article 33(2) binds only when `supplier_supports_perimeter=yes`, and Article 33(4) binds only for a critical-impact entity with `procurement_scope=critical-impact-asset`. Article 28(3) binds a critical-impact and not a high-impact entity. | Test |
| FR-029-AC-4 | `submissions/eu-electricity-cybersecurity.yaml` conforms to `submission-profile-v1`, names every selected clause once, and selects only registered dossier documents or explicit client-provided items. Its description and the README section on the set name each omission that binds an entity and that no clause holds, with the limit that its reason states; the test reads both from `scope`. | Test |
| FR-029-AC-5 | The staged npm package contains the submission profile and electricity clause set. | Test |
| FR-029-AC-6 | Selecting the profile generates a DOS-PKG fixture with applicability and client-evidence gaps; conditional evidence gaps disappear when the corresponding clauses are not binding. | Test |
| FR-029-AC-7 | A committed, incomplete package generated from the electricity profile exports through `quoin dossier export --to docx`; the DOCX contains the package's applicability and gap content, and the export exits 1 to report the incomplete package. | Test |
| FR-029-AC-8 | The set holds the clauses of the table above, and the `Deadline:` sentence of each clause gives the deadline of the table. The text of `art-32(1)` names both activities at planned intervals. The text of `art-33(2)` names the bound entities, and says that they take the procurement recommendations into account and that these are not mandatory contract terms. | Test |
| FR-029-AC-9 | Each clause of Article 38 binds a high-impact and a critical-impact entity, does not bind for `entity_impact=other`, and is unresolved without `entity_impact`. `art-38(3)` names its trigger, both recipients, the four hours and the missing later reports. | Test |
| FR-029-AC-10 | The reporting obligations of the set are exactly the two four-hour reports of Article 38(3), one to the CSIRTs and one to the competent authority, and the report of Article 38(6) without a fixed time, each with the recipients, kinds of notice, contents and citations of its paragraph. | Test |
| FR-029-AC-11 | The clause ids and the omitted ids have no id in common and together equal the list in `tests/data/clause-source-ids/`, which names its origin and date; `sourceIds` equals the length of the list; each `heldBy` names clauses of the set. A copy of the set with any one clause removed fails this comparison. | Test |
| FR-029-AC-12 | The omitted ids whose reason starts with `Binds` are exactly the omitted paragraphs that put a duty on an entity of Article 2(1). | Test and inspection |
| FR-029-AC-13 | No file of the module, the specification, the README outside `Changes to clause sets`, or the test fixtures names the set with another version than its own. The section `Changes to clause sets` names the replaced version, both reports of Article 38 and each deadline that was missing with its start event. The section on the set names the five clauses of Article 38 that stay open without shared information. | Test |
| FR-029-AC-14 | The profile section that places the clauses of Article 38 selects `incidents` and keeps its client items. | Test |

## Dependencies

The module uses `clause-set-v1` and Quoin's generic `submission-profile-v1`. Quoin owns document generation and export; this module supplies the EU-specific clause identifiers, authored applicability and package layout. The pinned Quire and process-module versions must accept each document kind this profile exports.

`spec-objects-security` owns the formats of the reporting obligations (FR-051) and of the scope (FR-065). FR-065 is on its main branch since commit 54036483. The pinned release ships neither schema, so the tests of this module check the members themselves.

## Sources

- Delegated Regulation (EU) 2024/1366, consolidated: <https://eur-lex.europa.eu/eli/reg_del/2024/1366/2025-09-14/eng>
