---
id: FR-037
title: "MDR transition of Article 120 recorded and shown"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-003"
    type: "depends_on"
---
# FR-037: MDR transition of Article 120 recorded and shown

## Description

An evaluation reports the MDR clauses as binding from the declared context
only. A device that may stay under Directive 90/385/EEC or 93/42/EEC does not
yet have to meet Annexes I and II of the Regulation, so a user must be told
who may use that transition, until when and on what conditions.

The set `eu/mdr-2017-745@2026-07-19` SHALL state in
`source.applicationExceptions`, from Article 120 of the consolidated text of
that date, one record for each row of this table. A record holds the provision
in `source`, the rule in `text` and, where the row has one, the date in `date`.

| Source | Date | Rule |
|---|---|---|
| Article 120(2) | none | A certificate issued from 25 May 2017, valid on 26 May 2021 and not withdrawn since, stays valid until the date of Article 120(3a). One that expired before 20 March 2023 counts only if the manufacturer and a notified body had signed, before it expired, a written agreement for the conformity assessment, or if a competent authority had granted a derogation (Article 59(1)) or required the assessment (Article 97(1)). |
| Article 120(3a)(a) | 2027-12-31 | Class III devices, and class IIb implantable devices except sutures, staples, dental fillings, dental braces, tooth crowns, screws, wedges, plates, wires, pins, clips and connectors, with such a certificate. |
| Article 120(3a)(b) | 2028-12-31 | The other class IIb devices, class IIa devices, and class I devices placed on the market in sterile condition or with a measuring function, with such a certificate. |
| Article 120(3b) | 2028-12-31 | Devices that needed no notified body under Directive 93/42/EEC, need one under the Regulation, and whose declaration of conformity was drawn up before 26 May 2021. |
| Article 120(3c) | none | Conditions of (3a) and (3b): the device still complies with the Directive; no significant change in design or intended purpose; no unacceptable risk; a quality management system under Article 10(9) by 26 May 2024; a formal application to a notified body by 26 May 2024 and a written agreement signed by 26 September 2024, for the device or the device that replaces it. |
| Article 120(3d) | none | The requirements of the Regulation on post-market surveillance, market surveillance, vigilance and registration of economic operators and devices apply to these devices in place of those of the Directives. |
| Article 120(3f) | 2026-05-26 | Class III custom-made implantable devices without a notified body certificate, with an application by 26 May 2024 and a written agreement by 26 September 2024. |
| Article 120(13) | none | Article 10a, on interruption or discontinuation of supply, applies to the devices of (3a) and (3b). |

- The records are reference metadata. They SHALL NOT be a clause applicability
  dimension and SHALL NOT change an evaluation. A person decides whether a
  device meets them.
- The README section on the MDR and the `description` of the submission
  profiles `eu-mdr-software` and `eu-mdr-annex-ii-iii`, which a generated
  package prints, SHALL name 31 December 2027 and 31 December 2028 with their
  devices, the conditions of Article 120(3c) and the duties of Article 120(3d),
  and SHALL say that a device in the transition does not yet have to meet the
  clauses of the set. The README SHALL also say that an evaluation does not
  show this.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-037-AC-1 | The set records exactly the sources and dates of the table above, and each record names what its row requires. A missing or changed date is noticed. | Test |
| FR-037-AC-2 | The README section on the MDR and both submission profile descriptions name each date with its devices, each condition and the duties, and the README says that an evaluation does not show the transition. Swapped dates, a missing condition of compliance with the Directive, or a class I route without its sterile or measuring limit is noticed. | Test |

## Dependencies

The records are source metadata from the EUR-Lex consolidated text of
`2026-07-19`. A later consolidation requires a new set version and reviewed
records.
