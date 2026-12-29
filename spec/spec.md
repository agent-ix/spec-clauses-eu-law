---
type: master-requirements
name: spec-clauses-eu-law
org: agent-ix
component_type: clause-set-module
implementation_language: markdown
tags:
  - eu-law
  - clause-sets
  - mdr
  - medical-device-cybersecurity
  - artificial-intelligence
security_critical: false
---
# Master Requirements Specification

## Purpose

This specification defines a clause-only regulatory module with sets for EU law and UN vehicle regulations, including the EU Medical Device Regulation, cybersecurity guidance, selected GDPR and AI Act obligations, EU GMP Annex 11, the electricity cybersecurity network code, machinery cybersecurity requirements, and selected UN Regulations No. 155 and 156 on vehicle cybersecurity and software updates. Clause summaries use original expression and link to official sources. The pack records evidence and produces an RMM; it does not determine legal compliance.

## Scope

### In Scope

- Repository `agent-ix/spec-clauses-eu-law`, npm package `@agent-ix/spec-clauses-eu-law` (module directory `spec_clauses_eu_law`), module `clause_sets`.
- MDR set `eu/mdr-2017-745@2026-07-19`, MDCG set `eu-mdcg/mdcg-2019-16@rev1`, GDPR set `eu/gdpr-2016-679@2016-05-04`, and AI Act sets `eu/ai-act-2024-1689@2026-07-27` and `eu/ai-act-2024-1689-annex-iv@2026-07-27`.
- Annex 11 set `eu/eu-gmp-annex-11@2011-01`: every numbered paragraph of the January 2011 Annex 11, person-supplied scope dimensions, and output bindings stating which tool command produces each expected output or that the customer supplies it.
- UNECE sets `unece/vehicle-cybersecurity-r155@2025-01-10-data2` and `unece/vehicle-software-updates-r156@2026-06-04-data2` for the duties of a vehicle manufacturer on vehicle cybersecurity and software updates. The `scope` member of each set names every paragraph that it leaves out.
- Reporting deadlines of DORA, the AI Act, the MDR and UN Regulation No. 155 (FR-034), with the sets `eu/dora-2022-2554@2022-12-27-data2`, `eu/mdr-2017-745-vigilance@2026-07-19` and `unece/vehicle-cybersecurity-r155-notices@2025-01-10`.
- The submission profiles show the recorded incidents in the sections about them (FR-035).
- The MDR software profile names the generated security risk assessment (FR-036).
- The MDR set and profiles state the transition of Article 120 (FR-037).
- The README usage commands run as written (FR-038).
- Clauses that a record of another module can answer name the kind of evidence and the facts that they need (FR-039).
- Machinery set `eu/machinery-2023-1230@2026-07-27-data2`: the duties of the manufacturer, safety control systems and software, the technical documentation and conformity assessment (FR-030).
- DORA set `eu/dora-2022-2554@2022-12-27-data2`: the duties of financial entities on ICT risk management, incidents, resilience testing and ICT third-party risk (FR-040).
- Set identities, sources, rights metadata, clause identifiers, applicability, expected outputs, shared output catalog, customer-owned obligations, and synthetic reference corpus rules.
- GDPR Articles 25, 30, 32 and 35; the person-supplied controller/processor, high-risk-processing, and Article 30(5) applicability values; human approval for DPIA residual-risk acceptance; and the security-analysis skill's coverage boundary for GDPR material.
- AI Act high-risk provider obligations in Articles 9–20, 43, 47, 72 and 73; deployer obligations in Article 26; Annex IV technical-documentation elements; and person-supplied high-risk, operator-role and per-point applicability values.

### Out of Scope

- Clause JSON/content, package manifest, corpus, implementation tests, CI, publish gate, output bindings, and scaffold beyond this specification (PLAT-1425, PLAT-1623, PLAT-1624, PLAT-1626).
- GDPR Articles outside 25, 30, 32 and 35, including data-subject rights, international transfers, and breach notifications under Articles 33 and 34; AI Act provisions outside the selected high-risk provider/deployer duties and Annex IV, including prohibited practices, general-purpose AI models and fundamental-rights impact assessments; engine changes; legal advice or compliance determinations.
- The 2025 consultation drafts of a revised Annex 11, a revised Chapter 4 and a new Annex 22; none is in force, and none is specified here. The Chapter 4 in force is not part of this set.
- Any source text or expression from harmonised or other paywalled standards.

## System Overview

The module manifest lists each set with module-relative paths, declares no object types, archetypes or edges, and installs as a clause-only module. The Quire engine owns generic clause-set schema validation, applicability evaluation, publication checks, and the generic crosswalk contract. This pack ships no crosswalks. Dossier owns disposition evaluation and RMM rendering. This pack owns the EU clause identifiers and original summaries, source-specific rights metadata, the EU output catalog, expected results for applicability tests, and the test-only comparison with the PLAT-1422 canonical output catalog.

Verification requires `quire validate` with clause-set support, `quire clauses evaluate`, `quire publish-check` and `quoin module install`. The tests of generated submissions also require `dossier`, which is built from a private repository. `make test` requires `DOSSIER_BIN` to name that program, fails without it and runs every test, the ignored ones included. `make test-public`, which CI runs, runs the tests that need no private program and prints by name each test it does not run; its passing result says nothing about those tests. Discharge and RMM tests need `dossier evidence record-discharge` and `dossier discharge --rmm`. A missing executable or capability that a check needs is a failing result naming it, never a passing check.

## Set Design

MDR identity is authority `eu`, ID `mdr-2017-745`, and version `2026-07-19`, the EUR-Lex consolidated-text date consulted. A later consolidation is a new version. Its official URL is `https://eur-lex.europa.eu/eli/reg/2017/745/2026-07-19/eng` (EUR-Lex ELI). Set rights are `structure: citation_only`, `text: original`, `clearance_ref: null`. Licence metadata shall say: `EUR-Lex legal documents may be reused for commercial or non-commercial purposes unless otherwise specified. Consolidated texts are CC BY 4.0; acknowledge the source and indicate changes.` Attribution metadata shall say `© European Union. Source: <{official URL}>. Changes made.` Source: EUR-Lex legal notice `https://eur-lex.europa.eu/content/legal-notice/legal-notice.html?locale=en`.

GDPR identity is authority `eu`, ID `gdpr-2016-679`, and version `2016-05-04`, the current consolidated-text date shown by EUR-Lex when this specification was authored. A later consolidation is a new version. Its official URL is `https://eur-lex.europa.eu/eli/reg/2016/679/2016-05-04/eng`. Rights are `structure: citation_only`, `text: original`, and `clearance_ref: null`. Licence metadata shall state that EUR-Lex legal documents may be reused for commercial or non-commercial purposes unless otherwise specified, and that EUR-Lex's consolidated text is under CC BY 4.0 with source attribution and indication of changes. Attribution shall identify the European Union, link the official EUR-Lex source and state that the module contains original summaries and changes. The legal notice is `https://eur-lex.europa.eu/content/legal-notice/legal-notice.html?locale=en`. The set contains only Articles 25, 30, 32 and 35; it does not claim coverage of other GDPR articles.

MDCG identity is authority `eu-mdcg`, ID `mdcg-2019-16`, version `rev1`, with source `https://health.ec.europa.eu/document/download/b23b362f-8a56-434c-922a-5b3ca4d0a7a1_en?filename=md_cybersecurity_en.pdf` and listing `https://health.ec.europa.eu/medical-devices-sector/new-regulations/guidance-mdcg-endorsed-documents-and-other-guidance_en`. The PDF identifies the document as endorsed by the Medical Device Coordination Group, states that it is not a European Commission document, and says its views are non-binding. Rights are `structure: citation_only`, `text: original`, and `clearance_ref: null`. Licence metadata SHALL state that no reuse licence is asserted for this source and that the module contains only citations and original summaries, not reproduced PDF text. Attribution SHALL say `Medical Device Coordination Group (MDCG), *MDCG 2019-16 rev.1*, July 2020. Source: <{source URL}>. Listing: <{listing URL}>. The source is not a European Commission publication; summaries are original Agent-IX text.` The guidance is non-binding; clauses are `recommended`. MDR clauses are `mandatory`.

Clause IDs are `<annex roman>-<section>` with subparagraphs in parentheses, e.g. `I-17.3`, `I-23.4(ab)`, `II-6.1(b)`. MDCG IDs are section identifiers without a prefix, e.g. `3.2`. IDs contain no slash. `mobile_platform` has values `yes` and `no`; only `I-17.3` uses it (`eq mobile_platform yes`). Other MDR clauses always bind. Device class is not a dimension because no in-scope clause depends on it.

GDPR clause IDs use the article and paragraph designators, retaining subparagraph letters in parentheses, e.g. `art-30(1)(a)`. `gdpr_role` has values `controller` and `processor`; `high_risk_processing` has values `yes` and `no`; and `article_30_records_applicability` has values `applies` and `exempt`. A responsible person supplies all three values. The module never infers them from product type, data type, risk score, or role. Health data may inform a person's assessment but does not determine `high_risk_processing`. For Article 30(5), the person sets `exempt` only after determining the organization employs fewer than 250 people and none of the statutory exceptions applies: processing is not occasional, is likely to result in risk to data-subject rights and freedoms, or includes special-category or criminal-conviction data. In every other case the person sets `applies`. If `article_30_records_applicability` is missing, Article 30(1) remains unresolved for a controller and not binding for a processor; 30(2) remains unresolved for a processor and not binding for a controller; and 30(3) and (4) remain unresolved for either role. If `gdpr_role` is also missing, Article 30(1) through (4) remain unresolved. If applicability is `exempt`, Article 30(1) through (4) are not binding. If it is `applies`, Article 30(1) applies to controllers, 30(2) applies to processors, and 30(3) and (4) apply to the records required under either role. The input is a classification of statutory applicability, not an accepted-risk disposition.

Articles 25 and 35 apply to controllers; Article 32 applies to both roles. Article 35 applies only when a person sets `high_risk_processing` to `yes` for a controller. Articles 25(3) and 32(3) are not clauses because they describe optional ways to demonstrate compliance. Article 35(3) and (4) are triggers used to inform the person's high-risk classification, not separate clauses. Articles 35(5) and (6) assign duties to supervisory authorities, Article 35(8) is conditional on adherence to an approved code, and Article 35(10) is an exception tied to an existing legal basis and prior impact assessment; these are explicit coverage limits because their actors or triggers are outside the selected dimensions. No tool decides the high-risk classification or accepts a DPIA's residual risk.

