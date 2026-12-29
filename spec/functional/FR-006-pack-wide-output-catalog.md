---
id: FR-006
title: "Pack-wide output catalog"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-001"
    type: "depends_on"
---
# FR-006: Pack-wide output catalog

## Description

The pack SHALL maintain one EU catalog in `spec.md`. Each EU set declares only its used subset with identical kind and description. For every catalog name also present in the US Health-Law Output Catalog in PLAT-1422's `spec/spec.md`, the EU definition SHALL match the canonical US `kind`, `description` and `producers` exactly. That US catalog is the comparison source; the pack contract test reads it as a test dependency and SHALL NOT copy its table into a fixture or test constant.

Each EU set SHALL list `producers` in its catalog entry for the outputs the "EU Output Producers" table in `spec.md` names, with the retained kinds that table gives. `dossier discharge` resolves an `evidenceRefs` entry against this list.

## Behavior

- Every expected output of a clause needs its own evidence, so each catalog entry SHALL either list `producers` or end its description with a sentence that starts with `No accepted evidence:` and states the reason.
- An output SHALL list `customer-artifact` only where the text of this pack already says that the customer supplies or owns the document and no command makes it. The customer includes the manufacturer of a product and a supplier who gives evidence to the customer. The effect on a clause's discharge SHALL NOT be a reason for the decision.
- Typed records in the evaluated repository, the output of a command, and signature or approval evidence SHALL NOT list `customer-artifact`. A pointer to a document would bypass the check that proves them.
- `customer-artifact` shows that a named person supplied a described document and said where it is kept. It does not show that the content is adequate or unchanged.
- A `procedure` output MAY list `customer-artifact`. The entry matters only for a clause that also expects a record or a document; a clause whose outputs are all procedures stays customer-owned under [FR-007](./FR-007-customer-owned-obligations.md).
- An output whose text accepts typed records or customer-supplied evidence, as `processing-access-control` and `system-access-control` do, SHALL list `customer-artifact` for the customer-supplied form only; its typed records close no clause, because the catalog lists no record type for it.
- An output whose proof is a typed record of the repository SHALL list `repository-record:<type>` for each record type that the "EU Output Producers" table gives. A record of one type does not stand for another. An output whose record no validator checks lists no producer and states that reason.
- An output SHALL list `customer-artifact` exactly when the Customer Documents table names it. A change to that table is a decision that a reviewer checks against the quoted text.

### Customer Documents

"Pack text" quotes the words that name who supplies the output. "Where" says where they stand: `catalog` is the description in the EU Pack Output Catalog; `README, You supply` is that column of the tables in `README.md`; `US catalog` is the canonical US definition, which gives the output this kind and decides for a name that no EU set declares yet.

