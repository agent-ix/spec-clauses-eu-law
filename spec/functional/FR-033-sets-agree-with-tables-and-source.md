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

[FR-030](./FR-030-machinery-cybersecurity.md) defines the inputs. `machinery_annex_iii_applies` states that the manufacturer duties and Annex III apply to the product.

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `art-10(1)` | `eq machinery_annex_iii_applies yes` | Article 10(1) |
| `art-10(2)` | `eq machinery_annex_iii_applies yes` | Article 10(2) |
| `art-10(3)` | `eq machinery_annex_iii_applies yes` | Article 10(3) |
| `art-10(4)` | `eq machinery_annex_iii_applies yes` | Article 10(4) |
| `art-10(5)` | `eq machinery_annex_iii_applies yes` | Article 10(5) |
| `art-10(6)` | `eq machinery_annex_iii_applies yes` | Article 10(6) |
| `art-10(7)` | `eq machinery_annex_iii_applies yes` | Article 10(7) |
| `art-10(8)` | `eq machinery_annex_iii_applies yes` | Article 10(8) |
| `art-10(9)` | `eq machinery_annex_iii_applies yes` | Article 10(9) |
| `art-10(10)` | `eq machinery_annex_iii_applies yes` | Article 10(10) |
| `art-18` | `eq machinery_annex_iii_applies yes` | Article 18 |
| `art-19` | `eq machinery_annex_iii_applies yes` | Article 19 |
| `art-21` | `eq machinery_annex_iii_applies yes` | Article 21 |
| `art-24` | `eq machinery_annex_iii_applies yes` | Article 24 |
| `art-25(2)` | `all[eq machinery_annex_iii_applies yes, eq machinery_conformity_route annex_i_part_a]` | Article 25(2): categories listed in Annex I, Part A |
| `art-25(3)` | `all[eq machinery_annex_iii_applies yes, eq machinery_conformity_route annex_i_part_b]` | Article 25(3): categories listed in Annex I, Part B |
| `art-25(4)` | `all[eq machinery_annex_iii_applies yes, eq machinery_conformity_route not_listed]` | Article 25(4): categories not listed in Annex I |
| `annex-iii-part-b-1` | `eq machinery_annex_iii_applies yes` | Article 8 with Annex III, Part B, point 1 |
| `annex-iii-1.1.2` | `eq machinery_annex_iii_applies yes` | Article 8 with Annex III, section 1.1.2 |
| `annex-iii-1.1.6(f),(g)` | `all[eq machinery_annex_iii_applies yes, eq machinery_self_evolving_behaviour yes]` | Article 8 with Annex III, section 1.1.6, points (f) and (g): "fully or partially self-evolving behaviour or logic" |
| `annex-iii-1.1.9` | `eq machinery_annex_iii_applies yes` | Article 8 with Annex III, section 1.1.9 |
| `annex-iii-1.2.1(a),(d)` | `all[eq machinery_annex_iii_applies yes, eq safety_control_system yes]` | Article 8 with Annex III, section 1.2.1, points (a) and (d): "Control systems shall be designed and constructed" |
| `annex-iii-1.2.1(b),(c),(e)` | `all[eq machinery_annex_iii_applies yes, eq safety_control_system yes]` | Article 8 with Annex III, section 1.2.1, points (b), (c) and (e): "Control systems shall be designed and constructed" |
| `annex-iii-1.2.1(f)` | `all[eq machinery_annex_iii_applies yes, eq safety_control_system yes, eq post_market_safety_software_uploads yes]` | Article 8 with Annex III, section 1.2.1, point (f): "safety software uploaded after the machinery or related product has been placed on the market or put into service" |
| `annex-iii-1.2.1-behaviour` | `all[eq machinery_annex_iii_applies yes, eq safety_control_system yes]` | Article 8 with Annex III, section 1.2.1, behaviour: "Control systems shall be designed and constructed" |
| `annex-iii-1.2.1-wireless` | `all[eq machinery_annex_iii_applies yes, eq safety_control_system yes]` | Article 8 with Annex III, section 1.2.1, wireless: "Control systems shall be designed and constructed" |
| `annex-iii-1.2.1-self-evolving(a),(c)` | `all[eq machinery_annex_iii_applies yes, eq machinery_self_evolving_behaviour yes]` | Article 8 with Annex III, section 1.2.1, self-evolving, points (a) and (c): "fully or partially self-evolving behaviour or logic" |
| `annex-iii-1.2.1-self-evolving(b)` | `all[eq machinery_annex_iii_applies yes, eq machinery_self_evolving_behaviour yes]` | Article 8 with Annex III, section 1.2.1, self-evolving, point (b): "fully or partially self-evolving behaviour or logic" |
| `annex-iii-1.2.2` | `eq machinery_annex_iii_applies yes` | Article 8 with Annex III, section 1.2.2 |
| `annex-iii-1.2.3` | `eq machinery_annex_iii_applies yes` | Article 8 with Annex III, section 1.2.3 |
| `annex-iii-1.2.4` | `eq machinery_annex_iii_applies yes` | Article 8 with Annex III, section 1.2.4 |
| `annex-iii-1.2.5` | `eq machinery_annex_iii_applies yes` | Article 8 with Annex III, section 1.2.5 |
| `annex-iii-1.2.6` | `eq machinery_annex_iii_applies yes` | Article 8 with Annex III, section 1.2.6 |
| `annex-iii-3.2.4` | `all[eq machinery_annex_iii_applies yes, eq machinery_mobility autonomous]` | Article 8 with Annex III, section 3.2.4: "autonomous mobile machinery" |
| `annex-iii-3.3` | `all[eq machinery_annex_iii_applies yes, in machinery_mobility autonomous other_mobile]` | Article 8 with Annex III, section 3.3: chapter 3 of Annex III covers hazards due to mobility |
| `annex-iv-part-a(a),(c),(d)` | `eq machinery_annex_iii_applies yes` | Article 10(2) with Annex IV, Part A, points (a), (c) and (d) |
| `annex-iv-part-a(b)` | `eq machinery_annex_iii_applies yes` | Article 10(2) with Annex IV, Part A, point (b) |
| `annex-iv-part-a(e),(f)` | `eq machinery_annex_iii_applies yes` | Article 10(2) with Annex IV, Part A, points (e) and (f) |
| `annex-iv-part-a(g),(o)` | `eq machinery_annex_iii_applies yes` | Article 10(2) with Annex IV, Part A, points (g) and (o) |
| `annex-iv-part-a(h),(l)` | `eq machinery_annex_iii_applies yes` | Article 10(2) with Annex IV, Part A, points (h) and (l) |
| `annex-iv-part-a(i),(j),(k)` | `eq machinery_annex_iii_applies yes` | Article 10(2) with Annex IV, Part A, points (i), (j) and (k) |
| `annex-iv-part-a(m)` | `eq machinery_annex_iii_applies yes` | Article 10(2) with Annex IV, Part A, point (m) |
| `annex-iv-part-a(n)` | `all[eq machinery_annex_iii_applies yes, eq machinery_sensor_remote_or_autonomous yes]` | Article 10(2) with Annex IV, Part A, point (n): "sensor-fed, remotely-driven, or autonomous machinery" |
| `annex-v-part-a` | `eq machinery_annex_iii_applies yes` | Article 10(2) with Annex V, Part A |
| `annex-vi` | `all[eq machinery_annex_iii_applies yes, eq machinery_conformity_route not_listed]` | Article 25(4) with Annex VI |