## MDR Clause Table

The table is normative for IDs, applicability and outputs. All outputs resolve in the catalog below. All clauses are mandatory.

| Clause ID | Applicability | Expected outputs |
|---|---|---|
| I-1 | always | risk-management-records |
| I-2 | always | risk-management-records |
| I-3 | always | risk-management-records |
| I-4 | always | risk-management-records |
| I-5 | always | risk-management-records |
| I-8 | always | risk-management-records |
| I-14.2(d) | always | it-requirements-statement, security-risk-records |
| I-17.1 | always | software-requirements, software-architecture, verification-records |
| I-17.2 | always | software-requirements, software-architecture, security-risk-records, verification-records |
| I-17.3 | eq mobile_platform yes | software-requirements, software-architecture, verification-records |
| I-17.4 | always | it-requirements-statement, security-risk-records |
| I-18.8 | always | security-risk-records, verification-records |
| I-23.4(ab) | always | it-requirements-statement |
| II-1.1 | always | software-requirements, software-architecture |
| II-4 | always | software-requirements, software-architecture, verification-records |
| II-5 | always | risk-management-records, software-requirements, verification-records, security-risk-records |
| II-6.1(b) | always | software-architecture, verification-records |

## GDPR Clause Table

The table is normative for clause IDs, force, applicability, and expected outputs. All listed clauses are mandatory. `all[...]` denotes the engine's `all` expression and each `eq` is an equality condition. For Article 32, no applicability expression means the clause applies to both roles.

| Clause ID | Applicability | Expected outputs |
|---|---|---|
| `art-25(1)` | `eq gdpr_role controller` | `privacy-by-default-settings`, `data-flow-model`, `software-architecture`, `security-risk-records` |
| `art-25(2)` | `eq gdpr_role controller` | `privacy-by-default-settings`, `data-flow-model` |
| `art-30(1)(a)` | `all[eq gdpr_role controller, eq article_30_records_applicability applies]` | `records-of-processing`, `data-flow-model` |
| `art-30(1)(b)` | `all[eq gdpr_role controller, eq article_30_records_applicability applies]` | `records-of-processing`, `data-flow-model` |
| `art-30(1)(c)` | `all[eq gdpr_role controller, eq article_30_records_applicability applies]` | `records-of-processing` |
| `art-30(1)(d)` | `all[eq gdpr_role controller, eq article_30_records_applicability applies]` | `records-of-processing`, `data-flow-model` |
| `art-30(1)(e)` | `all[eq gdpr_role controller, eq article_30_records_applicability applies]` | `records-of-processing`, `data-flow-model` |
| `art-30(1)(f)` | `all[eq gdpr_role controller, eq article_30_records_applicability applies]` | `records-of-processing`, `data-flow-model` |
| `art-30(1)(g)` | `all[eq gdpr_role controller, eq article_30_records_applicability applies]` | `records-of-processing`, `data-flow-model` |
| `art-30(2)(a)` | `all[eq gdpr_role processor, eq article_30_records_applicability applies]` | `records-of-processing`, `data-flow-model` |
| `art-30(2)(b)` | `all[eq gdpr_role processor, eq article_30_records_applicability applies]` | `records-of-processing`, `data-flow-model` |
| `art-30(2)(c)` | `all[eq gdpr_role processor, eq article_30_records_applicability applies]` | `records-of-processing`, `data-flow-model` |
| `art-30(2)(d)` | `all[eq gdpr_role processor, eq article_30_records_applicability applies]` | `records-of-processing`, `data-flow-model` |
| `art-30(3)` | `eq article_30_records_applicability applies` | `records-of-processing` |
| `art-30(4)` | `eq article_30_records_applicability applies` | `records-of-processing`, `written-procedure` |
| `art-32(1)(a)` | always | `security-risk-records`, `verification-records` |
| `art-32(1)(b)` | always | `security-risk-records`, `verification-records` |
| `art-32(1)(c)` | always | `security-risk-records`, `verification-records`, `backup-restore-record` |
| `art-32(1)(d)` | always | `security-risk-records`, `verification-records` |
| `art-32(2)` | always | `security-risk-records` |
| `art-32(4)` | always | `processing-access-control`, `written-procedure`, `training-record` |
| `art-35(1)` | `all[eq gdpr_role controller, eq high_risk_processing yes]` | `dpia`, `data-flow-model`, `security-risk-records` |
| `art-35(2)` | `all[eq gdpr_role controller, eq high_risk_processing yes]` | `dpia`, `data-flow-model` |
| `art-35(7)(a)` | `all[eq gdpr_role controller, eq high_risk_processing yes]` | `dpia`, `data-flow-model` |
| `art-35(7)(b)` | `all[eq gdpr_role controller, eq high_risk_processing yes]` | `dpia`, `security-risk-records` |
| `art-35(7)(c)` | `all[eq gdpr_role controller, eq high_risk_processing yes]` | `dpia`, `data-flow-model`, `privacy-by-default-settings` |
| `art-35(7)(d)` | `all[eq gdpr_role controller, eq high_risk_processing yes]` | `dpia`, `security-risk-records` |
| `art-35(9)` | `all[eq gdpr_role controller, eq high_risk_processing yes]` | `dpia` |
| `art-35(11)` | `all[eq gdpr_role controller, eq high_risk_processing yes]` | `dpia`, `data-flow-model`, `security-risk-records` |

Articles 25(3) and 32(3) are not clauses because they describe optional ways to demonstrate compliance. Article 30(5)'s exemption decision is represented by the person-supplied `article_30_records_applicability` value; a medical-product context or assumed health-data use is not enough to resolve it. Article 30(3) and (4) explicitly inherit this value because they concern records required under paragraphs 1 and 2. Article 35(3) and (4) are triggers rather than separate clauses; paragraphs (5) and (6) are supervisory-authority duties; paragraph (8) is conditional on a code-of-conduct circumstance not represented by the selected dimensions; paragraph (10) is an exception dependent on external legal-basis and prior-assessment facts. Those Article 35 paragraphs are identified as coverage limits and are not evaluated by this set. Any residual-risk decision associated with a DPIA remains with a named person.

GDPR output bindings state what produces each output. `records-of-processing` is produced by `dossier generate --doc records-of-processing` from the declared data-flow model, with explicit GAP lines where the model lacks a field; making the record available to a supervisory authority on request (Article 30(4)) is the controller's or processor's own procedure, so `art-30(4)` also names `written-procedure`. `privacy-by-default-settings` and `processing-access-control` have no toolchain producer: the customer supplies them, and the pack never marks them as produced. `processing-access-control` describes the product's processing system (who may process personal data, on whose instructions); the repository permission and branch-rule settings in `access-control` describe the development repository, so the GDPR set does not contain `access-control` and no GDPR clause names it. `art-32(1)(c)` also names `backup-restore-record`, the customer-owned evidence that backups are taken and restoration is checked, because the tool's records and test results do not show that restoration works. `dpia` is authored by people. For the Article 35 clauses, `dossier discharge` decides discharge: a fact on an approval-role clause needs an `approvalRef` that engineering-assurance verifies as an approval by the named role. The pack carries `approvalRoles` and does not check approvals itself.

## AI Act Set Design

The AI Act sets use authority `eu`, IDs `ai-act-2024-1689` and `ai-act-2024-1689-annex-iv`, and version `2026-07-27`, the EUR-Lex consolidated-text date consulted. Their official source is `https://eur-lex.europa.eu/eli/reg/2024/1689/2026-07-27/eng`; a later consolidated text is a new set version. Rights are `structure: citation_only`, `text: original`, and `clearance_ref: null`. Licence metadata states that EUR-Lex legal documents may be reused for commercial or non-commercial purposes unless otherwise specified and that the consolidated text is under CC BY 4.0 with source attribution and indication of changes. Attribution identifies the European Union, cites the exact official source, states that changes were made, and references `https://eur-lex.europa.eu/content/legal-notice/legal-notice.html?locale=en`. No Commission reuse terms for standards are inferred from this law-text licence.

AI Act clause IDs use `art-<article>` and Annex IV IDs use `IV-<section>(<letter>)` for lettered points or `IV-<section>` for unlettered points. The person supplies `ai_high_risk` (`yes` or `no`) and `ai_role` (`provider` or `deployer`); the tool never infers classification or role from the product. Provider clauses use `all[eq ai_high_risk yes, eq ai_role provider]`; Article 26 clauses use `all[eq ai_high_risk yes, eq ai_role deployer]`. Missing required values leave dependent clauses unresolved. A known role-incompatible clause is not binding. Each Annex IV point also has its own person-supplied applicability dimension `ai_annex_iv_<point>_applicable` (`yes` or `no`); its clause expression requires `yes` as well as high-risk provider context. A `no` value makes that point not binding, and a missing value leaves it unresolved. The person records whether the documentation item applies to the particular system from the conditions in the Annex IV table; the tool does not infer relevance or applicability. The high-risk classification under Article 6 is made by a person outside this module; these dimensions record that decision rather than decide it.

For the consolidated text dated 2026-07-27, as amended by Regulation (EU) 2026/1744, Article 113 applies Chapter III, Sections 1 to 3 from 2 December 2027 to systems that are high-risk under Article 6(2) and Annex III, and from 2 August 2028 to systems that are high-risk under Article 6(1) and Annex I, Section A. Articles 43, 47, 72 and 73 are outside those Sections, so Article 113 gives them no later date than the general one, 2 August 2026. They bind only for a high-risk system, and Article 6 makes no system high-risk before the two dates above; so these four duties take effect only from 2 December 2027 (Annex III) or 2 August 2028 (Annex I, Section A). None of the clauses applies to a system that is high-risk through a product in Section B of Annex I, such as machinery. Both sets record the dates with their systems and clauses, and the exceptions of Articles 2(2) and 111 (FR-022). The dates are reference metadata, not an evaluated applicability dimension; a later amendment or consolidation requires a new set version.

## AI Act High-Risk Obligations Table

