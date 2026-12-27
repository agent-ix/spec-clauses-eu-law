---
id: FR-033
title: "Clause sets agree with their applicability tables, their source and their profiles"
type: FR
relationships:
  - target: "ix://agent-ix/spec-clauses-eu-law/US-001"
    type: "traces_to"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-029"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-030"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-031"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-032"
    type: "depends_on"
  - target: "ix://agent-ix/spec-clauses-eu-law/FR-034"
    type: "depends_on"
---

# FR-033: Clause sets agree with their applicability tables, their source and their profiles

## Description

A user relies on three answers of a clause set: whether a clause applies, what the source requires and by when, and that a submission leaves no clause out. The module SHALL give each answer as this requirement states it.

### Applicability

For every combination of declared inputs, each clause of each set SHALL have the outcome that its applicability table gives. An input that nobody declared leaves a condition open: a clause is `unresolved` unless the declared inputs already decide it. The value `other` of an input SHALL NOT make a clause binding.

The Clause Tables in [`spec.md`](../spec.md) give the applicability of the MDR, GDPR, AI Act, Annex IV and Annex 11 sets. The MDCG set has no condition. The tables below give it for the sets whose own requirements state it in prose. They use the notation of `spec.md`; `in` names the values of one input of which any one is enough, and `any[...]` holds when one of its terms holds. The last column names the provision from which each condition is read.

### Electricity Applicability Table

The IDs name, one by one, the provisions that the set holds as clauses. A paragraph that no clause holds is in the scope record of the set (FR-029).

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `art-26(1)-(7)` | `in entity_impact high critical` | Article 26(1) to (7): each paragraph addresses "each high-impact and critical-impact entity" |
| `art-27` | `in entity_impact high critical` | Article 27, opening words: "Each high-impact and critical-impact entity" |
| `art-27(3)` | `any[all[eq entity_impact critical, eq critical_impact_processes yes], all[eq entity_impact high, eq provider_serves_critical_impact_process yes]]` | Article 27, point (3): the providers "for their critical-impact processes"; the opening words address both kinds of entity, so a high-impact entity owes the list when it identifies such a provider |
| `art-28(2)` | `in entity_impact high critical` | Article 28(2) for the high-impact perimeter, which Article 29(6) gives to both kinds of entity |
| `art-28(3)` | `eq entity_impact critical` | Article 28(3): "All critical-impact entities" |
| `art-32(1),(2)` | `in entity_impact high critical` | Article 32(1) and (2): the high-impact and critical-impact entity |
| `art-33(2)` | `all[in entity_impact high critical, eq supplier_supports_perimeter yes]` | Article 33(2), opening words, for the entities; Article 33(1), third sentence, for supplies "inside the high-impact or critical-impact perimeters" |
| `art-33(3)` | `all[in entity_impact high critical, in procurement_scope critical-impact-asset high-impact-perimeter-asset]` | Article 33(3) for the entities; Article 35(1) for procurement "in the high-impact and critical-impact perimeters" |
| `art-33(4)` | `all[eq entity_impact critical, eq procurement_scope critical-impact-asset]` | Article 33(4): "critical-impact entities to verify, during procurement" what "will be used as critical-impact assets" |
| `art-35(1)` | `all[in entity_impact high critical, in procurement_scope critical-impact-asset high-impact-perimeter-asset]` | Article 35(1): entities "may use" the recommendations for procurement "in the high-impact and critical-impact perimeters" |
| `art-38(1),(3),(4),(6),(7),(9)` | `in entity_impact high critical` | Article 38(1), (3), (6), (7) and (9): each addresses both kinds of entity; Article 38(4): "the affected entity" |