### UNECE R155 Applicability Table

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `3.3` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 3.3 |
| `7.2.2.1` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.1 |
| `7.2.2.2(a)` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.2(a) |
| `7.2.2.2(b)` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.2(b) |
| `7.2.2.2(c)` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.2(c) |
| `7.2.2.2(d)` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.2(d) |
| `7.2.2.2(e)` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.2(e) |
| `7.2.2.2(f)` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.2(f) |
| `7.2.2.2(g)` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.2(g) |
| `7.2.2.2(h)` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.2(h) |
| `7.2.2.3` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.3 |
| `7.2.2.4` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.4 |
| `7.2.2.5` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.2.5 |
| `7.3.1` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.3.1 |
| `7.3.2` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.3.2 |
| `7.3.3-7.3.4` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1, 7.3.3 and 7.3.4 |
| `7.3.5` | `all[eq r155_vehicle_in_scope yes, eq r155_aftermarket_environment_provided yes]` | Paragraphs 1.1 and 7.3.5: the environments "if provided" |
| `7.3.6` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.3.6 |
| `7.3.7(a)` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.3.7(a) |
| `7.3.7(b)` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.3.7(b) |
| `7.3.7(c)` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.3.7(c) |
| `7.3.8` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.3.8 |
| `7.4.1` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 7.4.1 |