This table is normative for IDs, force, applicability, and expected outputs. The provider set includes only the listed provider-facing obligations. Article 26 contains the selected deployer obligations. Other actors, provisions and unlisted articles are outside this set. Each clause summary uses original wording and does not reproduce source text.

| Clause ID | Coverage | Applicability | Force | Expected outputs |
|---|---|---|---|---|
| `art-9` | Risk-management process and review | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `risk-management-records` |
| `art-10` | Training, validation and testing data governance | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `data-lineage`, `verification-records` |
| `art-11` | Technical documentation prepared and maintained | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `model-description`, `software-architecture`, `verification-records` |
| `art-12` | Automatic event logging and traceability | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `event-logging-design` |
| `art-13` | Information and instructions enabling deployer use | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `model-description`, `written-procedure` |
| `art-14` | Human-oversight design and measures | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `human-oversight-design` |
| `art-15` | Accuracy, robustness and cybersecurity | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `verification-records`, `security-risk-records` |
| `art-16` | Provider duties for conformity, documentation, corrective action and cooperation | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `model-description`, `release-record`, `written-procedure` |
| `art-17` | Quality-management system | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `written-procedure`, `audit-trail` |
| `art-18` | Retention of provider documentation | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `model-description` |
| `art-19` | Automatically generated logs under provider control | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `event-logging-design` |
| `art-20` | Corrective action and authority notification | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `written-procedure` |
| `art-26` | Deployer use, oversight, monitoring and incident duties | `all[eq ai_high_risk yes, eq ai_role deployer]` | mandatory | `human-oversight-design`, `written-procedure`, `event-logging-design` |
| `art-43` | Conformity-assessment route | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `conformity-declaration`, `verification-records` |
| `art-47` | EU declaration of conformity | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `conformity-declaration` |
| `art-72` | Post-market monitoring system and plan | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `post-market-monitoring-plan`, `event-logging-design` |
| `art-73` | Serious-incident reporting | `all[eq ai_high_risk yes, eq ai_role provider]` | mandatory | `written-procedure` |

With `ai_high_risk=no`, every listed clause is `not_binding`; with `yes` and provider, provider clauses bind and Article 26 is `not_binding`; with `yes` and deployer, Article 26 binds and provider clauses are `not_binding`. A missing required dimension leaves dependent clauses unresolved. The set does not make a legal classification or conformity decision.

## AI Act Annex IV Table

This table is normative for every Annex IV point included. Each point has mandatory force when the person records it as applicable. Its applicability expression requires both provider/high-risk context and its own person-supplied point-applicability value. The Annex IV introduction limits the information to what applies to the relevant system; the condition column preserves that rule and each point's specific `where applicable` or `where relevant` qualifier. Each point declares at least one output from the catalog.

| Clause ID | Documentation element | Applicability condition | Applicability expression | Expected outputs |
|---|---|---|---|---|
| `IV-1(a)` | Intended purpose, provider identity and version lineage | As applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_1_a_applicable yes]` | `model-description` |
| `IV-1(b)` | Interactions with hardware, software and other systems | Where such interactions are applicable; as applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_1_b_applicable yes]` | `software-architecture` |
| `IV-1(c)` | Relevant software or firmware versions and update requirements | Relevant versions and update requirements for the system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_1_c_applicable yes]` | `model-description` |
| `IV-1(d)` | Forms in which the system is placed on the market or put into service | Forms used for the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_1_d_applicable yes]` | `model-description` |
| `IV-1(e)` | Hardware on which the system is intended to run | Hardware relevant to the system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_1_e_applicable yes]` | `software-architecture` |
| `IV-1(f)` | Product component illustrations, external features, markings and layout | Only where the AI system is a component of a product | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_1_f_applicable yes]` | `software-architecture` |
| `IV-1(g)` | Basic description of the deployer-facing interface | As applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_1_g_applicable yes]` | `model-description` |
| `IV-1(h)` | Instructions for use and applicable interface description | Interface description where applicable; as applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_1_h_applicable yes]` | `model-description`, `written-procedure` |
| `IV-2(a)` | Development methods and steps | Third-party or pre-trained tools where relevant; as applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_2_a_applicable yes]` | `software-architecture`, `verification-records` |
| `IV-2(b)` | Design specifications, logic, assumptions and classification choices | As applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_2_b_applicable yes]` | `model-description`, `software-architecture` |
| `IV-2(c)` | Architecture, component integration and computational resources | As applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_2_c_applicable yes]` | `software-architecture` |
| `IV-2(d)` | Data requirements, provenance, selection and preparation | Only where relevant to the system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_2_d_applicable yes]` | `data-lineage` |
| `IV-2(e)` | Human-oversight assessment and output-interpretation measures | Measures needed for the system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_2_e_applicable yes]` | `human-oversight-design` |
| `IV-2(f)` | Predetermined system changes and continuous-conformity measures | Only where predetermined changes apply | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_2_f_applicable yes]` | `release-record`, `verification-records` |
| `IV-2(g)` | Validation and test procedures, data, metrics, logs and reports | As applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_2_g_applicable yes]` | `verification-records` |
| `IV-2(h)` | Cybersecurity measures | As applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_2_h_applicable yes]` | `security-risk-records`, `verification-records` |
| `IV-3` | Capabilities, limitations, risks, oversight and input specifications | Specifications and measures applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_3_applicable yes]` | `model-description`, `human-oversight-design`, `security-risk-records` |
| `IV-4` | Suitability of performance metrics for the system | As applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_4_applicable yes]` | `verification-records` |
| `IV-5` | Risk-management system | As applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_5_applicable yes]` | `risk-management-records` |
| `IV-6` | Relevant lifecycle changes | Changes made by the provider through the system lifecycle | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_6_applicable yes]` | `release-record` |
| `IV-7` | Standards applied or solutions adopted | The harmonised standards applied, or the solutions adopted with other relevant standards | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_7_applicable yes]` | `model-description`, `verification-records` |
| `IV-8` | Copy of the EU declaration of conformity | Where the relevant declaration exists | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_8_applicable yes]` | `conformity-declaration` |
| `IV-9` | Post-market performance evaluation system and monitoring plan | As applicable to the relevant system | `all[eq ai_high_risk yes, eq ai_role provider, eq ai_annex_iv_9_applicable yes]` | `post-market-monitoring-plan` |

The `ai_annex_iv_<point>_applicable` dimensions are person-supplied yes/no values. Each point can therefore resolve independently to binding, not_binding, or unresolved without inferring system features. For `IV-7`, the set records the documentation category without naming, numbering, quoting, or paraphrasing any harmonised standard, standardisation-request deliverable, or other paywalled standard.

## Annex 11 Set Design

The Annex 11 set uses authority `eu`, ID `eu-gmp-annex-11`, and version `2011-01`. The source is EudraLex Volume 4, Annex 11 "Computerised Systems", the January 2011 revision published by the European Commission, which the Commission's Volume 4 page lists as the current Annex 11. The official document URL is `https://health.ec.europa.eu/document/download/8d305550-dd22-4dad-8463-2ddb4a1345f1_en?filename=annex11_01-2011_en.pdf` and the listing page is `https://health.ec.europa.eu/medicinal-products/eudralex/eudralex-volume-4_en`. The version string is the year and month of the revision in force. A draft revision of Annex 11 was published for stakeholder consultation in July 2025 with comments due 7 October 2025; it is a draft, not in force, and this set does not specify it. If the Commission adopts a revised Annex 11, the adopted text is a new set version named by its own revision date, and the `2011-01` set stays unchanged for systems still assessed against the 2011 text.

Rights are `structure: citation_only`, `text: original`, and `clearance_ref: null`. Licence metadata says exactly: `European Commission documents may be reused under the Commission reuse policy (Decision 2011/833/EU); the Commission legal notice (https://commission.europa.eu/legal-notice_en) licenses Commission content under CC BY 4.0 with attribution. The Annex 11 document carries no licence statement of its own. This set reproduces no Annex 11 text.` Attribution says `© European Union. Source: <{official document URL}>. Original summaries; changes made.` The set reproduces no Annex 11 sentence, so it does not depend on the reuse licence for any copied text.

Annex 11 is part of the EU GMP guidelines, which interpret the binding GMP requirements; its wording is "should". All clauses are therefore `recommended`. The module does not say whether a system complies with the underlying GMP law.

Clause IDs are the Annex 11 paragraph numbers: `1`, `2`, `3.1`, `4.3`, `12.4`, and `14(a)`. The Principle statement is not a clause. IDs contain no slash. The person supplies every applicability dimension; the tool never infers one from the product, the data, or a risk score. Dimensions each have values `yes` and `no`: `gmp_regulated_use` (the system is used in GMP-regulated activity), `third_party_supplier`, `custom_or_customised`, `data_exchange` (data exchanged electronically with other systems), `data_migration`, `manual_critical_entry`, `batch_release_records`, `electronic_signature_use`, `batch_certification_in_system`, `critical_process_support`, and `data_archived`. Every clause requires `eq gmp_regulated_use yes`; a clause with a second dimension requires `all[eq gmp_regulated_use yes, eq <dimension> yes]`. A `no` value makes the clause not binding; a missing value leaves it unresolved. The risk-scaled paragraphs carry `approvalRoles: [system-owner]`. Annex 11 paragraph 2 names the system owner, with the process owner, as the person responsible for the system, so these decisions are the system owner's. `dossier discharge` decides discharge: a fact on an approval-role clause needs a non-blank `approvalRef` that engineering-assurance verifies as a signed tag whose meaning equals an approval role. Whether a system, process, entry or datum is critical, and how the risk-scaled paragraphs (1, 3.2, 4.1, 4.3, 4.4, 6, 9, 12.2, 13, 16) are scaled, are human decisions the pack records but never makes.

## Annex 11 Clause Table

The table is normative for clause IDs, force, applicability and expected outputs. All clauses are `recommended`. `all[...]` denotes the engine's `all` expression, and `D` means the clause also requires `eq <dimension> yes`.

