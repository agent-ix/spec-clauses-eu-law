---
id: FR-034
title: "Reporting deadlines of DORA, the AI Act, the MDR and UN Regulation No. 155"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-001"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-006"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-017"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-032"
    type: "depends_on"
---
# FR-034: Reporting deadlines of DORA, the AI Act, the MDR and UN Regulation No. 155

## Description

The clause sets SHALL carry the reports that a financial entity, a provider or deployer of an AI system, a manufacturer of a medical device and a vehicle manufacturer owe to an authority or to customers. Each report is a `reportingObligations` record of the clause that imposes it, in the format `reporting-packs/v1` that FR-051 of `spec-objects-security` defines. A reporting clock reads the records from the installed file; Quire ignores them.

The records state what the public text says. They do not decide whether a law applies, whether an incident is reportable, or whether a report is sufficient.

## Behavior

- The set `eu/dora-2022-2554@2022-12-27-data2` SHALL hold Article 19(3) and Article 19(4), points (a) to (c), of Regulation (EU) 2022/2554. The time limits are not in that Regulation: each record SHALL also cite the provision of Delegated Regulation (EU) 2025/301 that sets them.
- The set `eu/mdr-2017-745-vigilance@2026-07-19` SHALL hold the reports and the notice of the manufacturer in Articles 87 and 89 of the MDR. It is separate from the MDR set of [FR-003](./FR-003-mdr-software-clause-set.md), whose clauses go into the technical documentation.
- The set `unece/vehicle-cybersecurity-r155-notices@2025-01-10` SHALL hold paragraphs 6.9, 6.10 and 8.1 of UN Regulation No. 155. It uses the scope declaration `r155_vehicle_in_scope` of [FR-032](./FR-032-unece-vehicle-cybersecurity-and-updates.md) and is separate from that set, whose clauses all go into its submission profile.
- The AI Act set of [FR-017](./FR-017-ai-act-high-risk-obligations.md) and the R155 set of [FR-032](./FR-032-unece-vehicle-cybersecurity-and-updates.md) SHALL carry their reports on their existing clauses `art-26`, `art-73` and `7.4.1`. The result of evaluating them does not change.
- The clauses carrying reporting obligations in the DORA set and in the vigilance set SHALL have no applicability expression: a person selects the set for an organization that it binds. Those reporting clauses are mandatory, expect only `written-procedure`, and are customer-owned under [FR-007](./FR-007-customer-owned-obligations.md). The other clauses of the DORA set are in [FR-040](./FR-040-dora-operational-resilience.md).
- Each record SHALL cite the paragraph it comes from.
- Each record SHALL name in `recipientKinds` the kinds of incident notice that can answer the report, as the Rules table lists them. A report to an authority is `authority` or `regulator`. Where the text also names a technical service, an importer or a distributor, the list holds the kinds that a person can record for them.
- A record whose source gives no number of hours, days or months SHALL use `no_deadline`, and its note SHALL say that the text sets no number. Words such as "immediately" or "without undue delay" SHALL stay in the note.
- UN Regulation No. 155, paragraph 7.4.1, asks for a report at least once a year and does not name the day from which the year counts. The record SHALL count twelve months from the last report sent, and its note SHALL say that the text names no day. The first report then has no date.
- DORA counts the 72 hours from the submission of the initial notification, and the month from the submission of the latest intermediate report. The records SHALL therefore start at the report that was sent.
- Where the source counts days from the date of awareness, the record SHALL count them from the time of awareness. That time is never later than the end of the period in the source.
- The records SHALL NOT move a date to a working day. Article 5(4) of Delegated Regulation (EU) 2025/301 lets a financial entity report by noon of the next working day. Article 5(5) and (6) take this away from some entities for the initial notification and the intermediate report only; every financial entity has it for the final report. The note of each record SHALL say which applies, and the record gives the earlier date.
- Where the text asks for a report to two recipients, each recipient SHALL have a stage of its own, so that one notice cannot answer both: AI Act Article 26(5) names the importer or distributor and the market surveillance authorities.

## Rules

`Deadline` is the exact value of the record.