### Machinery Applicability Table

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `annex-iii-1.1.9` | `eq machinery_annex_iii_applies yes` | Article 8 with Annex III, section 1.1.9 |
| `annex-iii-1.2.1(a),(d)` | `all[eq machinery_annex_iii_applies yes, eq safety_control_system yes]` | Article 8 with Annex III, section 1.2.1, points (a) and (d): "Control systems shall be designed and constructed" |
| `annex-iii-1.2.1(f)` | `all[eq machinery_annex_iii_applies yes, eq safety_control_system yes, eq post_market_safety_software_uploads yes]` | Article 8 with Annex III, section 1.2.1, point (f): "safety software uploaded after the machinery or related product has been placed on the market or put into service" |

### UNECE R155 Applicability Table

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `7.2.2.2` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.2 |
| `7.3.3-7.3.4` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1, 7.3.3 and 7.3.4 |
| `7.4.1` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.4.1 |

### UNECE R156 Applicability Table

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `7.1.1.3` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.3 |
| `7.1.2.2` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.2.2 |
| `7.1.2.3` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.2.3 |
| `7.1.2.5` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.2.5 |
| `7.1.4` | `all[eq r156_vehicle_in_scope yes, eq r156_vehicle_approved_to_01_series_and_registered yes]` | Paragraphs 1.1 and 7.1.4: vehicles "approved to the 01 series of amendments of this Regulation already registered in the market" |
| `7.2.1.2` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.1.2 |

### UNECE R155 Notices Applicability Table

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `6.9` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 6.9 |
| `6.10` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 6.10 |
| `8.1` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 8.1 |

### DORA Applicability Table

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `art-11(1)` | `eq dora_recovery_scope in_scope` | DORA Article 16 scope is supplied by the caller |
| `art-11(6)(a)` | `eq dora_recovery_scope in_scope` | DORA Article 16 scope is supplied by the caller |
| `art-12(1)` | `eq dora_recovery_scope in_scope` | DORA Article 16 scope is supplied by the caller |
| `art-12(2)` | `eq dora_recovery_scope in_scope` | DORA Article 16 scope is supplied by the caller |
| `art-12(3)` | `eq dora_recovery_scope in_scope` | DORA Article 16 scope is supplied by the caller |
| `art-12(4)` | `eq dora_recovery_scope in_scope` | DORA Article 16 scope is supplied by the caller |
| `art-12(5)` | `eq dora_recovery_scope in_scope` | DORA Article 16 scope is supplied by the caller |
| `art-12(6)` | `eq dora_recovery_scope in_scope` | DORA Article 16 scope is supplied by the caller |
| `art-12(7)` | `eq dora_recovery_scope in_scope` | DORA Article 16 scope is supplied by the caller |
| `delegated-2024-1774-art-25` | `eq dora_recovery_scope in_scope` | Delegated Regulation Article 25 applies to entities subject to DORA Article 11(6) |
| `art-19(3)` | `always` | [FR-034](./FR-034-reporting-deadlines.md): a person selects the set for an organization that it binds |
| `art-19(4)(a)` | `always` | FR-034 |
| `art-19(4)(b)` | `always` | FR-034 |
| `art-19(4)(c)` | `always` | FR-034 |

### MDR Vigilance Applicability Table

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `art-87(3)` | `always` | [FR-034](./FR-034-reporting-deadlines.md): a person selects the set for an organization that it binds |
| `art-87(4)` | `always` | FR-034 |
| `art-87(5)` | `always` | FR-034 |
| `art-87(6)` | `always` | FR-034 |
| `art-87(8)` | `always` | FR-034 |
| `art-89(5)` | `always` | FR-034 |
| `art-89(8)` | `always` | FR-034 |

### Source of the electricity set

Each clause of the electricity set SHALL cite provisions of Commission Delegated Regulation (EU) 2024/1366 that put a duty on, or address a recommendation to, a high-impact or critical-impact entity. Its title SHALL name the subject of those provisions in words of their heading or text and its force SHALL be theirs. Its text SHALL state the deadline that the source gives the entity, and SHALL NOT state a period or date that the source does not give for them. A source table that is read from the official text, and not from the set, SHALL record the edition, its address, the day of reading and, for each provision, the heading, subject, force, deadline, application date and the words that show them. A period that another article gives for the same duty is recorded with that article. A period of another duty, which needs or yields the subject of the clause, SHALL stand in a clause text only in a sentence that names the provision that sets it, followed by the provision from whose event it runs. The source table records each such period for each provision.