### UNECE R156 Applicability Table

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `3.7` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 3.7 |
| `7.1.1.1` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.1 |
| `7.1.1.2` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.2 |
| `7.1.1.3` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.3 |
| `7.1.1.4` | `all[eq r156_vehicle_in_scope yes, eq r156_vehicle_type_has_rxswin yes]` | Paragraphs 1.1 and 7.1.1.4: a vehicle type "that has an RXSWIN" |
| `7.1.1.5` | `all[eq r156_vehicle_in_scope yes, eq r156_vehicle_type_has_rxswin yes]` | Paragraphs 1.1 and 7.1.1.5: a vehicle type "that has an RXSWIN" |
| `7.1.1.6` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.6 |
| `7.1.1.7` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.7 |
| `7.1.1.8` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.8 |
| `7.1.1.9` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.9 |
| `7.1.1.10` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.10 |
| `7.1.1.11` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.11 |
| `7.1.1.12` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.12 |
| `7.1.1.13` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.1.13 |
| `7.1.2.1` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.2.1 |
| `7.1.2.2` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.2.2 |
| `7.1.2.3` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.2.3 |
| `7.1.2.4` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.2.4 |
| `7.1.2.5` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.2.5 |
| `7.1.3.1` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.3.1 |
| `7.1.3.2` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.3.2 |
| `7.1.3.3` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.1.3.3 |
| `7.1.4` | `all[eq r156_vehicle_in_scope yes, eq r156_vehicle_approved_to_01_series_and_registered yes]` | Paragraphs 1.1 and 7.1.4: vehicles "approved to the 01 series of amendments of this Regulation already registered in the market" |
| `7.1.5.1` | `all[eq r156_vehicle_in_scope yes, eq r156_over_the_air_updates yes]` | Paragraphs 1.1 and 7.1.5.1, under the heading for updates over the air |
| `7.1.5.2` | `all[eq r156_vehicle_in_scope yes, eq r156_over_the_air_updates yes]` | Paragraphs 1.1 and 7.1.5.2, under the heading for updates over the air |
| `7.2.1.1` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.1.1 |
| `7.2.1.2` | `eq r156_vehicle_in_scope yes` | Paragraphs 1.1 and 7.2.1.2 |
| `7.2.2.1.1` | `all[eq r156_vehicle_in_scope yes, eq r156_over_the_air_updates yes]` | Paragraphs 1.1 and 7.2.2.1.1, under the heading for updates over the air |
| `7.2.2.1.2` | `all[eq r156_vehicle_in_scope yes, eq r156_over_the_air_updates yes]` | Paragraphs 1.1 and 7.2.2.1.2, under the heading for updates over the air |
| `7.2.2.1.3` | `all[eq r156_vehicle_in_scope yes, eq r156_over_the_air_updates yes]` | Paragraphs 1.1 and 7.2.2.1.3, under the heading for updates over the air |
| `7.2.2.2` | `all[eq r156_vehicle_in_scope yes, eq r156_over_the_air_updates yes]` | Paragraphs 1.1 and 7.2.2.2, under the heading for updates over the air |
| `7.2.2.3` | `all[eq r156_vehicle_in_scope yes, eq r156_over_the_air_updates yes]` | Paragraphs 1.1 and 7.2.2.3, under the heading for updates over the air |
| `7.2.2.4` | `all[eq r156_vehicle_in_scope yes, eq r156_over_the_air_updates yes]` | Paragraphs 1.1 and 7.2.2.4, under the heading for updates over the air |
| `7.2.2.5` | `all[eq r156_vehicle_in_scope yes, eq r156_over_the_air_updates yes]` | Paragraphs 1.1 and 7.2.2.5, under the heading for updates over the air |