| Clause set | Clause | Regime | Stage | Deadline | Recipient | Kinds of notice |
|---|---|---|---|---|---|---|
| `eu/dora-2022-2554@2022-12-27-data2` | `art-19(4)(a)` | `dora-major-incident` | DORA initial notification | `{"kind":"determination_hours_within_awareness","hours":4,"awareHours":24}` | The relevant competent authority of the financial entity under Article 46 | `authority`, `regulator` |
| `eu/dora-2022-2554@2022-12-27-data2` | `art-19(4)(b)` | `dora-major-incident` | DORA intermediate report | `{"kind":"after_report_hours","stage":"DORA initial notification","occurrence":"first","hours":72}` | The relevant competent authority of the financial entity under Article 46 | `authority`, `regulator` |
| `eu/dora-2022-2554@2022-12-27-data2` | `art-19(4)(c)` | `dora-major-incident` | DORA final report | `{"kind":"after_report_months","stage":"DORA intermediate report","occurrence":"latest","months":1}` | The relevant competent authority of the financial entity under Article 46 | `authority`, `regulator` |
| `eu/dora-2022-2554@2022-12-27-data2` | `art-19(3)` | `dora-major-incident` | DORA client notice | `{"kind":"no_deadline"}` | The clients whose financial interests the incident affects | `customer` |
| `eu/ai-act-2024-1689@2026-07-27` | `art-73` | `ai-act-serious-incident` | AI Act report | `{"kind":"aware_days","days":15}` | The market surveillance authorities of the Member States where the incident occurred | `authority`, `regulator` |
| `eu/ai-act-2024-1689@2026-07-27` | `art-73` | `ai-act-serious-incident` | AI Act complete report | `{"kind":"no_deadline"}` | The market surveillance authorities of the Member States where the incident occurred | `authority`, `regulator` |
| `eu/ai-act-2024-1689@2026-07-27` | `art-73` | `ai-act-widespread-or-critical-infrastructure` | AI Act report | `{"kind":"aware_days","days":2}` | The market surveillance authorities of the Member States where the incident occurred | `authority`, `regulator` |
| `eu/ai-act-2024-1689@2026-07-27` | `art-73` | `ai-act-widespread-or-critical-infrastructure` | AI Act complete report | `{"kind":"no_deadline"}` | The market surveillance authorities of the Member States where the incident occurred | `authority`, `regulator` |
| `eu/ai-act-2024-1689@2026-07-27` | `art-73` | `ai-act-death` | AI Act report | `{"kind":"aware_days","days":10}` | The market surveillance authorities of the Member States where the incident occurred | `authority`, `regulator` |
| `eu/ai-act-2024-1689@2026-07-27` | `art-73` | `ai-act-death` | AI Act complete report | `{"kind":"no_deadline"}` | The market surveillance authorities of the Member States where the incident occurred | `authority`, `regulator` |
| `eu/ai-act-2024-1689@2026-07-27` | `art-26` | `ai-act-deployer-notice` | AI Act notice to the provider | `{"kind":"no_deadline"}` | The provider of the AI system | `supplier` |
| `eu/ai-act-2024-1689@2026-07-27` | `art-26` | `ai-act-deployer-notice` | AI Act notice to the importer or distributor | `{"kind":"no_deadline"}` | The importer or distributor of the AI system | `supplier`, `other` |
| `eu/ai-act-2024-1689@2026-07-27` | `art-26` | `ai-act-deployer-notice` | AI Act notice to the market surveillance authorities | `{"kind":"no_deadline"}` | The relevant market surveillance authorities | `authority`, `regulator` |
| `eu/mdr-2017-745-vigilance@2026-07-19` | `art-87(3)` | `mdr-serious-incident` | MDR report | `{"kind":"aware_days","days":15}` | The relevant competent authorities, through the electronic system of Article 92 | `authority`, `regulator` |
| `eu/mdr-2017-745-vigilance@2026-07-19` | `art-87(6)` | `mdr-serious-incident` | MDR complete report | `{"kind":"no_deadline"}` | The relevant competent authorities, through the electronic system of Article 92 | `authority`, `regulator` |
| `eu/mdr-2017-745-vigilance@2026-07-19` | `art-87(6)` | `mdr-serious-public-health-threat` | MDR complete report | `{"kind":"no_deadline"}` | The relevant competent authorities, through the electronic system of Article 92 | `authority`, `regulator` |
| `eu/mdr-2017-745-vigilance@2026-07-19` | `art-87(6)` | `mdr-death-or-serious-deterioration` | MDR complete report | `{"kind":"no_deadline"}` | The relevant competent authorities, through the electronic system of Article 92 | `authority`, `regulator` |
| `eu/mdr-2017-745-vigilance@2026-07-19` | `art-89(5)` | `mdr-serious-incident` | MDR final report | `{"kind":"no_deadline"}` | The competent authority, through the electronic system of Article 92 | `authority`, `regulator` |
| `eu/mdr-2017-745-vigilance@2026-07-19` | `art-89(5)` | `mdr-serious-public-health-threat` | MDR final report | `{"kind":"no_deadline"}` | The competent authority, through the electronic system of Article 92 | `authority`, `regulator` |
| `eu/mdr-2017-745-vigilance@2026-07-19` | `art-89(5)` | `mdr-death-or-serious-deterioration` | MDR final report | `{"kind":"no_deadline"}` | The competent authority, through the electronic system of Article 92 | `authority`, `regulator` |
| `eu/mdr-2017-745-vigilance@2026-07-19` | `art-87(4)` | `mdr-serious-public-health-threat` | MDR report | `{"kind":"aware_days","days":2}` | The relevant competent authorities, through the electronic system of Article 92 | `authority`, `regulator` |
| `eu/mdr-2017-745-vigilance@2026-07-19` | `art-87(5)` | `mdr-death-or-serious-deterioration` | MDR report | `{"kind":"aware_days","days":10}` | The relevant competent authorities, through the electronic system of Article 92 | `authority`, `regulator` |
| `eu/mdr-2017-745-vigilance@2026-07-19` | `art-87(8)` | `mdr-field-safety-corrective-action` | MDR corrective action report | `{"kind":"no_deadline"}` | The relevant competent authorities, through the electronic system of Article 92 | `authority`, `regulator` |
| `eu/mdr-2017-745-vigilance@2026-07-19` | `art-89(8)` | `mdr-field-safety-corrective-action` | MDR field safety notice | `{"kind":"no_deadline"}` | The users of the device | `customer` |
| `unece/vehicle-cybersecurity-r155@2025-01-10-data2` | `7.4.1` | `r155-monitoring` | R155 monitoring report | `{"kind":"after_report_months","stage":"R155 monitoring report","occurrence":"latest","months":12}` | The approval authority or the technical service | `authority`, `regulator`, `other` |
| `unece/vehicle-cybersecurity-r155-notices@2025-01-10` | `6.9` | `r155-certificate-change` | R155 notice of change | `{"kind":"no_deadline"}` | The approval authority or its technical service | `authority`, `regulator`, `other` |
| `unece/vehicle-cybersecurity-r155-notices@2025-01-10` | `6.10` | `r155-certificate-renewal` | R155 application for renewal | `{"kind":"no_deadline"}` | The approval authority; paragraph 6.10 does not name the recipient | `authority`, `regulator` |
| `unece/vehicle-cybersecurity-r155-notices@2025-01-10` | `8.1` | `r155-type-modification` | R155 notice of modification | `{"kind":"no_deadline"}` | The approval authority that approved the vehicle type | `authority`, `regulator` |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-034-AC-1 | The reporting records of the five clause sets are exactly the rows of the Rules table with their kinds of notice, each on the clause that the row names. | Test |
| FR-034-AC-2 | Each record names contents and at least one citation; a record without a period says in its note that the text sets no number of hours, days or months, and the note of paragraph 7.4.1 says that the text does not name the day from which the year counts. | Test |
| FR-034-AC-3 | No two records of the pack share regime and stage, and each deadline that starts at a report names a stage of its own regime. | Test |
| FR-034-AC-4 | Every clause carrying a reporting obligation in the three new sets expects only `written-procedure` and is in the Customer-Owned Obligations inventory of `spec.md`. | Test |
| FR-034-AC-5 | The README lists every regime with its source, names the provisions that the pack leaves out and the deadline forms that need an updated reporting clock, and says that the deadlines are not independently verified. | Test |
| FR-034-AC-6 | Each record agrees with the cited paragraph in the start event, period and recipient. | Inspection |