### Source tables

Each clause set SHALL have a source table, `tests/data/source/<set file>.tsv`, that is filled from the official text and not from the set. It records the address that was read, the day of reading, the address and version of the set, the dates of the source record (for each application exception its date and, in the order of its text, the dates that the text states), and one row for each clause in the order of the set: the clause ID, the citation, the official heading, the title, the deadlines of the report obligations, the periods and dates that the clause states, the application dates and words quoted from the provision. The title of a set is original wording; the title of a row is the one that a reviewer accepted against the quoted words, and the set SHALL equal it character for character. The application dates of a row are compared with `source.applicationDates` where the set has that member.

The table also records the accepted original summary as a JSON string and declares whether the set records an application schedule. The clause summary SHALL equal the recorded summary. A set that declares an application schedule in its table SHALL carry `source.applicationDates`; compare its dates by clause. Use `-` when the source gives no exact application date.

### Submission profiles

Each submission profile SHALL select the sets of this table and place every clause of each selected set in exactly one of its sections.

| Profile | Clause sets |
|---|---|
| `eu-ai-act-annex-iv` | `eu/ai-act-2024-1689-annex-iv` |
| `eu-electricity-cybersecurity` | `eu/electricity-cybersecurity-2024-1366` |
| `eu-gdpr-records-and-dpia` | `eu/gdpr-2016-679` |
| `eu-machinery-cybersecurity` | `eu/machinery-2023-1230` |
| `eu-mdr-annex-ii-iii` | `eu/mdr-2017-745`, `eu-mdcg/mdcg-2019-16` |
| `eu-mdr-software` | `eu/mdr-2017-745`, `eu-mdcg/mdcg-2019-16` |
| `unece-vehicle-cybersecurity-updates` | `unece/vehicle-cybersecurity-r155`, `unece/vehicle-software-updates-r156` |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-033-AC-1 | For every set, the outcome of every clause equals its applicability table: over all combinations of the declared inputs and their absence. For the Annex IV and Annex 11 sets, which have too many inputs to evaluate their product, over all combinations of the inputs that the condition or the table row of each clause reads, which are all the inputs that can change its outcome. The set and its table hold the same clauses and the same inputs. | Test |
| FR-033-AC-2 | No clause binds with `entity_impact=other`, and none of `art-33(3)`, `art-33(4)` and `art-35(1)`, whose duty depends on what is procured, binds with `procurement_scope=other`, whatever the other inputs are. | Test |
| FR-033-AC-3 | Each clause of the electricity set cites provisions of the source table and each provision of that table is cited by a clause; the title of a clause, its force, periods and dates agree with them, a period of another duty stands only with the provisions that set and start it, and the address and edition of the set are those of the table. A difference names the clause. | Test |
| FR-033-AC-4 | The text of each electricity clause states the deadline that the source gives the entity, and each provision with a deadline has a clause. | Test |
| FR-033-AC-5 | Each submission profile selects the sets of the table above, and each clause of a selected set is in exactly one section. A difference names the profile and the clause. | Test |
| FR-033-AC-6 | Each clause set has one source table and no table is left over. The clause IDs, their order, the citation, title, summary, deadlines, periods, dates and application dates of each set equal those of its table. The address, version, dates and presence of an application schedule in the source record, with each date that the text of an application exception states, equal its header. A difference names the clause, the header or the exception. | Test |
| FR-033-AC-7 | The comparison of AC-6 fails and names the relevant clause, header or exception for a missing, extra, repeated or moved row, a clause of the set or of the table that the other does not have, an empty field, an empty or half-written table, a title that differs by punctuation, space, case or a similar character, a changed summary with unchanged time tokens, a number, deadline or date that is off by one, or an application schedule removed from a set that records one. | Test |

## Dependencies

Quire evaluates the applicability expressions. The set declares the inputs; a person supplies their values.