| Clause ID | Subject (original summary) | Applicability | Expected outputs |
|---|---|---|---|
| `1` | Risk management across the system lifecycle, covering patient safety, data integrity and product quality | gmp_regulated_use | `risk-management-records`, `written-procedure` |
| `2` | Close cooperation between all people involved, each with appropriate qualifications, access and responsibilities | gmp_regulated_use | `written-procedure`, `training-record` |
| `3.1` | Formal agreement with a third party that provides or supports the system | D third_party_supplier | `supplier-agreement` |
| `3.2` | Supplier competence and reliability weigh heavily in selection | D third_party_supplier | `supplier-assessment` |
| `3.3` | Documentation of off-the-shelf products is reviewed against user requirements | D third_party_supplier | `soup-list`, `supplier-assessment` |
| `3.4` | Inspectors can obtain the supplier's quality-system and audit information when they ask | D third_party_supplier | `supplier-assessment` |
| `4.1` | Validation documentation covers the lifecycle and is justified by risk | gmp_regulated_use | `system-validation`, `verification-records` |
| `4.2` | Validation documentation includes change-control and deviation records | gmp_regulated_use | `change-assurance-record`, `anomaly-list` |
| `4.3` | Current inventory of GMP systems; critical systems also have a system description | gmp_regulated_use | `system-inventory`, `software-architecture`, `data-flow-model` |
| `4.4` | Traceable user requirements based on GMP impact and risk | gmp_regulated_use | `software-requirements` |
| `4.5` | The system is developed under a quality management system and the supplier is assessed | D third_party_supplier | `supplier-assessment`, `written-procedure` |
| `4.6` | Custom or customised systems have formal assessment of quality and performance measures at each lifecycle stage | D custom_or_customised | `verification-records`, `system-validation` |
| `4.7` | Evidence of suitable test methods, scenarios, limits, error handling, and adequate test tools and environments | gmp_regulated_use | `verification-records`, `system-validation` |
| `4.8` | Data migrated to another format or system is checked for unchanged value and meaning | D data_migration | `verification-records`, `system-validation` |
| `5` | Electronic data exchange has built-in checks for correct and secure entry and processing | D data_exchange | `data-flow-model`, `verification-records` |
| `6` | Manually entered critical data has an additional accuracy check, with risk considered | D manual_critical_entry | `written-procedure`, `verification-records` |
| `7.1` | Data is protected physically and electronically, remains accessible, readable and accurate through retention | gmp_regulated_use | `access-control`, `signed-record`, `written-procedure` |
| `7.2` | Regular backups, with integrity, accuracy and restorability checked in validation and periodically | gmp_regulated_use | `backup-restore-record`, `written-procedure` |
| `8.1` | Clear printed copies of stored electronic data can be obtained | gmp_regulated_use | `record-export` |
| `8.2` | Batch-release supporting records can be printed showing whether data changed since first entry | D batch_release_records | `record-export`, `audit-trail` |
| `9` | A risk-based audit trail of GMP-relevant changes and deletions is considered; reasons are documented, and trails are readable and regularly reviewed | gmp_regulated_use | `audit-trail`, `approval-trail`, `written-procedure` |
| `10` | Changes and configuration changes only under a defined, controlled procedure | gmp_regulated_use | `change-assurance-record`, `baseline-record`, `written-procedure` |
| `11` | Periodic evaluation confirms the system stays validated and GMP-compliant | gmp_regulated_use | `periodic-evaluation-record` |
| `12.1` | Physical or logical controls limit access to authorised people | gmp_regulated_use | `system-access-control`, `written-procedure` |
| `12.2` | How strong the security controls are depends on how critical the system is | gmp_regulated_use | `security-risk-records`, `system-access-control` |
| `12.3` | Creating, changing and cancelling access authorisations is recorded | gmp_regulated_use | `access-control`, `signer-registry`, `audit-trail` |
| `12.4` | Systems record who entered, changed, confirmed or deleted data, with date and time | gmp_regulated_use | `audit-trail`, `approval-trail`, `signer-registry` |
| `13` | Incidents are reported and assessed; critical incidents get root cause and corrective and preventive action | gmp_regulated_use | `anomaly-list`, `written-procedure` |
| `14(a)` | Within the company an electronic signature has the same standing as a handwritten one | D electronic_signature_use | `signature-meaning`, `signer-registry`, `written-procedure` |
| `14(b)` | A signature stays bound to the record it signs and cannot be detached | D electronic_signature_use | `signed-record`, `approval-trail` |
| `14(c)` | A signature shows when it was applied | D electronic_signature_use | `signed-record`, `approval-trail` |
| `15` | A system used for batch certification lets only Qualified Persons certify and records who did | D batch_certification_in_system | `batch-certification-record`, `written-procedure` |
| `16` | Continuity arrangements for systems supporting critical processes, documented and tested | D critical_process_support | `business-continuity-plan` |
| `17` | Archived data is checked to be reachable, legible and intact, and retrieval is retested when equipment or programs change | D data_archived | `archive-verification-record`, `written-procedure` |

A clause whose expected outputs are all procedures is customer-owned: `2`, `3.1`, `3.2`, `3.4`, `4.5`, `7.2`, `11`, `15`, `16` and `17`.

## Annex 11 Clause Titles and Subjects

Each clause carries the title and subject tags below. They label the clause for readers and selection; no applicability expression reads them.

| Clause ID | Title | Subjects |
|---|---|---|
| `1` | Risk management | `risk` |
| `2` | Personnel | `personnel` |
| `3.1` | Supplier agreement | `suppliers` |
| `3.2` | Supplier competence | `suppliers` |
| `3.3` | Off-the-shelf product assessment | `suppliers` |
| `3.4` | Supplier information for inspectors | `suppliers` |
| `4.1` | Validation documentation | `validation` |
| `4.2` | Validation change and deviation records | `validation` |
| `4.3` | System inventory and description | `validation` |
| `4.4` | User requirements | `validation` |
| `4.5` | Development quality system | `validation` |
| `4.6` | Custom system assessment | `validation` |
| `4.7` | Testing evidence | `validation` |
| `4.8` | Data migration checks | `validation` |
| `5` | Data exchange checks | `data-exchange` |
| `6` | Accuracy checks | `data-accuracy` |
| `7.1` | Data protection and retention | `data-storage` |
| `7.2` | Backup and restore | `data-storage` |
| `8.1` | Printed copies | `printouts` |
| `8.2` | Release printouts and data changes | `printouts` |
| `9` | Audit trail | `audit-trail` |
| `10` | Change and configuration management | `change-control` |
| `11` | Periodic evaluation | `periodic-evaluation` |
| `12.1` | Access restriction | `security` |
| `12.2` | Security control extent | `security` |
| `12.3` | Access authorisation records | `security` |
| `12.4` | Operator identity records | `security` |
| `13` | Incident management | `incidents` |
| `14(a)` | Signature standing | `electronic-signature` |
| `14(b)` | Signature linking | `electronic-signature` |
| `14(c)` | Signature time | `electronic-signature` |
| `15` | Batch certification | `batch-certification` |
| `16` | Business continuity | `continuity` |
| `17` | Archiving | `archiving` |

## Annex 11 Output Bindings

Expected outputs that already exist in the US Health-Law Output Catalog (`audit-trail`, `approval-trail`, `signed-record`, `signature-meaning`, `signer-registry`, `access-control`, `system-validation`, `written-procedure`, `training-record`, `verification-records`, `risk-management-records`, `software-requirements`, `software-architecture`, `soup-list`, `security-risk-records`, `anomaly-list`) keep that catalog's kind and description exactly; their tool limits travel in the Annex 11 clause text (see Annex 11 Tool Limits). A binding below states the command that produces the output today; "customer-supplied" means no quoin, dossier, quire or engineering-assurance command produces it, and the person supplies it. The pack never marks a customer-supplied output as produced.

| Output | Producer command | Source and authoring | Limit stated |
|---|---|---|---|
| `audit-trail`, `approval-trail` | `engineering-assurance approval-trail` | Git history | Deleted tags are invisible; no reason-for-change field exists for every change, so paragraph 9 reasons stay a customer procedure |
| `signed-record`, `signature-meaning` | `engineering-assurance signature-verify`, `engineering-assurance approval-verify` | Signed commits and tags | The signing time is the signer's own claim, neither attested nor checked |
| `signer-registry` | none | Allowed-signers file the customer authors; read by `approval-trail` and `signature-verify` | It has no audit trail beyond git |
| `change-assurance-record` | `quoin change-assurance write-record` | Explicit inputs from the producer | Records attribution only; it does not establish authorisation |
| `baseline-record` | `quire validate` | Engineering-assurance `Baseline` artifact authored by a person and read by `release-verify` | A person decides its contents |
| `verification-records` | `quoin matrix`, `quoin evidence record` | Suite run results | Reports what ran; does not judge adequacy |
| `software-requirements`, `software-architecture`, `data-flow-model` | `quire validate` | Spec artifacts authored by people | None |
| `security-risk-records` | `quire validate` | Security artifacts authored by people | Risk acceptance is a person's decision |
| `risk-management-records` | `dossier risk-summary` | Safety artifacts authored by people | Risk acceptance is a person's decision |
| `soup-list` | `dossier soup report` | SBOM components | Supplier assessment stays with the customer |
| `anomaly-list` | `dossier anomaly check`, `dossier anomaly report` | Anomaly documents authored by people | Anomaly content is a person's assessment |
| `record-export` | `quoin matrix`, `engineering-assurance approval-trail`, `quoin evidence audit` | Retained records | No printout shows a record's change history since first entry |
| `system-validation` | none | Customer-supplied | No command produces validation evidence |
| `access-control` | none | Customer-supplied | No command reads repository permissions |
| `system-access-control` | none | Customer-supplied | No command reads or checks who may access the computerised system |
| `written-procedure`, `training-record` | none | Customer-supplied | The customer owns and supplies the record |
| `electricity-cybersecurity-report-profile`, `asset-inventory`, `security-monitoring-record`, `cyber-attack-information-record`, `supplier-security-evidence` | none | Customer-supplied | The entity owns the electricity submission and suppliers provide evidence; Dossier reports available evidence and gaps without judging adequacy |
| `backup-restore-record`, `business-continuity-plan` | none | Customer-supplied | The customer supplies the record; `quoin recovery-evidence` checks a signed recovery drill, and whether it is enough stays a person's decision |
| `supplier-agreement`, `supplier-assessment`, `system-inventory`, `periodic-evaluation-record`, `archive-verification-record`, `batch-certification-record` | none | Customer-supplied | No periodic evaluation, or archive re-verification after a signer or system change exists |