| Output | Pack text | Where |
|---|---|---|
| access-control | repository permission settings | README, You supply |
| archive-verification-record | Customer-owned check of archived data for accessibility, readability and integrity | catalog |
| asset-inventory | Customer-owned inventory of the high-impact and critical-impact assets, kept apart from the risk assessment report | catalog |
| backup-restore-evidence | Customer-owned backup, restoration and recovery evidence | catalog |
| backup-restore-record | Customer-owned evidence that backups are taken and restoration is checked | catalog |
| batch-certification-record | Customer-owned record of who certified batch release and their authority | catalog |
| business-continuity-plan | Customer-owned documented and tested continuity arrangements for a critical process | catalog |
| business-impact-analysis | Customer-owned analysis of the business impact of severe ICT disruption | catalog |
| conformity-declaration | Customer-supplied EU declaration of conformity and its controlled reference | catalog |
| continuity-plan | Customer-owned ICT business continuity, response and recovery plans | catalog |
| continuity-policy | Customer-owned ICT business continuity policy | catalog |
| continuity-test-evidence | Customer-owned continuity test results, deficiencies and actions | catalog |
| cyber-attack-information-record | Customer-owned record of information shared on a cyber-attack or cyber threat | catalog |
| data-lineage | Customer-supplied record of provenance, selection, preparation and transformations for data used by the AI system | catalog |
| dpia | DPIA (people write it) | README, You supply |
| electricity-cybersecurity-report-profile | Customer-owned report content on electricity cybersecurity applicability, evidence and gaps | catalog |
| event-logging-design | Customer-supplied record of declared events, retention and access controls for AI system logs | catalog |
| fda-certification-record | Evidence that the electronic-signature certification was submitted to FDA. | US catalog |
| human-oversight-design | Customer-supplied record of human oversight roles, measures, competence and output-interpretation controls | catalog |
| ict-asset-register | Customer-owned register of ICT supported functions, information assets, ICT assets and their dependencies | catalog |
| ict-audit-record | Customer-owned record of internal ICT audits, their findings and the follow-up | catalog |
| ict-exit-plan | Customer-owned exit strategy, exit plan and transition plan for ICT services | catalog |
| ict-governance-record | Customer-owned record of management body decisions, oversight, assigned roles and reports on ICT risk | catalog |
| ict-incident-record | Customer-owned record of ICT-related incidents and cyber threats, with classification, impact, root cause and review | catalog |
| ict-risk-assessment-record | Customer-owned record of ICT risk assessments, threats, vulnerabilities and risk scenarios | catalog |
| ict-risk-framework | Customer-owned ICT risk management framework, with its strategies, policies, procedures and protocols | catalog |
| ict-risk-review-record | Customer-owned record of reviews of the ICT risk management framework, the lessons used and the changes made | catalog |
| ict-security-control-evidence | Customer-owned evidence that ICT security, monitoring, detection and change controls operate | catalog |
| ict-third-party-assessment | Customer-owned assessment of ICT third-party service providers, contracts and concentration risk, with audits of providers | catalog |
| ict-third-party-contract | Customer-owned contract for ICT services with its required terms | catalog |
| ict-third-party-register | Customer-owned register of information on contracts for ICT services and the yearly report on it | catalog |
| ict-third-party-strategy | Customer-owned strategy and policy on ICT third-party risk | catalog |
| it-requirements-statement | Customer-supplied statement of minimum hardware, network and IT-security requirements for instructions for use | catalog |
| machinery-conformity-assessment-record | Manufacturer-supplied record of the conformity assessment procedure, with the notified body certificate where one is required | catalog |
| machinery-field-traceability | Manufacturer-supplied identification of installed safety software and records of interventions and relevant uploads on deployed machinery | catalog |
| machinery-instructions | Manufacturer-supplied instructions for use and safety information | catalog |
| machinery-marking-record | Manufacturer-supplied evidence of the identification, contact details and CE marking on the product | catalog |
| machinery-post-market-record | Manufacturer-supplied record of sample tests, complaints, corrective actions, notices to authorities and supply chain contacts | catalog |
| machinery-technical-file | Manufacturer-supplied technical documentation of the machinery or related product | catalog |
| model-description | Customer-supplied original description of AI system purpose, version, behavior, limits and use | catalog |
| periodic-evaluation-record | Customer-owned periodic evaluation of a system's validated and compliant state | catalog |
| post-market-monitoring-plan | Customer-supplied provider plan and evidence for post-market performance monitoring | catalog |
| privacy-by-default-settings | Customer-supplied record of declared default processing settings and data-minimisation choices | catalog |
| processing-access-control | customer-supplied evidence of who may process personal data and on whose instructions | catalog |
| resilience-test-programme | Customer-owned digital operational resilience testing programme and test scope | catalog |
| resilience-test-record | Customer-owned record of resilience tests, testers, findings, remediation and validation | catalog |
| security-monitoring-record | Customer-owned record of security logs, monitoring and analysis for the perimeters | catalog |
| supplier-agreement | Customer-owned formal agreement with a third party that provides or supports a computerised system | catalog |
| supplier-assessment | Customer-owned assessment of a supplier's competence, quality system and audit information | catalog |
| supplier-security-evidence | Supplier-provided evidence for entity assessment of cybersecurity specifications, supplier access, lifecycle security, updates and auditability | catalog |
| system-access-control | customer-supplied evidence of who may access it | catalog |
| system-inventory | Customer-owned inventory of GMP-relevant computerised systems and their functionality | catalog |
| system-validation | validation evidence | README, You supply |
| training-record | Customer-owned training record | catalog |
| type-approval-record | Customer-supplied approval document, such as a certificate of compliance or the documentation package of an application | catalog |
| written-procedure | Customer-owned written procedure | catalog |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-006-AC-1 | Catalog contains exactly the names and definitions in `spec.md`; set subsets match them. | Test |
| FR-006-AC-2 | A mismatch fixture differing in kind or description fails and names the output. | Test |
| FR-006-AC-3 | For every output name shared with the PLAT-1422 US catalog, the EU `kind`, `description` and `producers` equal the canonical definition; a mismatch fixture fails and names the output. | Test |
| FR-006-AC-4 | Every kind in the EU Output Producers table and in the `producers` of every set is one of `run`, `scan`, `mock-inspection`, `analysis-report`, `scenario`, `customer-artifact`, or `repository-record:<type>` with `<type>` one of `FR`, `NFR`, `StR`, `part`, `port`, `connection`, `allocation`, `ADR`, `hazard`, `failure_mode`, `threat`, `risk`, `control`; a misspelled kind or type fails even when the table and the sets agree on it. | Test |
| FR-006-AC-5 | Each set's catalog entry for an output in the "EU Output Producers" table carries the `producers` that table lists. | Test |
| FR-006-AC-6 | Every expected output of every clause, and every catalog entry in `spec.md` whether or not a set uses it, lists at least one producer or states a reason after `No accepted evidence:`; no entry does both. | Test |
| FR-006-AC-7 | The outputs that list `customer-artifact` in the sets or in `spec.md` are exactly those of the Customer Documents table, and each quoted text stands where the row says; a copy of the data that adds the kind to any other output fails. | Test |

## Dependencies

The EU pack owns its catalog and its per-set subsets. The US pack's PLAT-1422 catalog is the canonical comparison source for reused names and is loaded as a test-only dependency; no cross-repository engine behavior is assumed. If the canonical source cannot be loaded, the parity gate fails and reports the unavailable source instead of passing with a partial comparison.