## Dependencies

`spec-objects-security` owns the record format (FR-051). The forms `aware_days`, `determination_hours_within_awareness`, `after_report_hours` and `after_report_months` and the member `recipientKinds` are additions to it; an older reporting clock refuses a record that uses them.

## Sources

The texts were read on 2026-12-22 from the repository of the Publications Office of the European Union.

- Regulation (EU) 2022/2554 (DORA), Official Journal text of 27 December 2022: <https://eur-lex.europa.eu/eli/reg/2022/2554/oj/eng>, read at <http://publications.europa.eu/resource/cellar/0caf473a-85bd-11ed-9887-01aa75ed71a1.0006.03/DOC_1>.
- Delegated Regulation (EU) 2025/301, Official Journal text: <https://eur-lex.europa.eu/eli/reg_del/2025/301/oj/eng>, read at <http://publications.europa.eu/resource/cellar/36795cde-ef2b-11ef-981b-01aa75ed71a1.0006.03/DOC_1>.
- Regulation (EU) 2024/1689 (AI Act), consolidated text of 27 July 2026: <https://eur-lex.europa.eu/eli/reg/2024/1689/2026-07-27/eng>, read at <http://publications.europa.eu/resource/cellar/b1730fb2-8f1c-11f1-9262-01aa75ed71a1.0001.03/DOC_1>.
- Regulation (EU) 2017/745 (MDR), consolidated text of 19 July 2026: <https://eur-lex.europa.eu/eli/reg/2017/745/2026-07-19/eng>, read at <http://publications.europa.eu/resource/cellar/e56fc708-95ab-11f1-9262-01aa75ed71a1.0004.02/DOC_1>.
- UN Regulation No. 155, OJ L 2025/5: <https://eur-lex.europa.eu/eli/reg/2025/5/oj/eng>, read at <http://publications.europa.eu/resource/cellar/4def2764-cef6-11ef-be2a-01aa75ed71a1.0006.03/DOC_1>.

Not checked: whether a later act amends the DORA texts, the corrigendum to Delegated Regulation (EU) 2025/301 in the Official Journal of 2025, and whether the notice of Article 34(3) of the MDR was published, from which the start of Articles 87 and 88 counts (Article 123(3), point (d), which delays Articles 87, 88 and 89(5)).