## Electricity Cybersecurity Network Code

The set `eu/electricity-cybersecurity-2024-1366@2026-05-19` holds selected paragraphs of Articles 26, 27, 28, 32, 33, 35 and 38 of Commission Delegated Regulation (EU) 2024/1366, in the EUR-Lex consolidation to 14 September 2025 with the corrigendum of 19 May 2026. [FR-029](./functional/FR-029-electricity-network-code.md) lists the clauses and the deadline of each. Clause IDs are `art-<article>(<paragraph>)`; `art-27(3)` is a point. The set uses person-supplied `entity_impact` (`high`, `critical`, `other`), `supplier_supports_perimeter` (`yes`, `no`), `critical_impact_processes` (`yes`, `no`), `provider_serves_critical_impact_process` (`yes`, `no`), and `procurement_scope` (`critical-impact-asset`, `high-impact-perimeter-asset`, `other`). Article 27(3) applies to critical-impact entities with critical-impact processes and high-impact entities that identify a provider serving a critical-impact process. Article 28(3) applies to critical-impact entities. Article 33(4) applies only to procurement for critical-impact assets of critical-impact entities, distinct from high-impact perimeter purchases. Articles 33(3) and 35(1) apply to high- or critical-impact entity procurement within one of those perimeters. Supplier security evidence is expected only for applicable supply-chain clauses.

Article 38 obliges a high-impact or critical-impact entity to report a reportable cyber-attack to its CSIRTs and its competent authority without undue delay and at most four hours after it knows that the incident is reportable. The clauses `art-38(3)` and `art-38(6)` carry the reports as `reportingObligations` for a reporting clock.

The `scope` member of the set names every paragraph of the Regulation that the set leaves out, with the reason. Among them are duties of an entity. The README and the description of the submission profile name each of these (FR-029).

The installed module ships `submissions/eu-electricity-cybersecurity.yaml`, a submission profile that selects registered risk-management, threat-model and verification-report documents and lists information the entity supplies, including security controls, component inventory/SBOM and vulnerability evidence for applicable suppliers. It produces a package with applicability and missing-evidence gaps; it is not a legal or adequacy decision. The profile is included in the staged npm package.

## UNECE Vehicle Cybersecurity and Software Updates

The module declares `unece/vehicle-cybersecurity-r155@2025-01-10-data2`, using UN Regulation No. 155 as published in OJ L 2025/5, and `unece/vehicle-software-updates-r156@2026-06-04-data2`, using the R156 01 series effective on 4 June 2026. R155 7.3.3–7.3.4 summaries include the Annex 5 Part A threat, vulnerability and attack-method baseline and relevant Part B vehicle mitigations and Part C mitigations for areas outside vehicles. If a Part B or C measure is not relevant or not sufficient for an identified risk, another appropriate mitigation is implemented. For M, N and O approvals first issued before 1 July 2024, L approvals first issued before 1 July 2029, and each extension, a technically infeasible Part B or C measure requires another appropriate mitigation and provision of the technical-feasibility assessment to the approval authority. R155 7.4.1 reports have a minimum annual cadence and are more frequent when relevant. R156 source metadata identifies base text ECE/TRANS/WP.29/2020/80 and its 9 March 2021 Official Journal publication, alongside the 01-series amendment and depositary notice. Its §7.1.2.5 summary and update evidence include confirmation of safe and secure execution. The pack maps these duties to threat-model, security-controls, vulnerability/anomaly and verification evidence; the manufacturer supplies CSMS governance and actual authority reports.

The R155 set also holds the retention duty of 3.3; the lifecycle phases, each point of 7.2.2.2 as a clause of its own, mitigation in a reasonable timeframe, continual monitoring and supplier dependencies of 7.2.2.1 to 7.2.2.5; and the certificate, supplier risks, aftermarket environments, testing, detection, monitoring support, forensic data and cryptographic modules of 7.3.1, 7.3.2 and 7.3.5 to 7.3.8. A person declares with `r155_aftermarket_environment_provided` whether 7.3.5 applies.

The R156 set holds the retention duty of 3.7, all processes of 7.1.1, all records of 7.1.2, update security in 7.1.3 and 7.2.1.1, and the over-the-air rules of 7.1.5 and 7.2.2. A person declares with `r156_vehicle_type_has_rxswin` whether 7.1.1.4 and 7.1.1.5 apply and with `r156_over_the_air_updates` whether 7.1.5 and 7.2.2 apply. The clauses added to this version were read in the base text. The numbers and quoted words of section 7 were checked against the test forms of Japan's approval authority, which hold the text of the 01 series, and not against the amending document.

R156 separately maps the 01-series RXSWIN assignment process in 7.1.1.3; update configuration, auditable register and update description records in 7.1.2.2, 7.1.2.3 and 7.1.2.5; the restriction in 7.1.4 for already registered vehicles approved to the 01 series; and RXSWIN identity, readability and protection in 7.2.1.2. The 7.1.4 applicability context is separate from the general assignment process. DOS-REL can receive an Engineering Assurance `--release-verify` result; the manufacturer supplies the vehicle-specific link among a verified repository release, vehicle type, RXSWIN or declared software versions, and update artifacts. The versioned source cites the UNECE amendment text and the UN depositary notification confirming its 4 June 2026 entry into force. Both Regulations use separate person-supplied scope declarations; the tool reports unresolved applicability and evidence gaps and does not make approval or conformity decisions.

## Reporting Deadlines

Five sets carry `reportingObligations` for a reporting clock: the AI Act and R155 sets on existing clauses, and three additional sets. [FR-034](./functional/FR-034-reporting-deadlines.md) has every rule with its start event, period and recipient. Every clause carrying a reporting obligation in the three additional sets expects only the output `written-procedure`:

| Set | Clauses | Applicability | Rights |
|---|---|---|---|
| `eu/dora-2022-2554@2022-12-27-data2` | Article 19(3) and 19(4), points (a) to (c); the other clauses are in FR-040 | always | EUR-Lex legal documents may be reused unless otherwise specified |
| `eu/mdr-2017-745-vigilance@2026-07-19` | Articles 87(3) to (6), 87(8), 89(5) and 89(8) | always | as the MDR set |
| `unece/vehicle-cybersecurity-r155-notices@2025-01-10` | Paragraphs 6.9, 6.10 and 8.1 | `eq r155_vehicle_in_scope yes` | as the R155 set |

A person decides whether the law applies and selects the set. The pack does not compute a date.

## Annex 11 Tool Limits

Descriptions of names shared with the US Health-Law Output Catalog are canonical and cannot carry Annex 11 limits. For each shared output that has a limit other than `None` in the Annex 11 Output Bindings table, whether or not a command produces it, the limit travels in the `text` of every Annex 11 clause whose expected outputs include that output, as a closing sentence beginning "Tool limit:". A clause binding several such outputs ends with each distinct sentence once. Names used only by Annex 11 carry their limit in their own catalog description.

| Output | Tool limit sentence |
|---|---|
| `audit-trail`, `approval-trail` | Tool limit: deleted tags are invisible, and no reason-for-change field exists for every change. |
| `signed-record`, `signature-meaning` | Tool limit: the signing time is the signer's own claim, neither attested nor checked. |
| `signer-registry` | Tool limit: the allowed-signers registry has no audit trail beyond git. |
| `verification-records` | Tool limit: the matrix and evidence report what ran and do not judge whether it is adequate. |
| `risk-management-records`, `security-risk-records` | Tool limit: accepting a risk is a person's decision. |
| `soup-list` | Tool limit: assessing the supplier stays with the customer. |
| `anomaly-list` | Tool limit: an anomaly's content is a person's assessment. |
| `system-validation` | Tool limit: no command produces validation evidence; the customer supplies it. |
| `access-control` | Tool limit: no command reads repository permissions; the customer supplies them. |
| `written-procedure`, `training-record` | Tool limit: the customer owns and supplies this record. |

## Security-Analysis Skill Disposition

For PLAT-1628, retain `skills/spec-security-analysis/references/gdpr/ChII-Principles.md`, `ChIII-DataSubjectRights.md`, and `ChV-DataTransfers.md` as clearly labeled untyped context until future clause sets cover those chapters. Do not delete their summaries or treat them as evaluated clauses. Modify `skills/spec-security-analysis/references/gdpr/ChIV-ControllerProcessor.md` to replace the covered Article 25, 30, 32, and 35 summaries with links to `eu/gdpr-2016-679@2016-05-04`. Modify `skills/spec-security-analysis/references/gdpr/index.md`, `skills/spec-security-analysis/SKILL.md`, and `skills/spec-security-analysis/references/standards-index.md` to link the set and state the uncovered-topic boundary. These are the complete affected Quoin files; no other GDPR reference files are to be deleted or modified for this set.

## MDCG Companion Table

The pack includes only the substantive software and cybersecurity sections 2.1–2.6, 3.1–3.8, 4.1–4.3, and 5.1–5.2 from the official table of contents. Section 1 (introduction and abbreviations), section 6 (other Union legislation and guidance), and Annexes I–IV are outside this set; the annex material that identifies standards is excluded. Subsections 2.6.1–2.6.3 are included within section 2.6, not separate clause IDs. Every included section is recommended, not mandatory. The source table of contents contains no section 5.3.

| MDCG ID | Expected outputs |
|---|---|
| 2.1 | risk-management-records, security-risk-records |
| 2.2 | security-risk-records |
| 2.3 | it-requirements-statement, security-risk-records |
| 2.4 | security-risk-records |
| 2.5 | it-requirements-statement, security-risk-records |
| 2.6 | it-requirements-statement, security-risk-records |
| 3.1 | security-risk-records |
| 3.2 | security-risk-records |
| 3.3 | security-risk-records, software-architecture |
| 3.4 | security-risk-records, software-requirements |
| 3.5 | security-risk-records, verification-records |
| 3.6 | it-requirements-statement |
| 3.7 | verification-records |
| 3.8 | anomaly-list, release-record, security-risk-records, soup-list |
| 4.1 | it-requirements-statement |
| 4.2 | it-requirements-statement |
| 4.3 | it-requirements-statement |
| 5.1 | security-risk-records, soup-list, written-procedure |
| 5.2 | written-procedure |