### UNECE R155 Notices Applicability Table

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `6.9` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 6.9 |
| `6.10` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 6.10 |
| `8.1` | `eq r155_vehicle_in_scope yes` | Paragraphs 1.1 and 8.1 |

### DORA Applicability Table

[FR-040](./FR-040-dora-operational-resilience.md) defines the four inputs.

| Clause ID | Applicability | Source of the condition |
|---|---|---|
| `art-5(1)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-5(2)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-5(3)` | `all[eq dora_ict_risk_framework full, eq dora_microenterprise no]` | Article 16(1) and Article 5(3): "other than microenterprises" |
| `art-5(4)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-6(1)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-6(2)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-6(3)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-6(4)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-6(5)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-6(6)` | `all[eq dora_ict_risk_framework full, eq dora_microenterprise no]` | Article 16(1) and Article 6(6): "other than microenterprises" |
| `art-6(7)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-6(8)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-7` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-8(1)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-8(2)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-8(3)` | `all[eq dora_ict_risk_framework full, eq dora_microenterprise no]` | Article 16(1) and Article 8(3): "other than microenterprises" |
| `art-8(4)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-8(5)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-8(6)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-8(7)` | `all[eq dora_ict_risk_framework full, eq dora_microenterprise no]` | Article 16(1) and Article 8(7): "other than microenterprises" |
| `art-9(1)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-9(2)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-9(3)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-9(4)(a)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-9(4)(b)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-9(4)(c)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-9(4)(d)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-9(4)(e)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-9(4)(f)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-10(1)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-10(2)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-10(3)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-11(1)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-11(2)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-11(3)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-11(4)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-11(5)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-11(6)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-11(6)(a)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-11(6)(b)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-11(7)` | `all[eq dora_ict_risk_framework full, eq dora_microenterprise no]` | Article 16(1) and Article 11(7): "other than microenterprises" |
| `art-11(8)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-11(10)` | `all[eq dora_ict_risk_framework full, eq dora_microenterprise no]` | Article 16(1) and Article 11(10): "other than microenterprises" |
| `art-12(1)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-12(2)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-12(3)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-12(4)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-12(6)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-12(7)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `delegated-2024-1774-art-25` | `eq dora_ict_risk_framework full` | Delegated Regulation Article 25 applies to entities subject to DORA Article 11(6) |
| `art-13(1)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-13(2)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-13(3)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-13(4)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-13(5)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-13(6)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-13(7)` | `all[eq dora_ict_risk_framework full, eq dora_microenterprise no]` | Article 16(1) and Article 13(7): "other than microenterprises" |
| `art-14(1)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-14(2)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-14(3)` | `eq dora_ict_risk_framework full` | Article 16(1), first subparagraph: Articles 5 to 15 do not apply to the entities it lists |
| `art-16(1)(a)` | `eq dora_ict_risk_framework simplified` | Article 16(1), second subparagraph |
| `art-16(1)(b)` | `eq dora_ict_risk_framework simplified` | Article 16(1), second subparagraph |
| `art-16(1)(c)` | `eq dora_ict_risk_framework simplified` | Article 16(1), second subparagraph |
| `art-16(1)(d)` | `eq dora_ict_risk_framework simplified` | Article 16(1), second subparagraph |
| `art-16(1)(e)` | `eq dora_ict_risk_framework simplified` | Article 16(1), second subparagraph |
| `art-16(1)(f)` | `eq dora_ict_risk_framework simplified` | Article 16(1), second subparagraph |
| `art-16(1)(g)` | `eq dora_ict_risk_framework simplified` | Article 16(1), second subparagraph |
| `art-16(1)(h)` | `eq dora_ict_risk_framework simplified` | Article 16(1), second subparagraph |
| `art-16(2)` | `eq dora_ict_risk_framework simplified` | Article 16(1), second subparagraph |
| `art-17(1)` | `always` | Every financial entity under DORA |
| `art-17(2)` | `always` | Every financial entity under DORA |
| `art-17(3)` | `always` | Every financial entity under DORA |
| `art-18(1)` | `always` | Every financial entity under DORA |
| `art-18(2)` | `always` | Every financial entity under DORA |
| `art-19(1)` | `always` | Every financial entity under DORA |
| `art-19(3)` | `always` | Every financial entity under DORA |
| `art-19(4)(a)` | `always` | Every financial entity under DORA |
| `art-19(4)(b)` | `always` | Every financial entity under DORA |
| `art-19(4)(c)` | `always` | Every financial entity under DORA |
| `art-24(1)` | `eq dora_microenterprise no` | Article 24(1): "other than microenterprises" |
| `art-24(2)` | `eq dora_microenterprise no` | Articles 24(1) and 24(2): the testing programme binds entities "other than microenterprises" |
| `art-24(3)` | `eq dora_microenterprise no` | Article 24(3): "other than microenterprises" |
| `art-24(4)` | `eq dora_microenterprise no` | Article 24(4): "other than microenterprises" |
| `art-24(5)` | `eq dora_microenterprise no` | Article 24(5): "other than microenterprises" |
| `art-24(6)` | `eq dora_microenterprise no` | Article 24(6): "other than microenterprises" |
| `art-25(1)` | `eq dora_microenterprise no` | Articles 24(1) and 25(1): the testing programme binds entities "other than microenterprises" |
| `art-25(3)` | `eq dora_microenterprise yes` | Article 25(3) |
| `art-26(1)` | `eq dora_tlpt_identified yes` | Article 26(1): entities identified under Article 26(8), third subparagraph |
| `art-26(2)` | `eq dora_tlpt_identified yes` | Article 26(1): entities identified under Article 26(8), third subparagraph |
| `art-26(3)` | `eq dora_tlpt_identified yes` | Article 26(1): entities identified under Article 26(8), third subparagraph |
| `art-26(5)` | `eq dora_tlpt_identified yes` | Article 26(1): entities identified under Article 26(8), third subparagraph |
| `art-26(6)` | `eq dora_tlpt_identified yes` | Article 26(1): entities identified under Article 26(8), third subparagraph |
| `art-26(7)` | `eq dora_tlpt_identified yes` | Article 26(1): entities identified under Article 26(8), third subparagraph |
| `art-26(8)` | `eq dora_tlpt_identified yes` | Article 26(1): entities identified under Article 26(8), third subparagraph |
| `art-27(1)` | `eq dora_tlpt_identified yes` | Article 26(1): entities identified under Article 26(8), third subparagraph |
| `art-27(2)` | `eq dora_tlpt_identified yes` | Article 26(1): entities identified under Article 26(8), third subparagraph |
| `art-27(3)` | `eq dora_tlpt_identified yes` | Article 26(1): entities identified under Article 26(8), third subparagraph |
| `art-28(1)` | `in dora_ict_third_party_services critical_or_important other` | Article 28(1): contractual arrangements on the use of ICT services |
| `art-28(2)` | `all[eq dora_ict_risk_framework full, eq dora_microenterprise no]` | Article 28(2): not the entities of Article 16(1) and not microenterprises |
| `art-28(3)` | `in dora_ict_third_party_services critical_or_important other` | Article 28(3): contractual arrangements on the use of ICT services |
| `art-28(4)` | `in dora_ict_third_party_services critical_or_important other` | Article 28(4): contractual arrangements on the use of ICT services |
| `art-28(5)` | `in dora_ict_third_party_services critical_or_important other` | Article 28(5): contractual arrangements on the use of ICT services |
| `art-28(6)` | `in dora_ict_third_party_services critical_or_important other` | Article 28(6): contractual arrangements on the use of ICT services |
| `art-28(7)` | `in dora_ict_third_party_services critical_or_important other` | Article 28(7): contractual arrangements on the use of ICT services |
| `art-28(8)` | `eq dora_ict_third_party_services critical_or_important` | Article 28(8): ICT services supporting critical or important functions |
| `art-29(1)` | `eq dora_ict_third_party_services critical_or_important` | Article 29(1): ICT services supporting critical or important functions |
| `art-29(2)` | `eq dora_ict_third_party_services critical_or_important` | Article 29(2): ICT services supporting critical or important functions |
| `art-30(1)` | `in dora_ict_third_party_services critical_or_important other` | Article 30(1): contractual arrangements on the use of ICT services |
| `art-30(2)(a)` | `in dora_ict_third_party_services critical_or_important other` | Article 30(2)(a): contractual arrangements on the use of ICT services |
| `art-30(2)(b)` | `in dora_ict_third_party_services critical_or_important other` | Article 30(2)(b): contractual arrangements on the use of ICT services |
| `art-30(2)(c)` | `in dora_ict_third_party_services critical_or_important other` | Article 30(2)(c): contractual arrangements on the use of ICT services |
| `art-30(2)(d)` | `in dora_ict_third_party_services critical_or_important other` | Article 30(2)(d): contractual arrangements on the use of ICT services |
| `art-30(2)(e)` | `in dora_ict_third_party_services critical_or_important other` | Article 30(2)(e): contractual arrangements on the use of ICT services |
| `art-30(2)(f)` | `in dora_ict_third_party_services critical_or_important other` | Article 30(2)(f): contractual arrangements on the use of ICT services |
| `art-30(2)(g)` | `in dora_ict_third_party_services critical_or_important other` | Article 30(2)(g): contractual arrangements on the use of ICT services |
| `art-30(2)(h)` | `in dora_ict_third_party_services critical_or_important other` | Article 30(2)(h): contractual arrangements on the use of ICT services |
| `art-30(2)(i)` | `in dora_ict_third_party_services critical_or_important other` | Article 30(2)(i): contractual arrangements on the use of ICT services |
| `art-30(3)(a)` | `eq dora_ict_third_party_services critical_or_important` | Article 30(3)(a): ICT services supporting critical or important functions |
| `art-30(3)(b)` | `eq dora_ict_third_party_services critical_or_important` | Article 30(3)(b): ICT services supporting critical or important functions |
| `art-30(3)(c)` | `eq dora_ict_third_party_services critical_or_important` | Article 30(3)(c): ICT services supporting critical or important functions |
| `art-30(3)(d)` | `eq dora_ict_third_party_services critical_or_important` | Article 30(3)(d): ICT services supporting critical or important functions |
| `art-30(3)(e)` | `eq dora_ict_third_party_services critical_or_important` | Article 30(3)(e): ICT services supporting critical or important functions |
| `art-30(3)(f)` | `eq dora_ict_third_party_services critical_or_important` | Article 30(3)(f): ICT services supporting critical or important functions |
| `art-30(4)` | `in dora_ict_third_party_services critical_or_important other` | Article 30(4): contractual arrangements on the use of ICT services |
| `art-31(12)` | `in dora_ict_third_party_services critical_or_important other` | Article 31(12): contractual arrangements on the use of ICT services |
| `art-42(3)` | `in dora_ict_third_party_services critical_or_important other` | Article 42(3): contractual arrangements on the use of ICT services |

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