## EU Pack Output Catalog

The same artifact has the same name, kind and description in every EU-law set. Each set declares only its used subset. For names shared with the US pack, the canonical definition is the PLAT-1422 US Health-Law Output Catalog in its `spec/spec.md`; the EU contract test loads that file as a test-only dependency and compares every shared name and both fields. It does not keep a copied fixture or hand-maintained list of shared names.

| Name | Kind | Description |
|---|---|---|
| risk-management-records | record | `spec-objects-safety` `hazard` and `failure_mode` artifacts; the package consumer's `risk-summary`. |
| software-requirements | record | Requirements authored with the `spec-artifacts-iso` StR, FR, and NFR archetypes. |
| software-architecture | record | `spec-objects-architecture` `part`, `port`, `connection`, and `allocation` artifacts; ADR artifacts from `spec-artifacts-process`. |
| verification-records | record | `quire matrix` / `quoin matrix` results and `quoin evidence record`. |
| soup-list | record | Software of unknown provenance (SOUP) report produced by the package consumer's `soup report`. No accepted evidence: only the output of the command proves this, and this set names no evidence record kind for it yet. |
| security-risk-records | record | `spec-objects-security` threat, risk, and control records. |
| anomaly-list | record | Unresolved anomalies reported by the package consumer's `anomaly report`. No accepted evidence: only the output of the command proves this, and this set names no evidence record kind for it yet. |
| release-record | record | Release evidence snapshot produced by the package consumer's `release snapshot`. No accepted evidence: only the output of the command proves this, and this set names no evidence record kind for it yet. |
| machinery-field-traceability | record | Manufacturer-supplied identification of installed safety software and records of interventions and relevant uploads on deployed machinery. |
| machinery-technical-file | document | Manufacturer-supplied technical documentation of the machinery or related product; no toolchain producer. |
| machinery-instructions | document | Manufacturer-supplied instructions for use and safety information; no toolchain producer. |
| machinery-marking-record | record | Manufacturer-supplied evidence of the identification, contact details and CE marking on the product. |
| machinery-conformity-assessment-record | record | Manufacturer-supplied record of the conformity assessment procedure, with the notified body certificate where one is required. |
| machinery-post-market-record | record | Manufacturer-supplied record of sample tests, complaints, corrective actions, notices to authorities and supply chain contacts. |
| it-requirements-statement | document | Customer-supplied statement of minimum hardware, network and IT-security requirements for instructions for use; no toolchain producer. |
| written-procedure | procedure | Customer-owned written procedure. |
| signed-record | record | Signed commits and tags verified by the `signature-verify` capability. No accepted evidence: only a check of the signatures or approvals proves this, and this set names no evidence record kind for it yet. |
| audit-trail | record | Git history and signed-approval history produced by the `approval-trail` capability for the record. No accepted evidence: only a check of the signatures or approvals proves this, and this set names no evidence record kind for it yet. |
| signer-registry | record | Allowed-signers mapping from signing key to named person, read by the `approval-trail` capability. No accepted evidence: only a check of the signatures or approvals proves this, and this set names no evidence record kind for it yet. |
| signature-meaning | record | The `Signed-off-meaning:` trailer verified by the `approval-verify` capability. No accepted evidence: only a check of the signatures or approvals proves this, and this set names no evidence record kind for it yet. |
| fda-certification-record | record | Evidence that the electronic-signature certification was submitted to FDA. |
| approval-trail | record | Signed approval history for a record produced by the `approval-trail` capability. No accepted evidence: only a check of the signatures or approvals proves this, and this set names no evidence record kind for it yet. |
| access-control | record | Repository permission and branch-rule settings, in a file that a person at the customer exported or wrote down. |
| processing-access-control | record | `spec-objects-security` `security.role` and `security.permission` records the customer authors for the personal-data processing system, or customer-supplied evidence of who may process personal data and on whose instructions; the clause set defines no producer. |
| system-access-control | record | `spec-objects-security` `security.role` and `security.permission` records the customer authors for the computerised system, or customer-supplied evidence of who may access it; no quoin, quire or engineering-assurance command produces it. |
| system-validation | record | Validation evidence for the toolchain's intended use. |
| training-record | procedure | Customer-owned training record. |
| data-flow-model | record | Architecture connections with their declared data flows and classifications. |
| records-of-processing | record | Controller or processor record of processing activities derived from the declared data-flow model. No accepted evidence: only the record derived from that model proves this, and this set names no evidence record kind for it yet. |
| dpia | document | Product-specific data protection impact assessment authored by people, with any residual-risk acceptance recorded by a named approver. |
| privacy-by-default-settings | record | Customer-supplied record of declared default processing settings and data-minimisation choices; no toolchain producer. |
| data-lineage | record | Customer-supplied record of provenance, selection, preparation and transformations for data used by the AI system; no toolchain producer. |
| model-description | document | Customer-supplied original description of AI system purpose, version, behavior, limits and use; no toolchain producer. |
| event-logging-design | record | Customer-supplied record of declared events, retention and access controls for AI system logs; no toolchain producer. |
| human-oversight-design | record | Customer-supplied record of human oversight roles, measures, competence and output-interpretation controls; no toolchain producer. |
| post-market-monitoring-plan | document | Customer-supplied provider plan and evidence for post-market performance monitoring; no toolchain producer. |
| conformity-declaration | document | Customer-supplied EU declaration of conformity and its controlled reference; no toolchain producer. |
| type-approval-record | document | Customer-supplied approval document, such as a certificate of compliance or the documentation package of an application, and where it is kept; no toolchain producer. |
| supplier-agreement | procedure | Customer-owned formal agreement with a third party that provides or supports a computerised system; no quoin, quire or engineering-assurance command produces it. |
| supplier-assessment | procedure | Customer-owned assessment of a supplier's competence, quality system and audit information; no quoin, quire or engineering-assurance command produces it. |
| electricity-cybersecurity-report-profile | document | Customer-owned report content on electricity cybersecurity applicability, evidence and gaps; Quoin packages declared items but does not decide legal applicability or accept risk. |
| supplier-security-evidence | record | Supplier-provided evidence for entity assessment of cybersecurity specifications, supplier access, lifecycle security, updates and auditability; it does not itself establish compliance. |
| asset-inventory | record | Customer-owned inventory of the high-impact and critical-impact assets, kept apart from the risk assessment report; no quoin, quire or engineering-assurance command produces it. |
| security-monitoring-record | record | Customer-owned record of security logs, monitoring and analysis for the perimeters; it names the managed security service providers used and the single point of contact. |
| cyber-attack-information-record | record | Customer-owned record of information shared on a cyber-attack or cyber threat; it gives the classification, the time from which a deadline ran, the time of submission, the recipients and the marking. |
| continuity-policy | procedure | Customer-owned ICT business continuity policy. |
| backup-restore-evidence | record | Customer-owned backup, restoration and recovery evidence. |
| continuity-test-evidence | record | Customer-owned continuity test results, deficiencies and actions. |
| continuity-plan | document | Customer-owned ICT business continuity, response and recovery plans. |
| business-impact-analysis | document | Customer-owned analysis of the business impact of severe ICT disruption. |
| ict-risk-framework | document | Customer-owned ICT risk management framework, with its strategies, policies, procedures and protocols. |
| ict-governance-record | record | Customer-owned record of management body decisions, oversight, assigned roles and reports on ICT risk. |
| ict-risk-review-record | record | Customer-owned record of reviews of the ICT risk management framework, the lessons used and the changes made. |
| ict-risk-assessment-record | record | Customer-owned record of ICT risk assessments, threats, vulnerabilities and risk scenarios. |
| ict-audit-record | record | Customer-owned record of internal ICT audits, their findings and the follow-up. |
| ict-asset-register | record | Customer-owned register of ICT supported functions, information assets, ICT assets and their dependencies. |
| ict-security-control-evidence | record | Customer-owned evidence that ICT security, monitoring, detection and change controls operate. |
| ict-incident-record | record | Customer-owned record of ICT-related incidents and cyber threats, with classification, impact, root cause and review. |
| resilience-test-programme | document | Customer-owned digital operational resilience testing programme and test scope. |
| resilience-test-record | record | Customer-owned record of resilience tests, testers, findings, remediation and validation. |
| ict-third-party-strategy | document | Customer-owned strategy and policy on ICT third-party risk. |
| ict-third-party-register | record | Customer-owned register of information on contracts for ICT services and the yearly report on it. |
| ict-third-party-assessment | record | Customer-owned assessment of ICT third-party service providers, contracts and concentration risk, with audits of providers. |
| ict-third-party-contract | document | Customer-owned contract for ICT services with its required terms. |
| ict-exit-plan | document | Customer-owned exit strategy, exit plan and transition plan for ICT services. |
| system-inventory | procedure | Customer-owned inventory of GMP-relevant computerised systems and their functionality; no quoin, quire or engineering-assurance command produces it. |
| backup-restore-record | procedure | Customer-owned evidence that backups are taken and restoration is checked; no quoin, quire or engineering-assurance command produces it. |
| periodic-evaluation-record | procedure | Customer-owned periodic evaluation of a system's validated and compliant state; no quoin, quire or engineering-assurance command produces it. |
| business-continuity-plan | procedure | Customer-owned documented and tested continuity arrangements for a critical process; no quoin, quire or engineering-assurance command produces it. |
| archive-verification-record | procedure | Customer-owned check of archived data for accessibility, readability and integrity; no quoin, quire or engineering-assurance command produces it. |
| batch-certification-record | procedure | Customer-owned record of who certified batch release and their authority; no quoin, quire or engineering-assurance command produces it. |
| change-assurance-record | record | Change-assurance record written by `quoin change-assurance write-record`, addressed by record id and revision; attribution only, it does not establish authorisation. No accepted evidence: only the output of the command proves this, and this set names no evidence record kind for it yet. |
| baseline-record | record | Engineering-assurance Baseline document naming configuration items by repository path at one git commit; a person decides its contents. No accepted evidence: no record type holds a Baseline document, so none can be checked yet. |
| record-export | record | Human-readable rendering of retained records from `quoin matrix`, `engineering-assurance approval-trail` and `quoin evidence audit`; it does not show a record's change history since first entry. No accepted evidence: only the output of the command proves this, and this set names no evidence record kind for it yet. |

`tests/corpus/` is synthetic; every synthetic ID and evidence reference uses `example.invalid`, and discharge facts are written to a temporary store.

### EU Output Producers

An output whose evidence is a retained record in the quoin evidence store carries `producers` in the catalog entry of every set that declares it: a non-empty list of retained kinds of the evidence store. This pack uses the family kinds `run`, `scan`, `mock-inspection`, `analysis-report`, `scenario` and `customer-artifact`, and `repository-record:<type>` for a typed record of the repository, with the `type` that the record states. An output without `producers` states the reason in its description after `No accepted evidence:` (FR-006). `dossier discharge` resolves an `evidenceRefs` entry against this list. A shared name carries the same kind, description and `producers` as in the US Health-Law Output Catalog.

| Name | Producers | Evidence |
|---|---|---|
| verification-records | run | `quoin evidence record` run records of test suites. |
| machinery-field-traceability | customer-artifact | Record that the manufacturer supplies as the customer; no command makes it. |
| machinery-technical-file | customer-artifact | Document or record that the manufacturer supplies as the customer; no command makes it. |
| machinery-instructions | customer-artifact | Document or record that the manufacturer supplies as the customer; no command makes it. |
| machinery-marking-record | customer-artifact | Document or record that the manufacturer supplies as the customer; no command makes it. |
| machinery-conformity-assessment-record | customer-artifact | Document or record that the manufacturer supplies as the customer; no command makes it. |
| machinery-post-market-record | customer-artifact | Document or record that the manufacturer supplies as the customer; no command makes it. |
| it-requirements-statement | customer-artifact | Document or record that the customer supplies; no command makes it. |
| written-procedure | customer-artifact | Procedure or record that the customer owns and supplies; no command makes it. |
| access-control | customer-artifact | Document or record that the customer supplies; no command makes it. |
| processing-access-control | customer-artifact | Document or record that the customer supplies; no command makes it. |
| system-access-control | customer-artifact | Document or record that the customer supplies; no command makes it. |
| system-validation | customer-artifact | Document or record that the customer supplies; no command makes it. |
| fda-certification-record | customer-artifact | Document or record that the customer supplies; no command makes it. |
| training-record | customer-artifact | Procedure or record that the customer owns and supplies; no command makes it. |
| dpia | customer-artifact | Document or record that the customer supplies; no command makes it. |
| privacy-by-default-settings | customer-artifact | Document or record that the customer supplies; no command makes it. |
| data-lineage | customer-artifact | Document or record that the customer supplies; no command makes it. |
| model-description | customer-artifact | Document or record that the customer supplies; no command makes it. |
| event-logging-design | customer-artifact | Document or record that the customer supplies; no command makes it. |
| human-oversight-design | customer-artifact | Document or record that the customer supplies; no command makes it. |
| post-market-monitoring-plan | customer-artifact | Document or record that the customer supplies; no command makes it. |
| conformity-declaration | customer-artifact | Document or record that the customer supplies; no command makes it. |
| type-approval-record | customer-artifact | Document or record that the customer supplies; no command makes it. |
| supplier-agreement | customer-artifact | Procedure or record that the customer owns and supplies; no command makes it. |
| supplier-assessment | customer-artifact | Procedure or record that the customer owns and supplies; no command makes it. |
| electricity-cybersecurity-report-profile | customer-artifact | Document or record that the customer supplies; no command makes it. |
| supplier-security-evidence | customer-artifact | Document or record that the supplier gives to the customer; no command makes it. |
| asset-inventory | customer-artifact | Document or record that the customer supplies; no command makes it. |
| security-monitoring-record | customer-artifact | Document or record that the customer supplies; no command makes it. |
| cyber-attack-information-record | customer-artifact | Document or record that the customer supplies; no command makes it. |
| continuity-policy | customer-artifact | Procedure or record that the customer owns and supplies; no command makes it. |
| backup-restore-evidence | customer-artifact | Document or record that the customer supplies; no command makes it. |
| continuity-test-evidence | customer-artifact | Document or record that the customer supplies; no command makes it. |
| continuity-plan | customer-artifact | Document or record that the customer supplies; no command makes it. |
| business-impact-analysis | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-risk-framework | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-governance-record | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-risk-review-record | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-risk-assessment-record | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-audit-record | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-asset-register | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-security-control-evidence | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-incident-record | customer-artifact | Document or record that the customer supplies; no command makes it. |
| resilience-test-programme | customer-artifact | Document or record that the customer supplies; no command makes it. |
| resilience-test-record | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-third-party-strategy | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-third-party-register | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-third-party-assessment | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-third-party-contract | customer-artifact | Document or record that the customer supplies; no command makes it. |
| ict-exit-plan | customer-artifact | Document or record that the customer supplies; no command makes it. |
| system-inventory | customer-artifact | Procedure or record that the customer owns and supplies; no command makes it. |
| backup-restore-record | customer-artifact | Procedure or record that the customer owns and supplies; no command makes it. |
| periodic-evaluation-record | customer-artifact | Procedure or record that the customer owns and supplies; no command makes it. |
| business-continuity-plan | customer-artifact | Procedure or record that the customer owns and supplies; no command makes it. |
| archive-verification-record | customer-artifact | Procedure or record that the customer owns and supplies; no command makes it. |
| batch-certification-record | customer-artifact | Procedure or record that the customer owns and supplies; no command makes it. |
| risk-management-records | repository-record:hazard, repository-record:failure_mode | A typed record of the repository, cited at its commit; its content is not judged. |
| software-requirements | repository-record:FR, repository-record:NFR, repository-record:StR | A typed record of the repository, cited at its commit; its content is not judged. |
| software-architecture | repository-record:part, repository-record:port, repository-record:connection, repository-record:allocation, repository-record:ADR | A typed record of the repository, cited at its commit; its content is not judged. |
| security-risk-records | repository-record:threat, repository-record:risk, repository-record:control | A typed record of the repository, cited at its commit; its content is not judged. |
| data-flow-model | repository-record:connection | A typed record of the repository, cited at its commit; its content is not judged. |

## Customer-Owned Obligations

A clause whose expected outputs are all procedures is customer-owned and requires a delegated disposition with an owner, rationale and customer approval reference, never a direct fact. The inventory is exhaustive:

| Clause set | Clause ID | Expected outputs |
|---|---|---|
| ai-act-2024-1689 | art-20 | written-procedure |
| ai-act-2024-1689 | art-73 | written-procedure |
| mdcg-2019-16 | 5.2 | written-procedure |
| electricity-cybersecurity-2024-1366 | art-33(3) | written-procedure |
| electricity-cybersecurity-2024-1366 | art-35(1) | supplier-assessment |
| eu-gmp-annex-11 | 2 | written-procedure, training-record |
| eu-gmp-annex-11 | 3.1 | supplier-agreement |
| eu-gmp-annex-11 | 3.2 | supplier-assessment |
| eu-gmp-annex-11 | 3.4 | supplier-assessment |
| eu-gmp-annex-11 | 4.5 | supplier-assessment, written-procedure |
| eu-gmp-annex-11 | 7.2 | backup-restore-record, written-procedure |
| eu-gmp-annex-11 | 11 | periodic-evaluation-record |
| eu-gmp-annex-11 | 15 | batch-certification-record, written-procedure |
| eu-gmp-annex-11 | 16 | business-continuity-plan |
| eu-gmp-annex-11 | 17 | archive-verification-record, written-procedure |
| machinery-2023-1230 | art-10(10) | written-procedure |
| dora-2022-2554 | art-9(4)(a) | written-procedure |
| dora-2022-2554 | art-9(4)(f) | written-procedure |
| dora-2022-2554 | art-11(1) | continuity-policy |
| dora-2022-2554 | art-13(6) | training-record |
| dora-2022-2554 | art-14(1) | written-procedure |
| dora-2022-2554 | art-14(2) | written-procedure |
| dora-2022-2554 | art-17(1) | written-procedure |
| dora-2022-2554 | art-19(1) | written-procedure |
| dora-2022-2554 | art-19(3) | written-procedure |
| dora-2022-2554 | art-19(4)(a) | written-procedure |
| dora-2022-2554 | art-19(4)(b) | written-procedure |
| dora-2022-2554 | art-19(4)(c) | written-procedure |
| mdr-2017-745-vigilance | art-87(3) | written-procedure |
| mdr-2017-745-vigilance | art-87(4) | written-procedure |
| mdr-2017-745-vigilance | art-87(5) | written-procedure |
| mdr-2017-745-vigilance | art-87(6) | written-procedure |
| mdr-2017-745-vigilance | art-87(8) | written-procedure |
| mdr-2017-745-vigilance | art-89(5) | written-procedure |
| mdr-2017-745-vigilance | art-89(8) | written-procedure |
| vehicle-cybersecurity-r155 | 7.2.2.1 | written-procedure |
| vehicle-cybersecurity-r155 | 7.2.2.2(a) | written-procedure |
| vehicle-cybersecurity-r155 | 7.2.2.2(g) | written-procedure |
| vehicle-cybersecurity-r155 | 7.2.2.2(h) | written-procedure |
| vehicle-cybersecurity-r155 | 7.2.2.3 | written-procedure |
| vehicle-cybersecurity-r155 | 7.2.2.4 | written-procedure |
| vehicle-cybersecurity-r155 | 7.2.2.5 | written-procedure |
| vehicle-software-updates-r156 | 7.1.1.1 | written-procedure |
| vehicle-software-updates-r156 | 7.1.1.4 | written-procedure |
| vehicle-software-updates-r156 | 7.1.1.6 | written-procedure |
| vehicle-software-updates-r156 | 7.1.1.7 | written-procedure |
| vehicle-software-updates-r156 | 7.1.1.9 | written-procedure |
| vehicle-software-updates-r156 | 7.1.1.10 | written-procedure |
| vehicle-software-updates-r156 | 7.1.1.11 | written-procedure |
| vehicle-software-updates-r156 | 7.1.1.12 | written-procedure |
| vehicle-software-updates-r156 | 7.1.1.13 | written-procedure |
| vehicle-software-updates-r156 | 7.1.2.1 | written-procedure |
| vehicle-software-updates-r156 | 7.1.5.2 | written-procedure |
| vehicle-cybersecurity-r155-notices | 6.9 | written-procedure |
| vehicle-cybersecurity-r155-notices | 6.10 | written-procedure |
| vehicle-cybersecurity-r155-notices | 8.1 | written-procedure |

## Requirements Architecture

FR-001 through FR-015 define module home, rights, MDR, MDCG and GDPR clauses and applicability, catalog, customer-owned obligations, skill mapping, and corpus. FR-016 through FR-022 define the AI Act sets, provider/deployer obligations, Annex IV table, human decision evidence and application dates. NFR-001 defines the general licensing and standards boundary; NFR-002 defines the GDPR-specific source and original-expression boundary; NFR-003 defines the AI Act source and standards boundary. FR-023 through FR-028 define the Annex 11 set, its clause table and applicability, output bindings, corpus discharge and human decisions; NFR-004 defines the Annex 11 source and rights boundary. FR-029 defines the electricity network code set and submission profile. FR-030 defines the machinery set on software, control systems, technical documentation and conformity, and its submission profile. FR-031 defines the MDR Annex II and III technical documentation index. FR-032 defines the UNECE R155 and R156 clause sets and submission profile. FR-034 defines the reporting deadlines of DORA, the AI Act, the MDR and R155. FR-035 requires the submission profiles to show the recorded incidents. FR-036 names the generated security risk assessment in the MDR software profile. FR-037 states the MDR transition of Article 120. FR-038 requires the README usage commands to run as written. FR-039 lists the clauses that name the kind of evidence and the facts that they need. FR-040 defines the coverage and inputs of the DORA set. StR-001 records the manufacturer's need for reviewable evidence; US-001 describes the human review outcome. All functional requirements trace to US-001.

Dependency graph (an edge A → B means A depends on B): FR-003 → FR-001, FR-002, FR-006; FR-004 → FR-003; FR-005 → FR-001, FR-002, FR-003, FR-006; FR-006 → FR-001; FR-007 → FR-006; FR-008 → FR-001, FR-003, FR-004, FR-005, FR-006, FR-007; FR-009 → FR-001, FR-002, FR-006; FR-010 → FR-009; FR-011 → FR-010; FR-012 → FR-010, FR-011; FR-013 → FR-010, FR-011; FR-015 → FR-009, FR-010; FR-016 → FR-001, FR-002; FR-017 → FR-016, FR-006; FR-018 → FR-016, FR-006; FR-019 → FR-017, FR-018; FR-020 → FR-017, FR-018; FR-022 → FR-016. NFR-001 constrains FR-001 through FR-022 and FR-029 through FR-032, FR-034 through FR-040; NFR-002 constrains FR-009 through FR-015; NFR-003 constrains FR-016 through FR-022. FR-023 → FR-001, FR-002; FR-024 → FR-023, FR-006; FR-025 → FR-024, FR-006; FR-027 → FR-024, FR-025, FR-007, FR-008; FR-028 → FR-024, FR-027; FR-029 → FR-001, FR-006; FR-030 → FR-006; FR-031 → FR-001, FR-003, FR-005, FR-006; FR-032 → FR-001, FR-006; FR-034 → FR-001, FR-006, FR-017, FR-032. FR-035 → FR-005, FR-006. FR-036 → FR-005, FR-035. FR-037 → FR-003. FR-038 → FR-027. FR-039 → FR-006. FR-040 → FR-001, FR-006, FR-034. NFR-004 constrains FR-023 through FR-028.

## Upstream Contracts

The module uses existing `clause-set-v1`, `clause_sets`, `quire clauses evaluate`, `quire publish-check`, `dossier evidence record-discharge`, and `dossier discharge --rmm`. No engine change is specified.

## Verification

Since 2026-12-20 the repository has no Python. The tests are Rust (`cargo test`,
a test-only Cargo package that is never published) and observe the pack only
through the Quire CLI pinned in `tools/package.json`:

- `clauses`: each `tests/fixtures/evaluate/<set file>/<case>.tsv` names a set
  and a context and holds the exact `quire clauses evaluate --format tsv`
  output, so it pins every clause id, force, outcome, expected output and
  reason code for that context. Each set has an empty-context case, a
  baseline that declares every dimension, one case per other dimension value,
  and the contexts the former tests used (FR-004, FR-005-AC-3, FR-011,
  FR-017-AC-1 to AC-4, FR-018-AC-3, FR-019, FR-024-AC-3, FR-024-AC-4). Each
  `tests/fixtures/invalid/<case>/` overlays a changed clause-set file on the
  module and must fail `quire clauses evaluate` or `quire publish-check` with
  the named diagnostic: an undeclared output (FR-003-AC-3), a crosswalk with an
  unknown source clause or no relation (Quire FR-073), and restricted
  (`licensed`) text (FR-002-AC-2).
- `accepted_evidence`: every output of the sets and of the catalog above names a
  known evidence kind or a reason, the sets match the producer table, and only
  the reviewed customer documents list `customer-artifact` (FR-006-AC-4 to
  AC-7).
- `reporting_deadlines`: the reporting records of the sets are the rows of
  FR-034, and the README lists their coverage and limits (FR-034-AC-1 to AC-5).
- `publish`: `quire publish-check` accepts the module (FR-002-AC-2,
  FR-016-AC-4, FR-023-AC-2).
- `publish`: the structured Annex II/III profile test checks section order,
  clause placement, document associations and client-supplied items
  (FR-031-AC-1, FR-031-AC-3). The consumer test in the Dossier repository
  checks each clause's expected outputs against the generated section index
  and exports the example package (FR-031-AC-2, FR-031-AC-4).
- `spec`: `quire validate` accepts `spec/**/*.md` (FR-001-AC-1),
  the Markdown of `tests/corpus/` (FR-008-AC-1) and the
  records-of-processing fixture.
- `discharge`: the matrix of `dossier` over a copy of `tests/corpus/`,
  for each clause set of the manifest (FR-008-AC-2, FR-008-AC-5), and on a date
  before and after a duty of the AI Act and of the Machinery Regulation starts
  (FR-022-AC-7, FR-030-AC-5). `make test` runs it with the other tests that need
  `dossier`, the FR-008-AC-6 recorded run included; `make test-public` only
  checks that each set has a case.

The release workflow keeps the publication gate (`CONTENT_RIGHTS.md`,
Publication gate): `quire publish-check`, then the engineering-assurance
`content-rights-tree` scan of the npm archive (NFR-001-AC-2, NFR-003,
NFR-004-AC-2). No cargo test runs that scan, and the wheel it also scanned no
longer exists.

These criteria were verified by the removed pytest suite and have no automated
test now, because no Quire command observes them; they are kept by inspection
or by running the named tool by hand:

- Comparisons of the clause JSON with this specification's tables: set
  identity, source and rights metadata (FR-002-AC-1, FR-002-AC-3, FR-009,
  FR-016-AC-1 to AC-3, FR-023-AC-3, FR-023-AC-4, NFR-001-AC-1,
  NFR-004-AC-1), clause titles, subjects, texts, tool-limit sentences and
  approval roles (FR-003-AC-1, FR-003-AC-2, FR-012-AC-1, FR-018-AC-1,
  FR-018-AC-2, FR-018-AC-4, FR-024-AC-1, FR-024-AC-2, FR-024-AC-5,
  FR-024-AC-6, FR-025-AC-6, FR-028-AC-1), output catalogs, producers and
  their consistency across sets and with the US pack (FR-003-AC-4,
  FR-005-AC-4, FR-006-AC-1 to AC-3, FR-010, FR-013-AC-1, FR-017-AC-5,
  FR-017-AC-6, FR-025-AC-1 to AC-4, FR-025-AC-7). The evaluation cases pin clause ids, force and outputs as
  the engine reads them.
- Quoin, Dossier and engineering-assurance runs over the pack: `quoin module
  install` (the `pack: false` half of FR-001-AC-2), discharge, RMM and dossier rendering
  (FR-008-AC-3, FR-012-AC-1, FR-013-AC-2, FR-020-AC-1, FR-027,
  FR-028-AC-1 to AC-3), and content-rights scans of individual clause texts
  outside the release gate. `tests/corpus/` and
  `tests/fixtures/gdpr_records_of_processing/` keep their evidence for those
  runs.

## References

- EUR-Lex current consolidated MDR text consulted: `https://eur-lex.europa.eu/eli/reg/2017/745/2026-07-19/eng`.
- EUR-Lex legal notice: `https://eur-lex.europa.eu/content/legal-notice/legal-notice.html?locale=en`.
- MDCG 2019-16 rev.1 official PDF: `https://health.ec.europa.eu/document/download/b23b362f-8a56-434c-922a-5b3ca4d0a7a1_en?filename=md_cybersecurity_en.pdf`.
- Commission MDCG listing: `https://health.ec.europa.eu/medical-devices-sector/new-regulations/guidance-mdcg-endorsed-documents-and-other-guidance_en`.
- EUR-Lex current consolidated GDPR text consulted: `https://eur-lex.europa.eu/eli/reg/2016/679/2016-05-04/eng`.
- EUR-Lex legal notice on reuse and attribution: `https://eur-lex.europa.eu/content/legal-notice/legal-notice.html?locale=en`.
- EudraLex Volume 4 Annex 11 (January 2011) official document: `https://health.ec.europa.eu/document/download/8d305550-dd22-4dad-8463-2ddb4a1345f1_en?filename=annex11_01-2011_en.pdf`; Volume 4 listing: `https://health.ec.europa.eu/medicinal-products/eudralex/eudralex-volume-4_en`.
- European Commission legal notice (reuse, CC BY 4.0): `https://commission.europa.eu/legal-notice_en`.
- EUR-Lex consolidated AI Act text consulted: `https://eur-lex.europa.eu/eli/reg/2024/1689/2026-07-27/eng`.
- EUR-Lex consolidated text of Delegated Regulation (EU) 2024/1366 consulted: `https://eur-lex.europa.eu/eli/reg_del/2024/1366/2025-09-14/eng`.
- EUR-Lex legal notice on reuse and attribution: `https://eur-lex.europa.eu/content/legal-notice/legal-notice.html?locale=en`.
